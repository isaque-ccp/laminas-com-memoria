//! A peça de equipamento: os espaços, os status sorteados neles e os efeitos.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::blades::EDGE;
use crate::data::{GameData, SwordId};
use crate::lands::Realm;
use crate::loot::{LootDef, Rarity};
use crate::stats::Sheet;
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

    pub(crate) fn draw(rng: &mut Rng) -> Self {
        Self::ALL[rng.below(Self::ALL.len())]
    }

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

/// O lado do status. Cada peça tem, no máximo, metade dos espaços de cada um.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// Quanto se fere e quanto se aguenta.
    Force,
    /// Como se luta.
    Way,
}

/// Os 30 status, na ordem do desenho: os de Força e depois os de Jeito.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AffixKind {
    // Força
    Edge,
    Fire,
    Venom,
    Blood,
    Skill,
    Weight,
    Life,
    Ward,
    Mana,
    Breath,
    Guard,
    // Jeito
    Keen,
    Cruel,
    Haste,
    Burn,
    Poison,
    Bleed,
    Linger,
    Area,
    ManaHit,
    LifeHit,
    Thirst,
    Mend,
    FireRes,
    BloodRes,
    VenomRes,
    Rhythm,
    Light,
    Stride,
    Luck,
}

impl AffixKind {
    pub const ALL: [Self; 30] = [
        Self::Edge,
        Self::Fire,
        Self::Venom,
        Self::Blood,
        Self::Skill,
        Self::Weight,
        Self::Life,
        Self::Ward,
        Self::Mana,
        Self::Breath,
        Self::Guard,
        Self::Keen,
        Self::Cruel,
        Self::Haste,
        Self::Burn,
        Self::Poison,
        Self::Bleed,
        Self::Linger,
        Self::Area,
        Self::ManaHit,
        Self::LifeHit,
        Self::Thirst,
        Self::Mend,
        Self::FireRes,
        Self::BloodRes,
        Self::VenomRes,
        Self::Rhythm,
        Self::Light,
        Self::Stride,
        Self::Luck,
    ];

    pub fn side(self) -> Side {
        if (self as usize) < Self::Keen as usize {
            Side::Force
        } else {
            Side::Way
        }
    }

    /// Mana e fôlego são pontos; o resto é porcentagem.
    pub fn flat(self) -> bool {
        matches!(self, Self::Mana | Self::Breath)
    }

    /// Um valor em décimos na medida do combate: 130 é 0,13 em porcentagem e 13 em pontos.
    pub(crate) fn amount(self, value: u32) -> f32 {
        value as f32 / if self.flat() { 10.0 } else { 1000.0 }
    }
}

/// Para onde os status de uma peça puxam: Andarilho, Forja, Sangue e Veneno.
fn pulls(realm: Option<Realm>) -> &'static [AffixKind] {
    use AffixKind::*;
    match realm {
        None => &[Haste, Breath, Luck, Stride],
        Some(Realm::Forge) => &[Fire, Burn, Weight, Guard, FireRes],
        Some(Realm::Blood) => &[Blood, Bleed, Keen, Cruel, LifeHit, BloodRes],
        Some(Realm::Venom) => &[Venom, Poison, Linger, Mana, VenomRes],
    }
}

/// Quanto um status do reino pesa no sorteio, contra 1 dos outros.
const PULL: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Affix {
    pub kind: AffixKind,
    /// De 1 a 5; o VI só vem da maldição.
    pub tier: u8,
    /// Em décimos: 13% é 130 e 7 de mana é 70.
    pub value: u32,
}

impl Affix {
    /// O valor na medida do combate: 0,13 para 13% e 7 para 7 de mana.
    pub fn amount(&self) -> f32 {
        self.kind.amount(self.value)
    }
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

/// Onde um status pode nascer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Spot {
    Weapon,
    Slot(Slot),
}

impl Spot {
    pub fn of(item: Item) -> Self {
        item.slot().map_or(Self::Weapon, Self::Slot)
    }
}

/// Um status: o nome, o que faz, onde nasce e as faixas do tier I ao V em armadura, anel e amuleto,
/// em porcentagem ou pontos.
#[derive(Clone, Debug, Deserialize)]
pub struct AffixDef {
    pub kind: AffixKind,
    pub name: String,
    pub text: String,
    pub tiers: [(f32, f32); 5],
    pub spots: Vec<Spot>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EffectDef {
    pub kind: Effect,
    pub name: String,
    pub text: String,
}

pub type GearId = u32;

/// O maior valor que um status pode ter, em décimos. As faixas de `loot.ron` e o jogo salvo seguem o
/// mesmo limite, para o jogo nunca gravar o que depois recusa.
pub const MAX_AFFIX_VALUE: u32 = 1000;

/// Quanto o tier VI passa do maior valor do tier V.
pub const CURSE_REACH: f32 = 1.3;

/// Quanto os status de uma arma valem a mais que os das outras peças.
pub const WEAPON_WORTH: f32 = 2.0;

pub fn level_tier(level: u32) -> u8 {
    match level {
        ..=4 => 1,
        5..=9 => 2,
        10..=17 => 3,
        18..=25 => 4,
        _ => 5,
    }
}

static ORIGINS: LazyLock<Vec<(u32, f32, f32)>> = LazyLock::new(|| {
    ron::from_str(include_str!("../../../data/origins.ron")).expect("curvas das armas")
});

fn curve(level: u32, themed: bool) -> f32 {
    let value = |(_, theme, smith)| if themed { theme } else { smith };
    let mut prev = ORIGINS[0];
    for &next in &ORIGINS[1..] {
        if level < next.0 {
            let t = level.saturating_sub(prev.0) as f32 / (next.0 - prev.0) as f32;
            return value(prev) + t * (value(next) - value(prev));
        }
        prev = next;
    }
    value(prev)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gear {
    pub id: GearId,
    #[serde(default)]
    pub level: u32,
    /// Arma de missão da versão 8, que conserva a força original.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ancient: bool,
    pub item: Item,
    pub rarity: Rarity,
    pub affixes: Vec<Affix>,
    pub effect: Option<Effect>,
    pub favorite: bool,
    /// Tema sorteado para a arma do viajante. Sem reino, ela usa a curva do ferreiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Realm>,
    /// Troca parte da vida máxima por escudo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ethereal: bool,
    /// O status que o próximo orbe não muda.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<AffixKind>,
    /// Amaldiçoada: nada mais muda nela.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cursed: bool,
    /// O segundo efeito, que só a maldição dá.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra: Option<Effect>,
}

impl Rarity {
    /// O maior tier que um status alcança neste grau.
    pub fn top_tier(self) -> u8 {
        [1, 2, 3, 3, 4, 5, 5][self as usize]
    }

    /// Quantos espaços de status uma peça deste grau tem.
    pub fn spaces(self) -> usize {
        [1, 2, 3, 4, 5, 6, 6][self as usize]
    }
}

impl Gear {
    pub fn top_tier(&self) -> u8 {
        self.rarity.top_tier().min(level_tier(self.level))
    }

    /// Uma peça sem status nem efeito.
    pub fn plain(id: GearId, item: Item, rarity: Rarity) -> Self {
        Gear {
            id,
            level: item.realm().map_or(1, Realm::level),
            ancient: false,
            item,
            rarity,
            affixes: Vec::new(),
            effect: None,
            favorite: false,
            origin: None,
            ethereal: false,
            sealed: None,
            cursed: false,
            extra: None,
        }
    }

    pub fn roll(id: GearId, item: Item, rarity: Rarity, loot: &LootDef, rng: &mut Rng) -> Self {
        Gear::roll_born(id, item, rarity, None, item.realm().map_or(1, Realm::level), loot, rng)
    }

    /// O mesmo, para uma arma do viajante que nasce em um reino: os status já puxam para ele.
    pub(crate) fn roll_born(
        id: GearId,
        item: Item,
        rarity: Rarity,
        origin: Option<Realm>,
        level: u32,
        loot: &LootDef,
        rng: &mut Rng,
    ) -> Self {
        let mut gear = Gear::plain(id, item, rarity);
        gear.origin = origin;
        gear.level = level;
        // Sorteada só ao nascer, para melhorar a manter como veio, e antes dos status, porque o
        // escudo máximo só entra em peça etérea. O sorteio é à parte, para não deslocar o resto.
        gear.ethereal = gear.may_be_ethereal() && rng.aside().below(3) == 0;
        // Da rara para cima, metade nasce com um espaço vazio.
        let empty = rarity >= Rarity::Rare && rng.below(2) == 0;
        gear.fill(rarity.spaces() - usize::from(empty), loot, rng);
        gear.finish(loot, rng);
        gear
    }

    /// Só capacete, luva, cinto e bota podem ser etéreos.
    pub(crate) fn may_be_ethereal(&self) -> bool {
        matches!(self.item, Item::Wear(slot, _) if !matches!(slot, Slot::Ring | Slot::Amulet))
    }

    /// Sobe um grau, mantendo o que já tinha. O espaço novo fica vazio. Recusa celestiais e amaldiçoadas.
    pub fn raise(&mut self, loot: &LootDef, rng: &mut Rng) -> bool {
        if self.cursed {
            return false;
        }
        let Some(next) = self.rarity.next() else {
            return false;
        };
        self.rarity = next;
        self.finish(loot, rng);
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

    /// O reino da peça: o da família ou do amuleto e, nas armas, o da espada. Nas do viajante,
    /// vale o tema sorteado.
    pub fn realm(&self) -> Option<Realm> {
        self.origin.or(self.item.realm())
    }

    /// Os efeitos que a peça liga: o dela e o que a maldição acrescentou.
    pub fn effects(&self) -> impl Iterator<Item = Effect> + use<> {
        self.effect.into_iter().chain(self.extra)
    }

    /// Quantos espaços vazios este lado ainda aceita. Cada lado vai até metade, arredondada para cima.
    pub fn room(&self, side: Side) -> usize {
        let spaces = self.rarity.spaces();
        let taken = self.affixes.iter().filter(|a| a.kind.side() == side);
        let free = spaces.saturating_sub(self.affixes.len());
        free.min(spaces.div_ceil(2).saturating_sub(taken.count()))
    }

    /// Os status que cabem agora em um espaço vazio, cada um com o seu peso no sorteio.
    pub fn pool(&self, loot: &LootDef) -> Vec<(AffixKind, u32)> {
        let spot = Spot::of(self.item);
        let pulls = pulls(self.realm());
        AffixKind::ALL
            .into_iter()
            .filter(|&kind| loot.affixes[kind as usize].spots.contains(&spot))
            .filter(|&kind| kind != AffixKind::Ward || self.ethereal)
            .filter(|&kind| self.affixes.iter().all(|a| a.kind != kind))
            .filter(|&kind| self.room(kind.side()) > 0)
            .map(|kind| (kind, if pulls.contains(&kind) { PULL } else { 1 }))
            .collect()
    }

    /// Sorteia o valor de um status neste tier. Na arma, vale o dobro.
    pub fn draw(&self, kind: AffixKind, tier: u8, loot: &LootDef, rng: &mut Rng) -> Affix {
        let (low, high, step) = self.range(kind, tier, loot);
        let value = low + step * rng.below(((high - low) / step + 1) as usize) as u32;
        Affix { kind, tier, value }
    }

    pub fn range(&self, kind: AffixKind, tier: u8, loot: &LootDef) -> (u32, u32, u32) {
        let tiers = &loot.affixes[kind as usize].tiers;
        let (low, high) = match tiers.get((tier as usize).wrapping_sub(1)) {
            Some(&range) => range,
            None => (tiers[4].1 * CURSE_REACH, tiers[4].1 * CURSE_REACH),
        };
        let worth = if self.item.slot().is_none() {
            WEAPON_WORTH
        } else {
            1.0
        };
        let tenths = |v: f32| (v * worth * 10.0).round() as u32;
        let (low, high) = (tenths(low), tenths(high));
        // De um em um, menos nas faixas com décimos, como a da vida por acerto.
        let step = if low % 10 == 0 && high % 10 == 0 {
            10
        } else {
            1
        };
        (low, high, step)
    }

    /// Sorteia status nos espaços vazios até a peça ter `count`.
    pub(crate) fn fill(&mut self, count: usize, loot: &LootDef, rng: &mut Rng) {
        while self.affixes.len() < count {
            let pool = self.pool(loot);
            let total: u32 = pool.iter().map(|p| p.1).sum();
            if total == 0 {
                break;
            }
            let mut roll = rng.below(total as usize) as u32;
            let found = pool.into_iter().find(|&(_, weight)| {
                let here = roll < weight;
                roll = roll.saturating_sub(weight);
                here
            });
            let Some((kind, _)) = found else {
                break;
            };
            let tier = draw_tier(&loot.odds[self.rarity as usize], rng).min(self.top_tier());
            let affix = self.draw(kind, tier, loot, rng);
            self.affixes.push(affix);
        }
    }

    /// O que o grau dá além dos espaços: o efeito das míticas e o tier garantido da celestial.
    fn finish(&mut self, loot: &LootDef, rng: &mut Rng) {
        let effects = Effect::of(self.item);
        if self.rarity >= Rarity::Mythic && self.effect.is_none() && !effects.is_empty() {
            self.effect = Some(effects[rng.below(effects.len())]);
        }
        let short = self.affixes.iter().all(|a| a.tier < self.top_tier());
        if self.rarity == Rarity::Celestial && short && !self.affixes.is_empty() {
            let at = rng.below(self.affixes.len());
            self.affixes[at] = self.draw(self.affixes[at].kind, self.top_tier(), loot, rng);
        }
    }

    /// O valor deste status na peça, em décimos, ou 0 se ela não o tem.
    pub fn value(&self, kind: AffixKind) -> u32 {
        let found = self.affixes.iter().find(|a| a.kind == kind);
        found.map_or(0, |a| a.value)
    }

    /// O mesmo, na medida do combate.
    pub fn amount(&self, kind: AffixKind) -> f32 {
        kind.amount(self.value(kind))
    }

    pub fn sword(&self) -> Option<SwordId> {
        match self.item {
            Item::Weapon(id) => Some(id),
            Item::Amulet(_) | Item::Wear(..) => None,
        }
    }

    /// Quanto a peça multiplica o dano da arma, contando o nível e o grau. É o que
    /// decide qual de duas peças da mesma arma é a melhor.
    pub fn strength(&self) -> f32 {
        self.birth() * EDGE[self.rarity as usize]
    }

    /// A base de cada arma já inclui a força do nível de casa.
    pub(crate) fn birth(&self) -> f32 {
        let Some(id) = self.sword() else { return 1.0 };
        if self.origin.is_some() {
            return curve(self.level, true);
        }
        if let Some(realm) = id.realm() {
            return curve(self.level, true) / curve(realm.level(), true);
        }
        let home = match id {
            SwordId::LuaPartida => 8,
            SwordId::EspinhoDaRainha => 18,
            _ => 1,
        };
        if self.ancient { 1.0 } else { curve(self.level, false) / curve(home, false) }
    }

    /// Dano por segundo do golpe leve, para comparar armas, com a velocidade e a média dos críticos. 0
    /// se não é arma. `worn` é o que se veste: soma aos status da arma, então pesa no quanto eles rendem.
    pub fn pace(&self, data: &GameData, worn: impl Into<Sheet>) -> f32 {
        self.sword().map_or(0.0, |id| {
            let sword = data.sword(id);
            let mut sheet = worn.into();
            for a in &self.affixes {
                sheet.add(a.kind, a.amount());
            }
            let edge = 1.0 + sheet.get(AffixKind::Edge);
            let haste = 1.0 + sheet.get(AffixKind::Haste);
            let crit = 1.0 + sheet.get(AffixKind::Keen) * (1.0 + sheet.get(AffixKind::Cruel));
            sword.base / sword.light_s * self.strength() * edge * haste * crit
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

/// O que muda ao trocar a peça atual pela nova.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// Diferença de dano por segundo, em %. 0 se não há com o que comparar.
    pub pace: i32,
    /// Cada status de uma das duas peças: tipo, valor na nova e na atual, em décimos.
    pub rows: Vec<(AffixKind, u32, u32)>,
}

pub fn compare(new: &Gear, old: Option<&Gear>, data: &GameData, worn: impl Into<Sheet>) -> Comparison {
    let worn = worn.into();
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
