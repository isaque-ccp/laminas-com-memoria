//! O portal do Jardim Carmesim, na praça da vila, e o que há do outro lado.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::input::Input;
use laminas_core::lands::{Lands, Place};
use laminas_core::map::{Map, Marker, TILE};
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

/// Um pátio embaixo, o portal no meio e o jardim em cima.
const SMALL: &str = "#######\n#..G..#\n#.....#\n#.....#\n##***##\n#.....#\n#..@..#\n#######\n";

fn small() -> World {
    let map = Map::parse(SMALL).unwrap();
    let mut w = World::new_game(data(), map, ClassId::Ronin, 1);
    w.choose_starter(SwordId::VentoRaso);
    w
}

const UP: Input = Input {
    mv: vec2(0.0, -1.0),
    ..NONE
};

const GATE: Marker = Marker::Exit(Place::Crimson);

#[test]
fn the_portal_is_solid_until_it_opens() {
    let mut w = small();
    let gate = w.map.first(GATE).unwrap();
    run(&mut w, UP, 120);
    assert!(w.player.pos.y > gate.y, "atravessou fechado");
    w.map.open_all();
    run(&mut w, UP, 60);
    assert!(w.player.pos.y < gate.y, "não passou aberto");
}

#[test]
fn dodging_does_not_cross_the_sealed_portal() {
    let mut w = small();
    equip_sword_skill(&mut w);
    let gate = w.map.first(GATE).unwrap();
    for _ in 0..6 {
        tap(&mut w, Input { dodge: true, ..UP }, 40);
        tap(
            &mut w,
            Input {
                skills: [true, false, false],
                ..UP
            },
            40,
        );
        w.player.mana = w.player.max_mana;
        w.player.stamina = 100.0;
    }
    assert!(w.player.pos.y > gate.y);
}

#[test]
fn touching_the_sealed_portal_only_talks() {
    let mut w = small();
    assert!(use_marker(&mut w, GATE).contains(&Event::PortalSealed(Place::Crimson)));
    assert!(!w.map.portal_open(Place::Crimson));
    w.map.open_all();
    assert_eq!(w.nearby(), None);
}

#[test]
fn a_map_without_the_portal_says_what_is_missing() {
    let problems = Lands::from(Map::parse("@..\n...\n").unwrap())
        .problems()
        .join("; ");
    assert!(
        problems.contains("Crimson: falta Campfire(3)"),
        "{problems}"
    );
    assert!(problems.contains("falta Campfire(3)"), "{problems}");
}

/// Uma partida no mapa de verdade, com Bragar já vencido.
fn after_bragar() -> World {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    let bragar = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar);
    bragar.unwrap().hp = 0.0;
    assert!(w.step(&NONE).contains(&Event::BossDefeated));
    cross(&mut w, Place::Village);
    w
}

#[test]
fn the_portal_leads_to_the_garden_only_after_bragar_falls() {
    let mut w = game(ClassId::Ronin, 1);
    assert_eq!(
        use_marker(&mut w, GATE),
        [Event::PortalSealed(Place::Crimson)]
    );
    run(&mut w, UP, 120);
    assert_eq!(w.place, Place::Village);

    let mut w = after_bragar();
    w.player.pos = w.map.first(GATE).unwrap() + vec2(TILE, TILE * 2.0);
    assert!(run(&mut w, UP, 60).contains(&Event::Entered(Place::Crimson)));
}

#[test]
fn an_old_save_with_bragar_beaten_opens_the_portal() {
    let saved = to_text(&after_bragar());
    let w = from_text(&saved, data(), all_lands()).unwrap();
    assert!(w.map.portal_open(Place::Crimson));
    let saved = to_text(&game(ClassId::Ronin, 1));
    let w = from_text(&saved, data(), all_lands()).unwrap();
    assert!(!w.map.portal_open(Place::Crimson));
}

#[test]
fn resting_in_the_garden_survives_a_save() {
    let mut w = after_bragar();
    assert!(use_marker(&mut w, Marker::Campfire(3)).contains(&Event::Rested));
    let w = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(w.last_campfire, 3);
    assert_eq!(w.place, Place::Crimson);
}

#[test]
fn dying_keeps_the_portal_open() {
    let mut w = after_bragar();
    use_marker(&mut w, Marker::Campfire(3));
    w.player.pos = w.map.first(Marker::Campfire(3)).unwrap() + vec2(0.0, TILE);
    striking_skeleton(&mut w, 1.0, 1);
    w.player.hp = 1.0;
    let events = run(&mut w, NONE, 600);
    assert!(events.contains(&Event::Respawned));
    assert_eq!(w.place, Place::Crimson);
    cross(&mut w, Place::Village);
    assert!(w.map.portal_open(Place::Crimson));
}

#[test]
fn nobody_waits_beside_the_garden_campfire() {
    let map = map_of(Place::Crimson);
    let fire = map.first(Marker::Campfire(3)).unwrap();
    let spots = map
        .markers()
        .iter()
        .filter(|(m, _)| matches!(m, Marker::Spawn(_)));
    let garden: Vec<_> = spots.collect();
    assert!(garden.len() >= 10, "{}", garden.len());
    for (kind, at) in garden {
        assert!(
            (*at - fire).length() > 90.0,
            "{kind:?} perto demais da fogueira"
        );
    }
}
