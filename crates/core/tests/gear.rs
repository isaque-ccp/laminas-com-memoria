//! A peça: status sorteados, limitados pela raridade, e a comparação entre peças.
mod common;
use common::*;
use laminas_core::data::SwordId;
use laminas_core::gear::{Affix, AffixKind, Effect, Gear, compare};
use laminas_core::loot::Rarity;
use laminas_core::math::Rng;
use laminas_core::workshop::Item;

const DRAWS: usize = 20_000;

/// A tabela do desenho, de cada tier de I a V: chance em % por grau.
const ODDS: [[usize; 5]; 7] = [
    [100, 0, 0, 0, 0],
    [60, 40, 0, 0, 0],
    [30, 45, 25, 0, 0],
    [10, 45, 45, 0, 0],
    [0, 25, 45, 30, 0],
    [0, 0, 35, 45, 20],
    [0, 0, 15, 50, 35],
];

/// As faixas do desenho, por tipo (na ordem de `AffixKind::ALL`) e tier.
const RANGES: [[(u32, u32); 5]; 7] = [
    [(2, 3), (4, 5), (6, 8), (9, 11), (12, 15)],
    [(1, 1), (2, 2), (3, 4), (5, 6), (7, 9)],
    [(4, 6), (7, 10), (11, 15), (16, 21), (22, 28)],
    [(3, 5), (6, 9), (10, 14), (15, 20), (21, 28)],
    [(1, 1), (2, 2), (3, 4), (5, 6), (7, 8)],
    [(1, 1), (2, 2), (3, 3), (4, 5), (6, 7)],
    [(2, 3), (4, 5), (6, 8), (9, 11), (12, 15)],
];

fn item() -> Item {
    Item::Weapon(SwordId::VentoRaso)
}

fn rolled(rarity: Rarity, seed: u64) -> Vec<Gear> {
    let data = data();
    let mut rng = Rng::new(seed);
    (0..DRAWS as u32)
        .map(|id| Gear::roll(id, item(), rarity, &data.loot, &mut rng))
        .collect()
}

#[test]
fn the_edge_adds_to_worn_damage_in_the_comparison() {
    let data = data();
    let mut plain = Gear::plain(1, Item::Weapon(SwordId::Juramento), Rarity::Celestial);
    plain.affixes.clear();
    let mut sharp = Gear::plain(2, Item::Weapon(SwordId::Juramento), Rarity::Mythic);
    sharp.affixes = vec![Affix { kind: AffixKind::Edge, tier: 2, value: 5 }];
    assert!(compare(&sharp, Some(&plain), &data, 0.0).pace > 0);
    // Com 45% de dano vestido, 5% de Fio rendem menos que o grau perdido.
    assert!(compare(&sharp, Some(&plain), &data, 0.45).pace < 0);
}

#[test]
fn no_grade_passes_its_top_tier() {
    for rarity in Rarity::ALL {
        for gear in rolled(rarity, 1) {
            for a in &gear.affixes {
                assert!(
                    (1..=rarity.top_tier()).contains(&a.tier),
                    "{rarity:?} {a:?}"
                );
                let (lo, hi) = RANGES[a.kind as usize][a.tier as usize - 1];
                assert!((lo..=hi).contains(&a.value), "{rarity:?} {a:?}");
            }
        }
    }
}

#[test]
fn affixes_never_repeat_and_match_the_grade() {
    for rarity in Rarity::ALL {
        for gear in rolled(rarity, 2) {
            assert_eq!(gear.affixes.len(), rarity.affixes(), "{rarity:?}");
            for (i, a) in gear.affixes.iter().enumerate() {
                assert!(gear.affixes[i + 1..].iter().all(|b| b.kind != a.kind));
            }
        }
    }
}

#[test]
fn only_mythic_and_celestial_reach_tier_five_or_have_effects() {
    for rarity in Rarity::ALL {
        let pieces = rolled(rarity, 3);
        let high = rarity >= Rarity::Mythic;
        let mut seen = [false; 6];
        for gear in &pieces {
            assert_eq!(gear.effect.is_some(), high, "{rarity:?}");
            if let Some(effect) = gear.effect {
                seen[effect as usize] = true;
            }
            if !high {
                assert!(gear.affixes.iter().all(|a| a.tier < 5), "{rarity:?}");
            }
        }
        if high {
            assert_eq!(seen, [true; 6], "{rarity:?}");
            assert_eq!(Effect::of(item()).len(), 6);
        }
    }
}

#[test]
fn every_celestial_has_a_tier_five() {
    for gear in rolled(Rarity::Celestial, 4) {
        assert!(gear.affixes.iter().any(|a| a.tier == 5), "{gear:?}");
    }
}

#[test]
fn odds_follow_the_table() {
    for rarity in Rarity::ALL {
        let pieces = rolled(rarity, 5);
        let mut counts = [0usize; 5];
        let mut total = 0;
        for a in pieces.iter().flat_map(|g| &g.affixes) {
            counts[a.tier as usize - 1] += 1;
            total += 1;
        }
        let mut expected = ODDS[rarity as usize].map(|chance| chance as f64);
        if rarity == Rarity::Celestial {
            // Sem V em nenhum dos quatro (0,65⁴), um deles vira V. O ganho do V sai do III e do IV.
            let moved = 0.65f64.powi(4) / 4.0 * 100.0;
            expected[2] -= moved * 15.0 / 65.0;
            expected[3] -= moved * 50.0 / 65.0;
            expected[4] += moved;
        }
        for (tier, expected) in expected.into_iter().enumerate() {
            let found = counts[tier] as f64 * 100.0 / total as f64;
            assert!(
                (found - expected).abs() <= 2.0,
                "{rarity:?} tier {tier}: {found}"
            );
        }
    }
}

#[test]
fn raising_keeps_what_the_piece_had() {
    let data = data();
    for seed in 0..300 {
        let mut rng = Rng::new(seed);
        let mut gear = Gear::roll(1, item(), Rarity::Common, &data.loot, &mut rng);
        let mut effect = None;
        for rarity in Rarity::ALL.into_iter().skip(1) {
            let before: Vec<Affix> = gear.affixes.clone();
            assert!(gear.raise(&data.loot, &mut rng));
            assert_eq!(gear.rarity, rarity);
            assert_eq!(gear.affixes.len(), rarity.affixes());
            for old in &before {
                let now = gear.affixes.iter().find(|a| a.kind == old.kind);
                let now = now.expect("o status antigo continua");
                if rarity == Rarity::Celestial && now.tier == 5 && old.tier != 5 {
                    continue;
                }
                assert_eq!(now, old, "{rarity:?}");
            }
            if rarity == Rarity::Celestial {
                let changed = before.iter().filter(|old| !gear.affixes.contains(old));
                let had_five = before.iter().any(|a| a.tier == 5);
                assert!(changed.count() <= usize::from(!had_five), "{before:?}");
            }
            assert!(gear.affixes.iter().all(|a| a.tier <= rarity.top_tier()));
            if rarity < Rarity::Mythic {
                assert_eq!(gear.effect, None);
            } else {
                assert!(gear.effect.is_some());
                effect = effect.or(gear.effect);
                assert_eq!(gear.effect, effect, "o efeito não muda");
            }
        }
        assert!(gear.affixes.iter().any(|a| a.tier == 5));
        assert!(!gear.raise(&data.loot, &mut rng));
        assert_eq!(gear.rarity, Rarity::Celestial);
    }
}

#[test]
fn raising_to_a_grade_with_the_same_count_adds_nothing() {
    let data = data();
    let mut rng = Rng::new(9);
    let mut gear = Gear::roll(1, item(), Rarity::Uncommon, &data.loot, &mut rng);
    let kinds: Vec<AffixKind> = gear.affixes.iter().map(|a| a.kind).collect();
    assert!(gear.raise(&data.loot, &mut rng));
    assert_eq!(gear.rarity, Rarity::Rare);
    assert_eq!(
        gear.affixes.iter().map(|a| a.kind).collect::<Vec<_>>(),
        kinds
    );
}

#[test]
fn comparison_covers_weapons_of_different_speeds() {
    let data = data();
    let mut rng = Rng::new(7);
    let venom = Gear::roll(
        1,
        Item::Weapon(SwordId::Presa),
        Rarity::Common,
        &data.loot,
        &mut rng,
    );
    let smith = Gear::roll(
        2,
        Item::Weapon(SwordId::VentoRaso),
        Rarity::Rare,
        &data.loot,
        &mut rng,
    );
    let up = compare(&venom, Some(&smith), &data, 0.0);
    assert!(up.pace > 0, "{}", up.pace);
    let same = compare(&venom, Some(&venom), &data, 0.0);
    assert_eq!(same.pace, 0);
    assert!(same.rows.iter().all(|(_, new, old)| new == old));
    // Sem a peça atual, todos os status são ganhos.
    let bare = compare(&venom, None, &data, 0.0);
    assert!(bare.rows.iter().all(|(_, new, old)| *new > 0 && *old == 0));
}

#[test]
fn pace_combines_strength_speed_grade_and_edge() {
    let data = data();
    let def = data.sword(SwordId::VentoRaso);
    let mut gear = Gear::plain(1, item(), Rarity::Common);
    let base = def.base / def.light_s;
    assert!((gear.pace(&data, 0.0) - base).abs() < 1e-4);
    gear.rarity = Rarity::Celestial;
    gear.affixes.push(Affix {
        kind: AffixKind::Edge,
        tier: 5,
        value: 15,
    });
    assert!((gear.pace(&data, 0.0) - base * 1.25 * 1.15).abs() < 1e-3);
    let amulet = Gear::plain(
        2,
        Item::Amulet(laminas_core::loot::CharmKind::Fang),
        Rarity::Epic,
    );
    assert_eq!(amulet.pace(&data, 0.0), 0.0);
    assert_eq!(amulet.sword(), None);
}

#[test]
fn comparison_rows_list_only_what_either_piece_has() {
    let data = data();
    let affix = |kind, value| Affix {
        kind,
        tier: 1,
        value,
    };
    let mut new = Gear::plain(1, item(), Rarity::Uncommon);
    new.affixes = vec![affix(AffixKind::Rhythm, 4), affix(AffixKind::Edge, 3)];
    let mut old = Gear::plain(2, item(), Rarity::Uncommon);
    old.affixes = vec![affix(AffixKind::Edge, 2), affix(AffixKind::Light, 5)];
    let found = compare(&new, Some(&old), &data, 0.0);
    let rows = vec![
        (AffixKind::Edge, 3, 2),
        (AffixKind::Rhythm, 4, 0),
        (AffixKind::Light, 0, 5),
    ];
    assert_eq!(found.rows, rows);
    // 1,03 contra 1,02 de Fio, na mesma arma e no mesmo grau.
    assert_eq!(found.pace, 1);
    // Sem a peça atual não há porcentagem a mostrar.
    assert_eq!(compare(&new, None, &data, 0.0).pace, 0);
    // Amuleto não tem dano por segundo, de um lado nem do outro.
    let amulet = Gear::plain(
        3,
        Item::Amulet(laminas_core::loot::CharmKind::Fang),
        Rarity::Epic,
    );
    assert_eq!(compare(&amulet, Some(&old), &data, 0.0).pace, 0);
    assert_eq!(compare(&new, Some(&amulet), &data, 0.0).pace, 0);
}
