//! Os dois inimigos do pântano: a Víbora da água rasa e o Sapo de Esporos.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::map::Marker;
use laminas_core::math::{Vec2, vec2};
use laminas_core::world::{Event, World};

/// Uma Víbora sozinha no pântano, e onde ela se esconde.
fn lurking() -> (World, Vec2) {
    let mut w = inside(Place::Swamp, ClassId::Ronin, 1);
    let hole = w.map.first(Marker::Spawn(EnemyKind::Viper)).unwrap();
    w.enemies.retain(|e| e.pos == hole);
    assert_eq!(w.enemies.len(), 1);
    w.player.pos = hole + vec2(-80.0, 0.0);
    w.step(&NONE);
    (w, hole)
}

fn sick(w: &World) -> bool {
    w.player.venom > 0.0
}

#[test]
fn every_viper_of_the_swamp_starts_hidden_in_shallow_water() {
    let w = inside(Place::Swamp, ClassId::Ronin, 1);
    let dens = w.map.find(Marker::Spawn(EnemyKind::Viper));
    assert!(dens.len() >= 5);
    assert!(dens.iter().all(|at| w.map.shallow_at(*at)));
    assert!(!w.map.find(Marker::Spawn(EnemyKind::Toad)).is_empty());
    // Há uma lótus por perto de cada água com víbora.
    let lotus = w.map.find(Marker::Lotus);
    for den in dens {
        assert!(lotus.iter().any(|at| (*at - den).length() < 100.0));
    }
}

#[test]
fn shallow_water_can_be_walked_and_fills_the_venom() {
    let (mut w, hole) = lurking();
    w.enemies.clear();
    w.player.pos = hole;
    assert!(!w.map.solid_at(hole));
    run(&mut w, NONE, 30);
    assert!(sick(&w) && !w.player.sick);
    run(&mut w, NONE, 150);
    assert!(w.player.sick);
}

#[test]
fn the_viper_waits_unseen_and_strikes_who_comes_near() {
    let (mut w, hole) = lurking();
    run(&mut w, NONE, 120);
    let viper = &w.enemies[0];
    assert!(viper.submerged && viper.airborne(), "nada a alcança");
    assert_eq!((viper.state, viper.pos), (EnemyState::Idle, hole));

    w.player.pos = hole + vec2(-40.0, 0.0);
    let events = w.step(&NONE);
    assert!(events.contains(&Event::Surfaced { pos: hole }));
    assert!(!w.enemies[0].submerged);
    assert!(matches!(w.enemies[0].state, EnemyState::Windup { .. }));
    let venom = w.player.venom;
    let events = run(&mut w, NONE, 60);
    assert_eq!(hurts(&events), 1);
    assert!(w.player.venom > venom, "a mordida envenena");
}

#[test]
fn the_viper_hides_again_when_the_player_leaves() {
    let (mut w, hole) = lurking();
    w.player.pos = hole + vec2(-40.0, 0.0);
    run(&mut w, NONE, 5);
    assert!(!w.enemies[0].submerged);
    w.player.pos = w.map.first(Marker::Exit(Place::Village)).unwrap() + vec2(0.0, 40.0);
    for _ in 0..900 {
        w.player.hp = w.player.max_hp;
        w.step(&NONE);
    }
    assert!(w.enemies[0].submerged);
    assert_eq!(w.enemies[0].pos, hole);
}

#[test]
fn on_dry_land_the_viper_has_nowhere_to_hide() {
    let mut w = arena(SwordId::VentoRaso);
    w.spawn(EnemyKind::Viper, w.player.pos + vec2(110.0, 0.0));
    w.step(&NONE);
    assert!(!w.enemies[0].submerged);
    assert_eq!(w.enemies[0].state, EnemyState::Chase);
}

/// Um Sapo que está para estourar, a `x` pixels do jogador.
fn swollen(x: f32) -> World {
    let mut w = arena(SwordId::VentoRaso);
    w.spawn(EnemyKind::Toad, w.player.pos + vec2(x, 0.0));
    let def = w.data.enemy(EnemyKind::Toad).clone();
    w.enemies[0].show_trick(&def);
    w
}

#[test]
fn the_toad_swells_and_bursts_around_itself() {
    let mut w = swollen(30.0);
    let events = run(&mut w, NONE, 70);
    assert_eq!(hurts(&events), 1);
    let spores = |e: &Event| matches!(e, Event::Spores { .. });
    assert_eq!(events.iter().filter(|e| spores(e)).count(), 1);
    assert!(sick(&w));
    assert!(w.green_at(w.enemies[0].pos), "fica uma poça");

    let mut w = swollen(60.0);
    let events = run(&mut w, NONE, 66);
    assert_eq!(hurts(&events), 0, "longe não pega");
    assert!(!sick(&w));
}

#[test]
fn a_fallen_toad_bursts_once_more_after_a_warning() {
    let fallen = |x: f32| {
        let mut w = arena(SwordId::VentoRaso);
        w.spawn(EnemyKind::Toad, w.player.pos + vec2(x, 0.0));
        w.enemies[0].hp = 0.0;
        w.step(&NONE);
        assert!(w.enemies.is_empty());
        assert_eq!(w.blood.thorns.len(), 1);
        w
    };
    let mut w = fallen(20.0);
    assert_eq!(hurts(&run(&mut w, NONE, 40)), 0, "o aviso ainda não fere");
    assert_eq!(hurts(&run(&mut w, NONE, 30)), 1);
    assert!(sick(&w));
    let mut w = fallen(20.0);
    assert_eq!(hurts(&run(&mut w, walk_left(), 80)), 0, "dá tempo de sair");
}

/// Uma luta no nível 22 com a Última Gota. Devolve quanto da vida se perdeu e os segundos.
fn duel(class: ClassId, kind: EnemyKind, seed: u64, attentive: bool) -> (f32, f32) {
    let mut w = World::arena(data(), class, SwordId::UltimaGota, seed);
    while w.player.level < 22 {
        w.player.gain_xp(100);
        w.player.points = 0;
    }
    w.player.hp = w.player.max_hp;
    let turn = seed as f32 * 0.8;
    w.spawn(kind, w.player.pos + vec2(turn.cos(), turn.sin()) * 70.0);
    let mut lost = 0.0;
    for step in 0..60 * 60 {
        let to = w.enemies.first().map(|e| e.pos - w.player.pos);
        let state = w.enemies.first().map(|e| e.state);
        let hit = Input {
            mv: to.unwrap_or(Vec2::ZERO).normalized(),
            light: to.is_some_and(|t| t.length() < 26.0) && step % 2 == 0,
            ..NONE
        };
        let input = match (state, to) {
            (None, _) if w.blood.thorns.is_empty() => {
                return (lost / w.player.max_hp, step as f32 / 60.0);
            }
            (Some(EnemyState::Windup { left }), Some(to)) if attentive => Input {
                mv: vec2(to.y, -to.x).normalized() - to.normalized() * 0.6,
                dodge: left <= 2,
                ..NONE
            },
            _ if attentive => leave_circles(&w).unwrap_or(hit),
            _ => hit,
        };
        let before = w.player.hp;
        w.step(&input);
        lost += (before - w.player.hp).max(0.0);
        w.player.hp = w.player.max_hp;
    }
    (f32::INFINITY, 60.0)
}

#[test]
fn both_punish_mashing_and_reward_reading_the_warnings() {
    for class in ClassId::ALL {
        for kind in [EnemyKind::Viper, EnemyKind::Toad, EnemyKind::Scaled] {
            let mean = |attentive| {
                let all: Vec<_> = (0..20).map(|n| duel(class, kind, n, attentive)).collect();
                let of = |part: fn(&(f32, f32)) -> f32| all.iter().map(part).sum::<f32>() / 20.0;
                (of(|d| d.0), of(|d| d.1))
            };
            let (careful, careless) = (mean(true), mean(false));
            println!("{class:?} contra {kind:?}: atento {careful:.2?}, só ataque {careless:.2?}");
            assert!(careful.0 < 0.15, "{careful:?}");
            assert!((0.15..0.9).contains(&careless.0), "{careless:?}");
        }
    }
}
