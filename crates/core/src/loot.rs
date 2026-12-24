//! O que os inimigos deixam ao cair: gotas de vida, amuletos e armas.

use serde::{Deserialize, Serialize};

use crate::blades::{Blade, boss_index, rarity_of};
use crate::data::SwordId;
use crate::data::{EnemyKind, GameData};
use crate::gear::{AffixDef, EffectDef};
use crate::lands::Realm;
use crate::math::{Rng, Vec2};
use crate::player::Player;
use crate::workshop::{Item, promotion_chance};
use crate::world::{Event, World};

/// Quantos amuletos dá para usar ao mesmo tempo.
pub const WORN: usize = 3;
/// Quantos iguais viram um da raridade seguinte.
pub const FORGE: u32 = 3;
/// Passos até o jogador poder pegar o que acabou de cair.
const POP: u32 = 22;
/// Uma gota de vida some depois disto. Amuletos ficam até serem pegos.
pub const ORB_STEPS: u32 = 1500;
const PULL_REACH: f32 = 42.0;
const PULL_SPEED: f32 = 2.6;
const PICK_REACH: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CharmKind {
    /// Mais dano.
    Fang,
    /// Menos dano recebido.
    Shell,
    /// Mais vida.
    Heart,
    /// Mais fôlego.
    Wind,
    /// Vida por inimigo derrotado.
    Thirst,
    /// Mais chance de amuletos.
    Luck,
    /// Mais dano na postura.
    Ember,
    /// Mais vida em toda cura.
    Tear,
    /// Esquiva mais leve.
    Scale,
}

impl CharmKind {
    pub const ALL: [CharmKind; 9] = [
        CharmKind::Fang,
        CharmKind::Shell,
        CharmKind::Heart,
        CharmKind::Wind,
        CharmKind::Thirst,
        CharmKind::Luck,
        CharmKind::Ember,
        CharmKind::Tear,
        CharmKind::Scale,
    ];

    /// O reino a que o amuleto pertence. Cada um tem três.
    pub fn realm(self) -> Realm {
        match self {
            CharmKind::Shell | CharmKind::Wind | CharmKind::Ember => Realm::Forge,
            CharmKind::Fang | CharmKind::Thirst | CharmKind::Tear => Realm::Blood,
            CharmKind::Heart | CharmKind::Luck | CharmKind::Scale => Realm::Venom,
        }
    }

    pub fn of(realm: Realm) -> impl Iterator<Item = CharmKind> {
        let all = CharmKind::ALL.into_iter();
        all.filter(move |kind| kind.realm() == realm)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
    Celestial,
}

impl Rarity {
    pub const ALL: [Rarity; 7] = [
        Self::Common,
        Self::Uncommon,
        Self::Rare,
        Self::Epic,
        Self::Legendary,
        Self::Mythic,
        Self::Celestial,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Charm {
    pub kind: CharmKind,
    pub rarity: Rarity,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CharmDef {
    pub kind: CharmKind,
    pub name: String,
    pub powers: [f32; 7],
}

#[derive(Clone, Debug, Deserialize)]
pub struct DropDef {
    pub kind: EnemyKind,
    pub likes: CharmKind,
    pub charm: f32,
    pub rare: f32,
    pub legendary: f32,
    pub orb: f32,
    /// Chance de arma e pesos das faixas rara/épica e lendária ou superior.
    #[serde(default)]
    pub blade: (f32, f32, f32),
}

/// As tabelas de `loot.ron`, na ordem dos tipos.
#[derive(Clone, Debug, Deserialize)]
pub struct LootDef {
    pub orb_heal: f32,
    /// A chance de um chefe deixar a arma exclusiva, e em qual vitória sem ela ela vem com certeza.
    pub exclusive: f32,
    pub patience: u32,
    pub charms: Vec<CharmDef>,
    pub drops: Vec<DropDef>,
    pub affixes: Vec<AffixDef>,
    /// Por grau, a chance em % de cada tier, do I ao V.
    pub odds: [[u32; 5]; 7],
    pub effects: Vec<EffectDef>,
}

impl LootDef {
    pub fn charm(&self, kind: CharmKind) -> &CharmDef {
        &self.charms[kind as usize]
    }

    pub(crate) fn drop(&self, kind: EnemyKind) -> &DropDef {
        &self.drops[kind as usize]
    }
}

/// A raridade que três iguais dão agora, da mais baixa para a mais alta.
pub(crate) fn forgeable_in(counts: &[u32; 7]) -> Option<Rarity> {
    let below = Rarity::ALL.into_iter();
    below
        .zip(Rarity::ALL.into_iter().skip(1))
        .find(|(from, _)| counts[*from as usize] >= FORGE)
        .map(|(_, to)| to)
}

/// Troca três iguais por um da raridade seguinte.
pub(crate) fn forge_in(counts: &mut [u32; 7], fragments: &mut u32) -> Option<Rarity> {
    let rarity = forgeable_in(counts)?;
    *fragments = fragments.checked_sub(rarity.fee())?;
    counts[rarity as usize - 1] -= FORGE;
    counts[rarity as usize] = counts[rarity as usize].saturating_add(1);
    Some(rarity)
}

/// Os amuletos do jogador. De cada tipo, vale sempre o de maior raridade.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bag {
    pub(crate) counts: [[u32; 7]; CharmKind::ALL.len()],
    pub(crate) worn: [Option<CharmKind>; WORN],
}

impl Bag {
    pub fn count(&self, kind: CharmKind, rarity: Rarity) -> u32 {
        self.counts[kind as usize][rarity as usize]
    }

    pub fn worn(&self) -> &[Option<CharmKind>; WORN] {
        &self.worn
    }

    pub fn wears(&self, kind: CharmKind) -> bool {
        self.worn.contains(&Some(kind))
    }

    /// Quantos amuletos deste reino estão em uso.
    pub fn set(&self, realm: Realm) -> usize {
        let worn = self.worn.iter().flatten();
        worn.filter(|kind| kind.realm() == realm).count()
    }

    /// A maior raridade que o jogador tem deste tipo.
    pub fn best(&self, kind: CharmKind) -> Option<Rarity> {
        let mut rarities = Rarity::ALL.into_iter().rev();
        rarities.find(|r| self.count(kind, *r) > 0)
    }

    /// Guarda um amuleto. O primeiro de um tipo já vai para um espaço livre.
    fn add(&mut self, charm: Charm) {
        let new = self.best(charm.kind).is_none();
        let count = &mut self.counts[charm.kind as usize][charm.rarity as usize];
        *count = count.saturating_add(1);
        if new && let Some(slot) = self.worn.iter_mut().find(|s| s.is_none()) {
            *slot = Some(charm.kind);
        }
    }

    /// Põe ou tira. Devolve `false` se não tem o amuleto ou não há espaço.
    fn toggle(&mut self, kind: CharmKind) -> bool {
        if let Some(slot) = self.worn.iter_mut().find(|s| **s == Some(kind)) {
            *slot = None;
            return true;
        }
        let free = self.worn.iter_mut().find(|s| s.is_none());
        match free.filter(|_| self.counts[kind as usize] != [0; 7]) {
            Some(slot) => {
                *slot = Some(kind);
                true
            }
            None => false,
        }
    }

    /// A raridade que dá para forjar agora, da mais baixa para a mais alta.
    pub fn forgeable(&self, kind: CharmKind) -> Option<Rarity> {
        forgeable_in(&self.counts[kind as usize])
    }

    fn forge(&mut self, kind: CharmKind, fragments: &mut u32) -> Option<Charm> {
        let rarity = forge_in(&mut self.counts[kind as usize], fragments)?;
        Some(Charm { kind, rarity })
    }
}

/// O que os amuletos em uso somam.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bonus {
    pub damage: f32,
    pub shield: f32,
    pub hp: f32,
    pub stamina: f32,
    pub thirst: f32,
    pub luck: f32,
    /// Dano a mais na postura.
    pub weight: f32,
    /// Quanto toda cura rende a mais.
    pub mend: f32,
    /// Quanto a esquiva custa a menos.
    pub light: f32,
    /// Vida por esquiva perfeita.
    pub veil: f32,
    /// Os conjuntos completos.
    pub sparks: bool,
    pub feast: bool,
    pub venom: bool,
}

/// O que dois amuletos do mesmo reino somam.
pub const PAIR_SHIELD: f32 = 0.04;
pub const PAIR_DAMAGE: f32 = 0.03;
pub const PAIR_STAMINA: f32 = 8.0;
/// Com três do sangue, a chance a mais de uma gota de vida.
const FEAST: f32 = 0.35;

impl Bonus {
    fn of(bag: &Bag, loot: &LootDef) -> Self {
        let power = |kind: CharmKind| {
            let rarity = bag.best(kind).filter(|_| bag.wears(kind));
            rarity.map_or(0.0, |r| loot.charm(kind).powers[r as usize])
        };
        let set = |realm| bag.set(realm);
        let pair = |realm, amount: f32| if set(realm) >= 2 { amount } else { 0.0 };
        Bonus {
            damage: power(CharmKind::Fang) + pair(Realm::Blood, PAIR_DAMAGE),
            shield: power(CharmKind::Shell) + pair(Realm::Forge, PAIR_SHIELD),
            hp: power(CharmKind::Heart),
            stamina: power(CharmKind::Wind) + pair(Realm::Venom, PAIR_STAMINA),
            thirst: power(CharmKind::Thirst),
            luck: power(CharmKind::Luck),
            weight: power(CharmKind::Ember),
            mend: power(CharmKind::Tear),
            light: power(CharmKind::Scale),
            veil: 0.0,
            sparks: set(Realm::Forge) == WORN,
            feast: set(Realm::Blood) == WORN,
            venom: set(Realm::Venom) == WORN,
        }
    }
}

impl Player {
    /// Refaz o bônus depois de mudar os amuletos. Trocar de amuleto nunca cura.
    pub(crate) fn dress(&mut self, data: &GameData) {
        let mut bonus = Bonus::of(&self.bag, &data.loot);
        for boon in &self.boons {
            boon.add_to(&mut bonus);
        }
        let before = std::mem::replace(&mut self.bonus, bonus);
        self.max_hp += self.bonus.hp - before.hp;
        self.hp = self.hp.min(self.max_hp);
        self.max_stamina += self.bonus.stamina - before.stamina;
        self.stamina = self.stamina.min(self.max_stamina);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prize {
    Orb,
    Charm(Charm),
    Blade(Blade),
}

impl Prize {
    pub fn equipment(self)->Option<(Item,Rarity)> {
        match self {
            Self::Blade(b)=>Some((Item::Weapon(b.id),b.rarity)),
            Self::Charm(c)=>Some((Item::Amulet(c.kind),c.rarity)),
            Self::Orb=>None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Treasure {
    pub boss: EnemyKind,
    /// Até dois bônus do chefe, além da arma e do amuleto garantidos.
    pub extra: Vec<(Item, Rarity, bool)>,
    /// As peças do próprio baú.
    pub items: Vec<(Item, Rarity, bool)>,
    pub fragments: u32,
}

/// Algo caído no chão, à espera do jogador.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub pos: Vec2,
    pub prize: Prize,
    pub age: u32,
}

pub(crate) fn roll(luck: &mut Rng) -> f32 {
    luck.below(10_000) as f32 / 10_000.0
}

/// Metade é o preferido do inimigo, e a outra metade, um dos três do reino.
fn draw(def: &DropDef, realm: Realm, luck: &mut Rng) -> Charm {
    let kind = if luck.below(2) == 0 {
        def.likes
    } else {
        let mut kinds = CharmKind::of(realm);
        kinds.nth(luck.below(3)).unwrap_or(def.likes)
    };
    let rarity = rarity_of(def.rare, def.legendary, luck);
    Charm { kind, rarity }
}

/// Sorteia uma vez por peça, antes da coleta, inclusive nos baús.
fn promote(rarity: Rarity, fortune: u32, rng: &mut Rng) -> Rarity {
    let chance = promotion_chance(fortune);
    if chance > 0
        && let Some(next) = rarity.next()
        && rng.below(10000) < chance as usize
    {
        return next;
    }
    rarity
}

impl World {
    pub(crate) fn lucky_grade(
        &mut self,
        base: Rarity,
        fortune: u32,
        events: &mut Vec<Event>,
    ) -> Rarity {
        let grade = promote(base, fortune, &mut self.luck);
        if grade != base {
            events.push(Event::Promoted(grade));
        }
        grade
    }

    // O baú é creditado na vitória, antes da animação. Nunca sorteia outra exclusiva.
    fn treasure(&mut self, boss: EnemyKind, fortune: u32, events: &mut Vec<Event>) {
        let Some(index) = boss_index(boss) else {
            return;
        };
        let realm = Realm::ALL[index];
        let weapons: Vec<_> = SwordId::of(realm).filter(|id| !id.exclusive()).collect();
        // O bônus usa um sorteio próprio para não deslocar o próximo drop do mundo.
        let seed = self.luck.below(u32::MAX as usize) as u32;
        let mut bonus_rng = Rng::new(seed as u64);
        let fragments = 12 + seed % 14;
        self.player.workshop.fragments = self.player.workshop.fragments.saturating_add(fragments);
        let mut items = Vec::new();
        let count = 1 + self.luck.below(3);
        let bonus = bonus_rng.below(3);
        for i in 0..count + bonus {
            let rng = if i < count {
                &mut self.luck
            } else {
                &mut bonus_rng
            };
            let base = rarity_of(0.55, 0.12, rng);
            let rarity = promote(base, fortune, rng);
            let item = if rng.below(2) == 0 {
                let id = weapons[rng.below(weapons.len())];
                self.player.receive_blade(Blade { id, rarity });
                Item::Weapon(id)
            } else {
                let kind = CharmKind::of(realm).nth(rng.below(3)).unwrap();
                self.player.bag.add(Charm { kind, rarity });
                Item::Amulet(kind)
            };
            items.push((item, rarity, rarity != base));
        }
        self.player.dress(&self.data);
        let extra = items.split_off(count);
        events.push(Event::Treasure(Treasure {
            boss,
            items,
            extra,
            fragments,
        }));
    }

    /// Sorteia o que um inimigo deixa. O prêmio de um chefe vai direto para a mão do jogador.
    pub(crate) fn leave_loot(&mut self, kind: EnemyKind, pos: Vec2, events: &mut Vec<Event>) {
        let fortune = self.fortune();
        let def = self.data.loot.drop(kind).clone();
        let realm = self.place.realm();
        if roll(&mut self.luck) < def.charm * (1.0 + self.player.bonus.luck) {
            let realm = realm.unwrap_or(def.likes.realm());
            let mut charm = draw(&def, realm, &mut self.luck);
            charm.rarity = self.lucky_grade(charm.rarity, fortune, events);
            if kind.elite() {
                events.push(Event::Dropped{item:Item::Amulet(charm.kind),rarity:charm.rarity,pos,automatic:true});
                self.collect(charm, events);
            } else {
                self.let_fall(Prize::Charm(charm), pos);
            }
        }
        if kind.boss() {
            self.boss_spoils(kind, fortune,pos, events);
            self.treasure(kind, fortune, events);
        } else if let Some(mut blade) = self.draw_blade(kind, realm) {
            blade.rarity = self.lucky_grade(blade.rarity, fortune, events);
            if kind.elite() {
                events.push(Event::Dropped{item:Item::Weapon(blade.id),rarity:blade.rarity,pos,automatic:true});
                self.collect_blade(blade, events);
            } else {
                let aside = Vec2 { x: 0.0, y: -7.0 };
                self.let_fall(Prize::Blade(blade), pos + aside);
            }
        }
        let feast = if self.player.bonus.feast { FEAST } else { 0.0 };
        if roll(&mut self.luck) < def.orb + feast {
            let aside = self.luck.below(17) as f32 - 8.0;
            self.let_fall(Prize::Orb, pos + Vec2 { x: aside, y: 5.0 });
        }
        self.player.heal(self.player.bonus.thirst, events);
    }

    pub fn let_fall(&mut self, prize: Prize, pos: Vec2) {
        self.drops.push(Drop { pos, prize, age: 0 });
    }

    /// Guarda um amuleto.
    pub fn collect(&mut self, charm: Charm, events: &mut Vec<Event>) {
        self.player.bag.add(charm);
        self.player.dress(&self.data);
        events.push(Event::Looted(charm));
    }

    /// O que está no chão vai até o jogador quando ele chega perto.
    pub(crate) fn gather(&mut self, events: &mut Vec<Event>) {
        let (at, alive) = (self.player.pos, self.player.alive());
        let hurt = self.player.hp < self.player.max_hp;
        let mut taken = Vec::new();
        self.drops.retain_mut(|drop| {
            drop.age += 1;
            if drop.age==1 && let Some((item,rarity))=drop.prize.equipment() {
                events.push(Event::Dropped{item,rarity,pos:drop.pos,automatic:false});
            }
            let orb = drop.prize == Prize::Orb;
            // Com a vida cheia, a gota fica no chão para depois.
            if alive && drop.age > POP && (hurt || !orb) {
                let way = at - drop.pos;
                if way.length() <= PICK_REACH {
                    taken.push(drop.prize);
                    return false;
                }
                if way.length() <= PULL_REACH {
                    drop.pos += way.normalized() * PULL_SPEED;
                }
            }
            !orb || drop.age < ORB_STEPS
        });
        for prize in taken {
            match prize {
                Prize::Orb => {
                    let amount = self.player.max_hp * self.data.loot.orb_heal;
                    self.player.heal(amount, events);
                }
                Prize::Charm(charm) => self.collect(charm, events),
                Prize::Blade(blade) => self.collect_blade(blade, events),
            }
        }
    }

    /// Põe ou tira um amuleto. Devolve `false` se não deu.
    pub fn wear_charm(&mut self, kind: CharmKind) -> bool {
        let done = self.player.bag.toggle(kind);
        self.player.dress(&self.data);
        done
    }

    /// Junta três amuletos iguais em um melhor.
    pub fn forge_charm(&mut self, kind: CharmKind) -> Option<Charm> {
        let made = self
            .player
            .bag
            .forge(kind, &mut self.player.workshop.fragments);
        self.player.dress(&self.data);
        made
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fortune_roll_is_single_and_cannot_pass_celestial() {
        let mut rng = Rng::new(1);
        for r in Rarity::ALL {
            let mut promoted = 0;
            for _ in 0..10_000 {
                assert_eq!(promote(r, 0, &mut rng), r);
                let result = promote(r, 1000, &mut rng);
                if result != r {
                    promoted += 1;
                    assert_eq!(Some(result), r.next());
                }
            }
            if r == Rarity::Celestial {
                assert_eq!(promoted, 0);
            } else {
                assert!((3800..4200).contains(&promoted));
            }
        }
    }
}
