//! Os orbes da Forja, o que cabe em cada peça e as chances antes de gastar.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::gear::{Affix, AffixKind, Effect, Family, Gear, GearId, Side, Spot};
use crate::loot::{LootDef, Rarity};
use crate::math::Rng;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrbKind {
    Chance,
    Growth,
    Measure,
    Void,
    Ether,
    Temper,
    Seal,
    Soul,
    Curse,
    Essence(Family),
}

use OrbKind::*;

impl OrbKind {
    pub const ALL: [Self; 13] = [
        Chance,
        Growth,
        Measure,
        Void,
        Ether,
        Temper,
        Seal,
        Soul,
        Curse,
        Essence(Family::Wanderer),
        Essence(Family::Forge),
        Essence(Family::Blood),
        Essence(Family::Venom),
    ];

    pub(crate) fn index(self) -> usize {
        Self::ALL.iter().position(|&k| k == self).unwrap()
    }

    pub(crate) fn simple(rng: &mut Rng) -> Self {
        [Chance, Chance, Growth, Measure][rng.below(4)]
    }

    pub(crate) fn strong(rng: &mut Rng) -> Self {
        [Void, Ether, Temper, Seal][rng.below(4)]
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct OrbDef {
    pub kind: OrbKind,
    pub name: String,
    pub text: String,
    pub price: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pouch([u32; OrbKind::ALL.len()]);

impl Pouch {
    pub fn count(&self, kind: OrbKind) -> u32 {
        self.0[kind.index()]
    }

    pub fn add(&mut self, kind: OrbKind, n: u32) {
        self.0[kind.index()] = self.count(kind).saturating_add(n);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrbChange {
    pub before: Gear,
    pub after: Gear,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outcome {
    pub kind: AffixKind,
    pub tier: u8,
    pub chance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrbRefusal {
    None,
    Cursed,
    NoRoom,
    NothingToTake,
    NothingChanges,
    TopTier,
    NotArmor,
    NoEffect,
    WrongPiece,
    NeedsChoice,
}

impl fmt::Display for OrbRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "Você não tem esse orbe.",
            Self::Cursed => "A peça está amaldiçoada.",
            Self::NoRoom => "Não há espaço para esse status.",
            Self::NothingToTake => "Não há status livre para tirar.",
            Self::NothingChanges => "Esse orbe não mudaria nada.",
            Self::TopTier => "Os status livres já estão no limite.",
            Self::NotArmor => "Só em capacete, luva, cinto ou bota.",
            Self::NoEffect => "A peça não tem efeito para trocar.",
            Self::WrongPiece => "Não serve para essa peça.",
            Self::NeedsChoice => "Escolha um status.",
        })
    }
}

fn pair(family: Family) -> [AffixKind; 2] {
    use AffixKind::*;
    match family {
        Family::Wanderer => [Haste, Skill],
        Family::Forge => [Fire, Burn],
        Family::Blood => [Blood, Cruel],
        Family::Venom => [Venom, Poison],
    }
}

fn free(g: &Gear) -> impl Iterator<Item = &Affix> {
    g.affixes.iter().filter(|a| Some(a.kind) != g.sealed)
}

fn can_vary(g: &Gear, a: &Affix, loot: &LootDef) -> bool {
    let (low, high, _) = g.range(a.kind, a.tier, loot);
    low != high
}

fn essence_fits(g: &Gear, family: Family, k: AffixKind, loot: &LootDef) -> Result<(), OrbRefusal> {
    let spots = &loot.affixes[k as usize].spots;
    if !pair(family).contains(&k) || !spots.contains(&Spot::of(g.item)) {
        return Err(OrbRefusal::WrongPiece);
    }
    let mut open = free(g);
    let Some(first) = open.next() else {
        return Err(OrbRefusal::NoRoom);
    };
    let mut kept = g.clone();
    kept.affixes.retain(|a| Some(a.kind) == g.sealed);
    if g.sealed == Some(k) || kept.room(k.side()) == 0 {
        return Err(OrbRefusal::NoRoom);
    }
    if open.next().is_none()
        && first.kind == k
        && first.tier == g.top_tier()
        && !can_vary(g, first, loot)
        && first.value == g.range(k, first.tier, loot).0
    {
        return Err(OrbRefusal::NothingChanges);
    }
    Ok(())
}

fn fits(
    g: &Gear,
    orb: OrbKind,
    choice: Option<AffixKind>,
    loot: &LootDef,
) -> Result<(), OrbRefusal> {
    use OrbRefusal as Refusal;
    let empty = free(g).next().is_none();
    match orb {
        Chance if empty => Err(Refusal::NothingChanges),
        Growth if g.pool(loot).is_empty() => Err(Refusal::NoRoom),
        Measure if !free(g).any(|a| can_vary(g, a, loot)) => Err(Refusal::NothingChanges),
        Void if empty => Err(Refusal::NothingToTake),
        Ether if !g.may_be_ethereal() => Err(Refusal::NotArmor),
        Temper if !free(g).any(|a| a.tier < g.top_tier()) => Err(Refusal::TopTier),
        Seal => match choice {
            _ if g.affixes.is_empty() => Err(Refusal::NothingToTake),
            None if empty => Err(Refusal::NothingChanges),
            None => Err(Refusal::NeedsChoice),
            Some(k) if !g.affixes.iter().any(|a| a.kind == k) => Err(Refusal::WrongPiece),
            Some(_) if choice == g.sealed => Err(Refusal::NothingChanges),
            Some(_) => Ok(()),
        },
        // Sem status solto nem efeito possível, nenhum dos quatro resultados mudaria nada.
        Curse if empty && Effect::of(g.item).is_empty() => Err(Refusal::NothingChanges),
        Soul if g.rarity < Rarity::Mythic || g.effect.is_none() => Err(Refusal::NoEffect),
        Essence(family) => {
            if let Some(k) = choice {
                return essence_fits(g, family, k, loot);
            }
            let options = pair(family).map(|k| essence_fits(g, family, k, loot));
            if options.iter().any(Result::is_ok) {
                Err(Refusal::NeedsChoice)
            } else {
                options
                    .into_iter()
                    .find(|r| *r != Err(Refusal::WrongPiece))
                    .unwrap_or(Err(Refusal::WrongPiece))
            }
        }
        _ => Ok(()),
    }
}

impl World {
    pub fn buy_orb(&mut self, orb: OrbKind) -> bool {
        let Some(price) = self.data.orb(orb).price else {
            return false;
        };
        let p = &mut self.player;
        if p.workshop.fragments < price || p.orbs.count(orb) == u32::MAX {
            return false;
        }
        p.workshop.fragments -= price;
        p.orbs.add(orb, 1);
        true
    }

    pub fn orb_choices(&self, orb: OrbKind, target: GearId) -> Vec<AffixKind> {
        let Some(g) = self.player.gear_by(target) else {
            return vec![];
        };
        if g.cursed {
            return vec![];
        }
        match orb {
            Seal => g.affixes.iter().map(|a| a.kind).collect(),
            Essence(f) => pair(f)
                .into_iter()
                .filter(|&k| essence_fits(g, f, k, &self.data.loot).is_ok())
                .collect(),
            _ => vec![],
        }
    }

    pub fn orb_fits(
        &self,
        orb: OrbKind,
        target: GearId,
        choice: Option<AffixKind>,
    ) -> Result<(), OrbRefusal> {
        let g = self.player.gear_by(target).ok_or(OrbRefusal::WrongPiece)?;
        if g.cursed {
            return Err(OrbRefusal::Cursed);
        }
        if self.player.orbs.count(orb) == 0 {
            return Err(OrbRefusal::None);
        }
        fits(g, orb, choice, &self.data.loot)
    }

    /// Se o orbe serviria à peça, tendo ou não um na bolsa. A tela diz o motivo antes da compra.
    pub fn orb_would_fit(
        &self,
        orb: OrbKind,
        target: GearId,
        choice: Option<AffixKind>,
    ) -> Result<(), OrbRefusal> {
        let g = self.player.gear_by(target).ok_or(OrbRefusal::WrongPiece)?;
        if g.cursed {
            return Err(OrbRefusal::Cursed);
        }
        fits(g, orb, choice, &self.data.loot)
    }

    pub fn use_orb(
        &mut self,
        orb: OrbKind,
        target: GearId,
        choice: Option<AffixKind>,
    ) -> Result<OrbChange, OrbRefusal> {
        self.orb_fits(orb, target, choice)?;
        let p = &mut self.player;
        let g = p.gear.iter_mut().find(|g| g.id == target).unwrap();
        let before = g.clone();
        change(g, orb, choice, &self.data.loot, &mut p.dice);
        let after = g.clone();
        p.orbs.0[orb.index()] -= 1;
        if p.held_gear() == Some(target) && before.effect != after.effect {
            p.end_relic();
        }
        if p.wears(target) || p.in_hand(target) {
            p.dress(&self.data);
        }
        Ok(OrbChange { before, after })
    }
}

fn other_effect(g: &Gear, rng: &mut Rng) -> Effect {
    let choices: Vec<_> = Effect::of(g.item)
        .iter()
        .copied()
        .filter(|&e| Some(e) != g.effect)
        .collect();
    choices[rng.below(choices.len())]
}

fn pick(g: &Gear, rng: &mut Rng, eligible: impl Fn(&Affix) -> bool) -> Option<usize> {
    let mut choices = g
        .affixes
        .iter()
        .enumerate()
        .filter(|(_, a)| Some(a.kind) != g.sealed && eligible(a));
    let count = choices.clone().count();
    if count == 0 {
        return None;
    }
    choices.nth(rng.below(count)).map(|(i, _)| i)
}

/// O tier a que a maldição leva um status que está em `tier`.
pub fn curse_tier(g: &Gear, tier: u8) -> u8 {
    (crate::gear::level_tier(g.level).max(tier) + 1).min(6)
}

fn reroll(g: &mut Gear, guaranteed: Option<AffixKind>, loot: &LootDef, rng: &mut Rng) {
    let n = g.affixes.len();
    g.affixes.retain(|a| Some(a.kind) == g.sealed);
    if let Some(k) = guaranteed {
        g.affixes.push(g.draw(k, g.top_tier(), loot, rng));
    }
    g.fill(n, loot, rng);
    if g.rarity == Rarity::Celestial
        && g.affixes.iter().all(|a| a.tier < g.top_tier())
        && let Some(i) = pick(g, rng, |_| true)
    {
        g.affixes[i] = g.draw(g.affixes[i].kind, g.top_tier(), loot, rng);
    }
}

fn change(g: &mut Gear, orb: OrbKind, choice: Option<AffixKind>, loot: &LootDef, rng: &mut Rng) {
    match orb {
        Chance => reroll(g, None, loot, rng),
        Essence(_) => reroll(g, choice, loot, rng),
        Growth => g.fill(g.affixes.len() + 1, loot, rng),
        Measure => {
            // A recusa já descartou as peças sem nenhum outro valor possível.
            let old = g.affixes.clone();
            while g.affixes == old {
                for (i, a) in old.iter().enumerate() {
                    if Some(a.kind) != g.sealed {
                        g.affixes[i] = g.draw(a.kind, a.tier, loot, rng);
                    }
                }
            }
        }
        Void => {
            let i = pick(g, rng, |_| true).unwrap();
            g.affixes.remove(i);
        }
        Ether => g.ethereal = !g.ethereal,
        Temper => {
            let i = pick(g, rng, |a| a.tier < g.top_tier()).unwrap();
            let a = g.affixes[i];
            g.affixes[i] = g.draw(a.kind, a.tier + 1, loot, rng);
        }
        Seal => {
            g.sealed = choice;
            return;
        }
        Soul => g.effect = Some(other_effect(g, rng)),
        Curse => {
            g.cursed = true;
            match rng.below(4) {
                0 => {}
                1 => reroll(g, None, loot, rng),
                3 if !Effect::of(g.item).is_empty() => g.extra = Some(other_effect(g, rng)),
                _ => {
                    if let Some(i) = pick(g, rng, |_| true) {
                        g.affixes[i] = g.draw(g.affixes[i].kind, curse_tier(g, g.affixes[i].tier), loot, rng);
                    }
                }
            }
        }
    }
    g.sealed = None;
}

// Dentro de um lado, status de mesmo peso têm exatamente a mesma chance.
// Basta percorrer as sequências de grupos, em vez das de até 30 status.
struct Group {
    side: Side,
    weight: u32,
    kinds: Vec<AffixKind>,
    remaining: usize,
    expected: f64,
}

fn draws(groups: &mut [Group], room: &mut [usize; 2], n: usize, probability: f64) {
    if n == 0 {
        return;
    }
    let tickets = |group: &Group| group.weight as usize * group.remaining;
    let total: usize = groups
        .iter()
        .filter(|g| room[g.side as usize] > 0)
        .map(tickets)
        .sum();
    for i in 0..groups.len() {
        let side = groups[i].side as usize;
        if room[side] == 0 || groups[i].remaining == 0 {
            continue;
        }
        let chance = probability * tickets(&groups[i]) as f64 / total as f64;
        groups[i].expected += chance;
        groups[i].remaining -= 1;
        room[side] -= 1;
        draws(groups, room, n - 1, chance);
        room[side] += 1;
        groups[i].remaining += 1;
    }
}

#[derive(Default)]
struct Chances {
    probability: [f64; 30],
    tier: [u8; 30],
}

impl Chances {
    fn add(&mut self, kind: AffixKind, tier: u8, chance: f64) {
        let i = kind as usize;
        self.probability[i] += chance;
        self.tier[i] = self.tier[i].max(tier);
    }

    fn fill(&mut self, g: &Gear, loot: &LootDef, n: usize, chance: f64) {
        let mut groups: Vec<Group> = vec![];
        for (k, weight) in g.pool(loot) {
            let side = k.side();
            if let Some(group) = groups
                .iter_mut()
                .find(|b| b.side == side && b.weight == weight)
            {
                group.kinds.push(k);
                group.remaining += 1;
            } else {
                groups.push(Group {
                    side,
                    weight,
                    kinds: vec![k],
                    remaining: 1,
                    expected: 0.,
                });
            }
        }
        let mut room = [g.room(Side::Force), g.room(Side::Way)];
        draws(&mut groups, &mut room, n, chance);
        for group in groups {
            let each = group.expected / group.kinds.len() as f64;
            for kind in group.kinds {
                self.add(kind, g.top_tier(), each);
            }
        }
    }

    fn reroll(&mut self, g: &Gear, loot: &LootDef, guaranteed: Option<AffixKind>, chance: f64) {
        let mut kept = g.clone();
        kept.affixes.retain(|a| Some(a.kind) == g.sealed);
        if let Some(k) = guaranteed {
            kept.affixes.push(Affix {
                kind: k,
                tier: g.top_tier(),
                value: 0,
            });
        }
        for a in &kept.affixes {
            self.add(a.kind, a.tier, chance);
        }
        self.fill(&kept, loot, g.affixes.len() - kept.affixes.len(), chance);
    }

    fn list(self) -> Vec<Outcome> {
        AffixKind::ALL
            .into_iter()
            .filter_map(|kind| {
                let i = kind as usize;
                let chance = self.probability[i] as f32;
                (chance > 0.).then_some(Outcome {
                    kind,
                    tier: self.tier[i],
                    chance,
                })
            })
            .collect()
    }
}

impl World {
    /// Antes da escolha da essência, dá o mesmo peso a cada opção disponível.
    pub fn outcomes(&self, orb: OrbKind, target: GearId) -> Vec<Outcome> {
        self.outcomes_for(orb, target, None)
    }

    /// A chance de cada status ficar na peça, mesmo antes de comprar o orbe.
    pub fn outcomes_for(
        &self,
        orb: OrbKind,
        target: GearId,
        choice: Option<AffixKind>,
    ) -> Vec<Outcome> {
        let Some(g) = self.player.gear_by(target) else {
            return vec![];
        };
        let loot = &self.data.loot;
        if g.cursed
            || !matches!(
                fits(g, orb, choice, loot),
                Ok(()) | Err(OrbRefusal::NeedsChoice)
            )
        {
            return vec![];
        }
        let mut odds = Chances::default();
        match orb {
            Chance => odds.reroll(g, loot, None, 1.),
            Essence(_) => {
                let options = choice.map_or_else(|| self.orb_choices(orb, target), |k| vec![k]);
                let chance = 1. / options.len() as f64;
                for k in options {
                    odds.reroll(g, loot, Some(k), chance);
                }
            }
            _ => {
                let count = free(g).count();
                for a in &g.affixes {
                    let open = Some(a.kind) != g.sealed;
                    let tier = match orb {
                        Curse if open => curse_tier(g, a.tier),
                        Temper if open && a.tier < g.top_tier() => a.tier + 1,
                        _ => a.tier,
                    };
                    let chance = match orb {
                        Void if open => 1. - 1. / count as f64,
                        Curse => 0.75,
                        _ => 1.,
                    };
                    odds.add(a.kind, tier, chance);
                }
                if orb == Growth {
                    odds.fill(g, loot, 1, 1.);
                } else if orb == Curse {
                    odds.reroll(g, loot, None, 0.25);
                }
            }
        }
        odds.list()
    }
}
