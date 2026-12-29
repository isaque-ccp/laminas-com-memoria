//! A Forja das Memórias. As melhorias e os favoritos pertencem ao personagem.
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::data::SwordId;
use crate::gear::{Family, GearId, Slot};
use crate::lands::Realm;
use crate::loot::{CharmKind, Rarity};
use crate::player::Player;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Item {
    Weapon(SwordId),
    Amulet(CharmKind),
    Wear(Slot, Family),
}

impl Item {
    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::Weapon(_) => None,
            Self::Amulet(_) => Some(Slot::Amulet),
            Self::Wear(slot, _) => Some(slot),
        }
    }

    pub fn realm(self) -> Option<Realm> {
        match self {
            Self::Weapon(id) => id.realm(),
            Self::Amulet(kind) => Some(kind.realm()),
            Self::Wear(_, family) => family.realm(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workshop {
    pub fragments: u32,
    pub fortune: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Salvage {
    pub copies: u32,
    pub fragments: u32,
}

pub type Piece = GearId;

impl Rarity {
    pub fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }

    pub fn coin_bonus(self) -> u32 {
        [50, 75, 100, 125, 150, 200, 250][self as usize]
    }

    pub fn value(self) -> u32 {
        [1, 3, 10, 30, 100, 350, 1000][self as usize]
    }
}

impl Player {
    pub fn collection(&self) -> Vec<Item> {
        self.owned
            .iter()
            .copied()
            .map(Item::Weapon)
            .chain(
                CharmKind::ALL
                    .into_iter()
                    .filter(|&k| self.current(Item::Amulet(k)).is_some())
                    .map(Item::Amulet),
            )
            .collect()
    }

    /// Quantas tem, por grau.
    pub fn stock(&self, item: Item) -> [u32; 7] {
        let mut stock = [0; 7];
        for g in self.gear.iter().filter(|g| g.item == item) {
            stock[g.rarity as usize] += 1;
        }
        stock
    }

    /// A arma em uso ou a peça de maior grau deste tipo.
    pub fn current(&self, item: Item) -> Option<Piece> {
        match item {
            Item::Weapon(id) => self.gear_of(id),
            _ => self
                .gear
                .iter()
                .filter(|g| g.item == item)
                .min_by_key(|g| std::cmp::Reverse(g.rarity)),
        }
        .map(|g| g.id)
    }

    pub fn favorite(&self, piece: Piece) -> bool {
        self.gear_by(piece).is_some_and(|g| g.favorite)
    }

    pub fn toggle_favorite(&mut self, piece: Piece) {
        if let Some(gear) = self.gear.iter_mut().find(|g| g.id == piece) {
            gear.favorite = !gear.favorite;
        }
    }

    /// Se esta peça de arma está em uma das mãos.
    pub fn in_hand(&self, id: GearId) -> bool {
        self.hands().contains(&Some(id))
    }

    /// As peças das duas mãos, para comparar com muitas peças sem procurar a cada uma.
    fn hands(&self) -> [Option<GearId>; 2] {
        self.equipped
            .map(|s| s.and_then(|id| self.gear_of(id)).map(|g| g.id))
    }

    pub fn protected(&self, piece: Piece) -> bool {
        let Some(g) = self.gear_by(piece) else {
            return true;
        };
        g.favorite
            || self.in_hand(piece)
            || self.wears(piece)
            || (!matches!(g.item, Item::Wear(..))
                && !self
                    .gear
                    .iter()
                    .any(|other| other.id != piece && other.item == g.item))
    }

    /// De cada arma ou amuleto fica ao menos uma peça. Entre as desprotegidas, fica a melhor.
    pub fn leftovers(&self) -> Vec<Piece> {
        let hands = self.hands();
        let mut keep = HashMap::new();
        let mut weak = Vec::new();
        for gear in &self.gear {
            let protected = gear.rarity > Rarity::Rare
                || gear.favorite
                || self.wears(gear.id)
                || hands.contains(&Some(gear.id));
            if !protected {
                weak.push(gear);
            }
            if matches!(gear.item, Item::Wear(..)) {
                continue;
            }
            // Se todas entrarem no lote, desempata a favor da última arma usada.
            let used = gear
                .sword()
                .is_some_and(|s| self.in_use[s as usize] == Some(gear.id));
            // Nas armas do viajante, a mais forte fica mesmo que outra cópia esteja protegida.
            let travels = gear.sword().is_some_and(SwordId::traveler);
            let kept_first = if travels { gear.strength() } else { 0.0 };
            let rank = (kept_first, protected, gear.strength(), used);
            let best = keep.entry(gear.item).or_insert((rank, gear.id));
            if rank > best.0 {
                *best = (rank, gear.id);
            }
        }
        weak.into_iter()
            .filter(|g| keep.get(&g.item).is_none_or(|&(_, id)| id != g.id))
            .map(|g| g.id)
            .collect()
    }

    pub fn salvage_preview(&self) -> Salvage {
        self.preview_pieces(&self.leftovers()).unwrap_or_default()
    }

    pub fn recycle(&mut self) -> Salvage {
        self.recycle_pieces(&self.leftovers()).unwrap_or_default()
    }

    /// Quem perdeu a peça em uso passa à de maior grau.
    fn discard(&mut self, pieces: &[Piece]) {
        let gone: HashSet<Piece> = pieces.iter().copied().collect();
        let before = self.held_gear();
        self.gear.retain(|g| !gone.contains(&g.id));
        for sword in SwordId::ALL {
            let used = self.in_use[sword as usize];
            if used.is_some_and(|id| self.gear_by(id).is_none()) {
                self.in_use[sword as usize] = self.best_gear(sword).map(|g| g.id);
            }
        }
        self.relic_follows(before);
        self.refresh_pools();
    }

    pub const COPY_COST: u32 = 5;

    pub fn upgrade_price(&self, target: GearId) -> Option<(Rarity, u32)> {
        let gear = self.gear_by(target)?;
        if gear.cursed {
            return None;
        }
        let next = gear.rarity.next()?;
        Some((next, next.value() * 2))
    }

    /// Valida todo o lote antes de descontar uma peça sequer.
    pub fn preview_pieces(&self, pieces: &[Piece]) -> Option<Salvage> {
        if pieces.is_empty() {
            return Some(Salvage::default());
        }
        let hands = self.hands();
        let mut seen = HashSet::new();
        let mut result = Salvage::default();
        let mut remaining = HashSet::new();
        let mut taken = HashSet::new();
        for &piece in pieces {
            if !seen.insert(piece) {
                return None;
            }
        }
        for gear in &self.gear {
            if !seen.contains(&gear.id) {
                remaining.insert(gear.item);
                continue;
            }
            if gear.favorite || hands.contains(&Some(gear.id)) || self.wears(gear.id) {
                return None;
            }
            if !matches!(gear.item, Item::Wear(..)) {
                taken.insert(gear.item);
            }
            result.copies = result.copies.checked_add(1)?;
            result.fragments = result.fragments.saturating_add(gear.rarity.value());
        }
        if result.copies as usize != pieces.len() || !taken.is_subset(&remaining) {
            return None;
        }
        Some(result)
    }

    pub fn recycle_pieces(&mut self, pieces: &[Piece]) -> Option<Salvage> {
        let result = self.preview_pieces(pieces)?;
        self.discard(pieces);
        self.workshop.fragments = self.workshop.fragments.saturating_add(result.fragments);
        Some(result)
    }
}

impl World {
    pub fn upgrade(&mut self, target: GearId) -> bool {
        let Some((_, cost)) = self.player.upgrade_price(target) else {
            return false;
        };
        if self.player.workshop.fragments < cost {
            return false;
        }
        let player = &mut self.player;
        let Some(gear) = player.gear.iter_mut().find(|g| g.id == target) else {
            return false;
        };
        gear.raise(&self.data.loot, &mut player.dice);
        self.player.workshop.fragments -= cost;
        self.player.dress(&self.data);
        true
    }

    /// Uma cópia comum de uma arma que o jogador já tem, do reino da peça em uso.
    pub fn craft_copy(&mut self, id: SwordId) -> bool {
        let origin = self.player.gear_of(id).and_then(|g| g.origin);
        self.copy_of(id, origin)
    }

    /// O mesmo, do reino da peça escolhida.
    pub fn craft_copy_of(&mut self, piece: GearId) -> bool {
        let chosen = self.player.gear_by(piece);
        let Some((id, origin)) = chosen.and_then(|g| Some((g.sword()?, g.origin))) else {
            return false;
        };
        self.copy_of(id, origin)
    }

    fn copy_of(&mut self, id: SwordId, origin: Option<Realm>) -> bool {
        if !self.player.owned.contains(&id) || self.player.workshop.fragments < Player::COPY_COST {
            return false;
        }
        self.player.workshop.fragments -= Player::COPY_COST;
        let gear = self.roll_born(Item::Weapon(id), Rarity::Common, origin);
        self.player.receive_gear(gear, true);
        true
    }

    pub fn fortune_cost(&self) -> Option<u32> {
        (self.fortune() < 1000).then(|| 25 + self.player.workshop.fortune / 2)
    }

    pub fn buy_fortune(&mut self) -> bool {
        let Some(cost) = self.fortune_cost() else {
            return false;
        };
        if self.player.workshop.fragments < cost {
            return false;
        }
        self.player.workshop.fragments -= cost;
        self.player.workshop.fortune += 25;
        true
    }

    pub fn fortune(&self) -> u32 {
        let p = &self.player;
        let coin = p
            .worn(Slot::Amulet)
            .filter(|g| g.item == Item::Amulet(CharmKind::Luck))
            .map_or(0, |g| g.rarity.coin_bonus());
        let bosses = self.tallies.iter().filter(|t| t.wins > 0).count() as u32;
        let sets = p.collection().len() as u32 / 5;
        p.workshop.fortune.min(1000) + coin + bosses * 25 + sets * 10
    }
}

/// Probabilidade de subir exatamente um grau, em pontos-base.
pub fn promotion_chance(fortune: u32) -> u32 {
    match fortune {
        0..=100 => fortune * 10,
        101..=250 => 1000 + (fortune - 100) * 1000 / 150,
        251..=500 => 2000 + (fortune - 250) * 4,
        501..=1000 => 3000 + (fortune - 500) * 2,
        _ => 4000,
    }
}
