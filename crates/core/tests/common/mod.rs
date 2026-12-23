#![allow(dead_code)]

use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::map::{Map, Marker};
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::world::{Event, World};

pub const NONE: Input = Input {
    mv: Vec2::ZERO,
    light: false,
    heavy: false,
    technique: false,
    dodge: false,
    guard: false,
    swap: false,
    interact: false,
};
pub const LIGHT: Input = Input {
    light: true,
    ..NONE
};
pub const HEAVY: Input = Input {
    heavy: true,
    ..NONE
};
pub const GUARD: Input = Input {
    guard: true,
    ..NONE
};
pub const SWAP: Input = Input { swap: true, ..NONE };
pub const TECHNIQUE: Input = Input {
    technique: true,
    ..NONE
};
pub const INTERACT: Input = Input {
    interact: true,
    ..NONE
};
pub const DODGE_RIGHT: Input = Input {
    mv: vec2(1.0, 0.0),
    dodge: true,
    ..NONE
};

pub fn data() -> GameData {
    GameData::parse(
        include_str!("../../../../data/swords.ron"),
        include_str!("../../../../data/classes.ron"),
        include_str!("../../../../data/enemies.ron"),
        include_str!("../../../../data/boss.ron"),
    )
    .unwrap()
}

/// Arena vazia, com o jogador olhando para a direita.
pub fn arena_with(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(data(), class, sword, 1);
    w.player.facing = Dir8::Right;
    w
}

pub fn arena(sword: SwordId) -> World {
    arena_with(ClassId::Ronin, sword)
}

/// Um alvo que não reage nem cai, a `offset` do jogador. Devolve o índice dele.
pub fn dummy(w: &mut World, offset: Vec2) -> usize {
    dummy_of(w, EnemyKind::Slime, offset)
}

pub fn dummy_of(w: &mut World, kind: EnemyKind, offset: Vec2) -> usize {
    w.spawn(kind, w.player.pos + offset);
    let e = w.enemies.last_mut().unwrap();
    e.hp = 100_000.0;
    e.posture = 100_000.0;
    e.state = EnemyState::Recover { left: 100_000 };
    w.enemies.len() - 1
}

/// Um esqueleto (24 de dano) cujo golpe encosta no jogador daqui a `delay` passos.
pub fn striking_skeleton(w: &mut World, side: f32, delay: u32) {
    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(9.0 * side, 0.0));
    let e = w.enemies.last_mut().unwrap();
    e.dir = vec2(-side, 0.0);
    e.state = match delay {
        0 | 1 => EnemyState::Strike { left: 3 },
        _ => EnemyState::Windup { left: delay - 1 },
    };
}

pub fn run(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    (0..steps).flat_map(|_| w.step(&input)).collect()
}

/// Um toque no comando e depois mãos soltas.
pub fn tap(w: &mut World, input: Input, rest: u32) -> Vec<Event> {
    let mut events = w.step(&input);
    events.extend(run(w, NONE, rest));
    events
}

pub fn hits(events: &[Event]) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Hit { amount, .. } => Some(*amount),
            _ => None,
        })
        .collect()
}

pub fn hurts(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::PlayerHurt { .. }))
        .count()
}

pub fn world_map() -> Map {
    Map::parse(include_str!("../../../../data/map.txt")).unwrap()
}

/// Uma partida nova no mapa de verdade, já com a katana.
pub fn game(class: ClassId, seed: u64) -> World {
    let mut w = World::new_game(data(), world_map(), class, seed);
    assert!(w.choose_starter(SwordId::VentoRaso));
    w
}

/// Põe o jogador logo abaixo de um marcador e aperta interagir.
pub fn use_marker(w: &mut World, marker: Marker) -> Vec<Event> {
    w.player.pos = w.map.find(marker)[0] + vec2(0.0, 16.0);
    w.step(&INTERACT)
}

pub fn walk_left() -> Input {
    Input {
        mv: vec2(-1.0, 0.0),
        ..NONE
    }
}
