mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::math::vec2;
use laminas_core::player::Action;
use laminas_core::world::Event;

#[test]
fn greatsword_blocks_most_of_the_damage_for_15_stamina() {
    let mut w = arena(SwordId::QuebraMuro);
    striking_skeleton(&mut w, 1.0, 2);
    let events = run(&mut w, GUARD, 10);
    assert!((w.player.hp - 95.2).abs() < 0.01, "vida {}", w.player.hp);
    assert_eq!(w.player.stamina, 85.0, "o mesmo golpe não cobra duas vezes");
    assert!(matches!(w.player.action, Action::Guard { .. }));
    assert!(events.contains(&Event::Blocked) && hurts(&events) == 0);
}

#[test]
fn a_block_without_stamina_breaks() {
    let mut w = arena(SwordId::QuebraMuro);
    w.player.stamina = 10.0;
    striking_skeleton(&mut w, 1.0, 2);
    let events = run(&mut w, GUARD, 4);
    assert_eq!(w.player.hp, 76.0);
    assert_eq!(hurts(&events), 1);
}

#[test]
fn rapier_parries_only_in_the_first_12_steps() {
    for (delay, parries) in [(1, true), (12, true), (13, false)] {
        let mut w = arena(SwordId::Agulha);
        striking_skeleton(&mut w, 1.0, delay);
        let events = run(&mut w, GUARD, delay + 1);
        assert_eq!(
            hurts(&events),
            usize::from(!parries),
            "golpe no passo {delay}"
        );
        assert_eq!(events.contains(&Event::Parried), parries);
        assert_eq!(w.enemies[0].posture, if parries { 40.0 } else { 80.0 });
    }
}

#[test]
fn the_queens_thorn_parries_for_longer() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    striking_skeleton(&mut w, 1.0, 18);
    assert!(run(&mut w, GUARD, 19).contains(&Event::Parried));
}

#[test]
fn katana_counters_only_in_the_first_18_steps() {
    for (delay, counters) in [(1, true), (18, true), (19, false)] {
        let mut w = arena(SwordId::VentoRaso);
        striking_skeleton(&mut w, 1.0, delay);
        let events = run(&mut w, GUARD, delay + 1);
        assert_eq!(
            hurts(&events),
            usize::from(!counters),
            "golpe no passo {delay}"
        );
        assert_eq!(hits(&events), if counters { vec![15] } else { vec![] });
    }
}

#[test]
fn holding_the_button_does_not_repeat_a_parry() {
    let mut w = arena(SwordId::Agulha);
    run(&mut w, GUARD, 60);
    assert_eq!(w.player.action, Action::Free);
}

#[test]
fn no_guard_works_from_behind() {
    for sword in [SwordId::VentoRaso, SwordId::QuebraMuro, SwordId::Agulha] {
        let mut w = arena(sword);
        striking_skeleton(&mut w, -1.0, 2);
        let events = run(&mut w, GUARD, 4);
        assert_eq!(hurts(&events), 1, "{sword:?}");
        assert_eq!(w.player.hp, 76.0);
    }
}

#[test]
fn light_and_heavy_hits_wear_down_posture() {
    for (sword, light) in [
        (SwordId::VentoRaso, 8.0),
        (SwordId::QuebraMuro, 20.0),
        (SwordId::Agulha, 6.0),
    ] {
        let mut w = arena(sword);
        dummy(&mut w, vec2(18.0, 0.0));
        tap(&mut w, LIGHT, 60);
        assert_eq!(w.enemies[0].posture, 100_000.0 - light, "{sword:?}");
        tap(&mut w, HEAVY, 80);
        assert_eq!(w.enemies[0].posture, 100_000.0 - 3.0 * light, "{sword:?}");
    }
}

#[test]
fn a_broken_posture_stuns_for_90_steps_and_hurts_more() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    dummy_of(&mut w, EnemyKind::Skeleton, vec2(16.0, 0.0));
    w.enemies[0].posture = 80.0;
    let mut events = Vec::new();
    while !matches!(w.enemies[0].state, EnemyState::Stunned { .. }) {
        events = w.step(&LIGHT);
    }
    assert_eq!(hits(&events), [10], "o golpe que quebra ainda é normal");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PostureBroken { .. }))
    );
    let mut stunned = 0;
    let mut second = Vec::new();
    while matches!(w.enemies[0].state, EnemyState::Stunned { .. }) {
        second.extend(w.step(if stunned == 15 { &LIGHT } else { &NONE }));
        stunned += 1;
    }
    assert_eq!(stunned, 90);
    assert_eq!(hits(&second)[0], 15);
    assert_eq!(
        w.enemies[0].posture, 80.0,
        "volta inteira depois do atordoamento"
    );
}

#[test]
fn posture_returns_after_180_steps_without_hits() {
    let mut w = arena(SwordId::VentoRaso);
    dummy_of(&mut w, EnemyKind::Skeleton, vec2(16.0, 0.0));
    w.enemies[0].posture = 80.0;
    w.step(&LIGHT);
    while w.enemies[0].posture == 80.0 {
        w.step(&NONE);
    }
    run(&mut w, NONE, 179);
    assert_eq!(w.enemies[0].posture, 72.0);
    w.step(&NONE);
    assert_eq!(w.enemies[0].posture, 80.0);
}

#[test]
fn a_katana_sweeps_and_a_rapier_pierces_one_line() {
    for (sword, expected) in [
        (SwordId::VentoRaso, 2),
        (SwordId::QuebraMuro, 2),
        (SwordId::Agulha, 1),
    ] {
        let mut w = arena(sword);
        dummy(&mut w, vec2(20.0, 0.0));
        dummy(&mut w, vec2(16.0, 16.0));
        let events = tap(&mut w, LIGHT, 60);
        assert_eq!(hits(&events).len(), expected, "{sword:?}");
    }
}

#[test]
fn a_rapier_reaches_farther_than_a_katana() {
    for (sword, expected) in [(SwordId::VentoRaso, 0), (SwordId::Agulha, 1)] {
        let mut w = arena(sword);
        dummy(&mut w, vec2(38.0, 0.0));
        assert_eq!(hits(&tap(&mut w, LIGHT, 40)).len(), expected, "{sword:?}");
    }
}

#[test]
fn the_rapier_heavy_crosses_the_space_and_what_is_in_it() {
    let mut w = arena(SwordId::Agulha);
    dummy(&mut w, vec2(36.0, 0.0));
    let start = w.player.pos;
    let events = tap(&mut w, HEAVY, 40);
    assert_eq!(hits(&events), [14]);
    let moved = w.player.pos.x - start.x;
    assert!((50.0..70.0).contains(&moved), "andou {moved}");
}
