//! A luta contra Akane, a Hemomante, no mapa de verdade.

mod common;

use common::*;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

fn center(w: &World) -> Vec2 {
    w.map.first(Marker::Clearing).unwrap()
}

/// Bragar já caiu e o jogador entrou na sala do trono.
fn facing_akane(class: ClassId, seed: u64) -> World {
    let mut w = inside(Place::Palace, class, seed);
    w.flags.bragar = true;
    w.player.pos = center(&w) + vec2(0.0, 70.0);
    w
}

fn akane(w: &World) -> &Enemy {
    let mut enemies = w.enemies.iter();
    enemies.find(|e| e.kind == EnemyKind::Akane).unwrap()
}

fn akane_mut(w: &mut World) -> &mut Enemy {
    let mut enemies = w.enemies.iter_mut();
    enemies.find(|e| e.kind == EnemyKind::Akane).unwrap()
}

/// Faz Akane começar um golpe agora.
fn order(w: &mut World, move_: BossMove) {
    let mut boss = w.boss.take().unwrap();
    let data = w.data.clone();
    boss.begin(move_, akane_mut(w), &data);
    w.boss = Some(boss);
}

#[test]
fn entering_closes_the_exit_and_starts_her_fight() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    assert!(w.step(&NONE).contains(&Event::ArenaLocked));
    assert_eq!(w.boss.as_ref().unwrap().kind, EnemyKind::Akane);
    let gate = center(&w) + vec2(0.0, 9.0 * 16.0);
    assert!(w.map.solid_at(gate));
}

#[test]
fn the_thorns_rise_later_hurt_and_leave_pools() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    order(&mut w, BossMove::Thorns);
    while w.blood.thorns.is_empty() {
        w.step(&NONE);
    }
    let count = w.blood.thorns.len();
    assert!((3..=4).contains(&count), "{count}");
    assert_eq!(hurts(&run(&mut w, NONE, 46)), 0, "ainda é só a marca");
    assert_eq!(hurts(&run(&mut w, NONE, 4)), 1);
    assert_eq!(w.blood.pools.len(), count);
}

#[test]
fn walking_out_of_the_circles_escapes_the_thorns() {
    for seed in 1..=10 {
        let mut w = facing_akane(ClassId::Ronin, seed);
        w.step(&NONE);
        order(&mut w, BossMove::Thorns);
        while w.blood.thorns.is_empty() {
            w.step(&NONE);
        }
        for _ in 0..50 {
            let input = leave_circles(&w).unwrap_or(NONE);
            assert_eq!(hurts(&w.step(&input)), 0, "semente {seed}");
        }
    }
}

#[test]
fn she_vanishes_in_one_pool_and_comes_out_of_another() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    let from = akane(&w).pos;
    let exit = w.player.pos + vec2(20.0, 0.0);
    w.blood.spill(from + vec2(10.0, 0.0));
    w.blood.spill(exit);
    order(&mut w, BossMove::Dive);
    while !akane(&w).submerged {
        w.step(&NONE);
    }
    assert!(w.blood.pools.iter().any(|p| p.bubbling && p.pos == exit));
    w.player.facing = Dir8::Right;
    w.step(&HEAVY);
    for _ in 0..40 {
        if akane(&w).submerged {
            assert_eq!(akane(&w).hp, 3500.0, "dentro da poça nada a alcança");
        }
        w.step(&NONE);
    }
    // O golpe pesado desfez a poça de onde ela ia sair, e ela aparece aberta.
    assert!(!akane(&w).submerged);
    w.player.pos = center(&w) + vec2(0.0, 80.0);
    let middle = center(&w);
    akane_mut(&mut w).pos = middle;
    w.blood.pools.clear();
    w.blood.spill(middle);
    w.blood.spill(w.player.pos + vec2(20.0, 0.0));
    order(&mut w, BossMove::Dive);
    let events = run(&mut w, NONE, 90);
    assert!(events.iter().any(|e| matches!(e, Event::Emerged { .. })));
    assert_eq!(hurts(&events), 1, "parado ao lado da poça");
}

#[test]
fn washing_the_bubbling_pool_leaves_her_open() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    let from = akane(&w).pos;
    w.blood.spill(from + vec2(10.0, 0.0));
    w.blood.spill(w.player.pos + vec2(20.0, 0.0));
    order(&mut w, BossMove::Dive);
    while !akane(&w).submerged {
        w.step(&NONE);
    }
    w.blood.pools.clear();
    let events = run(&mut w, NONE, 5);
    assert!(!akane(&w).submerged);
    assert_eq!(w.boss.as_ref().unwrap().move_, BossMove::Rest);
    assert!(!events.iter().any(|e| matches!(e, Event::Emerged { .. })));
}

#[test]
fn drinking_heals_four_percent_for_each_of_at_most_three_pools() {
    for (pools, healed) in [(1, 140), (3, 420), (5, 420)] {
        let mut w = facing_akane(ClassId::Ronin, 1);
        w.step(&NONE);
        let at = akane(&w).pos;
        for n in 0..pools {
            w.blood.spill(at + vec2(-40.0 + 20.0 * n as f32, 30.0));
        }
        akane_mut(&mut w).hp = 700.0;
        order(&mut w, BossMove::Drink);
        run(&mut w, NONE, 92);
        assert_eq!(akane(&w).hp, 700.0 + healed as f32, "{pools} poças");
        assert_eq!(w.blood.pools.len(), pools - pools.min(3));
    }
}

#[test]
fn washing_the_pools_or_breaking_her_posture_stops_the_drink() {
    for broken in [false, true] {
        let mut w = facing_akane(ClassId::Ronin, 1);
        w.step(&NONE);
        let at = akane(&w).pos;
        w.blood.spill(at + vec2(30.0, 0.0));
        akane_mut(&mut w).hp = 700.0;
        order(&mut w, BossMove::Drink);
        run(&mut w, NONE, 30);
        if broken {
            akane_mut(&mut w).state = EnemyState::Stunned { left: 90 };
        } else {
            w.blood.pools.clear();
        }
        run(&mut w, NONE, 70);
        assert_eq!(akane(&w).hp, 700.0);
    }
}

/// Assiste à luta com um jogador parado e quase imortal.
fn watch(phase: u8, seed: u64, mut see: impl FnMut(&World, &[Event])) {
    let mut w = facing_akane(ClassId::Ronin, seed);
    w.step(&NONE);
    // Sem nunca subir de volta: a cura dela não desfaz uma fase.
    akane_mut(&mut w).hp = [3200.0, 1600.0, 850.0][usize::from(phase) - 1];
    for _ in 0..9000 {
        w.player.hp = 1.0e6;
        let events = w.step(&NONE);
        see(&w, &events);
    }
}

#[test]
fn she_never_heals_more_than_thirty_six_percent() {
    for seed in 1..=6 {
        let (mut healed, mut drinks) = (0, 0);
        watch(3, seed, |_, events| {
            for event in events {
                if let Event::Drank { amount, .. } = event {
                    healed += amount;
                    drinks += 1;
                }
            }
        });
        assert!(drinks <= 3 && healed <= 1260, "{drinks} vezes, {healed}");
    }
}

#[test]
fn each_phase_brings_a_new_attack() {
    for seed in 1..=5 {
        for phase in 1..=3 {
            let mut seen = Vec::new();
            watch(phase, seed, |w, _| {
                let now = w.boss.as_ref().unwrap().move_;
                if seen.last() != Some(&now) {
                    seen.push(now);
                }
            });
            assert_eq!(seen.contains(&BossMove::Blade), phase >= 2);
            assert_eq!(seen.contains(&BossMove::Rain), phase == 3);
            let mut all = vec![BossMove::Lances, BossMove::Dive];
            all.retain(|m| !seen.contains(m));
            assert!(all.is_empty(), "fase {phase}: nunca usou {all:?}");
        }
    }
}

#[test]
fn her_lances_open_into_fans_as_she_weakens() {
    for (hp, shots) in [(3200.0, [1, 1, 1]), (1600.0, [1, 1, 3]), (850.0, [3, 3, 3])] {
        let mut w = facing_akane(ClassId::Ronin, 1);
        w.step(&NONE);
        akane_mut(&mut w).hp = hp;
        run(&mut w, NONE, 2);
        order(&mut w, BossMove::Lances);
        let mut thrown = Vec::new();
        for _ in 0..180 {
            w.player.hp = w.player.max_hp;
            w.shots.clear();
            if w.step(&NONE)
                .iter()
                .any(|e| matches!(e, Event::Lance { .. }))
            {
                thrown.push(w.shots.len());
            }
        }
        assert_eq!(thrown[..3], shots, "com {hp} de vida");
    }
}

#[test]
fn the_crimson_rain_falls_three_times_and_can_be_walked_out_of() {
    for seed in 1..=10 {
        let mut w = facing_akane(ClassId::Ronin, seed);
        w.step(&NONE);
        akane_mut(&mut w).hp = 850.0;
        run(&mut w, NONE, 2);
        order(&mut w, BossMove::Rain);
        let mut waves = 0;
        for _ in 0..170 {
            let before = w.blood.thorns.len();
            let input = leave_circles(&w).unwrap_or(NONE);
            assert_eq!(hurts(&w.step(&input)), 0, "semente {seed}");
            waves += u32::from(w.blood.thorns.len() > before);
        }
        assert_eq!(waves, 3);
    }
}

#[test]
fn after_the_first_victory_she_can_be_called_back() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    assert_eq!(w.nearby(), None, "ela ainda está lá");
    w.step(&NONE);
    akane_mut(&mut w).hp = 0.0;
    let first = w.step(&NONE);
    let bonus = |events: &[Event]| {
        events
            .iter()
            .find_map(|e| match e {
                Event::Treasure(t) => Some(
                    t.items
                        .iter()
                        .chain(&t.extra)
                        .filter(|(item, _, _)| {
                            matches!(item, laminas_core::workshop::Item::Amulet(_))
                        })
                        .count() as u32,
                ),
                _ => None,
            })
            .expect("um baú em cada vitória")
    };
    let charms = |w: &World| {
        let all = CharmKind::ALL.iter();
        let count = |k: &CharmKind| {
            Rarity::ALL
                .iter()
                .map(|r| w.player.bag.count(*k, *r))
                .sum::<u32>()
        };
        all.map(count).sum::<u32>()
    };
    assert_eq!(
        charms(&w),
        1 + bonus(&first),
        "o prêmio vai direto para a mão"
    );
    w.player.pos = center(&w) + vec2(0.0, 12.0);
    assert!(w.step(&INTERACT).contains(&Event::Rematch));
    w.step(&NONE);
    assert!(w.arena_locked && w.boss.is_some());
    assert_eq!(w.nearby(), None);
    akane_mut(&mut w).hp = 0.0;
    let events = w.step(&NONE);
    assert!(events.contains(&Event::AkaneDefeated) && !w.arena_locked);
    assert!(!events.iter().any(|e| matches!(e, Event::SwordFound(_))));
    assert_eq!(charms(&w), 2 + bonus(&first) + bonus(&events));
    // Cair na nova luta a manda embora de novo.
    w.player.pos = center(&w) + vec2(0.0, 12.0);
    w.step(&INTERACT);
    w.step(&NONE);
    w.player.hp = 1.0;
    assert!(run(&mut w, NONE, 2400).contains(&Event::Respawned));
    assert!(w.flags.akane && !w.enemies.iter().any(|e| e.kind == EnemyKind::Akane));
}

#[test]
fn her_attacks_warn_and_she_stays_in_her_arena() {
    for seed in 1..=5 {
        let mut warned = 0;
        watch(seed as u8 % 3 + 1, seed, |w, _| {
            let her = akane(w);
            assert_eq!(w.map.arena_of(her.pos), Some(EnemyKind::Akane));
            match her.state {
                EnemyState::Windup { .. } => warned += 1,
                EnemyState::Strike { .. } => {
                    assert!(warned == 0 || warned >= 23, "aviso de {warned}");
                    warned = 0;
                }
                _ => warned = 0,
            }
        });
    }
}

#[test]
fn if_the_player_falls_she_recovers_and_the_exit_opens() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    akane_mut(&mut w).hp = 300.0;
    w.player.hp = 1.0;
    let events = run(&mut w, NONE, 2400);
    assert!(events.contains(&Event::Respawned));
    assert!(!w.arena_locked && w.boss.is_none() && w.blood.pools.is_empty());
    assert_eq!(akane(&w).hp, 3500.0);
}

#[test]
fn beating_her_opens_the_exit_without_the_final_screen() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    w.blood.spill(center(&w));
    akane_mut(&mut w).hp = 0.0;
    let events = w.step(&NONE);
    assert!(events.contains(&Event::AkaneDefeated));
    assert!(!events.contains(&Event::BossDefeated));
    assert!(w.flags.akane && !w.arena_locked && w.blood.pools.is_empty());
    use_marker(&mut w, Marker::Campfire(9));
    assert!(!w.enemies.iter().any(|e| e.kind == EnemyKind::Akane));
    let w = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(w.flags.akane);
    assert!(!w.enemies.iter().any(|e| e.kind == EnemyKind::Akane));
}

#[test]
fn a_save_from_before_the_garden_still_opens() {
    let text = to_text(&game(ClassId::Ronin, 1));
    let old: String = text
        .lines()
        .filter(|l| !l.contains("akane"))
        .fold(String::new(), |all, line| all + line + "\n");
    assert_ne!(old.lines().count(), text.lines().count());
    let w = from_text(&old, data(), all_lands()).unwrap();
    assert!(!w.flags.akane);
}

/// Quem chega até ela já venceu Bragar e juntou uma arma rara da Forja.
fn ready(class: ClassId, level: u32, seed: u64) -> World {
    let mut w = facing_akane(class, seed);
    prepare(&mut w, level, SwordId::FioDaForja);
    w
}

/// Vence ou perde, e quanto demora. `None` se passar de cinco minutos.
fn duel(mut w: World, mut think: impl FnMut(&World) -> Input) -> Option<(bool, u32)> {
    for step in 0..5 * 60 * 60 {
        let input = think(&w);
        let events = w.step(&input);
        if events.contains(&Event::AkaneDefeated) {
            return Some((true, step / 60));
        }
        if events.contains(&Event::Died) {
            return Some((false, step / 60));
        }
    }
    None
}

/// Lê os avisos: sai dos círculos, esquiva e bate nas pausas.
fn careful(w: &World) -> Input {
    let her = akane(w);
    let to = her.pos - w.player.pos;
    let aside = vec2(to.y, -to.x).normalized();
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    let dodge = Input {
        mv: aside,
        dodge: true,
        ..NONE
    };
    if let Some(input) = leave_circles(w) {
        return input;
    }
    let lance = |s: &&laminas_core::trick::Shot| (s.pos - w.player.pos).length() < 30.0;
    if w.shots.iter().any(|s| lance(&s)) && free {
        return dodge;
    }
    let move_ = w.boss.as_ref().map(|b| b.move_);
    let close = to.length() < 26.0;
    let hit = Input {
        mv: to.normalized() * 0.01,
        light: true,
        technique: w.player.charges > 0,
        ..NONE
    };
    let chase = Input {
        mv: to.normalized(),
        ..NONE
    };
    match her.state {
        _ if her.submerged => Input {
            mv: to.normalized() * if to.length() < 48.0 { -1.0 } else { 0.0 },
            ..NONE
        },
        EnemyState::Windup { .. } if move_ == Some(BossMove::Drink) => {
            if close {
                hit
            } else {
                chase
            }
        }
        EnemyState::Windup { left } if left <= 2 && to.length() < 60.0 && free => dodge,
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => Input { mv: aside, ..NONE },
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } if close => hit,
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } => chase,
        _ => NONE,
    }
}

/// Só anda até ela e repete o ataque leve.
fn masher(w: &World) -> Input {
    let to = akane(w).pos - w.player.pos;
    let near = to.length() < 26.0;
    Input {
        mv: to.normalized() * if near { 0.01 } else { 1.0 },
        light: near,
        ..NONE
    }
}

/// Quantas de 20 lutas vence, e a duração média das que venceu.
fn wins(class: ClassId, level: u32, think: fn(&World) -> Input) -> (usize, u32) {
    let fights = (1..=20).filter_map(|seed| duel(ready(class, level, seed), think));
    let times: Vec<u32> = fights.filter(|(won, _)| *won).map(|(_, s)| s).collect();
    let mean = times.iter().sum::<u32>() / times.len().max(1) as u32;
    (times.len(), mean)
}

#[test]
fn she_is_hard_below_level_twenty_fair_at_it_and_never_falls_to_mashing() {
    let fights: Vec<_> = ClassId::ALL
        .into_iter()
        .map(|class| {
            std::thread::spawn(move || {
                let early = wins(class, 14, careful);
                (
                    class,
                    early,
                    wins(class, 20, careful),
                    wins(class, 20, masher).0,
                )
            })
        })
        .collect();
    for fight in fights {
        let (class, (early, slow), (grown, quick), masher) = fight.join().unwrap();
        println!(
            "{class:?}: atento {early}/20 em {slow} s no nível 14 e {grown}/20 em {quick} s no 20, só ataque {masher}/20"
        );
        assert!(early <= 12, "{class:?}: no nível 14 venceu {early}");
        assert!(grown >= 13, "{class:?}: no nível 20 venceu só {grown}");
        assert!(masher <= 3, "{class:?}: só atacar venceu {masher}");
    }
}

#[test]
fn the_moon_opens_three_wheels_and_the_gaps_never_line_up() {
    let mut w = facing_akane(ClassId::Ronin, 1);
    w.step(&NONE);
    order(&mut w, BossMove::Moon);
    let mut wheels: Vec<Vec<f32>> = Vec::new();
    for _ in 0..200 {
        w.player.hp = w.player.max_hp;
        w.shots.clear();
        w.step(&NONE);
        if w.shots.len() >= 10 {
            let angles = w.shots.iter().map(|s| s.dir.y.atan2(s.dir.x));
            wheels.push(angles.collect());
        }
    }
    assert_eq!(wheels.len(), 3);
    let turn = std::f32::consts::TAU;
    for pair in wheels.windows(2) {
        assert_eq!(pair[1].len(), 10);
        for a in &pair[0] {
            // Cada lança passa no meio do vão da roda anterior.
            let gap = |b: &f32| (a - b).rem_euclid(turn).min((b - a).rem_euclid(turn));
            let near = pair[1].iter().map(gap).fold(f32::MAX, f32::min);
            assert!((near - turn / 20.0).abs() < 0.02, "{near}");
        }
    }
}
