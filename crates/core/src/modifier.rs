use std::sync::{Arc, Weak};

use serde::{Deserialize, Serialize};

use crate::combat::{DamageInput, damage};
use crate::enemy::Enemy;
use crate::finish::BLEED_POWER;
use crate::loadout::Fit;
use crate::math::{Vec2, ticks};
use crate::player::{Action, AttackState, Move, Player};
use crate::skill::SkillId;
use crate::strike::Blow;
use crate::world::{DOSE_PACE, DOSE_POWER, Event, World};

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
            Self::Leque => matches!(skill, Risco | LaminaRubra | Crescente),
            Self::Retorno => matches!(skill, Risco | LaminaRubra | MareRubra),
            Self::Pavio => matches!(skill, Roda | Badalada | Desafio | Machadada),
            Self::Brasa | Self::Peconha | Self::Sangria => true,
        }
    }
}

const FAN_POWER: f32 = 0.75;
const FAN_RANGE: f32 = 2.0 / 3.0;
const FAN_SPREAD: f32 = 0.30;
const RETURN_POWER: f32 = 0.55;
const RETURN_RANGE: f32 = 0.70;
const FUSE_POWER: f32 = 1.30;
pub const FUSE_S: f32 = 3.0;
const DIRECT_POWER: f32 = 0.70;
const EMBER_SHARE: f32 = 0.50;
const VENOM_DOSES: u8 = 2;
const BLOOD_PRICE: f32 = 0.05;

/// As cópias do golpe compartilham o encaixe, não o estado dos alvos. Assim, clonar
/// o mundo para uma simulação não muda quem foi atingido na partida.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Modifiers(Option<Arc<Fit>>);

impl Modifiers {
    pub fn new(fit: Fit) -> Self {
        Self((fit != Fit::default()).then(|| Arc::new(fit)))
    }

    pub fn form(&self) -> Option<ModId> {
        self.0.as_ref()?.form
    }

    pub fn effect(&self) -> Option<ModId> {
        self.0.as_ref()?.effect
    }

    pub fn pay(&self, player: &mut Player) {
        if self.effect() == Some(ModId::Sangria) {
            player.spend_life(BLOOD_PRICE);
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
    seen: Vec<Weak<Fit>>,
    pub embers: Option<Embers>,
}

impl Marks {
    fn first(&mut self, cast: &Arc<Fit>) -> bool {
        self.seen.retain(|id| id.strong_count() > 0);
        let id = Arc::downgrade(cast);
        if self.seen.iter().any(|old| old.ptr_eq(&id)) {
            return false;
        }
        self.seen.push(id);
        true
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Embers {
    cast: Weak<Fit>,
    left: f32,
}

impl Embers {
    // Divide só o que falta, sem arredondar cada estocada ou cobrar um pulso duas vezes.
    pub fn pulse(&mut self, pulses: u32) -> i32 {
        let amount = (self.left / pulses as f32).round();
        self.left -= amount;
        amount as i32
    }
}

impl Blow {
    pub fn modified_hit(&self, enemy: &mut Enemy) -> Option<i32> {
        let mut hit = DamageInput {
            posture_broken: enemy.stunned(),
            ..self.damage
        };
        let Some(cast) = &self.mods.0 else {
            return Some(damage(&hit));
        };
        let first = !(cast.form == Some(ModId::Leque) || cast.effect == Some(ModId::Peconha))
            || enemy.marks.first(cast);
        hit.mv *= match cast.form {
            Some(ModId::Leque) if !first => return None,
            Some(ModId::Leque) => FAN_POWER,
            Some(ModId::Retorno) => RETURN_POWER,
            Some(ModId::Pavio) => FUSE_POWER,
            _ => 1.0,
        };
        // A Presa e a Espinho da Rainha têm o mesmo tempo de golpe leve.
        let pulse = |power| {
            self.offshoot(power * DOSE_PACE / self.light_s, 0.0, 0.0, self.dir)
                .amount()
        };
        match cast.effect {
            Some(ModId::Brasa) => {
                let id = Arc::downgrade(cast);
                let mut fire = enemy
                    .marks
                    .embers
                    .take()
                    .filter(|fire| fire.cast.ptr_eq(&id))
                    .unwrap_or(Embers {
                        cast: id,
                        left: 0.0,
                    });
                fire.left += damage(&hit) as f32 * EMBER_SHARE;
                enemy.ignite(1, self.sword);
                enemy.marks.embers = Some(fire);
                hit.mv *= DIRECT_POWER;
            }
            Some(ModId::Peconha) => {
                if first {
                    enemy.dose(VENOM_DOSES, pulse(DOSE_POWER), self.sword);
                }
                hit.mv *= DIRECT_POWER;
            }
            Some(ModId::Sangria) => enemy.cut_open(1, pulse(BLEED_POWER), self.sword),
            _ => {}
        }
        Some(damage(&hit))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FuseMark {
    pub pos: Vec2,
    pub dir: Vec2,
    pub skill: SkillId,
    pub effect: Option<ModId>,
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
            pos: self.player.pos,
            dir: blow.dir,
            skill,
            effect: blow.mods.effect(),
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
        // O golpe enfileirado nasce no passo zero, o solto da carga já nasce no primeiro.
        let released = matches!(&self.player.action, Action::Attack(a)
            if matches!(a.mv, Move::Heavy | Move::Branch(_)) && a.t <= 1);
        if !released && self.steps < fuse.deadline {
            return;
        }
        let fuse = *self.fuse.take().unwrap();
        let mark = fuse.mark;
        events.push(Event::FuseFired(mark));
        self.open_area(mark.skill, mark.pos, mark.dir, events);
        self.melee(fuse.attack, mark.pos, fuse.blow, events);
    }
}
