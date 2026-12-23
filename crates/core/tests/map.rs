mod common;

use common::world_map;
use laminas_core::data::EnemyKind;
use laminas_core::map::{Map, Marker, TILE};
use laminas_core::math::vec2;

#[test]
fn the_world_is_160_by_120_with_a_solid_border() {
    let map = world_map();
    assert_eq!((map.w, map.h), (160, 120));
    for x in 0..160 {
        assert!(map.solid(x, 0) && map.solid(x, 119), "coluna {x}");
    }
    for y in 0..120 {
        assert!(map.solid(0, y) && map.solid(159, y), "linha {y}");
    }
}

#[test]
fn every_important_place_exists_and_can_be_reached() {
    let map = world_map();
    let start = map.find(Marker::Start);
    assert_eq!(start.len(), 1);
    let places = [
        Marker::Smith,
        Marker::Villager(0),
        Marker::Villager(1),
        Marker::Campfire(0),
        Marker::Campfire(1),
        Marker::Campfire(2),
        Marker::Chest(0),
        Marker::Chest(1),
        Marker::Stone,
        Marker::Arena,
        Marker::Spawn(EnemyKind::Duelist),
    ];
    for place in places {
        let found = map.find(place);
        assert_eq!(found.len(), 1, "{place:?}");
        assert!(map.reachable(start[0], found[0]), "{place:?} sem caminho");
    }
    for kind in [EnemyKind::Slime, EnemyKind::Wolf, EnemyKind::Skeleton] {
        let found = map.find(Marker::Spawn(kind));
        assert!(found.len() >= 15, "{kind:?}: {}", found.len());
        for spot in found {
            assert!(map.reachable(start[0], spot), "{kind:?} preso em {spot:?}");
        }
    }
}

#[test]
fn there_is_room_to_wake_up_below_each_campfire() {
    let map = world_map();
    for n in 0..3 {
        let fire = map.find(Marker::Campfire(n))[0];
        assert!(!map.solid_at(fire + vec2(0.0, TILE)), "fogueira {n}");
    }
}

#[test]
fn an_unknown_character_is_reported_with_line_and_column() {
    let err = Map::parse("// legenda\n...\n.?.\n").unwrap_err();
    assert!(
        err.contains("linha 3") && err.contains("coluna 2") && err.contains('?'),
        "{err}"
    );
    let err = Map::parse("...\n..\n").unwrap_err();
    assert!(err.contains("linha 2"), "{err}");
    assert!(Map::parse("// só legenda\n").is_err());
}

#[test]
fn a_wall_separates_what_is_not_connected() {
    let map = Map::parse("@.#.\n..#D\n").unwrap();
    let (start, duelist) = (
        map.find(Marker::Start)[0],
        map.find(Marker::Spawn(EnemyKind::Duelist))[0],
    );
    assert!(!map.reachable(start, duelist));
}

#[test]
fn the_arena_ends_at_its_gate() {
    let map = world_map();
    let center = map.find(Marker::Arena)[0];
    assert!(map.in_arena(center));
    assert!(!map.in_arena(map.find(Marker::Start)[0]));
    assert!(
        !map.in_arena(center + vec2(0.0, 14.0 * TILE)),
        "do lado de fora do portão"
    );
}
