mod common;

use std::collections::HashSet;

use common::{all_lands, map_of};
use laminas_core::data::EnemyKind;
use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE, tile_of};
use laminas_core::math::{Vec2, vec2};

/// A vila e os quatro mundos, com tudo aberto.
fn open_air() -> impl Iterator<Item = (Place, Map)> {
    let places = Place::ALL.into_iter().filter(|place| !place.castle());
    places.map(move |place| {
        let mut map = map_of(place);
        map.open_all();
        (place, map)
    })
}

/// Por onde se entra: na vila, acordando; nos mundos, pelo portal.
fn way_in(place: Place) -> Marker {
    match place {
        Place::Village => Marker::Start,
        _ => Marker::Exit(place.doors().first().copied().unwrap_or(Place::Village)),
    }
}

#[test]
fn every_world_has_a_solid_border() {
    for (place, map) in open_air() {
        for x in 0..map.w as i32 {
            assert!(
                map.solid(x, 0) && map.solid(x, map.h as i32 - 1),
                "{place:?} {x}"
            );
        }
        for y in 0..map.h as i32 {
            assert!(
                map.solid(0, y) && map.solid(map.w as i32 - 1, y),
                "{place:?} {y}"
            );
        }
    }
}

#[test]
fn every_world_is_larger_than_the_village() {
    let size = |place| map_of(place).w * map_of(place).h;
    for place in Place::WORLDS {
        assert!(size(place) > 2 * size(Place::Village), "{place:?}");
    }
}

#[test]
fn every_marker_can_be_reached_from_the_way_in() {
    for (place, map) in open_air() {
        let start = map.first(way_in(place)).unwrap();
        for (marker, at) in map.markers() {
            assert!(
                map.reachable(start, *at),
                "{place:?}: {marker:?} preso em {at:?}"
            );
        }
    }
}

#[test]
fn everything_unique_exists_only_once_in_the_whole_game() {
    let fires = (0..laminas_core::campfire::FIRES).map(Marker::Campfire);
    let signs = (0..Marker::SIGNS as u8).map(Marker::Sign);
    let shrines = (0..Marker::SHRINES).map(|n| Marker::Shrine(n as u8));
    let others = [
        Marker::Start,
        Marker::Smith,
        Marker::Villager(0),
        Marker::Villager(1),
        Marker::Chest(0),
        Marker::Chest(1),
        Marker::Stone,
        Marker::Spawn(EnemyKind::Duelist),
    ];
    let maps = Place::ALL.map(map_of);
    for marker in fires.chain(signs).chain(shrines).chain(others) {
        let found: usize = maps.iter().map(|map| map.find(marker).len()).sum();
        assert_eq!(found, 1, "{marker:?}");
    }
}

#[test]
fn there_is_room_to_wake_up_below_each_campfire() {
    for (place, map) in open_air() {
        for (marker, at) in map.markers() {
            if matches!(marker, Marker::Campfire(_)) {
                assert!(!map.solid_at(*at + vec2(0.0, TILE)), "{place:?} {marker:?}");
            }
        }
    }
}

/// Se dá para ir de um lugar ao outro sem tirar os pés do caminho.
fn follows_the_path(map: &Map, from: Marker, to: Marker) -> bool {
    let trail = |x: i32, y: i32| {
        use laminas_core::map::Tile::*;
        !map.solid(x, y)
            && matches!(
                map.tile(x, y),
                Path | Torii | Floor | Bridge | Gate | Veil(_) | Seal(_)
            )
    };
    let around = |m: Marker| {
        let (x, y) = tile_of(map.find(m)[0]);
        (-3..=3).flat_map(move |dy| (-3..=3).map(move |dx| (x + dx, y + dy)))
    };
    let mut queue: Vec<_> = around(from).filter(|(x, y)| trail(*x, *y)).collect();
    let mut seen: HashSet<_> = queue.iter().copied().collect();
    while let Some((x, y)) = queue.pop() {
        for near in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if trail(near.0, near.1) && seen.insert(near) {
                queue.push(near);
            }
        }
    }
    around(to).any(|at| seen.contains(&at))
}

#[test]
fn trails_in_generated_areas() {
    let pieces = laminas_core::areas::Pieces::parse(include_str!("../../../data/pieces.txt")).unwrap();
    for place in Place::AREAS {
        for seed in 1..=300 {
            let mut map = pieces.draw(place, seed);
            map.open_all();
            for marker in place.must() {
                if !matches!(marker, Marker::Spawn(_) | Marker::Champion(_) | Marker::Sign(_)) {
                    assert!(follows_the_path(&map, way_in(place), marker), "{place:?} {seed} {marker:?}");
                }
            }
            if place == Place::Road {
                let from = map.first(way_in(place)).unwrap() + vec2(0.0, TILE);
                let to = map.first(Marker::Exit(Place::Forge)).unwrap();
                assert!(steps(&map, from, to) as f32 * TILE > (from - to).length() * 1.35, "{seed}");
            }
        }
    }
}

#[test]
fn a_path_on_the_ground_leads_to_every_important_place() {
    for (place, map) in open_air() {
        for (marker, _) in map.markers() {
            let matters = matches!(
                marker,
                Marker::Campfire(_)
                    | Marker::Chest(_)
                    | Marker::Stone
                    | Marker::Shrine(_)
                    | Marker::Den(_)
                    | Marker::Exit(_)
            );
            assert!(
                !matters || follows_the_path(&map, way_in(place), *marker),
                "{place:?}: o caminho até {marker:?} some no meio"
            );
        }
    }
}

/// Quantos blocos tem o caminho mais curto entre dois pontos.
fn steps(map: &Map, from: Vec2, to: Vec2) -> usize {
    let (start, goal) = (tile_of(from), tile_of(to));
    let (mut edge, mut seen) = (vec![start], HashSet::from([start]));
    for walked in 0..map.w * map.h {
        if edge.contains(&goal) {
            return walked;
        }
        let near = |(x, y)| [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
        edge = edge.into_iter().flat_map(near).collect();
        edge.retain(|&(x, y)| !map.solid(x, y) && seen.insert((x, y)));
    }
    panic!("sem caminho")
}

#[test]
fn no_road_to_a_castle_is_a_straight_line() {
    for castle in [Place::Forge, Place::Palace, Place::Nest] {
        let map = map_of(castle.outside());
        let from = map.first(way_in(castle.outside())).unwrap() + vec2(0.0, TILE);
        let to = map.first(Marker::Exit(castle)).unwrap();
        let walked = steps(&map, from, to) as f32 * TILE;
        let straight = (from - to).length();
        assert!(
            walked > straight * 1.35,
            "{castle:?}: {walked} por {straight}"
        );
        assert!(walked > 60.0 * TILE, "{castle:?} perto demais do portal");
    }
}

#[test]
fn a_torii_lets_people_through_only_between_its_feet() {
    let map = Map::parse(".I^^^I.\n").unwrap();
    let solid: Vec<bool> = (0..7).map(|x| map.solid(x, 0)).collect();
    assert_eq!(solid, [false, true, false, false, false, true, false]);
}

#[test]
fn an_unknown_character_is_reported_with_line_and_column() {
    let err = Map::parse("// legenda\n...\n.§.\n").unwrap_err();
    assert!(
        err.contains("linha 3") && err.contains("coluna 2") && err.contains('§'),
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
    let lands = all_lands();
    for (place, marker, boss, out) in [
        (Place::Palace, Marker::Clearing, EnemyKind::Akane, 11.0),
        (Place::Forge, Marker::Arena, EnemyKind::Bragar, 14.0),
    ] {
        let map = lands.map(place).unwrap();
        let center = map.find(marker)[0];
        assert_eq!(map.arena_of(center), Some(boss));
        let outside = center + vec2(0.0, out * TILE);
        assert!(!map.solid_at(outside) && !map.in_arena(outside), "{boss:?}");
        assert!(!map.in_arena(map.first(Marker::Exit(place.outside())).unwrap()));
    }
}

#[test]
fn the_hunting_grounds_are_large_and_full_around_their_campfires() {
    for (fire, kinds, place) in [
        (4, &[EnemyKind::Wolf][..], Place::Howling),
        (5, &[EnemyKind::Leech, EnemyKind::Acolyte][..], Place::Crimson),
    ] {
        let map = map_of(place);
        let fire = map.find(Marker::Campfire(fire))[0];
        for &kind in kinds {
            let near = map.find(Marker::Spawn(kind)).into_iter();
            let near = near.filter(|p| (*p - fire).length() < 45.0 * TILE);
            assert!(near.count() >= 8, "{kind:?}");
        }
        // Dá para descansar sem que ninguém perceba.
        let foes = map.markers().iter();
        let mut foes = foes.filter(|(m, _)| matches!(m, Marker::Spawn(_)));
        assert!(foes.all(|(_, p)| (*p - fire).length() > 5.0 * TILE));
    }
}
