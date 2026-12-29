//! O escudo de energia: a parte da vida máxima que as peças etéreas trocam por um escudo que volta
//! sozinho. Ele apanha primeiro e nenhuma cura o enche.

use crate::gear::{AffixKind, Effect, Gear, Slot};
use crate::loot::LootDef;
use crate::math::TICK_RATE;
use crate::player::Player;
use crate::world::Event;

/// Parte da vida máxima que cada peça etérea troca.
pub const WARD_TRADE: f32 = 0.15;
/// Quanto o escudo rende sobre a vida que saiu, do comum ao celestial.
pub const WARD_YIELD: [f32; 7] = [1.10, 1.15, 1.20, 1.27, 1.35, 1.45, 1.55];
/// E quanto o Corpo Etéreo rende sobre a vida que ele pega.
const BODY_YIELD: f32 = 1.30;
/// Quanto tempo sem apanhar até ele voltar, e a parte dele que volta por segundo.
pub const WARD_WAIT_S: f32 = 6.0;
pub const WARD_REFILL: f32 = 0.15;

/// O que o escudo guarda além do que a tela mostra.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Warding {
    /// Vida máxima que está trocada agora.
    traded: f32,
    /// Vida que o status de vida acrescenta agora.
    grown: f32,
    /// Vida máxima retirada por pilares (Lâmina Fantasma).
    cut: f32,
    /// Passos que faltam para começar a voltar.
    wait: u32,
    rising: bool,
}

impl Gear {
    /// Se vestir esta peça tira vida máxima em troca de escudo.
    pub fn trades_life(&self) -> bool {
        self.ethereal || self.effects().any(|e| e == Effect::EtherealBody)
    }

    /// A vida que sai e o escudo que entra, de uma vida máxima `whole` antes das trocas. No Corpo
    /// Etéreo, `whole` é o que as outras peças deixaram.
    pub fn ward_trade(&self, whole: f32) -> Option<(f32, f32)> {
        if self.effects().any(|e| e == Effect::EtherealBody) {
            return Some(((whole - 1.0).max(0.0), whole * BODY_YIELD));
        }
        self.ethereal.then(|| {
            let out = whole * WARD_TRADE;
            (out, out * WARD_YIELD[self.rarity as usize])
        })
    }
}

/// A vida que sai e o escudo que entra, de uma vida máxima `whole`, com estas peças vestidas.
fn trade_of<'a>(whole: f32, worn: impl Iterator<Item = &'a Gear>) -> (f32, f32) {
    let (mut out, mut shield) = (0.0, 0.0);
    let mut body = None;
    for gear in worn {
        if gear.effects().any(|e| e == Effect::EtherealBody) {
            body = Some(gear);
        } else if let Some((life, ward)) = gear.ward_trade(whole) {
            out += life;
            shield += ward;
        }
    }
    // O corpo vem por último: leva o que as peças deixaram.
    if let Some((life, ward)) = body.and_then(|gear| gear.ward_trade(whole - out)) {
        out += life;
        shield += ward;
    }
    (out, shield)
}

impl Player {
    /// Vida e escudo somados.
    pub fn pool(&self) -> f32 {
        self.hp + self.ward
    }

    pub fn max_pool(&self) -> f32 {
        self.max_hp + self.max_ward
    }

    /// Passos até o escudo poder voltar.
    pub fn ward_waits(&self) -> u32 {
        self.warding.wait
    }

    /// A vida máxima antes da troca.
    pub fn life_whole(&self) -> f32 {
        self.max_hp + self.warding.traded
    }

    /// Multiplicador total de pilares e notáveis sobre a vida máxima.
    pub fn life_mult(&self) -> f32 {
        self.pillar_life_mult() * self.bonus.giant() * self.deeds_b_life_mult()
    }

    /// Quanto de vida sai e de escudo entra com esta peça no espaço dela, contra o espaço vazio. Conta a
    /// vida que a própria peça soma.
    pub fn trade_with(&self, gear: &Gear, loot: &LootDef) -> (f32, f32) {
        let Some(slot) = gear.item.slot() else {
            return (0.0, 0.0);
        };
        let old = self.worn(slot);
        let base = self.life_whole() + self.warding.cut - self.warding.grown;
        let bare = base - old.map_or(0.0, |old| old.life(loot));
        // O status de vida multiplica o que sobra sem a peça de agora, e depois com a nova.
        let grow = 1.0 + self.bonus.sheet.get(AffixKind::Life);
        let grow = grow - old.map_or(0.0, |old| old.amount(AffixKind::Life));
        let others = || {
            let slots = Slot::ALL.into_iter().filter(move |s| *s != slot);
            slots.filter_map(|s| self.worn(s))
        };
        // Fora de uma peça etérea, o escudo máximo dorme.
        let awake = |g: &Gear| if g.ethereal { g.amount(AffixKind::Ward) } else { 0.0 };
        let ward_without = 1.0 + self.stat(AffixKind::Ward) - old.map_or(0.0, awake);
        let ward_with = ward_without + awake(gear);
        let scale = self.pillar_life_mult() * self.bonus.giant() * self.deeds_b_life_mult();
        let bare_life = (bare * grow * scale).max(1.0);
        let without = trade_of(bare_life, others());
        let whole =
            ((bare + gear.life(loot)) * (grow + gear.amount(AffixKind::Life)) * scale).max(1.0);
        let with = trade_of(whole, others().chain([gear]));
        (
            with.0 - without.0,
            with.1 * ward_with - without.1 * ward_without
                + self.mantle(whole - with.0) - self.mantle(bare_life - without.0),
        )
    }

    pub(crate) fn ethereal_body(&self) -> bool {
        let amulet = self.worn(Slot::Amulet);
        amulet.is_some_and(|g| g.effects().any(|e| e == Effect::EtherealBody))
    }

    /// Refaz a vida máxima depois de o nível, a árvore ou o que se veste mudarem; `more` é a vida
    /// que entrou. O status de vida multiplica a de classe, nível e peças. Nunca cura.
    pub(crate) fn regrow(&mut self, more: f32) {
        let base = self.life_whole() + self.warding.cut - self.warding.grown + more;
        // As parcelas são inteiras; arredondar impede que vestir e tirar acumule erro de conta.
        let base = (base * 64.0).round() / 64.0;
        let total = base
            * (1.0 + self.bonus.sheet.get(AffixKind::Life))
            * self.bonus.giant()
            * self.deeds_b_life_mult();
        self.warding.grown = total - base;
        let full = base + self.warding.grown;
        let whole = (full * self.pillar_life_mult()).max(1.0);
        self.warding.cut = full - whole;
        self.max_hp = whole - self.warding.traded;
        self.retrade();
    }

    /// Refaz a troca depois de a vida máxima ou as peças mudarem. Nunca enche o escudo.
    pub(crate) fn retrade(&mut self) {
        let whole = self.life_whole();
        let (out, shield) = trade_of(whole, Slot::ALL.into_iter().filter_map(|s| self.worn(s)));
        let shield = shield * (1.0 + self.stat(AffixKind::Ward)) + self.mantle(whole - out);
        self.max_hp = whole - out;
        self.warding.traded = out;
        self.max_ward = shield;
        self.ward = self.ward.min(shield);
        if self.ethereal_body() {
            self.clean_venom();
        }
    }

    pub(crate) fn fill_ward(&mut self) {
        self.ward = self.max_ward;
        self.warding.wait = 0;
        self.warding.rising = false;
    }

    /// Passa um passo da espera ou da volta.
    pub(crate) fn ward_flows(&mut self, events: &mut Vec<Event>) {
        if self.warding.wait > 0 {
            self.warding.wait -= 1;
            if self.warding.wait > 0 {
                return;
            }
        }
        if self.ward >= self.max_ward {
            self.warding.rising = false;
            return;
        }
        if !std::mem::replace(&mut self.warding.rising, true) {
            events.push(Event::WardRising);
        }
        self.ward += self.max_ward * WARD_REFILL / TICK_RATE;
        // A folga cobre os arredondamentos da soma, para não sobrar um passo.
        if self.ward >= self.max_ward - 0.01 {
            self.ward = self.max_ward;
            self.warding.rising = false;
            events.push(Event::WardFull);
        }
    }

    /// Um golpe chegou: o escudo apanha primeiro e a espera recomeça. Devolve o que sobra para a
    /// vida.
    pub(crate) fn soak(&mut self, amount: f32, events: &mut Vec<Event>) -> f32 {
        self.ward_waits_again();
        let held = amount.min(self.ward);
        if held <= 0.0 {
            return amount;
        }
        self.ward -= held;
        if self.ward <= 0.0 {
            events.push(Event::WardBroken);
        }
        amount - held
    }

    fn ward_waits_again(&mut self) {
        self.warding.wait = self.ward_delay();
        self.warding.rising = false;
    }

    /// Paga com vida: sai da vida até sobrar 1, e o resto, do escudo. Nunca derruba.
    pub(crate) fn pay_life(&mut self, cost: f32, events: &mut Vec<Event>) {
        let floor = self.hp.min(1.0);
        let short = (cost - (self.hp - floor)).max(0.0);
        self.hp = (self.hp - cost).max(floor);
        if short > 0.0 {
            // Sem recomeçar a espera, o que ele pagou voltaria na hora.
            let held = self.ward > 0.0;
            self.ward = (self.ward - short).max(0.0);
            self.ward_waits_again();
            if held && self.ward <= 0.0 {
                events.push(Event::WardBroken);
            }
        }
    }
}
