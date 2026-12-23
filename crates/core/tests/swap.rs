mod common;

use common::*;
use laminas_core::data::{EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::EnemyState;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::world::{Event, World};

fn pair(first: SwordId, second: SwordId) -> World {
    let mut w = arena(first);
    w.player.equipped[1] = Some(second);
    w
}

/// Ataca até acertar e devolve os eventos do passo do acerto.
fn until_hit(w: &mut World) {
    w.step(&LIGHT);
    while hits(&w.step(&NONE)).is_empty() {}
}

fn transitioned(events: &[Event]) -> bool {
    events.iter().any(|e| matches!(e, Event::Transition { .. }))
}

#[test]
fn a_single_sword_has_nothing_to_swap() {
    let mut w = arena(SwordId::VentoRaso);
    w.step(&SWAP);
    assert_eq!(w.player.sword(), Some(SwordId::VentoRaso));
}

#[test]
fn swapping_is_free_except_at_the_start_of_a_swing() {
    let mut w = pair(SwordId::VentoRaso, SwordId::Agulha);
    let events = w.step(&SWAP);
    assert_eq!(w.player.sword(), Some(SwordId::Agulha));
    assert!(!transitioned(&events), "sem acerto antes, só troca");

    let mut w = pair(SwordId::VentoRaso, SwordId::Agulha);
    w.step(&LIGHT);
    w.step(&SWAP);
    assert_eq!(w.player.sword(), Some(SwordId::VentoRaso));
}

#[test]
fn a_transition_needs_a_hit_in_the_last_21_steps() {
    for (wait, expected) in [(1, true), (21, true), (22, false)] {
        let mut w = pair(SwordId::VentoRaso, SwordId::QuebraMuro);
        dummy(&mut w, vec2(16.0, 0.0));
        until_hit(&mut w);
        run(&mut w, NONE, wait - 1);
        let events = w.step(&SWAP);
        assert_eq!(transitioned(&events), expected, "{wait} passos depois");
        assert_eq!(w.player.sword(), Some(SwordId::QuebraMuro));
    }
}

#[test]
fn transitions_recharge_in_90_steps() {
    let mut w = pair(SwordId::VentoRaso, SwordId::Agulha);
    dummy(&mut w, vec2(16.0, 0.0));
    until_hit(&mut w);
    assert!(transitioned(&w.step(&SWAP)));
    let mut waited = 0;
    loop {
        waited += 1;
        // Mantém um acerto recente para só a recarga contar.
        w.player.since_hit = 0;
        w.player.action = Action::Free;
        if transitioned(&w.step(&SWAP)) {
            break;
        }
    }
    assert_eq!(waited, 90);
}

#[test]
fn the_katana_transition_is_always_critical() {
    let mut w = pair(SwordId::Agulha, SwordId::VentoRaso);
    dummy(&mut w, vec2(16.0, 0.0));
    until_hit(&mut w);
    let events = tap(&mut w, SWAP, 30);
    assert!(
        events.iter().any(|e| matches!(
            e,
            Event::Hit {
                crit: true,
                amount: 25,
                ..
            }
        )),
        "{events:?}"
    );
}

#[test]
fn the_greatsword_transition_breaks_common_enemies_and_wears_the_boss() {
    let mut w = pair(SwordId::Agulha, SwordId::QuebraMuro);
    dummy_of(&mut w, EnemyKind::Skeleton, vec2(16.0, 0.0));
    until_hit(&mut w);
    tap(&mut w, SWAP, 20);
    assert!(matches!(w.enemies[0].state, EnemyState::Stunned { .. }));

    let mut w = pair(SwordId::Agulha, SwordId::QuebraMuro);
    dummy_of(&mut w, EnemyKind::Bragar, vec2(16.0, 0.0));
    until_hit(&mut w);
    w.enemies[0].posture = 250.0;
    tap(&mut w, SWAP, 20);
    assert_eq!(w.enemies[0].posture, 142.0);
}

#[test]
fn the_rapier_transition_closes_in_without_crossing_walls() {
    let mut w = pair(SwordId::VentoRaso, SwordId::Agulha);
    let i = dummy(&mut w, vec2(16.0, 0.0));
    until_hit(&mut w);
    w.enemies[i].pos = w.player.pos + vec2(0.0, 60.0);
    let events = tap(&mut w, SWAP, 30);
    assert!((w.enemies[i].pos - w.player.pos).length() < 30.0);
    assert_eq!(hits(&events).len(), 1);

    // Com uma parede no meio, para nela.
    let mut w = pair(SwordId::VentoRaso, SwordId::Agulha);
    let i = dummy(&mut w, vec2(16.0, 0.0));
    w.player.pos = vec2(30.0, 88.0);
    w.enemies[i].pos = vec2(46.0, 88.0);
    until_hit(&mut w);
    w.enemies[i].pos = vec2(-30.0, 88.0);
    tap(&mut w, SWAP, 30);
    assert!(w.player.pos.x >= 21.0 - 0.01, "{:?}", w.player.pos);
}

#[test]
fn six_hits_fill_a_charge_up_to_three() {
    let mut w = arena(SwordId::VentoRaso);
    let mut landed = 0;
    dummy(&mut w, vec2(14.0, 0.0));
    while landed < 30 {
        let step = w.step(&LIGHT);
        landed += hits(&step).len();
        w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
        w.player.pos.x = w.player.pos.x.min(200.0);
        assert_eq!(
            usize::from(w.player.charges),
            (landed / 6).min(3),
            "{landed} acertos"
        );
    }
}

#[test]
fn the_incoming_sword_strikes_where_the_player_looks() {
    let mut w = pair(SwordId::VentoRaso, SwordId::QuebraMuro);
    dummy(&mut w, vec2(16.0, 0.0));
    until_hit(&mut w);
    w.step(&SWAP);
    let Action::Attack(a) = &w.player.action else {
        panic!("{:?}", w.player.action)
    };
    assert_eq!((a.mv, a.kind), (Move::Transition, SwordKind::Greatsword));
    assert_eq!(w.player.facing, Dir8::Right);
}
