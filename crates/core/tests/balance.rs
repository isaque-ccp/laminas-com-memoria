//! Compara as espadas jogadas do jeito que cada uma pede.

mod common;

use common::*;
use laminas_core::blades::EDGE;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::input::Input;
use laminas_core::lands::Realm;
use laminas_core::math::vec2;
use laminas_core::player::{Action, Move};
use laminas_core::world::{Event, World};

const SECONDS: u32 = 30;

/// A arena com as espadas de verdade, e não as redondas dos outros testes.
fn real_arena(sword: SwordId) -> World {
    let mut w = arena_with(ClassId::Knight, sword);
    w.data = data();
    w
}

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
        // Só gasta mais vida depois de recuperar a que já gastou.
        SwordId::UltimaGota => soul.drops == 0,
        SwordId::Presa => foe.doses == 5,
        _ => false,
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
    let mut w = real_arena(sword);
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
fn swords_get_stronger_from_realm_to_realm() {
    let all = SwordId::ALL.map(|id| (id, damage_per_second(id, None)));
    println!("{all:?}");
    let range = |mine: &[SwordId]| {
        let of = all
            .iter()
            .filter(|(id, _)| mine.contains(id))
            .map(|(_, d)| *d);
        (
            of.clone().fold(f32::INFINITY, f32::min),
            of.fold(0.0, f32::max),
        )
    };
    let of = |realm| SwordId::of(realm).collect::<Vec<_>>();
    // As do ferreiro, as das missões e as de cada reino.
    let steps = [
        range(&SwordId::STARTERS),
        range(&[SwordId::LuaPartida, SwordId::EspinhoDaRainha]),
        range(&of(Realm::Forge)),
        range(&of(Realm::Blood)),
        range(&of(Realm::Venom)),
    ];
    for (least, most) in steps {
        assert!(most < least * 1.20, "no mesmo degrau: de {least} a {most}");
    }
    for pair in steps.windows(2) {
        let ((_, below), (above, _)) = (pair[0], pair[1]);
        assert!(above > below * 1.05, "{above} contra {below}");
    }
    // A exclusiva do chefe nunca é a pior do reino dela, e a raridade não pula mais que um reino.
    for realm in Realm::ALL {
        let mine = all.iter().filter(|(id, _)| id.realm() == Some(realm));
        let (hers, others): (Vec<_>, Vec<_>) = mine.partition(|(id, _)| id.exclusive());
        let mean = others.iter().map(|(_, d)| d).sum::<f32>() / others.len() as f32;
        assert!(hers[0].1 > mean, "{:?} contra {mean}", hers[0]);
    }
    for pair in steps.windows(3) {
        let ((least, _), (_, best)) = (pair[0], pair[2]);
        assert!(least * EDGE[2] < best, "{least} lendária contra {best}");
    }
}

#[test]
fn the_last_drop_only_shines_with_life_at_risk() {
    let fight = |hp: f32| {
        let mut w = real_arena(SwordId::UltimaGota);
        dummy(&mut w, vec2(15.0, 0.0));
        let mut dealt = 0;
        for _ in 0..SECONDS * 60 {
            w.player.pos = w.map.center();
            w.player.impacts = 0;
            w.player.hp = hp;
            w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
            let input = play(&w, SwordId::UltimaGota);
            dealt += hits(&w.step(&input)).iter().sum::<i32>();
        }
        dealt as f32 / SECONDS as f32
    };
    let (healthy, dying) = (fight(100.0), fight(5.0));
    println!("Última Gota: {healthy} com vida, {dying} sem");
    assert!(healthy > dying * 1.05);
    // Sem vida para gastar, ela não passa das outras.
    let rivals = [
        SwordId::Podadeira,
        SwordId::FerraoRubro,
        SwordId::HasteCarmesim,
    ];
    let mean = rivals
        .map(|id| damage_per_second(id, None))
        .iter()
        .sum::<f32>()
        / 3.0;
    assert!(dying <= mean, "{dying} contra {mean}");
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
