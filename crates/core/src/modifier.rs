use std::sync::{Arc, Weak};

use serde::{Deserialize, Serialize};

use crate::ailment::Theme;
use crate::data::SwordId;
use crate::combat::{DamageInput, damage};
use crate::enemy::Enemy;
use crate::loadout::Fit;
use crate::math::{Vec2, ticks};
use crate::player::{Action, AttackState, Move, Player};
use crate::skill::SkillId;
use crate::strike::Blow;
use crate::world::{Echo, Event, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ModId {
    Leque,
    Retorno,
    Pavio,
    Brasa,
    Peconha,
    Sangria,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModKind {
    Form,
    Effect,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ModDef {
    pub id: ModId,
    pub name: String,
    pub gain: String,
    pub price: String,
}

impl ModId {
    pub const ALL: [Self; 6] = [
        Self::Leque,
        Self::Retorno,
        Self::Pavio,
        Self::Brasa,
        Self::Peconha,
        Self::Sangria,
    ];

    pub fn kind(self) -> ModKind {
        match self {
            Self::Leque | Self::Retorno | Self::Pavio => ModKind::Form,
            Self::Brasa | Self::Peconha | Self::Sangria => ModKind::Effect,
        }
    }

    pub fn fits(self, skill: SkillId) -> bool {
        use SkillId::*;
        match self {
            Self::Leque => matches!(
                skill,
                Risco | LaminaRubra | Crescente | Kunai | TiroRecuado | BolaDeFogo | PalmaDeVento
            ),
            Self::Retorno => matches!(
                skill,
                Risco | LaminaRubra | MareRubra | Kunai | TiroRecuado | PalmaDeVento
            ),
            Self::Pavio => matches!(
                skill,
                Roda | Badalada | Desafio | Machadada | ChuvaDeFlechas | PrisaoDeGelo
            ),
            Self::Brasa | Self::Peconha | Self::Sangria => true,
        }
    }
}

const FAN_POWER: f32 = 0.75;
const FAN_RANGE: f32 = 2.0 / 3.0;
const FAN_SPREAD: f32 = 0.30;
const RETURN_POWER: f32 = 0.50;
const RETURN_RANGE: f32 = 0.70;
const FUSE_POWER: f32 = 1.30;
pub const FUSE_S: f32 = 3.0;
/// De quantos em quantos passos um efeito fere.
const PULSE_EVERY: u32 = 30;
const BLOOD_PRICE: f32 = 0.05;

/// O que um modificador de efeito faz com um golpe: quanto fica do dano direto, quanto do dano vira
/// efeito e em quantos pulsos.
struct Lingers {
    direct: f32,
    share: f32,
    pulses: u32,
}

/// Uma parte do dano da skill, e não um valor da arma: rende igual em golpe grande ou em estocadas.
fn lingers(effect: ModId) -> Lingers {
    let (direct, share, pulses) = match effect {
        ModId::Brasa => (0.70, 0.40, 5),
        ModId::Peconha => (0.70, 0.45, 10),
        ModId::Sangria => (1.0, 0.20, 6),
        _ => (1.0, 0.0, 0),
    };
    Lingers {
        direct,
        share,
        pulses,
    }
}

/// As cópias do golpe compartilham o encaixe, não o estado dos alvos. Assim, clonar
/// o mundo para uma simulação não muda quem foi atingido na partida.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Modifiers {
    fit: Option<Arc<Fit>>,
    /// Se o disparo já está voltando.
    back: bool,
}

impl Modifiers {
    pub fn new(fit: Fit) -> Self {
        Self {
            fit: (fit != Fit::default()).then(|| Arc::new(fit)),
            back: false,
        }
    }

    pub fn form(&self) -> Option<ModId> {
        self.fit.as_ref()?.form
    }

    pub fn effect(&self) -> Option<ModId> {
        self.fit.as_ref()?.effect
    }

    pub fn form_power(&self) -> f32 {
        match self.form() {
            Some(ModId::Leque) => FAN_POWER,
            Some(ModId::Retorno) => RETURN_POWER,
            Some(ModId::Pavio) => FUSE_POWER,
            _ => 1.0,
        }
    }

    pub fn turn_back(&mut self) {
        self.back = true;
    }

    pub fn pay(&self, player: &mut Player, events: &mut Vec<Event>) {
        if self.effect() == Some(ModId::Sangria) {
            player.spend_life(BLOOD_PRICE, events);
        }
    }

    pub fn shots(&self, range: f32) -> (f32, &'static [f32]) {
        match self.form() {
            Some(ModId::Leque) => (range * FAN_RANGE, &[0.0, -FAN_SPREAD, FAN_SPREAD]),
            Some(ModId::Retorno) => (range * RETURN_RANGE, &[0.0]),
            _ => (range, &[0.0]),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Marks {
    // Um segundo uso pode chegar antes de o primeiro voltar ou estilhaçar.
    seen: Vec<(Weak<Fit>, bool)>,
    wounds: Vec<Wound>,
}

/// O que um efeito ainda vai tirar de um inimigo.
#[derive(Clone, Debug)]
pub(crate) struct Wound {
    effect: ModId,
    sword: SwordId,
    left: f32,
    /// Com a Duração, o último pulso pode ser só uma parte.
    pulses: f32,
    wait: u32,
    /// Se é o sangramento de uma chance, que não se junta ao da Sangria.
    chance: bool,
}

impl Marks {
    /// Se é o primeiro acerto deste uso nesta passagem.
    fn first(&mut self, cast: &Arc<Fit>, back: bool) -> bool {
        self.seen.retain(|(id, _)| id.strong_count() > 0);
        let id = Arc::downgrade(cast);
        if self.seen.iter().any(|(old, b)| old.ptr_eq(&id) && *b == back) {
            return false;
        }
        self.seen.push((id, back));
        true
    }

    /// Junta mais dano a um efeito e recomeça o tempo dele, sem perder o que faltava. A Duração dá
    /// mais pulsos, da mesma força.
    fn linger(
        &mut self,
        effect: ModId,
        (amount, pulses): (f32, u32),
        longer: f32,
        sword: SwordId,
    ) {
        let amount = amount * (1.0 + longer);
        let pulses = pulses as f32 * (1.0 + longer);
        let running = |w: &&mut Wound| w.effect == effect && !w.chance;
        if let Some(wound) = self.wounds.iter_mut().find(running) {
            wound.left += amount;
            (wound.pulses, wound.sword) = (pulses, sword);
            return;
        }
        self.wounds.push(Wound {
            effect,
            sword,
            left: amount,
            pulses,
            wait: PULSE_EVERY,
            chance: false,
        });
    }

    /// O sangramento da chance, com a força da Sangria, para um golpe que feriu `dealt`. Um mais
    /// fraco não troca o que já age.
    pub(crate) fn bleed_by_chance(&mut self, dealt: f32, sword: SwordId, longer: f32, factor: f32) {
        let rule = lingers(ModId::Sangria);
        let amount = (dealt * rule.share).max(1.0) * (1.0 + longer) * factor;
        let pulses = rule.pulses as f32 * (1.0 + longer) * factor;
        if let Some(wound) = self.wounds.iter_mut().find(|w| w.chance) {
            // A sobra do fim, menor que um pulso, não vale como se fosse inteira.
            if wound.left / wound.pulses.max(1.0) <= amount / pulses {
                (wound.left, wound.pulses, wound.sword) = (amount, pulses, sword);
            }
            return;
        }
        self.wounds.push(Wound {
            effect: ModId::Sangria,
            sword,
            left: amount,
            pulses,
            wait: PULSE_EVERY,
            chance: true,
        });
    }

    pub fn suffers(&self, effect: ModId) -> bool {
        self.wounds.iter().any(|w| w.effect == effect)
    }

    /// A queimadura da Brasa ainda ativa, para Coração em Chamas espalhar com o tempo restante.
    pub(crate) fn burn_wound(&self) -> Option<Wound> {
        self.wounds
            .iter()
            .find(|w| w.effect == ModId::Brasa && w.pulses > 0.001 && w.left > 0.001)
            .cloned()
    }

    /// Recebe uma queimadura da Brasa espalhada, sem enfraquecer uma já ativa mais forte.
    pub(crate) fn catch_brasa(&mut self, incoming: Wound) {
        let rate = |w: &Wound| w.left / w.pulses.max(1.0);
        if let Some(wound) = self.wounds.iter_mut().find(|w| w.effect == ModId::Brasa) {
            if rate(wound) < rate(&incoming)
                || ((rate(wound) - rate(&incoming)).abs() < 0.01 && wound.pulses < incoming.pulses)
            {
                *wound = incoming;
            }
            return;
        }
        self.wounds.push(incoming);
    }

    /// Tira de uma vez o veneno que faltava.
    pub fn burst_venom(&mut self) -> i32 {
        let at = self.wounds.iter().position(|w| w.effect == ModId::Peconha);
        at.map_or(0, |i| self.wounds.swap_remove(i).left.round() as i32)
    }

    pub(crate) fn wounded(&self) -> bool {
        !self.wounds.is_empty()
    }

    /// Um passo de cada efeito. Devolve os pulsos deste passo.
    pub fn pulse(&mut self) -> Vec<((i32, SwordId), Echo)> {
        let mut out = Vec::new();
        for wound in &mut self.wounds {
            wound.wait -= 1;
            if wound.wait > 0 {
                continue;
            }
            // Divide só o que falta, para o arredondamento não se perder.
            let amount = if wound.pulses < 1.0 {
                wound.left.round().max(1.0)
            } else {
                (wound.left / wound.pulses).round()
            };
            wound.left -= amount;
            wound.pulses -= 1.0;
            wound.wait = PULSE_EVERY;
            if amount > 0.0 {
                let echo = match wound.effect {
                    ModId::Brasa => Echo::Ember,
                    ModId::Peconha => Echo::Venom,
                    _ => Echo::Blood,
                };
                out.push(((amount as i32, wound.sword), echo));
            }
        }
        // Uma sobra de Duração menor que meio ponto ainda dá o pulso dela.
        self.wounds
            .retain(|w| w.pulses > 0.001 && (w.left >= 0.5 || w.pulses < 1.0 && w.left > 0.001));
        out
    }
}

impl Blow {
    /// O dano deste acerto com os modificadores, e o golpe que o feriu antes de o efeito tomar a
    /// parte dele, ou `None` se ele não vale neste inimigo.
    pub fn modified_hit(&self, enemy: &mut Enemy) -> Option<(i32, DamageInput)> {
        let mut hit = DamageInput {
            posture_broken: enemy.stunned(),
            crit: self.damage.crit && !self.pillars.forbids_crit(),
            ..self.damage
        };
        let Some(cast) = &self.mods.fit else {
            return Some((self.dealt(hit), hit));
        };
        if cast.form == Some(ModId::Leque) && !enemy.marks.first(cast, self.mods.back) {
            return None;
        }
        hit.mv *= self.mods.form_power();
        let raw = hit;
        if let Some(effect) = cast.effect {
            let rule = lingers(effect);
            let theme = match effect {
                ModId::Brasa => Theme::Fire,
                ModId::Peconha => Theme::Venom,
                _ => Theme::Blood,
            };
            if !self.pillars.forbids_ailment(theme) {
                let burn = if theme == Theme::Fire { self.pillars.burn_mult() } else { 1.0 };
                let power = (1.0 + self.ail.power_of(theme)) * burn;
                let steady = DamageInput { crit: false, ..hit };
                let amount = damage(&steady) as f32 * rule.share * power;
                enemy
                    .marks
                    .linger(effect, (amount, rule.pulses), self.ail.linger, self.sword);
            }
            hit.mv *= rule.direct;
        }
        Some((self.dealt(hit), raw))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FuseMark {
    pub pos: Vec2,
    pub dir: Vec2,
    pub skill: SkillId,
    pub effect: Option<ModId>,
    /// Quanto a Área aumenta o alcance, para a marca no chão.
    pub grow: f32,
}

#[derive(Clone, Debug)]
pub(crate) struct Fuse {
    mark: FuseMark,
    attack: AttackState,
    blow: Blow,
    deadline: u64,
}

impl World {
    pub fn fuse_mark(&self) -> Option<FuseMark> {
        self.fuse.as_ref().map(|f| f.mark)
    }

    /// Quanto falta para o Pavio sair sozinho, de 1 a 0.
    pub fn fuse_left(&self) -> f32 {
        self.fuse.as_ref().map_or(0.0, |fuse| {
            fuse.deadline.saturating_sub(self.steps) as f32 / ticks(FUSE_S) as f32
        })
    }

    pub(crate) fn arm_fuse(
        &mut self,
        skill: SkillId,
        attack: AttackState,
        blow: Blow,
        events: &mut Vec<Event>,
    ) {
        self.clear_fuse(events);
        let mark = FuseMark {
            pos: if skill == SkillId::ChuvaDeFlechas {
                self.rain_mark(attack.aim)
            } else {
                self.player.pos
            },
            dir: blow.dir,
            skill,
            effect: blow.mods.effect(),
            grow: 1.0 + blow.ail.area,
        };
        self.fuse = Some(Box::new(Fuse {
            mark,
            attack,
            blow,
            deadline: self.steps + u64::from(ticks(FUSE_S)),
        }));
        events.push(Event::FuseArmed(mark));
    }

    pub(crate) fn clear_fuse(&mut self, events: &mut Vec<Event>) {
        if let Some(fuse) = self.fuse.take() {
            events.push(Event::FuseVanished(fuse.mark));
        }
    }

    pub(crate) fn tick_fuse(&mut self, events: &mut Vec<Event>) {
        let Some(fuse) = &self.fuse else { return };
        // O golpe enfileirado nasce no passo zero, o solto da carga já nasce no primeiro, e a flecha e o
        // orbe, no fim da preparação.
        let released = matches!(&self.player.action, Action::Attack(a)
            if matches!(a.mv, Move::Heavy | Move::Branch(_))
                && (a.t <= 1 || (a.shoots() && a.t == a.marks().0)));
        if !released && self.steps < fuse.deadline {
            return;
        }
        let fuse = *self.fuse.take().unwrap();
        let mark = fuse.mark;
        events.push(Event::FuseFired(mark));
        if mark.skill == SkillId::ChuvaDeFlechas {
            self.start_rain(mark.pos, fuse.attack, fuse.blow, events);
            return;
        }
        let grow = 1.0 + fuse.blow.ail.area;
        self.open_area(mark.skill, (mark.pos, mark.dir), grow, events);
        // O fio da esquiva e o Bastião valem só quando a marca sai, como em um disparo que acerta.
        let blow = fuse.blow.sharpened(&self.player).braced(&self.player);
        self.melee(fuse.attack, mark.pos, blow, events);
    }
}
