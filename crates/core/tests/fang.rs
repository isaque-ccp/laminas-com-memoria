//! A Presa: os acertos juntam veneno, e o pesado o faz agir de uma vez.

mod common;

use common::*;
use laminas_core::data::SwordId;
use laminas_core::field::WaveKind;
use laminas_core::math::vec2;
use laminas_core::world::{Echo, Event};

fn echoes(events: &[Event]) -> Vec<i32> {
    let venom = events.iter().filter_map(|e| match e {
        Event::Echo {
            amount,
            echo: Echo::Venom,
            ..
        } => Some(*amount),
        _ => None,
    });
    venom.collect()
}

#[test]
fn light_hits_stack_venom_that_keeps_hurting() {
    let mut w = arena(SwordId::Presa);
    let foe = dummy(&mut w, vec2(15.0, 0.0));
    for n in 1..=6 {
        w.enemies[foe].pos = w.player.pos + vec2(15.0, 0.0);
        tap(&mut w, LIGHT, 16);
        assert_eq!(w.enemies[foe].doses, n.min(5));
    }
    let pulses = echoes(&run(&mut w, NONE, 120));
    assert_eq!(pulses.len(), 4);
    assert!(pulses.iter().all(|p| *p >= 5), "{pulses:?}");
    run(&mut w, NONE, 240);
    assert_eq!(w.enemies[foe].doses, 0, "o veneno passa");
}

#[test]
fn a_heavy_hit_makes_every_dose_act_at_once() {
    let burst = |lights: u32| {
        let mut w = arena(SwordId::Presa);
        let foe = dummy(&mut w, vec2(15.0, 0.0));
        for _ in 0..lights {
            w.enemies[foe].pos = w.player.pos + vec2(15.0, 0.0);
            tap(&mut w, LIGHT, 16);
        }
        w.enemies[foe].pos = w.player.pos + vec2(15.0, 0.0);
        w.player.stamina = 100.0;
        let events = tap(&mut w, HEAVY, 24);
        assert_eq!(w.enemies[foe].doses, 0);
        let doses = events.iter().find_map(|e| match e {
            Event::VenomBurst { doses, .. } => Some(*doses),
            _ => None,
        });
        (doses, echoes(&events).into_iter().max().unwrap_or(0))
    };
    assert_eq!(burst(0), (None, 0));
    let (two, five) = (burst(2), burst(5));
    assert_eq!((two.0, five.0), (Some(2), Some(5)));
    assert!(five.1 > two.1 * 2, "{two:?} {five:?}");
}

#[test]
fn the_living_sword_hunts_and_bites_three_times() {
    let mut w = arena(SwordId::Presa);
    // Fora da linha em que ela sai, para ter de virar.
    let foe = dummy(&mut w, vec2(60.0, 40.0));
    equip_sword_skill(&mut w);
    w.player.charges = 1;
    let mut events = w.step(&SKILL);
    let mut flew = false;
    for _ in 0..200 {
        events.extend(w.step(&NONE));
        flew |= w.waves.iter().any(|v| v.kind == WaveKind::Serpent);
    }
    assert!(flew && w.waves.is_empty());
    assert_eq!(hits(&events).len(), 3);
    assert_eq!(w.enemies[foe].doses, 3);
}
