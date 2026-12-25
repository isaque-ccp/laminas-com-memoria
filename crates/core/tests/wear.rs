mod common;
use common::data;
use laminas_core::data::SwordId;
use laminas_core::gear::{
    AffixKind::{self, *},
    Effect::{self, *},
    Family, Gear,
    Slot::{self, *},
};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::Rng;
use laminas_core::workshop::Item;

const POWERS: [[f32; 7]; 5] = [
    [8., 12., 17., 23., 30., 38., 46.],
    [0.01, 0.015, 0.02, 0.03, 0.04, 0.05, 0.06],
    [6., 9., 12., 16., 20., 25., 30.],
    [0.01, 0.02, 0.02, 0.03, 0.04, 0.05, 0.06],
    [0.01, 0.01, 0.01, 0.02, 0.02, 0.03, 0.03],
];
const RANGES: [[(u32, u32); 5]; 11] = [
    [(1, 1), (1, 1), (2, 2), (2, 2), (3, 3)],
    [(1, 1), (1, 1), (1, 1), (2, 2), (2, 2)],
    [(1, 2), (2, 3), (4, 4), (5, 6), (7, 8)],
    [(1, 1), (2, 2), (3, 3), (4, 5), (6, 7)],
    [(1, 1), (1, 1), (2, 2), (2, 2), (3, 3)],
    [(1, 1), (2, 2), (3, 3), (4, 4), (5, 5)],
    [(1, 1), (1, 1), (2, 2), (3, 3), (4, 4)],
    [(2, 3), (4, 5), (6, 7), (8, 10), (11, 14)],
    [(2, 2), (3, 4), (5, 6), (7, 8), (9, 11)],
    [(2, 3), (4, 5), (6, 8), (9, 11), (12, 15)],
    [(3, 4), (5, 6), (7, 9), (10, 12), (13, 16)],
];

fn allowed(slot: Slot) -> &'static [AffixKind] {
    match slot {
        Helm => &[Guard, Thirst, Life, Mend, Luck],
        Glove => &[Edge, Weight, Rhythm, Thirst, Breath],
        Belt => &[Rhythm, Guard, Life, Breath, Mend],
        Boot => &[Rhythm, Light, Life, Breath, Luck],
        Ring => &[Edge, Keen, Weight, Thirst, Luck],
        Amulet => &[Keen, Guard, Light, Life, Breath, Mend, Luck],
    }
}

fn item(slot: Slot, i: usize) -> Item {
    if slot == Amulet {
        Item::Amulet(CharmKind::ALL[i % 9])
    } else {
        Item::Wear(slot, Family::ALL[i % 4])
    }
}

fn draws(mut check: impl FnMut(Slot, &Gear)) {
    let loot = data().loot;
    let mut rng = Rng::new(753);
    for slot in Slot::ALL {
        for grade in Rarity::ALL {
            for i in 0..20_000 {
                check(
                    slot,
                    &Gear::roll(i as u32, item(slot, i), grade, &loot, &mut rng),
                );
            }
        }
    }
}

#[test]
fn each_slot_only_rolls_its_own_affixes() {
    let mut seen = [[false; 11]; 6];
    draws(|slot, g| {
        for (i, a) in g.affixes.iter().enumerate() {
            assert!(allowed(slot).contains(&a.kind));
            assert!(g.affixes[..i].iter().all(|b| b.kind != a.kind));
            seen[slot as usize][a.kind as usize] = true;
        }
    });
    for slot in Slot::ALL {
        for &kind in allowed(slot) {
            assert!(seen[slot as usize][kind as usize]);
        }
    }
}

#[test]
fn wear_follows_the_grade() {
    draws(|_, g| {
        let r = g.rarity as usize;
        assert_eq!(g.affixes.len(), [1, 2, 2, 3, 3, 4, 4][r]);
        for a in &g.affixes {
            assert!(([1, 1, 1, 1, 2, 3, 3][r]..=[1, 2, 3, 3, 4, 5, 5][r]).contains(&a.tier));
            let (lo, hi) = RANGES[a.kind as usize][a.tier as usize - 1];
            assert!((lo..=hi).contains(&a.value));
        }
        if g.rarity == Rarity::Celestial {
            assert!(g.affixes.iter().any(|a| a.tier == 5));
        }
    });
}

#[test]
fn only_rings_and_amulets_have_effects_and_only_their_own() {
    let mut seen = std::collections::HashSet::new();
    draws(|slot, g| {
        let pool: &[Effect] = match slot {
            Ring => &[RedDrop, SharpSwap, SteelBreath],
            Amulet => &[SecondChance, LiveStep, ThickHide, EtherealBody],
            _ => &[],
        };
        assert_eq!(Effect::of(g.item), pool);
        assert_eq!(
            g.effect.is_some(),
            g.rarity >= Rarity::Mythic && !pool.is_empty()
        );
        if let Some(e) = g.effect {
            assert!(pool.contains(&e));
            seen.insert(e);
        }
    });
    assert_eq!(seen.len(), 7);
}

#[test]
fn swords_roll_as_before() {
    let loot = data().loot;
    let mut rng = Rng::new(55);
    let sword = Item::Weapon(SwordId::VentoRaso);
    assert_eq!(
        Effect::of(sword),
        &[GhostCut, Echo, Ruin, Harvest, LastThread, Bastion]
    );
    for grade in Rarity::ALL {
        for i in 0..20_000 {
            let g = Gear::roll(i, sword, grade, &loot, &mut rng);
            assert_eq!(g.power(&loot), 0.);
            assert!(
                g.affixes
                    .iter()
                    .all(|a| [Edge, Keen, Weight, Rhythm, Guard, Thirst, Light].contains(&a.kind))
            );
            assert!(g.effect.is_none_or(|e| Effect::of(sword).contains(&e)));
        }
    }
}

#[test]
fn raising_wear_keeps_what_it_had() {
    let loot = data().loot;
    let mut rng = Rng::new(39);
    for slot in Slot::ALL {
        for i in 0..20_000 {
            let mut g = Gear::roll(i as u32, item(slot, i), Rarity::Common, &loot, &mut rng);
            for grade in Rarity::ALL.into_iter().skip(1) {
                let old = g.clone();
                assert!(g.raise(&loot, &mut rng));
                assert_eq!(g.rarity, grade);
                assert_eq!(g.affixes.len(), grade.affixes());
                assert!(g.affixes.iter().all(|a| allowed(slot).contains(&a.kind)));
                assert!(old.affixes.iter().all(|a| g.affixes.contains(a)
                    || (grade == Rarity::Celestial
                        && g.affixes.iter().any(|b| b.kind == a.kind && b.tier == 5))));
                assert_eq!(
                    g.effect.is_some(),
                    grade >= Rarity::Mythic && matches!(slot, Ring | Amulet)
                );
                if old.effect.is_some() {
                    assert_eq!(g.effect, old.effect);
                }
            }
            assert!(!g.raise(&loot, &mut rng));
        }
    }
}

#[test]
fn the_tables_match_the_design() {
    let loot = data().loot;
    assert_eq!(Slot::ALL, [Helm, Glove, Belt, Boot, Ring, Amulet]);
    assert_eq!(loot.wear.powers, POWERS);
    assert_eq!(loot.wear.affixes.len(), 11);
    for a in &loot.wear.affixes {
        assert_eq!(a.tiers, RANGES[a.kind as usize]);
        for slot in Slot::ALL {
            assert_eq!(a.slots.contains(&slot), allowed(slot).contains(&a.kind));
        }
    }
    for slot in Slot::ALL {
        for i in 0..9 {
            let it = item(slot, i);
            assert_eq!(it.slot(), Some(slot));
            for grade in Rarity::ALL {
                let expected = match it {
                    Item::Amulet(k) => loot.charm(k).powers[grade as usize],
                    _ => POWERS[slot as usize][grade as usize],
                };
                assert_eq!(Gear::plain(1, it, grade).power(&loot), expected);
            }
        }
    }
    for family in Family::ALL {
        assert_eq!(Family::of(family.realm()), family);
    }
    assert_eq!(Family::of(None), Family::Wanderer);
}
