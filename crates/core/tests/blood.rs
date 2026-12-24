//! As poças do Jardim e quem vive delas.

mod common;

use common::*;
use laminas_core::blood::POOL_S;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::Gear;
use laminas_core::lands::Place;
use laminas_core::loot::Rarity;
use laminas_core::map::{Map, Marker, TILE};
use laminas_core::math::{Dir8, Vec2, ticks, vec2};
use laminas_core::trick::ShotKind;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// Uma sala que é toda Jardim, com o jogador no meio, olhando para a direita.
fn garden(sword: SwordId) -> World {
    let mut rows = vec!["#".repeat(30)];
    rows.push(format!("#W{}#", ".".repeat(27)));
    rows.extend((0..16).map(|_| format!("#{}#", ".".repeat(28))));
    rows.push("#".repeat(30));
    let map = Map::parse(&rows.join("\n")).unwrap();
    let lands = lands_with(Place::Crimson, map);
    let mut w = World::new_game(data(), lands, ClassId::Ronin, 1);
    assert!(w.choose_starter(sword));
    cross(&mut w, Place::Crimson);
    w.player.pos = w.map.center();
    w.player.facing = Dir8::Right;
    w
}

fn drank(events: &[Event]) -> Vec<i32> {
    let amount = |e: &Event| match e {
        Event::Drank { amount, .. } => Some(*amount),
        _ => None,
    };
    events.iter().filter_map(amount).collect()
}

fn kill(w: &mut World, offset: Vec2) {
    w.spawn(EnemyKind::Skeleton, w.player.pos + offset);
    w.enemies.last_mut().unwrap().hp = 0.0;
    w.step(&NONE);
}

#[test]
fn whoever_falls_in_the_garden_leaves_a_pool_for_twelve_seconds() {
    let mut w = garden(SwordId::VentoRaso);
    kill(&mut w, vec2(80.0, 0.0));
    assert_eq!(w.blood.pools.len(), 1);
    run(&mut w, NONE, ticks(POOL_S) - 2);
    assert_eq!(w.blood.pools.len(), 1);
    run(&mut w, NONE, 3);
    assert!(w.blood.pools.is_empty());
}

#[test]
fn outside_the_garden_nobody_leaves_a_pool() {
    let mut w = arena(SwordId::VentoRaso);
    kill(&mut w, vec2(60.0, 0.0));
    assert!(w.blood.pools.is_empty());
}

#[test]
fn a_swing_washes_only_the_pools_it_reaches() {
    let mut w = garden(SwordId::VentoRaso);
    let from = w.player.pos;
    w.blood.spill(from + vec2(20.0, 0.0));
    w.blood.spill(from + vec2(70.0, 0.0));
    let events = tap(&mut w, LIGHT, 20);
    let washed = |e: &&Event| matches!(e, Event::PoolBroken { .. });
    assert_eq!(events.iter().filter(washed).count(), 1);
    assert!(w.blood.has(from + vec2(70.0, 0.0)));
}

#[test]
fn stepping_on_a_pool_is_harmless() {
    let mut w = garden(SwordId::VentoRaso);
    w.blood.spill(w.player.pos);
    assert_eq!(hurts(&run(&mut w, NONE, 120)), 0);
}

#[test]
fn resting_and_leaving_the_garden_clean_the_ground() {
    let mut w = game(ClassId::Ronin, 1);
    go_to(&mut w, Marker::Campfire(3));
    w.player.pos = w.map.first(Marker::Campfire(3)).unwrap() + vec2(0.0, TILE);
    w.blood.spill(w.player.pos + vec2(30.0, 0.0));
    w.step(&INTERACT);
    assert!(w.blood.pools.is_empty());
    w.blood.spill(w.player.pos + vec2(30.0, 0.0));
    cross(&mut w, Place::Village);
    assert!(w.blood.pools.is_empty());
}

#[test]
fn a_leech_recovers_half_of_what_it_takes() {
    let mut w = garden(SwordId::VentoRaso);
    // A conta é do golpe inteiro: sem a Guarda que a espada inicial pode trazer sorteada.
    let plain = Gear::plain(0, Item::Weapon(SwordId::VentoRaso), Rarity::Common);
    let mut events = Vec::new();
    w.collect_gear(plain, &mut events);
    let id = events.iter().find_map(|e| match e {
        Event::Taken { gear, .. } => Some(*gear),
        _ => None,
    });
    assert!(w.player.equip_gear(0, id.unwrap()));
    w.spawn(EnemyKind::Leech, w.player.pos + vec2(12.0, 0.0));
    w.enemies[0].hp = 90.0;
    w.enemies[0].dir = vec2(-1.0, 0.0);
    w.enemies[0].state = EnemyState::Strike { left: 3 };
    let events = run(&mut w, NONE, 3);
    assert_eq!((hurts(&events), drank(&events)), (1, vec![14]));
    assert_eq!(w.enemies[0].hp, 103.5);
}

/// Uma Sanguessuga ferida ao lado de uma poça, já bebendo.
fn drinking() -> World {
    let mut w = garden(SwordId::VentoRaso);
    let at = w.player.pos + vec2(70.0, 0.0);
    w.blood.spill(at + vec2(20.0, 0.0));
    w.spawn(EnemyKind::Leech, at);
    w.enemies[0].hp = 50.0;
    for _ in 0..60 {
        w.step(&NONE);
        if w.enemies[0].tricking() {
            return w;
        }
    }
    panic!("não bebeu");
}

#[test]
fn a_hurt_leech_drinks_a_pool_in_one_second() {
    let mut w = drinking();
    let events = run(&mut w, NONE, 62);
    assert_eq!(drank(&events), [39], "um quarto de 155");
    assert!(w.blood.pools.is_empty());
}

#[test]
fn hitting_the_leech_or_washing_the_pool_stops_the_drink() {
    let mut w = drinking();
    w.player.pos = w.enemies[0].pos + vec2(-16.0, 0.0);
    assert_eq!(hits(&tap(&mut w, LIGHT, 12)).len(), 1);
    assert!(!w.enemies[0].tricking());
    assert_eq!(w.blood.pools.len(), 1, "a poça ficou");

    let mut w = drinking();
    w.blood.pools.clear();
    let events = run(&mut w, NONE, 40);
    assert!(drank(&events).is_empty());
}

#[test]
fn a_healthy_leech_or_one_without_blood_does_not_drink() {
    for (hp, pool) in [(155.0, true), (50.0, false)] {
        let mut w = garden(SwordId::VentoRaso);
        let at = w.player.pos + vec2(60.0, 0.0);
        if pool {
            w.blood.spill(at);
        }
        w.spawn(EnemyKind::Leech, at);
        for _ in 0..500 {
            w.player.hp = w.player.max_hp;
            w.enemies[0].hp = hp;
            w.step(&NONE);
            assert!(!w.enemies[0].tricking());
        }
    }
}

#[test]
fn the_acolyte_throws_one_lance_and_then_a_fan_of_three() {
    let mut w = garden(SwordId::VentoRaso);
    w.spawn(EnemyKind::Acolyte, w.player.pos + vec2(100.0, 0.0));
    let mut volleys = Vec::new();
    for _ in 0..3000 {
        w.player.hp = w.player.max_hp;
        let events = w.step(&NONE);
        if events.iter().any(|e| matches!(e, Event::Lance { .. })) {
            assert!(w.shots.iter().all(|s| s.kind == ShotKind::Lance));
            volleys.push(w.shots.len());
            w.shots.clear();
        }
    }
    assert_eq!(volleys[..6], [1, 1, 3, 1, 1, 3]);
}

#[test]
fn the_acolyte_backs_away_from_who_gets_close() {
    let mut w = garden(SwordId::VentoRaso);
    w.spawn(EnemyKind::Acolyte, w.player.pos + vec2(30.0, 0.0));
    w.enemies[0].state = EnemyState::Recover { left: 2 };
    let mut far = 0.0_f32;
    for _ in 0..400 {
        w.player.hp = w.player.max_hp;
        w.step(&NONE);
        far = far.max((w.enemies[0].pos - w.player.pos).length());
    }
    assert!(far > 55.0, "ficou a {far}");
}

#[test]
fn a_parried_lance_goes_back_and_the_wall_stops_it() {
    let mut w = garden(SwordId::VentoRaso);
    w.spawn(EnemyKind::Acolyte, w.player.pos + vec2(80.0, 0.0));
    w.enemies[0].state = EnemyState::Windup { left: 1 };
    w.step(&NONE);
    w.enemies[0].state = EnemyState::Recover { left: 500 };
    assert_eq!(w.shots.len(), 1);
    while (w.shots[0].pos - w.player.pos).length() > 20.0 {
        w.step(&NONE);
    }
    let events = tap(&mut w, GUARD, 60);
    assert_eq!((hurts(&events), hits(&events).len()), (0, 1));

    let mut w = garden(SwordId::QuebraMuro);
    equip_sword_skill(&mut w);
    w.player.charges = 1;
    tap(&mut w, SKILL, 39);
    assert!(w.rampart.is_some());
    w.spawn(EnemyKind::Acolyte, w.player.pos + vec2(90.0, 0.0));
    w.enemies[0].state = EnemyState::Windup { left: 1 };
    let events = run(&mut w, NONE, 50);
    assert!(events.iter().any(|e| matches!(e, Event::ShotBroken { .. })));
    assert_eq!(hurts(&events), 0);
}
