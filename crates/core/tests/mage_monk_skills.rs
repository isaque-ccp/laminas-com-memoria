mod common;

use common::*;
use laminas_core::data::EnemyKind::{Bragar, Warden};
use laminas_core::data::{ClassId, SwordId};
use laminas_core::map::Map;
use laminas_core::math::{ticks, vec2};
use laminas_core::modifier::ModId::*;
use laminas_core::skill::SkillId::{self, *};
use laminas_core::world::{Event, World};

fn barrier(skill: SkillId, tile: char) -> World {
    let mut w = with_skill(skill);
    w.map = Map::parse(&format!("..........{tile}.........\n").repeat(11)).unwrap();
    w.player.pos = vec2(152.0, 88.0);
    w
}

#[test]
fn fireball_explodes_on_first_contact_and_hits_the_circle_once() {
    let mut w = with_skill(BolaDeFogo);
    dummy(&mut w, vec2(60.0, 0.0));
    dummy(&mut w, vec2(48.0, 26.0));
    dummy(&mut w, vec2(100.0, 0.0));
    assert!(hits(&tap(&mut w, SKILL, 18)).is_empty());
    let events = run(&mut w, NONE, 60);
    assert_eq!(hits(&events), [34, 34]);
    assert!(events.iter().any(|e| matches!(e, Event::Blast {pos,radius:28.0} if (44.0..55.0).contains(&(pos.x-w.player.pos.x)))));
    assert_eq!(w.enemies[2].hp, 100_000.0);
}

#[test]
fn fireball_expires_in_empty_space_and_fan_explodes_three_times() {
    let mut w = with_skill(BolaDeFogo);
    let end = w.player.pos + vec2(140.0, 0.0);
    assert!(tap(&mut w, SKILL, 80).contains(&Event::Blast {
        pos: end,
        radius: 28.0
    }));
    let mut w = with_modifier(BolaDeFogo, Leque);
    dummy(&mut w, vec2(16.0, 0.0));
    let events = tap(&mut w, SKILL, 80);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e, Event::Blast { .. }))
            .count(),
        3
    );
    assert_eq!(hits(&events), [26]);
}

#[test]
fn walls_block_the_four_skills_and_only_the_gust_stops_at_water() {
    for skill in [BolaDeFogo, PalmaDeVento, PrisaoDeGelo, CemPunhos] {
        let mut w = barrier(skill, '#');
        dummy(&mut w, vec2(30.0, 0.0));
        assert!(hits(&tap(&mut w, SKILL, 80)).is_empty(), "{skill:?}");
        assert!(w.player.pos.x < 160.0);
    }
    for tile in ['#', '~'] {
        let mut w = barrier(BolaDeFogo, tile);
        let events = tap(&mut w, SKILL, 80);
        let short = |e: &Event| matches!(e, Event::Blast { pos, .. } if pos.x < 160.0);
        assert_eq!(events.iter().any(short), tile == '#', "{tile}");
        let mut w = barrier(PalmaDeVento, tile);
        dummy(&mut w, vec2(52.0, 0.0));
        assert!(hits(&tap(&mut w, SKILL, 80)).is_empty());
    }
}

#[test]
fn ice_stops_actions_for_ninety_steps_even_when_hit_again() {
    let mut w = with_skill(PrisaoDeGelo);
    dummy(&mut w, vec2(-40.0, 0.0));
    dummy(&mut w, vec2(56.0, 0.0));
    let pos = w.enemies[0].pos;
    w.step(&SKILL);
    let first = (0..25).find_map(|_| hits(&w.step(&NONE)).first().copied());
    assert_eq!(first, Some(25));
    let state = w.enemies[0].state;
    run(&mut w, NONE, 35);
    w.player.charges = 1;
    assert_eq!(hits(&tap(&mut w, SKILL, 53)), [26], "4% do Ronin");
    assert_eq!(w.enemies[0].pos, pos);
    assert_eq!(w.enemies[0].state, state);
    assert!(w.enemies[0].frozen());
    w.step(&NONE);
    assert!(!w.enemies[0].frozen());
    assert_ne!(w.enemies[0].state, state);
}

#[test]
fn fuse_freezes_at_the_mark() {
    let mut w = with_modifier(PrisaoDeGelo, Pavio);
    dummy(&mut w, vec2(-24.0, 0.0));
    assert!(hits(&tap(&mut w, SKILL, 40)).is_empty());
    w.player.pos.x += 80.0;
    assert_eq!(hits(&run(&mut w, NONE, 160)), [33]);
    let state = w.enemies[0].state;
    run(&mut w, NONE, 20);
    assert_eq!(w.enemies[0].state, state);
}

#[test]
fn elites_take_posture_instead_of_ice_and_resist_the_gust() {
    for kind in [Warden, Bragar] {
        for skill in [PrisaoDeGelo, PalmaDeVento, BolaDeFogo, CemPunhos] {
            let mut w = with_skill(skill);
            dummy_of(&mut w, kind, vec2(24.0, 0.0));
            let pos = w.enemies[0].pos;
            let events = tap(&mut w, SKILL, 60);
            assert_eq!(
                hits(&events).len(),
                if skill == CemPunhos { 10 } else { 1 },
                "{skill:?} {kind:?}"
            );
            if skill == PrisaoDeGelo {
                assert!(!w.enemies[0].frozen());
                assert_eq!(w.enemies[0].posture, 99_940.0);
            }
            if skill == PalmaDeVento {
                assert_eq!(w.enemies[0].pos, pos);
            }
        }
    }
}

#[test]
fn gust_is_wide_short_and_smashes_once() {
    let mut w = with_skill(PalmaDeVento);
    dummy(&mut w, vec2(65.0, 21.0));
    dummy(&mut w, vec2(106.0, 0.0));
    let pos = w.enemies[0].pos;
    assert_eq!(hits(&tap(&mut w, SKILL, 50)), [34]);
    assert!(w.enemies[0].pos.x > pos.x + 36.0);
    for form in [None, Some(Leque)] {
        let mut w = form.map_or_else(
            || with_skill(PalmaDeVento),
            |m| with_modifier(PalmaDeVento, m),
        );
        w.player.pos.x = 260.0;
        dummy(&mut w, vec2(20.0, 0.0));
        let events = tap(&mut w, SKILL, 60);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, Event::Smashed { .. }))
                .count(),
            1
        );
        assert_eq!(hits(&events).len(), 2);
    }
}

#[test]
fn gust_pushes_toward_the_hand_on_return() {
    let mut w = with_modifier(PalmaDeVento, Retorno);
    tap(&mut w, SKILL, 23);
    dummy(&mut w, vec2(30.0, 0.0));
    let pos = w.enemies[0].pos;
    assert_eq!(hits(&run(&mut w, NONE, 40)), [17]);
    assert!(w.enemies[0].pos.x < pos.x);
}

#[test]
fn fists_follow_ten_times_without_protection_or_crossing() {
    let mut w = arena_with(ClassId::Monk, SwordId::VentoRaso);
    equip_skill(&mut w, CemPunhos);
    w.player.charges = 1;
    dummy(&mut w, vec2(26.0, 0.0));
    let start = w.player.pos;
    w.step(&SKILL);
    let mut amounts = vec![];
    for _ in 0..ticks(0.9) {
        assert!(!w.player.invulnerable());
        amounts.extend(hits(&w.step(&NONE)));
        assert!(w.player.pos.x < w.enemies[0].pos.x);
    }
    assert_eq!(amounts, vec![6; 10]);
    assert!(w.player.pos.x > start.x + 12.0);
    assert!(hits(&run(&mut w, NONE, 20)).is_empty());
}

#[test]
fn empty_casts_finish_and_spend_once() {
    for skill in [CemPunhos, PrisaoDeGelo, PalmaDeVento, BolaDeFogo] {
        let mut w = with_skill(skill);
        assert!(hits(&tap(&mut w, SKILL, 90)).is_empty());
        assert_eq!(w.player.charges, 0);
        assert!(w.waves.is_empty());
    }
}

#[test]
fn ice_does_not_add_a_stun_or_defer_knockback_until_thaw() {
    let mut w = with_skill(PrisaoDeGelo);
    dummy(&mut w, vec2(20.0, 0.0));
    w.enemies[0].posture = 20.0;
    let pos = w.enemies[0].pos;
    tap(&mut w, SKILL, 40);
    assert!(w.enemies[0].frozen());
    assert!(!w.enemies[0].stunned());
    assert_eq!(hits(&tap(&mut w, LIGHT, 60)), [10]);
    assert!(!w.enemies[0].frozen());
    assert_eq!(w.enemies[0].pos, pos);
}

#[test]
fn fists_choose_the_nearest_target_in_the_cone() {
    let mut w = with_skill(CemPunhos);
    dummy(&mut w, vec2(2.0, -18.0));
    dummy(&mut w, vec2(32.0, 0.0));
    dummy(&mut w, vec2(20.0, 19.0));
    tap(&mut w, SKILL, 8);
    assert!(w.player.pos.y > 88.0);
    assert_eq!(w.enemies[0].hp, 100_000.0);
    assert_eq!(w.enemies[1].hp, 100_000.0);
    assert_eq!(w.enemies[2].hp, 99_994.0);
}

#[test]
fn every_skill_applies_all_three_effects() {
    for skill in [CemPunhos, PrisaoDeGelo, PalmaDeVento, BolaDeFogo] {
        for effect in [Brasa, Peconha, Sangria] {
            let mut w = with_modifier(skill, effect);
            dummy(&mut w, vec2(24.0, 0.0));
            tap(&mut w, SKILL, 24);
            assert!(w.enemies[0].suffers(effect), "{skill:?} {effect:?}");
        }
    }
}

#[test]
fn ice_neither_guards_nor_counts_as_a_wall() {
    let mut w = with_skill(PrisaoDeGelo);
    dummy(&mut w, vec2(20.0, 0.0));
    tap(&mut w, SKILL, 34);
    assert!(w.enemies[0].frozen());
    // Como quem congelou com a guarda alta.
    w.enemies[0].guarding = true;
    w.enemies[0].dir = vec2(-1.0, 0.0);
    assert!(!hits(&tap(&mut w, LIGHT, 20)).is_empty());

    let mut w = with_skill(PrisaoDeGelo);
    dummy(&mut w, vec2(30.0, 0.0));
    tap(&mut w, SKILL, 34);
    equip_skill(&mut w, Investida);
    w.player.charges = 1;
    let events = tap(&mut w, SKILL, 40);
    assert_eq!(hits(&events).len(), 1);
    assert!(!events.iter().any(|e| matches!(e, Event::Smashed { .. })));
}
