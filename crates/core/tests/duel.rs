//! Esquiva perfeita, golpes finais e pesados no meio do combo.

mod common;

use common::*;
use laminas_core::gear::AffixKind;
use laminas_core::branch::Branch;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::soul::{FULL_MOON, MAX_ROSES, MAX_WIND};
use laminas_core::world::{Event, World};

const DODGE_UP: laminas_core::input::Input = laminas_core::input::Input {
    mv: vec2(0.0, -1.0),
    dodge: true,
    ..NONE
};

fn perfect(events: &[Event]) -> usize {
    let is = |e: &&Event| matches!(e, Event::PerfectDodge { .. });
    events.iter().filter(is).count()
}

fn swings(events: &[Event]) -> Vec<Move> {
    let of = |e: &Event| match e {
        Event::Swung(mv) => Some(*mv),
        _ => None,
    };
    events.iter().filter_map(of).collect()
}

/// Um alvo com a postura quebrada.
fn broken(w: &mut World, kind: EnemyKind, x: f32) -> usize {
    let n = dummy_of(w, kind, vec2(x, 0.0));
    w.enemies[n].state = EnemyState::Stunned { left: 60 };
    n
}

/// Uma esquiva perfeita de um esqueleto, que sai de cena.
fn after_perfect_dodge(sword: SwordId) -> World {
    let mut w = arena(sword);
    striking_skeleton(&mut w, 1.0, 3);
    let events = tap(&mut w, DODGE_UP, 25);
    assert_eq!(perfect(&events), 1);
    w.enemies.clear();
    w.player.facing = Dir8::Right;
    w
}

#[test]
fn escaping_at_the_last_instant_slows_time_and_returns_the_breath() {
    let mut w = arena(SwordId::VentoRaso);
    striking_skeleton(&mut w, 1.0, 3);
    let events = tap(&mut w, DODGE_UP, 8);
    assert_eq!((perfect(&events), hurts(&events)), (1, 0));
    assert_eq!(w.player.stamina, w.player.max_stamina);
    assert!(w.slow > 0 && w.player.focus > 0);
    // O golpe esquivado não volta a acertar, mesmo com o corte ainda lento.
    assert_eq!(hurts(&run(&mut w, NONE, 40)), 0);
}

#[test]
fn an_early_dodge_or_one_with_nobody_near_is_only_a_dodge() {
    let mut w = arena(SwordId::VentoRaso);
    assert_eq!(perfect(&tap(&mut w, DODGE_UP, 30)), 0);
    assert!(w.player.stamina < w.player.max_stamina);
    let mut w = arena(SwordId::VentoRaso);
    striking_skeleton(&mut w, 1.0, 30);
    assert_eq!(perfect(&tap(&mut w, DODGE_UP, 28)), 0);
}

#[test]
fn two_blows_at_once_give_one_reward() {
    let mut w = arena(SwordId::VentoRaso);
    striking_skeleton(&mut w, 1.0, 3);
    striking_skeleton(&mut w, -1.0, 5);
    assert_eq!(perfect(&tap(&mut w, DODGE_UP, 20)), 1);
}

#[test]
fn enemies_move_at_a_third_of_the_speed_in_slow_time() {
    let left = |slow: u32| {
        let mut w = arena(SwordId::VentoRaso);
        let n = dummy(&mut w, vec2(60.0, 0.0));
        w.slow = slow;
        run(&mut w, NONE, 30);
        let EnemyState::Recover { left } = w.enemies[n].state else {
            panic!()
        };
        100_000 - left
    };
    assert_eq!(left(0), 30);
    assert_eq!(left(54), 10);
}

#[test]
fn the_next_hit_after_a_perfect_dodge_is_stronger_and_a_miss_keeps_it() {
    let plain = {
        let mut w = arena(SwordId::VentoRaso);
        dummy(&mut w, vec2(15.0, 0.0));
        hits(&tap(&mut w, LIGHT, 20))[0]
    };
    let mut w = after_perfect_dodge(SwordId::VentoRaso);
    tap(&mut w, LIGHT, 20);
    assert!(w.player.focus > 0, "errar não gasta");
    dummy(&mut w, vec2(15.0, 0.0));
    let first = hits(&tap(&mut w, LIGHT, 20))[0];
    let second = hits(&tap(&mut w, LIGHT, 20))[0];
    assert_eq!(first, (plain as f32 * 1.5).round() as i32);
    assert_eq!(w.player.focus, 0);
    assert!(second < first);
}

#[test]
fn heavy_near_a_broken_enemy_is_a_finisher_with_every_sword() {
    for sword in SwordId::ALL {
        let mut w = arena(sword);
        w.player.stamina = 0.0;
        let n = broken(&mut w, EnemyKind::Skeleton, 34.0);
        // Longe da onda da Quebra-Muro, que pega quem está em volta do alvo.
        let other = dummy(&mut w, vec2(-22.0, 0.0));
        let events = tap(&mut w, HEAVY, 40);
        assert_eq!(swings(&events), [Move::Finisher], "{sword:?}");
        assert_eq!(hits(&events).len(), 1, "{sword:?} acerta só o alvo");
        assert!(!w.enemies[n].stunned(), "{sword:?}");
        assert_eq!(w.enemies[other].hp, 100_000.0);
    }
}

#[test]
fn a_finisher_needs_a_broken_enemy_close_by() {
    let mut w = arena(SwordId::Agulha);
    broken(&mut w, EnemyKind::Skeleton, 60.0);
    assert_eq!(swings(&tap(&mut w, HEAVY, 40)), [Move::Heavy]);
    let mut w = arena(SwordId::Agulha);
    dummy(&mut w, vec2(20.0, 0.0));
    assert_eq!(swings(&tap(&mut w, HEAVY, 40)), [Move::Heavy]);
}

#[test]
fn the_target_waits_and_nothing_hurts_during_the_finisher() {
    let mut w = arena(SwordId::Juramento);
    let n = broken(&mut w, EnemyKind::Skeleton, 30.0);
    w.enemies[n].state = EnemyState::Stunned { left: 1 };
    w.step(&HEAVY);
    striking_skeleton(&mut w, -1.0, 4);
    let events = run(&mut w, NONE, 18);
    assert_eq!((hits(&events).len(), hurts(&events)), (1, 0));
}

#[test]
fn each_finisher_leaves_its_own_mark() {
    let finish = |sword| {
        let mut w = arena(sword);
        w.player.hp = 50.0;
        broken(&mut w, EnemyKind::Skeleton, 24.0);
        dummy(&mut w, vec2(24.0, 30.0));
        let start = w.player.pos.x;
        let events = tap(&mut w, HEAVY, 32);
        (w, events, start)
    };
    let (w, _, start) = finish(SwordId::VentoRaso);
    assert_eq!(w.player.soul.wind, MAX_WIND);
    assert!(w.player.pos.x > start + 40.0, "atravessa");
    let (_, events, _) = finish(SwordId::QuebraMuro);
    assert_eq!(hits(&events).len(), 2, "a onda pega o outro");
    let (w, ..) = finish(SwordId::Agulha);
    assert!(w.enemies.iter().all(|e| e.stitches == 3));
    let (w, ..) = finish(SwordId::LuaPartida);
    assert_eq!(w.player.soul.moon, FULL_MOON);
    let (w, ..) = finish(SwordId::EspinhoDaRainha);
    assert!(w.enemies[0].bleeding());
    let (w, ..) = finish(SwordId::Juramento);
    assert_eq!(w.player.hp, 50.0 + w.player.max_hp * 0.15);
}

#[test]
fn the_oath_finisher_heals_more_with_mend() {
    let mut w = arena(SwordId::Juramento);
    w.player.hp = 50.0;
    w.player.bonus.sheet.add(AffixKind::Mend, 0.5);
    broken(&mut w, EnemyKind::Skeleton, 24.0);
    let events = tap(&mut w, HEAVY, 32);
    let healed = w.player.max_hp * 0.15 * 1.5;
    assert!((w.player.hp - 50.0 - healed).abs() < 0.01, "{}", w.player.hp);
    assert!(events.iter().any(|e| matches!(e, Event::Healed { .. })));
}

#[test]
fn the_rose_finisher_keeps_the_roses() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    w.player.soul.roses = MAX_ROSES;
    broken(&mut w, EnemyKind::Skeleton, 24.0);
    tap(&mut w, HEAVY, 32);
    assert_eq!(w.player.soul.roses, MAX_ROSES);
}

/// `lights` golpes leves e um toque no pesado. Devolve o último golpe que saiu.
fn combo(w: &mut World, lights: u8) -> (Move, Vec<Event>) {
    let mut events = w.step(&LIGHT);
    for n in 1..=lights {
        while !matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Light(n) && a.cut() > 1.0)
        {
            events.extend(w.step(&NONE));
        }
        events.extend(w.step(if n == lights { &HEAVY } else { &LIGHT }));
    }
    events.extend(run(w, NONE, 70));
    (*swings(&events).last().unwrap(), events)
}

#[test]
fn a_heavy_tap_inside_a_combo_changes_the_blow() {
    let table = [
        (SwordId::VentoRaso, Branch::Draw, Branch::Spin),
        (SwordId::LuaPartida, Branch::Draw, Branch::Spin),
        (SwordId::QuebraMuro, Branch::Shoulder, Branch::Leap),
        (SwordId::Juramento, Branch::Shoulder, Branch::Leap),
        (SwordId::Agulha, Branch::Retreat, Branch::Triple),
        (SwordId::EspinhoDaRainha, Branch::Retreat, Branch::Triple),
    ];
    for (sword, one, two) in table {
        assert_eq!(
            combo(&mut arena(sword), 1).0,
            Move::Branch(one),
            "{sword:?}"
        );
        assert_eq!(
            combo(&mut arena(sword), 2).0,
            Move::Branch(two),
            "{sword:?}"
        );
        assert_eq!(combo(&mut arena(sword), 3).0, Move::Heavy, "{sword:?}");
    }
}

#[test]
fn holding_the_heavy_after_a_light_still_charges() {
    for sword in [SwordId::VentoRaso, SwordId::QuebraMuro] {
        let mut w = arena(sword);
        w.step(&LIGHT);
        while !matches!(&w.player.action, Action::Attack(a) if a.cut() > 1.0) {
            w.step(&NONE);
        }
        let mut events = run(&mut w, HEAVY, 60);
        events.extend(run(&mut w, NONE, 50));
        assert_eq!(swings(&events), [Move::Heavy], "{sword:?}");
    }
}

#[test]
fn a_full_moon_and_an_oath_come_before_the_combo() {
    let mut w = arena(SwordId::LuaPartida);
    w.player.soul.moon = FULL_MOON;
    assert_eq!(combo(&mut w, 1).0, Move::Heavy);
    let mut w = arena(SwordId::Juramento);
    w.player.soul.oath = 30.0;
    assert_eq!(combo(&mut w, 2).0, Move::Heavy);
}

#[test]
fn the_triple_stab_hits_three_times_and_the_spin_all_around() {
    let mut w = arena(SwordId::EspinhoDaRainha);
    dummy(&mut w, vec2(20.0, 0.0));
    assert_eq!(hits(&combo(&mut w, 2).1).len(), 2 + 3);
    let mut w = arena(SwordId::VentoRaso);
    let behind = dummy(&mut w, vec2(-18.0, 0.0));
    combo(&mut w, 2);
    assert!(w.enemies[behind].hp < 100_000.0);
}

#[test]
fn the_retreat_ends_farther_and_the_leap_closer() {
    let mut w = arena(SwordId::Agulha);
    let start = w.player.pos.x;
    combo(&mut w, 1);
    assert!(w.player.pos.x < start - 10.0);
    let mut w = arena(SwordId::QuebraMuro);
    let start = w.player.pos.x;
    combo(&mut w, 2);
    assert!(w.player.pos.x > start + 30.0);
}

#[test]
fn the_shoulder_interrupts_a_common_enemy() {
    let mut w = arena(SwordId::QuebraMuro);
    let n = dummy_of(&mut w, EnemyKind::Wolf, vec2(24.0, 0.0));
    w.step(&LIGHT);
    while !matches!(&w.player.action, Action::Attack(a) if a.cut() > 1.0) {
        w.step(&NONE);
    }
    w.enemies[n].state = EnemyState::Windup { left: 90 };
    tap(&mut w, HEAVY, 35);
    assert!(matches!(w.enemies[n].state, EnemyState::Recover { .. }));
}

#[test]
fn every_needle_heavy_bursts_the_stitches() {
    for lights in [1, 2] {
        let mut w = arena(SwordId::Agulha);
        let n = dummy(&mut w, vec2(20.0, 0.0));
        w.enemies[n].stitches = 6;
        w.enemies[n].stitch_left = 300;
        let events = combo(&mut w, lights).1;
        assert!(events.iter().any(|e| matches!(e, Event::Burst { .. })));
    }
}
