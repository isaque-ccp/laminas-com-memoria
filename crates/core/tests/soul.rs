//! O que cada espada guarda e gasta durante a luta.

mod common;

use common::*;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::math::vec2;
use laminas_core::player::Action;
use laminas_core::world::{Event, World};

/// Aperta o leve sem parar até acertar `wanted` vezes, com o alvo sempre à frente.
fn combo(w: &mut World, wanted: usize) -> Vec<Event> {
    let mut events = Vec::new();
    while hits(&events).len() < wanted {
        events.extend(w.step(&LIGHT));
        w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
        w.player.pos.x = w.player.pos.x.min(200.0);
    }
    // Larga o golpe que ficou na fila.
    w.player.action = Action::Free;
    events
}

/// Segura o pesado por `held` passos e solta.
fn heavy(w: &mut World, held: u32) -> Vec<Event> {
    let mut events = run(w, HEAVY, held);
    events.extend(run(w, NONE, 70));
    events
}

fn ready(events: &[Event], id: SwordId) -> bool {
    events.contains(&Event::SoulReady(id))
}

#[test]
fn wind_grows_with_hits_and_makes_the_messenger_faster() {
    let mut w = arena(SwordId::VentoRaso);
    dummy(&mut w, vec2(14.0, 0.0));
    let events = combo(&mut w, 7);
    assert_eq!(w.player.soul.wind, 5);
    assert!(ready(&events, SwordId::VentoRaso));
    run(&mut w, NONE, 30);
    w.step(&LIGHT);
    let Action::Attack(a) = &w.player.action else {
        panic!()
    };
    assert_eq!(a.total, 14, "20% mais rápido que os 18 passos de sempre");
    run(&mut w, NONE, 30);
    let before = w.player.pos.x;
    run(&mut w, common::walk_left(), 10);
    assert!((before - w.player.pos.x - 10.0 * 80.0 * 1.3 / 60.0).abs() < 0.1);
}

#[test]
fn wind_dies_after_two_seconds_or_one_hit_taken() {
    let mut w = arena(SwordId::VentoRaso);
    dummy(&mut w, vec2(14.0, 0.0));
    combo(&mut w, 3);
    run(&mut w, NONE, 119);
    assert_eq!(w.player.soul.wind, 3);
    run(&mut w, NONE, 2);
    assert_eq!(w.player.soul.wind, 0);

    combo(&mut w, 3);
    striking_skeleton(&mut w, -1.0, 1);
    run(&mut w, NONE, 3);
    assert_eq!(w.player.soul.wind, 0);
}

#[test]
fn the_masons_heavy_has_three_levels() {
    for (held, amount) in [(1, 36), (29, 36), (30, 52), (59, 52), (60, 72), (200, 72)] {
        let mut w = arena(SwordId::QuebraMuro);
        dummy(&mut w, vec2(18.0, 0.0));
        assert_eq!(hits(&heavy(&mut w, held)), [amount], "segurou {held}");
    }
    let mut w = arena(SwordId::QuebraMuro);
    let events = run(&mut w, HEAVY, 70);
    let levels = events.iter().filter_map(|e| match e {
        Event::Charged(n) => Some(*n),
        _ => None,
    });
    assert_eq!(levels.collect::<Vec<_>>(), [2, 3]);
}

#[test]
fn the_masons_heavy_is_hurt_but_never_interrupted() {
    let mut w = arena(SwordId::QuebraMuro);
    dummy(&mut w, vec2(18.0, 0.0));
    run(&mut w, HEAVY, 20);
    striking_skeleton(&mut w, -1.0, 1);
    let mut events = run(&mut w, HEAVY, 15);
    assert!(matches!(w.player.action, Action::Charge { .. }));
    assert_eq!(w.player.hp, 76.0);
    w.enemies.truncate(1);
    events.extend(run(&mut w, NONE, 70));
    assert_eq!(hits(&events), [52]);
    assert!(events.contains(&Event::Endured { amount: 24 }));

    // Só o pesado resiste: parado, ele cai como todo mundo.
    let mut w = arena(SwordId::QuebraMuro);
    striking_skeleton(&mut w, -1.0, 1);
    assert_eq!(hurts(&run(&mut w, NONE, 3)), 1);
}

#[test]
fn a_deadly_hit_ends_the_masons_charge() {
    let mut w = arena(SwordId::QuebraMuro);
    w.player.hp = 5.0;
    run(&mut w, HEAVY, 20);
    striking_skeleton(&mut w, -1.0, 1);
    let events = run(&mut w, HEAVY, 5);
    assert_eq!(w.player.action, Action::Dead);
    assert!(events.contains(&Event::Died));
}

#[test]
fn every_thrust_leaves_a_stitch_and_the_heavy_bursts_them_all() {
    let mut w = arena(SwordId::Agulha);
    dummy(&mut w, vec2(14.0, 0.0));
    combo(&mut w, 4);
    assert_eq!(w.enemies[0].stitches, 4);
    let far = dummy(&mut w, vec2(-60.0, 0.0));
    w.enemies[far].stitches = 2;
    w.enemies[far].stitch_left = 100;
    let events = heavy(&mut w, 1);
    // 0,35 por ponto sobre a base 8, mais o próprio pesado.
    let amounts = hits(&events);
    assert_eq!(amounts.len(), 3, "{amounts:?}");
    assert!(events.contains(&Event::Burst {
        pos: w_burst(&events),
        stitches: 4
    }));
    assert!(w.enemies.iter().all(|e| e.stitches == 0));
}

fn w_burst(events: &[Event]) -> laminas_core::math::Vec2 {
    events
        .iter()
        .find_map(|e| match e {
            Event::Burst { pos, stitches: 4 } => Some(*pos),
            _ => None,
        })
        .unwrap()
}

#[test]
fn stitches_stop_at_six_and_fall_after_six_seconds() {
    let mut w = arena(SwordId::Agulha);
    dummy(&mut w, vec2(14.0, 0.0));
    combo(&mut w, 8);
    assert_eq!(w.enemies[0].stitches, 6);
    run(&mut w, NONE, 361);
    assert_eq!(w.enemies[0].stitches, 0);
}

#[test]
fn three_combos_fill_the_moon_and_the_heavy_cuts_all_around() {
    let mut w = arena(SwordId::LuaPartida);
    dummy(&mut w, vec2(14.0, 0.0));
    combo(&mut w, 6);
    assert_eq!(w.player.soul.moon, 2);
    let events = combo(&mut w, 3);
    assert_eq!(w.player.soul.moon, 3);
    assert!(ready(&events, SwordId::LuaPartida));
    run(&mut w, NONE, 30);
    dummy(&mut w, vec2(-30.0, 0.0));
    dummy(&mut w, vec2(0.0, 30.0));
    let events = heavy(&mut w, 1);
    assert_eq!(hits(&events).len(), 3);
    assert!(
        events
            .iter()
            .all(|e| !matches!(e, Event::Hit { crit: false, .. }))
    );
    assert_eq!(w.player.soul.moon, 0);
}

#[test]
fn two_enemies_in_one_third_hit_advance_the_moon_once() {
    let mut w = arena(SwordId::LuaPartida);
    dummy(&mut w, vec2(14.0, 0.0));
    dummy(&mut w, vec2(14.0, 4.0));
    for step in 0..70 {
        w.step(if step % 6 == 0 { &LIGHT } else { &NONE });
    }
    assert_eq!(w.player.soul.moon, 1);
}

#[test]
fn parries_grow_roses_and_the_next_hit_bleeds() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    for _ in 0..4 {
        striking_skeleton(&mut w, 1.0, 2);
        run(&mut w, GUARD, 4);
        w.enemies.clear();
        run(&mut w, NONE, 40);
    }
    assert_eq!(w.player.soul.roses, 3);
    dummy(&mut w, vec2(16.0, 0.0));
    let events = tap(&mut w, LIGHT, 300);
    assert_eq!(w.player.soul.roses, 0);
    let drops = events.iter().filter(|e| matches!(e, Event::Echo { .. }));
    assert_eq!(drops.count(), 12, "quatro pulsos por rosa");
    assert!(100_000.0 - w.enemies[0].hp > 8.0 + 11.0 * 3.0);
}

#[test]
fn a_swing_in_the_air_keeps_the_roses() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    w.player.soul.roses = 2;
    tap(&mut w, LIGHT, 30);
    assert_eq!(w.player.soul.roses, 2);
}

#[test]
fn bleeding_to_death_still_teaches_the_sword() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    w.player.soul.roses = 1;
    dummy_of(&mut w, EnemyKind::Wolf, vec2(16.0, 0.0));
    w.enemies[0].hp = 10.0;
    let events = tap(&mut w, LIGHT, 60);
    assert!(w.enemies.is_empty());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyDefeated { .. }))
    );
    assert_eq!(w.player.memory(SwordId::EspinhoDaRainha).xp, 22);
}

#[test]
fn the_oath_returns_what_the_block_held() {
    let mut w = arena(SwordId::Juramento);
    striking_skeleton(&mut w, 1.0, 2);
    run(&mut w, GUARD, 4);
    assert_eq!(w.player.soul.oath, 24.0);
    w.enemies.clear();
    run(&mut w, NONE, 5);
    dummy(&mut w, vec2(18.0, 0.0));
    // 20 × (1,8 + 24/25)
    assert_eq!(hits(&heavy(&mut w, 1)), [55]);
    assert_eq!(w.player.soul.oath, 0.0);
    run(&mut w, NONE, 60);
    w.enemies[0].pos = w.player.pos + vec2(18.0, 0.0);
    assert_eq!(hits(&heavy(&mut w, 1)).len(), 1);
}

#[test]
fn the_oath_holds_at_most_60() {
    let mut w = arena(SwordId::Juramento);
    let mut events = Vec::new();
    for _ in 0..4 {
        striking_skeleton(&mut w, 1.0, 2);
        events.extend(run(&mut w, GUARD, 4));
        w.enemies.clear();
    }
    assert_eq!(w.player.soul.oath, 60.0);
    let times = events
        .iter()
        .filter(|e| **e == Event::SoulReady(SwordId::Juramento));
    assert_eq!(times.count(), 1, "avisa só quando enche");
}

#[test]
fn each_sword_keeps_its_own_and_lends_to_none() {
    let mut w = arena(SwordId::LuaPartida);
    w.player.equipped[1] = Some(SwordId::VentoRaso);
    w.player.soul.moon = 3;
    w.step(&SWAP);
    dummy(&mut w, vec2(16.0, 0.0));
    dummy(&mut w, vec2(-16.0, 0.0));
    assert_eq!(hits(&heavy(&mut w, 1)), [18], "a lua não ajuda a outra");
    assert_eq!(w.player.soul.moon, 3);
}

#[test]
fn falling_empties_everything() {
    let mut w = game(laminas_core::data::ClassId::Ronin, 1);
    w.player.soul.moon = 3;
    w.player.soul.roses = 3;
    w.player.soul.oath = 60.0;
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, NONE, 130);
    assert_eq!(w.player.soul, Default::default());
}

#[test]
fn a_stunned_enemy_stays_stunned_while_it_bleeds() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    w.player.soul.roses = 1;
    dummy(&mut w, vec2(16.0, 0.0));
    w.enemies[0].state = EnemyState::Stunned { left: 60 };
    tap(&mut w, LIGHT, 40);
    assert!(matches!(w.enemies[0].state, EnemyState::Stunned { .. }));
}
