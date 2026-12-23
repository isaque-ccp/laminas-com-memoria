//! A Forja das Memórias. As melhorias e os favoritos pertencem ao personagem.
use serde::{Deserialize, Serialize};

use crate::data::SwordId;
use crate::loot::{CharmKind, Rarity};
use crate::player::Player;
use crate::world::World;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Item {
    Weapon(SwordId),
    Amulet(CharmKind),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workshop {
    pub fragments: u32,
    pub fortune: u32,
    pub favorites: Vec<Item>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Salvage {
    pub copies: u32,
    pub fragments: u32,
}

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

    /// Custo adicional para juntar três iguais e alcançar este grau.
    pub fn fee(self) -> u32 {
        [0, 0, 0, 0, 15, 75, 150][self as usize]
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
                    .filter(|&k| self.bag.best(k).is_some())
                    .map(Item::Amulet),
            )
            .collect()
    }

    pub fn stock(&self, item: Item) -> &[u32; 7] {
        match item {
            Item::Weapon(id) => &self.blades[id as usize],
            Item::Amulet(kind) => &self.bag.counts[kind as usize],
        }
    }

    fn stock_mut(&mut self, item: Item) -> &mut [u32; 7] {
        match item {
            Item::Weapon(id) => &mut self.blades[id as usize],
            Item::Amulet(kind) => &mut self.bag.counts[kind as usize],
        }
    }

    pub fn highest(&self, item: Item) -> Option<Rarity> {
        Rarity::ALL
            .into_iter()
            .rev()
            .find(|&r| self.stock(item)[r as usize] > 0)
    }

    pub fn favorite(&self, item: Item) -> bool {
        self.workshop.favorites.contains(&item)
    }

    pub fn toggle_favorite(&mut self, item: Item) {
        if self.favorite(item) {
            self.workshop.favorites.retain(|&i| i != item);
        } else if self.highest(item).is_some() {
            self.workshop.favorites.push(item);
        }
    }

    /// Nunca consome a última cópia do melhor grau, mesmo fora das mãos.
    pub fn surplus(&self, item: Item) -> [u32; 7] {
        if self.favorite(item) {
            return [0; 7];
        }
        let mut counts = *self.stock(item);
        if let Some(best) = self.highest(item) {
            counts[best as usize] -= 1;
        }
        counts
    }

    pub fn salvage_preview(&self) -> Salvage {
        let mut result = Salvage::default();
        for item in self.collection() {
            for (r, n) in Rarity::ALL.into_iter().zip(self.surplus(item)) {
                result.copies = result.copies.saturating_add(n);
                result.fragments = result.fragments.saturating_add(n.saturating_mul(r.value()));
            }
        }
        result
    }

    pub fn recycle(&mut self) -> Salvage {
        let result = self.salvage_preview();
        for item in self.collection() {
            let extra = self.surplus(item);
            for (n, take) in self.stock_mut(item).iter_mut().zip(extra) {
                *n -= take;
            }
        }
        self.workshop.fragments = self.workshop.fragments.saturating_add(result.fragments);
        result
    }

    pub const COPY_COST: u32 = 5;
    pub fn craft_copy(&mut self, id: SwordId) -> bool {
        if !self.owned.contains(&id) || self.workshop.fragments < Self::COPY_COST {
            return false;
        }
        let count = &mut self.blades[id as usize][0];
        if *count == u32::MAX {
            return false;
        }
        *count += 1;
        self.workshop.fragments -= Self::COPY_COST;
        true
    }

    pub fn upgrade_price(&self, item: Item) -> Option<(Rarity, u32)> {
        let next = self.highest(item)?.next()?;
        Some((next, next.value() * 2))
    }
}

impl World {
    pub fn upgrade(&mut self, item: Item) -> bool {
        let Some((next, cost)) = self.player.upgrade_price(item) else {
            return false;
        };
        if self.player.workshop.fragments < cost {
            return false;
        }
        self.player.workshop.fragments -= cost;
        let stock = self.player.stock_mut(item);
        stock[next as usize - 1] -= 1;
        stock[next as usize] = 1;
        self.player.dress(&self.data);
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
        let coin = if p.bag.wears(CharmKind::Luck) {
            p.bag.best(CharmKind::Luck).map_or(0, Rarity::coin_bonus)
        } else {
            0
        };
        let bosses = self.tallies.iter().filter(|t| t.wins > 0).count() as u32;
        let amulets = CharmKind::ALL
            .iter()
            .filter(|&&k| p.bag.best(k).is_some())
            .count();
        let sets = (p.owned.len() + amulets) as u32 / 5;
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

/// Endereço temporário de uma cópia, válido enquanto o inventário estiver aberto.
/// O save continua compactando peças iguais em um único contador.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub item: Item,
    pub rarity: Rarity,
    pub index: u32,
}

impl Player {
    pub fn protected(&self, piece: Piece) -> bool {
        self.favorite(piece.item)
            || (piece.index == 0 && self.highest(piece.item) == Some(piece.rarity))
    }

    /// Valida todo o lote antes de descontar uma peça sequer.
    pub fn preview_pieces(&self, pieces: &[Piece]) -> Option<Salvage> {
        let mut seen = std::collections::HashSet::new();
        let mut result = Salvage::default();
        for &piece in pieces {
            if !seen.insert(piece) || self.protected(piece)
                || piece.index >= self.stock(piece.item)[piece.rarity as usize] {
                return None;
            }
            result.copies = result.copies.checked_add(1)?;
            result.fragments = result.fragments.checked_add(piece.rarity.value())?;
        }
        self.workshop.fragments.checked_add(result.fragments)?;
        Some(result)
    }

    pub fn recycle_pieces(&mut self, pieces: &[Piece]) -> Option<Salvage> {
        let result = self.preview_pieces(pieces)?;
        for piece in pieces {
            self.stock_mut(piece.item)[piece.rarity as usize] -= 1;
        }
        self.workshop.fragments += result.fragments;
        Some(result)
    }
}
