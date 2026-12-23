//! A Última Gota: o pesado gasta vida, os leves a devolvem, e a Maré Rubra cura.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::field::WaveKind;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::technique::TechniqueId;
use laminas_core::world::{Event, World};

/// Quanta vida os acontecimentos devolveram.
fn healed(events: &[Event]) -> i32 {
    let of = |e: &Event| match e {
        Event::Healed { amount } => *amount,
        _ => 0,
    };
    events.iter().map(of).sum()
}

/// Um toque no pesado, com espaço para o golpe terminar.
fn heavy(w: &mut World) -> Vec<Event> {
    tap(w, HEAVY, 45)
}

#[test]
fn the_heavy_spends_life_and_three_light_hits_return_a_little_more() {
    let mut w = arena(SwordId::UltimaGota);
    w.player.hp = 60.0;
    dummy(&mut w, vec2(16.0, 0.0));
    heavy(&mut w);
    assert_eq!(w.player.hp, 52.0);
    assert_eq!((w.player.soul.drops, w.player.soul.owed), (3, 12.0));
    for n in 1..=4 {
        tap(&mut w, LIGHT, 22);
        let back = 12.0 * f32::min(n as f32, 3.0) / 3.0;
        assert!((w.player.hp - 52.0 - back).abs() < 0.01, "golpe {n}");
    }
    assert_eq!(w.player.soul.drops, 0);
}

#[test]
fn many_heavies_in_a_row_do_not_multiply_the_gain() {
    let mut w = arena(SwordId::UltimaGota);
    w.player.hp = 60.0;
    for _ in 0..3 {
        heavy(&mut w);
    }
    assert_eq!(w.player.hp, 36.0);
    dummy(&mut w, vec2(16.0, 0.0));
    for _ in 0..3 {
        tap(&mut w, LIGHT, 22);
    }
    assert!((w.player.hp - 64.0).abs() < 0.01, "{}", w.player.hp);
}

#[test]
fn blood_makes_the_heavy_stronger_and_missing_still_costs() {
    let strength = |hp: f32| {
        let mut w = arena_with(ClassId::Knight, SwordId::UltimaGota);
        w.player.hp = hp;
        dummy(&mut w, vec2(16.0, 0.0));
        let dealt = hits(&heavy(&mut w))[0];
        (dealt as f32, w.player.hp)
    };
    let (strong, _) = strength(125.0);
    // Com 8% ou menos o golpe é o comum, e a vida não muda.
    let (plain, left) = strength(10.0);
    assert_eq!(left, 10.0);
    assert!(
        (strong / plain - 2.6 / 1.8).abs() < 0.06,
        "{strong} {plain}"
    );

    let mut w = arena(SwordId::UltimaGota);
    heavy(&mut w);
    assert_eq!(w.player.hp, 92.0, "errar também gasta");
}

#[test]
fn the_debt_is_lost_after_five_seconds() {
    let mut w = arena(SwordId::UltimaGota);
    heavy(&mut w);
    run(&mut w, NONE, 300);
    assert_eq!((w.player.soul.drops, w.player.soul.owed), (0, 0.0));
    dummy(&mut w, vec2(16.0, 0.0));
    tap(&mut w, LIGHT, 22);
    assert_eq!(w.player.hp, 92.0);
}

#[test]
fn one_swing_returns_one_drop_and_other_swords_return_none() {
    let mut w = arena(SwordId::UltimaGota);
    heavy(&mut w);
    dummy(&mut w, vec2(16.0, -4.0));
    dummy(&mut w, vec2(16.0, 4.0));
    let events = tap(&mut w, LIGHT, 22);
    assert_eq!(hits(&events).len(), 2);
    assert_eq!(w.player.soul.drops, 2);

    w.player.equipped[0] = Some(SwordId::VentoRaso);
    tap(&mut w, LIGHT, 22);
    assert_eq!(w.player.soul.drops, 2);
}

#[test]
fn the_finisher_is_free_and_returns_the_whole_debt() {
    let mut w = arena(SwordId::UltimaGota);
    w.player.hp = 60.0;
    heavy(&mut w);
    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(24.0, 0.0));
    w.enemies[0].state = EnemyState::Stunned { left: 90 };
    let events = heavy(&mut w);
    assert!(events.iter().any(|e| matches!(e, Event::Finished { .. })));
    assert_eq!(w.player.hp, 64.0);
    assert_eq!(healed(&events), 12);
}

fn tide(hp: f32) -> World {
    let mut w = arena_with(ClassId::Knight, SwordId::UltimaGota);
    w.player.charges = 1;
    w.player.hp = hp;
    w
}

#[test]
fn the_tide_is_wide_and_heals_a_fifth_of_its_damage() {
    let mut w = tide(50.0);
    dummy(&mut w, vec2(60.0, 0.0));
    dummy(&mut w, vec2(60.0, 26.0));
    dummy(&mut w, vec2(60.0, -48.0));
    let events = tap(&mut w, TECHNIQUE, 70);
    let dealt = hits(&events);
    assert_eq!(dealt.len(), 2, "o de fora da onda escapa");
    let fifth = dealt.iter().sum::<i32>() as f32 * 0.2;
    assert!((w.player.hp - 50.0 - fifth).abs() < 0.01);
    assert!(w.waves.is_empty());
}

#[test]
fn one_tide_heals_at_most_fifteen_percent() {
    let mut w = tide(50.0);
    w.player.strength = 200;
    for n in 0..4 {
        dummy(&mut w, vec2(40.0 + n as f32 * 12.0, 0.0));
    }
    tap(&mut w, TECHNIQUE, 70);
    assert!((w.player.hp - 50.0 - 125.0 * 0.15).abs() < 0.01);

    let mut w = tide(124.0);
    dummy(&mut w, vec2(40.0, 0.0));
    tap(&mut w, TECHNIQUE, 70);
    assert_eq!(w.player.hp, 125.0, "nunca passa do máximo");
}

#[test]
fn a_tide_already_flying_does_not_wake_the_dead() {
    let mut w = tide(50.0);
    dummy(&mut w, vec2(80.0, 0.0));
    while w.waves.is_empty() {
        w.step(&TECHNIQUE);
    }
    w.player.hp = 1.0;
    striking_skeleton(&mut w, -1.0, 1);
    let events = run(&mut w, NONE, 40);
    assert!(events.contains(&Event::Died));
    assert_eq!((w.player.hp, healed(&events)), (0.0, 0));
}

#[test]
fn the_mastered_tide_heals_with_any_sword() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.gain_sword_xp(SwordId::UltimaGota, 10_000);
    assert!(w.player.pin_technique(Some(TechniqueId::MareRubra)));
    w.player.charges = 1;
    w.player.hp = 50.0;
    dummy(&mut w, vec2(40.0, 0.0));
    let events = run(&mut w, TECHNIQUE, 30);
    assert!(w.waves.iter().any(|w| w.kind == WaveKind::Tide));
    assert!(w.player.hp > 50.0 && healed(&events) > 0);
}

#[test]
fn akane_leaves_one_weapon_of_the_blood() {
    let mut w = inside(laminas_core::lands::Place::Palace, ClassId::Ronin, 1);
    w.flags.bragar = true;
    let fallen = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Akane);
    fallen.unwrap().hp = 0.0;
    let events = w.step(&NONE);
    let blades = armed(&events);
    assert_eq!(blades.len(), 1);
    assert!(events.contains(&Event::AkaneDefeated));
    assert!(!events.contains(&Event::BossDefeated), "sem tela final");
    assert!(w.claim_rewards().is_empty(), "não vem outra");
    let mut again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(again.claim_rewards().is_empty());
    assert_eq!(again.player.owned, w.player.owned);
    assert_eq!(again.tallies, w.tallies);
}

#[test]
fn who_beat_akane_when_her_sword_was_certain_receives_it_on_opening() {
    let mut w = game(ClassId::Knight, 1);
    use_marker(&mut w, Marker::Chest(0));
    beat_trial(&mut w);
    w.flags.akane = true;
    let hands = w.player.equipped;
    let mut old = from_text(&before_rarities(&to_text(&w)), data(), all_lands()).unwrap();
    assert!(!old.player.owned.contains(&SwordId::UltimaGota));
    let events = old.claim_rewards();
    assert_eq!(events, [Event::SwordFound(SwordId::UltimaGota)]);
    assert!(old.player.owned.contains(&SwordId::UltimaGota));
    assert_eq!(old.player.equipped, hands, "as mãos cheias não mudam");

    let mut other = game(ClassId::Knight, 1);
    assert!(other.claim_rewards().is_empty(), "só quem a venceu");
}
