mod common;

use common::*;
use laminas_core::data::EnemyKind;
use laminas_core::map::Map;
use laminas_core::math::{Dir8, ticks, vec2};
use laminas_core::modifier::ModId::*;
use laminas_core::skill::SkillId::*;
use laminas_core::world::Event;

#[test]
fn kunai_is_fast_thin_and_pins_only_the_first_for_one_second() {
    let mut w = with_skill(Kunai);
    w.player.pos.x = 60.0;
    dummy(&mut w, vec2(182.0, 0.0));
    dummy(&mut w, vec2(90.0, 12.0));
    let first = dummy(&mut w, vec2(165.0, 0.0));
    assert_eq!(hits(&tap(&mut w, SKILL, 24)).len(), 1);
    assert!((55..=60).contains(&w.enemies[first].rooted));
    run(&mut w, NONE, 60);
    assert_eq!(w.enemies[first].rooted, 0);
}

#[test]
fn arrows_stop_at_the_first_enemy_and_work_with_both_forms() {
    for skill in [Kunai, TiroRecuado] {
        for (form, shots, count) in [(None, 1, 1), (Some(Leque), 3, 1), (Some(Retorno), 1, 2)] {
            let mut w = form.map_or_else(|| with_skill(skill), |m| with_modifier(skill, m));
            let far = dummy(&mut w, vec2(58.0, 0.0));
            dummy(&mut w, vec2(30.0, 0.0));
            let mut seen = 0;
            let mut events = w.step(&SKILL);
            for _ in 0..55 {
                events.extend(w.step(&NONE));
                seen = seen.max(w.waves.len());
            }
            assert_eq!(seen, shots);
            assert_eq!(hits(&events).len(), count, "{skill:?} {form:?}");
            assert_eq!(w.enemies[far].hp, 100_000.0);
            assert!(w.waves.is_empty());
        }
    }
}

#[test]
fn retreat_fires_forward_after_jumping_and_respects_walls() {
    for (x, end) in [(160.0, 120.0), (35.0, 21.0)] {
        let mut w = with_skill(TiroRecuado);
        w.player.pos.x = x;
        dummy(&mut w, vec2(100.0, 0.0));
        assert_eq!(hits(&tap(&mut w, SKILL, 50)).len(), 1);
        assert!((w.player.pos.x - end).abs() < 0.01);
        assert_eq!(w.player.facing, Dir8::Right);
    }
}

#[test]
fn shadow_chooses_nearest_in_cone_and_turns_to_cut() {
    let mut w = with_skill(PassoSombrio);
    dummy(&mut w, vec2(80.0, 0.0));
    dummy(&mut w, vec2(10.0, 30.0));
    let target = dummy(&mut w, vec2(50.0, 20.0));
    w.enemies[target].dir = vec2(-1.0, 0.0);
    let pos = w.enemies[target].pos;
    tap(&mut w, SKILL, 7);
    assert!(w.player.invulnerable());
    assert_eq!(hits(&run(&mut w, NONE, 8)).len(), 1);
    assert!(!w.player.invulnerable());
    assert!(w.player.pos.x > pos.x);
    assert!(w.player.facing.vec().dot(pos - w.player.pos) > 0.0);
    assert!(w.enemies[target].hp < 100_000.0);
}

#[test]
fn shadow_dashes_without_target_and_lands_beside_cornered_enemy() {
    let mut w = with_skill(PassoSombrio);
    let start = w.player.pos;
    dummy(&mut w, vec2(91.0, 0.0));
    tap(&mut w, SKILL, 30);
    assert!((w.player.pos.x - start.x - 50.0).abs() < 0.01);
    let mut w = with_skill(PassoSombrio);
    w.player.pos.x = 230.0;
    let i = dummy(&mut w, vec2(67.0, 0.0));
    w.enemies[i].dir = vec2(-1.0, 0.0);
    assert_eq!(hits(&tap(&mut w, SKILL, 30)).len(), 1);
    assert!(w.player.pos.x <= 299.0 && w.player.pos.x > 275.0);
}

#[test]
fn wall_blocks_shadow_and_arrows() {
    for skill in [PassoSombrio, Kunai, TiroRecuado] {
        let mut w = with_skill(skill);
        w.map = Map::parse(&["#.........#........#"; 11].join("\n")).unwrap();
        w.player.pos.x = 140.0;
        dummy(&mut w, vec2(44.0, 0.0));
        assert!(hits(&tap(&mut w, SKILL, 60)).is_empty());
        assert!(w.player.pos.x <= 155.0);
    }
}

#[test]
fn rain_waits_and_hits_five_times_at_the_mark() {
    let mut w = with_skill(ChuvaDeFlechas);
    let first = dummy(&mut w, vec2(120.0, 0.0));
    let second = dummy(&mut w, vec2(120.0, 26.0));
    let outside = dummy(&mut w, vec2(120.0, -31.0));
    assert!(hits(&tap(&mut w, SKILL, 25)).is_empty());
    let events = run(&mut w, NONE, 100);
    for i in [first, second] {
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e,Event::Hit{id,..} if *id==w.enemies[i].id))
                .count(),
            5
        );
    }
    assert_eq!(w.enemies[outside].hp, 100_000.0);
    assert_eq!(w.player.charges, 0);
}

#[test]
fn fuse_waits_at_aimed_position_or_ninety_ahead() {
    for offset in [None, Some(vec2(70.0, 30.0))] {
        let mut w = with_modifier(ChuvaDeFlechas, Pavio);
        if let Some(at) = offset {
            dummy(&mut w, at);
        }
        let pos = w.player.pos + offset.unwrap_or(vec2(90.0, 0.0));
        assert!(hits(&tap(&mut w, SKILL, 100)).is_empty());
        assert_eq!(w.fuse_mark().unwrap().pos, pos);
        if offset.is_none() {
            dummy(&mut w, vec2(90.0, 0.0));
        }
        assert_eq!(hits(&run(&mut w, NONE, 180)).len(), 5);
    }
}

#[test]
fn skills_damage_bosses_and_castle_guards_without_pinning_them() {
    for kind in [EnemyKind::Bragar, EnemyKind::Captain] {
        for skill in [Kunai, PassoSombrio, ChuvaDeFlechas, TiroRecuado] {
            let mut w = with_skill(skill);
            let i = dummy_of(&mut w, kind, vec2(55.0, 0.0));
            assert!(
                !hits(&tap(&mut w, SKILL, 45)).is_empty(),
                "{kind:?} {skill:?}"
            );
            assert_eq!(w.enemies[i].rooted, 0);
        }
    }
}

#[test]
fn events_time_the_vanish_and_the_five_pulses() {
    let mut w = with_skill(PassoSombrio);
    let pos = w.player.pos;
    assert!(w.step(&SKILL).contains(&Event::ShadowVanished { pos }));
    run(&mut w, NONE, ticks(0.15) - 1);
    assert!(w.player.invulnerable());
    assert!(
        w.step(&NONE)
            .contains(&Event::ShadowAppeared { pos: w.player.pos })
    );
    assert!(!w.player.invulnerable());

    let mut w = with_skill(ChuvaDeFlechas);
    let pos = w.player.pos + vec2(90.0, 0.0);
    let mut mark = None;
    let mut pulses = Vec::new();
    for t in 0..120 {
        for event in w.step(if t == 0 { &SKILL } else { &NONE }) {
            if event == (Event::RainMarked { pos, radius: 30.0 }) {
                assert!(mark.replace(t).is_none());
            }
            if event == (Event::RainPulse { pos, radius: 30.0 }) {
                pulses.push(t - mark.unwrap());
            }
        }
    }
    assert_eq!(pulses, [21, 33, 45, 57, 69]);
}

#[test]
fn shadow_opens_the_assassins_next_strike_against_a_sideways_foe() {
    let mut w = with_skill(PassoSombrio);
    w.player.class = laminas_core::data::ClassId::Assassin;
    let i = dummy(&mut w, vec2(60.0, 0.0));
    w.enemies[i].dir = vec2(0.0, 1.0);
    let target = w.enemies[i].pos;
    assert_eq!(hits(&tap(&mut w, SKILL, 15)).len(), 1);
    assert!(w.player.pos.y < target.y);
    assert!(w.player.opening_left() > 0);
}

#[test]
fn skill_arrows_fly_over_deep_water_and_expire() {
    for skill in [Kunai, TiroRecuado] {
        let mut w = with_skill(skill);
        w.map = Map::parse(&["#.........~........#"; 11].join("\n")).unwrap();
        w.player.pos.x = 140.0;
        dummy(&mut w, vec2(60.0, 0.0));
        assert_eq!(hits(&tap(&mut w, SKILL, 60)).len(), 1);
        assert!(w.waves.is_empty());
        let mut w = with_modifier(skill, Retorno);
        assert!(hits(&tap(&mut w, SKILL, 80)).is_empty());
        assert!(w.waves.is_empty());
    }
}

#[test]
fn returning_arrows_reach_the_hand_after_the_second_hit() {
    for skill in [Kunai, TiroRecuado] {
        let mut w = with_modifier(skill, Retorno);
        dummy(&mut w, vec2(60.0, 0.0));
        let mut count = 0;
        for t in 0..40 {
            count += hits(&w.step(if t == 0 { &SKILL } else { &NONE })).len();
            if count == 2 {
                break;
            }
        }
        assert_eq!(count, 2);
        assert_eq!(w.waves.len(), 1);
        assert!(w.waves[0].dir.x < 0.0);
        assert!(hits(&run(&mut w, NONE, 30)).is_empty());
        assert!(w.waves.is_empty());
    }
}

#[test]
fn shadow_does_not_cross_gates_or_deep_water() {
    for tile in ['(', '~'] {
        let mut w = with_skill(PassoSombrio);
        w.map = Map::parse(&vec![format!("..........{tile}........."); 11].join("\n")).unwrap();
        w.player.pos.x = 140.0;
        dummy(&mut w, vec2(56.0, 0.0));
        tap(&mut w, SKILL, 60);
        assert!(w.player.pos.x < 160.0, "{tile}");
    }
}
