//! As armas que caem: a peça de cada uma, a que está em uso e o que os chefes guardam.

use serde::{Deserialize, Serialize};

use crate::data::{EnemyKind, SwordId};
use crate::gear::{Gear, GearId};
use crate::lands::Realm;
use crate::loot::{Charm, Rarity, roll};
use crate::math::Rng;
use crate::player::Player;
use crate::workshop::Item;
use crate::world::{Event, World};

/// Quanto cada raridade multiplica o dano da arma.
pub const EDGE: [f32; 7] = [1.0, 1.03, 1.06, 1.10, 1.15, 1.20, 1.25];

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
    /// Todas as peças guardadas.
    pub fn gear(&self) -> &[Gear] {
        &self.gear
    }

    pub fn gear_by(&self, id: GearId) -> Option<&Gear> {
        self.gear.iter().find(|g| g.id == id)
    }

    /// A peça desta arma que vale: a em uso. Se ela sumiu, a de maior grau.
    pub fn gear_of(&self, sword: SwordId) -> Option<&Gear> {
        let used = self.in_use[sword as usize].and_then(|id| self.gear_by(id));
        used.filter(|g| g.sword() == Some(sword))
            .or_else(|| self.best_gear(sword))
    }

    /// A de maior grau; entre iguais, a mais antiga.
    pub(crate) fn best_gear(&self, sword: SwordId) -> Option<&Gear> {
        let mine = self.gear.iter().filter(|g| g.sword() == Some(sword));
        mine.min_by_key(|g| std::cmp::Reverse(g.rarity))
    }

    /// Põe esta peça em um espaço. Devolve `false` se ela não existe ou não deu para equipar.
    pub fn equip_gear(&mut self, slot: usize, id: GearId) -> bool {
        let Some(sword) = self.gear_by(id).and_then(Gear::sword) else {
            return false;
        };
        let before = self.held_gear();
        let done = self.equip(slot, sword);
        if done {
            self.in_use[sword as usize] = Some(id);
            self.relic_follows(before);
        }
        done
    }

    pub fn copies(&self, sword: SwordId, rarity: Rarity) -> u32 {
        let mine = self.gear.iter().filter(|g| g.sword() == Some(sword));
        mine.filter(|g| g.rarity == rarity).count() as u32
    }

    /// O grau da peça que vale.
    pub fn rarity(&self, id: SwordId) -> Rarity {
        self.gear_of(id).map_or(Rarity::Common, |g| g.rarity)
    }

    /// Quanto o grau da peça que vale multiplica o dano desta arma.
    pub fn edge(&self, id: SwordId) -> f32 {
        EDGE[self.rarity(id) as usize]
    }

    /// Guarda uma peça de arma, e equipa a arma se ela é nova e há espaço. Devolve se é a primeira
    /// desse tipo. A peça em uso nunca é trocada por uma que chega.
    fn receive_gear(&mut self, sword: SwordId, gear: Gear) -> bool {
        if self.best_gear(sword).is_none() {
            self.in_use[sword as usize] = Some(gear.id);
        }
        self.gear.push(gear);
        let new = !self.owned.contains(&sword);
        if new {
            self.take_in_hand(sword);
        }
        new
    }

    fn fresh_id(&mut self) -> GearId {
        let id = self.next_gear;
        self.next_gear = id.saturating_add(1);
        id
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
    /// Sorteia os status de uma peça nova. Usa o sorteio das peças, para não deslocar o do mundo.
    pub fn roll_gear(&mut self, item: Item, rarity: Rarity) -> Gear {
        let id = self.player.fresh_id();
        Gear::roll(id, item, rarity, &self.data.loot, &mut self.player.dice)
    }

    /// Guarda uma peça que o jogador pegou.
    pub fn collect_gear(&mut self, mut gear: Gear, events: &mut Vec<Event>) {
        match gear.item {
            Item::Weapon(id) => {
                if self.player.gear_by(gear.id).is_some() {
                    gear.id = self.player.fresh_id();
                }
                let next = gear.id.saturating_add(1);
                self.player.next_gear = self.player.next_gear.max(next);
                let (rarity, number) = (gear.rarity, gear.id);
                let new = self.player.receive_gear(id, gear);
                events.push(Event::Armed {
                    blade: Blade { id, rarity },
                    new,
                    gear: number,
                });
            }
            // Os amuletos ainda são contadores por grau.
            Item::Amulet(kind) => {
                let rarity = gear.rarity;
                self.collect(Charm { kind, rarity }, events);
            }
        }
    }

    /// Sorteia a peça de uma arma e a guarda, sem anunciar. Devolve se é a primeira desse tipo.
    pub(crate) fn receive_blade(&mut self, blade: Blade) -> bool {
        let gear = self.roll_gear(Item::Weapon(blade.id), blade.rarity);
        self.player.receive_gear(blade.id, gear)
    }

    /// Guarda uma arma que caiu.
    pub fn collect_blade(&mut self, blade: Blade, events: &mut Vec<Event>) {
        let gear = self.roll_gear(Item::Weapon(blade.id), blade.rarity);
        self.collect_gear(gear, events);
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
        events.push(Event::Dropped{item:crate::workshop::Item::Weapon(id),rarity,pos,automatic:true,kept:false});
        self.collect_blade(Blade { id, rarity }, events);
    }
}

/// A arma exclusiva de cada chefe.
pub fn exclusive_of(kind: EnemyKind) -> Option<SwordId> {
    let realm = Realm::ALL[boss_index(kind)?];
    SwordId::of(realm).find(|id| id.exclusive())
}
