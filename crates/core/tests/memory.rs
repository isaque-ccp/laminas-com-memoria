mod common;

use common::*;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::math::vec2;
use laminas_core::player::Action;
use laminas_core::technique::TechniqueId;
use laminas_core::world::{Event, World};

fn charged(sword: SwordId) -> World {
    let mut w = arena(sword);
    w.player.charges = 1;
    w
}

#[test]
fn sword_levels_cost_60_120_200_and_300() {
    let mut p = arena(SwordId::Agulha).player;
    for (xp, level) in [
        (59, 1),
        (1, 2),
        (120, 3),
        (200, 4),
        (299, 4),
        (1, 5),
        (999, 5),
    ] {
        p.gain_sword_xp(SwordId::Agulha, xp);
        assert_eq!(p.memory(SwordId::Agulha).level, level);
    }
    assert!(p.mastered(SwordId::Agulha) && !p.mastered(SwordId::VentoRaso));
}

#[test]
fn sword_levels_raise_the_damage() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.gain_sword_xp(SwordId::VentoRaso, 680);
    dummy(&mut w, vec2(16.0, 0.0));
    assert_eq!(hits(&tap(&mut w, LIGHT, 30)), [12]);
}

#[test]
fn every_sword_that_hit_learns_the_same_and_the_idle_one_nothing() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.equipped[1] = Some(SwordId::Agulha);
    dummy_of(&mut w, EnemyKind::Wolf, vec2(16.0, 0.0));
    tap(&mut w, LIGHT, 40);
    w.step(&SWAP);
    w.enemies[0].hp = 1.0;
    tap(&mut w, LIGHT, 40);
    assert!(w.enemies.is_empty());
    let xp = |id| w.player.memory(id).xp;
    assert_eq!(
        [
            xp(SwordId::VentoRaso),
            xp(SwordId::Agulha),
            xp(SwordId::QuebraMuro)
        ],
        [22, 22, 0]
    );
}

#[test]
fn a_technique_is_learned_at_level_five_and_used_with_any_sword() {
    let mut w = charged(SwordId::Agulha);
    assert_eq!(w.player.current_technique(), Some(TechniqueId::MilPontos));
    assert!(!w.player.pin_technique(Some(TechniqueId::PassoCortante)));

    w.player.gain_sword_xp(SwordId::VentoRaso, 680);
    assert!(w.player.pin_technique(Some(TechniqueId::PassoCortante)));
    assert_eq!(
        w.player.current_technique(),
        Some(TechniqueId::PassoCortante)
    );
    dummy(&mut w, vec2(30.0, 0.0));
    assert_eq!(hits(&tap(&mut w, TECHNIQUE, 40)), [13]);

    assert!(w.player.pin_technique(None));
    assert_eq!(w.player.current_technique(), Some(TechniqueId::MilPontos));
}

#[test]
fn a_technique_needs_and_spends_one_charge() {
    let mut w = arena(SwordId::VentoRaso);
    w.step(&TECHNIQUE);
    assert_eq!(w.player.action, Action::Free);
    w.player.charges = 2;
    let events = w.step(&TECHNIQUE);
    assert_eq!(w.player.charges, 1);
    assert!(events.contains(&Event::Technique(TechniqueId::PassoCortante)));
}

#[test]
fn passo_cortante_crosses_the_enemy_unharmed() {
    let mut w = charged(SwordId::VentoRaso);
    dummy(&mut w, vec2(34.0, 0.0));
    striking_skeleton(&mut w, 1.0, 4);
    let from = w.player.pos;
    let events = tap(&mut w, TECHNIQUE, 30);
    assert!(hits(&events).iter().all(|a| *a >= 16) && hits(&events).len() == 2);
    assert_eq!(hurts(&events), 0);
    assert!(w.player.pos.x - from.x > 60.0);
}

#[test]
fn tremor_shakes_everyone_around() {
    let mut w = charged(SwordId::QuebraMuro);
    for offset in [
        vec2(40.0, 0.0),
        vec2(-40.0, 0.0),
        vec2(0.0, 40.0),
        vec2(75.0, 0.0),
    ] {
        dummy(&mut w, offset);
    }
    let events = tap(&mut w, TECHNIQUE, 50);
    assert_eq!(hits(&events).len(), 3);
    assert_eq!(hits(&events)[0], 30);
    let posture: Vec<f32> = w.enemies.iter().map(|e| 100_000.0 - e.posture).collect();
    assert_eq!(posture, [60.0, 60.0, 60.0, 0.0]);
}

#[test]
fn mil_pontos_stabs_eight_times() {
    let mut w = charged(SwordId::Agulha);
    dummy(&mut w, vec2(16.0, 0.0));
    let events = tap(&mut w, TECHNIQUE, 70);
    assert_eq!(hits(&events).len(), 8);
    assert_eq!(hits(&events)[0], 4);
    assert_eq!(
        (w.player.charges, w.player.charge_hits),
        (0, 0),
        "uma técnica não paga a próxima"
    );
}

#[test]
fn crescente_flies_120_pixels_and_cuts_again_on_the_way_back() {
    let mut w = charged(SwordId::LuaPartida);
    w.player.pos = vec2(40.0, 88.0);
    dummy(&mut w, vec2(60.0, 0.0));
    dummy(&mut w, vec2(110.0, 0.0));
    dummy(&mut w, vec2(160.0, 0.0));
    let events = tap(&mut w, TECHNIQUE, 90);
    assert_eq!(hits(&events).len(), 4, "dois na ida e os mesmos na volta");
    assert_eq!(hits(&events)[0], 15);
    assert!(w.waves.is_empty());
}

#[test]
fn crescente_stops_at_a_wall() {
    let mut w = charged(SwordId::LuaPartida);
    w.player.pos = vec2(280.0, 88.0);
    w.spawn(EnemyKind::Slime, vec2(330.0, 88.0));
    assert!(hits(&tap(&mut w, TECHNIQUE, 90)).is_empty());
}

#[test]
fn roseira_answers_every_hit_for_a_second() {
    let mut w = charged(SwordId::EspinhoDaRainha);
    let mut events = w.step(&TECHNIQUE);
    for side in [1.0, -1.0] {
        striking_skeleton(&mut w, side, 1);
        events.extend(run(&mut w, NONE, 10));
    }
    assert_eq!((hits(&events), hurts(&events)), (vec![14, 15], 0));
    run(&mut w, NONE, 45);
    assert_eq!(w.player.action, Action::Free);
}

#[test]
fn investida_ignores_damage_and_throws_back() {
    let mut w = charged(SwordId::Juramento);
    dummy(&mut w, vec2(40.0, 0.0));
    let target = w.enemies[0].pos;
    striking_skeleton(&mut w, -1.0, 3);
    let events = tap(&mut w, TECHNIQUE, 40);
    assert!(hits(&events).contains(&40));
    assert_eq!(hurts(&events), 0);
    assert!(w.enemies[0].pos.x - target.x > 10.0);
}

#[test]
fn one_sword_never_fills_both_slots() {
    let mut p = arena(SwordId::VentoRaso).player;
    p.owned = vec![SwordId::VentoRaso, SwordId::Agulha];
    assert!(!p.equip(1, SwordId::Juramento), "não é sua");
    assert!(p.equip(1, SwordId::Agulha));
    assert!(p.equip(0, SwordId::Agulha));
    assert_eq!(
        p.equipped,
        [Some(SwordId::Agulha), Some(SwordId::VentoRaso)]
    );
}

#[test]
fn moving_the_only_sword_never_leaves_the_hand_empty() {
    let mut p = arena(SwordId::VentoRaso).player;
    p.owned = vec![SwordId::VentoRaso];
    p.equip(1, SwordId::VentoRaso);
    assert_eq!(p.sword(), Some(SwordId::VentoRaso));
}

#[test]
fn changing_swords_in_the_middle_of_a_swing_cancels_it() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.owned = vec![SwordId::VentoRaso, SwordId::QuebraMuro];
    dummy(&mut w, vec2(16.0, 0.0));
    run(&mut w, LIGHT, 3);
    w.player.equip(0, SwordId::QuebraMuro);
    assert!(hits(&run(&mut w, NONE, 60)).is_empty());
}
