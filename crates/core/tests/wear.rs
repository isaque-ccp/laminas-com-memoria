mod common;
use common::data;
use laminas_core::data::SwordId;
use laminas_core::gear::{
    AffixKind::{self, *},
    Effect::{self, *},
    Family, Gear,
    Slot::{self, *},
    Spot,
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
/// Onde cada status nasce, pela tabela do desenho.
fn allowed(slot: Slot) -> &'static [AffixKind] {
    match slot {
        Helm => &[
            Skill, Life, Ward, Mana, Guard, Area, Thirst, Mend, FireRes, BloodRes, VenomRes, Luck,
        ],
        Glove => &[
            Edge, Fire, Venom, Blood, Weight, Life, Ward, Keen, Cruel, Haste, Burn, Poison, Bleed,
            ManaHit, LifeHit, Thirst, Rhythm,
        ],
        Belt => &[
            Weight, Life, Ward, Mana, Breath, Guard, Mend, FireRes, BloodRes, VenomRes, Rhythm,
        ],
        Boot => &[
            Life, Ward, Breath, Guard, FireRes, BloodRes, VenomRes, Rhythm, Light, Stride, Luck,
        ],
        Ring => &[
            Edge, Fire, Venom, Blood, Skill, Mana, Keen, Cruel, Haste, Burn, Poison, Bleed, Linger,
            ManaHit, LifeHit, Luck,
        ],
        Amulet => &[
            Fire, Venom, Blood, Skill, Life, Mana, Breath, Keen, Cruel, Linger, Area, Mend, FireRes,
            BloodRes, VenomRes, Light, Luck,
        ],
    }
}

const SWORD: [AffixKind; 19] = [
    Edge, Fire, Venom, Blood, Skill, Weight, Mana, Guard, Keen, Cruel, Haste, Burn, Poison, Bleed,
    Linger, Area, ManaHit, LifeHit, Thirst,
];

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
    let mut seen = [[false; 30]; 6];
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
    let loot = data().loot;
    draws(|_, g| {
        let r = g.rarity as usize;
        let empty = [1, 2, 3, 4, 5, 6, 6][r] - g.affixes.len();
        assert!(empty <= usize::from(g.rarity >= Rarity::Rare));
        for a in &g.affixes {
            assert!(([1u8, 1, 1, 1, 2, 3, 3][r].min(g.top_tier())..=g.top_tier()).contains(&a.tier));
            let (lo, hi) = loot.affixes[a.kind as usize].tiers[a.tier as usize - 1];
            let range = (lo * 10.0).round() as u32..=(hi * 10.0).round() as u32;
            assert!(range.contains(&a.value), "{a:?}");
        }
        if g.rarity == Rarity::Celestial {
            assert!(g.affixes.iter().any(|a| a.tier == g.top_tier()));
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
fn swords_roll_only_their_own_affixes() {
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
            assert!(g.affixes.iter().all(|a| SWORD.contains(&a.kind)), "{g:?}");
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
                assert_eq!(g.affixes.len(), old.affixes.len());
                assert!(g.affixes.iter().all(|a| allowed(slot).contains(&a.kind)));
                assert!(old.affixes.iter().all(|a| g.affixes.contains(a)
                    || (grade == Rarity::Celestial
                        && g.affixes.iter().any(|b| b.kind == a.kind && b.tier == g.top_tier()))));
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
    for a in &loot.affixes {
        assert_eq!(a.spots.contains(&Spot::Weapon), SWORD.contains(&a.kind), "{:?}", a.kind);
        for slot in Slot::ALL {
            let found = a.spots.contains(&Spot::Slot(slot));
            assert_eq!(found, allowed(slot).contains(&a.kind), "{:?} {slot:?}", a.kind);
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
