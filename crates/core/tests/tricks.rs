//! O ataque especial de cada inimigo.

mod common;

use common::*;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::field::WaveKind;
use laminas_core::math::{Dir8, vec2};
use laminas_core::world::{Event, World};

/// Deixa um inimigo começar o terceiro ataque e devolve a partida com ele no aviso.
fn warned(kind: EnemyKind, sword: SwordId, x: f32) -> World {
    let mut w = arena(sword);
    w.spawn(kind, w.player.pos + vec2(x, 0.0));
    for _ in 0..4000 {
        w.player.hp = w.player.max_hp;
        w.player.pos = w.map.center();
        w.step(&NONE);
        if w.enemies[0].tricking() {
            w.player.pos = w.map.center();
            w.enemies[0].pos = w.player.pos + vec2(x, 0.0);
            // Sem a proteção de quem acabou de apanhar.
            while w.player.recently_hurt() {
                w.enemies[0].state = EnemyState::Windup { left: 20 };
                w.step(&NONE);
            }
            w.enemies[0].pos = w.player.pos + vec2(x, 0.0);
            w.enemies[0].state = EnemyState::Windup { left: 20 };
            return w;
        }
    }
    panic!("{kind:?} nunca usou o especial")
}

fn count(events: &[Event], of: fn(&Event) -> bool) -> usize {
    events.iter().filter(|e| of(e)).count()
}

fn tricks(e: &Event) -> bool {
    matches!(e, Event::Trick { .. })
}

#[test]
fn one_attack_in_three_is_special() {
    let mut w = arena(SwordId::VentoRaso);
    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(20.0, 0.0));
    let (mut order, mut before) = (Vec::new(), false);
    while order.len() < 6 {
        w.player.hp = w.player.max_hp;
        w.player.pos = w.map.center();
        w.step(&NONE);
        let foe = &w.enemies[0];
        if foe.attacking() && !before {
            order.push(foe.tricking());
        }
        before = foe.attacking();
    }
    assert_eq!(order, [false, false, true, false, false, true]);
}

#[test]
fn the_slime_lands_where_the_player_was_and_cannot_be_hit_in_the_air() {
    let mut w = warned(EnemyKind::Slime, SwordId::VentoRaso, 50.0);
    let target = w.player.pos;
    run(&mut w, NONE, 30);
    assert!(w.enemies[0].airborne());
    assert!((w.enemies[0].mark - target).length() < 1.0);
    // Um golpe no ar passa por baixo dele.
    w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
    w.player.facing = Dir8::Right;
    let hp = w.enemies[0].hp;
    tap(&mut w, LIGHT, 8);
    assert!(w.enemies[0].airborne());
    assert_eq!(w.enemies[0].hp, hp);
    let events = run(&mut w, NONE, 30);
    assert_eq!(hurts(&events), 1);
    assert_eq!(count(&events, |e| matches!(e, Event::Landed { .. })), 1);
}

#[test]
fn walking_away_escapes_the_slime() {
    let mut w = warned(EnemyKind::Slime, SwordId::VentoRaso, 50.0);
    run(&mut w, NONE, 21);
    assert!(w.enemies[0].airborne());
    assert_eq!(hurts(&run(&mut w, walk_left(), 40)), 0);
}

#[test]
fn the_wolf_pounces_twice() {
    let mut w = warned(EnemyKind::Wolf, SwordId::VentoRaso, 40.0);
    // Longe do alcance, para contar só os botes.
    w.player.hp = 1000.0;
    let events = run(&mut w, NONE, 90);
    assert_eq!(count(&events, tricks), 2);
}

#[test]
fn the_skeleton_spin_reaches_behind_it() {
    let mut w = warned(EnemyKind::Skeleton, SwordId::VentoRaso, 30.0);
    w.enemies[0].state = EnemyState::Windup { left: 1 };
    w.step(&NONE);
    w.enemies[0].dir = vec2(1.0, 0.0);
    assert_eq!(hurts(&run(&mut w, NONE, 5)), 1);
    let mut w = warned(EnemyKind::Skeleton, SwordId::VentoRaso, 45.0);
    assert_eq!(hurts(&run(&mut w, NONE, 40)), 0);
}

#[test]
fn the_duelist_throws_a_crescent_that_hurts() {
    let mut w = warned(EnemyKind::Duelist, SwordId::VentoRaso, 80.0);
    let events = run(&mut w, NONE, 21);
    assert_eq!((count(&events, tricks), w.shots.len()), (1, 1));
    assert_eq!(hurts(&run(&mut w, NONE, 40)), 1);
    assert!(w.shots.is_empty());
}

#[test]
fn parrying_or_countering_the_crescent_sends_it_back() {
    for sword in [SwordId::VentoRaso, SwordId::Agulha] {
        let mut w = warned(EnemyKind::Duelist, sword, 80.0);
        run(&mut w, NONE, 21);
        w.player.facing = Dir8::Right;
        w.enemies[0].state = EnemyState::Recover { left: 500 };
        while (w.shots[0].pos - w.player.pos).length() > 20.0 {
            w.step(&NONE);
        }
        let events = tap(&mut w, GUARD, 60);
        assert_eq!(hurts(&events), 0, "{sword:?}");
        assert_eq!(count(&events, |e| matches!(e, Event::Returned { .. })), 1);
        assert_eq!(hits(&events).len(), 1, "{sword:?} acerta o duelista");
    }
}

#[test]
fn the_forge_set_answers_a_parried_crescent_with_sparks() {
    for sword in [SwordId::VentoRaso, SwordId::Agulha] {
        let burnt = |sparks| {
            let mut w = warned(EnemyKind::Duelist, sword, 80.0);
            w.player.bonus.sparks = sparks;
            run(&mut w, NONE, 21);
            w.player.facing = Dir8::Right;
            w.enemies[0].state = EnemyState::Recover { left: 500 };
            let near = dummy(&mut w, vec2(-20.0, 0.0));
            while (w.shots[0].pos - w.player.pos).length() > 20.0 {
                w.step(&NONE);
            }
            let before = w.enemies[near].hp;
            tap(&mut w, GUARD, 60);
            w.enemies[near].hp < before
        };
        assert!(burnt(true), "{sword:?}");
        assert!(!burnt(false), "{sword:?}");
    }
}

#[test]
fn a_greatsword_block_and_the_rampart_stop_the_crescent() {
    let mut w = warned(EnemyKind::Duelist, SwordId::QuebraMuro, 80.0);
    run(&mut w, NONE, 21);
    w.player.facing = Dir8::Right;
    let events = run(&mut w, GUARD, 40);
    assert_eq!((hurts(&events), w.waves.len()), (0, 0));
    assert!(events.contains(&Event::Blocked));

    let mut w = warned(EnemyKind::Duelist, SwordId::QuebraMuro, 90.0);
    w.player.facing = Dir8::Right;
    equip_sword_skill(&mut w);
    w.player.charges = 1;
    w.enemies[0].state = EnemyState::Windup { left: 40 };
    tap(&mut w, SKILL, 39);
    assert!(w.rampart.is_some());
    let events = run(&mut w, NONE, 60);
    assert_eq!(hurts(&events), 0);
    assert_eq!(count(&events, |e| matches!(e, Event::ShotBroken { .. })), 1);
}

#[test]
fn dodging_through_the_crescent_is_perfect() {
    let mut w = warned(EnemyKind::Duelist, SwordId::VentoRaso, 80.0);
    run(&mut w, NONE, 21);
    while (w.shots[0].pos - w.player.pos).length() > 22.0 {
        w.step(&NONE);
    }
    let events = tap(&mut w, DODGE_RIGHT, 30);
    assert_eq!(hurts(&events), 0);
    assert_eq!(
        count(&events, |e| matches!(e, Event::PerfectDodge { .. })),
        1
    );
}

#[test]
fn a_returned_crescent_never_hurts_the_player() {
    let mut w = warned(EnemyKind::Duelist, SwordId::Agulha, 80.0);
    run(&mut w, NONE, 21);
    w.player.facing = Dir8::Right;
    while (w.shots[0].pos - w.player.pos).length() > 20.0 {
        w.step(&NONE);
    }
    tap(&mut w, GUARD, 4);
    assert!(w.waves.iter().any(|v| v.kind == WaveKind::Returned));
    w.enemies.clear();
    assert_eq!(hurts(&run(&mut w, NONE, 60)), 0);
}

#[test]
fn bragar_leaps_only_in_the_second_phase_and_shakes_the_ground() {
    let mut w = inside(laminas_core::lands::Place::Forge, ClassId::Ronin, 5);
    w.player.pos = w.map.first(laminas_core::map::Marker::Arena).unwrap() + vec2(0.0, 60.0);
    w.step(&NONE);
    assert!(w.boss.is_some());
    let home = w.player.pos;
    let mut landed = [0, 0];
    for step in 0..9000 {
        w.player.hp = w.player.max_hp;
        w.player.pos = home;
        let phase = usize::from(step >= 4000);
        let n = w.enemies.iter().position(|e| e.kind == EnemyKind::Bragar);
        let n = n.unwrap();
        w.enemies[n].hp = [1900.0, 300.0][phase];
        let flying = w.enemies[n].airborne();
        assert!(!flying || w.boss.as_ref().unwrap().move_ == BossMove::Leap);
        for event in w.step(&NONE) {
            // O anel de brasas também levanta poeira, só que menor.
            let leap = matches!(event, Event::Landed { radius, .. } if radius > 30.0);
            landed[phase] += usize::from(leap);
        }
    }
    assert_eq!(landed[0], 0);
    assert!(landed[1] >= 2, "{landed:?}");
}
