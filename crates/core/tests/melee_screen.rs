//! O que a tela pergunta sobre um golpe das adagas, do bastão e dos punhos: quando cada corte sai,
//! até onde ele chega e quanta força o soco juntou.

mod common;

use common::*;
use laminas_core::combat::Shape;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::input::Input;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, AttackState};
use laminas_core::world::{Event, World};

fn with(sword: SwordId) -> World {
    arena_with(ClassId::Knight, sword)
}

fn attack(w: &World) -> &AttackState {
    match &w.player.action {
        Action::Attack(a) => a,
        other => panic!("sem golpe: {other:?}"),
    }
}

/// Os passos do golpe em que um inimigo à frente leva dano.
fn hit_steps(w: &mut World, first: Input) -> (Vec<u32>, Vec<u32>) {
    dummy(w, vec2(14.0, 0.0));
    w.step(&first);
    let promised = attack(w).strikes();
    let mut seen = Vec::new();
    for _ in 0..90 {
        let events = w.step(&NONE);
        let Action::Attack(a) = &w.player.action else {
            break;
        };
        if events.iter().any(|e| matches!(e, Event::Hit { .. })) {
            seen.push(a.t);
        }
    }
    (promised, seen)
}

#[test]
fn the_two_cuts_of_the_daggers_are_told_apart() {
    let mut w = with(SwordId::DuasIrmas);
    let (promised, seen) = hit_steps(&mut w, LIGHT);
    assert_eq!(promised.len(), 2);
    assert_eq!(promised, seen);
}

#[test]
fn honed_daggers_promise_the_four_cuts_they_deal() {
    let mut w = with(SwordId::DuasIrmas);
    w.player.facing = Dir8::Right;
    w.step(&Input {
        dodge: true,
        mv: vec2(-1.0, 0.0),
        ..NONE
    });
    run(&mut w, NONE, 40);
    w.player.facing = Dir8::Right;
    let (promised, seen) = hit_steps(&mut w, LIGHT);
    assert_eq!(promised.len(), 4);
    assert_eq!(promised, seen);
}

#[test]
fn a_move_tells_how_far_it_reaches_and_a_throw_reaches_nothing_up_close() {
    let mut w = with(SwordId::CaminhoLongo);
    let sword = w.data.sword(SwordId::CaminhoLongo).clone();
    w.step(&LIGHT);
    let Some(Shape::Arc { reach, cos }) = attack(&w).area(&sword) else {
        panic!("a varrida tem arco");
    };
    assert_eq!((reach, cos), (sword.reach, 0.0));

    let mut w = with(SwordId::DuasIrmas);
    let sword = w.data.sword(SwordId::DuasIrmas).clone();
    w.step(&HEAVY);
    assert!(attack(&w).area(&sword).is_none());
}

#[test]
fn the_charged_punch_tells_how_much_it_gathered() {
    let strength = |held: u32| {
        let mut w = with(SwordId::MaosVazias);
        run(&mut w, HEAVY, held);
        w.step(&NONE);
        attack(&w).punch_strength().unwrap()
    };
    assert!(strength(1) < 0.1);
    assert!(strength(18) > 0.3 && strength(18) < 0.7);
    assert_eq!(strength(60), 1.0);
    let mut w = with(SwordId::MaosVazias);
    w.step(&LIGHT);
    assert_eq!(attack(&w).punch_strength(), None);
}
