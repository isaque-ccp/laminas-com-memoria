//! Compara as seis espadas jogadas do jeito que cada uma pede.

mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::input::Input;
use laminas_core::math::vec2;
use laminas_core::player::{Action, Move};
use laminas_core::world::{Event, World};

const SECONDS: u32 = 30;

/// O que um bom jogador aperta agora com esta espada.
fn play(w: &World, sword: SwordId) -> Input {
    let soul = &w.player.soul;
    let foe = &w.enemies[0];
    if let Action::Charge { t, .. } = w.player.action {
        let held = match sword {
            SwordId::QuebraMuro => 60,
            _ if soul.filled(sword) >= 1.0 && sword == SwordId::LuaPartida => 0,
            _ => 32,
        };
        return if t < held { HEAVY } else { NONE };
    }
    let strong = match sword {
        SwordId::Agulha => foe.stitches == 6,
        SwordId::LuaPartida => soul.moon == 3,
        SwordId::Juramento => soul.oath >= 45.0,
        SwordId::QuebraMuro => w.player.stamina > 60.0,
        SwordId::VentoRaso | SwordId::EspinhoDaRainha => false,
    };
    if strong && w.player.stamina >= 25.0 && w.player.action == Action::Free {
        HEAVY
    } else if strong {
        NONE
    } else {
        LIGHT
    }
}

/// Repete `lights` golpes leves e um toque no pesado, enquanto houver fôlego.
fn repeat(w: &World, lights: u8) -> Input {
    match &w.player.action {
        Action::Charge { .. } => NONE,
        // O pesado só entra na fila se o toque começa depois da preparação.
        Action::Attack(a) if a.mv == Move::Light(lights) && w.player.stamina >= 25.0 => {
            if a.cut() > 0.8 { HEAVY } else { NONE }
        }
        _ if w.steps.is_multiple_of(2) => LIGHT,
        _ => NONE,
    }
}

/// Dano por segundo em um alvo parado. Quem precisa defender recebe um golpe a cada 3 segundos.
fn damage_per_second(sword: SwordId, lights: Option<u8>) -> f32 {
    let mut w = arena_with(ClassId::Knight, sword);
    dummy(&mut w, vec2(15.0, 0.0));
    let mut dealt = 0;
    for step in 0..SECONDS * 60 {
        w.player.pos = w.map.center();
        w.player.impacts = 0;
        w.player.hp = 100.0;
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        let guards = matches!(sword, SwordId::EspinhoDaRainha | SwordId::Juramento);
        if guards && step % 180 == 0 {
            w.player.action = Action::Free;
            striking_skeleton(&mut w, 1.0, 3);
        }
        let input = if guards && step % 180 < 6 {
            GUARD
        } else if let Some(lights) = lights {
            repeat(&w, lights)
        } else {
            play(&w, sword)
        };
        for event in w.step(&input) {
            if let Event::Hit { id: 0, amount, .. } | Event::Echo { id: 0, amount, .. } = event {
                dealt += amount;
            }
        }
        w.enemies.truncate(1);
    }
    dealt as f32 / SECONDS as f32
}

#[test]
fn no_sword_leaves_the_others_behind() {
    let all = SwordId::ALL.map(|id| (id, damage_per_second(id, None)));
    println!("{all:#?}");
    let most = all.iter().map(|(_, d)| *d).fold(0.0, f32::max);
    let least = all.iter().map(|(_, d)| *d).fold(f32::INFINITY, f32::min);
    assert!(most < least * 1.6, "de {least} a {most}");
}

#[test]
fn repeating_one_combo_never_beats_playing_the_sword_well() {
    for id in SwordId::ALL {
        let well = damage_per_second(id, None);
        for lights in [1, 2] {
            let same = damage_per_second(id, Some(lights));
            println!("{id:?}: {well} bem jogada, {same} repetindo {lights}");
            assert!(same < well * 1.15, "{id:?} com {lights}");
            assert!(same > well * 0.5, "{id:?} com {lights} não vale nada");
        }
    }
}
