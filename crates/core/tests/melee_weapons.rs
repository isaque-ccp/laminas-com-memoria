//! Como as Duas Irmãs, o Caminho Longo e as Mãos Vazias lutam, casa por casa da tabela "As armas".
//! As espadas são as redondas dos testes: adagas e punhos batem 8, o bastão, 10.

mod common;

use common::*;
use laminas_core::branch::Branch;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::field::WaveKind;
use laminas_core::input::Input;
use laminas_core::lands::{Lands, Place};
use laminas_core::map::Map;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move, Phase};
use laminas_core::skill::SkillId;
use laminas_core::soul::{MAX_HEAT, MAX_PACE};
use laminas_core::world::{Event, World};

const DAGGERS: SwordId = SwordId::DuasIrmas;
const POLE: SwordId = SwordId::CaminhoLongo;
const FISTS: SwordId = SwordId::MaosVazias;
const FULL: f32 = 100_000.0;

/// O Cavaleiro, que não ganha dano por acertar seguido como o Ronin.
fn with(sword: SwordId) -> World {
    arena_with(ClassId::Knight, sword)
}

fn taken(w: &World, n: usize) -> f32 {
    FULL - w.enemies[n].hp
}

fn attack_of(w: &World) -> Option<(Move, Phase, u32)> {
    match &w.player.action {
        Action::Attack(a) => Some((a.mv, a.phase(), a.total)),
        _ => None,
    }
}

fn past_windup(w: &mut World, n: u8, events: &mut Vec<Event>) {
    for _ in 0..90 {
        if matches!(attack_of(w), Some((Move::Light(m), p, _)) if m == n && p != Phase::Windup) {
            return;
        }
        events.extend(w.step(&NONE));
    }
    panic!("o leve {n} não saiu: {:?}", w.player.action);
}

/// `lights` golpes leves e um toque no pesado.
fn combo(w: &mut World, lights: u8) -> Vec<Event> {
    let mut events = w.step(&LIGHT);
    for n in 1..lights {
        past_windup(w, n, &mut events);
        events.extend(w.step(&LIGHT));
    }
    past_windup(w, lights, &mut events);
    events.extend(w.step(&HEAVY));
    events.extend(run(w, NONE, 90));
    events
}

fn daggers_flying(w: &World) -> usize {
    let flying = |k: WaveKind| k == WaveKind::Dagger;
    w.waves.iter().filter(|v| flying(v.kind)).count()
}

/// Joga a adaga e anda até ela estar no ar.
fn throw(w: &mut World) -> Vec<Event> {
    let mut events = w.step(&HEAVY);
    for _ in 0..30 {
        if w.player.dagger_out() {
            return events;
        }
        events.extend(w.step(&NONE));
    }
    panic!("a adaga não saiu: {:?}", w.player.action);
}

/// Uma sala grande, com o jogador no meio.
fn hall(sword: SwordId) -> World {
    let row = |fill: char| format!("#{}#", fill.to_string().repeat(38));
    let mut rows = vec!["#".repeat(40)];
    rows.extend((0..18).map(|_| row('.')));
    rows.push("#".repeat(40));
    let lands = Lands::from(Map::parse(&rows.join("\n")).unwrap());
    let mut w = World::new_game(data(), lands, ClassId::Knight, 1);
    assert!(w.choose_starter(SwordId::VentoRaso));
    wield(&mut w, sword, laminas_core::loot::Rarity::Common);
    w.data = arena(sword).data;
    w.player.facing = Dir8::Right;
    w.player.pos = vec2(100.0, 160.0);
    w.enemies.clear();
    w
}

// Duas Irmãs.

#[test]
fn a_dagger_light_is_two_half_cuts_that_count_as_one_hit() {
    let mut w = with(DAGGERS);
    dummy(&mut w, vec2(14.0, 0.0));
    let since = drain(&mut w);
    let events = tap(&mut w, LIGHT, 40);
    assert_eq!(hits(&events), [5, 5]);
    assert_eq!(paid(&w, since), 1.0);
    // O terceiro leve bate mais, nos dois cortes.
    let mut w = with(DAGGERS);
    dummy(&mut w, vec2(14.0, 0.0));
    let since = drain(&mut w);
    let mut events = w.step(&LIGHT);
    for n in 1..3 {
        past_windup(&mut w, n, &mut events);
        events.extend(w.step(&LIGHT));
    }
    events.extend(run(&mut w, NONE, 60));
    assert_eq!(hits(&events), [5, 5, 5, 5, 7, 7]);
    assert_eq!(paid(&w, since), 3.0);
}

#[test]
fn the_edge_of_a_perfect_dodge_sharpens_both_cuts() {
    let mut w = with(DAGGERS);
    dummy(&mut w, vec2(14.0, 0.0));
    w.player.focus = 100;
    assert_eq!(hits(&tap(&mut w, LIGHT, 40)), [7, 7]);
}

#[test]
fn the_daggers_reach_short() {
    let mut w = with(DAGGERS);
    let n = dummy(&mut w, vec2(34.0, 0.0));
    tap(&mut w, LIGHT, 40);
    assert_eq!(taken(&w, n), 0.0);
}

#[test]
fn the_heavy_throws_one_dagger_that_stops_at_the_first_target_and_cuts_again_coming_back() {
    let mut w = hall(DAGGERS);
    let near = dummy(&mut w, vec2(60.0, 0.0));
    let far = dummy(&mut w, vec2(90.0, 0.0));
    let since = drain(&mut w);
    let mut events = throw(&mut w);
    assert_eq!(daggers_flying(&w), 1);
    events.extend(run(&mut w, NONE, 90));
    assert_eq!(taken(&w, far), 0.0, "ela não atravessa");
    assert_eq!(hits(&events).len(), 2, "ida e volta");
    assert!(taken(&w, near) > 0.0);
    assert!(events.iter().any(|e| matches!(e, Event::Thrown { .. })));
    assert!(events.iter().any(|e| matches!(e, Event::Caught { .. })));
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
    // Uma vez só pelo arremesso.
    assert_eq!(paid(&w, since), 1.0);
}

#[test]
fn the_thrown_dagger_flies_about_110_pixels() {
    for (far, hit) in [(108.0, true), (135.0, false)] {
        let mut w = hall(DAGGERS);
        let n = dummy(&mut w, vec2(far, 0.0));
        throw(&mut w);
        run(&mut w, NONE, 90);
        assert_eq!(taken(&w, n) > 0.0, hit, "a {far} px");
        assert!(!w.player.dagger_out());
    }
}

#[test]
fn with_one_dagger_out_a_light_cuts_once_and_there_is_no_second_throw() {
    let mut w = hall(DAGGERS);
    let n = dummy(&mut w, vec2(-14.0, 0.0));
    throw(&mut w);
    run(&mut w, NONE, 12);
    assert!(w.player.dagger_out());
    w.player.facing = Dir8::Left;
    let events = tap(&mut w, LIGHT, 12);
    assert_eq!(hits(&events), [5]);
    assert!(taken(&w, n) == 5.0);
}

#[test]
fn a_heavy_with_one_dagger_out_is_a_cut_with_the_other() {
    let mut w = hall(DAGGERS);
    // O alvo está atrás, e a atirada vai para o outro lado.
    dummy(&mut w, vec2(-14.0, 0.0));
    throw(&mut w);
    run(&mut w, NONE, 8);
    assert!(w.player.dagger_out());
    w.player.action = Action::Free;
    w.player.facing = Dir8::Left;
    let events = tap(&mut w, HEAVY, 14);
    assert_eq!(hits(&events), [7]);
    assert!(!events.iter().any(|e| matches!(e, Event::Thrown { .. })));
}

#[test]
fn the_thrown_dagger_always_comes_back() {
    // Sozinha, contra a parede.
    let mut w = hall(DAGGERS);
    w.player.pos = vec2(40.0, 160.0);
    w.player.facing = Dir8::Left;
    throw(&mut w);
    run(&mut w, NONE, 90);
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
    // Trocar de arma.
    let mut w = hall(DAGGERS);
    assert!(w.player.equip(1, SwordId::VentoRaso));
    w.player.active = 0;
    throw(&mut w);
    run(&mut w, NONE, 6);
    w.player.action = Action::Free;
    w.step(&SWAP);
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
    // Cair.
    let mut w = hall(DAGGERS);
    throw(&mut w);
    w.player.action = Action::Free;
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, NONE, 3);
    assert!(!w.player.alive());
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
    // Mudar de mapa.
    let mut w = game(ClassId::Knight, 1);
    wield(&mut w, DAGGERS, laminas_core::loot::Rarity::Common);
    throw(&mut w);
    let mut events = Vec::new();
    w.map.open_all();
    w.travel(Place::Forest, &mut events);
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
}

#[test]
fn resting_puts_the_dagger_back_in_the_hand() {
    let mut w = game(ClassId::Knight, 1);
    wield(&mut w, DAGGERS, laminas_core::loot::Rarity::Common);
    throw(&mut w);
    w.player.action = Action::Free;
    let events = use_marker(&mut w, laminas_core::map::Marker::Campfire(0));
    assert!(events.contains(&Event::Rested));
    assert!(!w.player.dagger_out() && daggers_flying(&w) == 0);
}

#[test]
fn each_dodge_sharpens_and_the_next_light_strikes_twice_as_many_times() {
    let mut w = with(DAGGERS);
    dummy(&mut w, vec2(14.0, 0.0));
    let home = w.player.pos;
    tap(&mut w, DODGE_RIGHT, 30);
    assert!(w.player.honed());
    w.player.pos = home;
    w.player.facing = Dir8::Right;
    let since = drain(&mut w);
    let events = tap(&mut w, LIGHT, 40);
    assert_eq!(hits(&events), [5, 5, 5, 5]);
    assert!(!w.player.honed());
    assert_eq!(paid(&w, since), 1.0);
    w.player.action = Action::Free;
    w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
    assert_eq!(hits(&tap(&mut w, LIGHT, 40)).len(), 2);
}

#[test]
fn the_vault_lands_behind_the_target_and_respects_walls() {
    let mut w = hall(DAGGERS);
    let n = dummy(&mut w, vec2(18.0, 0.0));
    let at = w.enemies[n].pos;
    let events = combo(&mut w, 1);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::Vault))));
    assert!(w.player.pos.x > w.enemies[n].pos.x, "{:?} {at:?}", w.player.pos);
    assert_eq!(w.player.facing, Dir8::Left, "cai olhando para o alvo");
    assert!(taken(&w, n) > 8.0);
    let mut w = hall(DAGGERS);
    w.player.pos = vec2(600.0, 160.0);
    dummy(&mut w, vec2(18.0, 0.0));
    combo(&mut w, 1);
    assert!(!w.map.solid_at(w.player.pos));
    assert!(w.player.pos.x < 39.0 * 16.0);
}

#[test]
fn the_dagger_spin_cuts_all_around_with_both_blades() {
    let mut w = with(DAGGERS);
    let front = dummy(&mut w, vec2(15.0, 0.0));
    let back = dummy(&mut w, vec2(-18.0, 0.0));
    let events = combo(&mut w, 2);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::Whirl))));
    assert!(taken(&w, front) > 0.0);
    assert_eq!(taken(&w, back), 16.0, "duas lâminas de 8");
}

#[test]
fn daggers_and_fists_parry_only_in_time() {
    for sword in [DAGGERS, FISTS] {
        for (wait, parried) in [(3, true), (20, false)] {
            let mut w = with(sword);
            striking_skeleton(&mut w, 1.0, wait);
            w.step(&GUARD);
            let events = run(&mut w, NONE, 30);
            assert_eq!(events.contains(&Event::Parried), parried, "{sword:?} {wait}");
        }
    }
}

// Caminho Longo.

#[test]
fn the_pole_sweeps_wide_at_medium_range() {
    let mut w = with(POLE);
    let ahead = dummy(&mut w, vec2(36.0, 0.0));
    let aside = dummy(&mut w, vec2(8.0, 30.0));
    let far = dummy(&mut w, vec2(60.0, 0.0));
    tap(&mut w, LIGHT, 40);
    assert!(taken(&w, ahead) > 0.0 && taken(&w, aside) > 0.0);
    assert_eq!(taken(&w, far), 0.0);
}

#[test]
fn the_pole_heavy_is_an_overhead_strike_that_breaks_posture() {
    let mut w = with(POLE);
    let ahead = dummy(&mut w, vec2(30.0, 0.0));
    let aside = dummy(&mut w, vec2(0.0, 30.0));
    tap(&mut w, HEAVY, 60);
    assert_eq!((taken(&w, ahead), taken(&w, aside)), (18.0, 0.0));
    assert_eq!(FULL - w.enemies[ahead].posture, 33.0);
}

#[test]
fn the_pole_vault_jumps_ahead_and_lands_with_a_hit() {
    let mut w = hall(POLE);
    let n = dummy(&mut w, vec2(70.0, 0.0));
    let start = w.player.pos.x;
    let events = combo(&mut w, 1);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::PoleVault))));
    assert!(w.player.pos.x - start > 35.0);
    assert!(events.iter().any(|e| matches!(e, Event::Landed { .. })));
    assert!(taken(&w, n) > 10.0);
}

#[test]
fn the_pole_spin_hits_several_times_around() {
    let mut w = with(POLE);
    let back = dummy(&mut w, vec2(-24.0, 0.0));
    let events = combo(&mut w, 2);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::Windmill))));
    let spins = hits(&events).iter().filter(|h| **h == 8).count();
    assert_eq!((spins, taken(&w, back)), (3, 24.0));
}

#[test]
fn the_pole_blocks_while_held() {
    let mut w = with(POLE);
    striking_skeleton(&mut w, 1.0, 60);
    let events = run(&mut w, GUARD, 80);
    assert!(events.contains(&Event::Blocked));
}

#[test]
fn alternating_light_and_heavy_raises_the_pace_and_repeating_drops_it() {
    let mut w = with(POLE);
    let swing = |w: &mut World, input: Input| {
        w.player.action = Action::Free;
        w.player.stamina = 100.0;
        w.step(&input);
        attack_of(w).unwrap().2
    };
    let slow = swing(&mut w, LIGHT);
    assert_eq!(w.player.pace(), 0);
    let slow_heavy = swing(&mut w, HEAVY);
    assert_eq!(w.player.pace(), 1);
    for n in 0..6 {
        swing(&mut w, if n % 2 == 0 { LIGHT } else { HEAVY });
    }
    assert_eq!((w.player.pace(), MAX_PACE), (4, 4));
    assert!(swing(&mut w, LIGHT) < slow);
    assert_eq!(w.player.pace(), 4);
    swing(&mut w, LIGHT);
    assert_eq!(w.player.pace(), 3);
    assert!(swing(&mut w, HEAVY) < slow_heavy);
}

// Mãos Vazias.

#[test]
fn the_fists_are_the_fastest_and_shortest() {
    let speed = |sword| {
        let mut w = with(sword);
        w.step(&LIGHT);
        attack_of(&w).unwrap().2
    };
    for other in SwordId::ALL.into_iter().filter(|s| *s != FISTS) {
        assert!(speed(FISTS) < speed(other), "{other:?}");
        assert!(data().sword(FISTS).reach < data().sword(other).reach);
    }
}

#[test]
fn the_charged_punch_hits_harder_and_pushes_far() {
    let punch = |held: u32| {
        let mut w = hall(FISTS);
        let n = dummy(&mut w, vec2(14.0, 0.0));
        let from = w.enemies[n].pos.x;
        let mut events = run(&mut w, HEAVY, held);
        events.extend(run(&mut w, NONE, 90));
        (taken(&w, n), w.enemies[n].pos.x - from, events)
    };
    let (weak, near, _) = punch(1);
    let (strong, far, events) = punch(45);
    assert!(strong > weak * 1.8, "{strong} {weak}");
    assert!(far > near + 15.0, "{far} {near}");
    assert!(events.contains(&Event::Charged(3)));
    let mut w = with(FISTS);
    run(&mut w, HEAVY, 20);
    assert!(!w.player.glinting());
    assert!(w.player.draw().is_some_and(|d| d > 0.0 && d < 1.0));
}

#[test]
fn the_knee_lunges_ahead() {
    let mut w = hall(FISTS);
    let n = dummy(&mut w, vec2(14.0, 0.0));
    let start = w.player.pos.x;
    let events = combo(&mut w, 1);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::Knee))));
    assert!(w.player.pos.x - start > 25.0);
    assert!(taken(&w, n) > 8.0);
}

#[test]
fn the_flurry_is_four_punches() {
    let mut w = with(FISTS);
    dummy(&mut w, vec2(14.0, 0.0));
    let events = combo(&mut w, 2);
    assert!(events.contains(&Event::Swung(Move::Branch(Branch::Flurry))));
    // Dois leves de 8 e os quatro socos de 4.
    assert_eq!(hits(&events), [8, 8, 4, 4, 4, 4]);
}

#[test]
fn hits_in_a_row_warm_the_fists_and_four_seconds_cool_them() {
    let mut w = with(FISTS);
    dummy(&mut w, vec2(14.0, 0.0));
    let cold = {
        w.step(&LIGHT);
        attack_of(&w).unwrap().2
    };
    for _ in 0..8 {
        w.enemies[0].pos = w.player.pos + vec2(14.0, 0.0);
        run(&mut w, NONE, 12);
        w.step(&LIGHT);
    }
    assert_eq!((w.player.heat(), MAX_HEAT), (5, 5));
    assert!(attack_of(&w).unwrap().2 < cold);
    w.enemies.clear();
    run(&mut w, NONE, 220);
    assert_eq!(w.player.heat(), 5);
    run(&mut w, NONE, 30);
    assert_eq!(w.player.heat(), 0);
}

// Golpe de troca e golpe final.

/// Acerta com a katana e troca para a arma, com o alvo a `far`.
fn swap_into(sword: SwordId, far: f32) -> (World, Vec<Event>) {
    let mut w = hall(sword);
    assert!(w.player.equip(1, SwordId::VentoRaso));
    w.player.active = 1;
    dummy(&mut w, vec2(14.0, 0.0));
    tap(&mut w, LIGHT, 8);
    w.enemies[0].hp = FULL;
    w.enemies[0].pos = w.player.pos + vec2(far, 0.0);
    w.player.action = Action::Free;
    let events = tap(&mut w, SWAP, 60);
    (w, events)
}

#[test]
fn each_weapon_has_its_own_transition_blow() {
    // As irmãs avançam e cruzam: dois cortes.
    let (_, events) = swap_into(DAGGERS, 50.0);
    assert_eq!(hits(&events).len(), 2);
    // O bastão varre em toda a volta.
    let (_, events) = swap_into(POLE, -28.0);
    assert_eq!(hits(&events).len(), 1);
    // Os punhos avançam e jogam longe.
    let (w, events) = swap_into(FISTS, 50.0);
    assert_eq!(hits(&events).len(), 1);
    assert!(w.enemies[0].pos.x - w.player.pos.x > 30.0);
}

fn finish(sword: SwordId) -> (World, Vec<Event>) {
    let mut w = hall(sword);
    let n = dummy(&mut w, vec2(20.0, 0.0));
    dummy(&mut w, vec2(50.0, 0.0));
    w.enemies[n].posture = 1.0;
    w.enemies[n].state = laminas_core::enemy::EnemyState::Stunned { left: 600 };
    let events = tap(&mut w, HEAVY, 60);
    assert!(events.iter().any(|e| matches!(e, Event::Finished { .. })));
    (w, events)
}

#[test]
fn each_weapon_finishes_in_its_own_spirit() {
    let (w, _) = finish(DAGGERS);
    assert!(w.player.honed() && !w.player.dagger_out());
    let (w, _) = finish(POLE);
    assert_eq!(w.player.pace(), MAX_PACE);
    // E o bastão abre espaço em volta do alvo.
    assert!(w.enemies[1].pos.x - w.player.pos.x > 40.0);
    let (w, _) = finish(FISTS);
    assert_eq!(w.player.heat(), MAX_HEAT);
    assert!(w.enemies[0].pos.x - w.player.pos.x > 40.0);
}

// Força.

/// Quanto cada arma bate em um alvo parado, jogada como ela pede.
fn damage_per_second(sword: SwordId) -> f32 {
    let mut w = arena_with(ClassId::Knight, sword);
    w.data = data();
    dummy(&mut w, vec2(15.0, 0.0));
    let mut dealt = 0;
    for _ in 0..1800 {
        w.player.pos = w.map.center();
        w.player.impacts = 0;
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        let input = as_asked(&w, sword);
        for event in w.step(&input) {
            if let Event::Hit { id: 0, amount, .. } = event {
                dealt += amount;
            }
        }
        w.enemies.truncate(1);
    }
    dealt as f32 / 30.0
}

/// As adagas e os punhos batem leve; o bastão alterna com o golpe de cima.
fn as_asked(w: &World, sword: SwordId) -> Input {
    let pole = sword == POLE && w.player.stamina >= 25.0;
    match &w.player.action {
        Action::Attack(a) if pole && matches!(a.mv, Move::Light(_)) && a.cut() > 0.8 => HEAVY,
        _ if w.steps.is_multiple_of(2) => LIGHT,
        _ => NONE,
    }
}

#[test]
fn the_three_hit_about_as_hard_as_vento_raso() {
    let measure = [SwordId::VentoRaso, DAGGERS, POLE, FISTS].map(damage_per_second);
    println!("dano por segundo: {measure:?}");
    for found in &measure[1..] {
        let ratio = found / measure[0];
        assert!((0.9..1.1).contains(&ratio), "{measure:?}");
    }
}

#[test]
fn the_edge_still_sharpens_only_the_first_stab_of_other_moves() {
    let stabs = |focus| {
        let mut w = with_skill(SkillId::MilPontos);
        dummy(&mut w, vec2(20.0, 0.0));
        w.player.focus = focus;
        hits(&tap(&mut w, SKILL, 90))
    };
    let (plain, sharp) = (stabs(0), stabs(100));
    assert_eq!(plain.len(), 8);
    assert!(sharp[0] > plain[0]);
    assert_eq!(sharp[1..], plain[1..]);
}

#[test]
fn a_dagger_stopped_by_a_shield_does_not_cut_through_it_coming_back() {
    let mut w = hall(DAGGERS);
    let n = dummy_of(&mut w, laminas_core::data::EnemyKind::Warden, vec2(50.0, 0.0));
    let mut events = throw(&mut w);
    for _ in 0..90 {
        w.enemies[n].guarding = true;
        w.enemies[n].dir = vec2(-1.0, 0.0);
        events.extend(w.step(&NONE));
    }
    assert!(events.iter().any(|e| matches!(e, Event::EnemyBlocked { .. })));
    assert!(hits(&events).is_empty(), "{:?}", hits(&events));
    assert!(!w.player.dagger_out());
}
