//! Cada comparação mantém a mesma casa pequena dos dois lados.
mod common;

use common::*;
use laminas_core::ascent::Ascent::{self, *};
use laminas_core::data::{EnemyKind, SwordId::{self, *}};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind::{self, *}, Effect, Family, GearId, Slot};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{ticks, vec2};
use laminas_core::player::Action;
use laminas_core::save::{from_text, to_text};
use laminas_core::stats::Source;
use laminas_core::tree::Pillar;
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

#[track_caller]
fn close(actual: f32, want: f32) {
    assert!((actual - want).abs() < 0.015, "{actual} != {want}");
}

fn learn(w: &mut World, ascent: Ascent, branch: usize, on: bool) {
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(ascent));
    assert!(w.take_deed(branch));
    if on {
        assert!(w.take_deed(branch));
    }
}

fn fighter(ascent: Ascent, branch: usize, on: bool, sword: SwordId) -> World {
    let mut w = arena_with(ascent.class(), sword);
    learn(&mut w, ascent, branch, on);
    w.player.hp = w.player.max_hp;
    w
}

fn forget(w: &mut World) {
    w.player.workshop.fragments = 100;
    assert!(w.change_ascent());
}

fn arm(w: &mut World, slot: usize, sword: SwordId, kind: AffixKind, value: u32) -> GearId {
    let mut g = w.roll_gear(Item::Weapon(sword), Rarity::Common);
    g.affixes = vec![Affix { kind, value, tier: 1 }];
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.player.equip_gear(slot, id));
    id
}

fn glove(w: &mut World) {
    let mut g = w.roll_gear(Item::Wear(Slot::Glove, Family::Wanderer), Rarity::Common);
    g.ethereal = true;
    g.affixes.clear();
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.wear(id));
}

fn light(w: &mut World) -> i32 {
    dummy(w, vec2(16.0, 0.0));
    let damage = hits(&tap(w, LIGHT, 45));
    w.enemies.clear();
    assert_eq!(damage.len(), 1);
    damage[0]
}

fn hurt(w: &mut World) -> f32 {
    striking_skeleton(w, 1.0, 1);
    let before = w.player.pool();
    w.step(&NONE);
    w.enemies.clear();
    before - w.player.pool()
}

fn echoes(events: &[Event]) -> Vec<(u32, i32)> {
    events.iter().filter_map(|e| match e {
        Event::Echo { id, amount, echo: Echo::Relic, .. } => Some((*id, *amount)),
        _ => None,
    }).collect()
}

#[test]
fn endless_blade_stops_at_fifteen_and_shrinks_on_refund() {
    for (on, cap) in [(false, 10), (true, 15)] {
        let mut w = fighter(Duelist, 0, on, VentoRaso);
        w.player.streak = 9;
        for n in 10..=16 {
            light(&mut w);
            assert_eq!(w.player.streak, n.min(cap));
        }
        assert_eq!(light(&mut w), if on { 16 } else { 14 });
        forget(&mut w);
        assert_eq!(w.player.streak, 10);
    }
}

#[test]
fn calm_needs_the_actual_streak_limit() {
    for (on, extended, streak, want) in [
        (false, false, 10, 140), (true, false, 9, 136), (true, false, 10, 154),
        (true, true, 10, 140), (true, true, 15, 176),
    ] {
        let mut w = fighter(Duelist, 3, on, VentoRaso);
        if extended {
            assert!(w.take_deed(0) && w.take_deed(0));
        }
        w.player.level = 126;
        w.player.streak = streak;
        assert_eq!(light(&mut w), (want as f32 * 1.1).round() as i32);
    }
}

#[test]
fn first_cut_is_per_enemy_and_a_block_does_not_spend_it() {
    for on in [false, true] {
        let mut w = fighter(Duelist, 1, on, VentoRaso);
        dummy(&mut w, vec2(16.0, 0.0));
        let mut blocked = false;
        for t in 0..36 {
            w.enemies[0].guarding = true;
            w.enemies[0].dir = vec2(-1.0, 0.0);
            let events = w.step(if t == 0 { &LIGHT } else { &NONE });
            blocked |= events.iter().any(|e| matches!(e, Event::EnemyBlocked { .. }));
        }
        assert!(blocked);
        w.enemies[0].guarding = false;
        assert_eq!(hits(&tap(&mut w, LIGHT, 36)), [if on { 20 } else { 10 }]);
        w.enemies[0].pos = w.player.pos + vec2(16.0, -7.0);
        dummy(&mut w, vec2(16.0, 7.0));
        assert_eq!(hits(&tap(&mut w, LIGHT, 36)), [10, if on { 21 } else { 10 }]);
    }
}

#[test]
fn first_cut_stays_on_the_attack_and_never_overrides_sure_blow() {
    for sure in [false, true] {
        let mut w = fighter(Duelist, 1, true, VentoRaso);
        if sure {
            w.player.points = 39;
            let id = w.data.tree.pillar_node(Pillar::SureBlow);
            w.take_node(id).unwrap();
        }
        dummy(&mut w, vec2(14.0, 0.0));
        w.step(&LIGHT);
        forget(&mut w);
        let events = run(&mut w, NONE, 40);
        assert!(events.iter().any(|e| matches!(e, Event::Hit { crit, .. } if *crit != sure)));
    }
}

#[test]
fn riposte_returns_stamina_once_and_boosts_only_the_counter() {
    for on in [false, true] {
        let mut w = fighter(Duelist, 2, on, VentoRaso);
        w.player.stamina = 30.0;
        striking_skeleton(&mut w, 1.0, 1);
        let events = w.step(&GUARD);
        assert_eq!(hits(&events), [if on { 23 } else { 16 }]);
        close(w.player.stamina, 30.0 + 35.0 / 60.0 + if on { 15.0 } else { 0.0 });
        w.enemies.clear();
        run(&mut w, NONE, 45);
        assert_eq!(light(&mut w), 11);
    }
}

#[test]
fn live_swap_lasts_four_seconds_and_the_attack_keeps_it() {
    for (on, delay, want) in [(false, 0, 10), (true, 0, 12), (true, 238, 12), (true, 239, 10)] {
        let mut w = fighter(Wanderer, 0, on, Agulha);
        arm(&mut w, 1, VentoRaso, Edge, 0);
        w.step(&SWAP);
        run(&mut w, NONE, delay);
        assert_eq!(light(&mut w), want);
    }
}

#[test]
fn two_memories_counts_each_piece_once_in_battle_and_sources() {
    for on in [false, true] {
        let mut w = fighter(Wanderer, 1, on, VentoRaso);
        let a = arm(&mut w, 0, VentoRaso, Edge, 100);
        let b = arm(&mut w, 1, Agulha, Edge, 400);
        let half = if on { 0.2 } else { 0.0 };
        close(w.player.stat(Edge), 0.18 + half);
        let parts = w.player.sources(Edge, &w.data);
        assert!(parts.contains(&(Source::Affix(a), 0.1)));
        assert_eq!(parts.contains(&(Source::Affix(b), 0.2)), on);
        close(parts.iter().map(|p| p.1).sum(), w.player.stat_raw(Edge));
        close(w.player.stat_of(Agulha, Edge), if on { 0.53 } else { 0.48 });
        assert_eq!(light(&mut w), if on { 14 } else { 12 });
        w.step(&SWAP);
        close(w.player.stat(Edge), if on { 0.53 } else { 0.48 });
    }
}

#[test]
fn passing_cut_pays_once_only_on_contact() {
    for (on, targets, extra) in [(false, 2, 0.0), (true, 0, 0.0), (true, 2, 12.0)] {
        let mut w = fighter(Wanderer, 2, on, Agulha);
        arm(&mut w, 1, VentoRaso, Edge, 0);
        w.player.since_hit = 0;
        w.player.mana = 0.0;
        for y in [-7.0, 7.0].into_iter().take(targets) {
            dummy(&mut w, vec2(14.0, y));
        }
        let events = tap(&mut w, SWAP, 30);
        assert_eq!(hits(&events).len(), targets);
        let normal = if targets == 0 { 0.0 } else { 3.0 * 1.12 };
        close(w.player.mana, regen(31) + normal + extra);
    }
}

#[test]
fn firm_step_keeps_half_of_the_streak() {
    for (on, start, left) in [(false, 8, 0), (true, 8, 4), (true, 7, 3), (true, 1, 0)] {
        let mut w = fighter(Wanderer, 3, on, VentoRaso);
        w.player.streak = start;
        close(hurt(&mut w), 24.0);
        assert_eq!(w.player.streak, left);
    }
}

#[test]
fn shut_door_halves_the_cost_and_still_requires_stamina() {
    for (on, cost) in [(false, 15.0), (true, 7.5)] {
        let mut w = fighter(Bulwark, 0, on, QuebraMuro);
        striking_skeleton(&mut w, 1.0, 1);
        assert!(w.step(&GUARD).contains(&Event::Blocked));
        close(w.player.max_stamina - w.player.stamina, cost);
        w.player.stamina = 1.0;
        striking_skeleton(&mut w, 1.0, 1);
        assert!(!w.step(&GUARD).contains(&Event::Blocked));
    }
}

#[test]
fn held_weight_is_capped_and_spent_by_the_heavy() {
    for (on, cap, amount) in [(false, 3, 74), (true, 5, 99)] {
        let mut w = fighter(Bulwark, 1, on, QuebraMuro);
        for i in 1..=6 {
            w.player.stamina = 100.0;
            striking_skeleton(&mut w, 1.0, 1);
            assert!(w.step(&GUARD).contains(&Event::Blocked));
            w.enemies.clear();
            assert_eq!(w.player.impacts, i.min(cap));
        }
        run(&mut w, NONE, 20);
        dummy(&mut w, vec2(16.0, 0.0));
        assert_eq!(hits(&tap(&mut w, HEAVY, 80)), [amount]);
        assert_eq!(w.player.impacts, 0);
    }
}

#[test]
fn steel_thorns_hurt_only_the_attacker_and_give_no_mana() {
    for on in [false, true] {
        let mut w = fighter(Bulwark, 2, on, QuebraMuro);
        dummy(&mut w, vec2(0.0, 22.0));
        striking_skeleton(&mut w, 1.0, 1);
        let id = w.enemies[1].id;
        drain(&mut w);
        let events = w.step(&GUARD);
        assert!(events.contains(&Event::Blocked));
        assert_eq!(echoes(&events), if on { vec![(id, 13)] } else { vec![] });
        assert!(hits(&events).is_empty());
        close(w.player.mana, regen(1));
        assert_eq!(w.player.impacts, 1);
    }
}

#[test]
fn steel_thorns_find_the_archer_who_fired() {
    let mut w = fighter(Bulwark, 2, true, QuebraMuro);
    let i = dummy_of(&mut w, EnemyKind::Acolyte, vec2(64.0, 0.0));
    let id = w.enemies[i].id;
    w.enemies[i].state = EnemyState::Windup { left: 1 };
    dummy(&mut w, vec2(0.0, 20.0));
    let events = run(&mut w, GUARD, 26);
    assert!(events.contains(&Event::Blocked));
    assert_eq!(echoes(&events), [(id, 13)]);
}

#[test]
fn living_stone_needs_a_parry_and_expires_after_three_seconds() {
    for (on, delay, want) in [(false, 20, 24.0), (true, 179, 18.0), (true, 180, 24.0)] {
        let mut w = fighter(Bulwark, 3, on, Agulha);
        striking_skeleton(&mut w, 1.0, 1);
        assert!(w.step(&GUARD).contains(&Event::Parried));
        w.enemies.clear();
        run(&mut w, NONE, delay);
        close(hurt(&mut w), want);
    }
}

#[test]
fn returning_light_restores_after_the_chip_and_never_overfills() {
    for (sword, chip) in [(Agulha, 0.0), (QuebraMuro, 4.8)] {
        for on in [false, true] {
            let mut w = fighter(Paladin, 0, on, sword);
            w.player.max_ward = 100.0;
            w.player.ward = 50.0;
            striking_skeleton(&mut w, 1.0, 1);
            let events = w.step(&GUARD);
            assert!(events.contains(&Event::Parried) || events.contains(&Event::Blocked));
            close(w.player.ward, 50.25 - chip + if on { 8.0 } else { 0.0 });
            w.enemies.clear();
            run(&mut w, NONE, 30);
            w.player.ward = 100.0;
            striking_skeleton(&mut w, 1.0, 1);
            w.step(&GUARD);
            close(w.player.ward, if on { 100.0 } else { 100.0 - chip });
        }
    }
}

#[test]
fn vigil_halves_only_the_wait() {
    for (on, wait) in [(false, 360), (true, 180)] {
        let mut w = fighter(Paladin, 1, on, Agulha);
        w.player.max_ward = 100.0;
        w.player.ward = 100.0;
        hurt(&mut w);
        assert_eq!(w.player.ward_waits(), wait);
        run(&mut w, NONE, wait - 1);
        close(w.player.ward, 76.0);
        assert!(w.step(&NONE).contains(&Event::WardRising));
        close(w.player.ward, 76.25);
    }
}

#[test]
fn judgment_requires_a_real_full_ward_at_attack_start() {
    for (on, max, now, want) in [
        (false, 10.0, 10.0, 10), (true, 0.0, 0.0, 10),
        (true, 10.0, 9.9, 10), (true, 10.0, 10.0, 12),
    ] {
        let mut w = fighter(Paladin, 2, on, VentoRaso);
        (w.player.max_ward, w.player.ward) = (max, now);
        assert_eq!(light(&mut w), want);
    }
}

#[test]
fn mantle_adds_ward_even_without_gear_and_never_heals() {
    for ethereal in [false, true] {
        let mut w = fighter(Paladin, 3, false, VentoRaso);
        if ethereal {
            glove(&mut w);
        }
        let (life, old) = (w.player.max_hp, w.player.max_ward);
        w.player.hp = 8.0;
        assert!(w.take_deed(3));
        close(w.player.max_hp, life);
        close(w.player.max_ward, old + life * 0.1);
        close(w.player.ward, 0.0);
        close(w.player.hp, 8.0);
        w.player.hp = life;
        w.player.ward = w.player.max_ward;
        hurt(&mut w);
        close(w.player.hp, life - (24.0 - old - life * 0.1).max(0.0));
        forget(&mut w);
        assert!(w.player.ward <= w.player.max_ward);
    }
}

#[test]
fn red_fury_scales_to_half_and_stops_there() {
    for (on, part, want) in [
        (false, 0.5, 163), (true, 1.0, 119), (true, 0.75, 154),
        (true, 0.5, 190), (true, 0.1, 190),
    ] {
        let mut w = fighter(Bloodletter, 0, on, VentoRaso);
        w.player.level = 126;
        w.player.hp = w.player.max_hp * part;
        assert_eq!(light(&mut w), want);
    }
}

#[test]
fn feast_heals_per_kill_and_never_on_a_surviving_enemy() {
    for on in [false, true] {
        let mut w = fighter(Bloodletter, 1, on, VentoRaso);
        w.player.hp = 10.0;
        light(&mut w);
        close(w.player.hp, 10.0);
        dummy(&mut w, vec2(16.0, 0.0));
        w.enemies[0].hp = 1.0;
        tap(&mut w, LIGHT, 35);
        let share = if on { 0.08 } else { 0.02 };
        close(w.player.hp, 10.0 + w.player.max_hp * share);
        close(w.player.stat(Thirst), share);
        let parts = w.player.sources(Thirst, &w.data);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].0, Source::Ascent);
        close(parts[0].1, share);
    }
}

#[test]
fn open_wound_doubles_the_heal_only_below_half() {
    for (on, part, life) in [(false, 0.4, 0.02), (true, 0.5, 0.02), (true, 0.49, 0.04)] {
        let mut w = fighter(Bloodletter, 2, on, VentoRaso);
        arm(&mut w, 0, VentoRaso, LifeHit, 20);
        let before = w.player.max_hp * part;
        w.player.hp = before;
        light(&mut w);
        close(w.player.hp - before, w.player.max_hp * life * 0.3);
    }
}

#[test]
fn not_today_saves_once_for_two_seconds() {
    for on in [false, true] {
        let mut w = fighter(Bloodletter, 3, on, VentoRaso);
        w.player.hp = 4.0;
        hurt(&mut w);
        assert_eq!(w.player.alive(), on);
        if on {
            close(w.player.hp, 1.0);
            run(&mut w, NONE, ticks(2.0) - 2);
            hurt(&mut w);
            assert!(w.player.alive());
            hurt(&mut w);
            assert!(!w.player.alive());
        }
    }
}

#[test]
fn not_today_and_second_chance_are_spent_separately_and_saved_until_rest() {
    let mut w = game(Bloodletter.class(), 1);
    w.flags.bragar = true;
    learn(&mut w, Bloodletter, 3, true);
    let mut g = w.roll_gear(Item::Amulet(CharmKind::Scale), Rarity::Mythic);
    g.affixes.clear();
    g.effect = Some(Effect::SecondChance);
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.wear(id));
    for alive in [true, true, false] {
        w.enemies.clear();
        w.player.hp = 1.0;
        hurt(&mut w);
        assert_eq!(w.player.alive(), alive);
        if alive {
            w = from_text(&to_text(&w), data(), all_lands()).unwrap();
        }
    }
    run(&mut w, NONE, 200);
    assert!(w.player.alive());
    for _ in 0..2 {
        w.player.hp = 1.0;
        hurt(&mut w);
        assert!(w.player.alive());
        run(&mut w, NONE, 130);
        assert!(use_marker(&mut w, Marker::Campfire(0)).contains(&Event::Rested));
    }
}

#[test]
fn earthquake_only_splashes_nearby_others_once() {
    for (on, attack) in [(false, HEAVY), (true, LIGHT), (true, HEAVY)] {
        let mut w = fighter(Colossus, 0, on, VentoRaso);
        dummy(&mut w, vec2(18.0, 0.0));
        dummy(&mut w, vec2(18.0, 39.0));
        dummy(&mut w, vec2(18.0, -41.0));
        let near = w.enemies[1].id;
        let since = drain(&mut w);
        let events = tap(&mut w, attack, 60);
        let direct = hits(&events);
        assert_eq!(direct.len(), 1);
        let want = (direct[0] as f32 * 0.4).round() as i32;
        if on && attack.heavy {
            assert_eq!(echoes(&events), [(near, want)]);
        } else {
            assert!(echoes(&events).is_empty());
        }
        close(paid(&w, since), 1.0);
    }
}

#[test]
fn bone_breaker_multiplies_the_broken_posture_bonus() {
    for (on, broken, want) in [(false, true, 15), (true, false, 10), (true, true, 19)] {
        let mut w = fighter(Colossus, 1, on, VentoRaso);
        dummy(&mut w, vec2(16.0, 0.0));
        if broken {
            w.enemies[0].state = EnemyState::Stunned { left: 100 };
        }
        assert_eq!(hits(&tap(&mut w, LIGHT, 40)), [want]);
    }
}

#[test]
fn unshakable_keeps_charging_or_swinging_but_still_takes_damage() {
    for (on, attack, endures) in [(false, HEAVY, false), (true, LIGHT, false), (true, HEAVY, true)] {
        for sword in [VentoRaso, Agulha] {
            let mut w = fighter(Colossus, 2, on, sword);
            let hp = w.player.hp;
            striking_skeleton(&mut w, 1.0, 1);
            let events = w.step(&attack);
            close(hp - w.player.hp, 24.0 * 0.98);
            assert_eq!(matches!(w.player.action, Action::Hurt { .. }), !endures);
            assert_eq!(events.iter().any(|e| matches!(e, Event::Endured { .. })), endures);
            assert_eq!(!hits(&run(&mut w, NONE, 60)).is_empty(), endures);
        }
    }
}

#[test]
fn giant_multiplies_life_and_posture_after_the_small_nodes() {
    for on in [false, true] {
        let mut w = fighter(Colossus, 3, on, VentoRaso);
        assert!(w.take_deed(1));
        let more = if on { 1.1 } else { 1.0 };
        close(w.player.max_hp, w.data.class(Colossus.class()).base_hp * 1.06 * more);
        dummy(&mut w, vec2(15.0, 0.0));
        tap(&mut w, LIGHT, 35);
        close(100_000.0 - w.enemies[0].posture, 8.0 * 1.16 * more);
        forget(&mut w);
        close(w.player.max_hp, w.data.class(Colossus.class()).base_hp);
        assert!(w.player.hp <= w.player.max_hp);
    }
}

#[test]
fn a_pulse_does_not_spend_first_cut_and_a_previous_landing_does() {
    let mut w = fighter(Duelist, 1, true, VentoRaso);
    dummy(&mut w, vec2(14.0, 0.0));
    w.enemies[0].burning = 1;
    let events = w.step(&NONE);
    assert!(events.iter().any(|e| matches!(e, Event::Echo { echo: Echo::Ember, .. })));
    assert_eq!(hits(&tap(&mut w, LIGHT, 36)), [20]);

    let mut w = fighter(Duelist, 1, false, VentoRaso);
    dummy(&mut w, vec2(14.0, 0.0));
    assert_eq!(hits(&tap(&mut w, LIGHT, 36)), [10]);
    assert!(w.take_deed(1));
    w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
    assert_eq!(hits(&tap(&mut w, LIGHT, 36)), [10]);
}

#[test]
fn earthquake_does_not_cross_walls() {
    let mut w = fighter(Colossus, 0, true, VentoRaso);
    w.map = laminas_core::map::Map::parse(&["#.........#........#"; 11].join("\n")).unwrap();
    w.player.pos = vec2(134.0, 88.0);
    dummy(&mut w, vec2(16.0, 0.0));
    dummy(&mut w, vec2(48.0, 0.0));
    assert!(!w.map.clear(w.enemies[0].pos, w.enemies[1].pos));
    let events = tap(&mut w, HEAVY, 60);
    assert_eq!(hits(&events).len(), 1);
    assert!(echoes(&events).is_empty());
    close(w.enemies[1].hp, 100_000.0);
}

#[test]
fn earthquake_kills_give_experience_without_feeding_the_player() {
    let mut w = fighter(Colossus, 0, true, VentoRaso);
    arm(&mut w, 0, VentoRaso, Thirst, 100);
    w.player.hp = 50.0;
    dummy(&mut w, vec2(16.0, 0.0));
    dummy(&mut w, vec2(16.0, 33.0));
    w.enemies[1].hp = 1.0;
    let events = tap(&mut w, HEAVY, 60);
    assert_eq!(echoes(&events).len(), 1);
    assert_eq!(w.enemies.len(), 1);
    assert_eq!(w.player.xp, 12);
    close(w.player.hp, 50.0);
}

#[test]
fn no_extra_charge_of_not_today_by_switching_ascendancies() {
    let mut w = fighter(Bloodletter, 3, true, VentoRaso);
    w.player.hp = 1.0;
    hurt(&mut w);
    assert!(w.player.alive());
    forget(&mut w);
    learn(&mut w, Bloodletter, 3, true);
    run(&mut w, NONE, 130);
    hurt(&mut w);
    assert!(!w.player.alive());
}

#[test]
fn rest_and_load_clear_stone_and_impacts() {
    let mut w = game(Bulwark.class(), 1);
    w.flags.bragar = true;
    learn(&mut w, Bulwark, 3, true);
    arm(&mut w, 0, Agulha, Edge, 30);
    w.player.facing = laminas_core::math::Dir8::Right;
    striking_skeleton(&mut w, 1.0, 1);
    assert!(w.step(&GUARD).contains(&Event::Parried));
    w.enemies.clear();
    assert_eq!(w.player.impacts, 1);
    let mut back = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(use_marker(&mut w, Marker::Campfire(0)).contains(&Event::Rested));
    for world in [&mut w, &mut back] {
        assert_eq!(world.player.impacts, 0);
        close(hurt(world), 24.0);
    }
}

#[test]
fn shut_door_also_lowers_the_minimum_for_the_staff_barrier() {
    for on in [false, true] {
        let mut w = fighter(Bulwark, 0, on, VelaDeOsso);
        w.player.stamina = 10.0;
        striking_skeleton(&mut w, 1.0, 1);
        let events = w.step(&GUARD);
        assert_eq!(events.contains(&Event::Blocked), on);
    }
}

#[test]
fn the_fifteenth_hit_and_calm_stay_on_a_swing_after_a_refund() {
    let mut w = fighter(Duelist, 0, true, VentoRaso);
    assert!(w.take_deed(3) && w.take_deed(3));
    w.player.streak = 15;
    dummy(&mut w, vec2(16.0, 0.0));
    w.step(&LIGHT);
    forget(&mut w);
    assert_eq!(w.player.streak, 10);
    assert_eq!(hits(&run(&mut w, NONE, 40)), [18]);
}

#[test]
fn live_swap_and_streak_end_on_rest_or_load() {
    let mut w = game(Wanderer.class(), 1);
    w.flags.bragar = true;
    learn(&mut w, Wanderer, 0, true);
    arm(&mut w, 1, Agulha, Edge, 30);
    w.step(&SWAP);
    w.step(&SWAP);
    w.player.streak = 5;
    let mut back = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(use_marker(&mut w, Marker::Campfire(0)).contains(&Event::Rested));
    for world in [&mut w, &mut back] {
        assert_eq!(world.player.streak, 0);
        world.player.facing = laminas_core::math::Dir8::Right;
        let base = world.data.sword(VentoRaso).base;
        assert_eq!(light(world), base.round() as i32);
    }
}
