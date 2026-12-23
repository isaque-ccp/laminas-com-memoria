//! As armas que caem: a raridade de cada uma, a forja e o que os chefes guardam.

use serde::{Deserialize, Serialize};

use crate::data::{EnemyKind, SwordId};
use crate::lands::Realm;
use crate::loot::{Rarity, forge_in, forgeable_in, roll};
use crate::math::Rng;
use crate::player::Player;
use crate::world::{Event, World};

/// Quanto cada raridade multiplica o dano da arma.
pub const EDGE: [f32; 7] = [1.0, 1.05, 1.12, 1.20, 1.30, 1.42, 1.55];

/// Uma arma com a raridade dela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blade {
    pub id: SwordId,
    pub rarity: Rarity,
}

/// As vitórias contra um chefe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub wins: u32,
    /// Quantas passaram desde que ele deixou a arma exclusiva.
    pub dry: u32,
}

/// O número deste chefe, na ordem dos reinos.
pub fn boss_index(kind: EnemyKind) -> Option<usize> {
    match kind {
        EnemyKind::Bragar => Some(0),
        EnemyKind::Akane => Some(1),
        EnemyKind::Murasaki => Some(2),
        _ => None,
    }
}

impl Player {
    pub fn copies(&self, id: SwordId, rarity: Rarity) -> u32 {
        self.blades[id as usize][rarity as usize]
    }

    /// A raridade que vale: a maior que o jogador tem.
    pub fn rarity(&self, id: SwordId) -> Rarity {
        let mut rarities = Rarity::ALL.into_iter().rev();
        let best = rarities.find(|r| self.copies(id, *r) > 0);
        best.unwrap_or(Rarity::Common)
    }

    /// Quanto a raridade multiplica o dano desta arma.
    pub fn edge(&self, id: SwordId) -> f32 {
        EDGE[self.rarity(id) as usize]
    }

    /// A raridade que dá para forjar agora com as armas iguais a esta.
    pub fn forgeable_sword(&self, id: SwordId) -> Option<Rarity> {
        forgeable_in(&self.blades[id as usize])
    }

    /// Junta três iguais em uma melhor. O domínio continua.
    pub fn forge_sword(&mut self, id: SwordId) -> Option<Blade> {
        let rarity = forge_in(&mut self.blades[id as usize], &mut self.workshop.fragments)?;
        Some(Blade { id, rarity })
    }

    /// Guarda uma arma, e a equipa se houver espaço. Devolve se é a primeira desse tipo.
    pub(crate) fn receive_blade(&mut self, blade: Blade) -> bool {
        let count = &mut self.blades[blade.id as usize][blade.rarity as usize];
        *count = count.saturating_add(1);
        let new = !self.owned.contains(&blade.id);
        if new {
            self.take_in_hand(blade.id);
        }
        new
    }
}

/// A raridade sorteada com estas chances.
pub(crate) fn rarity_of(rare: f32, legendary: f32, luck: &mut Rng) -> Rarity {
    let at = roll(luck);
    match () {
        () if at < legendary * 0.005 => Rarity::Celestial,
        () if at < legendary * 0.08 => Rarity::Mythic,
        () if at < legendary => Rarity::Legendary,
        () if at < legendary + rare * 0.18 => Rarity::Epic,
        () if at < legendary + rare => Rarity::Rare,
        () if at < legendary + rare + (1.0 - rare - legendary) * 0.32 => Rarity::Uncommon,
        () => Rarity::Common,
    }
}

impl World {
    /// Guarda uma arma que caiu.
    pub fn collect_blade(&mut self, blade: Blade, events: &mut Vec<Event>) {
        let new = self.player.receive_blade(blade);
        events.push(Event::Armed { blade, new });
    }

    /// A arma que um inimigo deixa. Fora dos reinos, só cópias das que o jogador já conquistou: as da
    /// vila e as das missões não caem de graça.
    pub(crate) fn draw_blade(&mut self, kind: EnemyKind, realm: Option<Realm>) -> Option<Blade> {
        let def = self.data.loot.drop(kind);
        let (chance, rare, legendary) = def.blade;
        if roll(&mut self.luck) >= chance * (1.0 + self.player.bonus.luck) {
            return None;
        }
        let owned = &self.player.owned;
        let ids: Vec<SwordId> = match realm {
            Some(realm) => SwordId::of(realm).filter(|id| !id.exclusive()).collect(),
            None => {
                let loose = owned.iter().filter(|id| id.realm().is_none());
                loose.copied().collect()
            }
        };
        if ids.is_empty() {
            return None;
        }
        let id = ids[self.luck.below(ids.len())];
        let rarity = rarity_of(rare, legendary, &mut self.luck);
        let rarity = if kind.vassal().is_some() {
            rarity.max(Rarity::Rare)
        } else {
            rarity
        };
        Some(Blade { id, rarity })
    }

    /// Conta a vitória e entrega uma arma do reino do chefe. A exclusiva dele vem por sorte, ou com
    /// certeza depois de muitas vitórias sem ela.
    pub(crate) fn boss_spoils(&mut self, kind: EnemyKind, fortune: u32,pos:crate::math::Vec2, events: &mut Vec<Event>) {
        let Some(n) = boss_index(kind) else { return };
        let loot = &self.data.loot;
        let (_, rare, legendary) = loot.drop(kind).blade;
        let tally = &mut self.tallies[n];
        tally.wins += 1;
        tally.dry += 1;
        let lucky = roll(&mut self.luck) < loot.exclusive || tally.dry >= loot.patience;
        let mut ids: Vec<SwordId> = SwordId::of(Realm::ALL[n]).collect();
        ids.retain(|id| id.exclusive() == lucky);
        if lucky {
            tally.dry = 0;
        }
        let id = ids[self.luck.below(ids.len())];
        let rarity = rarity_of(rare, legendary, &mut self.luck).max(Rarity::Rare);
        let rarity = self.lucky_grade(rarity, fortune, events);
        events.push(Event::Dropped{item:crate::workshop::Item::Weapon(id),rarity,pos,automatic:true});
        self.collect_blade(Blade { id, rarity }, events);
    }
}

/// A arma exclusiva de cada chefe.
pub fn exclusive_of(kind: EnemyKind) -> Option<SwordId> {
    let realm = Realm::ALL[boss_index(kind)?];
    SwordId::of(realm).find(|id| id.exclusive())
}
