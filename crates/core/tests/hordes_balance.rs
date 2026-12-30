mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::horde::band;
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::{Map, Marker};
use laminas_core::math::{Dir8, vec2};
use laminas_core::tree::{ATTACK_FIRST, LIFE_FIRST};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

// A mesma clareira para comparar os bandos sem interferência dos vizinhos.
fn ready(place: Place, n: u8, seed: u64) -> World {
    let mut rows = vec![".".repeat(32); 24];
    rows[2].replace_range(2..5, "@.B");
    rows[12].replace_range(16..17, ["á", "é", "í", "ó"][n as usize]);
    let map = Map::parse(&rows.join("\n")).unwrap();
    let maps = Place::ALL.map(|p| if p == place { map.clone() } else { Map::room(10, 10) });
    let mut w = World::new_game(data(), maps, ClassId::Ronin, seed);
    assert!(w.choose_starter(SwordId::VentoRaso));
    w.travel(place, &mut vec![]);
    let sword = match place.world() {
        Place::Edge => SwordId::VentoRaso,
        Place::Outskirts => SwordId::FioDaForja,
        Place::Crimson => SwordId::UltimaGota,
        Place::Swamp => SwordId::LinguaBifida,
        _ => unreachable!(),
    };
    let (low, high) = place.world().levels().unwrap();
    while w.player.level < place.area_level().unwrap_or((low + high) / 2) {
        w.player.gain_xp(20);
    }
    for i in 0..w.player.points {
        assert!(w.grow_towards(if i % 2 == 0 { &ATTACK_FIRST } else { &LIFE_FIRST }));
    }
    let mut gear = if let Some(level) = place.area_level() {
        w.roll_at(Item::Weapon(sword), Rarity::Common, None, level)
    } else {
        w.roll_gear(Item::Weapon(sword), Rarity::Common)
    };
    gear.affixes.clear();
    let id = gear.id;
    w.collect_gear(gear, &mut vec![]);
    assert!(w.player.equip_gear(0, id));
    w.player.hp = w.player.max_hp;
    w
}

#[test]
fn one_or_two_lights_kill_each_small_foe() {
    for place in band_places() {
        for n in bands(place) {
            for &(kind, _) in band(place, n) {
                let mut w = ready(place, n, 1);
                w.enemies.retain(|e| e.small() && e.kind == kind);
                w.enemies.truncate(1);
                w.player.pos = w.enemies[0].pos - vec2(14., 0.);
                w.player.facing = Dir8::Right;
                let mut hits = 0;
                for _ in 0..120 {
                    for event in w.step(&LIGHT) {
                        if matches!(event, Event::Hit { .. }) {
                            hits += 1;
                        }
                    }
                    if w.enemies.is_empty() { break; }
                }
                assert!(w.enemies.is_empty() && (1..=2).contains(&hits), "{place:?} {kind:?} {hits}");
            }
        }
    }
}

fn fight(mut w: World, n: u8, leader: bool) -> (bool, f32, f32) {
    w.call_horde(n, Some(leader));
    let count: usize = band(w.place, n).iter().map(|p| p.1).sum();
    assert_eq!(w.enemies.len(), count + usize::from(leader));
    w.player.pos = w.map.first(Marker::Horde(n)).unwrap() - vec2(100., 0.);
    let mut lost = 0.;
    for step in 1..=3600 {
        let from = w.player.pos;
        let foe = w.enemies.iter()
            .min_by_key(|e| (e.pos - from).length().to_bits()).unwrap();
        let gap = foe.pos - from;
        let dir = gap.normalized();
        let input = if matches!(foe.state, EnemyState::Windup { left: 1..=2 }) {
            Input { mv: vec2(dir.y, -dir.x), dodge: true, ..NONE }
        } else if gap.length() <= 23. {
            Input { mv: dir * 0.01, ..LIGHT }
        } else {
            Input { mv: dir, ..NONE }
        };
        let hp = w.player.hp;
        w.step(&input);
        lost += (hp - w.player.hp).max(0.);
        if !w.player.alive() || w.enemies.is_empty() {
            return (w.player.alive(), lost, step as f32 / 60.);
        }
    }
    (false, lost, 60.)
}

#[test]
fn every_band_is_easy_but_costs_life() {
    let mut failed = Vec::new();
    for place in band_places() {
        for n in bands(place) {
            for leader in [false, true] {
                let (mut wins, mut hurt, mut life, mut seconds) = (0, 0, 0., 0.);
                for seed in 1..=5 {
                    let (won, lost, time) = fight(ready(place, n, seed), n, leader);
                    hurt += i32::from(lost > 0.);
                    if won {
                        wins += 1;
                        life += lost;
                        seconds += time;
                    }
                }
                println!("{place:?} {n} {leader} {wins} {hurt} {:.1} {:.1}", life / wins as f32, seconds / wins as f32);
                if wins < 4 || hurt < 3 { failed.push((place, n, leader, wins, hurt)); }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

#[test]
fn small_foes_leave_about_one_piece_and_two_orbs_per_three_bands() {
    for place in band_places() {
        for n in bands(place) {
            let mut w = ready(place, n, 1);
            let (mut gear, mut orbs) = (0, 0);
            for _ in 0..500 {
                w.call_horde(n, Some(false));
                for e in &mut w.enemies { e.hp = 0.; }
                w.step(&NONE);
                for d in w.drops.drain(..) {
                    gear += i32::from(matches!(d.prize, Prize::Gear(_)));
                    orbs += i32::from(matches!(d.prize, Prize::Craft(_)));
                }
            }
            let (pieces, crafts) = (gear as f32 / 500., orbs as f32 / 500.);
            println!("{place:?} {n} {pieces} {crafts}");
            assert!((0.7..=2.).contains(&pieces) && (0.5..=1.).contains(&crafts), "{place:?} {n} {pieces} {crafts}");
        }
    }
}
