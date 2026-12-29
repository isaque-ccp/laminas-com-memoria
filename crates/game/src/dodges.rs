//! Como o corpo se move na esquiva de cada espada. A distância, o tempo e a proteção são os mesmos
//! para todas: só o desenho muda.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use laminas_core::data::SwordId;
use laminas_core::math::{Vec2 as Pos, ticks};
use laminas_core::player::{DODGE_DISTANCE, DODGE_S, Player};
use macroquad::prelude::*;

use crate::aura;
use crate::sprites::Sprites;

/// Colunas da folha do jogador.
const RUN: u32 = 4;
const READY: u32 = 10;
const GUARD: u32 = 13;
const CURLED: u32 = 14;

const STONE: Color = Color::new(0.66, 0.68, 0.78, 1.0);

/// O corpo em um passo da esquiva.
pub struct Pose {
    pub col: u32,
    /// Giro para a frente, em radianos.
    pub turn: f32,
    pub high: f32,
    pub alpha: f32,
    /// Quanto do corpo está dentro do chão, em pixels.
    pub sunk: f32,
    /// Ângulo da espada em relação ao caminho. Sem ele, a espada fica guardada.
    pub sword: Option<f32>,
    /// Quantos vultos ficam para trás e a distância entre eles.
    pub ghosts: (u32, f32),
}

/// Quanto da esquiva já passou, de 0 a 1.
fn done(t: u32) -> f32 {
    (t as f32 / ticks(DODGE_S) as f32).min(1.0)
}

/// Sobe de 0 a 1 no meio da esquiva e volta.
fn arc(t: u32) -> f32 {
    (done(t) * PI).sin().max(0.0)
}

pub fn pose(sword: Option<SwordId>, t: u32) -> Pose {
    let still = Pose {
        col: CURLED,
        turn: 0.0,
        high: 0.0,
        alpha: 1.0,
        sunk: 0.0,
        sword: None,
        ghosts: (0, 0.0),
    };
    let roll = (t / 3) as f32 * FRAC_PI_2 / 1.5;
    match sword {
        None => Pose {
            turn: roll,
            high: -4.0,
            ..still
        },
        // Desliza baixo, com a lâmina para trás.
        Some(SwordId::VentoRaso) => Pose {
            col: RUN + 1,
            turn: 0.42 * arc(t).sqrt(),
            high: -1.0,
            sword: Some(0.92 * PI),
            ghosts: (4, 9.0),
            ..still
        },
        // Some no meio do caminho e volta do outro lado.
        Some(SwordId::LuaPartida) => Pose {
            col: READY,
            high: arc(t) * 5.0,
            alpha: 1.0 - 0.88 * arc(t),
            ghosts: (2, 16.0),
            ..still
        },
        // Uma cambalhota só, pesada.
        Some(SwordId::QuebraMuro) => Pose {
            turn: done(t) * TAU,
            high: -4.0,
            ..still
        },
        // Dois saltinhos de esgrima, com a ponta na frente.
        Some(SwordId::Agulha) => Pose {
            col: if t < ticks(DODGE_S) / 2 { RUN } else { RUN + 3 },
            turn: 0.12,
            high: (done(t) * TAU).sin().abs() * 5.0,
            sword: Some(0.0),
            ghosts: (2, 7.0),
            ..still
        },
        // Pirueta em pé, com a lâmina rodando junto.
        Some(SwordId::EspinhoDaRainha) => Pose {
            col: READY,
            high: arc(t) * 3.0,
            sword: Some(done(t) * 2.0 * TAU),
            ghosts: (1, 10.0),
            ..still
        },
        // Avança de ombro, em guarda.
        Some(SwordId::Juramento) => Pose {
            col: GUARD,
            turn: 0.30 * arc(t).sqrt(),
            sword: Some(-0.22 * PI),
            ghosts: (3, 8.0),
            ..still
        },
        // Afunda em uma poça e sai dela mais à frente.
        Some(SwordId::UltimaGota) => Pose {
            col: READY,
            sunk: (arc(t) * 36.0).min(32.0),
            ..still
        },
        // Rasteja em ondas, colado no chão.
        Some(SwordId::Presa) => Pose {
            col: RUN + 2,
            turn: 0.55 * arc(t).sqrt() + (done(t) * 2.0 * TAU).sin() * 0.18,
            high: -3.0 * arc(t),
            sword: Some((done(t) * 2.0 * TAU).sin() * 0.35),
            ghosts: (4, 6.0),
            ..still
        },
        // Corre com a lâmina riscando o chão, e o risco pega fogo.
        Some(SwordId::FioDaForja) => Pose {
            col: RUN,
            turn: 0.55 * arc(t).sqrt(),
            high: -2.0 * arc(t),
            sword: Some(0.80 * PI),
            ghosts: (3, 11.0),
            ..still
        },
        // Três passos secos, atiçando a cada um.
        Some(SwordId::Aticador) => Pose {
            col: RUN + 2 * (t / 4 % 2),
            turn: 0.06,
            sword: Some([0.0, 0.5, -0.5][(t / 4 % 3) as usize] * arc(t)),
            ghosts: (3, 6.0),
            ..still
        },
        // Finca a lança e salta por cima dela.
        Some(SwordId::LancaDoPortao) => Pose {
            col: READY,
            turn: -0.45 * arc(t),
            high: arc(t) * 13.0,
            sword: Some(0.5 * PI * (1.0 - 2.0 * done(t))),
            ghosts: (1, 9.0),
            ..still
        },
        // Uma volta só, com o gancho rente ao chão.
        Some(SwordId::Podadeira) => Pose {
            col: GUARD,
            turn: 0.18 * arc(t),
            sword: Some(done(t) * TAU),
            ghosts: (2, 9.0),
            ..still
        },
        // Tão rápido que quase não se vê, com a ponta à frente.
        Some(SwordId::FerraoRubro) => Pose {
            col: RUN + 3,
            turn: 0.30 * arc(t).sqrt(),
            high: ((t * 5) as f32).sin() * 1.2 * arc(t),
            alpha: 1.0 - 0.45 * arc(t),
            sword: Some(0.0),
            ghosts: (6, 5.0),
            ..still
        },
        // Arrasta a haste atrás, abrindo um sulco.
        Some(SwordId::HasteCarmesim) => Pose {
            col: RUN + 2,
            turn: 0.34 * arc(t).sqrt(),
            sword: Some(PI),
            ghosts: (2, 12.0),
            ..still
        },
        // Troca de lado a cada passo.
        Some(SwordId::LinguaBifida) => Pose {
            col: RUN + t / 4 % 4,
            turn: (done(t) * 3.0 * TAU).sin() * 0.30,
            sword: Some(if (t / 4).is_multiple_of(2) { 0.7 } else { -0.7 }),
            ghosts: (2, 13.0),
            ..still
        },
        // Um pulo de sapo, encolhido.
        Some(SwordId::Mandibula) => Pose {
            col: CURLED,
            turn: 0.25 * arc(t),
            high: arc(t) * 10.0,
            ..still
        },
        // Gira de costas, e a lança passa por último, como um rabo.
        Some(SwordId::CaudaLonga) => Pose {
            col: READY,
            high: arc(t) * 2.0,
            sword: Some(PI - done(t) * 1.5 * TAU),
            ghosts: (2, 8.0),
            ..still
        },
        // Rasteira, salto para trás, sumiço, salto com vara e rolamento.
        Some(SwordId::DuasIrmas) => Pose {
            col: RUN + 1,
            turn: 0.20 * arc(t),
            ghosts: (3, 6.0),
            ..still
        },
        Some(SwordId::FimDeTarde) => Pose {
            col: READY,
            turn: -0.25 * arc(t),
            high: arc(t) * 6.0,
            ghosts: (2, 9.0),
            ..still
        },
        Some(SwordId::VelaDeOsso) => Pose {
            col: READY,
            alpha: 1.0 - 0.60 * arc(t),
            high: arc(t) * 2.0,
            ghosts: (3, 10.0),
            ..still
        },
        Some(SwordId::CaminhoLongo) => Pose {
            col: GUARD,
            high: arc(t) * 9.0,
            sword: Some(0.5 * PI),
            ghosts: (1, 8.0),
            ..still
        },
        Some(SwordId::MaosVazias) => Pose {
            col: CURLED,
            turn: -done(t) * TAU,
            high: -2.0 * arc(t),
            ghosts: (2, 9.0),
            ..still
        },
    }
}

/// A linha em que a poça corta o corpo fica um pouco acima do fim do desenho.
const BELOW_FEET: f32 = 6.0;

impl Pose {
    /// Quanto o desenho desce para o corte ficar na altura da poça.
    pub fn down(&self) -> f32 {
        (self.sunk - BELOW_FEET).max(0.0) - self.high
    }
}

/// O lado do corpo que aparece em uma pirueta: frente, lado, costas, outro lado.
pub fn spin(t: u32) -> (u32, bool) {
    [(0, false), (1, false), (2, false), (1, true)][(t / 3) as usize % 4]
}

fn faded(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

/// O que cada esquiva deixa no caminho, na cor da peça em uso. `dir` é para onde o jogador vai.
pub fn wake(player: &Player, t: u32, dir: Pos, sprites: &Sprites) {
    let (sword, at) = (player.sword(), player.pos);
    let Some(id) = sword else { return };
    let color = crate::melee_fx::color(player, id);
    let (at, dir) = (vec2(at.x, at.y), vec2(dir.x, dir.y));
    let side = vec2(-dir.y, dir.x);
    let gone = done(t) * DODGE_DISTANCE;
    let start = at - dir * gone;
    let fade = 1.0 - done(t);
    let line = |from: Vec2, to: Vec2, wide: f32, color: Color| {
        draw_line(from.x, from.y, to.x, to.y, wide, color);
    };
    match id {
        SwordId::VentoRaso => {
            for k in 0..5 {
                let off = side * (k as f32 - 2.0) * 4.5 - vec2(0.0, 8.0);
                let long = gone.min(16.0 + (k * 7 % 5) as f32 * 5.0);
                let head = at + off - dir * (4.0 + (k * 3 % 4) as f32 * 3.0);
                line(head, head - dir * long, 1.0, faded(color, 0.75));
            }
        }
        SwordId::LuaPartida => {
            // Uma lua fica onde ele sumiu e outra o espera na chegada.
            let end = start + dir * DODGE_DISTANCE;
            for (spot, force) in [(start, fade), (end, done(t))] {
                aura::icon(
                    sprites,
                    aura::MOON + 3,
                    spot.x,
                    spot.y - 9.0,
                    0.7 + 0.5 * force,
                    done(t) * PI,
                    force * 0.9,
                );
            }
            for k in 0..6 {
                let spot = start.lerp(end, k as f32 / 5.0);
                let rise = 6.0 + ((k * 5 + t) % 12) as f32;
                let glow = faded(color, 0.9 * arc(t));
                draw_rectangle(spot.x, spot.y - rise, 1.5, 1.5, glow);
            }
        }
        SwordId::QuebraMuro => {
            // Racha o chão por onde o peso passa e levanta pedras.
            let bend = |k: i32| start + dir * (k as f32 * 7.0) + side * ((k * 5 % 7) as f32 - 3.0);
            for k in 0..(gone / 7.0) as i32 {
                let (from, to) = (bend(k), bend(k + 1));
                let way = side * if k % 2 == 0 { 9.0 } else { -9.0 };
                for (wide, color) in [(3.0, aura::NIGHT), (1.0, color)] {
                    line(from, to, wide, faded(color, 0.9));
                    line(to, to + way + dir * 3.0, wide * 0.8, faded(color, 0.9));
                }
                let hop = ((t as i32 + k * 5) % 14) as f32 / 14.0;
                let size = 2.0 + (k % 3) as f32;
                let stone = to + way * (0.6 + hop * 0.8) - vec2(0.0, (hop * PI).sin() * 12.0);
                draw_rectangle(
                    stone.x - 0.5,
                    stone.y - 0.5,
                    size + 1.0,
                    size + 1.0,
                    aura::NIGHT,
                );
                draw_rectangle(stone.x, stone.y, size, size, STONE);
            }
        }
        SwordId::Agulha => {
            // Um ponto de costura: a linha dourada em zigue-zague.
            let mut last = start - vec2(0.0, 7.0);
            for k in 1..=(gone / 8.0) as u32 {
                let bend = side * if k % 2 == 0 { 4.0 } else { -4.0 };
                let next = start + dir * (k as f32 * 8.0) + bend - vec2(0.0, 7.0);
                line(last, next, 1.0, faded(color, 0.9));
                last = next;
            }
        }
        SwordId::EspinhoDaRainha => {
            for k in 0..9 {
                let turn = k as f32 * TAU / 9.0 + done(t) * TAU;
                let far = 8.0 + arc(t) * 9.0;
                let spot = at - dir * (k % 3) as f32 * 7.0 - vec2(0.0, 9.0)
                    + Vec2::from_angle(turn) * vec2(far, far * 0.6);
                let alpha = 0.4 + 0.6 * arc(t);
                aura::icon(sprites, aura::PETAL, spot.x, spot.y, 0.7, turn * 2.0, alpha);
            }
        }
        SwordId::Juramento => {
            // Um escudo de luz abre o caminho.
            let ahead = dir.y.atan2(dir.x);
            let hub = at - vec2(0.0, 9.0) + dir * 3.0;
            for (far, wide, color) in [
                (12.0, 2.5, faded(color, 0.9)),
                (10.0, 1.0, faded(WHITE, 0.8)),
                (15.0, 1.0, faded(color, 0.5)),
            ] {
                for k in -4..4 {
                    let a = ahead + k as f32 * 0.26;
                    let from = hub + Vec2::from_angle(a) * far;
                    let to = hub + Vec2::from_angle(a + 0.26) * far;
                    line(from, to, wide, color);
                }
            }
        }
        SwordId::UltimaGota => {
            // Uma poça secando na saída e outra que anda com ele.
            for (spot, size) in [(start, 9.0 * fade), (at, 4.0 + 6.0 * arc(t))] {
                draw_ellipse(
                    spot.x,
                    spot.y,
                    size + 1.0,
                    size * 0.45 + 1.0,
                    0.0,
                    aura::NIGHT,
                );
                draw_ellipse(spot.x, spot.y, size, size * 0.45, 0.0, color);
            }
            for k in 0..(gone / 7.0) as u32 {
                let spot = start + dir * (k as f32 * 7.0) + side * ((k * 5 % 7) as f32 - 3.0);
                draw_circle(spot.x, spot.y, 1.0 + (k % 2) as f32, faded(color, 0.85));
            }
        }
        SwordId::Presa => {
            // O caminho de uma serpente: uma onda no chão, que afina para trás.
            let steps = (gone / 3.0) as u32;
            let point = |k: u32| {
                let far = k as f32 * 3.0;
                start + dir * far + side * (far * 0.21).sin() * 5.0
            };
            for (wide, color) in [(5.0, aura::NIGHT), (3.2, color), (1.0, WHITE)] {
                for k in 1..=steps {
                    let thick = wide * (k as f32 / steps as f32).sqrt();
                    let (from, to) = (point(k - 1), point(k));
                    line(from, to, thick, faded(color, 0.35 + 0.6 * fade));
                    draw_circle(to.x, to.y, thick / 2.0, faded(color, 0.35 + 0.6 * fade));
                }
            }
        }
        SwordId::FioDaForja => {
            // O risco no chão arde e apaga de trás para frente.
            for k in 0..(gone / 4.0) as u32 {
                let spot = start + dir * (k as f32 * 4.0);
                let flick = ((t + k * 5) as f32 * 0.9).sin() * 1.5;
                let tall = (3.0 + (k % 3) as f32 * 2.0 + flick) * (0.4 + 0.6 * fade);
                draw_triangle(
                    spot - vec2(2.6, 0.0),
                    spot + vec2(2.6, 0.0),
                    spot - vec2(flick * 0.4, tall + 3.0),
                    faded(aura::CRIMSON, 0.85),
                );
                draw_triangle(
                    spot - vec2(1.5, 0.0),
                    spot + vec2(1.5, 0.0),
                    spot - vec2(0.0, tall),
                    faded(color, 0.95),
                );
            }
        }
        SwordId::Aticador => {
            // Um punhado de faíscas em cada passo.
            for step in 0..3_u32 {
                let since = done(t) * 3.0 - step as f32;
                if !(0.0..=1.6).contains(&since) {
                    continue;
                }
                let foot = start + dir * (DODGE_DISTANCE * step as f32 / 3.0);
                for k in 0..7 {
                    let way = Vec2::from_angle(-PI * (0.12 + k as f32 * 0.127));
                    let p = foot + way * since * 15.0 + vec2(0.0, since * since * 5.0);
                    let spark = if k % 2 == 0 { WHITE } else { color };
                    line(p, p - way * 3.0, 1.2, faded(spark, 1.0 - since / 1.7));
                }
            }
        }
        SwordId::LancaDoPortao => {
            // A marca de onde a lança fincou, e o arco do salto.
            let foot = start + dir * 6.0;
            let ring = done(t) * 11.0;
            draw_ellipse_lines(
                foot.x,
                foot.y,
                ring,
                ring * 0.5,
                0.0,
                1.5,
                faded(color, fade),
            );
            for k in 0..10 {
                let part = done(t) * k as f32 / 10.0;
                let p = start + dir * DODGE_DISTANCE * part;
                let high = (part * PI).sin() * 13.0 + 8.0;
                draw_circle(p.x, p.y - high, 1.3, faded(color, 0.3 + part * 0.6));
            }
        }
        SwordId::Podadeira => {
            // Um corte redondo e as folhas que ele solta.
            let turn = dir.y.atan2(dir.x) + done(t) * TAU;
            for k in 0..14 {
                let a = turn - k as f32 * 0.16;
                let p = at - vec2(0.0, 3.0) + Vec2::from_angle(a) * vec2(17.0, 9.0);
                let size = 2.6 - k as f32 * 0.17;
                draw_circle(p.x, p.y, size, faded(color, 0.9 - k as f32 * 0.06));
            }
            for k in 0..6 {
                let spot =
                    start + dir * (k as f32 * gone / 6.0) + side * ((k * 7 % 11) as f32 - 5.0);
                let turn = k as f32 + t as f32 * 0.2;
                aura::icon(
                    sprites,
                    aura::PETAL,
                    spot.x,
                    spot.y - 4.0,
                    0.6,
                    turn,
                    fade.max(0.2),
                );
            }
        }
        SwordId::FerraoRubro => {
            // Furos vermelhos em linha, como uma picada atrás da outra.
            for k in 0..(gone / 6.0) as u32 {
                let p = start + dir * (k as f32 * 6.0) - vec2(0.0, 8.0);
                let long = 4.0 - (k % 2) as f32 * 2.0;
                line(
                    p - side * long,
                    p + side * long,
                    1.0,
                    faded(color, 0.4 + 0.5 * fade),
                );
                draw_circle(p.x, p.y, 1.4, faded(WHITE, 0.9 * fade));
            }
        }
        SwordId::HasteCarmesim => {
            // Um sulco que se enche.
            for (wide, color) in [(6.0, aura::NIGHT), (4.0, color), (1.2, aura::PINK)] {
                let to = at - dir * 7.0;
                if gone > 7.0 {
                    line(start, to, wide * (0.35 + 0.65 * fade), faded(color, 0.9));
                }
            }
            for k in 0..(gone / 9.0) as u32 {
                let way = if k % 2 == 0 { 6.0 } else { -6.0 };
                let spot = start + dir * (k as f32 * 9.0) + side * way * (0.5 + done(t));
                draw_circle(spot.x, spot.y, 1.6, faded(color, 0.8));
            }
        }
        SwordId::LinguaBifida => {
            // Duas pontas que se abrem na chegada.
            for way in [-1.0, 1.0] {
                let mut last = start - vec2(0.0, 6.0);
                for k in 1..=(gone / 5.0) as u32 {
                    let far = k as f32 * 5.0;
                    let open = (far / DODGE_DISTANCE).powi(2) * 13.0;
                    let next = start + dir * far + side * way * open - vec2(0.0, 6.0);
                    line(last, next, 2.6, faded(aura::NIGHT, 0.5));
                    line(last, next, 1.5, faded(color, 0.95));
                    last = next;
                }
            }
        }
        SwordId::Mandibula => {
            // Dois arcos de dentes que se fecham onde ele cai.
            let hub = start + dir * DODGE_DISTANCE;
            let open = 13.0 * (1.0 - done(t).powi(3));
            for way in [-1.0, 1.0] {
                for k in -2..=2 {
                    let bend = 4.0 - (k * k) as f32;
                    let root = hub + side * k as f32 * 5.0 + dir * way * (open + 4.0 + bend);
                    let tip = root - dir * way * 6.0;
                    let (a, b) = (root - side * 2.4, root + side * 2.4);
                    draw_triangle(a, b, tip, faded(aura::NIGHT, 0.6));
                    let (a, b) = (root - side * 1.6, root + side * 1.6);
                    draw_triangle(a, b, tip, faded(color, 0.3 + 0.7 * done(t)));
                }
            }
        }
        SwordId::CaudaLonga => {
            // Um rabo de escamas que chega atrasado.
            let turn = dir.y.atan2(dir.x) + PI - done(t) * 1.5 * TAU;
            for k in 0..11 {
                let a = turn + k as f32 * 0.22;
                let far = 8.0 + k as f32 * 1.7;
                let p = at - vec2(0.0, 6.0) + Vec2::from_angle(a) * vec2(far, far * 0.6);
                let size = 3.2 - k as f32 * 0.24;
                draw_circle(p.x, p.y, size + 0.8, faded(aura::NIGHT, 0.6));
                let scale = if k % 2 == 0 { color } else { aura::VIOLET };
                draw_circle(p.x, p.y, size, faded(scale, 0.95));
            }
        }
        SwordId::DuasIrmas => {
            for sign in [-1.0, 1.0] {
                let tip = at - vec2(0.0, 6.0) + side * sign * 3.0;
                let tail = tip - dir * gone + side * sign * 6.0;
                line(tail, tip, 3.0, faded(aura::NIGHT, fade));
                line(tail, tip, 1.0, faded(color, 0.9));
            }
        }
        SwordId::FimDeTarde => {
            for i in 0..3 {
                let p = at - dir * (i as f32 * 7.0 + 5.0) - vec2(0.0, 7.0 + arc(t) * 5.0);
                for sign in [-1.0, 1.0] {
                    let tail = p - dir * 5.0 + side * sign * 4.0;
                    line(p, tail, 3.0, faded(aura::NIGHT, 0.8 * arc(t)));
                    line(p, tail, 1.4, faded(aura::GOLDEN, arc(t)));
                }
            }
        }
        SwordId::VelaDeOsso => {
            for i in 0..8 {
                let p = start + dir * (gone * i as f32 / 8.0)
                    + side * (i as f32 * 2.4).sin() * 7.0 - vec2(0.0, 12.0 * done(t));
                draw_circle(p.x, p.y, 3.0, faded(aura::NIGHT, arc(t)));
                draw_circle(p.x, p.y, 2.4, faded(aura::VIOLET, arc(t)));
                draw_circle(p.x, p.y, 1.0, faded(WHITE, fade));
            }
        }
        SwordId::CaminhoLongo => {
            let pivot = start + dir * (DODGE_DISTANCE * 0.5);
            for r in [4.0, 9.0] {
                draw_circle_lines(pivot.x, pivot.y, r + done(t) * 5.0, 2.5, faded(aura::NIGHT, fade));
                draw_circle_lines(pivot.x, pivot.y, r + done(t) * 5.0, 1.0, faded(color, arc(t)));
            }
        }
        SwordId::MaosVazias => {
            for i in 0..7 {
                let p = at - dir * (gone * i as f32 / 7.0) + side * (i as f32 * 4.0).sin() * 5.0;
                let r = 1.0 + (i % 3) as f32;
                draw_circle(p.x, p.y, r + 0.8, faded(aura::NIGHT, fade));
                draw_circle(p.x, p.y, r, faded(color, arc(t)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dodge_ends_on_the_feet_and_looks_like_no_other() {
        let last = ticks(DODGE_S);
        let mut looks = Vec::new();
        for id in SwordId::ALL {
            let end = pose(Some(id), last);
            assert!(end.alpha > 0.95, "{id:?}");
            assert!(end.sunk < 1.0, "{id:?}");
            assert!(end.high < 1.0, "{id:?}");
            let way = |t: u32| {
                let p = pose(Some(id), t);
                let sword = p.sword.map(|a| (a * 10.0) as i32);
                (
                    p.col,
                    (p.turn * 10.0) as i32,
                    (p.alpha * 10.0) as i32,
                    p.sunk as i32,
                    sword,
                )
            };
            let look: Vec<_> = (0..last).map(way).collect();
            assert!(!looks.contains(&look), "{id:?} repete outra esquiva");
            looks.push(look);
        }
    }
}
