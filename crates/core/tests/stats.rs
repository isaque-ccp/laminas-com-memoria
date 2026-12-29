//! Os 30 status, os espaços das peças e a soma que a luta e as telas leem.
mod common;

use common::*;
use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Gear, GearId, Side, Slot, Spot};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Rng, vec2};
use laminas_core::player::Action;
use laminas_core::tree::NodeId;
use laminas_core::stats::{Sheet, Source, cap};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

use AffixKind::*;

const W: Spot = Spot::Weapon;
const HE: Spot = Spot::Slot(Slot::Helm);
const GL: Spot = Spot::Slot(Slot::Glove);
const BE: Spot = Spot::Slot(Slot::Belt);
const BO: Spot = Spot::Slot(Slot::Boot);
const RI: Spot = Spot::Slot(Slot::Ring);
const AM: Spot = Spot::Slot(Slot::Amulet);

type Row = (AffixKind, &'static str, Side, &'static [Spot], [(f32, f32); 5]);

/// A tabela do desenho, na ordem dele. Valores de armadura, anel e amuleto.
const DESIGN: [Row; 30] = [
    (Edge, "Dano", Side::Force, &[W, GL, RI], [(2., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (Fire, "Dano de fogo", Side::Force, &[W, GL, RI, AM], [(3., 5.), (6., 9.), (10., 14.), (15., 20.), (21., 28.)]),
    (Venom, "Dano de veneno", Side::Force, &[W, GL, RI, AM], [(3., 5.), (6., 9.), (10., 14.), (15., 20.), (21., 28.)]),
    (Blood, "Dano de sangue", Side::Force, &[W, GL, RI, AM], [(3., 5.), (6., 9.), (10., 14.), (15., 20.), (21., 28.)]),
    (Skill, "Dano de skill", Side::Force, &[W, HE, RI, AM], [(3., 4.), (5., 7.), (8., 11.), (12., 16.), (17., 22.)]),
    (Weight, "Dano na postura", Side::Force, &[W, GL, BE], [(3., 5.), (6., 9.), (10., 14.), (15., 20.), (21., 28.)]),
    (Life, "Vida máxima", Side::Force, &[HE, GL, BE, BO, AM], [(2., 2.), (3., 3.), (4., 5.), (6., 7.), (8., 10.)]),
    (Ward, "Escudo máximo", Side::Force, &[HE, GL, BE, BO], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (Mana, "Mana máxima", Side::Force, &[W, HE, BE, RI, AM], [(3., 4.), (5., 7.), (8., 10.), (11., 14.), (15., 18.)]),
    (Breath, "Fôlego máximo", Side::Force, &[BE, BO, AM], [(2., 2.), (3., 4.), (5., 6.), (7., 8.), (9., 11.)]),
    (Guard, "Menos dano recebido", Side::Force, &[W, HE, BE, BO], [(1., 1.), (2., 2.), (2., 2.), (3., 3.), (4., 4.)]),
    (Keen, "Chance de crítico", Side::Way, &[W, GL, RI, AM], [(1., 1.), (2., 2.), (3., 3.), (4., 4.), (5., 5.)]),
    (Cruel, "Dano do crítico", Side::Way, &[W, GL, RI, AM], [(5., 7.), (8., 11.), (12., 16.), (17., 22.), (23., 30.)]),
    (Haste, "Velocidade de ataque", Side::Way, &[W, GL, RI], [(1., 2.), (3., 3.), (4., 5.), (6., 7.), (8., 10.)]),
    (Burn, "Chance de queimar", Side::Way, &[W, GL, RI], [(3., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (Poison, "Chance de envenenar", Side::Way, &[W, GL, RI], [(3., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (Bleed, "Chance de sangrar", Side::Way, &[W, GL, RI], [(3., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (Linger, "Duração dos efeitos", Side::Way, &[W, RI, AM], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (Area, "Área das skills", Side::Way, &[W, HE, AM], [(2., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (ManaHit, "Mana por acerto", Side::Way, &[W, GL, RI], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (LifeHit, "Vida por acerto", Side::Way, &[W, GL, RI], [(0.2, 0.2), (0.3, 0.3), (0.5, 0.5), (0.7, 0.7), (1., 1.)]),
    (Thirst, "Vida por inimigo derrotado", Side::Way, &[W, HE, GL], [(1., 1.), (1., 1.), (2., 2.), (2., 2.), (3., 3.)]),
    (Mend, "Cura recebida", Side::Way, &[HE, BE, AM], [(2., 3.), (4., 5.), (6., 8.), (9., 11.), (12., 15.)]),
    (FireRes, "Resistência a fogo", Side::Way, &[HE, BE, BO, AM], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (BloodRes, "Resistência a sangue", Side::Way, &[HE, BE, BO, AM], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (VenomRes, "Resistência a veneno", Side::Way, &[HE, BE, BO, AM], [(4., 6.), (7., 10.), (11., 15.), (16., 21.), (22., 28.)]),
    (Rhythm, "Volta do fôlego", Side::Way, &[GL, BE, BO], [(3., 5.), (6., 9.), (10., 14.), (15., 20.), (21., 28.)]),
    (Light, "Esquiva mais barata", Side::Way, &[BO, AM], [(1., 1.), (2., 2.), (3., 3.), (4., 4.), (5., 6.)]),
    (Stride, "Velocidade de andar", Side::Way, &[BO], [(1., 1.), (2., 2.), (3., 3.), (4., 4.), (5., 6.)]),
    (Luck, "Sorte", Side::Way, &[HE, BO, RI, AM], [(3., 4.), (5., 6.), (7., 9.), (10., 12.), (13., 16.)]),
];

/// Uma peça de cada lugar, na ordem de `spots`.
fn every_item() -> Vec<(Spot, Item)> {
    let mut all = vec![(W, Item::Weapon(SwordId::VentoRaso))];
    for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring] {
        all.push((Spot::Slot(slot), Item::Wear(slot, Family::Wanderer)));
    }
    all.push((AM, Item::Amulet(CharmKind::Fang)));
    all
}

fn affix(kind: AffixKind, value: u32) -> Affix {
    Affix {
        kind,
        tier: 1,
        value,
    }
}

/// Guarda uma peça com estes status. Os valores são em décimos.
fn give(w: &mut World, item: Item, stats: &[(AffixKind, u32)]) -> GearId {
    let mut gear = w.roll_gear(item, Rarity::Common);
    gear.affixes = stats.iter().map(|&(k, v)| affix(k, v)).collect();
    gear.ethereal = false;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    id
}

/// Guarda e veste.
fn don(w: &mut World, item: Item, stats: &[(AffixKind, u32)]) -> GearId {
    let id = give(w, item, stats);
    if let Some(slot) = item.slot() {
        w.take_off(slot);
        assert!(w.wear(id));
    }
    id
}

/// Põe na mão uma arma com estes status.
fn arm(w: &mut World, sword: SwordId, stats: &[(AffixKind, u32)]) -> GearId {
    let id = give(w, Item::Weapon(sword), stats);
    assert!(w.player.equip_gear(0, id));
    id
}

fn wear(slot: Slot, family: Family) -> Item {
    Item::Wear(slot, family)
}

fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.001, "{a} != {b}");
}

#[test]
fn every_stat_has_the_name_side_places_and_tiers_of_the_design() {
    let loot = data().loot;
    assert_eq!(AffixKind::ALL.len(), 30);
    assert_eq!(loot.affixes.len(), 30);
    for (at, (kind, name, side, spots, tiers)) in DESIGN.into_iter().enumerate() {
        assert_eq!(AffixKind::ALL[at], kind, "a ordem do desenho");
        let def = &loot.affixes[kind as usize];
        assert_eq!((def.kind, def.name.as_str()), (kind, name));
        assert!(!def.text.trim().is_empty(), "{kind:?} sem texto");
        assert_eq!(kind.side(), side, "{kind:?}");
        assert_eq!(def.tiers, tiers, "{kind:?}");
        assert_eq!(kind.flat(), matches!(kind, Mana | Breath), "{kind:?}");
        for (spot, item) in every_item() {
            assert_eq!(def.spots.contains(&spot), spots.contains(&spot), "{kind:?} {item:?}");
        }
        assert_eq!(def.spots.len(), spots.len(), "{kind:?}");
    }
}

#[test]
fn values_are_kept_in_tenths() {
    let at = |kind, value| affix(kind, value).amount();
    close(at(Edge, 130), 0.13);
    close(at(LifeHit, 2), 0.002);
    close(at(Mana, 70), 7.0);
    close(at(Breath, 25), 2.5);
}

#[test]
fn a_weapon_is_worth_twice_the_armour() {
    let loot = data().loot;
    let mut rng = Rng::new(31);
    for (kind, _, _, spots, tiers) in DESIGN {
        for (spot, item) in every_item() {
            if !spots.contains(&spot) {
                continue;
            }
            let times = if spot == W { 2.0 } else { 1.0 };
            let gear = Gear::plain(1, item, Rarity::Celestial);
            for (at, (low, high)) in tiers.into_iter().enumerate() {
                let tier = at as u8 + 1;
                let mut seen = (u32::MAX, 0);
                for _ in 0..400 {
                    let found = gear.draw(kind, tier, &loot, &mut rng);
                    assert_eq!((found.kind, found.tier), (kind, tier));
                    seen = (seen.0.min(found.value), seen.1.max(found.value));
                }
                let tenths = |v: f32| (v * times * 10.0).round() as u32;
                assert_eq!(seen, (tenths(low), tenths(high)), "{kind:?} {item:?} {tier}");
            }
        }
    }
}

#[test]
fn each_grade_has_its_spaces_and_each_side_at_most_half() {
    let spaces = Rarity::ALL.map(Rarity::spaces);
    assert_eq!(spaces, [1, 2, 3, 4, 5, 6, 6]);
    let loot = data().loot;
    let mut rng = Rng::new(17);
    let mut full_side = [false; 2];
    for (_, item) in every_item() {
        for rarity in Rarity::ALL {
            let all = rarity.spaces();
            let half = all.div_ceil(2);
            for id in 0..3_000 {
                let gear = Gear::roll(id, item, rarity, &loot, &mut rng);
                let had = gear.affixes.len();
                assert!(had == all || (rarity >= Rarity::Rare && had + 1 == all), "{gear:?}");
                for (at, side) in [Side::Force, Side::Way].into_iter().enumerate() {
                    let count = gear.affixes.iter().filter(|a| a.kind.side() == side).count();
                    assert!(count <= half, "{gear:?}");
                    full_side[at] |= rarity == Rarity::Epic && count == half;
                    assert_eq!(gear.room(side), (all - had).min(half - count), "{gear:?}");
                }
                for (i, a) in gear.affixes.iter().enumerate() {
                    assert!(gear.affixes[i + 1..].iter().all(|b| b.kind != a.kind), "{gear:?}");
                    assert!((1..=rarity.top_tier()).contains(&a.tier), "{gear:?}");
                }
            }
        }
    }
    assert_eq!(full_side, [true; 2], "os dois lados chegam ao máximo");
}

#[test]
fn half_the_pieces_from_rare_up_are_born_with_an_empty_space() {
    let loot = data().loot;
    let mut rng = Rng::new(5);
    let items = every_item();
    for rarity in Rarity::ALL {
        let empty = (0..20_000)
            .filter(|&id| {
                let item = items[id as usize % items.len()].1;
                let gear = Gear::roll(id, item, rarity, &loot, &mut rng);
                gear.affixes.len() < rarity.spaces()
            })
            .count();
        let share = empty as f32 / 200.0;
        if rarity < Rarity::Rare {
            assert_eq!(empty, 0, "{rarity:?}");
        } else {
            assert!((48.0..=52.0).contains(&share), "{rarity:?}: {share}");
        }
    }
}

/// Os status para onde cada reino puxa.
const PULLS: [(Option<Realm>, &[AffixKind]); 4] = [
    (None, &[Haste, Breath, Luck, Stride]),
    (Some(Realm::Forge), &[Fire, Burn, Weight, Guard, FireRes]),
    (Some(Realm::Blood), &[Blood, Bleed, Keen, Cruel, LifeHit, BloodRes]),
    (Some(Realm::Venom), &[Venom, Poison, Linger, Mana, VenomRes]),
];

#[test]
fn the_pool_weighs_three_for_the_realm_of_the_piece() {
    let loot = data().loot;
    let check = |gear: &Gear, realm: Option<Realm>| {
        let pulls = PULLS.iter().find(|p| p.0 == realm).unwrap().1;
        let pool = gear.pool(&loot);
        assert!(!pool.is_empty());
        for (kind, weight) in pool {
            assert_eq!(weight, if pulls.contains(&kind) { 3 } else { 1 }, "{gear:?} {kind:?}");
        }
    };
    for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring] {
        for family in Family::ALL {
            check(&Gear::plain(1, wear(slot, family), Rarity::Common), family.realm());
        }
    }
    for kind in CharmKind::ALL {
        check(&Gear::plain(1, Item::Amulet(kind), Rarity::Common), Some(kind.realm()));
    }
    for id in SwordId::ALL {
        let mut gear = Gear::plain(1, Item::Weapon(id), Rarity::Common);
        check(&gear, id.realm());
        if id.traveler() {
            gear.origin = Some(Realm::Blood);
            gear.level = gear.realm().map_or(1, |r| r.level());
            check(&gear, Some(Realm::Blood));
        }
    }
}

#[test]
fn a_stat_of_the_realm_comes_three_times_more() {
    let loot = data().loot;
    let mut rng = Rng::new(23);
    for (realm, pulls) in PULLS {
        for (spot, slot) in [(GL, Slot::Glove), (BO, Slot::Boot)] {
            let item = wear(slot, Family::of(realm));
            let mut counts = [0usize; 30];
            let mut ethereal = 0;
            for id in 0..60_000 {
                let gear = Gear::roll(id, item, Rarity::Common, &loot, &mut rng);
                if gear.ethereal {
                    ethereal += 1;
                    continue;
                }
                counts[gear.affixes[0].kind as usize] += 1;
            }
            assert!(ethereal > 0);
            let mean = |favored: bool| {
                let kinds: Vec<usize> = DESIGN
                    .iter()
                    .filter(|row| row.0 != Ward && row.3.contains(&spot))
                    .filter(|row| pulls.contains(&row.0) == favored)
                    .map(|row| counts[row.0 as usize])
                    .collect();
                (!kinds.is_empty()).then(|| kinds.iter().sum::<usize>() as f32 / kinds.len() as f32)
            };
            if let (Some(mine), Some(other)) = (mean(true), mean(false)) {
                let ratio = mine / other;
                assert!((2.7..=3.3).contains(&ratio), "{realm:?} {slot:?}: {ratio}");
            }
        }
    }
}

#[test]
fn a_traveller_weapon_born_in_a_realm_leans_to_it() {
    let mut w = game(ClassId::Knight, 3);
    let mut fire = |origin| {
        (0..3_000)
            .filter(|_| {
                let item = Item::Weapon(SwordId::DuasIrmas);
                let gear = w.roll_born(item, Rarity::Common, origin);
                assert_eq!(gear.origin, origin);
                gear.affixes[0].kind == Fire
            })
            .count()
    };
    let (plain, forge) = (fire(None), fire(Some(Realm::Forge)));
    assert!(forge > plain * 2, "{plain} {forge}");
}

#[test]
fn only_an_ethereal_piece_takes_more_shield() {
    let loot = data().loot;
    let mut rng = Rng::new(11);
    let item = wear(Slot::Helm, Family::Wanderer);
    let mut plain = Gear::plain(1, item, Rarity::Celestial);
    assert!(plain.pool(&loot).iter().all(|p| p.0 != Ward));
    plain.ethereal = true;
    assert!(plain.pool(&loot).iter().any(|p| p.0 == Ward));
    let mut seen = [0, 0];
    for id in 0..20_000 {
        let gear = Gear::roll(id, item, Rarity::Celestial, &loot, &mut rng);
        if gear.affixes.iter().any(|a| a.kind == Ward) {
            seen[usize::from(gear.ethereal)] += 1;
        }
    }
    assert_eq!(seen[0], 0);
    assert!(seen[1] > 1_000, "{seen:?}");
}

#[test]
fn upgrading_opens_a_space_without_filling_it() {
    let loot = data().loot;
    for seed in 0..300 {
        let mut rng = Rng::new(seed);
        let item = Item::Weapon(SwordId::Mandibula);
        let mut gear = Gear::roll(1, item, Rarity::Common, &loot, &mut rng);
        for rarity in Rarity::ALL.into_iter().skip(1) {
            let before = gear.clone();
            assert!(gear.raise(&loot, &mut rng));
            assert_eq!(gear.rarity, rarity);
            assert_eq!(gear.affixes.len(), before.affixes.len(), "nada se enche sozinho");
            assert_eq!(gear.effect.is_some(), rarity >= Rarity::Mythic);
            let changed = before.affixes.iter().filter(|a| !gear.affixes.contains(a)).count();
            if rarity == Rarity::Celestial {
                assert_eq!(changed, 1);
                let fifth: Vec<_> = gear.affixes.iter().filter(|a| a.tier == 5).collect();
                assert_eq!(fifth.len(), 1);
            } else {
                assert_eq!(changed, 0);
                let free = gear.room(Side::Force) + gear.room(Side::Way);
                assert!(rarity.spaces() == before.rarity.spaces() || free > 0);
            }
        }
    }
}

#[test]
fn a_celestial_is_born_at_its_limit() {
    let loot = data().loot;
    let mut rng = Rng::new(3);
    for (_, item) in every_item() {
        for id in 0..2_000 {
            let gear = Gear::roll(id, item, Rarity::Celestial, &loot, &mut rng);
            assert!(gear.affixes.iter().any(|a| a.tier == gear.top_tier()), "{gear:?}");
        }
    }
}

#[test]
fn the_sheet_sums_and_stops_at_the_limit() {
    let mut sheet = Sheet::default();
    sheet.add(Edge, 0.08);
    sheet.add(Edge, 0.05);
    close(sheet.raw(Edge), 0.13);
    close(sheet.get(Edge), 0.13);
    for (kind, limit) in [
        (Guard, 0.50),
        (FireRes, 0.75),
        (BloodRes, 0.75),
        (VenomRes, 0.75),
        (Keen, 0.60),
        (Haste, 0.50),
        (LifeHit, 0.04),
        (Light, 0.60),
        (Area, 0.60),
        (Stride, 0.25),
    ] {
        assert_eq!(cap(kind), Some(limit), "{kind:?}");
        sheet.add(kind, limit - 0.001);
        close(sheet.get(kind), limit - 0.001);
        sheet.add(kind, 0.5);
        close(sheet.get(kind), limit);
        close(sheet.raw(kind), limit + 0.499);
    }
    let capped = AffixKind::ALL.into_iter().filter(|&k| cap(k).is_some());
    assert_eq!(capped.count(), 10);
}

/// Um Cavaleiro com as sete peças, dois pares de conjunto e três bônus de chefe.
fn dressed() -> (World, Vec<GearId>) {
    let mut w = game(ClassId::Knight, 7);
    let ids = vec![
        don(&mut w, wear(Slot::Helm, Family::Forge), &[(Guard, 20), (Life, 50)]),
        don(&mut w, wear(Slot::Glove, Family::Forge), &[(Edge, 40), (Keen, 20)]),
        don(&mut w, wear(Slot::Belt, Family::Blood), &[(Breath, 50), (Weight, 60)]),
        don(&mut w, wear(Slot::Boot, Family::Blood), &[(Stride, 30), (Light, 10)]),
        don(&mut w, wear(Slot::Ring, Family::Venom), &[(Edge, 30), (Haste, 40)]),
        don(&mut w, Item::Amulet(CharmKind::Scale), &[(Mana, 70), (Luck, 80)]),
        arm(&mut w, SwordId::VentoRaso, &[(Edge, 100), (Fire, 180)]),
    ];
    w.player.boons = vec![Boon::AnvilArm, Boon::IronSkin, Boon::PatientFang];
    let ring = w.player.worn(Slot::Ring).unwrap().id;
    assert!(w.wear(ring));
    (w, ids)
}

#[test]
fn pieces_powers_pairs_and_boons_are_one_sum() {
    let (w, _) = dressed();
    let p = &w.player;
    let power = |slot| p.worn(slot).unwrap().power(&w.data.loot);
    // Luva, anel, arma, par do Sangue e o Braço de Bigorna.
    close(p.stat(Edge), power(Slot::Glove) + 0.04 + 0.03 + 0.10 + 0.03 + 0.04);
    // Capacete, par da Forja e a Pele de Ferro.
    close(p.stat(Guard), 0.02 + 0.04 + 0.05);
    close(p.stat(Keen), 0.02 + power(Slot::Ring));
    // O par do Veneno é o anel e a escama.
    close(p.stat(Breath), 5.0 + power(Slot::Belt) + 8.0);
    close(p.stat(Light), 0.01 + power(Slot::Boot) + power(Slot::Amulet));
    close(p.stat(Weight), 0.06 + 0.12);
    close(p.stat(Fire), 0.18);
    close(p.stat(Mana), 7.0);
    close(p.stat(Stride), 0.03);
    close(p.stat(Haste), 0.04);
    close(p.stat(Luck), 0.08);
}

#[test]
fn sources_add_up_to_the_raw_stat() {
    let (w, ids) = dressed();
    for kind in AffixKind::ALL {
        let parts = w.player.sources(kind, &w.data);
        let sum: f32 = parts.iter().map(|p| p.1).sum();
        close(sum, w.player.stat_raw(kind));
        assert!(parts.iter().all(|p| p.1 != 0.0), "{kind:?} {parts:?}");
    }
    let edge = w.player.sources(Edge, &w.data);
    let from = |source| edge.iter().any(|p| p.0 == source);
    assert!(from(Source::Power(ids[1])) && from(Source::Affix(ids[1])));
    assert!(from(Source::Affix(ids[6])) && from(Source::Affix(ids[4])));
    assert!(from(Source::Pair(Realm::Blood)) && from(Source::Boon(Boon::AnvilArm)));
    let guard = w.player.sources(Guard, &w.data);
    assert!(guard.iter().any(|p| p.0 == Source::Pair(Realm::Forge)));
}

#[test]
fn only_the_weapon_in_hand_adds_its_stats() {
    let mut w = arena(SwordId::VentoRaso);
    arm(&mut w, SwordId::VentoRaso, &[(Edge, 100)]);
    let other = give(&mut w, Item::Weapon(SwordId::Agulha), &[(Edge, 60), (Fire, 40)]);
    assert!(w.player.equip_gear(1, other));
    close(w.player.stat(Edge), 0.10);
    close(w.player.stat(Fire), 0.0);
    close(w.player.stat_of(SwordId::Agulha, Edge), 0.06);
    w.step(&SWAP);
    close(w.player.stat(Edge), 0.06);
    close(w.player.stat(Fire), 0.04);
}

#[test]
fn life_is_a_share_of_the_life_of_class_level_and_pieces() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    let bare = w.player.max_hp;
    let helm = wear(Slot::Helm, Family::Wanderer);
    don(&mut w, helm, &[(Life, 100)]);
    let fixed = w.player.worn(Slot::Helm).unwrap().power(&w.data.loot);
    close(w.player.max_hp, (bare + fixed) * 1.10);
    // O que se sobe depois também é multiplicado.
    w.player.gain_xp(50);
    assert_eq!(w.player.level, 2);
    close(w.player.max_hp, (bare + 10.0 + fixed) * 1.10);
    // A casa da árvore soma na mesma porcentagem, sem curar.
    let full = w.player.max_hp;
    assert_eq!(w.take_node(NodeId::arm_vit(4)), Ok(1));
    close(w.player.max_hp, (bare + 10.0 + fixed) * 1.13);
    close(w.player.hp, full);
    // Outra peça, e tirar, voltam ao mesmo número, sem curar.
    w.player.hp = 50.0;
    don(&mut w, wear(Slot::Boot, Family::Wanderer), &[(Life, 20)]);
    close(w.player.max_hp, (bare + 10.0 + fixed) * 1.15);
    for _ in 0..200 {
        assert!(w.take_off(Slot::Boot));
        let boot = w.player.gear().iter().find(|g| g.item.slot() == Some(Slot::Boot));
        let boot = boot.unwrap().id;
        assert!(w.wear(boot));
    }
    close(w.player.max_hp, (bare + 10.0 + fixed) * 1.15);
    assert_eq!(w.player.hp, 50.0);
    assert!(w.take_off(Slot::Boot));
    assert!(w.take_off(Slot::Helm));
    close(w.player.max_hp, (bare + 10.0) * 1.03);
}

#[test]
fn the_shield_trade_counts_the_grown_life() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    let bare = w.player.max_hp;
    let id = don(&mut w, wear(Slot::Glove, Family::Wanderer), &[(Life, 100)]);
    let mut gear = w.player.gear_by(id).unwrap().clone();
    gear.ethereal = true;
    gear.id = w.roll_gear(gear.item, Rarity::Common).id;
    let shown = w.player.trade_with(&gear, &w.data.loot);
    let ether = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(ether));
    close(w.player.life_whole(), bare * 1.10);
    close(shown.0, bare * 1.10 * 0.15);
    close(w.player.life_whole() - w.player.max_hp, shown.0);
}

#[test]
fn a_defeat_heals_a_share_of_the_maximum_life_and_the_points_stay_points() {
    let healed = |thirst: &[(AffixKind, u32)], amulet: bool| {
        let mut w = arena(SwordId::VentoRaso);
        arm(&mut w, SwordId::VentoRaso, thirst);
        w.player.max_hp = 400.0;
        w.player.hp = 100.0;
        if amulet {
            don(&mut w, Item::Amulet(CharmKind::Thirst), &[]);
        }
        let at = dummy(&mut w, vec2(14.0, 0.0));
        w.enemies[at].hp = 1.0;
        let events = tap(&mut w, LIGHT, 30);
        let healed = events.iter().find_map(|e| match e {
            Event::Healed { amount } => Some(*amount),
            _ => None,
        });
        healed.unwrap_or(0)
    };
    assert_eq!(healed(&[], false), 0);
    assert_eq!(healed(&[(Thirst, 20)], false), 8);
    // O amuleto comum continua dando 2 pontos.
    assert_eq!(healed(&[], true), 2);
    assert_eq!(healed(&[(Thirst, 20)], true), 10);
}

/// Quanto um golpe de esqueleto, de 24, tira.
fn taken(w: &mut World) -> f32 {
    striking_skeleton(w, 1.0, 1);
    let before = w.player.hp;
    run(w, NONE, 3);
    before - w.player.hp
}

#[test]
fn the_limits_hold_in_the_fight() {
    // Menos dano: metade, no máximo.
    let mut w = arena(SwordId::VentoRaso);
    don(&mut w, wear(Slot::Helm, Family::Wanderer), &[(Guard, 900)]);
    close(w.player.stat_raw(Guard), 0.9);
    close(taken(&mut w), 12.0);

    // Esquiva: 60% mais barata, no máximo.
    let mut w = arena(SwordId::VentoRaso);
    don(&mut w, wear(Slot::Boot, Family::Wanderer), &[(Light, 900)]);
    w.player.stamina = 50.0;
    w.step(&DODGE_RIGHT);
    close(w.player.stamina, 50.0 + 35.0 / 60.0 - 8.0);

    // Crítico: 6 em cada 10 golpes, no máximo.
    let mut w = arena(SwordId::VentoRaso);
    don(&mut w, wear(Slot::Ring, Family::Wanderer), &[(Keen, 1000)]);
    let crits = (0..4_000)
        .filter(|_| {
            w.step(&LIGHT);
            let Action::Attack(attack) = &w.player.action else {
                panic!("o golpe não saiu");
            };
            let crit = attack.crit;
            while w.player.action != Action::Free {
                w.step(&NONE);
            }
            crit
        })
        .count();
    assert!((2250..=2550).contains(&crits), "{crits}");
}

#[test]
fn breath_rhythm_and_mend_act_through_the_sheet() {
    let mut w = arena(SwordId::VentoRaso);
    let amulet = Item::Amulet(CharmKind::Fang);
    don(&mut w, amulet, &[(Breath, 90), (Mend, 500)]);
    assert_eq!(w.player.max_stamina, 109.0);
    w.player.hp = 10.0;
    w.player.max_hp = 1000.0;
    w.let_fall(laminas_core::loot::Prize::Orb, w.player.pos);
    run(&mut w, NONE, 60);
    // A gota cura 10% da vida máxima, mais a metade.
    close(w.player.hp, 160.0);

    let breath = |rhythm: u32| {
        let mut w = arena(SwordId::VentoRaso);
        don(&mut w, wear(Slot::Belt, Family::Wanderer), &[(Rhythm, rhythm)]);
        w.player.stamina = 0.0;
        run(&mut w, NONE, 30);
        w.player.stamina
    };
    close(breath(500), breath(0) * 1.5);
}

#[test]
fn the_edge_and_the_weight_of_a_weapon_show_in_the_blow() {
    let struck = |stats: &[(AffixKind, u32)]| {
        let mut w = arena(SwordId::QuebraMuro);
        w.player.level = 5001;
        arm(&mut w, SwordId::QuebraMuro, stats);
        let at = dummy(&mut w, vec2(14.0, 0.0));
        let before = w.enemies[at].posture;
        let damage = hits(&tap(&mut w, LIGHT, 40))[0] as f32;
        (damage, before - w.enemies[at].posture)
    };
    let (plain, strong) = (struck(&[]), struck(&[(Edge, 300), (Weight, 560)]));
    assert!((strong.0 / plain.0 - 1.30).abs() < 0.001, "{plain:?} {strong:?}");
    assert!((strong.1 / plain.1 - 1.56).abs() < 0.01, "{plain:?} {strong:?}");
}

#[test]
fn an_extra_effect_works_like_the_first_one() {
    let survives = |extra: Option<Effect>| {
        let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
        let item = Item::Amulet(CharmKind::Scale);
        let mut gear = w.roll_gear(item, Rarity::Mythic);
        gear.effect = Some(Effect::ThickHide);
        gear.extra = extra;
        gear.cursed = extra.is_some();
        assert_eq!(gear.effects().count(), 1 + usize::from(extra.is_some()));
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
        w.player.hp = 1.0;
        striking_skeleton(&mut w, 1.0, 1);
        run(&mut w, NONE, 3);
        w.player.alive()
    };
    assert!(!survives(None));
    assert!(survives(Some(Effect::SecondChance)));
}

#[test]
fn an_extra_weapon_effect_works_too() {
    let mut w = arena(SwordId::VentoRaso);
    let mut gear = w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Mythic);
    gear.effect = Some(Effect::Ruin);
    gear.extra = Some(Effect::Harvest);
    gear.cursed = true;
    gear.affixes.clear();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
    assert!(w.player.has_relic(Effect::Harvest) && w.player.has_relic(Effect::Ruin));
    let at = dummy(&mut w, vec2(14.0, 0.0));
    w.enemies[at].hp = 1.0;
    tap(&mut w, LIGHT, 30);
    assert_eq!(w.player.relic_lit(), Some(Effect::Harvest));
}
