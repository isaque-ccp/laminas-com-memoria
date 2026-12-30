//! A Forja muda a peça de verdade, inclusive quando ela já está em uso.
mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::{
    Affix, AffixKind, AffixKind::*, Effect, Family, Gear, GearId, Side, Slot,
};
use laminas_core::lands::Place;
use laminas_core::loot::{ORB_STEPS, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Rng, vec2};
use laminas_core::orb::{OrbKind, OrbKind::*, OrbRefusal, Pouch};
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const SWORD: SwordId = SwordId::VentoRaso;
const GLOVE: Item = Item::Wear(Slot::Glove, Family::Forge);
const RING: Item = Item::Wear(Slot::Ring, Family::Blood);
const ESSENCES: [(Family, [AffixKind; 2]); 4] = [
    (Family::Wanderer, [Haste, Skill]),
    (Family::Forge, [Fire, Burn]),
    (Family::Blood, [Blood, Cruel]),
    (Family::Venom, [Venom, Poison]),
];

fn piece(w: &mut World, item: Item, rarity: Rarity, stats: &[AffixKind]) -> Gear {
    let mut g = w.roll_at(item, rarity, None, 30);
    g.affixes = stats
        .iter()
        .map(|&k| g.draw(k, 1, &w.data.loot, &mut Rng::new(3)))
        .collect();
    g
}

fn give(w: &mut World, g: Gear) -> GearId {
    let id = g.id;
    let wear = g.item.slot().is_some();
    w.collect_gear(g, &mut vec![]);
    if wear {
        assert!(w.wear(id));
    } else {
        assert!(w.player.equip_gear(0, id));
    }
    id
}

fn apply(w: &mut World, orb: OrbKind, id: GearId, choice: Option<AffixKind>) -> Gear {
    w.player.orbs.add(orb, 1);
    let before = w.player.gear_by(id).unwrap().clone();
    let n = w.player.orbs.count(orb);
    assert_eq!(w.orb_fits(orb, id, choice), Ok(()));
    let change = w.use_orb(orb, id, choice).unwrap();
    assert_eq!(change.before, before);
    assert_eq!(w.player.gear_by(id), Some(&change.after));
    assert_eq!(w.player.orbs.count(orb), n - 1);
    change.after
}

fn refused(w: &mut World, orb: OrbKind, id: GearId, choice: Option<AffixKind>, why: OrbRefusal) {
    w.player.orbs.add(orb, 1);
    let before = to_text(w);
    assert_eq!(w.orb_fits(orb, id, choice), Err(why));
    assert_eq!(w.use_orb(orb, id, choice).unwrap_err(), why);
    assert_eq!(to_text(w), before);
    assert!(!why.to_string().is_empty() && why.to_string().chars().count() <= 45);
}

#[test]
fn the_shop_charges_the_table_and_never_sells_a_curse() {
    let mut w = arena(SWORD);
    let prices = [10, 25, 30, 40, 50, 60, 80, 150, 0, 60, 60, 60, 60];
    for (orb, price) in OrbKind::ALL.into_iter().zip(prices) {
        let def = w.data.orbs.iter().find(|row| row.kind == orb).unwrap();
        assert!(!def.name.is_empty() && !def.text.is_empty() && def.text.chars().count() <= 45);
        assert_eq!(def.price, (orb != Curse).then_some(price));
        w.player.workshop.fragments = price.saturating_sub(1);
        assert!(!w.buy_orb(orb));
        assert_eq!(w.player.orbs.count(orb), 0);
        w.player.workshop.fragments = 200;
        assert_eq!(w.buy_orb(orb), orb != Curse);
        assert_eq!(w.player.workshop.fragments, 200 - price);
        assert_eq!(w.player.orbs.count(orb), u32::from(orb != Curse));
    }
    w.player.orbs.add(Chance, u32::MAX);
    assert!(!w.buy_orb(Chance));
    assert_eq!(w.player.orbs.count(Chance), u32::MAX);
}

#[test]
fn all_orbs_on_protected_worn_ethereal_pieces_full_and_with_room() {
    for full in [false, true] {
        for orb in OrbKind::ALL {
            let mut w = arena(SWORD);
            let stats = [Edge, Fire, Blood, Haste, Burn, Poison];
            let mut g = piece(
                &mut w,
                GLOVE,
                Rarity::Mythic,
                &stats[..5 + usize::from(full)],
            );
            g.ethereal = true;
            g.favorite = true;
            g.sealed = Some(Edge);
            let locked = g.affixes[0];
            let id = give(&mut w, g);
            let choice = match orb {
                Seal => Some(Haste),
                Essence(_) => Some(w.orb_choices(orb, id)[0]),
                _ => None,
            };
            if orb == Soul || (orb == Growth && full) {
                let why = if orb == Soul {
                    OrbRefusal::NoEffect
                } else {
                    OrbRefusal::NoRoom
                };
                refused(&mut w, orb, id, choice, why);
                continue;
            }
            let after = apply(&mut w, orb, id, choice);
            assert!(after.affixes.contains(&locked));
            assert!(after.favorite && w.player.wears(id));
            assert_eq!(after.ethereal, orb != Ether);
            assert_eq!(after.sealed, if orb == Seal { choice } else { None });
            let count =
                5 + usize::from(full) + usize::from(orb == Growth) - usize::from(orb == Void);
            assert_eq!(after.affixes.len(), count);
            for side in [Side::Force, Side::Way] {
                assert!(
                    after
                        .affixes
                        .iter()
                        .filter(|a| a.kind.side() == side)
                        .count()
                        <= 3
                );
            }
            for (i, a) in after.affixes.iter().enumerate() {
                assert!(!after.affixes[..i].iter().any(|b| b.kind == a.kind));
            }
            if let Essence(_) = orb {
                assert!(
                    after
                        .affixes
                        .iter()
                        .any(|a| Some(a.kind) == choice && a.tier == 5)
                );
            }
        }
    }
}

#[test]
fn a_refusal_keeps_the_seal_count_and_dice_then_one_success_breaks_the_seal() {
    let mut w = game(ClassId::Ronin, 7);
    let g = piece(&mut w, RING, Rarity::Common, &[Keen]);
    let id = give(&mut w, g);
    assert_eq!(w.use_orb(Chance, id, None).unwrap_err(), OrbRefusal::None);
    refused(&mut w, Measure, id, None, OrbRefusal::NothingChanges);
    refused(&mut w, Seal, id, None, OrbRefusal::NeedsChoice);
    refused(&mut w, Seal, id, Some(Fire), OrbRefusal::WrongPiece);
    assert_eq!(w.orb_choices(Seal, id), vec![Keen]);
    apply(&mut w, Seal, id, Some(Keen));
    refused(&mut w, Seal, id, Some(Keen), OrbRefusal::NothingChanges);
    refused(&mut w, Chance, id, None, OrbRefusal::NothingChanges);
    refused(&mut w, Void, id, None, OrbRefusal::NothingToTake);
    refused(&mut w, Ether, id, None, OrbRefusal::NotArmor);
    refused(&mut w, Growth, id, None, OrbRefusal::NoRoom);
    assert_eq!(w.player.gear_by(id).unwrap().sealed, Some(Keen));
    w.player.workshop.fragments = 100;
    assert!(w.upgrade(id));
    let g = apply(&mut w, Growth, id, None);
    assert_eq!(g.sealed, None);
    assert_eq!(g.affixes.len(), 2);
    let g = apply(&mut w, Seal, id, Some(g.affixes[1].kind));
    assert_eq!(apply(&mut w, Void, id, None).affixes, [g.affixes[1]]);
    assert!(apply(&mut w, Void, id, None).affixes.is_empty());
    refused(&mut w, Chance, id, None, OrbRefusal::NothingChanges);
}

#[test]
fn measure_always_changes_a_value_and_temper_stops_at_the_cap() {
    let mut w = arena(SWORD);
    let mut g = piece(&mut w, RING, Rarity::Rare, &[Edge, Keen, Cruel]);
    g.sealed = Some(Cruel);
    let id = give(&mut w, g);
    for _ in 0..100 {
        apply(&mut w, Seal, id, Some(Edge)).sealed.unwrap();
        let before = w.player.gear_by(id).unwrap().affixes.clone();
        let after = apply(&mut w, Measure, id, None);
        assert_eq!(after.affixes[..2], before[..2]);
        assert_ne!(after.affixes[2].value, before[2].value);
        assert_eq!(after.affixes[2].tier, 1);
    }
    for i in 1..=6 {
        let after = apply(&mut w, Temper, id, None);
        assert_eq!(after.affixes.iter().map(|a| a.tier).sum::<u8>(), 3 + i);
        assert!(after.affixes.iter().all(|a| a.tier <= 3));
    }
    refused(&mut w, Temper, id, None, OrbRefusal::TopTier);
}

#[test]
fn essences_only_offer_legal_choices_and_keep_the_seal() {
    let mut w = arena(SWORD);
    let g = piece(
        &mut w,
        Item::Weapon(SWORD),
        Rarity::Legendary,
        &[Edge, Fire, Haste, Burn],
    );
    let id = give(&mut w, g);
    for (family, pair) in ESSENCES {
        let orb = Essence(family);
        assert_eq!(w.orb_choices(orb, id), pair);
        refused(&mut w, orb, id, None, OrbRefusal::NeedsChoice);
        refused(&mut w, orb, id, Some(Edge), OrbRefusal::WrongPiece);
        for k in pair {
            let after = apply(&mut w, orb, id, Some(k));
            assert_eq!(after.affixes.len(), 4);
            assert!(after.affixes.iter().any(|a| a.kind == k && a.tier == 4));
        }
    }
    let mut g = piece(&mut w, GLOVE, Rarity::Uncommon, &[Edge, Haste]);
    g.sealed = Some(Edge);
    let id = give(&mut w, g);
    let forge = Essence(Family::Forge);
    assert_eq!(w.orb_choices(forge, id), [Burn]);
    refused(&mut w, forge, id, Some(Fire), OrbRefusal::NoRoom);
    let g = apply(&mut w, forge, id, Some(Burn));
    assert_eq!(g.affixes[0].kind, Edge);
    let g = piece(
        &mut w,
        Item::Wear(Slot::Boot, Family::Blood),
        Rarity::Rare,
        &[Life, Light],
    );
    let id = give(&mut w, g);
    assert!(w.orb_choices(forge, id).is_empty());
    refused(&mut w, forge, id, Some(Fire), OrbRefusal::WrongPiece);
}

#[test]
fn soul_replaces_the_effect_and_spends_the_seal() {
    let mut w = arena(SWORD);
    for item in [
        RING,
        Item::Weapon(SWORD),
        Item::Amulet(laminas_core::loot::CharmKind::Heart),
    ] {
        for rarity in [Rarity::Mythic, Rarity::Celestial] {
            let mut g = w.roll_gear(item, rarity);
            g.sealed = Some(g.affixes[0].kind);
            let before = g.clone();
            let id = give(&mut w, g);
            let after = apply(&mut w, Soul, id, None);
            assert!(Effect::of(item).contains(&after.effect.unwrap()));
            assert_ne!(after.effect, before.effect);
            assert_eq!(after.affixes, before.affixes);
            assert_eq!(after.sealed, None);
        }
    }
}

#[test]
fn ether_toggles_without_refilling_and_a_dormant_ward_stays_on_the_piece() {
    let mut w = arena(SWORD);
    for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot] {
        let mut g = piece(
            &mut w,
            Item::Wear(slot, Family::Blood),
            Rarity::Rare,
            &[Ward, Life],
        );
        g.ethereal = true;
        let id = give(&mut w, g);
        assert!(w.player.stat(Ward) > 0.0);
        w.player.hp = 5.;
        w.player.mana = 3.;
        w.player.ward = 1.;
        let plain = apply(&mut w, Ether, id, None);
        assert!(plain.value(Ward) > 0 && !plain.ethereal);
        assert_eq!(
            (w.player.stat(Ward), w.player.ward, w.player.max_ward),
            (0., 0., 0.)
        );
        assert!(apply(&mut w, Ether, id, None).ethereal);
        assert!(w.player.stat(Ward) > 0. && w.player.max_ward > 1.);
        assert_eq!((w.player.hp, w.player.ward, w.player.mana), (5., 0., 3.));
        w.take_off(slot);
    }
}

#[test]
fn a_worn_glove_changes_the_next_blow_and_does_not_fill_anything() {
    let damage = |change: bool| {
        let mut w = arena(SWORD);
        let mut g = piece(&mut w, GLOVE, Rarity::Mythic, &[Edge]);
        g.affixes[0] = Affix {
            kind: Edge,
            tier: 5,
            value: 150,
        };
        g.ethereal = true;
        let id = give(&mut w, g);
        dummy(&mut w, vec2(15., 0.));
        w.player.hp = 12.;
        w.player.ward = 1.;
        w.player.mana = 2.;
        w.step(&LIGHT);
        let before = (w.player.hp, w.player.ward, w.player.mana);
        if change {
            apply(&mut w, Void, id, None);
            assert_eq!((w.player.hp, w.player.ward, w.player.mana), before);
        }
        let first = hits(&run(&mut w, NONE, 60))[0];
        let next = hits(&tap(&mut w, LIGHT, 60))[0];
        (first, next)
    };
    let (kept, changed) = (damage(false), damage(true));
    assert_eq!(kept.0, changed.0);
    assert!(kept.1 > changed.1);
}

#[test]
fn celestial_rerolls_keep_a_five_even_when_a_lower_tier_is_sealed() {
    let mut w = arena(SWORD);
    let mut g = piece(
        &mut w,
        RING,
        Rarity::Celestial,
        &[Edge, Fire, Blood, Haste, Burn],
    );
    g.affixes[4].tier = 5;
    let edge = g.affixes[0];
    let id = give(&mut w, g);
    for _ in 0..500 {
        apply(&mut w, Seal, id, Some(Edge));
        let g = apply(&mut w, Chance, id, None);
        assert!(g.affixes.contains(&edge) && g.affixes.iter().any(|a| a.tier == 5));
        assert_eq!(g.affixes.len(), 5);
    }
}

#[test]
fn the_four_curse_outcomes_are_equal_and_final() {
    let mut w = arena(SWORD);
    let mut counts = [0; 4];
    for i in 0..10_000 {
        let mut g = piece(
            &mut w,
            Item::Weapon(SWORD),
            Rarity::Mythic,
            &[Edge, Fire, Haste, Burn],
        );
        g.sealed = Some(Edge);
        let locked = g.affixes[0];
        let before = g.clone();
        let id = give(&mut w, g);
        let after = apply(&mut w, Curse, id, None);
        assert!(after.cursed && after.sealed.is_none() && after.affixes.contains(&locked));
        if let Some(extra) = after.extra {
            assert!(Effect::of(after.item).contains(&extra) && Some(extra) != after.effect);
            counts[3] += 1;
        } else if let Some(a) = after.affixes.iter().find(|a| a.tier == 6) {
            let top = w.data.loot.affixes[a.kind as usize].tiers[4].1;
            assert_eq!(a.value, (top * 2. * 1.3 * 10.).round() as u32);
            counts[2] += 1;
        } else if after.affixes == before.affixes {
            counts[0] += 1;
        } else {
            counts[1] += 1;
        }
        if i % 100 == 99 {
            w = World::arena(w.data, ClassId::Ronin, SWORD, i + 1);
        }
    }
    for n in counts {
        assert!((2300..=2700).contains(&n), "{counts:?}");
    }
    let g = piece(&mut w, GLOVE, Rarity::Epic, &[Edge, Fire, Haste, Burn]);
    let id = give(&mut w, g);
    apply(&mut w, Curse, id, None);
    w.player.workshop.fragments = 10_000;
    assert!(w.player.upgrade_price(id).is_none() && !w.upgrade(id));
    for orb in OrbKind::ALL {
        refused(&mut w, orb, id, None, OrbRefusal::Cursed);
    }
    w.take_off(Slot::Glove);
    assert!(w.player.recycle_pieces(&[id]).is_some());
}

#[test]
fn displayed_chances_match_twenty_thousand_actual_rolls() {
    for (orb, choice) in [
        (Chance, None),
        (Growth, None),
        (Essence(Family::Forge), Some(Burn)),
        (Void, None),
        (Curse, None),
    ] {
        let mut w = arena(SWORD);
        let mut total = [0; 30];
        let mut odds = Vec::new();
        for i in 0..20_000 {
            let mut g = piece(
                &mut w,
                RING,
                Rarity::Mythic,
                &[Edge, Fire, Blood, Haste, Burn],
            );
            g.sealed = Some(Edge);
            let id = give(&mut w, g);
            if i == 0 {
                odds = if choice.is_some() {
                    w.outcomes_for(orb, id, choice)
                } else {
                    w.outcomes(orb, id)
                };
                assert!(
                    odds.iter()
                        .any(|o| o.kind == Edge && o.chance == 1. && o.tier == 1)
                );
            }
            let after = apply(&mut w, orb, id, choice);
            for a in after.affixes {
                total[a.kind as usize] += 1;
            }
            w.take_off(Slot::Ring);
            assert!(w.player.recycle_pieces(&[id]).is_some());
        }
        for k in AffixKind::ALL {
            let actual = total[k as usize] as f32 / 20_000.;
            let shown = odds.iter().find(|o| o.kind == k).map_or(0., |o| o.chance);
            assert!(
                (shown - actual).abs() <= 0.015,
                "{orb:?} {k:?}: {shown} e {actual}"
            );
        }
    }
}

#[test]
fn saving_keeps_the_spend_effects_seal_and_exact_next_roll() {
    let mut w = game(ClassId::Ronin, 1003);
    let mut g = piece(&mut w, RING, Rarity::Mythic, &[Edge, Fire, Haste, Burn]);
    g.sealed = Some(Edge);
    let id = give(&mut w, g);
    w.player.orbs.add(Chance, 11);
    let text = to_text(&w);
    let mut again = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(again.player.gear_by(id), w.player.gear_by(id));
    for _ in 0..10 {
        let after = w.use_orb(Chance, id, None).unwrap();
        assert_eq!(after.after, again.use_orb(Chance, id, None).unwrap().after);
    }
    for _ in 0..100 {
        let g = w.roll_gear(RING, Rarity::Mythic);
        let id = give(&mut w, g);
        if apply(&mut w, Curse, id, None).extra.is_some() {
            let saved = from_text(&to_text(&w), data(), all_lands()).unwrap();
            assert_eq!(saved.player.orbs.count(Chance), 1);
            assert_eq!(saved.player.gear(), w.player.gear());
            return;
        }
    }
    panic!("nenhuma maldição com efeito extra");
}

fn floor(w: &World) -> Vec<OrbKind> {
    w.drops
        .iter()
        .filter_map(|d| match d.prize {
            Prize::Craft(orb) => Some(orb),
            _ => None,
        })
        .collect()
}

fn simple(orb: OrbKind) -> bool {
    matches!(orb, Chance | Growth | Measure)
}

fn strong(orb: OrbKind) -> bool {
    matches!(orb, Void | Ether | Temper | Seal)
}

#[test]
fn loose_orbs_follow_even_at_full_health_or_wait_until_leaving_or_reloading() {
    let mut w = game(ClassId::Ronin, 3);
    let pos = w.player.pos;
    w.let_fall(Prize::Craft(Chance), pos + vec2(31., 0.));
    w.let_fall(Prize::Craft(Curse), pos + vec2(100., 0.));
    let events = run(&mut w, NONE, ORB_STEPS + 10);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::OrbGained { orb: Chance, .. }))
            .count(),
        1
    );
    assert_eq!(w.player.orbs.count(Chance), 1);
    assert_eq!(w.player.orbs.count(Curse), 0);
    assert_eq!(floor(&w), [Curse]);
    assert!(!w.can_scrap(&w.drops[0]));
    let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(again.player.orbs.count(Curse), 1);
    assert!(floor(&again).is_empty());
    w.travel(Place::Forest, &mut vec![]);
    assert_eq!(w.player.orbs.count(Curse), 1);
    w.travel(Place::Village, &mut vec![]);
    assert!(floor(&w).is_empty());
    assert_eq!(w.player.orbs, again.player.orbs);
}

#[test]
fn luck_only_increases_common_drops_and_guards_always_leave_a_simple_orb() {
    let harvest = |guards: bool, luck: f32| {
        let mut w = arena(SWORD);
        w.player.bonus.sheet.add(Luck, luck);
        let mut counts = Pouch::default();
        let kinds: Vec<_> = EnemyKind::ALL
            .into_iter()
            .filter(|k| k.elite() && !k.boss())
            .collect();
        for i in 0..10_000 {
            let kind = if guards {
                kinds[i % kinds.len()]
            } else {
                EnemyKind::Slime
            };
            w.spawn(kind, w.player.pos + vec2(100., 0.));
            w.enemies.last_mut().unwrap().hp = 0.;
            w.step(&NONE);
            let orbs = floor(&w);
            if guards {
                assert_eq!(orbs.iter().filter(|&&o| simple(o)).count(), 1);
                assert!(orbs.len() <= 2 && orbs.iter().skip(1).all(|&o| strong(o)));
            } else {
                assert!(orbs.len() <= 1 && orbs.iter().all(|&o| simple(o)));
            }
            for orb in orbs {
                counts.add(orb, 1);
            }
            w.drops.clear();
        }
        counts
    };
    let normal = harvest(false, 0.);
    let lucky = harvest(false, 1.);
    let total = |p: &Pouch| p.count(Chance) + p.count(Growth) + p.count(Measure);
    assert!((520..680).contains(&total(&normal)), "{normal:?}");
    assert!((1080..1320).contains(&total(&lucky)), "{lucky:?}");
    let guards = harvest(true, 0.);
    assert_eq!(guards, harvest(true, 1.));
    assert!((4800..5200).contains(&guards.count(Chance)));
    let count: u32 = [Void, Ether, Temper, Seal]
        .map(|o| guards.count(o))
        .iter()
        .sum();
    assert!((3800..4200).contains(&count), "{guards:?}");
}

#[test]
fn each_den_has_two_simple_orbs_and_one_essence_once() {
    for place in Place::WORLDS {
        let mut w = inside(place, ClassId::Ronin, 8);
        w.enemies.iter_mut().find(|e| e.den == Some(0)).unwrap().hp = 0.;
        w.step(&NONE);
        assert!(floor(&w).is_empty());
        use_marker(&mut w, Marker::Den(0));
        let orbs = floor(&w);
        assert_eq!(orbs.len(), 3);
        assert_eq!(orbs.iter().filter(|&&o| simple(o)).count(), 2);
        assert!(orbs.iter().any(|o| matches!(o, Essence(_))));
        use_marker(&mut w, Marker::Den(0));
        run(&mut w, NONE, 60);
        let mut expected = Pouch::default();
        for orb in orbs {
            expected.add(orb, 1);
        }
        assert_eq!(w.player.orbs, expected);
    }
}

#[test]
fn each_victory_credits_the_chest_once_and_closing_sweeps_the_floor() {
    let mut rare = [0; 2];
    let data = data();
    for i in 0..4000 {
        let mut w = World::arena(data.clone(), ClassId::Ronin, SWORD, i);
        let (boss, _) = [
            (EnemyKind::Bragar, Family::Forge),
            (EnemyKind::Akane, Family::Blood),
            (EnemyKind::Murasaki, Family::Venom),
        ][i as usize % 3];
        w.spawn(boss, w.player.pos + vec2(70., 0.));
        w.enemies[0].hp = 0.;
        w.let_fall(Prize::Craft(Chance), w.player.pos + vec2(120., 0.));
        let mut lucky = w.clone();
        lucky.player.bonus.sheet.add(Luck, 5.);
        let chest = |w: &mut World| {
            w.step(&NONE)
                .into_iter()
                .find_map(|e| match e {
                    Event::Treasure(t) => Some(t),
                    _ => None,
                })
                .unwrap()
        };
        let treasure = chest(&mut w);
        assert_eq!(treasure.orbs, chest(&mut lucky).orbs);
        assert_eq!(treasure.orbs.iter().filter(|&&o| strong(o)).count(), 2);
        assert!(treasure.orbs.iter().any(|o| matches!(o, Essence(_))));
        let mut expected = Pouch::default();
        for &orb in &treasure.orbs {
            expected.add(orb, 1);
        }
        rare[0] += expected.count(Soul);
        rare[1] += expected.count(Curse);
        assert_eq!(w.player.orbs, expected);
        w.refuse(&treasure, &[]);
        w.refuse(&treasure, &[]);
        expected.add(Chance, 1);
        assert_eq!(w.player.orbs, expected);
        assert!(floor(&w).is_empty());
    }
    assert!(rare.iter().all(|n| (720..=880).contains(n)), "{rare:?}");
}

#[test]
fn armor_turns_the_extra_effect_into_a_second_chance_at_tier_six() {
    let mut w = arena(SWORD);
    for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot] {
        let mut raised = 0;
        for _ in 0..3000 {
            let g = w.roll_gear(Item::Wear(slot, Family::Venom), Rarity::Epic);
            let id = give(&mut w, g);
            let after = apply(&mut w, Curse, id, None);
            assert_eq!(after.extra, None);
            raised += usize::from(after.affixes.iter().any(|a| a.tier == 6));
            w.take_off(slot);
            w.player.recycle_pieces(&[id]).unwrap();
        }
        assert!((1390..1610).contains(&raised), "{slot:?}: {raised}");
    }
}

#[test]
fn fixed_values_cannot_be_measured_and_void_can_remove_the_last_five() {
    let mut w = arena(SWORD);
    let mut g = piece(&mut w, RING, Rarity::Celestial, &[Keen, Edge]);
    g.affixes[0] = g.draw(Keen, 5, &w.data.loot, &mut Rng::new(7));
    g.sealed = Some(Edge);
    let id = give(&mut w, g);
    refused(&mut w, Measure, id, None, OrbRefusal::NothingChanges);
    let after = apply(&mut w, Void, id, None);
    assert_eq!(after.affixes.len(), 1);
    assert_eq!(after.affixes[0].tier, 1);
    // Mesmo que a tabela tenha mudado desde que a peça foi gravada, uma faixa fixa não tem sorteio.
    let mut old = piece(&mut w, RING, Rarity::Common, &[Keen]);
    old.affixes[0].value = 20;
    let id = give(&mut w, old);
    refused(&mut w, Measure, id, None, OrbRefusal::NothingChanges);
    let g = piece(&mut w, GLOVE, Rarity::Common, &[Burn]);
    let id = give(&mut w, g);
    refused(
        &mut w,
        Essence(Family::Forge),
        id,
        Some(Burn),
        OrbRefusal::NothingChanges,
    );
}

#[test]
fn removing_crit_from_the_held_weapon_does_not_cancel_a_critical_swing() {
    let mut w = arena(SWORD);
    let mut g = piece(&mut w, Item::Weapon(SWORD), Rarity::Mythic, &[Keen]);
    g.affixes[0] = g.draw(Keen, 5, &w.data.loot, &mut Rng::new(12));
    let id = give(&mut w, g);
    for _ in 0..200 {
        w.step(&LIGHT);
        if matches!(&w.player.action, laminas_core::player::Action::Attack(a) if a.crit) {
            dummy(&mut w, vec2(15., 0.));
            apply(&mut w, Void, id, None);
            assert_eq!(w.player.stat(Keen), 0.);
            let crit = |e: &Event| matches!(e, Event::Hit { crit: true, .. });
            assert!(run(&mut w, NONE, 60).iter().any(crit));
            let next = tap(&mut w, LIGHT, 60);
            assert!(!hits(&next).is_empty() && !next.iter().any(crit));
            return;
        }
        run(&mut w, NONE, 60);
    }
    panic!("nenhum golpe crítico em 200 ataques");
}

#[test]
fn the_sheet_promises_what_wearing_a_piece_with_a_dormant_ward_gives() {
    for (old_ethereal, new_ethereal) in [(true, false), (false, true), (true, true)] {
        let mut w = arena(SWORD);
        // O elmo etéreo deixa escudo em jogo, para o escudo máximo ter o que multiplicar.
        let mut helm = piece(&mut w, Item::Wear(Slot::Helm, Family::Blood), Rarity::Rare, &[Ward]);
        helm.ethereal = true;
        give(&mut w, helm);
        let belts = [old_ethereal, new_ethereal].map(|ethereal| {
            let mut g = piece(&mut w, Item::Wear(Slot::Belt, Family::Blood), Rarity::Rare, &[Ward]);
            g.ethereal = ethereal;
            g
        });
        let new = belts[1].clone();
        let [old, fresh] = belts;
        give(&mut w, old);
        // A ficha compara com o espaço vazio, esteja ou não ocupado agora.
        let (life, ward) = w.player.trade_with(&new, &w.data.loot);
        w.take_off(Slot::Belt);
        let before = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
        give(&mut w, fresh);
        let after = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
        assert!((after.0 - before.0 - life).abs() < 0.05, "vida: {before:?} {after:?} {life} {old_ethereal}");
        assert!((after.1 - before.1 - ward).abs() < 0.05, "escudo: {before:?} {after:?} {ward} {old_ethereal}");
    }
}

#[test]
fn orbs_follow_the_piece_level_and_show_the_same_limit() {
    for (level, cap) in [(1, 1), (5, 2), (10, 3), (18, 4), (26, 5)] {
        for orb in OrbKind::ALL {
            let mut w = arena(SWORD);
            let item = if orb == Ether { GLOVE } else { Item::Weapon(SWORD) };
            let mut g = piece(&mut w, item, Rarity::Celestial, &[Edge, Fire, Haste, Burn]);
            g.level = level;
            g.affixes[0] = g.draw(Edge, cap, &w.data.loot, &mut Rng::new(8));
            let id = give(&mut w, g);
            let choice = match orb {
                Seal => Some(Edge),
                Essence(_) => Some(w.orb_choices(orb, id)[0]),
                _ => None,
            };
            if orb == Temper && cap == 1 {
                refused(&mut w, orb, id, None, OrbRefusal::TopTier);
                continue;
            }
            let odds = w.outcomes_for(orb, id, choice);
            let limit = cap + u8::from(orb == Curse);
            assert!(!odds.is_empty() && odds.iter().all(|o| o.tier <= limit));
            if orb == Curse {
                assert!(odds.iter().any(|o| o.kind == Edge && o.tier == limit));
            }
            let after = apply(&mut w, orb, id, choice);
            assert_eq!(after.level, level);
            for a in &after.affixes {
                assert!(odds.iter().any(|o| o.kind == a.kind && o.tier >= a.tier));
            }
            if matches!(orb, Essence(_) | Chance) {
                assert!(after.affixes.iter().any(|a| a.tier == cap));
            }
        }
    }
}

#[test]
fn old_tiers_survive_measure_temper_upgrades_and_curse_promotions() {
    let mut w = arena(SWORD);
    let mut g = piece(&mut w, Item::Weapon(SWORD), Rarity::Mythic, &[Edge, Haste]);
    g.level = 5;
    g.affixes[0] = g.draw(Edge, 4, &w.data.loot, &mut Rng::new(3));
    let id = give(&mut w, g);
    for orb in [Measure, Temper] {
        assert!(w.outcomes(orb, id).iter().any(|o| o.kind == Edge && o.tier == 4));
        assert_eq!(apply(&mut w, orb, id, None).affixes[0].tier, 4);
    }
    w.player.workshop.fragments = 10_000;
    assert!(w.upgrade(id));
    assert_eq!(w.player.gear_by(id).unwrap().affixes[0].tier, 4);
    let mut raised = [false; 2];
    for _ in 0..120 {
        let mut g = piece(&mut w, Item::Weapon(SWORD), Rarity::Mythic, &[Edge]);
        g.level = 5;
        let old = if raised[0] { 4 } else { 1 };
        g.affixes[0].tier = old;
        let id = give(&mut w, g);
        let tier = old.max(2) + 1;
        assert!(w.outcomes(Curse, id).iter().any(|o| o.kind == Edge && o.tier == tier));
        let after = apply(&mut w, Curse, id, None);
        if after.affixes[0].tier > 2 && after.affixes[0].tier != old {
            assert_eq!(after.affixes[0].tier, tier);
            raised[usize::from(old == 4)] = true;
        }
    }
    assert_eq!(raised, [true, true]);
}
