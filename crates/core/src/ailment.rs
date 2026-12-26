//! Queimadura, veneno e sangramento: o tipo de cada um, a força que um golpe leva para eles, a
//! Duração e as chances dos status.

use crate::combat::{DamageInput, damage};
use crate::data::SwordId;
use crate::enemy::Enemy;
use crate::lands::Realm;
use crate::math::Rng;
use crate::strike::Blow;
use crate::world::{BURN_POWER, DOSE_PACE, DOSE_POWER};

/// Ataques que um inimigo lembra, para o sorteio de cada um valer uma vez só. Um orbe parado fere
/// por segundos enquanto outros ataques saem.
const ROLL_MEMORY: usize = 32;

/// O tipo de um dano, que o status do mesmo nome aumenta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Fire,
    Venom,
    Blood,
}

/// O que um golpe leva para os efeitos, do momento em que o ataque começou.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ailing {
    /// O que os status somam a cada tipo, na ordem de `Theme`.
    pub power: [f32; 3],
    /// A chance de deixar cada um, na mesma ordem.
    pub chance: [f32; 3],
    pub linger: f32,
    pub weight: f32,
    /// A mana e a vida por acerto da arma.
    pub feeds: (f32, f32),
    pub area: f32,
    /// O tempo do leve da arma, para a força de fogo e veneno não depender da velocidade dela.
    pub light_s: f32,
    /// O reino da arma e o conjunto do Veneno.
    pub realm: Option<Realm>,
    pub venom_set: bool,
    /// De onde saem os sorteios deste ataque. Zero não sorteia.
    pub seed: u64,
}

impl Ailing {
    pub fn power_of(&self, theme: Theme) -> f32 {
        self.power[theme as usize]
    }
}

/// O que um ataque com a arma rende ao acertar, uma vez só, com os status de quando começou.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Feed {
    pub light_s: f32,
    pub mana: f32,
    pub transition: bool,
    pub life: f32,
}

/// Um efeito prestes a pegar: o dano de cada pulso, de que arma é e quanto ele dura a mais.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pulse {
    pub damage: i32,
    pub sword: SwordId,
    pub linger: f32,
    /// Se veio de uma chance, e não de uma arma ou de um modificador.
    pub chance: bool,
}

impl Pulse {
    /// Se não pode tomar o lugar de um efeito de `running` de dano. Armas e modificadores continuam
    /// sempre aplicando entre si; a chance nunca enfraquece o que já age, nem é enfraquecida.
    pub fn yields_to(&self, running: i32, running_chance: bool) -> bool {
        (self.chance || running_chance) && self.damage < running
    }
}

/// Um efeito que dura `base` passos e pulsa a cada `every`, com a Duração: os passos em pulsos
/// inteiros e a sobra, que no fim vale a parte dela de um pulso.
pub(crate) fn lasting(base: u32, linger: f32, every: u32) -> (u32, u32) {
    let extra = (base as f32 * linger).round() as u32;
    (base + extra / every * every, extra % every)
}

/// O último pulso, o da sobra.
pub(crate) fn rest_pulse(damage: i32, rest: u32, every: u32) -> i32 {
    ((damage as f32 * rest as f32 / every as f32).round() as i32).max(1)
}

impl Blow {
    /// O que o primeiro acerto deste ataque rende a quem bateu.
    pub(crate) fn feed(&self) -> Feed {
        let (mana, life) = self.ail.feeds;
        Feed { light_s: self.ail.light_s, mana, life, transition: self.deeds_a.transition }
    }

    /// Um pulso de efeito com a força `mv`: sem crítico, e com o status do tipo uma vez só. O Dano e o
    /// Dano de skill já estão no golpe.
    pub(crate) fn pulse(&self, mv: f32, theme: Theme) -> Pulse {
        let burn = if theme == Theme::Fire { self.pillars.burn_mult() } else { 1.0 };
        let hit = DamageInput {
            mv,
            crit: false,
            class_mult: self.damage.class_mult * (1.0 + self.ail.power_of(theme)) * burn,
            ..self.damage
        };
        Pulse {
            damage: damage(&hit),
            sword: self.sword,
            linger: self.ail.linger,
            chance: false,
        }
    }

    fn chanced(&self, mv: f32, theme: Theme) -> Pulse {
        Pulse {
            chance: true,
            ..self.pulse(mv, theme)
        }
    }
}

/// As chances de queimar, envenenar e sangrar de um golpe que acertou. Cada ataque sorteia uma vez
/// em cada inimigo, por quantas vezes, disparos e voltas o alcancem. `hit` é o que ele feriu.
pub(crate) fn afflict(enemy: &mut Enemy, blow: &Blow, hit: DamageInput) {
    let ail = blow.ail;
    if ail.seed == 0 || enemy.hp <= 0.0 || enemy.rolled.contains(&ail.seed) {
        return;
    }
    if enemy.rolled.len() == ROLL_MEMORY {
        enemy.rolled.remove(0);
    }
    enemy.rolled.push(ail.seed);
    // O sorteio sai do ataque e do inimigo, e não dos dados do jogador na hora do acerto.
    let mut dice = Rng::new(ail.seed ^ u64::from(enemy.id).wrapping_mul(0xD6E8_FEB8_6659_FD93));
    let [burns, poisons, bleeds] = ail
        .chance
        .map(|chance| crate::loot::roll(&mut dice) < chance);
    if burns {
        enemy.ignite(blow.chanced(BURN_POWER / ail.light_s, Theme::Fire));
    }
    if poisons && !blow.pillars.forbids_ailment(Theme::Venom) {
        let mv = DOSE_POWER * DOSE_PACE / ail.light_s * crate::deeds_b::dose_mult(blow);
        let pulse = blow.chanced(mv, Theme::Venom);
        enemy.dose(1, pulse, blow.pillars.max_doses());
    }
    if bleeds && !blow.pillars.forbids_ailment(Theme::Blood) {
        let dealt = damage(&DamageInput { crit: false, ..hit }) as f32;
        let amount = dealt * (1.0 + ail.power_of(Theme::Blood));
        let factor = crate::deeds_b::old_wound_mult(blow);
        enemy.marks.bleed_by_chance(amount, blow.sword, ail.linger, factor);
    }
}
