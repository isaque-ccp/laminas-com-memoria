mod common;

use common::*;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::world::{Event, World};

/// Dentro da arena, abaixo de Bragar.
fn facing_bragar(class: ClassId, seed: u64) -> World {
    // O sorteio de efeitos de cada golpe usa o número do alvo. Entramos direto
    // para que os inimigos sorteados no caminho não mudem o duelo.
    let mut w = game(class, seed);
    w.travel(Place::Forge, &mut vec![]);
    w.player.pos = w.map.find(Marker::Arena)[0] + vec2(0.0, 80.0);
    w
}

fn bragar(w: &World) -> &Enemy {
    w.enemies
        .iter()
        .find(|e| e.kind == EnemyKind::Bragar)
        .unwrap()
}

fn set_hp(w: &mut World, hp: f32) {
    w.enemies
        .iter_mut()
        .find(|e| e.kind == EnemyKind::Bragar)
        .unwrap()
        .hp = hp;
}

#[test]
fn entering_the_arena_closes_the_exit() {
    let mut w = facing_bragar(ClassId::Ronin, 1);
    assert!(!w.arena_locked);
    assert!(w.step(&NONE).contains(&Event::ArenaLocked));
    assert!(w.arena_locked);
    let gate = w.map.find(Marker::Arena)[0] + vec2(0.0, 12.0 * 16.0);
    assert!(w.map.solid_at(gate));
}

#[test]
fn the_door_waits_for_the_whole_body() {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    let gate = w.map.find(Marker::Arena)[0] + vec2(0.0, 12.0 * 16.0);
    w.player.pos = gate + vec2(0.0, 30.0);
    let up = Input {
        mv: vec2(0.0, -1.0),
        ..NONE
    };
    while !w.arena_locked {
        w.step(&up);
        assert!(w.player.pos.y > gate.y - 40.0, "a saída nunca fechou");
    }
    let before = w.player.pos;
    w.step(&NONE);
    assert_eq!(
        w.player.pos, before,
        "o portão não pode empurrar nem prender ninguém"
    );
}

#[test]
fn the_second_phase_starts_once_at_half_life() {
    let mut w = facing_bragar(ClassId::Ronin, 1);
    w.step(&NONE);
    set_hp(&mut w, 951.0);
    assert!(!w.step(&NONE).contains(&Event::BossPhase(2)));
    set_hp(&mut w, 950.0);
    w.player.hp = 1.0e6;
    let events = run(&mut w, NONE, 600);
    assert_eq!(
        events.iter().filter(|e| **e == Event::BossPhase(2)).count(),
        1
    );
    assert_eq!(w.boss.as_ref().unwrap().phase, 2);
}

/// Assiste à luta com um jogador parado e quase imortal. Devolve o que Bragar fez a cada passo.
fn watch(phase_two: bool, seed: u64) -> Vec<(BossMove, EnemyState)> {
    let mut w = facing_bragar(ClassId::Ronin, seed);
    w.step(&NONE);
    if phase_two {
        set_hp(&mut w, 300.0);
    }
    (0..5000)
        .map(|_| {
            w.player.hp = 1.0e6;
            w.step(&NONE);
            (w.boss.as_ref().unwrap().move_, bragar(&w).state)
        })
        .collect()
}

#[test]
fn only_the_second_phase_has_the_tremor() {
    for seed in 1..=5 {
        assert!(
            watch(false, seed)
                .iter()
                .all(|(m, _)| *m != BossMove::Tremor)
        );
        assert!(
            watch(true, seed)
                .iter()
                .any(|(m, _)| *m == BossMove::Tremor)
        );
    }
}

#[test]
fn attacks_warn_and_sequences_end_in_a_long_rest() {
    for seed in 1..=5 {
        for phase_two in [false, true] {
            let seen = watch(phase_two, seed);
            let (mut rests, mut run) = (0, 0);
            for pair in seen.windows(2) {
                let same = std::mem::discriminant(&pair[0].1) == std::mem::discriminant(&pair[1].1);
                run += 1;
                if same && pair[0].0 == pair[1].0 {
                    continue;
                }
                // O primeiro trecho pode ter começado antes da observação.
                match pair[0] {
                    (BossMove::Rest, _) if rests > 0 => assert!(run >= 55, "pausa de {run}"),
                    (_, EnemyState::Windup { .. }) if rests > 0 => {
                        assert!(run >= 24, "aviso de {run}");
                    }
                    _ => {}
                }
                rests += u32::from(pair[0].0 == BossMove::Rest);
                run = 0;
            }
            assert!(rests >= 10, "{rests} pausas");
        }
    }
}

#[test]
fn light_hits_bounce_off_his_warnings_and_land_in_the_pauses() {
    let blocked = |state: EnemyState| {
        let mut w = facing_bragar(ClassId::Ronin, 1);
        w.step(&NONE);
        w.player.pos = bragar(&w).pos + vec2(0.0, 22.0);
        w.player.facing = Dir8::Up;
        w.enemies
            .iter_mut()
            .find(|e| e.kind == EnemyKind::Bragar)
            .unwrap()
            .state = state;
        if !matches!(state, EnemyState::Recover { .. }) {
            w.boss.as_mut().unwrap().move_ = BossMove::TripleSlash;
        }
        let events = tap(&mut w, LIGHT, 12);
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyBlocked { .. }))
    };
    assert!(blocked(EnemyState::Windup { left: 60 }));
    assert!(!blocked(EnemyState::Recover { left: 60 }));
}

#[test]
fn if_the_player_falls_the_exit_opens_and_bragar_recovers() {
    let mut w = facing_bragar(ClassId::Ronin, 1);
    w.step(&NONE);
    set_hp(&mut w, 300.0);
    run(&mut w, NONE, 5);
    w.player.hp = 1.0;
    let events = run(&mut w, NONE, 1200);
    assert!(events.contains(&Event::Respawned));
    assert!(!w.arena_locked);
    assert_eq!(bragar(&w).hp, 1900.0);
    w.player.pos = w.map.find(Marker::Arena)[0] + vec2(0.0, 80.0);
    w.step(&NONE);
    assert_eq!(w.boss.as_ref().unwrap().phase, 1);
}

#[test]
fn defeating_bragar_gives_a_weapon_and_opens_the_exit() {
    let mut w = facing_bragar(ClassId::Ronin, 1);
    w.step(&NONE);
    set_hp(&mut w, 1.0);
    let at = bragar(&w).pos;
    w.player.pos = at + vec2(0.0, 18.0);
    w.player.facing = Dir8::Up;
    let events = tap(&mut w, LIGHT, 20);
    assert!(events.contains(&Event::BossDefeated));
    let blades = prize(&events);
    assert_eq!(blades.len(), 1);
    assert!(!blades[0].id.exclusive() || blades[0].id == SwordId::Juramento);
    assert!(blades[0].rarity >= Rarity::Rare);
    assert!(w.flags.bragar && !w.arena_locked);
    use_marker(&mut w, Marker::Campfire(8));
    assert!(!w.enemies.iter().any(|e| e.kind == EnemyKind::Bragar));
}

/// Com a espada de uma missão dominada, como quem explorou o mundo antes.
fn ready(class: ClassId, level: u32, seed: u64) -> World {
    let mut w = facing_bragar(class, seed);
    prepare(&mut w, level, SwordId::LuaPartida);
    w
}

/// Vence ou perde? `None` se a luta passar de cinco minutos.
fn duel(mut w: World, mut think: impl FnMut(&World) -> Input) -> Option<bool> {
    for _ in 0..5 * 60 * 60 {
        let input = think(&w);
        let events = w.step(&input);
        if events.contains(&Event::BossDefeated) {
            return Some(true);
        }
        if events.contains(&Event::Died) {
            return Some(false);
        }
    }
    None
}

fn toward(w: &World) -> Vec2 {
    bragar(w).pos - w.player.pos
}

/// Esquiva dos avisos e ataca nas pausas.
fn careful(w: &World) -> Input {
    let to = toward(w);
    let away = to.normalized() * -1.0;
    let aside = vec2(-away.y, away.x);
    let free = matches!(w.player.action, Action::Free | Action::Attack(_));
    if let Some(input) = leave_circles(w) {
        return input;
    }
    match bragar(w).state {
        EnemyState::Windup { left } if left <= 2 && free => Input {
            mv: aside,
            dodge: true,
            ..NONE
        },
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => Input { mv: aside, ..NONE },
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } if to.length() < 28.0 => Input {
            mv: to.normalized() * 0.01,
            light: true,
            ..NONE
        },
        EnemyState::Recover { .. } | EnemyState::Stunned { .. } => Input {
            mv: to.normalized(),
            ..NONE
        },
        _ if to.length() < 60.0 => Input { mv: away, ..NONE },
        _ => NONE,
    }
}

/// Só anda até ele e repete o ataque leve.
fn masher(w: &World) -> Input {
    let to = toward(w);
    if to.length() < 28.0 {
        Input {
            mv: to.normalized() * 0.01,
            light: true,
            ..NONE
        }
    } else {
        Input {
            mv: to.normalized(),
            ..NONE
        }
    }
}

#[test]
fn reading_the_warnings_wins_and_mashing_loses() {
    let fights: Vec<_> = PLAYED
        .into_iter()
        .map(|class| {
            std::thread::spawn(move || {
                let wins = |level: u32, think: fn(&World) -> Input| {
                    let won = |seed: &u64| duel(ready(class, level, *seed), think) == Some(true);
                    (1..=20).filter(won).count()
                };
                (class, wins(6, careful), wins(10, careful), wins(10, masher))
            })
        })
        .collect();
    for fight in fights {
        let (class, early, grown, masher) = fight.join().unwrap();
        println!(
            "{class:?}: atento {early}/20 no nível 6 e {grown}/20 no 10, só ataque {masher}/20"
        );
        assert!(early <= 13, "{class:?}: no nível 6 venceu {early}");
        assert!(grown >= 14, "{class:?}: no nível 10 venceu só {grown}");
        assert!(masher <= 3, "{class:?}: só atacar venceu {masher}");
    }
}

fn order(w: &mut World, move_: BossMove) {
    let mut boss = w.boss.take().unwrap();
    let data = w.data.clone();
    let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar);
    boss.begin(move_, body.unwrap(), &data);
    w.boss = Some(boss);
}

#[test]
fn the_embers_burn_in_three_rings_and_can_be_walked_out_of() {
    let mut standing = 0;
    for seed in 1..=10 {
        for reads in [true, false] {
            let mut w = facing_bragar(ClassId::Ronin, seed);
            w.step(&NONE);
            order(&mut w, BossMove::Embers);
            let mut marks = Vec::new();
            for _ in 0..170 {
                let now = w.boss.as_ref().unwrap().move_;
                if !matches!(now, BossMove::Embers | BossMove::Rest) {
                    break;
                }
                let input = leave_circles(&w).filter(|_| reads).unwrap_or(NONE);
                let events = w.step(&input);
                if w.blood.thorns.len() > marks.len() {
                    marks = w.blood.thorns.iter().map(|t| t.pos).collect();
                }
                match reads {
                    true => assert_eq!(hurts(&events), 0, "semente {seed}"),
                    false => standing += hurts(&events),
                }
            }
            assert!(marks.len() >= 20, "{} brasas", marks.len());
        }
    }
    println!("parado, levou {standing} brasas em dez lutas");
}
