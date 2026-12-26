//! As armas que caem: a peça de cada uma, a que está em uso e o que os chefes guardam.

use serde::{Deserialize, Serialize};

use crate::data::{ClassId, EnemyKind, GameData, SwordDef, SwordId};
use crate::gear::{AffixKind, Gear, GearId};
use crate::lands::{Place, Realm};
use crate::loot::{Rarity, Reward, promote, roll};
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

    /// A mais forte, contando reino e grau; entre iguais, a mais antiga.
    pub(crate) fn best_gear(&self, sword: SwordId) -> Option<&Gear> {
        let mine = self.gear.iter().filter(|g| g.sword() == Some(sword));
        mine.min_by(|a, b| b.strength().total_cmp(&a.strength()))
    }

    /// O reino desta arma: o da peça que vale, nas do viajante, e o da arma, nas antigas. É o que
    /// decide o efeito dela.
    pub fn realm_of(&self, sword: SwordId) -> Option<Realm> {
        if sword.traveler() {
            self.gear_of(sword).and_then(|g| g.origin)
        } else {
            sword.realm()
        }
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
            self.refresh_pools();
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

    /// Quanto a peça que vale multiplica o dano desta arma.
    pub fn edge(&self, id: SwordId) -> f32 {
        self.gear_of(id).map_or(1.0, Gear::strength)
    }

    /// O dano base da arma já com o reino da peça em uso.
    pub(crate) fn base_of(&self, sword: &SwordDef) -> f32 {
        sword.base * self.birth_of(sword.id)
    }

    pub(crate) fn birth_of(&self, id: SwordId) -> f32 {
        self.gear_of(id).map_or(1.0, Gear::birth)
    }

    /// O baú guarda a peça agora e só preenche a mão ao concluir a escolha.
    pub(crate) fn receive_gear(&mut self, gear: Gear, equip: bool) -> bool {
        let Some(sword) = gear.sword() else {
            let new = matches!(gear.item, Item::Amulet(_))
                && !self.gear.iter().any(|g| g.item == gear.item);
            self.gear.push(gear);
            return new;
        };
        if self.best_gear(sword).is_none() {
            self.in_use[sword as usize] = Some(gear.id);
        }
        self.gear.push(gear);
        let new = !self.owned.contains(&sword);
        if new {
            if equip {
                self.take_in_hand(sword);
            } else {
                self.owned.push(sword);
            }
        }
        new
    }

    fn fresh_id(&mut self) -> GearId {
        let id = self.next_gear;
        self.next_gear = id.saturating_add(1);
        id
    }
}

/// Metade das vezes, uma arma das famílias da classe; na outra, qualquer uma das que podem cair.
pub(crate) fn pick_blade(
    data: &GameData,
    class: ClassId,
    pool: &[SwordId],
    luck: &mut Rng,
) -> Option<SwordId> {
    let kinds = class.kinds();
    let fits = |id: &SwordId| kinds.contains(&data.sword(*id).kind);
    let mine: Vec<SwordId> = pool.iter().copied().filter(fits).collect();
    let from = if luck.below(2) == 0 && !mine.is_empty() {
        &mine
    } else {
        pool
    };
    (!from.is_empty()).then(|| from[luck.below(from.len())])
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
        self.roll_born(item, rarity, None)
    }

    /// O mesmo, nascida em um reino: os status puxam para ele.
    pub fn roll_born(&mut self, item: Item, rarity: Rarity, origin: Option<Realm>) -> Gear {
        let id = self.player.fresh_id();
        let dice = &mut self.player.dice;
        Gear::roll_born(id, item, rarity, origin, &self.data.loot, dice)
    }

    /// Guarda uma peça que o jogador pegou.
    pub fn collect_gear(&mut self, mut gear: Gear, events: &mut Vec<Event>) {
        if self.player.gear_by(gear.id).is_some() {
            gear.id = self.player.fresh_id();
        }
        self.player.next_gear = self.player.next_gear.max(gear.id.saturating_add(1));
        let (item, rarity, id) = (gear.item, gear.rarity, gear.id);
        // Quem troca vida por escudo só entra em uso se o jogador escolher.
        let trades = gear.trades_life();
        let new = self.player.receive_gear(gear, true);
        if !trades
            && item
                .slot()
                .is_some_and(|slot| self.player.worn(slot).is_none())
        {
            self.wear(id);
        }
        events.push(Event::Taken {
            gear: id,
            item,
            rarity,
            new,
        });
    }

    /// Sorteia a peça de uma arma e a guarda, sem anunciar. Devolve se é a primeira desse tipo.
    pub(crate) fn receive_blade(&mut self, blade: Blade) -> bool {
        let gear = self.roll_gear(Item::Weapon(blade.id), blade.rarity);
        self.player.receive_gear(gear, true)
    }

    /// Guarda uma arma que caiu.
    pub fn collect_blade(&mut self, blade: Blade, events: &mut Vec<Event>) {
        let gear = self.roll_gear(Item::Weapon(blade.id), blade.rarity);
        self.collect_gear(gear, events);
    }

    /// A peça de uma arma que caiu aqui. As do viajante nascem com o reino do lugar.
    pub(crate) fn roll_fallen(&mut self, id: SwordId, rarity: Rarity) -> Gear {
        let origin = self.place.realm().filter(|_| id.traveler());
        self.roll_born(Item::Weapon(id), rarity, origin)
    }

    /// As armas que podem cair aqui: as antigas pela regra delas e as do viajante, em todo lugar.
    pub(crate) fn droppable(&self) -> Vec<SwordId> {
        let mut pool: Vec<SwordId> = match self.place.realm() {
            Some(realm) => SwordId::of(realm).filter(|id| !id.exclusive()).collect(),
            // Fora dos reinos, só cópias das que o jogador já conquistou: as das missões não caem de
            // graça.
            None => {
                let mine = self.player.owned.iter().copied();
                mine.filter(|id| id.realm().is_none() && !id.traveler())
                    .collect()
            }
        };
        // Quem começa com outra classe não recebe todas as três do ferreiro: depois dos dois baús,
        // as que faltaram aparecem na Floresta.
        if self.place == Place::Forest && self.flags.chests == [true; 2] {
            let given = self.player.class.starters();
            for id in SwordId::STARTERS {
                if !given.contains(&id) && !pool.contains(&id) {
                    pool.push(id);
                }
            }
        }
        pool.extend(SwordId::ALL.into_iter().filter(|id| id.traveler()));
        pool
    }

    /// A arma que um inimigo deixa.
    pub(crate) fn draw_blade(&mut self, kind: EnemyKind) -> Option<Blade> {
        let def = self.data.loot.drop(kind);
        let (chance, rare, legendary) = def.blade;
        if roll(&mut self.luck) >= chance * (1.0 + self.player.stat(AffixKind::Luck)) {
            return None;
        }
        let pool = self.droppable();
        let id = pick_blade(&self.data, self.player.class, &pool, &mut self.luck)?;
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
    pub(crate) fn boss_spoils(&mut self, kind: EnemyKind, fortune: u32) -> Option<Reward> {
        let n = boss_index(kind)?;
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
        let grade = promote(rarity, fortune, &mut self.luck);
        Some(self.grant(Item::Weapon(id), grade, grade != rarity))
    }
}

/// A arma exclusiva de cada chefe.
pub fn exclusive_of(kind: EnemyKind) -> Option<SwordId> {
    let realm = Realm::ALL[boss_index(kind)?];
    SwordId::of(realm).find(|id| id.exclusive())
}
