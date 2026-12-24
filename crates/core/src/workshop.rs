//! A Forja das Memórias. As melhorias e os favoritos pertencem ao personagem.
use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::blades::Blade;
use crate::data::SwordId;
use crate::gear::{Family, Gear, GearId, Slot};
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
    /// Só amuletos. Nas armas, a marca fica em cada peça.
    pub favorites: Vec<Item>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Salvage {
    pub copies: u32,
    pub fragments: u32,
}

/// Uma peça apontada na mochila ou na Forja. A de arma tem número próprio; a de amuleto é um
/// endereço temporário, válido enquanto o inventário não muda.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    Gear(GearId),
    Charm {
        kind: CharmKind,
        rarity: Rarity,
        index: u32,
    },
}

/// O que a Forja pode melhorar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    Gear(GearId),
    Charm(CharmKind),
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

    /// Quantas tem, por grau.
    pub fn stock(&self, item: Item) -> [u32; 7] {
        match item {
            Item::Wear(..) => [0; 7],
            Item::Weapon(id) => Rarity::ALL.map(|r| self.copies(id, r)),
            Item::Amulet(kind) => self.bag.counts[kind as usize],
        }
    }

    /// A peça que a Forja mostra e usa: a arma em uso, ou o melhor amuleto do tipo.
    pub fn current(&self, item: Item) -> Option<Piece> {
        match item {
            Item::Wear(..) => None,
            Item::Weapon(id) => self.gear_of(id).map(|g| Piece::Gear(g.id)),
            Item::Amulet(kind) => self.bag.best(kind).map(|rarity| Piece::Charm {
                kind,
                rarity,
                index: 0,
            }),
        }
    }

    pub fn favorite(&self, piece: Piece) -> bool {
        match piece {
            Piece::Gear(id) => self.gear_by(id).is_some_and(|g| g.favorite),
            Piece::Charm { kind, .. } => self.workshop.favorites.contains(&Item::Amulet(kind)),
        }
    }

    pub fn toggle_favorite(&mut self, piece: Piece) {
        let marked = self.favorite(piece);
        match piece {
            Piece::Gear(id) => {
                if let Some(gear) = self.gear.iter_mut().find(|g| g.id == id) {
                    gear.favorite = !marked;
                }
            }
            Piece::Charm { kind, .. } => {
                let item = Item::Amulet(kind);
                if marked {
                    self.workshop.favorites.retain(|&i| i != item);
                } else if self.bag.best(kind).is_some() {
                    self.workshop.favorites.push(item);
                }
            }
        }
    }

    /// Se esta peça de arma está em uma das mãos.
    pub fn in_hand(&self, id: GearId) -> bool {
        let mut hands = self.equipped.iter().flatten();
        hands.any(|&sword| self.gear_of(sword).is_some_and(|g| g.id == id))
    }

    pub fn protected(&self, piece: Piece) -> bool {
        match piece {
            Piece::Gear(id) => {
                let Some(sword) = self.gear_by(id).and_then(Gear::sword) else {
                    return true;
                };
                let only = !self
                    .gear
                    .iter()
                    .any(|g| g.id != id && g.sword() == Some(sword));
                only || self.favorite(piece) || self.in_hand(id)
            }
            Piece::Charm {
                kind,
                rarity,
                index,
            } => self.favorite(piece) || (index == 0 && self.bag.best(kind) == Some(rarity)),
        }
    }

    /// As sobras de um tipo de amuleto, por grau. Nunca leva a última cópia do melhor grau.
    pub fn surplus(&self, kind: CharmKind) -> [u32; 7] {
        if self.workshop.favorites.contains(&Item::Amulet(kind)) {
            return [0; 7];
        }
        let mut counts = self.bag.counts[kind as usize];
        if let Some(best) = self.bag.best(kind) {
            counts[best as usize] -= 1;
        }
        counts
    }

    /// As peças de arma que "Reciclar sobras" levaria: até rara e sem proteção. Os amuletos são
    /// contadores, que podem passar de bilhões; as sobras deles estão em `surplus`.
    pub fn leftovers(&self) -> Vec<Piece> {
        let mut all = Vec::new();
        for &sword in &self.owned {
            let mine: Vec<&Gear> = self
                .gear
                .iter()
                .filter(|g| g.sword() == Some(sword))
                .collect();
            let mut weak: Vec<&Gear> = mine
                .iter()
                .copied()
                .filter(|g| g.rarity <= Rarity::Rare && !self.protected(Piece::Gear(g.id)))
                .collect();
            // Se não sobraria nenhuma, fica a de maior grau, de preferência a em uso.
            if weak.len() == mine.len() {
                let used = self.gear_of(sword).map(|g| g.id);
                let keep = weak
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, g)| (g.rarity, Some(g.id) == used))
                    .map(|(i, _)| i);
                if let Some(i) = keep {
                    weak.remove(i);
                }
            }
            all.extend(weak.iter().map(|g| Piece::Gear(g.id)));
        }
        all
    }

    pub fn salvage_preview(&self) -> Salvage {
        let mut result = Salvage::default();
        let mut add = |rarity: Rarity, n: u32| {
            result.copies = result.copies.saturating_add(n);
            result.fragments = result
                .fragments
                .saturating_add(n.saturating_mul(rarity.value()));
        };
        for piece in self.leftovers() {
            if let Piece::Gear(id) = piece
                && let Some(gear) = self.gear_by(id)
            {
                add(gear.rarity, 1);
            }
        }
        for kind in CharmKind::ALL {
            for (rarity, n) in Rarity::ALL.into_iter().zip(self.surplus(kind)) {
                add(rarity, n);
            }
        }
        result
    }

    pub fn recycle(&mut self) -> Salvage {
        let result = self.salvage_preview();
        let weapons = self.leftovers();
        let extra = CharmKind::ALL.map(|kind| self.surplus(kind));
        for (counts, extra) in self.bag.counts.iter_mut().zip(extra) {
            for (n, take) in counts.iter_mut().zip(extra) {
                *n -= take;
            }
        }
        self.discard(&weapons);
        self.workshop.fragments = self.workshop.fragments.saturating_add(result.fragments);
        result
    }

    /// Tira as peças de arma deste lote. Quem perdeu a peça em uso passa à de maior grau.
    fn discard(&mut self, pieces: &[Piece]) {
        let gone: HashSet<Piece> = pieces.iter().copied().collect();
        let before = self.held_gear();
        self.gear.retain(|g| !gone.contains(&Piece::Gear(g.id)));
        for sword in SwordId::ALL {
            let used = self.in_use[sword as usize];
            if used.is_some_and(|id| self.gear_by(id).is_none()) {
                self.in_use[sword as usize] = self.best_gear(sword).map(|g| g.id);
            }
        }
        self.relic_follows(before);
    }

    pub const COPY_COST: u32 = 5;

    pub fn upgrade_price(&self, target: Upgrade) -> Option<(Rarity, u32)> {
        let now = match target {
            Upgrade::Gear(id) => self.gear_by(id)?.rarity,
            Upgrade::Charm(kind) => self.bag.best(kind)?,
        };
        let next = now.next()?;
        Some((next, next.value() * 2))
    }

    /// Valida todo o lote antes de descontar uma peça sequer.
    pub fn preview_pieces(&self, pieces: &[Piece]) -> Option<Salvage> {
        let mut seen = HashSet::new();
        let mut taken = [0usize; SwordId::ALL.len()];
        let mut result = Salvage::default();
        for &piece in pieces {
            if !seen.insert(piece) || self.protected(piece) {
                return None;
            }
            let rarity = match piece {
                Piece::Gear(id) => {
                    let gear = self.gear_by(id)?;
                    taken[gear.sword()? as usize] += 1;
                    gear.rarity
                }
                Piece::Charm {
                    kind,
                    rarity,
                    index,
                } => {
                    if index >= self.bag.count(kind, rarity) {
                        return None;
                    }
                    rarity
                }
            };
            result.copies = result.copies.checked_add(1)?;
            // A conta para no máximo, como a carteira: cheia não impede reciclar.
            result.fragments = result.fragments.saturating_add(rarity.value());
        }
        // De cada arma sempre fica ao menos uma.
        let emptied = SwordId::ALL.into_iter().any(|sword| {
            let n = taken[sword as usize];
            n > 0
                && n >= self
                    .gear
                    .iter()
                    .filter(|g| g.sword() == Some(sword))
                    .count()
        });
        if emptied {
            return None;
        }
        Some(result)
    }

    pub fn recycle_pieces(&mut self, pieces: &[Piece]) -> Option<Salvage> {
        let result = self.preview_pieces(pieces)?;
        for &piece in pieces {
            if let Piece::Charm { kind, rarity, .. } = piece {
                self.bag.counts[kind as usize][rarity as usize] -= 1;
            }
        }
        self.discard(pieces);
        self.workshop.fragments = self.workshop.fragments.saturating_add(result.fragments);
        Some(result)
    }
}

impl World {
    pub fn upgrade(&mut self, target: Upgrade) -> bool {
        let Some((next, cost)) = self.player.upgrade_price(target) else {
            return false;
        };
        if self.player.workshop.fragments < cost {
            return false;
        }
        match target {
            Upgrade::Gear(id) => {
                let player = &mut self.player;
                let Some(gear) = player.gear.iter_mut().find(|g| g.id == id) else {
                    return false;
                };
                gear.raise(&self.data.loot, &mut player.dice);
            }
            Upgrade::Charm(kind) => {
                let stock = &mut self.player.bag.counts[kind as usize];
                stock[next as usize - 1] -= 1;
                stock[next as usize] = 1;
            }
        }
        self.player.workshop.fragments -= cost;
        self.player.dress(&self.data);
        true
    }

    /// Uma cópia comum de uma arma que o jogador já tem.
    pub fn craft_copy(&mut self, id: SwordId) -> bool {
        if !self.player.owned.contains(&id) || self.player.workshop.fragments < Player::COPY_COST {
            return false;
        }
        self.player.workshop.fragments -= Player::COPY_COST;
        self.receive_blade(Blade {
            id,
            rarity: Rarity::Common,
        });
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
