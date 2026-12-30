mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::horde::{HORDE_S, SPREAD, band};
use laminas_core::lands::Place;
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::{Map, Marker};
use laminas_core::math::{ticks, vec2};
use laminas_core::orb::OrbKind;
use laminas_core::world::World;

fn room(place: Place, n: u8) -> World {
    let mut rows = vec![".".repeat(56); 40];
    rows[2].replace_range(2..5, "@.B");
    rows[23].replace_range(38..39, ["á", "é", "í", "ó"][n as usize]);
    rows[21].replace_range(35..42, ",,~##~,");
    for row in &mut rows {
        row.replace_range(42..43, "#");
    }
    let map = Map::parse(&rows.join("\n")).unwrap();
    let maps = Place::ALL.map(|p| if p == place { map.clone() } else { Map::room(10, 10) });
    let mut w = World::new_game(data(), maps, ClassId::Ronin, 42);
    w.choose_starter(SwordId::VentoRaso);
    w.travel(place, &mut vec![]);
    w
}

fn kill(w: &mut World) {
    for e in &mut w.enemies {
        e.hp = 0.0;
    }
    w.step(&NONE);
}

fn advance(w: &mut World, count: u32) {
    for _ in 0..count {
        w.step(&NONE);
    }
}

#[test]
fn a_band_has_eight_to_fifteen_small_foes() {
    for place in band_places() {
        for n in bands(place) {
            let mut w = room(place, n);
            let at = w.map.first(Marker::Horde(n)).unwrap();
            w.venom.puddles.push(laminas_core::venom::Puddle {
                pos: at, radius: 24.0, left: 60,
            });
            w.call_horde(n, Some(true));
            let count = w.enemies.iter().filter(|e| e.small()).count();
            assert!((8..=14).contains(&count));
            assert_eq!(count, band(place, n).iter().map(|p| p.1).sum::<usize>());
            assert_eq!(w.enemies.len(), count + 1);
            assert_eq!(w.enemies.iter().filter(|e| e.leads()).count(), 1);
            for e in &w.enemies {
                let def = w.data.foe(e);
                assert_eq!(e.hp, def.hp);
                assert!((e.pos - at).length() <= SPREAD);
                assert!(w.map.reachable(w.player.pos, e.pos));
                for x in [-1., 0., 1.] {
                    for y in [-1., 0., 1.] {
                        let p = e.pos + vec2(x, y) * def.size;
                        assert!(!w.map.solid_at(p) && !w.green_at(p));
                    }
                }
            }
        }
    }
}

#[test]
fn one_band_in_four_brings_a_leader() {
    let mut w = room(Place::Edge, 0);
    let leaders = (0..400).filter(|_| {
        w.call_horde(0, None);
        w.enemies.iter().any(|e| e.leads())
    }).count();
    assert!((70..=130).contains(&leaders), "{leaders}");
}

#[test]
fn up_to_four_of_a_band_attack_at_once() {
    for (small, common, limit) in [(true, false, 4), (false, true, 2), (true, true, 4)] {
        let mut w = room(Place::Edge, 0);
        w.enemies.clear();
        if small {
            w.call_horde(0, Some(false));
        }
        if common {
            for _ in 0..12 {
                w.spawn(EnemyKind::Slime, w.player.pos);
            }
        }
        w.player.pos = vec2(300., 300.);
        w.player.hp = 10000.;
        let count = w.enemies.len();
        for (i, e) in w.enemies.iter_mut().enumerate() {
            let angle = std::f32::consts::TAU * i as f32 / count as f32;
            e.pos = w.player.pos + vec2(angle.cos(), angle.sin()) * 28.;
            e.home = e.pos;
        }
        let peak = (0..600).map(|_| {
            w.step(&NONE);
            w.enemies.iter().filter(|e| e.attacking()).count()
        }).max().unwrap();
        assert_eq!(peak, limit);
    }
}

#[test]
fn when_one_sees_the_player_all_of_them_come() {
    let mut w = room(Place::Edge, 0);
    w.call_horde(0, Some(false));
    w.player.pos = vec2(420., 376.);
    w.step(&NONE);
    assert!(w.enemies.iter().all(|e| e.state == EnemyState::Idle));
    w.enemies[0].pos = w.player.pos + vec2(80., 0.);
    w.step(&NONE);
    assert!(w.enemies.iter().all(|e| e.state == EnemyState::Chase));
}

#[test]
fn a_cleared_band_comes_back_after_ninety_seconds_and_never_on_screen() {
    let mut w = room(Place::Edge, 0);
    let at = w.map.first(Marker::Horde(0)).unwrap();
    for axis in [vec2(321. + SPREAD, 0.), vec2(0., 181. + SPREAD)] {
        w.player.pos = at - axis;
        kill(&mut w);
        advance(&mut w, ticks(HORDE_S) - 1);
        assert!(w.enemies.is_empty());
        w.step(&NONE);
        assert!(!w.enemies.is_empty());
        kill(&mut w);
        w.player.pos = at - vec2(320. + SPREAD, 180. + SPREAD);
        advance(&mut w, 2 * ticks(HORDE_S));
        assert!(w.enemies.is_empty());
        w.player.pos = at - axis;
        w.step(&NONE);
        assert!(!w.enemies.is_empty());
    }
}

#[test]
fn the_clock_waits_for_the_last_one() {
    let mut w = room(Place::Edge, 0);
    w.enemies.truncate(1);
    advance(&mut w, 2 * ticks(HORDE_S));
    assert_eq!(w.enemies.len(), 1);
}

#[test]
fn resting_fills_every_band_without_doubling() {
    let mut w = room(Place::Edge, 0);
    let full = |w: &World| assert_eq!(w.enemies.iter().filter(|e| e.small()).count(), 12);
    full(&w);
    kill(&mut w);
    use_marker(&mut w, Marker::Campfire(1));
    full(&w);
    w.enemies.truncate(2);
    w.player.hp = 0.;
    w.player.action = laminas_core::player::Action::Dead;
    advance(&mut w, ticks(6.));
    full(&w);
    kill(&mut w);
    w.travel(Place::Village, &mut vec![]);
    w.travel(Place::Edge, &mut vec![]);
    full(&w);
}

#[test]
fn a_whole_band_teaches_and_refills_like_three_foes() {
    for leader in [false, true] {
        let mut w = room(Place::Edge, 0);
        w.call_horde(0, Some(leader));
        w.enemies.retain(|e| e.leads() == leader);
        w.player.flasks[0].uses = 0;
        let xp = w.data.enemy(EnemyKind::Slime).xp;
        let captain = w.data.foe(&w.enemies[0]).xp;
        kill(&mut w);
        assert_eq!(w.player.flasks[0].quarters, if leader { 1 } else { 3 });
        assert_eq!(w.player.xp, if leader { captain } else { 12 * (xp as f32 / 4.).round() as u32 });
    }
}

#[test]
fn small_foes_leave_a_third_of_the_gear_and_all_the_orbs() {
    let tally = |small: bool| {
        let mut w = room(Place::Edge, 0);
        let mut gear = 0;
        let mut orbs = 0;
        for _ in 0..400 {
            w.call_horde(0, Some(false));
            w.enemies.truncate(10);
            if !small {
                for e in &mut w.enemies {
                    e.horde = None;
                }
            }
            kill(&mut w);
            for d in w.drops.drain(..) {
                gear += usize::from(matches!(d.prize, Prize::Gear(_)));
                orbs += usize::from(matches!(d.prize, Prize::Craft(_)));
            }
        }
        assert!((180..=300).contains(&orbs), "{orbs}");
        gear as f32
    };
    let ratio = tally(true) / tally(false);
    assert!((0.25..=0.35).contains(&ratio), "{ratio}");
}

#[test]
fn a_leader_always_leaves_an_orb_and_a_rare_piece() {
    for place in Place::WORLDS {
        let mut w = room(place, 0);
        let mut essences = 0;
        let mut themes = [0; 4];
        for _ in 0..300 {
            // Aqui não passam os 90 segundos em que secariam as poças do sapo líder.
            w.venom.puddles.clear();
            w.call_horde(0, Some(true));
            w.enemies.retain(|e| e.leads());
            assert_eq!(w.enemies.len(), 1);
            let level = w.data.foe(&w.enemies[0]).level;
            kill(&mut w);
            assert!(w.drops.iter().any(|d| matches!(d.prize, Prize::Orb)));
            assert!(w.drops.iter().any(|d| matches!(d.prize, Prize::Gear(ref g) if g.rarity >= Rarity::Rare && g.level == level)));
            assert!(w.drops.iter().any(|d| matches!(d.prize, Prize::Craft(OrbKind::Chance | OrbKind::Growth | OrbKind::Measure))));
            for d in w.drops.drain(..) {
                if let Prize::Craft(OrbKind::Essence(f)) = d.prize {
                    themes[f as usize] += 1;
                    essences += 1;
                }
            }
        }
        assert!(themes.iter().all(|&n| n > 0));
        assert!((120..=180).contains(&essences), "{essences}");
    }
}

#[test]
fn small_foes_do_not_burst_nor_bleed_the_ground() {
    for place in [Place::Swamp, Place::Crimson] {
        let mut w = room(place, 0);
        w.call_horde(0, Some(false));
        kill(&mut w);
        assert!(w.blood.thorns.is_empty() && w.blood.pools.is_empty());
    }
}

#[test]
fn small_kills_carry_over_but_the_arena_pauses_both_counts() {
    let mut w = room(Place::Edge, 0);
    w.player.flasks[0].uses = 0;
    for (kills, locked) in [(3, false), (5, true), (1, false)] {
        w.call_horde(0, Some(false));
        w.enemies.truncate(kills);
        w.arena_locked = locked;
        kill(&mut w);
        assert_eq!(w.player.flasks[0].quarters, u8::from(kills == 1));
        if locked {
            advance(&mut w, ticks(HORDE_S));
            assert!(w.enemies.is_empty());
        }
    }
}

#[test]
fn a_small_viper_gives_forty_percent_of_the_venom() {
    let bite = |small: bool| {
        let mut w = room(Place::Swamp, 1);
        w.call_horde(1, Some(false));
        w.enemies.truncate(1);
        w.player.pos = vec2(300., 300.);
        let e = &mut w.enemies[0];
        if !small {
            e.horde = None;
        }
        e.pos = w.player.pos + vec2(35., 0.);
        e.home = e.pos;
        for _ in 0..90 {
            w.step(&NONE);
            if w.player.venom > 0.0 {
                // O medidor já esvaziou um passo no fim da mordida.
                return w.player.venom + 1.0 / ticks(4.) as f32;
            }
        }
        panic!("a víbora não mordeu");
    };
    assert!((bite(true) - 0.4 * bite(false)).abs() < 0.0001);
}

/// Um bando com um na frente, a 90 pixels do jogador, e os outros fora da vista dele.
fn spread_band() -> World {
    let mut w = room(Place::Edge, 0);
    w.call_horde(0, Some(false));
    w.player.pos = vec2(200., 300.);
    for (i, e) in w.enemies.iter_mut().enumerate() {
        let far = if i == 0 { 90. } else { 170. + i as f32 * 5. };
        e.pos = w.player.pos + vec2(far, 0.);
        e.home = e.pos;
    }
    w.step(&NONE);
    w
}

#[test]
fn the_band_keeps_coming_after_the_first_one_falls() {
    let mut w = spread_band();
    // Já perto o bastante para o bando continuar, mas ainda fora da vista de todos.
    w.enemies[1].pos = w.player.pos + vec2(120., 0.);
    w.enemies[0].hp = 0.;
    advance(&mut w, 2);
    assert_eq!(w.enemies.len(), 11);
    assert!(w.enemies.iter().all(|e| e.state == EnemyState::Chase));
}

#[test]
fn a_band_gives_up_when_the_player_runs_and_turns_back_when_called() {
    let mut w = spread_band();
    let near = w.player.pos;
    w.player.pos = near - vec2(150., 0.);
    w.step(&NONE);
    assert!(w.enemies.iter().all(|e| matches!(e.state, EnemyState::Return { .. })));
    w.player.pos = near;
    advance(&mut w, 2);
    assert!(w.enemies.iter().all(|e| e.state == EnemyState::Chase));
}
