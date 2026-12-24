//! O que as espadas guardam e o que as técnicas deixam no mundo.

use std::f32::consts::TAU;

use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, hex, paint::*};

const MOON: Ramp = Ramp([0x2a1a6e, 0x8f86d8, 0xd6d0ff, 0xf6f3ff, 0xffffff]);
const NIGHT: Ramp = Ramp([0x1b1430, 0x2a2450, 0x3a3468, 0x4a4480, 0x6a64a4]);
const ROSE: Ramp = Ramp([0x5a0f2c, 0xa81c46, 0xe23a62, 0xff7d94, 0xffd0d6]);
const THORN: Ramp = Ramp([0x1c3524, 0x2f5a34, 0x4a8a44, 0x7fba5c, 0xc8e88a]);
const WIND: Ramp = Ramp([0x1f4a6a, 0x4a9cc0, 0x8fdcf0, 0xd2f6ff, 0xffffff]);
const BLOOD: Ramp = Ramp([0x4a0a1e, 0x9a1430, 0xd8264a, 0xff6a7a, 0xffd6d8]);

/// Um gasto: o mesmo desenho em cinza-azulado.
fn dimmed(sheet: &Sheet) -> Sheet {
    let mut out = sheet.clone();
    for p in &mut out.pixels {
        if p[3] > 0 {
            let light = (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3;
            let v = 52 + light / 5;
            *p = [v as u8, v as u8, (v + 18) as u8, 255];
        }
    }
    out
}

fn moon(phase: usize) -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.disc((16.0, 16.0), (9.0, 9.0), NIGHT, 2);
    s.lay(&p);
    // Quanto do disco já acendeu, da direita para a esquerda.
    let edge = [9.5, 4.0, -3.0, -10.0][phase];
    for y in 0..32 {
        for x in 0..32 {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let inside = u.hypot(v) < 9.0;
            let bend = edge * (1.0 - (v / 9.0).powi(2)).max(0.0).sqrt();
            if inside && u > bend {
                let crater = [(-3.0, -2.0), (3.0, 4.0), (4.0, -4.0)]
                    .iter()
                    .any(|(a, b)| (u - a).hypot(v - b) < 1.8);
                let tone = match () {
                    () if crater => 2,
                    () if u + v > 6.0 => 2,
                    () if u + v < -5.0 => 4,
                    () => 3,
                };
                s.dot(x, y, MOON.0[tone]);
            }
        }
    }
    s.outlined(if phase == 3 { 0x8f86d8 } else { INK })
}

fn rose(s: &mut Sheet, (x, y): Point, size: f32) {
    let mut p = Part::of(s);
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0 - 0.6;
        let at = (x + a.cos() * size * 0.55, y + a.sin() * size * 0.5);
        p.ball(at, (size * 0.62, size * 0.58), ROSE);
    }
    p.ball((x, y - size * 0.1), (size * 0.5, size * 0.46), ROSE);
    p.inside();
    p.disc((x, y), (size * 0.28, size * 0.24), ROSE, 1);
    p.disc((x - 0.6, y - 0.8), (size * 0.14, size * 0.14), ROSE, 4);
    s.lay(&p);
}

fn rose_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut stem = Part::of(&s);
    stem.limb((16.0, 18.0), 1.2, (18.0, 27.0), 1.0, THORN);
    stem.ball((13.0, 23.0), (3.6, 2.0), THORN);
    stem.ball((21.5, 22.0), (3.6, 2.0), THORN);
    s.lay(&stem);
    rose(&mut s, (16.0, 13.0), 7.6);
    s.outlined(INK)
}

fn wind_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Três rajadas com a ponta enrolada.
    for (y, from, to, curl) in [
        (11.0, 6.0, 20.0, -3.4),
        (16.0, 4.0, 24.0, -3.8),
        (21.0, 9.0, 18.0, 3.0),
    ] {
        let mut p = Part::of(&s);
        let mut points: Vec<Point> = vec![(from, y), ((from + to) / 2.0, y - 0.4), (to, y)];
        for k in 1..=5 {
            let a = k as f32 * 0.95;
            points.push((to + a.sin() * f32::abs(curl), y + curl * (1.0 - a.cos())));
        }
        p.trail(&points, 0.9, 1.5, WIND);
        s.lay_soft(&p);
    }
    s.outlined(0x1f4a6a)
}

fn block_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.lit(
        &[
            (7.0, 12.0),
            (12.0, 7.0),
            (22.0, 8.0),
            (26.0, 15.0),
            (23.0, 25.0),
            (10.0, 25.0),
        ],
        GOLD,
    );
    p.inside();
    p.limb((12.0, 8.0), 0.6, (15.0, 16.0), 0.6, STONE);
    p.limb((15.0, 16.0), 0.6, (12.0, 25.0), 0.6, STONE);
    p.limb((15.0, 16.0), 0.6, (24.0, 18.0), 0.6, STONE);
    s.lay(&p);
    s.outlined(INK)
}

/// Agulha espetada, com a linha solta. A ponta fica no centro do quadro.
fn needle_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut line = Part::of(&s);
    line.trail(
        &[(26.0, 7.0), (29.0, 11.0), (25.0, 14.0), (28.0, 19.0)],
        0.8,
        0.6,
        GOLD,
    );
    s.lay_soft(&line);
    let mut p = Part::of(&s);
    p.limb((26.0, 6.0), 1.6, (14.0, 18.0), 0.7, CLOTH);
    s.lay(&p);
    s.dot(26, 6, INK);
    s.dot(25, 7, INK);
    s.outlined(0x6a3a20)
}

fn oath_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.lit(
        &[
            (6.0, 6.0),
            (16.0, 4.0),
            (26.0, 6.0),
            (25.0, 18.0),
            (16.0, 28.0),
            (7.0, 18.0),
        ],
        EMBER,
    );
    p.inside();
    p.limb((16.0, 8.0), 1.3, (16.0, 23.0), 1.0, GOLD);
    p.limb((11.0, 12.0), 1.2, (21.0, 12.0), 1.2, GOLD);
    s.lay(&p);
    s.outlined(INK)
}

fn drop_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.poly(&[(16.0, 9.0), (19.5, 17.0), (12.5, 17.0)], BLOOD, 2);
    p.ball((16.0, 18.5), (4.0, 4.0), BLOOD);
    s.lay(&p);
    s.dot(14, 17, 0xffd6d8);
    s.outlined(BLOOD.0[0])
}

/// Uma gota grande, com brilho: o que a Última Gota ainda tem a devolver.
fn blood_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.poly(&[(16.0, 4.0), (22.6, 16.0), (9.4, 16.0)], BLOOD, 2);
    p.ball((16.0, 19.0), (7.4, 7.4), BLOOD);
    p.inside();
    p.disc((13.2, 17.0), (1.8, 2.8), BLOOD, 4);
    s.lay(&p);
    s.outlined(INK)
}

fn shard_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.lit(
        &[
            (4.0, 17.0),
            (11.0, 11.0),
            (22.0, 12.0),
            (28.0, 16.0),
            (20.0, 21.0),
            (9.0, 22.0),
        ],
        STONE,
    );
    s.lay(&p);
    s.outlined(INK)
}

fn petal_icon() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.ball((16.0, 16.0), (4.6, 2.8), ROSE);
    s.lay(&p);
    s.outlined(ROSE.0[0])
}

/// O aviso dos ataques especiais: um raio de alerta, mais agressivo que o comum.
fn alarm_icon() -> Sheet {
    const VIOLET: Ramp = Ramp([0x2b1454, 0x5a2aa0, 0x9150e0, 0xc39aff, 0xf3e8ff]);
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    for (dx, lean) in [(-4.5, -2.0), (4.5, 2.0)] {
        let at = |x: f32, y: f32| (16.0 + dx + x, y);
        p.poly(
            &[
                at(-3.5 + lean, 5.0),
                at(3.5 + lean, 5.0),
                at(1.8, 19.0),
                at(-1.8, 19.0),
            ],
            VIOLET,
            3,
        );
        p.ball((16.0 + dx, 23.5), (2.4, 2.4), VIOLET);
    }
    p.inside();
    for (dx, lean) in [(-4.5, -2.0), (4.5, 2.0)] {
        let at = |x: f32, y: f32| (16.0 + dx + x, y);
        p.poly(
            &[
                at(-3.5 + lean, 5.0),
                at(-1.0 + lean, 5.0),
                at(-0.4, 19.0),
                at(-1.8, 19.0),
            ],
            VIOLET,
            4,
        );
    }
    s.lay(&p);
    s.outlined(VIOLET.0[0]).outlined(INK)
}

/// Uma presa curva com uma gota verde na ponta: uma dose do veneno.
fn fang_icon() -> Sheet {
    const GREEN: Ramp = Ramp([0x1f5a3a, 0x3f9a50, 0x8fe85a, 0xd2ff8a, 0xffffff]);
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.trail(
        &[(12.0, 6.0), (17.0, 9.0), (19.0, 14.0), (17.5, 19.0)],
        4.4,
        1.0,
        BONE,
    );
    s.lay(&p);
    let mut p = Part::of(&s);
    p.poly(&[(17.0, 17.0), (20.5, 23.0), (13.5, 23.0)], GREEN, 2);
    p.ball((17.0, 24.0), (4.0, 3.8), GREEN);
    s.lay(&p);
    s.dot(15, 23, 0xffffff);
    s.outlined(INK)
}

/// Ícones de 32×32: quatro luas, e depois cheio e vazio de rosa, vento, pedra e agulha; escudo do
/// juramento, gota, estilhaço, pétala e o aviso dos ataques especiais. No fim, a gota grande e a
/// presa, cheias e vazias.
pub fn souls() -> Sheet {
    let mut frames: Vec<Sheet> = (0..4).map(moon).collect();
    for full in [rose_icon(), wind_icon(), block_icon(), needle_icon()] {
        let empty = dimmed(&full);
        frames.extend([full, empty]);
    }
    frames.extend([oath_icon(), drop_icon(), shard_icon(), petal_icon()]);
    frames.push(alarm_icon());
    for full in [blood_icon(), fang_icon()] {
        let empty = dimmed(&full);
        frames.extend([full, empty]);
    }
    frames.extend(crate::marks::all());
    Sheet::grid(&frames, frames.len())
}

/// Uma pedra do muro. O pé fica na altura 58.
fn pillar(seed: i32) -> Sheet {
    let mut s = Sheet::new(64, 64);
    let r = |k: i32| (chance(seed, k) - 0.5) * 5.0;
    let mut p = Part::of(&s);
    let top = 14.0 + r(1) * 1.4;
    p.lit(
        &[
            (14.0, 56.0),
            (15.0 + r(2), 30.0 + r(3)),
            (21.0 + r(4), top + 4.0),
            (31.0 + r(5), top),
            (43.0 + r(6), top + 6.0),
            (49.0 + r(7) * 0.5, 34.0),
            (51.0, 56.0),
            (40.0, 59.0),
            (24.0, 59.0),
        ],
        STONE,
    );
    p.inside();
    // Fiadas de tijolo: é o muro de um pedreiro, não uma rocha qualquer.
    for row in 0..5 {
        let y = 24 + row * 8 + (seed & 1);
        for x in 10..54 {
            if chance(x + seed * 7, row) > 0.12 {
                p.px(x, y, STONE, 1);
                p.px(x, y + 1, STONE, 3);
            }
        }
        for k in 0..3 {
            let x = 17 + k * 13 + (row % 2) * 6;
            for d in 1..7 {
                p.px(x, y + d, STONE, 1);
            }
        }
    }
    s.lay(&p);
    // Terra revirada e brilho da régua de Doran no pé.
    let mut dirt = Part::of(&s);
    for k in 0..7 {
        let x = 12.0 + k as f32 * 6.6;
        let size = 3.2 + chance(seed, 20 + k) * 2.4;
        dirt.ball((x, 58.0), (size, size * 0.7), WOOD);
    }
    s.lay(&dirt);
    for k in 0..6 {
        let (x, y) = (18 + k * 5, 26 + (chance(seed, 50 + k) * 26.0) as i32);
        if s.full(x, y) {
            s.dot(x, y, 0xffd057);
            s.dot(x, y + 1, 0xffb04a);
        }
    }
    s.outlined(INK)
}

fn rubble() -> Sheet {
    let mut s = Sheet::new(64, 64);
    for k in 0..9 {
        let mut p = Part::of(&s);
        let (x, y) = (12.0 + k as f32 * 5.0, 55.0 - chance(k, 3) * 9.0);
        let size = 3.0 + chance(k, 4) * 3.0;
        p.lit(
            &[
                (x - size, y + size * 0.6),
                (x - size * 0.4, y - size),
                (x + size * 0.8, y - size * 0.6),
                (x + size, y + size * 0.6),
            ],
            STONE,
        );
        s.lay(&p);
    }
    s.outlined(INK)
}

/// Raízes que saem do chão e abraçam quem está no meio. O pé fica na altura 52.
fn roots(grown: bool) -> Sheet {
    let mut s = Sheet::new(64, 64);
    let tall = if grown { 1.0 } else { 0.5 };
    for k in 0..6 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let base = 32.0 + side * (8.0 + (k / 2) as f32 * 6.0);
        let mut p = Part::of(&s);
        let up = (30.0 - (k / 2) as f32 * 7.0) * tall;
        let points: Vec<Point> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let sway = (t * 5.0 + k as f32).sin() * 3.0;
                (base - side * t * t * 15.0 + sway * t, 54.0 - up * t)
            })
            .collect();
        p.trail(&points, 2.6, 0.9, THORN);
        s.lay(&p);
        for &(x, y) in &points[1..5] {
            let mut thorn = Part::of(&s);
            thorn.poly(
                &[(x, y - 1.5), (x + side * 5.0, y - 3.5), (x, y + 1.5)],
                THORN,
                3,
            );
            s.lay(&thorn);
        }
    }
    if grown {
        for at in [(20.0, 44.0), (45.0, 40.0), (30.0, 52.0)] {
            rose(&mut s, at, 4.6);
        }
    }
    s.outlined(INK)
}

/// Obras de 64×64: três pedras do muro, os escombros e as raízes brotando e floridas.
pub fn works() -> Sheet {
    let frames = [
        pillar(3),
        pillar(8),
        pillar(5),
        rubble(),
        roots(false),
        roots(true),
    ];
    Sheet::grid(&frames, frames.len())
}

const GREEN: Ramp = Ramp([0x1f5a3a, 0x3f9a50, 0x8fe85a, 0xd2ff8a, 0xffffff]);

/// Põe no rastro do corte a marca de cada espada. `along` anda pela curva, de 0 a 1.
pub fn adorn(s: &mut Sheet, sword: usize, step: usize, (from, to): (f32, f32), wide: f32) {
    let place = |along: f32, r: f32| {
        let a = (from + (to - from) * along).to_radians();
        ((47.5 + a.cos() * r), (47.5 + a.sin() * r))
    };
    let life = [0.6, 1.0, 1.0, 0.8, 0.5, 0.25][step];
    match sword {
        // Vento Raso: fios de vento soltos por dentro da curva.
        0 => {
            for (k, inner) in [0.55_f32, 0.8, 1.05].into_iter().enumerate() {
                for i in 0..70 {
                    let along = 0.08 + i as f32 / 70.0 * (0.62 + k as f32 * 0.12);
                    let r = 46.0 - wide * inner - 3.0 - (along * 9.0).sin() * 1.4;
                    let (x, y) = place(along, r);
                    let alpha = (200.0 * life * (along * 2.0).min(1.0)) as u8;
                    s.put(x as i32, y as i32, [0xd2, 0xf6, 0xff, alpha]);
                }
            }
        }
        // Quebra-Muro: lascas de pedra que voam da lâmina.
        1 => {
            for k in 0..9 {
                let along = 0.25 + chance(k, step as i32) * 0.72;
                let r = 45.0 - chance(k, 9) * (wide + 6.0);
                let (x, y) = place(along, r);
                let size = (1.4 + chance(k, 3) * 2.6) * (0.5 + life * 0.6);
                let mut p = Part::of(s);
                p.lit(
                    &[
                        (x - size, y + size * 0.7),
                        (x - size * 0.3, y - size),
                        (x + size, y - size * 0.4),
                        (x + size * 0.6, y + size),
                    ],
                    STONE,
                );
                s.lay(&p);
            }
        }
        // Lua Partida: estrelas de quatro pontas.
        3 => {
            for k in 0..8 {
                let along = 0.12 + chance(k, 70) * 0.84;
                let (x, y) = place(along, 43.0 - chance(k, 71) * (wide + 8.0));
                let (x, y) = (x as i32, y as i32);
                let long = if (k as usize + step).is_multiple_of(3) {
                    3
                } else {
                    1
                };
                for d in 1..=long {
                    for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                        s.put(x + dx, y + dy, [0xd6, 0xd0, 0xff, (230.0 * life) as u8]);
                    }
                }
                s.dot(x, y, 0xffffff);
            }
        }
        // Espinho da Rainha: pétalas.
        4 => {
            for k in 0..8 {
                let (x, y) = place(
                    0.15 + chance(k, 30) * 0.8,
                    44.0 - chance(k, 31) * (wide + 9.0),
                );
                let mut p = Part::of(s);
                p.ball((x, y), (2.6, 1.7), ROSE);
                s.lay_soft(&p);
            }
        }
        // Juramento e as armas da Forja: línguas de fogo atrás do corte.
        5 | 8..=10 => {
            for k in 0..14 {
                let along = 0.06 + k as f32 / 14.0 * 0.9;
                let long = (5.0 + chance(k, 60 + step as i32) * 9.0) * life;
                for d in 0..long as i32 {
                    let r = 46.0 - wide * 0.8 - d as f32;
                    let (x, y) = place(along - d as f32 * 0.006, r);
                    let rgb = if d < 3 { 0xffd057 } else { 0xff7a2e };
                    let [red, g, b, _] = hex(rgb);
                    let alpha = (220.0 * life * (1.0 - d as f32 / long)) as u8;
                    s.put(x as i32, y as i32, [red, g, b, alpha]);
                    s.put(x as i32 + 1, y as i32, [red, g, b, alpha]);
                }
            }
        }
        // Última Gota e as do Sangue: gotas que escapam da lâmina e escorrem para trás.
        6 | 11..=13 => {
            for k in 0..10 {
                let along = 0.08 + chance(k, 80) * 0.86;
                let r = 46.0 - wide - chance(k, 81 + step as i32) * 9.0;
                let size = (1.2 + chance(k, 82) * 1.8) * (0.5 + life * 0.5);
                let mut p = Part::of(s);
                let (tail, head) = (place(along - 0.07, r - 1.0), place(along, r));
                p.limb(tail, size * 0.3, head, size, BLOOD);
                s.lay(&p);
                s.dot(head.0 as i32, head.1 as i32, 0xffd6d8);
            }
        }
        // As do Veneno: bolhas que sobem do corte.
        14..=16 => {
            for k in 0..9 {
                let along = 0.10 + chance(k, 90) * 0.84;
                let r = 45.0 - wide * 0.7 - chance(k, 91 + step as i32) * 12.0;
                let size = (1.4 + chance(k, 92) * 1.8) * (0.4 + life * 0.6);
                let mut p = Part::of(s);
                let at = place(along, r);
                p.ball(at, (size, size), GREEN);
                s.lay(&p);
                s.dot(at.0 as i32, at.1 as i32 - 1, 0xffffff);
            }
        }
        _ => {}
    }
}

/// O mesmo para as estocadas: linha de costura na Agulha e pétalas na Espinho.
pub fn adorn_thrust(s: &mut Sheet, sword: usize, from: f32, to: f32) {
    match sword {
        // Forja: faíscas que correm na frente da ponta.
        5 | 8..=10 => {
            for k in 0..12 {
                let x = from + (to - from) * (k as f32 + chance(k, 8)) / 12.0;
                let y = 48.0 + (chance(k, 9) - 0.5) * 28.0;
                for d in 0..(2 + k % 4) {
                    let rgb = if d < 2 { 0xffe27a } else { 0xff7a2e };
                    s.dot(x as i32 - d, y as i32, rgb);
                }
            }
        }
        // Veneno e Sangue: gotas que escorrem da ponta.
        6 | 7 | 11..=16 => {
            let ramp = if sword == 6 || sword < 14 && sword != 7 {
                BLOOD
            } else {
                GREEN
            };
            for k in 0..8 {
                let x = from + (to - from) * (k as f32 + chance(k, 5)) / 8.0;
                let y = 48.0 + (chance(k, 6) - 0.5) * 30.0;
                let size = 1.2 + chance(k, 7) * 1.8;
                let mut p = Part::of(s);
                p.limb((x - 5.0, y), size * 0.3, (x, y), size, ramp);
                s.lay(&p);
            }
        }
        2 => {
            for i in 0..((to - from) * 3.0) as i32 {
                let x = from + i as f32 / 3.0;
                let y = 48.0 + ((x - from) * 0.32).sin() * 9.0;
                s.dot(x as i32, y as i32, 0xfff6c8);
                s.dot(x as i32, y as i32 + 1, 0xd89a2e);
            }
        }
        4 => {
            for k in 0..7 {
                let x = from + (to - from) * (k as f32 + chance(k, 3)) / 7.0;
                let y = 48.0 + (chance(k, 4) - 0.5) * 26.0;
                let mut p = Part::of(s);
                p.ball((x, y), (2.8, 1.8), ROSE);
                s.lay_soft(&p);
            }
        }
        _ => {}
    }
}
