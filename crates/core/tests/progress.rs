mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::math::vec2;
use laminas_core::progress::{Stat, xp_for_next};
use laminas_core::world::{Event, World};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

#[test]
fn each_level_costs_more_until_the_fortieth() {
    assert_eq!(
        [1, 2, 3, 9, 19, 39].map(xp_for_next),
        [
            Some(50),
            Some(141),
            Some(260),
            Some(1350),
            Some(4141),
            Some(12178)
        ]
    );
    assert_eq!(xp_for_next(40), None);
}

#[test]
fn a_big_prize_can_raise_two_levels() {
    let mut p = arena(SwordId::VentoRaso).player;
    p.hp = 10.0;
    assert_eq!(p.gain_xp(190), 1);
    assert_eq!(
        (p.level, p.xp, p.points, p.hp, p.max_hp),
        (2, 140, 1, 110.0, 110.0)
    );
    let mut p = arena(SwordId::VentoRaso).player;
    assert_eq!(p.gain_xp(191), 2);
    assert_eq!((p.level, p.xp, p.points, p.max_hp), (3, 0, 2, 120.0));
}

#[test]
fn level_forty_is_the_last() {
    let mut p = arena(SwordId::VentoRaso).player;
    assert_eq!(p.gain_xp(1_000_000), 39);
    assert_eq!((p.level, p.xp), (40, 0));
}

#[test]
fn points_buy_strength_vigor_or_stamina() {
    let mut p = arena(SwordId::VentoRaso).player;
    assert!(!p.spend_point(Stat::Vigor), "sem ponto não compra nada");
    assert_eq!(p.max_hp, 100.0);
    p.points = 3;
    assert!(
        p.spend_point(Stat::Strength) && p.spend_point(Stat::Vigor) && p.spend_point(Stat::Stamina)
    );
    assert_eq!(
        (p.strength, p.max_hp, p.max_stamina, p.points),
        (1, 108.0, 106.0, 0)
    );
}

#[test]
fn level_and_strength_make_hits_stronger() {
    let mut w = arena(SwordId::VentoRaso);
    dummy(&mut w, vec2(16.0, 0.0));
    w.player.level = 6;
    w.player.strength = 5;
    assert_eq!(hits(&tap(&mut w, LIGHT, 30)), [17]);
}

#[test]
fn defeating_an_enemy_gives_experience() {
    let mut w = arena(SwordId::VentoRaso);
    dummy_of(&mut w, EnemyKind::Skeleton, vec2(16.0, 0.0));
    w.enemies[0].hp = 1.0;
    let events = tap(&mut w, LIGHT, 20);
    assert_eq!((w.player.level, w.player.xp), (2, 20));
    assert!(events.contains(&Event::LevelUp(2)));
}

#[test]
fn ronin_grows_with_hits_in_a_row_and_loses_it_when_hurt() {
    let mut w = arena(SwordId::VentoRaso);
    dummy(&mut w, vec2(14.0, 0.0));
    let mut amounts = Vec::new();
    while amounts.len() < 12 {
        amounts.extend(hits(&w.step(&LIGHT)));
        w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
        w.player.pos.x = w.player.pos.x.min(200.0);
    }
    assert!(close(w.player.class_mult(false), 1.40));
    // Leves sem o terceiro golpe do combo: +4% por acerto anterior.
    assert_eq!(
        (amounts[0], amounts[1], amounts[9], amounts[10]),
        (10, 10, 14, 14)
    );
    w.enemies.clear();
    run(&mut w, NONE, 30);
    striking_skeleton(&mut w, 1.0, 1);
    w.step(&NONE);
    assert!(close(w.player.class_mult(false), 1.0));
}

fn knight_with_impacts(n: u8) -> World {
    let mut w = arena_with(ClassId::Knight, SwordId::QuebraMuro);
    w.player.impacts = n;
    w
}

#[test]
fn knight_stores_an_impact_for_each_good_defense() {
    for sword in [SwordId::QuebraMuro, SwordId::Agulha, SwordId::VentoRaso] {
        let mut w = arena_with(ClassId::Knight, sword);
        for expected in [1, 2, 3, 3] {
            w.enemies.clear();
            w.player.stamina = 100.0;
            run(&mut w, NONE, 60);
            striking_skeleton(&mut w, 1.0, 2);
            run(&mut w, GUARD, 3);
            assert_eq!(w.player.impacts, expected, "{sword:?}");
        }
    }
}

#[test]
fn knight_spends_all_impacts_on_the_next_heavy_even_if_it_misses() {
    let w = knight_with_impacts(3);
    assert!(close(w.player.class_mult(true), 2.05) && close(w.player.class_mult(false), 1.0));

    let mut w = knight_with_impacts(3);
    dummy(&mut w, vec2(16.0, 0.0));
    assert_eq!(hits(&tap(&mut w, LIGHT, 40)), [20]);
    assert_eq!(w.player.impacts, 3, "o leve não gasta");
    assert_eq!(hits(&tap(&mut w, HEAVY, 80)), [74]);
    assert_eq!(w.player.impacts, 0);

    let mut w = knight_with_impacts(2);
    tap(&mut w, HEAVY, 80);
    assert_eq!(w.player.impacts, 0);
}

#[test]
fn berserker_hits_harder_as_life_falls() {
    let mut p = arena_with(ClassId::Berserker, SwordId::VentoRaso).player;
    for (part, expected) in [(1.0, 1.0), (0.6, 1.30), (0.2, 1.60), (0.05, 1.60)] {
        p.hp = p.max_hp * part;
        assert!(
            close(p.class_mult(false), expected),
            "{part}: {}",
            p.class_mult(false)
        );
    }
}
