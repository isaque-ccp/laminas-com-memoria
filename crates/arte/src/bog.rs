//! Os dois inimigos do pântano: a Víbora e o Sapo de Esporos. Todos olham para a esquerda.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};
use crate::venom::{TOXIC, VIPER};

const CELL: usize = 64;
/// O couro do sapo, a barriga dele e os cogumelos das costas.
const HIDE: Ramp = Ramp([0x1c2438, 0x34506a, 0x4f7f7c, 0x7db38c, 0xb8e0a4]);
const CAP: Ramp = Ramp([0x3a1450, 0x7a2f94, 0xb452c4, 0xe486e4, 0xffd0fa]);
const GLOW: u32 = 0xe8ffb0;

fn part() -> Part {
    Part::new(CELL, CELL)
}

/// Colunas: 4 rastejando, preparo, bote, atordoada e 4 só com os olhos fora da água.
pub fn viper() -> Sheet {
    let mut frames: Vec<Sheet> = (0..4)
        .map(|i| {
            let wave = i as f32 * TAU / 4.0;
            let body: Vec<Point> = (0..=20)
                .map(|k| {
                    let t = k as f32 / 20.0;
                    // O rabo no chão, em ondas, e o pescoço que se ergue.
                    let sway = (t * 2.2 * TAU + wave).sin() * 4.0 * (1.0 - t * 0.7);
                    let rise = ((t - 0.62).max(0.0) / 0.38).powf(1.4) * 19.0;
                    (57.0 - 38.0 * t, 50.0 + sway - rise)
                })
                .collect();
            snake(&body, Mouth::Closed(i % 2 == 0))
        })
        .collect();
    // Enrolada, com o pescoço para trás.
    let mut coil: Vec<Point> = (0..=22)
        .map(|k| {
            let t = k as f32 / 22.0;
            let turn = t * 1.75 * TAU;
            let far = 15.0 - t * 5.0;
            (
                36.0 + turn.cos() * far,
                50.0 - t * 7.0 + turn.sin() * far * 0.32,
            )
        })
        .collect();
    coil.extend([(42.0, 38.0), (44.0, 31.0), (39.0, 25.0), (32.0, 24.0)]);
    frames.push(snake(&coil, Mouth::Open));
    // Esticada no bote.
    let dart: Vec<Point> = (0..=20)
        .map(|k| {
            let t = k as f32 / 20.0;
            (60.0 - 45.0 * t, 48.0 - (t * PI).sin() * 5.0 - t * 4.0)
        })
        .collect();
    frames.push(snake(&dart, Mouth::Open));
    // Caída de lado.
    let limp: Vec<Point> = (0..=20)
        .map(|k| {
            let t = k as f32 / 20.0;
            (56.0 - 38.0 * t, 51.0 + (t * 1.5 * TAU).sin() * 3.5)
        })
        .collect();
    frames.push(snake(&limp, Mouth::Dizzy));
    frames.extend((0..4).map(eyes));
    let count = frames.len();
    Sheet::grid(&frames, count)
}

#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    /// Fechada, com ou sem a língua para fora.
    Closed(bool),
    Open,
    Dizzy,
}

fn snake(body: &[Point], mouth: Mouth) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    let last = body.len() - 1;
    let wide = |k: usize| {
        let t = k as f32 / last as f32;
        1.4 + (t * 1.25).min(1.0).powf(0.6) * 3.6
    };
    // Pedaço por pedaço, para uma volta passar na frente da outra.
    for k in 1..=last {
        let mut p = part();
        p.limb(body[k - 1], wide(k - 1), body[k], wide(k), VIPER);
        p.inside();
        let (x, y) = body[k];
        let r = wide(k);
        p.disc((x, y + r * 0.8), (r * 1.1, r * 0.42), TOXIC, 2);
        if k % 3 == 1 {
            p.disc((x, y - r * 0.45), (1.6, 1.1), TOXIC, 3);
        }
        if k % 4 == 1 && k > 1 {
            out.lay(&p);
        } else {
            out.lay_soft(&p);
        }
    }
    let (x, y) = body[last];
    let (hx, hy) = (x - 3.0, y);
    if mouth == Mouth::Open {
        // Queixo caído, garganta rosa e duas presas.
        let mut p = part();
        p.poly(
            &[
                (hx + 5.0, hy),
                (hx - 8.0, hy + 8.0),
                (hx - 3.0, hy + 10.0),
                (hx + 7.0, hy + 5.0),
            ],
            VIPER,
            2,
        );
        p.inside();
        p.poly(
            &[(hx + 4.0, hy), (hx - 7.0, hy + 7.0), (hx + 4.0, hy + 4.0)],
            CAP,
            2,
        );
        out.lay(&p);
    }
    let up = if mouth == Mouth::Open { -2.5 } else { 0.0 };
    let mut p = part();
    p.ball((hx + 1.0, hy + up), (7.0, 5.0), VIPER);
    p.ball((hx - 4.0, hy + up + 0.8), (4.6, 3.4), VIPER);
    p.inside();
    p.disc((hx + 2.0, hy + up - 3.0), (3.0, 1.2), VIPER, 4);
    p.disc((hx - 2.0, hy + up + 4.0), (6.0, 1.3), TOXIC, 3);
    out.lay(&p);
    let (ex, ey) = ((hx - 2.0) as i32, (hy + up - 1.0) as i32);
    if mouth == Mouth::Dizzy {
        out.rect(ex - 1, ey, 4, 1, INK);
    } else {
        out.rect(ex - 1, ey - 1, 4, 3, INK);
        out.rect(ex, ey - 1, 2, 2, GLOW);
        out.dot(ex, ey, INK);
    }
    let (tx, ty) = ((hx - 9.0) as i32, (hy + 2.0) as i32);
    match mouth {
        Mouth::Open => {
            for fx in [tx + 1, tx + 5] {
                out.rect(fx, ty - 1, 2, 3, 0xffffff);
                out.dot(fx, ty + 2, 0xffffff);
            }
        }
        Mouth::Closed(true) => {
            out.rect(tx - 3, ty, 4, 1, 0xff6a8a);
            out.dot(tx - 4, ty - 1, 0xff6a8a);
            out.dot(tx - 4, ty + 1, 0xff6a8a);
        }
        _ => {}
    }
    out.outlined(INK)
}

/// Dois olhos e um pedaço das costas fora da água, com anéis em volta.
fn eyes(step: usize) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    let grow = step as f32;
    let mut ring = |far: f32, color: u32| {
        for k in 0..90 {
            let turn = k as f32 / 90.0 * TAU;
            if (k / 9) % 5 != step % 5 {
                let (x, y) = (31.0 + turn.cos() * far, 52.0 + turn.sin() * far * 0.42);
                out.dot(x.round() as i32, y.round() as i32, color);
            }
        }
    };
    ring(12.0 + grow * 1.5, 0x9cf05a);
    ring(18.0 + grow * 1.5, 0x4fc24a);
    let mut p = part();
    p.ball((31.0, 51.0), (8.0, 4.4), VIPER);
    p.ball((44.0, 52.0), (3.6, 2.2), VIPER);
    p.inside();
    p.disc((31.0, 55.0), (9.0, 1.8), TOXIC, 2);
    let mut head = Sheet::new(CELL, CELL);
    head.lay(&p);
    for x in [26, 33] {
        // Pisca uma vez a cada volta.
        if step == 3 {
            head.rect(x, 50, 4, 1, INK);
        } else {
            head.rect(x, 48, 4, 4, INK);
            head.rect(x + 1, 48, 2, 3, GLOW);
        }
    }
    out.paste(&head.outlined(INK), 0, 0);
    out
}

/// Colunas: 2 parado, agachado, no ar, 2 inchado, estourado e atordoado.
pub fn toad() -> Sheet {
    // Largura e altura do corpo, quanto está no ar e quanto o papo incha.
    let poses = [
        (1.0, 1.0, 0.0, 0.0),
        (1.04, 0.95, 0.0, 0.25),
        (1.12, 0.78, 0.0, 0.0),
        (0.94, 1.08, 9.0, 0.0),
        (1.22, 1.32, 0.0, 0.85),
        (1.30, 1.42, 0.0, 1.0),
        (1.16, 0.70, 0.0, 0.0),
        (1.10, 0.84, 0.0, 0.1),
    ];
    let frames: Vec<Sheet> = poses
        .into_iter()
        .enumerate()
        .map(|(i, pose)| hopper(i, pose))
        .collect();
    Sheet::grid(&frames, frames.len())
}

fn hopper(i: usize, (sx, sy, up, swell): (f32, f32, f32, f32)) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    let floor = 56.0 - up;
    let (rx, ry) = (15.0 * sx, 10.5 * sy);
    let (cx, cy) = (34.0, floor - ry - 1.0);
    let flying = up > 0.0;
    // As pernas de trás, dobradas ou esticadas no salto.
    let mut p = part();
    if flying {
        p.limb(
            (cx + 9.0, cy + 4.0),
            4.5,
            (cx + 18.0, floor + 4.0),
            2.6,
            HIDE,
        );
        p.limb(
            (cx + 18.0, floor + 4.0),
            2.2,
            (cx + 22.0, floor + 7.0),
            2.0,
            HIDE,
        );
    } else {
        p.ball((cx + 11.0, floor - 5.5), (7.0, 5.5), HIDE);
        p.disc((cx + 10.0, floor - 1.0), (8.0, 2.0), HIDE, 1);
    }
    out.lay(&p);
    // Os cogumelos das costas, atrás do corpo.
    for (dx, size, tall) in [(9.0, 4.2, 6.0), (1.0, 5.2, 8.5), (-6.0, 3.4, 5.0)] {
        let base = (cx + dx * sx, cy - ry * 0.72);
        let top = (base.0 + dx * 0.25, base.1 - tall - swell * 2.0);
        let mut p = part();
        p.limb((base.0, base.1 + 3.0), 1.5, top, 1.3, BONE);
        out.lay(&p);
        let mut p = part();
        let size = size + swell;
        p.ball(top, (size, size * 0.72), CAP);
        p.inside();
        p.disc((top.0 - size * 0.3, top.1 - 1.0), (1.2, 0.9), CAP, 4);
        p.disc((top.0 + size * 0.45, top.1), (0.9, 0.8), TOXIC, 4);
        out.lay(&p);
    }
    // O corpo, com verrugas que brilham quando incha.
    let mut p = part();
    p.ball((cx, cy), (rx, ry), HIDE);
    p.inside();
    p.disc((cx - 3.0, cy + ry * 0.85), (rx * 0.9, ry * 0.42), BONE, 2);
    for (dx, dy, r) in [
        (0.5, -0.35, 2.2),
        (0.12, -0.6, 1.7),
        (0.72, 0.1, 1.8),
        (0.3, 0.12, 1.5),
    ] {
        let at = (cx + rx * dx, cy + ry * dy);
        p.disc(at, (r + swell, r * 0.8 + swell), TOXIC, 1);
        p.disc(
            at,
            (r * 0.6 + swell, r * 0.5 + swell),
            TOXIC,
            if swell > 0.5 { 4 } else { 2 },
        );
    }
    out.lay(&p);
    // A perna da frente.
    let mut p = part();
    let (kx, foot) = (cx - rx * 0.5, floor - 1.0);
    p.limb((kx, cy + 3.0), 3.2, (kx - 3.0, foot), 2.2, HIDE);
    p.disc((kx - 5.0, foot), (4.0, 1.6), HIDE, 3);
    out.lay(&p);
    // A cabeça larga, com os olhos no alto.
    let (hx, hy) = (cx - rx * 0.72, cy - ry * 0.30);
    let mut p = part();
    p.ball((hx, hy), (9.0, 6.6), HIDE);
    p.inside();
    p.disc((hx - 1.0, hy + 4.6), (8.0, 2.4), BONE, 3);
    out.lay(&p);
    if swell > 0.05 {
        let size = 3.5 + swell * 6.5;
        let mut p = part();
        p.ball(
            (hx - 1.0, hy + 5.0 + size * 0.45),
            (size, size * 0.82),
            TOXIC,
        );
        p.inside();
        p.disc(
            (hx - size * 0.4, hy + 3.6 + size * 0.3),
            (size * 0.28, size * 0.2),
            TOXIC,
            4,
        );
        out.lay(&p);
    }
    for dx in [4.0, -4.5] {
        let mut p = part();
        p.ball((hx + dx, hy - 6.0), (3.4, 3.2), HIDE);
        out.lay(&p);
        let (x, y) = ((hx + dx) as i32, (hy - 6.0) as i32);
        if i == 7 {
            out.rect(x - 2, y, 4, 1, INK);
        } else {
            out.rect(x - 2, y - 1, 4, 3, 0xffd36a);
            out.rect(x - 1, y, 3, 1, INK);
        }
    }
    // A boca de canto a canto.
    let (mx, my) = (hx as i32 - 7, hy as i32 + 2);
    out.rect(mx, my, 13, 1, INK);
    out.dot(mx + 13, my - 1, INK);
    // O estouro solta esporos.
    if i == 6 {
        for (dx, dy, r) in [
            (-20.0, -14.0, 2.2),
            (-9.0, -22.0, 1.8),
            (6.0, -24.0, 2.4),
            (19.0, -15.0, 2.0),
        ] {
            let mut p = part();
            p.ball((cx + dx, cy + dy + 2.0), (r, r), TOXIC);
            out.lay(&p);
        }
    }
    out.outlined(INK)
}
