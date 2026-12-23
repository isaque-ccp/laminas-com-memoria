//! O que as espadas guardam, mostrado em volta do jogador e dos inimigos.

use std::f32::consts::{PI, TAU};

use laminas_core::blood::Burst;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::enemy::{Enemy, EnemyState, MAX_DOSES};
use laminas_core::field::Rampart;
use laminas_core::lands::Realm;
use laminas_core::math::{Vec2 as Pos, ticks};
use laminas_core::player::{Action, Player};
use laminas_core::soul::{FULL_MOON, charge_level};
use laminas_core::technique::{TIDE_DEPTH, TIDE_HALF};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::hud::{DARK, GOLD, LIFE, ORANGE, SKY};
use crate::sprites::{Look, Sheet, Sprites};

/// Quadros da folha `souls.png`.
pub const MOON: u32 = 0;
pub const ROSE: u32 = 4;
pub const WIND: u32 = 6;
pub const BLOCK: u32 = 8;
pub const NEEDLE: u32 = 10;
pub const OATH: u32 = 12;
const DROP: u32 = 13;
pub const SHARD: u32 = 14;
pub const PETAL: u32 = 15;
/// O aviso dos ataques especiais.
pub const ALARM: u32 = 16;
pub const BLOOD: u32 = 17;
/// Uma dose do veneno da Presa.
pub const FANG: u32 = 19;

/// Quadros da folha `works.png`.
pub const RUBBLE: u32 = 3;
const ROOTS: u32 = 4;

pub const VIOLET: Color = Color::new(0.68, 0.62, 1.0, 1.0);
pub const CRIMSON: Color = Color::new(0.98, 0.36, 0.44, 1.0);
/// Sombra sob os avisos do chão.
pub const NIGHT: Color = Color::new(0.12, 0.06, 0.24, 1.0);
pub const VENOM: Color = Color::new(0.56, 0.94, 0.38, 1.0);
pub const PINK: Color = Color::new(1.0, 0.56, 0.68, 1.0);

/// A cor de cada espada, a mesma do rastro dela.
pub const GOLDEN: Color = Color::new(1.0, 0.82, 0.36, 1.0);

pub fn color_of(sword: SwordId) -> Color {
    match sword {
        SwordId::VentoRaso => SKY,
        SwordId::QuebraMuro => Color::new(0.95, 0.74, 0.36, 1.0),
        SwordId::Agulha => GOLD,
        SwordId::LuaPartida => VIOLET,
        SwordId::EspinhoDaRainha => PINK,
        SwordId::Juramento => ORANGE,
        SwordId::UltimaGota => CRIMSON,
        SwordId::Presa => VENOM,
        SwordId::FioDaForja => Color::new(1.0, 0.70, 0.32, 1.0),
        SwordId::Aticador => Color::new(1.0, 0.84, 0.36, 1.0),
        SwordId::LancaDoPortao => Color::new(0.98, 0.56, 0.42, 1.0),
        SwordId::Podadeira => Color::new(0.86, 0.24, 0.42, 1.0),
        SwordId::FerraoRubro => Color::new(1.0, 0.46, 0.66, 1.0),
        SwordId::HasteCarmesim => Color::new(0.98, 0.38, 0.32, 1.0),
        SwordId::LinguaBifida => Color::new(0.76, 0.52, 1.0, 1.0),
        SwordId::Mandibula => Color::new(0.82, 0.92, 0.34, 1.0),
        SwordId::CaudaLonga => Color::new(0.40, 0.88, 0.68, 1.0),
    }
}

fn faded(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// Um ícone centrado em (`x`, `y`).
pub fn icon(sprites: &Sprites, frame: u32, x: f32, y: f32, scale: f32, turn: f32, alpha: f32) {
    let look = Look {
        turn,
        scale,
        tint: faded(WHITE, alpha),
        ..Look::default()
    };
    sprites.draw(Sheet::Souls, frame, (x - 8.0, y - 8.0), look);
}

/// O círculo dourado no chão que marca o campeão de um covil.
pub fn crown(at: laminas_core::math::Vec2, clock: u32) {
    let (x, y) = (at.x, at.y + 4.0);
    let beat = (clock as f32 / 14.0).sin() * 0.5 + 0.5;
    let faint = |a: f32| Color { a, ..GOLDEN };
    draw_ellipse(x, y, 15.0, 6.5, 0.0, faint(0.12 + beat * 0.08));
    draw_ellipse_lines(x, y, 15.0, 6.5, 0.0, 1.0, faint(0.55 + beat * 0.3));
    for i in 0..4 {
        let a = clock as f32 / 50.0 + i as f32 * TAU / 4.0;
        let (px, py) = (x + a.cos() * 15.0, y + a.sin() * 6.5);
        draw_rectangle(px - 1.0, py - 1.0, 2.0, 2.0, GOLDEN);
    }
}

/// Marcas no chão, embaixo de todo mundo: rachaduras da carga da Quebra-Muro.
pub fn ground(player: &Player, clock: u32) {
    let (Action::Charge { t, .. }, Some(SwordId::QuebraMuro)) = (&player.action, player.sword())
    else {
        return;
    };
    let level = charge_level(*t);
    let (x, y) = (player.pos.x, player.pos.y + 3.0);
    let grow = (*t as f32 / 60.0).min(1.0);
    for k in 0..7 {
        let a = k as f32 * TAU / 7.0 + 0.3;
        let mut from = vec2(x, y) + Vec2::from_angle(a) * 4.0;
        for step in 0..4 {
            let bend = ((k * 7 + step * 3) as f32).sin() * 0.6;
            let to = from + Vec2::from_angle(a + bend) * vec2(1.0, 0.6) * 6.0 * grow;
            draw_line(from.x, from.y, to.x, to.y, 1.5, DARK);
            if level > 1 {
                let hot = if level == 3 { ORANGE } else { GOLD };
                draw_line(from.x, from.y, to.x, to.y, 0.5, hot);
            }
            from = to;
        }
    }
    // Pedrinhas que sobem com a força.
    for k in 0..u32::from(level) * 4 {
        let a = k as f32 * 2.4;
        let rise = ((clock + k * 11) % 36) as f32 / 36.0;
        let at = vec2(x, y) + Vec2::from_angle(a) * vec2(9.0 + (k % 3) as f32 * 4.0, 6.0);
        let size = 1.0 + (k % 3) as f32 * 0.5;
        let py = at.y - rise * 20.0;
        draw_rectangle(
            at.x - 0.5,
            py - 0.5,
            size + 1.0,
            size + 1.0,
            faded(DARK, 1.0 - rise),
        );
        let stone = Color::new(0.66, 0.68, 0.78, 1.0 - rise);
        draw_rectangle(at.x, py, size, size, stone);
    }
}

/// O mundo escurece em volta enquanto dura o tempo lento.
pub fn slow_time(view: Rect, left: u32) {
    // Entra de uma vez e sai aos poucos.
    let force = (left as f32 / 18.0).min(1.0);
    let night = Color::new(0.10, 0.08, 0.34, 0.42 * force);
    draw_rectangle(view.x, view.y, view.w, view.h, night);
    for i in 0..10 {
        // As bordas fecham em faixas.
        let (d, a) = (i as f32 * 2.5, 0.055 * force);
        draw_rectangle_lines(
            view.x + d,
            view.y + d,
            view.w - d * 2.0,
            view.h - d * 2.0,
            5.0,
            faded(DARK, a * (10 - i) as f32 / 5.0),
        );
    }
}

/// O fio que uma esquiva perfeita deixa na lâmina, de `hand` até `tip`.
pub fn edge(hand: Vec2, tip: Vec2, left: u32, clock: u32, sprites: &Sprites) {
    let alpha = (left as f32 / 25.0).min(1.0);
    let from = hand.lerp(tip, 0.3);
    draw_line(from.x, from.y, tip.x, tip.y, 3.0, faded(SKY, 0.35 * alpha));
    draw_line(from.x, from.y, tip.x, tip.y, 1.0, faded(WHITE, 0.9 * alpha));
    // Uma centelha corre pelo fio.
    let at = from.lerp(tip, (clock % 24) as f32 / 24.0);
    let look = Look {
        scale: 0.8,
        tint: faded(WHITE, alpha),
        ..Look::default()
    };
    sprites.draw(Sheet::Fx, 9, (at.x - 8.0, at.y - 8.0), look);
}

/// Onde o ataque especial de um inimigo vai cair, no chão. `bright` põe um contorno claro, para
/// chãos em que o roxo se perde.
pub fn trick_mark(enemy: &Enemy, reach: f32, clock: u32, bright: bool) {
    let pulse = if (clock / 5).is_multiple_of(2) {
        0.30
    } else {
        0.18
    };
    let (at, grown) = match (enemy.state, enemy.kind) {
        (EnemyState::Strike { .. }, EnemyKind::Slime | EnemyKind::Bragar) => {
            if !enemy.airborne() {
                return;
            }
            // O anel de dentro cresce até a queda.
            (enemy.mark, enemy.flown())
        }
        (
            EnemyState::Windup { left },
            EnemyKind::Skeleton | EnemyKind::Warden | EnemyKind::Toad,
        ) => (enemy.pos, 1.0 - (left as f32 / 45.0).min(1.0)),
        _ => return,
    };
    draw_circle(at.x, at.y, reach, faded(VIOLET, pulse));
    if bright {
        draw_circle(at.x, at.y, reach, faded(NIGHT, 0.30));
        draw_circle_lines(at.x, at.y, reach + 1.5, 1.5, WHITE);
    }
    draw_circle_lines(at.x, at.y, reach, 1.5, VIOLET);
    draw_circle_lines(at.x, at.y, reach * grown, 1.0, WHITE);
}

/// O caminho de uma estocada de lança: uma faixa no chão, com uma ponta que avança até o golpe.
/// `half` é metade da largura.
pub fn lane(at: Pos, dir: Pos, (long, half): (f32, f32), grown: f32, clock: u32) {
    let pulse = if (clock / 5).is_multiple_of(2) {
        0.34
    } else {
        0.20
    };
    let (from, ahead) = (vec2(at.x, at.y), vec2(dir.x, dir.y));
    let side = ahead.perp() * half;
    let to = from + ahead * long;
    draw_triangle(from + side, from - side, to + side, faded(VIOLET, pulse));
    draw_triangle(from - side, to - side, to + side, faded(VIOLET, pulse));
    for edge in [side, -side] {
        let (a, b) = (from + edge, to + edge);
        draw_line(a.x, a.y, b.x, b.y, 1.5, VIOLET);
    }
    let tip = from + ahead * long * grown.clamp(0.0, 1.0);
    let (a, b) = (tip + side, tip - side);
    draw_line(a.x, a.y, b.x, b.y, 1.5, WHITE);
}

/// A cor do que vai subir de um círculo.
pub fn burst_color(kind: Burst) -> Color {
    match kind {
        Burst::Blood => LIFE,
        Burst::Fire => ORANGE,
        Burst::Venom => VENOM,
    }
}

/// Um círculo que vai ferir quem estiver dentro. `grown`, de 0 a 1, é quanto do aviso já passou.
/// O contorno claro o separa do chão vermelho do Jardim.
pub fn danger(at: Pos, radius: f32, grown: f32, clock: u32, color: Color) {
    let pulse = if (clock / 5).is_multiple_of(2) {
        0.42
    } else {
        0.28
    };
    draw_circle(at.x, at.y, radius, faded(NIGHT, 0.45));
    draw_circle(at.x, at.y, radius * grown, faded(color, pulse));
    draw_circle_lines(at.x, at.y, radius + 1.0, 1.5, WHITE);
    draw_circle_lines(at.x, at.y, radius, 1.0, color);
}

/// O véu de Akane: gotas em volta dela enquanto os golpes leves não passam.
pub fn veil(at: Pos, clock: u32) {
    let (x, y) = (at.x, at.y - 13.0);
    for k in 0..7 {
        let a = clock as f32 / 18.0 + k as f32 * TAU / 7.0;
        let (px, py) = (
            x + a.cos() * 15.0,
            y + a.sin() * 7.0 + (a * 2.0).cos() * 5.0,
        );
        let tail = vec2(px + a.sin() * 5.0, py - a.cos() * 2.5);
        draw_line(px, py, tail.x, tail.y, 1.5, faded(LIFE, 0.55));
        draw_circle(px, py, 2.4, DARK);
        draw_circle(px, py, 1.7, LIFE);
        draw_rectangle(px - 0.8, py - 1.0, 1.0, 1.0, PINK);
    }
}

/// O sangue que corre de uma poça até quem a bebe.
pub fn stream(from: Pos, to: Pos, clock: u32) {
    let (a, b) = (vec2(from.x, from.y), vec2(to.x, to.y - 12.0));
    let side = (b - a).perp().normalize_or_zero();
    let at = |t: f32| {
        let sway = (t * 9.0 - clock as f32 / 7.0).sin() * 4.0 * (t * PI).sin();
        a.lerp(b, t) + side * sway - vec2(0.0, (t * PI).sin() * 10.0)
    };
    for (wide, color) in [(3.5, DARK), (2.2, LIFE), (0.7, WHITE)] {
        for i in 0..14 {
            let (p, q) = (at(i as f32 / 14.0), at((i + 1) as f32 / 14.0));
            draw_line(p.x, p.y, q.x, q.y, wide, color);
        }
    }
    // Gotas que sobem pelo fio.
    for k in 0..4 {
        let p = at(((clock + k * 9) % 36) as f32 / 36.0);
        draw_circle(p.x, p.y, 2.4, DARK);
        draw_circle(p.x, p.y, 1.8, PINK);
    }
}

/// A Maré Rubra: uma crista larga de sangue que corre para `dir`.
pub fn tide(at: Pos, dir: Pos, clock: u32) {
    let (ahead, side) = (vec2(dir.x, dir.y), vec2(-dir.y, dir.x));
    let middle = vec2(at.x, at.y - 3.0);
    // Curva para trás nas pontas, com a borda ondulando.
    let crest = |t: f32, back: f32| {
        let curl = t * t * 13.0 + (t * 8.0 + clock as f32 / 3.0).sin() * 1.5;
        middle + side * (t * TIDE_HALF) + ahead * (TIDE_DEPTH - curl - back)
    };
    for (wide, back, color) in [
        (13.0, 5.0, faded(NIGHT, 0.85)),
        (10.5, 5.0, Color::new(0.62, 0.08, 0.20, 1.0)),
        (6.0, 3.0, LIFE),
        (1.5, -0.5, WHITE),
    ] {
        for i in -8..8 {
            let (a, b) = (i as f32 / 8.0, (i + 1) as f32 / 8.0);
            let (p, q) = (crest(a, back), crest(b, back));
            // Fina nas pontas.
            let thick = wide * (1.0 - (a + b).abs() / 2.0 * 0.75);
            draw_line(p.x, p.y, q.x, q.y, thick, color);
            draw_circle(q.x, q.y, thick / 2.0, color);
        }
    }
    // Respingos que ficam para trás.
    for k in 0..12 {
        let t = (k as f32 * 2.4).sin();
        let age = ((clock + k * 5) % 18) as f32 / 18.0;
        let p = crest(t, 10.0 + age * 20.0) - vec2(0.0, (age * PI).sin() * 6.0);
        draw_circle(p.x, p.y, 2.2 * (1.0 - age) + 0.8, faded(DARK, 1.0 - age));
        draw_circle(p.x, p.y, 2.2 * (1.0 - age), faded(LIFE, 1.0 - age));
    }
}

/// O que envolve o jogador, por cima da luz do lugar.
pub fn around(player: &Player, sprites: &Sprites, clock: u32) {
    let Some(sword) = player.sword() else { return };
    let (x, y) = (player.pos.x, player.pos.y - 6.0);
    let soul = &player.soul;
    let t = clock as f32;
    match sword {
        SwordId::VentoRaso => {
            for k in 0..soul.wind {
                // Um fio de vento por acerto, cada um em uma altura.
                let start = t / 7.0 + f32::from(k) * 1.9;
                let height = y + 8.0 - f32::from(k) * 4.5;
                let wide = 11.0 + (t / 11.0 + f32::from(k)).sin() * 1.5;
                let point = |i: f32| {
                    let a = start + i * 0.32;
                    vec2(x + a.cos() * wide, height + a.sin() * 3.0)
                };
                for i in 0..6 {
                    let (a, b) = (point(i as f32), point(i as f32 + 1.0));
                    let color = faded(SKY, 0.15 + i as f32 * 0.14);
                    draw_line(a.x, a.y, b.x, b.y, 1.0, color);
                }
            }
        }
        SwordId::LuaPartida if soul.moon == FULL_MOON => {
            let beat = (t / 14.0).sin() * 0.06;
            draw_circle(x, y - 4.0, 17.0, faded(VIOLET, 0.13 + beat));
            draw_circle_lines(x, y - 4.0, 17.0, 0.5, faded(VIOLET, 0.75));
            icon(sprites, MOON + 3, x, y - 21.0, 0.9, 0.0, 1.0);
        }
        SwordId::EspinhoDaRainha => {
            for k in 0..soul.roses {
                let a = t / 24.0 + f32::from(k) * TAU / 3.0;
                let (rx, ry) = (x + a.cos() * 14.0, y + 2.0 + a.sin() * 6.0);
                icon(sprites, ROSE, rx, ry, 0.62, 0.0, 1.0);
            }
        }
        SwordId::Juramento if soul.oath > 0.0 => {
            let force = soul.filled(sword);
            for k in 0..(force * 14.0) as u32 + 2 {
                let rise = ((clock + k * 13) % 40) as f32 / 40.0;
                let a = k as f32 * 2.4;
                let (fx, fy) = (x + a.cos() * (10.0 - rise * 4.0), y + 9.0 - rise * 24.0);
                let color = if k % 2 == 0 { ORANGE } else { GOLD };
                let size = 2.0 - rise * 1.2;
                draw_rectangle(fx, fy, size, size, faded(color, 1.0 - rise));
            }
            if force >= 1.0 {
                draw_circle_lines(x, y, 15.0 + (t / 9.0).sin(), 1.0, faded(ORANGE, 0.8));
            }
        }
        SwordId::UltimaGota => {
            // As gotas à espera de um golpe leve. Piscam antes de secar.
            let drying = soul.drops_left() < 60 && (clock / 5).is_multiple_of(2);
            for k in 0..soul.drops {
                let a = t / 20.0 + f32::from(k) * TAU / 3.0;
                let (bx, by) = (x + a.cos() * 14.0, y + 2.0 + a.sin() * 6.0);
                let alpha = if drying { 0.35 } else { 1.0 };
                icon(sprites, BLOOD, bx, by, 0.55, 0.0, alpha);
            }
        }
        id if id.realm() == Some(Realm::Blood) && soul.thirsty() => {
            // Uma gota avisa que o próximo acerto traz vida.
            let a = t / 20.0;
            let (bx, by) = (x + a.cos() * 14.0, y + 2.0 + a.sin() * 6.0);
            icon(sprites, BLOOD, bx, by, 0.5, 0.0, 0.9);
        }
        SwordId::QuebraMuro => {
            if let Action::Charge { t: held, .. } = &player.action {
                let level = charge_level(*held);
                let since = [0, 30, 60][usize::from(level) - 1];
                // Cada nível novo abre um anel.
                let ring = (held - since) as f32 / 12.0;
                if level > 1 && ring < 1.0 {
                    let color = if level == 3 { ORANGE } else { GOLD };
                    draw_circle_lines(x, y, 8.0 + ring * 22.0, 2.0, faded(color, 1.0 - ring));
                }
            }
        }
        _ => {}
    }
}

/// Bolhas verdes em volta de quem está envenenado.
pub fn sickness(player: &Player, clock: u32) {
    if player.venom <= 0.0 || !player.alive() {
        return;
    }
    let (x, y) = (player.pos.x, player.pos.y);
    let count = if player.sick {
        9
    } else {
        (player.venom * 5.0) as u32 + 1
    };
    if player.sick {
        let beat = 0.16 + (clock as f32 / 9.0).sin() * 0.06;
        draw_circle(x, y - 8.0, 14.0, faded(VENOM, beat));
    }
    for k in 0..count {
        let rise = ((clock + k * 17) % 46) as f32 / 46.0;
        let bx = x + (k as f32 * 2.4).sin() * 9.0 + (rise * 7.0 + k as f32).sin() * 1.5;
        let by = y + 3.0 - rise * 25.0;
        let size = (1.0 + (k % 3) as f32 * 0.6) * (1.0 - rise * 0.4);
        draw_circle(bx, by, size + 0.8, faded(DARK, 1.0 - rise));
        draw_circle(bx, by, size, faded(VENOM, 1.0 - rise));
    }
}

/// Agulhas, veneno, sangue e raízes em um inimigo.
pub fn on_enemy(enemy: &Enemy, sprites: &Sprites, clock: u32) {
    let (x, y) = (enemy.pos.x, enemy.pos.y - 6.0);
    for k in 0..enemy.stitches {
        let a = f32::from(k) * 1.05 - 2.4;
        // As agulhas tremem quando a linha está completa.
        let shake = if enemy.stitches == laminas_core::enemy::MAX_STITCHES {
            (clock as f32 / 2.0 + f32::from(k)).sin() * 0.12
        } else {
            0.0
        };
        let (nx, ny) = (x + a.cos() * 6.5, y + a.sin() * 6.0);
        icon(sprites, NEEDLE, nx, ny, 0.72, a + PI / 4.0 + shake, 1.0);
    }
    for k in 0..enemy.doses {
        // As doses rodeiam o alvo e pulsam quando estão completas.
        let a = clock as f32 / 30.0 + f32::from(k) * TAU / f32::from(MAX_DOSES);
        let full = enemy.doses == MAX_DOSES;
        let size = if full {
            0.72 + (clock as f32 / 6.0).sin() * 0.08
        } else {
            0.6
        };
        let (dx, dy) = (x + a.cos() * 13.0, y - 2.0 + a.sin() * 7.0);
        icon(sprites, FANG, dx, dy, size, 0.0, 1.0);
    }
    if enemy.burning > 0 {
        // As chamas morrem junto com o fogo.
        let force = (enemy.burning as f32 / 60.0).min(1.0);
        for k in 0..7 {
            let rise = ((clock + k * 9) % 30) as f32 / 30.0;
            let sway = ((clock + k * 17) as f32 / 9.0).sin() * 1.5;
            let (fx, fy) = (x + (k as f32 - 3.0) * 2.6 + sway, y + 8.0 - rise * 20.0);
            let size = (3.4 - rise * 2.6) * (0.5 + force * 0.5);
            let color = if k % 3 == 0 { GOLD } else { ORANGE };
            draw_rectangle(
                fx - 0.5,
                fy - 0.5,
                size + 1.0,
                size + 1.0,
                faded(NIGHT, 0.4),
            );
            draw_rectangle(fx, fy, size, size, faded(color, 1.0 - rise * 0.7));
        }
    }
    if enemy.bleeding() {
        for k in 0..3 {
            let fall = ((clock + k * 14) % 42) as f32 / 42.0;
            let dx = (k as f32 - 1.0) * 5.0;
            let frame = if k == 1 { PETAL } else { DROP };
            let turn = if k == 1 { fall * 5.0 } else { 0.0 };
            icon(
                sprites,
                frame,
                x + dx,
                y + fall * 13.0,
                0.6,
                turn,
                1.0 - fall * 0.8,
            );
        }
    }
    if enemy.rooted > 0 {
        let grown = enemy.rooted < ticks(1.9);
        // No fim, as raízes tremem antes de soltar.
        let shake = if enemy.rooted < 30 && (enemy.rooted / 3).is_multiple_of(2) {
            0.7
        } else {
            0.0
        };
        let at = (enemy.pos.x - 16.0 + shake, enemy.pos.y - 21.0);
        sprites.draw(Sheet::Works, ROOTS + u32::from(grown), at, Look::default());
    }
}

/// Os fios da Agulha: entre os costurados e até a mão de quem guarda pontos.
pub fn threads(world: &World, clock: u32) {
    let chest = |p: Pos| vec2(p.x, p.y - 6.0);
    let line = |a: Vec2, b: Vec2, alpha: f32, wide: f32| {
        // A linha pende no meio e balança.
        let sag = 5.0 + (clock as f32 / 16.0).sin() * 1.5;
        let at = |i: f32| a.lerp(b, i / 10.0) + vec2(0.0, (i / 10.0 * PI).sin() * sag);
        for i in 0..10 {
            let (p, q) = (at(i as f32), at(i as f32 + 1.0));
            draw_line(p.x, p.y, q.x, q.y, wide + 1.0, faded(DARK, alpha * 0.6));
            draw_line(p.x, p.y, q.x, q.y, wide, faded(GOLD, alpha));
        }
    };
    let place = |id: u32| world.enemies.iter().find(|e| e.id == id).map(|e| e.pos);
    if let Some(thread) = &world.thread {
        let alpha = (thread.left as f32 / 40.0).min(1.0);
        let mut ids = thread.ids.iter().filter_map(|id| place(*id));
        if let Some(first) = ids.next() {
            for other in ids {
                line(chest(first), chest(other), alpha, 1.0);
            }
        }
    }
    if world.player.sword() == Some(SwordId::Agulha) {
        for enemy in world.enemies.iter().filter(|e| e.stitches > 0) {
            if (enemy.pos - world.player.pos).length() < 140.0 {
                let alpha = 0.12 * f32::from(enemy.stitches);
                line(chest(world.player.pos), chest(enemy.pos), alpha, 0.5);
            }
        }
    }
}

/// Uma pedra do muro, que sobe do chão e treme antes de cair.
pub fn block(rampart: &Rampart, n: usize, sprites: &Sprites) {
    let at = rampart.blocks[n];
    let age = ticks(laminas_core::field::RAMPART_S) - rampart.left;
    let shown = ((age as f32 + 1.0) / 9.0).min(1.0);
    let ending = rampart.left < 45;
    let shake = if ending && (rampart.left / 3).is_multiple_of(2) {
        0.5
    } else {
        0.0
    };
    // Só a parte que já saiu do chão aparece.
    let tall = 58.0 * shown;
    let source = Rect::new(n as f32 * 64.0, 0.0, 64.0, tall);
    let foot = at.y + 6.0;
    let to = Rect::new(at.x - 16.0 + shake, foot - tall / 2.0, 32.0, tall / 2.0);
    sprites.piece(Sheet::Works, source, to, WHITE);
}

/// Pétalas de quem usa a Roseira.
pub fn rose_storm(at: Pos, t: u32, sprites: &Sprites) {
    for i in 0..12_u32 {
        let angle = i as f32 * TAU / 12.0 + t as f32 / 11.0;
        let away = 17.0 + (t as f32 / 6.0 + i as f32).sin() * 3.0;
        let (x, y) = (
            at.x + angle.cos() * away,
            at.y - 5.0 + angle.sin() * away * 0.7,
        );
        if i % 4 == 0 {
            icon(sprites, ROSE, x, y, 0.6, 0.0, 1.0);
        } else {
            icon(sprites, PETAL, x, y, 0.9, angle * 2.0, 1.0);
        }
    }
    let ring = faded(LIFE, 0.6);
    draw_ellipse_lines(at.x, at.y - 5.0, 21.0, 15.0, 0.0, 0.5, ring);
}
