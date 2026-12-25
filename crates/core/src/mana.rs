//! A mana das skills: a reserva da classe, como volta e o que um uso gasta.

use crate::data::{GameData, SwordDef};
use crate::math::TICK_RATE;
use crate::player::{Action, Player};

/// O tempo do leve da Vento Raso. A força das skills é medida contra ele, para não mudar com ela.
pub const REF_LIGHT_S: f32 = 0.30;
/// Volta sozinha, sempre.
const PER_S: f32 = 3.0;
/// Por ataque que acerta, vezes o tempo do leve da arma: assim uma adaga e um montante devolvem o
/// mesmo por segundo batendo.
const PER_LIGHT_S: f32 = 10.0;

impl SwordDef {
    /// Quanto a força de uma skill muda com esta arma na mão. Com o dano base, dá o dano por segundo
    /// dela, e não o de um golpe: o arco e o cajado, que batem 70% por segundo, seguem nisso.
    pub fn skill_pace(&self) -> f32 {
        REF_LIGHT_S / self.light_s
    }
}

impl Player {
    /// O que um uso da skill deste espaço gasta agora. `None` se está vazio; zero se o Ki paga ou se é
    /// a emenda do Passo Cortante.
    pub fn mana_cost(&self, slot: usize, data: &GameData) -> Option<f32> {
        let skill = (*self.loadout.slots.get(slot)?)?;
        Some(if self.rule_ready() || self.links_from(slot) {
            0.0
        } else {
            data.skill(skill).cost
        })
    }

    fn links_from(&self, slot: usize) -> bool {
        matches!(&self.action, Action::Attack(a) if a.links() && a.cast.slot == slot)
    }

    /// Se o espaço está aberto, tem uma skill e há mana para ela.
    pub fn can_cast(&self, slot: usize, data: &GameData) -> bool {
        slot < self.open_slots() && self.mana_cost(slot, data).is_some_and(|c| self.mana >= c)
    }

    /// Uma skill sai: o Ki cheio paga no lugar da mana.
    pub(crate) fn pay_skill(&mut self, cost: f32) {
        if !self.rule_pay() {
            self.mana -= cost;
        }
    }

    pub(crate) fn recover_mana(&mut self) {
        self.gain_mana(PER_S / TICK_RATE);
    }

    /// Um ataque de arma acertou alguém. `light_s` é o tempo do leve dela.
    pub(crate) fn mana_from_blow(&mut self, light_s: f32) {
        self.gain_mana(PER_LIGHT_S * light_s);
    }

    pub(crate) fn fill_mana(&mut self) {
        self.mana = self.max_mana;
    }

    fn gain_mana(&mut self, amount: f32) {
        self.mana = (self.mana + amount).min(self.max_mana);
    }
}
