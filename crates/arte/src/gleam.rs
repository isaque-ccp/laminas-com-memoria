//! Efeitos: golpes, faíscas, poeira, tremor, números, luzes e molduras dos menus.

use std::f32::consts::{PI, TAU};

use crate::font::doubled;
use crate::ink::{INK, Part, Ramp, Sheet, chance, hex, mix, noise, paint::*, smooth};
use crate::souls;

/// Avisos e partículas de 32×32: aviso, 4 faíscas, 4 poeiras, brilho, sombra, 3 pétalas, folha de
/// bordo e folha verde.
pub fn fx() -> Sheet {
    let cell = || Sheet::new(32, 32);
    let mut frames = Vec::new();
    let mut alert = cell();
    let mut p = Part::of(&alert);
    p.poly(
        &[(12.0, 5.0), (21.0, 5.0), (18.5, 19.0), (14.5, 19.0)],
        EMBER,
        3,
    );
    p.ball((16.5, 23.5), (2.8, 2.8), EMBER);
    p.inside();
    p.poly(
        &[(12.0, 5.0), (15.0, 5.0), (15.5, 19.0), (14.0, 19.0)],
        EMBER,
        4,
    );
    p.poly(
        &[(19.0, 5.0), (22.0, 5.0), (19.0, 19.0), (17.5, 19.0)],
        EMBER,
        2,
    );
    alert.lay(&p);
    frames.push(alert.outlined(0x7a1f2c).outlined(INK));
    for i in 0..4 {
        let mut s = cell();
        for k in 0..7 {
            let a = k as f32 * TAU / 7.0 + 0.4;
            let r = 4.0 + i as f32 * 3.2;
            let len = 5.0 - i as f32;
            for d in 0..len as i32 {
                let c = [0xffffff, 0xfff0a8, 0xffd057, 0xff8b36][(i + d as usize / 2).min(3)];
                s.dot(
                    (16.0 + a.cos() * (r - d as f32)) as i32,
                    (16.0 + a.sin() * (r - d as f32)) as i32,
                    c,
                );
            }
        }
        frames.push(s);
    }
    for i in 0..4 {
        let mut s = cell();
        for k in 0..6 {
            let a = PI + PI * k as f32 / 5.0;
            let far = 4.0 + i as f32 * 2.6;
            let r = 4.4 - i as f32 * 0.95;
            let mut p = Part::of(&s);
            p.ball(
                (16.0 + a.cos() * far, 22.0 + a.sin() * far * 0.5),
                (r, r * 0.9),
                CLOTH,
            );
            s.lay(&p);
        }
        frames.push(s);
    }
    let mut glint = cell();
    for d in -11..=11_i32 {
        let c = if d.abs() < 4 { 0xffffff } else { 0xfff0a8 };
        glint.dot(16 + d, 16, c);
        glint.dot(16, 16 + d, c);
        if d.abs() < 5 {
            glint.dot(16 + d, 16 + d, 0xfff0a8);
            glint.dot(16 + d, 16 - d, 0xfff0a8);
        }
        if d.abs() < 3 {
            glint.rect(15, 16 + d, 3, 1, 0xffffff);
        }
    }
    frames.push(glint);
    let mut shadow = cell();
    for y in 0..32 {
        for x in 0..32 {
            let d = ((x as f32 - 15.5) / 13.0).hypot((y as f32 - 15.5) / 5.5);
            if d <= 1.0 {
                shadow.put(x, y, [0x18, 0x10, 0x38, if d < 0.75 { 120 } else { 70 }]);
            }
        }
    }
    frames.push(shadow);
    for shape in [
        &[
            (15, 15, 3),
            (16, 15, 4),
            (17, 15, 3),
            (16, 14, 3),
            (17, 14, 2),
            (16, 16, 2),
            (15, 16, 2),
        ][..],
        &[(15, 15, 4), (16, 15, 3), (17, 16, 2), (16, 16, 2)][..],
        &[(16, 14, 4), (16, 15, 3), (16, 16, 2), (17, 15, 2)][..],
    ] {
        let mut s = cell();
        for &(x, y, tone) in shape {
            s.dot(x, y, PINK.0[tone]);
        }
        frames.push(s);
    }
    for ramp in [AUTUMN, LEAF] {
        let mut s = cell();
        for (x, y, tone) in [
            (16, 15, 3),
            (15, 15, 2),
            (17, 15, 2),
            (16, 14, 4),
            (16, 16, 1),
            (14, 14, 3),
            (18, 14, 2),
            (15, 17, 1),
        ] {
            s.dot(x, y, ramp.0[tone]);
        }
        frames.push(s);
    }
    Sheet::grid(&frames, frames.len())
}

/// Estrela do acerto, em cinco quadros de 96×96.
pub fn hit() -> Sheet {
    let frames: Vec<Sheet> = (0..5)
        .map(|i| {
            let mut s = Sheet::new(96, 96);
            let t = i as f32 / 4.0;
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0 + 0.2;
                let long = if k % 2 == 0 { 42.0 } else { 26.0 };
                let (from, to) = (t * long * 0.85, long * (0.45 + 0.55 * t.sqrt()));
                let wide = (1.0 - t) * 5.0 + 0.6;
                for d in 0..((to - from) * 2.0) as i32 {
                    let r = from + d as f32 / 2.0;
                    let f = (r - from) / (to - from);
                    let w = wide * (1.0 - f);
                    for q in -(w as i32)..=w as i32 {
                        let c = if f < 0.35 {
                            0xffffff
                        } else if f < 0.7 {
                            0xfff0a8
                        } else {
                            0xffb04a
                        };
                        s.dot(
                            (48.0 + a.cos() * r - a.sin() * q as f32) as i32,
                            (48.0 + a.sin() * r + a.cos() * q as f32) as i32,
                            c,
                        );
                    }
                }
            }
            if i < 2 {
                for y in -9..=9_i32 {
                    for x in -9..=9_i32 {
                        if x * x + y * y < (9 - i * 4) * (9 - i * 4) {
                            s.dot(48 + x, 48 + y, 0xffffff);
                        }
                    }
                }
            }
            s
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

/// As cores do rastro de cada espada, na ordem dos dados do jogo.
const TRAILS: [Ramp; 17] = [
    WISP,
    Ramp([0x6a3a20, 0xc9803a, 0xf2bd5c, 0xffe9a8, 0xffffff]),
    GOLD,
    Ramp([0x2a1a6e, 0x5a4ad0, 0x9a8cff, 0xd6d0ff, 0xffffff]),
    PINK,
    EMBER,
    Ramp([0x4a0a1e, 0xa8142e, 0xe8304e, 0xff96a0, 0xfff0ee]),
    Ramp([0x1f5a3a, 0x3f9a50, 0x8fe85a, 0xd2ff8a, 0xffffff]),
    // Forja, Sangue e Veneno, cada reino em três tons.
    Ramp([0x7a1c10, 0xd8481e, 0xff9238, 0xffd67a, 0xfffbe6]),
    Ramp([0x8a4a0a, 0xe08a1a, 0xffc83e, 0xffeb94, 0xffffff]),
    Ramp([0x5a1a2a, 0xb83a2a, 0xf4704a, 0xffb48c, 0xfff0e4]),
    Ramp([0x36061a, 0x7e0e34, 0xc41e4e, 0xf47a94, 0xffe6ea]),
    Ramp([0x6a0a3a, 0xc0246a, 0xff5a96, 0xffb0cc, 0xfff4f8]),
    Ramp([0x54060a, 0xb41420, 0xf6443c, 0xffa08c, 0xfff2ec]),
    Ramp([0x2a1450, 0x6a34b4, 0xa86cf0, 0xdcbcff, 0xffffff]),
    Ramp([0x2a5a0a, 0x74a01a, 0xc4e23a, 0xecff94, 0xffffff]),
    Ramp([0x0a4a4a, 0x1c8a78, 0x4ad8a4, 0xa4ffd0, 0xffffff]),
];

/// Rastro do corte virado para a direita: seis quadros de 96×96, uma linha por espada.
pub fn slash() -> Sheet {
    // Começo e fim em graus, largura e transparência.
    let steps = [
        (-86.0, -10.0, 18.0, 1.0),
        (-92.0, 40.0, 27.0, 1.0),
        (-80.0, 74.0, 29.0, 1.0),
        (-44.0, 84.0, 22.0, 0.9),
        (-8.0, 86.0, 13.0, 0.65),
        (26.0, 88.0, 6.0, 0.4),
    ];
    let mut frames = Vec::new();
    for (sword, ramp) in TRAILS.into_iter().enumerate() {
        for (step, (from, to, width, alpha)) in steps.into_iter().enumerate() {
            let mut s = Sheet::new(96, 96);
            for y in 0..96 {
                for x in 0..96 {
                    let (dx, dy) = (x as f32 - 47.5, y as f32 - 47.5);
                    let angle = dy.atan2(dx).to_degrees();
                    if angle < from || angle > to {
                        continue;
                    }
                    // Fino na cauda e cheio perto da ponta da espada.
                    let along: f32 = (angle - from) / (to - from);
                    let thick = width * (along.powf(0.7) * PI * 0.93).sin().max(0.04);
                    let depth = 46.5 - dx.hypot(dy);
                    if !(0.0..=thick).contains(&depth) {
                        continue;
                    }
                    let f = depth / thick.max(0.1);
                    // Riscos de velocidade que acompanham a curva.
                    let streak = noise(depth as i32, 7).is_multiple_of(5) && along < 0.75;
                    let (tone, a) = match f {
                        f if f < 0.14 => (3, 1.0),
                        f if f < 0.46 => (4, 1.0),
                        f if f < 0.70 => (3, 0.92),
                        f if f < 0.88 => (2, 0.8),
                        _ => (1, 0.6),
                    };
                    let tone = if streak { tone.max(2) - 1 } else { tone };
                    let [r, g, b, _] = hex(ramp.0[tone]);
                    let fade = if along < 0.3 { 0.35 + along * 2.1 } else { 1.0 };
                    s.put(x, y, [r, g, b, (255.0 * a * alpha * fade) as u8]);
                }
            }
            souls::adorn(&mut s, sword, step, (from, to), width);
            frames.push(s);
        }
    }
    Sheet::grid(&frames, steps.len())
}

/// Estocada da esquerda para a direita: quatro quadros de 96×96, uma linha por espada.
pub fn thrust() -> Sheet {
    let mut frames = Vec::new();
    for (sword, ramp) in TRAILS.into_iter().enumerate() {
        for (from, to, wide, alpha) in [
            (6.0, 62.0, 7.0, 1.0),
            (10.0, 92.0, 12.0, 1.0),
            (34.0, 94.0, 8.0, 0.8),
            (62.0, 94.0, 4.0, 0.5),
        ] {
            let mut s = Sheet::new(96, 96);
            for x in from as i32..to as i32 {
                let t = (x as f32 - from) / (to - from);
                let half = wide * (t * 1.25).min(1.0) * (1.0 - t.powi(5));
                for y in -(half as i32)..=half as i32 {
                    let f = (y as f32 / half.max(0.5)).abs();
                    let tone = if f < 0.4 {
                        4
                    } else if f < 0.75 {
                        3
                    } else {
                        2
                    };
                    let [r, g, b, _] = hex(ramp.0[tone]);
                    s.put(
                        x,
                        48 + y,
                        [r, g, b, (255.0 * alpha * (0.3 + t).min(1.0)) as u8],
                    );
                }
            }
            // Anéis de ar furados pela ponta.
            for (cx, r) in [
                (from + (to - from) * 0.55, wide * 2.0),
                (from + (to - from) * 0.8, wide * 1.4),
            ] {
                for k in 0..40 {
                    let a = k as f32 * TAU / 40.0;
                    let [cr, g, b, _] = hex(ramp.0[3]);
                    s.put(
                        (cx + a.cos() * r * 0.35) as i32,
                        (48.0 + a.sin() * r) as i32,
                        [cr, g, b, (190.0 * alpha) as u8],
                    );
                }
            }
            souls::adorn_thrust(&mut s, sword, from, to);
            frames.push(s);
        }
    }
    Sheet::grid(&frames, 4)
}

/// Tremor: onda de choque, rachaduras e pedras no ar, em quatro quadros de 256×256.
pub fn quake() -> Sheet {
    let frames: Vec<Sheet> = (0..4)
        .map(|i| {
            let mut s = Sheet::new(256, 256);
            let grow = [0.42, 0.7, 0.9, 1.0][i];
            let fade = [1.0, 1.0, 0.8, 0.45][i];
            let radius = 122.0 * grow;
            for y in 0..256 {
                for x in 0..256 {
                    let (dx, dy) = (x as f32 - 127.5, y as f32 - 127.5);
                    let d = dx.hypot(dy);
                    let wobble = (dy.atan2(dx) * 9.0).sin() * 3.0;
                    let from_edge = radius + wobble - d;
                    let (rgb, a) = match from_edge {
                        f if !(0.0..26.0).contains(&f) => continue,
                        f if f < 3.0 => (0xffffff, 0.95),
                        f if f < 8.0 => (0xffe29a, 0.85),
                        f if f < 15.0 => (0xff9a4a, 0.55),
                        _ => (0xd9482e, 0.25),
                    };
                    let [r, g, b, _] = hex(rgb);
                    s.put(x, y, [r, g, b, (255.0 * a * fade) as u8]);
                }
            }
            for k in 0..11 {
                // Rachaduras em zigue-zague.
                let a = k as f32 * TAU / 11.0 + 0.2;
                let mut at = (127.5 + a.cos() * 14.0, 127.5 + a.sin() * 14.0);
                for step in 0..9 {
                    if 14.0 + step as f32 * 12.0 > radius {
                        break;
                    }
                    let turn = a + (chance(k, step) - 0.5) * 1.3;
                    let next = (at.0 + turn.cos() * 12.0, at.1 + turn.sin() * 12.0);
                    for q in 0..24 {
                        let t = q as f32 / 24.0;
                        let (x, y) = (
                            (at.0 + (next.0 - at.0) * t) as i32,
                            (at.1 + (next.1 - at.1) * t) as i32,
                        );
                        s.dot(x, y, 0x2a1529);
                        s.dot(x + 1, y, 0x2a1529);
                        s.dot(x, y + 1, 0xffb04a);
                    }
                    at = next;
                }
                let lift = [6.0, 18.0, 22.0, 12.0][i];
                let far = radius * (0.55 + 0.35 * chance(k, 40));
                let r = 5.0 - i as f32 * 0.7;
                let (x, y) = (127.5 + a.cos() * far, 127.5 + a.sin() * far - lift);
                let mut p = Part::of(&s);
                p.lit(
                    &[
                        (x - r, y + r * 0.6),
                        (x - r * 0.5, y - r),
                        (x + r * 0.7, y - r * 0.8),
                        (x + r, y + r * 0.5),
                        (x, y + r),
                    ],
                    STONE,
                );
                s.lay(&p);
            }
            s
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

/// Algarismos com contorno, no canto de cada quadro de 32×32.
pub fn digits() -> Sheet {
    const SHAPES: [[&str; 5]; 10] = [
        ["www", "w.w", "w.w", "w.w", "www"],
        [".w.", "ww.", ".w.", ".w.", "www"],
        ["www", "..w", "www", "w..", "www"],
        ["www", "..w", ".ww", "..w", "www"],
        ["w.w", "w.w", "www", "..w", "..w"],
        ["www", "w..", "www", "..w", "www"],
        ["www", "w..", "www", "w.w", "www"],
        ["www", "..w", "..w", ".w.", ".w."],
        ["www", "w.w", "www", "w.w", "www"],
        ["www", "w.w", "www", "..w", "www"],
    ];
    let mut sheet = Sheet::new(160, 16);
    for (i, rows) in SHAPES.iter().enumerate() {
        let x = i as i32 * 16;
        let spots: Vec<(i32, i32)> = rows
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.bytes()
                    .enumerate()
                    .filter(|(_, c)| *c == b'w')
                    .map(move |(px, _)| (px as i32, y as i32))
            })
            .collect();
        for &(px, py) in &spots {
            sheet.rect(x + px, py, 3, 3, INK);
        }
        for &(px, py) in &spots {
            sheet.dot(x + px + 1, py + 1, 0xffffff);
        }
    }
    doubled(&sheet)
}

/// Luz redonda em degraus, para somar em volta de fogueiras e lanternas.
pub fn light() -> Sheet {
    let mut s = Sheet::new(128, 128);
    for y in 0..128 {
        for x in 0..128 {
            let d = (x as f32 - 63.5).hypot(y as f32 - 63.5) / 63.0;
            if d >= 1.0 {
                continue;
            }
            // Os degraus se misturam em xadrez, como em jogos antigos.
            let level = (1.0 - d).powf(1.5) * 12.0;
            let dither = [[0.0, 0.5], [0.75, 0.25]][(y % 2) as usize][(x % 2) as usize];
            let step = (level + dither).floor() / 12.0;
            if step > 0.0 {
                s.put(x, y, [255, 255, 255, (step.min(1.0) * 255.0) as u8]);
            }
        }
    }
    s
}

/// Névoa e sombra de nuvem: manchas suaves de 256×256 que se repetem sem emenda.
pub fn haze() -> Sheet {
    let mut s = Sheet::new(256, 256);
    for y in 0..256 {
        for x in 0..256 {
            // O período de cada camada divide a textura, para não haver emenda.
            let layer = |size: f32, seed| {
                smooth(
                    x as f32 / size,
                    y as f32 / size,
                    (256.0 / size) as i32,
                    seed,
                )
            };
            let v = layer(64.0, 72) * 0.62 + layer(32.0, 75) * 0.3 + layer(16.0, 74) * 0.22;
            let step = (((v - 0.46) * 9.0).clamp(0.0, 3.0)).floor() / 3.0;
            if step > 0.0 {
                s.put(x, y, [255, 255, 255, (step * 255.0) as u8]);
            }
        }
    }
    s
}

/// Molduras de 48×48, cortadas em nove partes de 16: painel, painel escolhido, espaço de espada,
/// espaço escolhido, faixa de texto; e, em seguida, a joia vazia e a cheia.
pub fn ui() -> Sheet {
    let frame = |border: Ramp, fill: [u32; 2], ornate: bool| {
        let mut s = Sheet::new(48, 48);
        for y in 0..48 {
            let c = mix(hex(fill[0]), hex(fill[1]), y as f32 / 47.0);
            for x in 0..48 {
                s.put(x, y, c);
            }
        }
        let ring = |s: &mut Sheet, i: i32, light: u32, dark: u32| {
            for k in i..48 - i {
                s.dot(k, i, light);
                s.dot(i, k, light);
                s.dot(k, 47 - i, dark);
                s.dot(47 - i, k, dark);
            }
        };
        ring(&mut s, 0, INK, INK);
        ring(&mut s, 1, border.0[3], border.0[1]);
        ring(&mut s, 2, border.0[2], border.0[1]);
        ring(&mut s, 3, INK, INK);
        if ornate {
            // Cantos com nuvens de metal.
            for (cx, cy, sx, sy) in [
                (0, 0, 1, 1),
                (47, 0, -1, 1),
                (0, 47, 1, -1),
                (47, 47, -1, -1),
            ] {
                let mut p = Part::new(48, 48);
                for (x, y, r) in [(4.0, 4.0, 4.4), (10.0, 3.4, 2.8), (3.4, 10.0, 2.8)] {
                    let at = |c: i32, d: i32, v: f32| c as f32 + 0.5 + d as f32 * v;
                    p.ball((at(cx, sx, x - 0.5), at(cy, sy, y - 0.5)), (r, r), border);
                }
                s.lay(&p);
            }
        }
        s
    };
    let gem = |ramp: Ramp| {
        let mut s = Sheet::new(48, 48);
        let mut p = Part::of(&s);
        p.poly_by(
            &[(8.0, 1.0), (15.0, 8.0), (8.0, 15.0), (1.0, 8.0)],
            ramp,
            |u, v| match u + v {
                t if t < 0.7 => 4,
                t if t < 1.0 => 3,
                t if t < 1.35 => 2,
                _ => 1,
            },
        );
        s.lay(&p);
        s.outlined(INK)
    };
    let frames = [
        frame(GOLD, [0x2a2250, 0x181233], true),
        frame(EMBER, [0x4a2454, 0x2a1640], true),
        frame(IRON, [0x343055, 0x221c40], false),
        frame(GOLD, [0x5a3a6a, 0x34204c], false),
        frame(IRON, [0x241c44, 0x1a1434], false),
        gem(IRON),
        gem(WISP),
    ];
    Sheet::grid(&frames, frames.len())
}
