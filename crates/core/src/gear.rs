//! A peça de equipamento: status sorteados e limitados pela raridade.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::blades::EDGE;
use crate::data::{GameData, SwordId};
use crate::lands::Realm;
use crate::loot::{LootDef, Rarity};
use crate::math::Rng;
use crate::workshop::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Slot {
    Helm,
    Glove,
    Belt,
    Boot,
    Ring,
    Amulet,
}

impl Slot {
    pub const ALL: [Self; 6] = [
        Self::Helm,
        Self::Glove,
        Self::Belt,
        Self::Boot,
        Self::Ring,
        Self::Amulet,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Family {
    Wanderer,
    Forge,
    Blood,
    Venom,
}

impl Family {
    pub const ALL: [Self; 4] = [Self::Wanderer, Self::Forge, Self::Blood, Self::Venom];

    pub fn realm(self) -> Option<Realm> {
        match self {
            Self::Wanderer => None,
            Self::Forge => Some(Realm::Forge),
            Self::Blood => Some(Realm::Blood),
            Self::Venom => Some(Realm::Venom),
        }
    }

    pub fn of(realm: Option<Realm>) -> Self {
        match realm {
            None => Self::Wanderer,
            Some(Realm::Forge) => Self::Forge,
            Some(Realm::Blood) => Self::Blood,
            Some(Realm::Venom) => Self::Venom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AffixKind {
    /// Fio: mais dano.
    Edge,
    /// Precisão: chance de crítico.
    Keen,
    /// Peso: mais dano na postura.
    Weight,
    /// Ritmo: o fôlego volta mais rápido.
    Rhythm,
    /// Guarda: menos dano recebido.
    Guard,
    /// Sede: vida por inimigo derrotado.
    Thirst,
    /// Leveza: a esquiva gasta menos fôlego.
    Light,
    Life,
    Breath,
    Mend,
    Luck,
}

impl AffixKind {
    pub const SWORD: [AffixKind; 7] = [
        AffixKind::Edge,
        AffixKind::Keen,
        AffixKind::Weight,
        AffixKind::Rhythm,
        AffixKind::Guard,
        AffixKind::Thirst,
        AffixKind::Light,
    ];
    pub const ALL: [Self; 11] = [
        Self::Edge,
        Self::Keen,
        Self::Weight,
        Self::Rhythm,
        Self::Guard,
        Self::Thirst,
        Self::Light,
        Self::Life,
        Self::Breath,
        Self::Mend,
        Self::Luck,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affix {
    pub kind: AffixKind,
    /// De 1 a 5.
    pub tier: u8,
    pub value: u32,
}

/// O efeito especial das míticas e celestiais.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Effect {
    GhostCut,
    Echo,
    Ruin,
    Harvest,
    LastThread,
    Bastion,
    RedDrop,
    SharpSwap,
    SteelBreath,
    SecondChance,
    LiveStep,
    ThickHide,
    /// A vida vira 1 e o resto, escudo.
    EtherealBody,
}

impl Effect {
    pub const ALL: [Effect; 13] = [
        Effect::GhostCut,
        Effect::Echo,
        Effect::Ruin,
        Effect::Harvest,
        Effect::LastThread,
        Effect::Bastion,
        Self::RedDrop,
        Self::SharpSwap,
        Self::SteelBreath,
        Self::SecondChance,
        Self::LiveStep,
        Self::ThickHide,
        Self::EtherealBody,
    ];

    pub fn of(item: Item) -> &'static [Effect] {
        match item {
            Item::Weapon(_) => &Self::ALL[..6],
            Item::Wear(Slot::Ring, _) => &Self::ALL[6..9],
            Item::Amulet(_) => &Self::ALL[9..],
            Item::Wear(..) => &[],
        }
    }
}

/// As faixas de um status, do tier I ao V.
#[derive(Clone, Debug, Deserialize)]
pub struct AffixDef {
    pub kind: AffixKind,
    pub name: String,
    pub tiers: [(u32, u32); 5],
}

#[derive(Clone, Debug, Deserialize)]
pub struct EffectDef {
    pub kind: Effect,
    pub name: String,
    pub text: String,
}

pub type GearId = u32;

/// O maior valor que um status pode ter. As faixas de `loot.ron` e o jogo salvo seguem o mesmo
/// limite, para o jogo nunca gravar o que depois recusa.
pub const MAX_AFFIX_VALUE: u32 = 100;

/// Os multiplicadores de `origins.ron`, na ordem de `Realm::ALL`.
static ORIGINS: LazyLock<[f32; 3]> = LazyLock::new(|| {
    let text = include_str!("../../../data/origins.ron");
    let (forge, blood, venom) = ron::from_str(text).expect("origins.ron faz parte do programa");
    [forge, blood, venom]
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gear {
    pub id: GearId,
    pub item: Item,
    pub rarity: Rarity,
    pub affixes: Vec<Affix>,
    pub effect: Option<Effect>,
    pub favorite: bool,
    /// O reino em que a peça nasceu. Só as armas do viajante têm; sem ele, a força é a do ferreiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Realm>,
    /// Troca parte da vida máxima por escudo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ethereal: bool,
}

impl Rarity {
    /// O maior tier que um status alcança neste grau.
    pub fn top_tier(self) -> u8 {
        [1, 2, 3, 3, 4, 5, 5][self as usize]
    }

    /// Quantos status uma peça deste grau tem.
    pub fn affixes(self) -> usize {
        [1, 2, 2, 3, 3, 4, 4][self as usize]
    }
}

impl Gear {
    /// Uma peça sem status nem efeito.
    pub fn plain(id: GearId, item: Item, rarity: Rarity) -> Self {
        Gear {
            id,
            item,
            rarity,
            affixes: Vec::new(),
            effect: None,
            favorite: false,
            origin: None,
            ethereal: false,
        }
    }

    pub fn roll(id: GearId, item: Item, rarity: Rarity, loot: &LootDef, rng: &mut Rng) -> Self {
        let mut gear = Gear::plain(id, item, rarity);
        gear.complete(loot, rng);
        // Sorteada só ao nascer, para melhorar a manter como veio. O sorteio é à parte, para não
        // deslocar o das peças seguintes.
        gear.ethereal = gear.may_be_ethereal() && rng.aside().below(3) == 0;
        gear
    }

    /// Só capacete, luva, cinto e bota podem ser etéreos.
    pub(crate) fn may_be_ethereal(&self) -> bool {
        matches!(self.item, Item::Wear(slot, _) if !matches!(slot, Slot::Ring | Slot::Amulet))
    }

    /// Sobe um grau, mantendo o que já tinha. Devolve `false` na celestial.
    pub fn raise(&mut self, loot: &LootDef, rng: &mut Rng) -> bool {
        let Some(next) = self.rarity.next() else {
            return false;
        };
        self.rarity = next;
        self.complete(loot, rng);
        true
    }

    pub fn power(&self, loot: &LootDef) -> f32 {
        let grade = self.rarity as usize;
        match self.item {
            Item::Weapon(_) | Item::Wear(Slot::Amulet, _) => 0.0,
            Item::Wear(slot, _) => loot.wear.powers[slot as usize][grade],
            Item::Amulet(kind) => loot.charm(kind).powers[grade],
        }
    }

    /// Dá à peça o que o grau dela pede e ela ainda não tem.
    fn complete(&mut self, loot: &LootDef, rng: &mut Rng) {
        while self.affixes.len() < self.rarity.affixes() {
            let free: Vec<_> = AffixKind::ALL
                .into_iter()
                .filter(|&kind| match self.item.slot() {
                    None => AffixKind::SWORD.contains(&kind),
                    Some(slot) => loot.wear.affixes[kind as usize].slots.contains(&slot),
                })
                .filter(|&kind| self.affixes.iter().all(|a| a.kind != kind))
                .collect();
            let kind = free[rng.below(free.len())];
            let tier = draw_tier(&loot.odds[self.rarity as usize], rng);
            self.affixes
                .push(draw_value(self.item, kind, tier, loot, rng));
        }
        let effects = Effect::of(self.item);
        if self.rarity >= Rarity::Mythic && self.effect.is_none() && !effects.is_empty() {
            self.effect = Some(effects[rng.below(effects.len())]);
        }
        if self.rarity == Rarity::Celestial && self.affixes.iter().all(|a| a.tier < 5) {
            let at = rng.below(self.affixes.len());
            self.affixes[at] = draw_value(self.item, self.affixes[at].kind, 5, loot, rng);
        }
    }

    /// O valor deste status na peça, ou 0 se ela não o tem.
    pub fn value(&self, kind: AffixKind) -> u32 {
        let found = self.affixes.iter().find(|a| a.kind == kind);
        found.map_or(0, |a| a.value)
    }

    pub fn sword(&self) -> Option<SwordId> {
        match self.item {
            Item::Weapon(id) => Some(id),
            Item::Amulet(_) | Item::Wear(..) => None,
        }
    }

    /// Quanto a peça multiplica o dano da arma, contando o reino em que nasceu e o grau. É o que
    /// decide qual de duas peças da mesma arma é a melhor.
    pub fn strength(&self) -> f32 {
        self.birth() * EDGE[self.rarity as usize]
    }

    /// Quanto o reino em que a peça nasceu multiplica o dano.
    pub(crate) fn birth(&self) -> f32 {
        self.origin.map_or(1.0, |realm| ORIGINS[realm as usize])
    }

    /// Dano por segundo do golpe leve, para comparar armas. 0 se não é arma. `worn` é o dano do que
    /// se veste: ele se soma ao Fio, então pesa em quanto o Fio rende.
    pub fn pace(&self, data: &GameData, worn: f32) -> f32 {
        self.sword().map_or(0.0, |id| {
            let sword = data.sword(id);
            let edge = 1.0 + worn + self.value(AffixKind::Edge) as f32 / 100.0;
            sword.base / sword.light_s * self.strength() * edge
        })
    }
}

fn draw_tier(odds: &[u32; 5], rng: &mut Rng) -> u8 {
    let mut roll = rng.below(100) as u32;
    let mut tier = 1;
    // `GameData::parse` garante que cada linha soma 100.
    for &chance in odds {
        if roll < chance {
            break;
        }
        roll -= chance;
        tier += 1;
    }
    tier
}

fn draw_value(item: Item, kind: AffixKind, tier: u8, loot: &LootDef, rng: &mut Rng) -> Affix {
    let tiers = match item.slot() {
        None => &loot.affixes[kind as usize].tiers,
        Some(_) => &loot.wear.affixes[kind as usize].tiers,
    };
    let (low, high) = tiers[tier as usize - 1];
    let value = low + rng.below((high - low + 1) as usize) as u32;
    Affix { kind, tier, value }
}

/// O que muda ao trocar a peça atual pela nova.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// Diferença de dano por segundo, em %. 0 se não há com o que comparar.
    pub pace: i32,
    /// Cada status de uma das duas peças: tipo, valor na nova e na atual.
    pub rows: Vec<(AffixKind, u32, u32)>,
}

pub fn compare(new: &Gear, old: Option<&Gear>, data: &GameData, worn: f32) -> Comparison {
    let now = new.pace(data, worn);
    let before = old.map_or(0.0, |gear| gear.pace(data, worn));
    let pace = if now > 0.0 && before > 0.0 {
        ((now / before - 1.0) * 100.0).round() as i32
    } else {
        0
    };
    let rows = AffixKind::ALL
        .into_iter()
        .map(|kind| {
            (
                kind,
                new.value(kind),
                old.map_or(0, |gear| gear.value(kind)),
            )
        })
        .filter(|&(_, new, old)| new > 0 || old > 0)
        .collect();
    Comparison { pace, rows }
}
