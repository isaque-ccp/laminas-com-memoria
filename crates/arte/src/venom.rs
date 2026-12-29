//! O Pântano de Murasaki e o Ninho de Escamas: verde que envenena e roxo que machuca.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, hex, mix, noise, paint::*, smooth};
use crate::land::{
    ROUND, TREE_H, TREE_W, WEAVE, WIDE, bare_of, blades, broad, earth, liquid, prop, props, sprig,
    weave, wrap,
};

pub const VIPER: Ramp = Ramp([0x1a0d35, 0x35205f, 0x553690, 0x8459c4, 0xbf95f0]);
const CANOPY: Ramp = Ramp([0x24123f, 0x43246e, 0x6b3fa0, 0x9a68cf, 0xcfa2f2]);
pub const TOXIC: Ramp = Ramp([0x0f3a2c, 0x1f7a3f, 0x4fc24a, 0x9cf05a, 0xe8ffb0]);
const BARK: Ramp = Ramp([0x16202e, 0x2c3a44, 0x47584f, 0x6b7f5c, 0x9db27a]);

/// Musgo, lama roxa e o piso de escamas do castelo, lado a lado.
pub fn swamp() -> Sheet {
    let mut sheet = Sheet::new(WEAVE as usize * 3, WEAVE as usize);
    sheet.paste(&moss(), 0, 0);
    let mut mud = earth();
    for p in &mut mud.pixels {
        let bright = (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 765.0;
        *p = mix(hex(0x3a2752), hex(0x9a80b4), (bright - 0.38) / 0.45);
    }
    sheet.paste(&mud, WEAVE, 0);
    sheet.paste(&scale_floor(), WEAVE * 2, 0);
    sheet
}

fn moss() -> Sheet {
    let mut sheet = weave(|x, y| {
        let n = smooth(x as f32 / 16.0, y as f32 / 16.0, 8, 71) * 0.65
            + smooth(x as f32 / 5.0, y as f32 / 5.33, 24, 72) * 0.35;
        match n {
            n if n < 0.36 => 0x2f5a55,
            n if n > 0.66 => 0x4a7d5a,
            _ => 0x3c6b58,
        }
    });
    for i in 0..140 {
        let x = (chance(i, 73) * WEAVE as f32) as i32;
        let y = (chance(i, 74) * WEAVE as f32) as i32;
        let tall = 2 + (noise(i, 75) % 3) as i32;
        // Uma em cada sete folhas é roxa.
        let (light, dark) = match noise(i, 76) % 7 {
            0 => (0xa678e2, 0x553690),
            1 | 2 => (0x8fc96a, 0x2f6a50),
            _ => (0x639a62, 0x2a5450),
        };
        for k in 0..tall {
            let c = if k > tall / 2 { light } else { dark };
            wrap(&mut sheet, x - k / 2, y - k, c);
            wrap(&mut sheet, x + 2 + k / 2, y - k, c);
        }
        wrap(&mut sheet, x + 1, y, dark);
        wrap(&mut sheet, x + 1, y - tall, light);
    }
    sheet
}

/// Pedras em forma de escama: cada fileira cobre o começo da de baixo.
fn scale_floor() -> Sheet {
    const W: i32 = 32;
    const H: i32 = 16;
    weave(|x, y| {
        for line in y.div_euclid(H)..=y.div_euclid(H) + 1 {
            let shift = line.rem_euclid(2) * W / 2;
            let column = (x + shift).div_euclid(W);
            let cx = (x + shift).rem_euclid(W) as f32 - W as f32 / 2.0 + 0.5;
            let cy = (y - line * H) as f32 + 0.5;
            let d = cx.hypot(cy) / 16.5;
            if d > 1.0 {
                continue;
            }
            let id = noise(column.rem_euclid(4), line.rem_euclid(8));
            return match d {
                d if d > 0.93 => 0x2c2450,
                d if d > 0.84 && cy > 0.0 => 0x7c72a6,
                _ if noise(x, y).is_multiple_of(53) => 0x4a4274,
                _ => [0x5c5488, 0x645c92, 0x565080, 0x5a5a86][id as usize % 4],
            };
        }
        0x2c2450
    })
}

/// A água do pântano, que brilha.
pub fn venom() -> Sheet {
    liquid([0xd8ff8a, 0x8fe85a, 0x5cc84a, 0x1c5e48, 0x3aa04c, 0x2b8248])
}

/// Copa roxa e, embaixo, a árvore torta com musgo pendurado.
pub fn trees() -> Sheet {
    let mut frames = vec![
        broad(CANOPY, BARK, 2, &ROUND),
        broad(CANOPY, BARK, 3, &WIDE),
        bare_of(0, BARK, TOXIC),
        bare_of(1, BARK, TOXIC),
    ];
    for (i, tree) in frames.iter_mut().enumerate() {
        let mut p = Part::new(TREE_W, TREE_H);
        // Fios de musgo descem de onde a copa termina.
        for k in 0..11 {
            let x = 14 + k * 7 + (noise(k, i as i32) % 4) as i32;
            let Some(y) = (20..96).rev().find(|y| tree.full(x, *y)) else {
                continue;
            };
            let long = 6.0 + (noise(k, 9 + i as i32) % 11) as f32;
            let (fx, fy) = (x as f32, y as f32);
            p.line((fx, fy - 2.0), (fx, fy + long), TOXIC, 1);
            p.line((fx + 1.0, fy - 1.0), (fx + 1.0, fy + long * 0.6), TOXIC, 2);
        }
        tree.lay_soft(&p);
    }
    Sheet::grid(&frames, 2)
}

fn mushroom(s: &mut Sheet, (x, y): Point, r: f32, tall: f32, cap: Ramp) {
    let mut p = Part::of(s);
    p.limb((x, y), r * 0.34, (x, y - tall), r * 0.28, BONE);
    s.lay(&p);
    let top = y - tall;
    let mut p = Part::of(s);
    let points: Vec<Point> = (0..=12)
        .map(|i| PI + i as f32 / 12.0 * PI)
        .map(|a| (x + a.cos() * r, top + a.sin() * r * 0.85))
        .collect();
    p.lit(&points, cap);
    p.inside();
    for i in 0..4 {
        let at = (
            x + (chance(i, x as i32) - 0.5) * r * 1.4,
            top - chance(i + 9, x as i32) * r * 0.6,
        );
        p.disc(at, (r * 0.13 + 0.5, r * 0.13 + 0.5), cap, 4);
    }
    s.lay(&p);
}

/// Miudezas do chão: cogumelos, brotos, ossos e esporos.
pub fn mire() -> Sheet {
    let frames = [
        sprig(|s| {
            mushroom(s, (11.0, 26.0), 5.0, 6.0, PURPLE);
            mushroom(s, (20.0, 28.0), 4.0, 4.0, PURPLE);
        }),
        sprig(|s| {
            mushroom(s, (16.0, 27.0), 5.5, 8.0, TOXIC);
        }),
        sprig(|s| blades(s, 16.0, 28.0, 6, 13.0, 1.5, TOXIC)),
        sprig(|s| blades(s, 16.0, 28.0, 5, 11.0, -1.5, CANOPY)),
        // Um osso meio enterrado.
        sprig(|s| {
            let mut p = Part::of(s);
            p.limb((9.0, 24.0), 1.6, (22.0, 20.0), 1.4, BONE);
            p.disc((8.0, 22.5), (2.0, 2.0), BONE, 3);
            p.disc((8.5, 26.0), (2.0, 2.0), BONE, 2);
            s.lay(&p);
        }),
        // Vértebras de cobra, em fila.
        sprig(|s| {
            for i in 0..4 {
                let x = 6.0 + i as f32 * 6.0;
                let y = 23.0 + (i as f32 * 1.3).sin() * 2.5;
                let mut p = Part::of(s);
                p.ball((x, y), (2.8, 2.4), BONE);
                p.line((x, y - 5.0), (x, y - 2.0), BONE, 2);
                s.lay(&p);
            }
        }),
    ];
    Sheet::grid(&frames, frames.len())
}

/// O arco de costelas sobre a trilha e o espinheiro que a fecha.
pub fn bones() -> Sheet {
    let mut arch = Sheet::new(240, 176);
    for depth in 0..2 {
        // A costela de trás é menor e mais escura.
        let (lift, wide, ramp) = if depth == 0 {
            (10.0, 100.0, GRAY)
        } else {
            (0.0, 112.0, BONE)
        };
        for side in [-1.0, 1.0] {
            let rib: Vec<Point> = (0..=14)
                .map(|i| i as f32 / 14.0)
                .map(|t| {
                    let a = t * PI * 0.5;
                    let out = a.cos().powf(0.72);
                    (120.0 + side * wide * out, 164.0 - lift - 126.0 * a.sin())
                })
                .collect();
            let mut p = Part::of(&arch);
            p.trail(&rib, 8.0, 3.6, ramp);
            arch.lay(&p);
        }
    }
    // A espinha no alto e o crânio que olha para quem passa.
    for i in 0..9 {
        let x = 84.0 + i as f32 * 9.0;
        let mut p = Part::of(&arch);
        p.ball((x, 34.0), (5.4, 5.0), BONE);
        p.poly(&[(x - 2.5, 30.0), (x + 2.5, 30.0), (x, 19.0)], BONE, 2);
        arch.lay(&p);
    }
    let mut p = Part::of(&arch);
    p.ball((120.0, 40.0), (19.0, 13.0), BONE);
    p.poly_by(
        &[(107.0, 46.0), (133.0, 46.0), (127.0, 62.0), (113.0, 62.0)],
        BONE,
        |u, _| if u > 0.7 { 1 } else { 2 },
    );
    p.inside();
    for side in [-1.0, 1.0] {
        p.disc((120.0 + side * 8.5, 41.0), (4.4, 3.6), VIPER, 0);
        p.disc((120.0 + side * 8.5, 41.0), (1.4, 2.6), TOXIC, 3);
        p.line(
            (120.0 + side * 2.5, 54.0),
            (120.0 + side * 2.0, 57.0),
            VIPER,
            0,
        );
    }
    arch.lay(&p);
    for side in [-1.0, 1.0] {
        let x = 120.0 + side * 7.0;
        let mut p = Part::of(&arch);
        p.poly(
            &[(x - 2.6, 60.0), (x + 2.6, 60.0), (x - side, 76.0)],
            BONE,
            3,
        );
        arch.lay(&p);
    }
    let frames = [arch.outlined(INK), briar()];
    Sheet::grid(&frames, 1)
}

/// Galhos grossos cruzados, com espinhos que brilham. O pé fica em 160, no meio da folha.
fn briar() -> Sheet {
    let mut s = Sheet::new(240, 176);
    for i in 0..11 {
        let (a, b) = (chance(i, 81), chance(i, 82));
        let from = (74.0 + a * 92.0, 164.0 - (i % 3) as f32 * 3.0);
        let lean = (b - 0.5) * 70.0;
        let points: Vec<Point> = (0..=8)
            .map(|k| k as f32 / 8.0)
            .map(|t| {
                let bend = (t * PI * 2.0 + a * TAU).sin() * 7.0;
                (from.0 + lean * t + bend, from.1 - t * (44.0 + b * 40.0))
            })
            .collect();
        let mut p = Part::of(&s);
        p.trail(&points, 4.6, 1.8, VIPER);
        for (k, at) in points.iter().enumerate().skip(1) {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let tip = (at.0 + side * 9.0, at.1 - 4.0);
            p.poly(&[(at.0, at.1 - 3.0), (at.0, at.1 + 3.0), tip], TOXIC, 3);
        }
        s.lay(&p);
    }
    s.outlined(INK)
}

/// Muros do castelo, em quadros de 32×64: três frentes, a do estandarte e dois topos.
pub fn scales() -> Sheet {
    const TOP: i32 = 12;
    const FACE: i32 = 44;
    let top = |s: &mut Sheet, seed: i32| {
        for y in TOP..FACE {
            for x in 0..32 {
                let row = (y - TOP) / 8;
                let bx = (x + (row % 2) * 8) % 16;
                let by = (y - TOP) % 8;
                let curve = ((bx as f32 - 7.5) / 8.0).powi(2) * 5.0;
                let c = match by as f32 + curve {
                    v if v > 7.0 => 0x241c44,
                    v if v > 5.8 => 0x7a5cb0,
                    _ if noise(x + seed * 40, y).is_multiple_of(19) => 0x33285a,
                    _ => 0x3d3068,
                };
                s.dot(x, y, c);
            }
        }
    };
    let front = |seed: i32| {
        let mut s = Sheet::new(32, 64);
        top(&mut s, seed);
        for y in FACE..64 {
            for x in 0..32 {
                let row = (y - FACE) / 7;
                let bx = (x + (row % 2) * 5 + seed * 3) % 10;
                let by = (y - FACE) % 7;
                let slime = smooth(x as f32 / 4.0, 1.0, 64, 60 + seed) * 11.0;
                let c = match () {
                    () if y == FACE => 0x120a24,
                    () if ((y - FACE) as f32) < slime - 3.0 => 0x4fc24a,
                    () if ((y - FACE) as f32) < slime - 2.0 => 0x1f7a3f,
                    () if by == 6 || bx == 9 => 0x1d1438,
                    () if by == 0 || bx == 0 => 0x6a559c,
                    () => 0x483a78,
                };
                s.dot(x, y, c);
            }
        }
        s
    };
    let mut frames = vec![front(0), front(1), front(2)];
    // Estandarte roxo com um olho de serpente.
    let mut banner = front(0);
    let mut p = Part::new(32, 64);
    let cloth = [
        (8.0, 40.0),
        (24.0, 40.0),
        (24.0, 60.0),
        (16.0, 63.5),
        (8.0, 60.0),
    ];
    p.lit(&cloth, PURPLE);
    p.inside();
    p.disc((16.0, 50.0), (5.4, 4.0), TOXIC, 3);
    p.disc((16.0, 50.0), (1.2, 4.0), VIPER, 0);
    banner.lay(&p);
    let mut p = Part::new(32, 64);
    p.limb((6.0, 40.0), 1.4, (26.0, 40.0), 1.4, BONE);
    banner.lay(&p);
    frames.push(banner);
    for seed in [3, 4] {
        let mut s = Sheet::new(32, 64);
        top(&mut s, seed);
        frames.push(s);
    }
    Sheet::grid(&frames, frames.len())
}

/// Objetos de 64×64: os cogumelos que servem de lanterna, a tigela dos pilares e o fogo verde dela.
pub fn toxic() -> Sheet {
    let mut frames = vec![
        prop(|s| {
            mushroom(s, (24.0, 57.0), 8.0, 12.0, TOXIC);
            mushroom(s, (42.0, 58.0), 7.0, 9.0, TOXIC);
            mushroom(s, (33.0, 58.0), 11.0, 24.0, TOXIC);
            *s = s.clone().outlined(INK);
        }),
        // Uma serpente de pedra enrolada segura a tigela.
        prop(|s| {
            for (y, r) in [(54.0, 12.0), (47.0, 10.0), (41.0, 8.0)] {
                let mut p = Part::of(s);
                p.ball((32.0, y), (r, 5.0), VIPER);
                s.lay(&p);
            }
            let mut p = Part::of(s);
            p.lit(
                &[(18.0, 30.0), (46.0, 30.0), (40.0, 39.0), (24.0, 39.0)],
                BONE,
            );
            s.lay(&p);
            *s = s.clone().outlined(INK);
        }),
    ];
    // O fogo das fogueiras, com o vermelho no lugar do verde.
    let warm = props();
    frames.extend((0..6).map(|n| {
        let mut s = Sheet::new(64, 64);
        for y in 0..44 {
            for x in 0..64 {
                let [r, g, b, a] = warm.pixels[y * warm.w + n * 64 + x];
                s.pixels[y * 64 + x] = [g, r, b, a];
            }
        }
        s
    }));
    Sheet::grid(&frames, frames.len())
}

/// A frente do Ninho de Escamas: a porta é a boca de uma serpente de pedra. O pé fica embaixo.
pub fn lair() -> Sheet {
    const W: usize = 384;
    const H: usize = 288;
    let mut s = Sheet::new(W, H);
    // O corpo se enrola em duas torres.
    for side in [-1.0, 1.0] {
        for k in 0..6 {
            let t = k as f32;
            let at = (192.0 + side * (126.0 - t * 3.0), 262.0 - t * 34.0);
            let mut p = Part::of(&s);
            p.ball(at, (62.0 - t * 5.5, 25.0), VIPER);
            p.inside();
            hide(&mut p, at, 1.0);
            // O ventre verde aparece embaixo de cada volta.
            for x in (at.0 - 60.0) as i32..(at.0 + 60.0) as i32 {
                let fold = ((x as f32 - at.0) / (64.0 - t * 5.5)).powi(2) * 16.0;
                let y = at.1 + 19.0 - fold;
                let tone = if x % 7 == 0 { 1 } else { 2 };
                p.line((x as f32, y), (x as f32, y + 7.0), TOXIC, tone);
            }
            s.lay(&p);
        }
        // A ponta da torre termina em um guizo.
        let x = 192.0 + side * 108.0;
        for k in 0..4 {
            let r = 11.0 - k as f32 * 2.2;
            let mut p = Part::of(&s);
            p.ball((x, 62.0 - k as f32 * 10.0), (r, 7.0), BONE);
            s.lay(&p);
        }
    }
    // O capuz aberto atrás da cabeça.
    let hood: Vec<Point> = (0..=40)
        .map(|i| i as f32 / 40.0 * TAU)
        .map(|a| {
            let wide = if a.sin() < 0.0 { 92.0 } else { 104.0 };
            (192.0 + a.cos() * wide, 136.0 + a.sin() * 122.0)
        })
        .collect();
    let mut p = Part::of(&s);
    p.lit(&hood, VIPER);
    p.inside();
    hide(&mut p, (192.0, 136.0), 1.3);
    for side in [-1.0, 1.0] {
        // Os olhos falsos do capuz.
        let at = (192.0 + side * 68.0, 118.0);
        p.disc(at, (17.0, 24.0), TOXIC, 1);
        p.disc(at, (12.0, 18.0), TOXIC, 2);
        p.disc(at, (4.0, 15.0), VIPER, 0);
    }
    s.lay(&p);
    // O queixo e os lados da boca descem até o chão.
    let mut p = Part::of(&s);
    p.lit(
        &[
            (112.0, 287.0),
            (124.0, 140.0),
            (260.0, 140.0),
            (272.0, 287.0),
        ],
        VIPER,
    );
    p.inside();
    hide(&mut p, (192.0, 210.0), 1.0);
    s.lay(&p);
    let mouth = |grow: f32| {
        (0..=24)
            .map(|i| PI + i as f32 / 24.0 * PI)
            .map(|a| {
                (
                    192.0 + a.cos() * (58.0 + grow),
                    196.0 + a.sin() * (44.0 + grow),
                )
            })
            .chain([(250.0 + grow, 287.0), (134.0 - grow, 287.0)])
            .collect::<Vec<Point>>()
    };
    let mut p = Part::of(&s);
    p.lit(&mouth(7.0), RED);
    s.lay(&p);
    let mut p = Part::of(&s);
    p.poly_by(&mouth(0.0), VIPER, |_, _| 0);
    s.lay(&p);
    // Luz verde que vem de dentro.
    let mut p = Part::of(&s);
    for (y, rx) in [(280.0, 46.0), (283.0, 34.0)] {
        p.disc((192.0, y), (rx, 6.0), TOXIC, if rx > 40.0 { 0 } else { 1 });
    }
    s.lay_soft(&p);
    // Presas: duas grandes e quatro pequenas.
    for side in [-1.0, 1.0] {
        for (dx, top, wide, long) in [(38.0, 164.0, 9.0, 62.0), (16.0, 154.0, 5.0, 20.0)] {
            let x = 192.0 + side * dx;
            let mut p = Part::of(&s);
            p.lit(
                &[
                    (x - wide, top),
                    (x + wide, top),
                    (x + wide * 0.4 - side * 2.0, top + long * 0.6),
                    (x - side * 5.0, top + long),
                    (x - wide * 0.7 - side * 2.0, top + long * 0.5),
                ],
                BONE,
            );
            s.lay(&p);
        }
    }
    // O focinho, por cima da boca.
    let mut p = Part::of(&s);
    p.ball((192.0, 112.0), (66.0, 50.0), PURPLE);
    p.inside();
    hide(&mut p, (192.0, 112.0), 0.8);
    s.lay(&p);
    for side in [-1.0, 1.0] {
        let x = 192.0 + side * 34.0;
        let mut p = Part::of(&s);
        // Olho em fenda, embaixo de uma sobrancelha pesada.
        p.disc((x, 108.0), (15.0, 11.0), TOXIC, 3);
        p.inside();
        p.disc((x, 108.0), (9.0, 8.0), TOXIC, 4);
        p.disc((x, 108.0), (2.6, 11.0), VIPER, 0);
        s.lay(&p);
        let mut p = Part::of(&s);
        p.poly(
            &[
                (x - 19.0 * side, 104.0),
                (x + 22.0 * side, 88.0),
                (x + 20.0 * side, 98.0),
                (x - 15.0 * side, 108.0),
            ],
            VIPER,
            3,
        );
        s.lay(&p);
        let mut p = Part::of(&s);
        p.disc((192.0 + side * 9.0, 143.0), (3.4, 2.2), VIPER, 0);
        s.lay_soft(&p);
    }
    s.outlined(INK)
}

/// Escamas por cima do que a parte já tem, em volta de `at`.
fn hide(p: &mut Part, at: Point, size: f32) {
    let sheet = p.sheet.clone();
    for y in 0..sheet.h as i32 {
        for x in 0..sheet.w as i32 {
            if !sheet.full(x, y) {
                continue;
            }
            let (fx, fy) = ((x as f32 - at.0) / size, (y as f32 - at.1) / size);
            let row = (fy / 8.0).floor();
            let bx =
                (fx + if row.rem_euclid(2.0) > 0.5 { 7.0 } else { 0.0 }).rem_euclid(14.0) - 7.0;
            let by = fy - row * 8.0 + (bx / 7.0).powi(2) * 4.0;
            // Só a borda de cada escama muda de cor, para a sombra do corpo continuar.
            if (7.0..8.2).contains(&by) {
                p.px(x, y, VIPER, 1);
            } else if (5.6..7.0).contains(&by) && !noise(x / 3, y / 3).is_multiple_of(3) {
                p.px(x, y, VIPER, 3);
            }
        }
    }
}
