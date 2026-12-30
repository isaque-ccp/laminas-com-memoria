//! As portas entre os lugares, o portal do Pântano e o que cada lugar guarda.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::{Marker, TILE};
use laminas_core::math::{Vec2, vec2};
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

/// Uma partida com todos os lugares, de quem já venceu os dois chefes.
fn traveler() -> World {
    let mut w = World::new_game(data(), all_lands(), ClassId::Knight, 1);
    assert!(w.choose_starter(SwordId::VentoRaso));
    w.flags.midway = true;
    w.flags.bragar = true;
    w.flags.akane = true;
    from_text(&to_text(&w), data(), all_lands()).unwrap()
}

/// Põe o jogador na porta que leva a `to` e dá um passo.
fn go(w: &mut World, to: Place) -> Vec<Event> {
    w.player.pos = w.map.find(Marker::Exit(to))[0];
    let events = w.step(&NONE);
    assert_eq!(w.place, to);
    events
}

fn fall(w: &mut World) {
    w.player.hp = 0.0;
    w.player.action = laminas_core::player::Action::Dead;
    run(w, NONE, 200);
    assert!(w.player.alive());
}

#[test]
fn every_place_can_be_reached_and_left() {
    assert_eq!(all_lands().problems(), Vec::<String>::new());
}

#[test]
fn the_swamp_only_opens_when_akane_falls() {
    let gate = Marker::Exit(Place::Swamp);
    let up = Input {
        mv: vec2(0.0, -1.0),
        ..NONE
    };
    let mut w = World::new_game(data(), all_lands(), ClassId::Knight, 1);
    w.choose_starter(SwordId::VentoRaso);
    w.flags.bragar = true;
    let mut w = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(w.map.portal_open(Place::Crimson));
    let events = use_marker(&mut w, gate);
    assert_eq!(events, [Event::PortalSealed(Place::Swamp)]);
    run(&mut w, up, 120);
    assert_eq!(w.place, Place::Village, "passou pelo lacre");

    let mut w = traveler();
    w.player.pos = w.map.find(gate)[1] + vec2(0.0, TILE * 2.0);
    let events = run(&mut w, up, 60);
    assert!(events.contains(&Event::Entered(Place::Swamp)));
}

#[test]
fn a_door_leaves_the_player_beside_the_way_back() {
    let mut w = traveler();
    use Place::*;
    for to in [
        Edge, Thicket, Howling, Thicket, Grove, Heart, Outskirts, Graveyard, Outskirts, Road,
        Foundry, Road, Forge, Road, Outskirts, Village, Crimson, Palace, Crimson, Village, Swamp,
        Nest, Swamp, Village,
    ] {
        let from = w.place;
        let entry = to.fires().map(|[n, _]| n).filter(|&n| !w.fire_lit(n));
        let events = go(&mut w, to);
        if let Some(n) = entry {
            assert_eq!(events, [Event::FireLit(n), Event::Entered(to)]);
        } else {
            assert_eq!(events, [Event::Entered(to)]);
        }
        assert!(!w.map.solid_at(w.player.pos));
        let door = |at: Vec2| (at - w.player.pos).length();
        let near = w.map.find(Marker::Exit(from)).into_iter().map(door);
        assert!(near.fold(f32::INFINITY, f32::min) <= TILE * 1.01);
        // Parado, ninguém volta sem querer.
        run(&mut w, NONE, 30);
        assert_eq!(w.place, to);
    }
}

#[test]
fn entering_the_castle_lights_its_campfire() {
    let mut w = traveler();
    go(&mut w, Place::Swamp);
    assert_ne!(w.last_campfire, 7, "o pântano só tem a fogueira comum");
    go(&mut w, Place::Nest);
    assert_eq!(w.last_campfire, 7);
    fall(&mut w);
    assert_eq!(w.place, Place::Nest);
    // Cair do lado de fora também leva de volta à fogueira do castelo.
    go(&mut w, Place::Swamp);
    fall(&mut w);
    assert_eq!(w.place, Place::Nest);
    // Descansar no pântano muda isso.
    go(&mut w, Place::Swamp);
    assert!(use_marker(&mut w, Marker::Campfire(6)).contains(&Event::Rested));
    fall(&mut w);
    assert_eq!(w.place, Place::Swamp);
}

#[test]
fn a_saved_game_opens_beside_the_last_campfire_wherever_it_is() {
    let mut w = traveler();
    go(&mut w, Place::Swamp);
    go(&mut w, Place::Nest);
    let back = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(back.place, Place::Nest);
    let fire = back.map.first(Marker::Campfire(7)).unwrap();
    assert!((back.player.pos - fire).length() <= TILE);
    assert!(back.enemies.iter().all(|e| e.kind != EnemyKind::Wolf));
    // Sem os mapas novos, a fogueira não existe, e o arquivo é recusado sem travar.
    assert!(from_text(&to_text(&w), data(), village()).is_err());
}

#[test]
fn each_place_remembers_what_was_seen() {
    let mut w = traveler();
    let home = w.seen.clone();
    go(&mut w, Place::Swamp);
    let far = w.map.first(Marker::Exit(Place::Nest)).unwrap();
    w.seen.look(far);
    assert!(w.seen.share() < 0.5);
    let mut back = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(home.share() <= back.seen.share());
    go(&mut back, Place::Swamp);
    assert!(back.seen.at(far));
}

#[test]
fn what_was_left_on_the_ground_waits_for_the_player() {
    let mut w = traveler();
    let gear = w.roll_gear(
        laminas_core::workshop::Item::Amulet(CharmKind::Fang),
        Rarity::Rare,
    );
    w.let_fall(Prize::Gear(gear), w.player.pos + vec2(200.0, 0.0));
    go(&mut w, Place::Swamp);
    assert!(w.drops.is_empty());
    go(&mut w, Place::Village);
    assert_eq!(w.drops.len(), 1);
}

#[test]
fn whoever_arrives_running_is_not_sent_back() {
    let mut w = game(ClassId::Ronin, 1);
    let doors = w.map.find(Marker::Exit(Place::Edge));
    w.player.pos = doors[1] + vec2(0.0, TILE);
    let up = Input {
        mv: vec2(0.0, -1.0),
        ..NONE
    };
    let mut events = Vec::new();
    for _ in 0..60 {
        events.extend(w.step(&up));
        if w.place == Place::Edge { break }
    }
    assert_eq!(w.place, Place::Edge);
    let doors = w.map.find(Marker::Exit(Place::Village));
    let door = doors[doors.len() / 2];
    let back = Input { mv: (door - w.player.pos).normalized(), ..NONE };
    events.extend(run(&mut w, back, 180));
    let entered = |e: &&Event| matches!(e, Event::Entered(_));
    assert_eq!(events.iter().filter(entered).count(), 1);
    assert_eq!(w.place, Place::Edge);
    // Soltou a direção: agora a porta leva de volta.
    w.step(&NONE);
    assert!(run(&mut w, back, 10).contains(&Event::Entered(Place::Village)));
    assert_eq!(w.place, Place::Village);
}
