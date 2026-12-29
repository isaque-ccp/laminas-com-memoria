//! Os pontos de horda ficam fora da trilha e têm espaço para o bando.

mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::horde::band;
use laminas_core::lands::Place;
use laminas_core::map::{Marker, TILE, Tile, tile_of};
use laminas_core::math::{Vec2, vec2};
use laminas_core::world::World;

#[test]
fn every_world_has_four_roomy_and_quiet_spots() {
    let lands = all_lands();
    for place in Place::WORLDS {
        let map = lands.map(place).unwrap();
        let spots: Vec<_> = (0..Marker::HORDES as u8)
            .map(|n| {
                let found = map.find(Marker::Horde(n));
                assert_eq!(found.len(), 1, "{place:?} horda {n}: quantidade {}", found.len());
                found[0]
            })
            .collect();

        let width = (map.center().x * 2.0 / TILE).round() as i32;
        let height = (map.center().y * 2.0 / TILE).round() as i32;
        for (n, &spot) in spots.iter().enumerate() {
            let (sx, sy) = tile_of(spot);
            for y in 0..height {
                for x in 0..width {
                    if map.tile(x, y) == Tile::Path {
                        let distance = (vec2((x - sx) as f32, (y - sy) as f32)).length();
                        assert!(distance >= 8.0, "{place:?} horda {n} ({sx},{sy}): trilha ({x},{y}) a {distance:.1} blocos");
                    }
                }
            }
            for &(marker, at) in map.markers() {
                let distance = (at - spot).length() / TILE;
                if matches!(marker, Marker::Campfire(_)) {
                    assert!(distance >= 20.0, "{place:?} horda {n}: fogueira a {distance:.1} blocos");
                } else if !matches!(marker, Marker::Spawn(_)) && marker != Marker::Horde(n as u8) {
                    assert!(distance >= 9.0, "{place:?} horda {n}: {marker:?} a {distance:.1} blocos");
                }
            }
            for other in spots.iter().skip(n + 1) {
                let distance = (spot - *other).length() / TILE;
                assert!(distance >= 25.0, "{place:?} horda {n}: outra horda a {distance:.1} blocos");
            }

            let mut roomy = 0;
            let mut dry = 0;
            let mut total = 0;
            for y in sy - 5..=sy + 5 {
                for x in sx - 5..=sx + 5 {
                    let distance = vec2((x - sx) as f32, (y - sy) as f32).length();
                    if distance <= 5.5 {
                        total += 1;
                        let at = vec2((x as f32 + 0.5) * TILE, (y as f32 + 0.5) * TILE);
                        if !map.solid(x, y) && map.reachable(spot, at) {
                            roomy += 1;
                        }
                        if map.tile(x, y) != Tile::Shallow {
                            dry += 1;
                        }
                    }
                }
            }
            assert!(!map.solid(sx, sy), "{place:?} horda {n}: bloco central sólido");
            assert_ne!(map.tile(sx, sy), Tile::Shallow, "{place:?} horda {n}: bloco central raso");
            assert!(roomy >= 50, "{place:?} horda {n}: só {roomy} blocos livres e alcançáveis");
            assert!(dry > total / 2, "{place:?} horda {n}: só {dry}/{total} blocos fora da água rasa");
        }
    }
}

#[test]
fn a_whole_band_is_born_on_its_side_of_the_walls_and_out_of_sight_of_the_trail() {
    let lands = all_lands();
    for place in Place::WORLDS {
        let map = lands.map(place).unwrap();
        // Onde passa quem não procurou o bando: a trilha e a pedra da provação.
        let mut quiet = map.find(Marker::Stone);
        for y in 0..(map.center().y * 2.0 / TILE) as i32 {
            for x in 0..(map.center().x * 2.0 / TILE) as i32 {
                if map.tile(x, y) == Tile::Path {
                    quiet.push(vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE);
                }
            }
        }
        // Raspar a quina de uma árvore não conta: uma parede tem um bloco inteiro de grossura.
        let walled = |a: Vec2, b: Vec2| {
            let solid = (0..=200).filter(|&i| map.solid_at(a + (b - a) * (i as f32 / 200.0))).count();
            solid as f32 / 200.0 * (b - a).length() >= TILE
        };
        let mut w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
        assert!(w.choose_starter(SwordId::VentoRaso));
        w.travel(place, &mut vec![]);
        for n in 0..Marker::HORDES as u8 {
            let spot = map.first(Marker::Horde(n)).unwrap();
            let count: usize = band(place, n).iter().map(|b| b.1).sum();
            for _ in 0..40 {
                w.call_horde(n, Some(true));
                let members = w.enemies.iter().filter(|e| e.horde.is_some_and(|m| m.spot == n));
                assert_eq!(members.clone().count(), count + 1, "{place:?} horda {n}");
                for foe in members {
                    assert!(!walled(spot, foe.pos), "{place:?} horda {n}: atrás de uma parede em {:?}", foe.pos);
                    let sight = w.data.foe(foe).sight;
                    let seen = quiet.iter().find(|&&at| (at - foe.pos).length() <= sight && map.clear(foe.pos, at));
                    assert!(seen.is_none(), "{place:?} horda {n}: em {:?} vê {seen:?}", foe.pos);
                }
            }
        }
    }
}
