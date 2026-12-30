//! As peças de armadura e os anéis dos inimigos e dos baús.
mod common;

use common::*;
use laminas_core::gear::AffixKind;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::gear::Slot;
use laminas_core::lands::Place;
use laminas_core::loot::{Rarity, Treasure};
use laminas_core::math::vec2;
use laminas_core::orb::OrbKind;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};
use std::sync::LazyLock;

const N: usize = 20_000;
const COMMON: [(EnemyKind, f32, f32); 12] = [
    (EnemyKind::Slime, 0.12, 0.06),
    (EnemyKind::Wolf, 0.13, 0.07),
    (EnemyKind::Skeleton, 0.14, 0.10),
    (EnemyKind::Guard, 0.15, 0.12),
    (EnemyKind::Leech, 0.16, 0.11),
    (EnemyKind::Acolyte, 0.16, 0.13),
    (EnemyKind::Scaled, 0.18, 0.14),
    (EnemyKind::Viper, 0.18, 0.12),
    (EnemyKind::Toad, 0.18, 0.13),
    (EnemyKind::Boar, 0.13, 0.07),
    (EnemyKind::BoneArcher, 0.14, 0.10),
    (EnemyKind::Lantern, 0.15, 0.12),
];

fn defeat(w: &mut World, kind: EnemyKind) -> Vec<Event> {
    w.drops.clear();
    w.spawn(kind, w.player.pos + vec2(100.0, 0.0));
    w.enemies.last_mut().unwrap().hp = 0.0;
    w.step(&NONE)
}

#[derive(Default)]
struct Counts {
    slots: [usize; 5],
    charms: usize,
    kept_rare: usize,
}

impl Counts {
    fn wear(&self) -> usize {
        self.slots.iter().sum()
    }
}

fn harvest(kind: EnemyKind, luck: f32) -> Counts {
    let mut w = arena(SwordId::VentoRaso);
    w.player.bonus.sheet.add(AffixKind::Luck, luck);
    let mut counts = Counts::default();
    for _ in 0..N {
        defeat(&mut w, kind);
        for drop in &w.drops {
            match drop.prize.equipment() {
                Some((Item::Wear(slot, _), rarity)) => {
                    counts.slots[slot as usize] += 1;
                    counts.kept_rare += usize::from(drop.kept && rarity >= Rarity::Rare);
                }
                Some((Item::Amulet(_), _)) => counts.charms += 1,
                _ => {}
            }
        }
    }
    counts
}

static FALLS: LazyLock<Vec<(EnemyKind, Counts)>> = LazyLock::new(|| {
    EnemyKind::ALL
        .into_iter()
        .filter(|k| !k.boss())
        .map(|k| (k, harvest(k, 0.0)))
        .collect()
});

fn near(actual: usize, total: usize, expected: f32) {
    let rate = actual as f32 / total as f32;
    assert!((rate - expected).abs() < 0.015, "{rate} ≠ {expected}");
}

#[test]
fn wear_falls_at_the_table_rate() {
    let data = data();
    for (kind, counts) in FALLS.iter() {
        let expected = COMMON
            .iter()
            .find(|row| row.0 == *kind)
            .map_or(0.50, |row| row.1);
        let def = data.loot.drops.iter().find(|d| d.kind == *kind).unwrap();
        assert_eq!(def.wear, expected);
        near(counts.wear(), N, expected);
    }
    near(harvest(EnemyKind::Slime, 1.0).wear(), N, 0.24);
}

#[test]
fn common_foes_leave_half_the_amulets() {
    let data = data();
    for (kind, counts) in FALLS.iter() {
        let expected = COMMON
            .iter()
            .find(|row| row.0 == *kind)
            .map_or(1.0, |row| row.2);
        let def = data.loot.drops.iter().find(|d| d.kind == *kind).unwrap();
        assert_eq!(def.charm, expected);
        near(counts.charms, N, expected);
    }
}

#[test]
fn one_in_five_is_a_ring() {
    let total = FALLS.iter().map(|(_, c)| c.wear()).sum();
    assert!(total > 0);
    for slot in [Slot::Ring, Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot] {
        near(
            FALLS.iter().map(|(_, c)| c.slots[slot as usize]).sum(),
            total,
            0.20,
        );
    }
}

#[test]
fn every_family_falls_everywhere() {
    for place in Place::ALL {
        let mut w = arena(SwordId::VentoRaso);
        w.place = place;
        let mut seen = [0; 4];
        for _ in 0..N {
            defeat(&mut w, EnemyKind::Slime);
            for d in &w.drops {
                if let Some((Item::Wear(_, family), _)) = d.prize.equipment() {
                    seen[family as usize] += 1;
                    assert!(!d.kept);
                }
            }
        }
        for count in seen {
            let rate = count as f32 / seen.iter().sum::<usize>() as f32;
            assert!((rate - 0.25).abs() < 0.04, "{place:?} {seen:?}");
        }
    }
}

#[test]
fn one_time_guards_keep_their_wear() {
    for (kind, counts) in FALLS.iter().filter(|(kind, _)| kind.elite()) {
        assert!(counts.wear() > 0, "{kind:?}");
        assert_eq!(counts.kept_rare, counts.wear(), "{kind:?}");
    }
}

fn boss_chest(w: &mut World, boss: EnemyKind) -> Treasure {
    defeat(w, boss)
        .into_iter()
        .find_map(|e| match e {
            Event::Treasure(t) => Some(t),
            _ => None,
        })
        .unwrap()
}

#[test]
fn every_boss_chest_has_wear_and_never_more_than_seven() {
    for boss in [EnemyKind::Bragar, EnemyKind::Akane, EnemyKind::Murasaki] {
        let mut w = arena(SwordId::VentoRaso);
        let player = w.player.clone();
        let mut types = [0; 3];
        let mut essences = [0; 4];
        let mut themes = [0; 4];
        for _ in 0..N {
            w.player.clone_from(&player);
            let chest = boss_chest(&mut w, boss);
            let rewards = &chest.rewards;
            for orb in &chest.orbs {
                if let OrbKind::Essence(family) = orb {
                    essences[*family as usize] += 1;
                }
            }
            let blade = w.player.gear_by(rewards[0].piece).unwrap();
            if !blade.sword().unwrap().exclusive() {
                themes[laminas_core::gear::Family::of(blade.realm()) as usize] += 1;
            }
            assert!((4..=7).contains(&rewards.len()));
            assert!(matches!(rewards[0].item, Item::Weapon(_)));
            assert!(matches!(rewards[1].item, Item::Amulet(_)));
            assert!(matches!(rewards[2].item, Item::Wear(..)));
            assert!(rewards[2].rarity >= Rarity::Rare);
            for r in &rewards[3..] {
                match r.item {
                    Item::Weapon(_) => types[0] += 1,
                    Item::Wear(..) => types[1] += 1,
                    Item::Amulet(_) => types[2] += 1,
                }
            }
        }
        assert_eq!(essences.iter().sum::<usize>(), N);
        for counts in [themes, essences] {
            for count in counts {
                near(count, counts.iter().sum(), 0.25);
            }
        }
        for (count, rate) in types.into_iter().zip([0.35, 0.45, 0.20]) {
            near(count, types.iter().sum(), rate);
        }
    }
}

#[test]
fn a_chest_without_an_amulet_still_guarantees_wear_and_promotes_it_once() {
    let mut w = arena(SwordId::VentoRaso);
    let boss = EnemyKind::Bragar;
    let def = w
        .data
        .loot
        .drops
        .iter_mut()
        .find(|d| d.kind == boss)
        .unwrap();
    def.charm = 0.0;
    def.rare = 0.0;
    def.legendary = 0.0;
    w.player.workshop.fortune = 1000;
    let player = w.player.clone();
    let mut promoted = 0;
    let mut shortest = usize::MAX;
    for _ in 0..N {
        w.player.clone_from(&player);
        let chest = boss_chest(&mut w, boss);
        shortest = shortest.min(chest.rewards.len());
        assert!((3..=6).contains(&chest.rewards.len()));
        let wear = &chest.rewards[1];
        assert!(matches!(wear.item, Item::Wear(..)));
        assert_eq!(
            wear.rarity,
            if wear.lucky {
                Rarity::Epic
            } else {
                Rarity::Rare
            }
        );
        promoted += usize::from(wear.lucky);
    }
    assert_eq!(shortest, 3);
    near(promoted, N, 0.40);
}
