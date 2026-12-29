//! A mana das skills: a reserva da classe, como volta e o que um uso gasta.

use crate::data::{GameData, SwordDef};
use crate::enemy::EnemyState;
use crate::flask::FlaskKind;
use crate::gear::AffixKind;
use crate::math::{TICK_RATE, ticks};
use crate::player::{Action, Player};
use crate::world::{Event, World};

/// O tempo do leve da Vento Raso. A força das skills é medida contra ele, para não mudar com ela.
pub const REF_LIGHT_S: f32 = 0.30;
/// Volta sozinha, devagar durante uma luta: nela, quem devolve a mana é a arma.
pub const MANA_PER_S: f32 = 0.3;
/// E depressa quando ninguém está atrás do jogador, para não haver espera entre uma luta e outra.
const CALM_PER_S: f32 = 8.0;
/// Quanto tempo sem ninguém atrás até isso valer.
const CALM_AFTER_S: f32 = 4.0;
/// Por ataque que acerta, vezes o tempo do leve da arma: assim uma adaga e um montante devolvem o
/// mesmo por segundo batendo.
pub const MANA_PER_LIGHT_S: f32 = 10.0;

impl SwordDef {
    /// Quanto a força de uma skill muda com esta arma na mão. Com o dano base, dá o dano por segundo
    /// dela, e não o de um golpe: o arco e o cajado, que batem 70% por segundo, seguem nisso.
    pub fn skill_pace(&self) -> f32 {
        REF_LIGHT_S / self.light_s
    }
}

impl Player {
    /// O que um uso da skill deste espaço gasta agora. `None` se está vazio; zero se o Ki paga, se é
    /// a Quarta Palavra ou se é a emenda do Passo Cortante.
    pub fn mana_cost(&self, slot: usize, data: &GameData) -> Option<f32> {
        let skill = (*self.loadout.slots.get(slot)?)?;
        Some(if self.rule_ready() || self.fourth_word_ready() || self.links_from(slot) {
            0.0
        } else {
            data.skill(skill).cost
        })
    }

    fn links_from(&self, slot: usize) -> bool {
        matches!(&self.action, Action::Attack(a) if a.links() && a.cast.slot == slot)
    }

    /// Se o espaço está aberto, tem uma skill e há recurso para ela.
    pub fn can_cast(&self, slot: usize, data: &GameData) -> bool {
        slot < self.open_slots() && self.mana_cost(slot, data).is_some_and(|c| self.can_pay_skill(c))
    }

    /// Uma skill sai: o Ki cheio ou a Quarta Palavra pagam no lugar da mana, ou Magia de Sangue
    /// cobra vida. Devolve se o Ki pagou.
    pub(crate) fn pay_skill(&mut self, cost: f32, events: &mut Vec<Event>) -> bool {
        let ki_paid = self.rule_pay();
        let fourth_free = self.deeds_b_fourth_word_pay();
        if !ki_paid && !fourth_free && !self.pillar_pay_skill(cost, events) {
            self.mana -= cost;
            self.deeds_b_arcane_veil(cost);
        }
        if ki_paid {
            self.deeds_b_breathe(events);
        }
        ki_paid
    }

    pub(crate) fn recover_mana(&mut self) {
        let mult = self.deeds_b_mana_regen_mult();
        self.gain_mana(MANA_PER_S * mult / TICK_RATE);
    }

    /// Um ataque de arma acertou alguém. `light_s` é o tempo do leve dela e `bonus`, a mana por
    /// acerto já somada.
    pub(crate) fn mana_from_blow(&mut self, light_s: f32, bonus: f32) {
        self.gain_mana(MANA_PER_LIGHT_S * light_s * (1.0 + bonus));
    }

    /// Refaz a mana máxima depois de mudar uma peça, a árvore ou a arma na mão. Nunca enche a mana.
    pub(crate) fn remana(&mut self) {
        self.mana_bonus = self.stat(AffixKind::Mana);
        self.max_mana = self.pillar_max_mana(self.base_mana, self.mana_bonus);
        self.mana = self.mana.min(self.max_mana);
        if self.max_mana <= 0.0 {
            self.sips[FlaskKind::Mana.index()] = Default::default();
        }
    }

    pub(crate) fn fill_mana(&mut self) {
        self.mana = self.max_mana;
    }

    pub(crate) fn gain_mana(&mut self, amount: f32) {
        let amount = amount * self.pillar_mana_gain_mult();
        self.mana = (self.mana + amount).min(self.max_mana);
    }
}

impl World {
    /// Se ninguém acordado está atrás do jogador, nem há provação ou arena fechada.
    fn calm(&self) -> bool {
        let asleep = |s: EnemyState| matches!(s, EnemyState::Idle | EnemyState::Return { .. });
        !self.arena_locked
            && self.trial.is_none()
            && self.enemies.iter().all(|e| e.hp <= 0.0 || asleep(e.state))
    }

    pub(crate) fn rest_mana(&mut self) {
        self.quiet = if self.calm() { self.quiet.saturating_add(1) } else { 0 };
        if self.player.alive() && self.quiet > ticks(CALM_AFTER_S) {
            let mult = self.player.deeds_b_mana_regen_mult();
            self.player
                .gain_mana((CALM_PER_S - MANA_PER_S) * mult / TICK_RATE);
        }
    }
}
