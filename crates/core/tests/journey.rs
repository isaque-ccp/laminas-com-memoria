//! Uma partida inteira, do ferreiro até Bragar, jogada por um robô no mapa de verdade.

mod common;

use std::collections::VecDeque;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::input::Input;
use laminas_core::map::{Map, Marker, TILE, tile_of};
use laminas_core::math::{Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::progress::Stat;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

/// Direção do próximo bloco no caminho mais curto até `to`, ou `None` se já chegou.
fn route(map: &Map, from: Vec2, to: Vec2) -> Option<Vec2> {
    let (start, goal) = (tile_of(from), tile_of(to));
    let index = |(x, y): (i32, i32)| y as usize * map.w + x as usize;
    // Procura do destino para o jogador, para saber o primeiro passo.
    let mut next = vec![None; map.w * map.h];
    let mut queue = VecDeque::from([goal]);
    next[index(goal)] = Some(goal);
    while let Some(at) = queue.pop_front() {
        if at == start {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let near = (at.0 + dx, at.1 + dy);
            if !map.solid(near.0, near.1) && next[index(near)].is_none() {
                next[index(near)] = Some(at);
                queue.push_back(near);
            }
        }
    }
    let step = next[index(start)]?;
    let center = vec2(step.0 as f32 + 0.5, step.1 as f32 + 0.5) * TILE;
    (step != start).then(|| center - from)
}

fn walk(w: &World, to: Vec2) -> Input {
    Input {
        mv: route(&w.map, w.player.pos, to)
            .unwrap_or(Vec2::ZERO)
            .normalized(),
        ..NONE
    }
}

/// Quem mais incomoda agora: o inimigo acordado mais próximo.
fn threat(w: &World) -> Option<&Enemy> {
    let from = w.player.pos;
    w.enemies
        .iter()
        .filter(|e| !matches!(e.state, EnemyState::Idle | EnemyState::Return { .. }))
        .filter(|e| (e.pos - from).length() < 90.0 && w.map.clear(from, e.pos))
        .min_by(|a, b| (a.pos - from).length().total_cmp(&(b.pos - from).length()))
}

/// Sai da frente dos avisos e bate nas aberturas. Quem está distraído ignora um terço dos avisos.
fn fight(w: &World, foe: &Enemy, distracted: bool) -> Input {
    let to = foe.pos - w.player.pos;
    let aside = vec2(to.y, -to.x).normalized();
    let ready = matches!(w.player.action, Action::Free | Action::Attack(_));
    let boss = foe.kind == EnemyKind::Bragar;
    let hit = Input {
        mv: to.normalized() * 0.01,
        light: true,
        technique: w.player.charges > 0,
        ..NONE
    };
    let open = matches!(
        foe.state,
        EnemyState::Recover { .. } | EnemyState::Stunned { .. }
    );
    let missed = distracted && foe.attacking() && (w.steps / 90).is_multiple_of(3);
    match foe.state {
        _ if missed && to.length() < 28.0 => hit,
        _ if missed => walk(w, foe.pos),
        EnemyState::Windup { left } if left <= 2 && ready => Input {
            mv: aside,
            dodge: true,
            ..NONE
        },
        EnemyState::Windup { .. } | EnemyState::Strike { .. } => Input { mv: aside, ..NONE },
        _ if (open || !(foe.guarding || boss)) && to.length() < 28.0 => hit,
        _ if boss && !open && to.length() < 60.0 => Input {
            mv: to.normalized() * -1.0,
            ..NONE
        },
        // Rodeia quem está de guarda, mas insiste no caminho se ele não vier.
        _ if foe.guarding && !open && to.length() < 34.0 && (w.steps / 60).is_multiple_of(2) => {
            Input { mv: aside, ..NONE }
        }
        _ if boss && !open => NONE,
        _ => walk(w, foe.pos),
    }
}

#[derive(Debug, Default)]
struct Journey {
    minutes: f32,
    deaths: u32,
    level: u32,
    swords: usize,
    /// Minuto em que cada acontecimento chegou.
    log: Vec<String>,
}

/// O próximo lugar a visitar, na ordem em que um jogador curioso iria.
fn goal(w: &World, boss_level: u32) -> Option<Marker> {
    if w.player.owned.is_empty() {
        Some(Marker::Smith)
    } else if !w.flags.chests[0] {
        Some(Marker::Chest(0))
    } else if !w.flags.chests[1] {
        Some(Marker::Chest(1))
    } else if w.last_campfire == 0 {
        Some(Marker::Campfire(1))
    } else if w.player.level >= 4 && !w.flags.duelist {
        Some(Marker::Spawn(EnemyKind::Duelist))
    } else if w.player.level >= 5 && !w.flags.stone {
        Some(Marker::Stone)
    } else if w.player.level >= boss_level && w.last_campfire != 2 {
        Some(Marker::Campfire(2))
    } else if w.player.level >= boss_level {
        Some(Marker::Arena)
    } else {
        None
    }
}

fn play(class: ClassId, starter: SwordId, seed: u64, distracted: bool) -> Journey {
    let mut w = World::new_game(data(), world_map(), class, seed);
    let mut journey = Journey::default();
    let mut resting = false;
    for step in 0..90 * 60 * 60 {
        // No meio do caminho, sai e volta pelo jogo salvo.
        if step == 8 * 60 * 60 {
            w = from_text(&to_text(&w), data(), world_map()).unwrap();
        }
        while w.player.points > 0 {
            let stat = if w.player.points.is_multiple_of(2) {
                Stat::Vigor
            } else {
                Stat::Strength
            };
            w.player.spend_point(stat);
        }
        let weak = w.player.hp < w.player.max_hp * 0.4;
        resting = (resting || weak) && w.player.hp < w.player.max_hp;
        let input = if let Some(foe) = threat(&w) {
            fight(&w, foe, distracted)
        } else {
            let place = if resting && !w.arena_locked {
                let from = w.player.pos;
                let fires = (0..3).map(|n| w.map.first(Marker::Campfire(n)).unwrap());
                fires.min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
            } else {
                goal(&w, 7).and_then(|m| w.map.first(m))
            };
            // Sem destino, procura o inimigo mais próximo para treinar.
            let hunted = || {
                let from = w.player.pos;
                let foes = w.enemies.iter().filter(|e| e.kind != EnemyKind::Bragar);
                foes.map(|e| e.pos)
                    .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()))
            };
            match place.or_else(hunted) {
                Some(to) if (to - w.player.pos).length() < 20.0 => INTERACT,
                Some(to) => walk(&w, to),
                // Todos caíram: descansar faz os monstros voltarem.
                None => {
                    resting = true;
                    w.player.hp -= 1.0;
                    NONE
                }
            }
        };
        for event in w.step(&input) {
            let what = match event {
                Event::Talk(0) if w.player.owned.is_empty() => {
                    w.choose_starter(starter);
                    "ferreiro".to_string()
                }
                Event::SwordFound(id) => format!("{id:?}"),
                Event::LevelUp(n) => format!("nível {n}"),
                Event::Died => "morte".into(),
                Event::ArenaLocked => "entrou na arena".into(),
                Event::SwordLevel { id, level: 5 } => format!("dominou {id:?}"),
                _ => continue,
            };
            journey
                .log
                .push(format!("{:.1} {what}", step as f32 / 3600.0));
        }
        if w.flags.bragar {
            journey.minutes = step as f32 / 3600.0;
            break;
        }
    }
    journey.deaths = w.deaths;
    journey.level = w.player.level;
    journey.swords = w.player.owned.len();
    journey
}

#[test]
fn every_class_can_finish_the_whole_game() {
    let runs = [
        (ClassId::Ronin, SwordId::VentoRaso),
        (ClassId::Knight, SwordId::QuebraMuro),
        (ClassId::Berserker, SwordId::Agulha),
    ];
    let threads: Vec<_> = runs
        .into_iter()
        .flat_map(|run| [(run, false), (run, true)])
        .map(|((class, starter), distracted)| {
            let run = std::thread::spawn(move || play(class, starter, 3, distracted));
            (class, distracted, run)
        })
        .collect();
    for (class, distracted, run) in threads {
        let journey = run.join().unwrap();
        println!("{class:?}, distraído {distracted}: {journey:?}");
        assert!(journey.minutes > 0.0, "{class:?} não terminou");
        assert_eq!(journey.swords, 6, "{class:?}");
    }
}
