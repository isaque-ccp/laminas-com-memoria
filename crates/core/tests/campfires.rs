//! As fogueiras: acendem quando se chega perto, guardam onde se acorda e levam umas às outras.

mod common;

use common::*;
use laminas_core::data::ClassId;
use laminas_core::lands::Place;
use laminas_core::map::Marker;
use laminas_core::math::{Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

fn begin() -> World {
    let mut w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    assert!(w.choose_starter(ClassId::Ronin.starters()[0]));
    w
}

fn go(w: &mut World, place: Place) {
    cross(w, place);
    w.enemies.clear();
}

/// Fica embaixo da fogueira e dá tempo de ela acender.
fn stand(w: &mut World, fire: u8) -> Vec<Event> {
    w.player.pos = w.map.first(Marker::Campfire(fire)).unwrap() + vec2(0.0, 16.0);
    w.enemies.clear();
    run(w, NONE, 40)
}

#[test]
fn a_fire_lights_when_the_player_arrives_and_becomes_the_place_to_wake() {
    let mut w = begin();
    assert!(w.fire_lit(0), "a da vila já nasce acesa");
    go(&mut w, Place::Edge);
    assert!(!w.fire_lit(12));
    let events = stand(&mut w, 12);
    assert_eq!(events.iter().filter(|e| **e == Event::FireLit(12)).count(), 1);
    assert!(w.fire_lit(12));
    assert_eq!(w.last_campfire, 12);
    // Passar de novo não anuncia outra vez, mas volta a ser onde se acorda.
    stand(&mut w, 1);
    assert_eq!(w.last_campfire, 1);
    assert!(!stand(&mut w, 12).contains(&Event::FireLit(12)));
    assert_eq!(w.last_campfire, 12);
    // Longe dela, cair traz de volta.
    w.player.pos = w.map.first(Marker::Den(0)).unwrap();
    w.player.hp = 0.0;
    w.player.action = Action::Dead;
    run(&mut w, NONE, 200);
    let fire = w.map.first(Marker::Campfire(12)).unwrap();
    assert!((w.player.pos - fire).length() < 20.0);
}

#[test]
fn trips_go_to_the_village_and_to_lit_fires_of_the_same_world() {
    let mut w = begin();
    stand(&mut w, 0);
    assert_eq!(w.fire_trips(), [], "nada aceso lá fora");
    go(&mut w, Place::Edge);
    stand(&mut w, 1);
    go(&mut w, Place::Howling);
    stand(&mut w, 4);
    go(&mut w, Place::Village);
    stand(&mut w, 0);
    assert_eq!(w.fire_trips(), [1, 13, 4], "da vila, para todas as acesas");
    go(&mut w, Place::Outskirts);
    stand(&mut w, 2);
    assert_eq!(w.fire_trips(), [0], "a outra das Ruínas ainda está apagada");
    go(&mut w, Place::Road);
    stand(&mut w, 10);
    assert_eq!(w.fire_trips(), [0, 2]);
    // O castelo é do mesmo mundo, e a fogueira dele se acende na entrada.
    go(&mut w, Place::Forge);
    stand(&mut w, 8);
    assert_eq!(w.fire_trips(), [0, 2, 10]);
    assert_eq!(w.ride(0), [Event::Rode(0)]);
    assert_eq!(w.fire_trips(), [1, 13, 4, 2, 10, 8]);
    assert_eq!(w.fire_world(8), Some(Place::Outskirts));
    assert_eq!(w.ride(8), [Event::Rode(8)]);
    assert_eq!((w.place, w.last_campfire), (Place::Forge, 8));
    // Longe de uma fogueira não se viaja.
    w.player.pos += vec2(0.0, 200.0);
    assert_eq!(w.fire_trips(), []);
}

#[test]
fn a_trip_lands_beside_the_other_fire_with_everyone_back_in_place() {
    let mut w = begin();
    go(&mut w, Place::Outskirts);
    go(&mut w, Place::Road);
    stand(&mut w, 10);
    go(&mut w, Place::Forge);
    stand(&mut w, 8);
    assert!(w.enemies.is_empty());
    let beside = |w: &World, n| {
        let fire = w.map.first(Marker::Campfire(n)).unwrap();
        (w.player.pos - fire).length() < 20.0 && !w.map.solid_at(w.player.pos)
    };
    assert_eq!(w.ride(10), [Event::Rode(10)]);
    assert_eq!((w.place, w.last_campfire, w.doorstep), (Place::Road, 10, None));
    assert!(beside(&w, 10) && !w.enemies.is_empty());
    assert_eq!(w.ride(0), [Event::Rode(0)]);
    assert_eq!(w.place, Place::Village);
    assert!(beside(&w, 0));
}

#[test]
fn a_trip_that_is_not_offered_does_nothing() {
    let mut w = begin();
    go(&mut w, Place::Edge);
    stand(&mut w, 1);
    let at: Vec2 = w.player.pos;
    // Apagada, de outro mundo, a mesma e uma que não existe.
    for fire in [4, 2, 1, 200] {
        assert_eq!(w.ride(fire), []);
        assert_eq!((w.place, w.player.pos), (Place::Edge, at), "{fire}");
    }
}

#[test]
fn lit_fires_are_saved_and_old_saves_remember_the_ones_already_seen() {
    let mut w = begin();
    go(&mut w, Place::Crimson);
    stand(&mut w, 3);
    go(&mut w, Place::Outskirts);
    stand(&mut w, 2);
    let text = to_text(&w);
    let lit = |w: &World| (0..laminas_core::campfire::FIRES).filter(|&n| w.fire_lit(n)).collect::<Vec<_>>();
    let back = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(lit(&back), lit(&w));
    // Um jogo salvo de antes não tem a lista: valem as fogueiras que já apareceram na tela.
    let start = text.find("fires:").expect("a lista é gravada");
    let end = start + text[start..].find(']').unwrap() + 1;
    let end = end + text[end..].find(',').unwrap() + 1;
    let old = format!("{}{}", &text[..start], &text[end..]);
    let back = from_text(&old, data(), all_lands()).unwrap();
    for fire in [0, 2, 3] {
        assert!(back.fire_lit(fire), "{fire}");
    }
    assert!(!back.fire_lit(5) && !back.fire_lit(8));
}
