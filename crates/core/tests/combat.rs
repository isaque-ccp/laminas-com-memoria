use laminas_core::combat::{DamageInput, damage};
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::world::{Event, World};

fn arena() -> World {
    let data = GameData::parse(
        include_str!("common/swords.ron"),
        include_str!("../../../data/classes.ron"),
        include_str!("../../../data/enemies.ron"),
        include_str!("../../../data/boss.ron"),
        include_str!("../../../data/akane.ron"),
        include_str!("../../../data/murasaki.ron"),
        include_str!("../../../data/loot.ron"),
        include_str!("../../../data/skills.ron"),
    )
    .unwrap();
    let mut w = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
    w.player.facing = Dir8::Right;
    w
}

/// Um alvo que não reage, a `offset` do jogador.
fn dummy(w: &mut World, offset: Vec2) -> u32 {
    let id = w.spawn(EnemyKind::Slime, w.player.pos + offset);
    let e = w.enemies.last_mut().unwrap();
    e.hp = 1000.0;
    e.posture = 100_000.0;
    e.state = EnemyState::Recover { left: 100_000 };
    id
}

const NONE: Input = Input {
    mv: Vec2::ZERO,
    light: false,
    heavy: false,
    skills: [false; 3],
    flasks: [false; 2],
    dodge: false,
    guard: false,
    swap: false,
    interact: false,
    interact_held: false,
};
const LIGHT: Input = Input {
    light: true,
    ..NONE
};
const HEAVY: Input = Input {
    heavy: true,
    ..NONE
};
const DODGE_RIGHT: Input = Input {
    mv: vec2(1.0, 0.0),
    dodge: true,
    ..NONE
};

fn run(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    (0..steps).flat_map(|_| w.step(&input)).collect()
}

fn hits(events: &[Event]) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Hit { amount, .. } => Some(*amount),
            _ => None,
        })
        .collect()
}

fn hurts(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::PlayerHurt { .. }))
        .count()
}

#[test]
fn damage_multiplies_every_bonus() {
    let plain = DamageInput {
        base: 10.0,
        mv: 1.0,
        level: 1,
        strength: 0,
        sword_level: 1,
        class_mult: 1.0,
        posture_broken: false,
        crit: false,
        cruel: 0.0,
    };
    assert_eq!(damage(&plain), 10);
    assert_eq!(
        damage(&DamageInput {
            level: 10,
            sword_level: 5,
            ..plain
        }),
        21
    );
    assert_eq!(
        damage(&DamageInput {
            strength: 5,
            ..plain
        }),
        12
    );
    assert_eq!(
        damage(&DamageInput {
            class_mult: 1.4,
            ..plain
        }),
        14
    );
    let all = DamageInput {
        base: 20.0,
        mv: 1.8,
        posture_broken: true,
        crit: true,
        ..plain
    };
    assert_eq!(damage(&all), 108);
}

#[test]
fn one_swing_hits_the_same_target_once() {
    let mut w = arena();
    dummy(&mut w, vec2(18.0, 0.0));
    let mut events = w.step(&LIGHT);
    events.extend(run(&mut w, NONE, 40));
    assert_eq!(hits(&events), [10]);
    assert_eq!(w.enemies[0].hp, 990.0);
}

#[test]
fn a_swing_misses_what_is_behind_or_out_of_reach() {
    for offset in [vec2(-18.0, 0.0), vec2(45.0, 0.0)] {
        let mut w = arena();
        dummy(&mut w, offset);
        let mut events = w.step(&LIGHT);
        events.extend(run(&mut w, NONE, 40));
        assert_eq!(hits(&events), [], "{offset:?}");
    }
}

#[test]
fn mashing_chains_the_combo_and_the_third_hit_is_stronger() {
    let mut w = arena();
    dummy(&mut w, vec2(12.0, 0.0));
    let mut events = Vec::new();
    // Quatro golpes de 18 passos, com o botão apertado a cada 6 passos.
    for step in 0..72 {
        events.extend(w.step(if step % 6 == 0 { &LIGHT } else { &NONE }));
    }
    assert_eq!(hits(&events), [10, 10, 16, 11]);
}

#[test]
fn a_combo_started_at_the_edge_of_the_reach_keeps_connecting() {
    let mut w = arena();
    dummy(&mut w, vec2(27.0, 0.0));
    let mut events = Vec::new();
    for step in 0..54 {
        events.extend(w.step(if step % 6 == 0 { &LIGHT } else { &NONE }));
    }
    assert_eq!(hits(&events), [10, 10, 16]);
}

#[test]
fn a_pause_starts_the_combo_over() {
    let mut w = arena();
    dummy(&mut w, vec2(12.0, 0.0));
    let mut events = Vec::new();
    for _ in 0..3 {
        events.extend(w.step(&LIGHT));
        events.extend(run(&mut w, NONE, 40));
    }
    assert_eq!(hits(&events), [10, 10, 11]);
}

#[test]
fn dodge_cancels_only_the_recovery_of_a_swing() {
    let mut w = arena();
    w.step(&LIGHT);
    w.step(&DODGE_RIGHT);
    assert!(
        matches!(w.player.action, Action::Attack(_)),
        "a preparação não pode ser cancelada"
    );
    assert_eq!(w.player.stamina, 100.0);

    run(&mut w, NONE, 11);
    let events = w.step(&DODGE_RIGHT);
    assert!(matches!(w.player.action, Action::Dodge { .. }));
    assert_eq!(events, [Event::Dodged]);
}

#[test]
fn heavy_costs_25_and_does_not_come_out_without_it() {
    let mut w = arena();
    w.step(&HEAVY);
    assert_eq!(w.player.stamina, 75.0);

    let mut w = arena();
    w.player.stamina = 24.0;
    w.step(&HEAVY);
    assert_eq!(w.player.action, Action::Free);
}

#[test]
fn katana_heavy_is_critical_only_when_released_on_the_glint() {
    // Brilho de 0,5 a 0,65 s: de 30 a 39 passos segurando.
    for (held, amount) in [(1, 18), (29, 18), (30, 36), (39, 36), (40, 18), (200, 18)] {
        let mut w = arena();
        dummy(&mut w, vec2(18.0, 0.0));
        let mut events = run(&mut w, HEAVY, held);
        events.extend(run(&mut w, NONE, 60));
        assert_eq!(hits(&events), [amount], "segurou {held} passos");
    }
}

#[test]
fn three_light_hits_defeat_a_slime() {
    let mut w = arena();
    dummy(&mut w, vec2(18.0, 0.0));
    w.enemies[0].hp = 30.0;
    let mut events = Vec::new();
    for step in 0..54 {
        events.extend(w.step(if step % 6 == 0 { &LIGHT } else { &NONE }));
    }
    assert_eq!(hits(&events), [10, 10, 16]);
    assert!(w.enemies.is_empty());
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::EnemyDefeated { .. }))
            .count(),
        1
    );
}

#[test]
fn mashing_against_an_awake_slime_gets_the_player_hurt() {
    let mut w = arena();
    let pos = w.player.pos + vec2(18.0, 0.0);
    w.spawn(EnemyKind::Slime, pos);
    let mut events = Vec::new();
    for step in 0..60 {
        events.extend(w.step(if step % 6 == 0 { &LIGHT } else { &NONE }));
    }
    assert!(hurts(&events) > 0, "atacar sem parar não pode ser de graça");
}

#[test]
fn a_slime_far_away_waits_and_a_near_one_comes() {
    let mut w = arena();
    w.player.pos = vec2(40.0, 88.0);
    w.spawn(EnemyKind::Slime, vec2(280.0, 88.0));
    run(&mut w, NONE, 60);
    assert_eq!(w.enemies[0].pos, vec2(280.0, 88.0));

    w.player.pos = vec2(200.0, 88.0);
    run(&mut w, NONE, 30);
    assert!(w.enemies[0].pos.x < 275.0);
}

#[test]
fn a_slime_warns_for_24_steps_before_hurting() {
    let mut w = arena();
    let pos = w.player.pos + vec2(30.0, 0.0);
    w.spawn(EnemyKind::Slime, pos);
    let mut warned = 0;
    for _ in 0..300 {
        let events = w.step(&NONE);
        if hurts(&events) > 0 {
            assert!(warned >= 24, "avisou só {warned} passos");
            assert_eq!(w.player.hp, 92.0);
            return;
        }
        if matches!(w.enemies[0].state, EnemyState::Windup { .. }) {
            warned += 1;
        }
    }
    panic!("o slime nunca acertou um jogador parado");
}

#[test]
fn dodging_through_the_slime_avoids_the_damage() {
    let mut w = arena();
    let pos = w.player.pos + vec2(30.0, 0.0);
    w.spawn(EnemyKind::Slime, pos);
    while !matches!(w.enemies[0].state, EnemyState::Strike { .. }) {
        w.step(&NONE);
    }
    let mut events = w.step(&DODGE_RIGHT);
    events.extend(run(&mut w, NONE, 25));
    assert_eq!(hurts(&events), 0);
    assert_eq!(w.player.hp, 100.0);
    assert!(
        w.player.pos.x > w.enemies[0].pos.x,
        "deveria ter passado pelo slime"
    );
}

#[test]
fn two_slimes_landing_together_hurt_once() {
    let mut w = arena();
    let p = w.player.pos;
    w.spawn(EnemyKind::Slime, p + vec2(30.0, 0.0));
    w.spawn(EnemyKind::Slime, p + vec2(-30.0, 0.0));
    let mut events = Vec::new();
    while hurts(&events) == 0 {
        events = w.step(&NONE);
    }
    events.extend(run(&mut w, NONE, 15));
    assert_eq!(hurts(&events), 1);
}

#[test]
fn a_hit_interrupts_the_player_swing() {
    let mut w = arena();
    let pos = w.player.pos + vec2(30.0, 0.0);
    w.spawn(EnemyKind::Slime, pos);
    w.player.facing = Dir8::Left;
    for step in 0..300 {
        let events = w.step(if step % 6 == 0 { &LIGHT } else { &NONE });
        if hurts(&events) > 0 {
            assert!(matches!(w.player.action, Action::Hurt { .. }));
            return;
        }
    }
    panic!("o slime nunca acertou");
}

#[test]
fn dying_stops_the_player_and_is_reported_once() {
    let mut w = arena();
    w.player.hp = 8.0;
    let pos = w.player.pos + vec2(30.0, 0.0);
    w.spawn(EnemyKind::Slime, pos);
    let events = run(&mut w, NONE, 100);
    assert_eq!(events.iter().filter(|e| **e == Event::Died).count(), 1);
    assert_eq!((w.player.hp, &w.player.action), (0.0, &Action::Dead));
    let at = w.player.pos;
    run(&mut w, DODGE_RIGHT, 30);
    assert_eq!(w.player.pos, at);
}

#[test]
fn each_swing_is_announced_once_even_when_it_misses() {
    let mut w = arena();
    w.step(&LIGHT);
    let events = run(&mut w, NONE, 40);
    let swings: Vec<_> = events
        .iter()
        .filter(|e| matches!(e, Event::Swung(_)))
        .collect();
    assert_eq!(swings, [&Event::Swung(Move::Light(1))]);
}
