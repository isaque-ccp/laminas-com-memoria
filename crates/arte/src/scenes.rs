//! Quadros grandes: o título e os retratos das três classes.

use std::f32::consts::{PI, TAU};

use crate::figure::class_colors;
use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, hex, mix, paint::*, smooth};

const W: usize = 640;
const H: usize = 360;

/// Degradê em faixas com xadrez entre elas.
pub(crate) fn sky(s: &mut Sheet, stops: &[(f32, u32)]) {
    let bands = 26.0;
    for y in 0..s.h as i32 {
        for x in 0..s.w as i32 {
            let dither = [[0.0, 0.5], [0.75, 0.25]][(y % 2) as usize][(x % 2) as usize];
            let t = ((y as f32 / s.h as f32 * bands + dither).floor() / bands).min(1.0);
            let k = stops
                .windows(2)
                .position(|w| t <= w[1].0)
                .unwrap_or(stops.len() - 2);
            let (a, b) = (stops[k], stops[k + 1]);
            s.put(x, y, mix(hex(a.1), hex(b.1), (t - a.0) / (b.0 - a.0)));
        }
    }
}

/// O pôr do sol atrás do título. Os três heróis são desenhados pelo jogo, no penhasco.
pub fn title() -> Sheet {
    let mut s = Sheet::new(W, H);
    sky(
        &mut s,
        &[
            (0.0, 0x1d1650),
            (0.22, 0x45288a),
            (0.42, 0x9a3f96),
            (0.6, 0xf0688a),
            (0.74, 0xffa77e),
            (1.0, 0xffdf9e),
        ],
    );
    for i in 0..90 {
        let (x, y) = (
            (chance(i, 1) * W as f32) as i32,
            (chance(i, 2) * 110.0) as i32,
        );
        s.dot(x, y, if i % 4 == 0 { 0xffffff } else { 0xb9a0f0 });
        if i % 13 == 0 {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                s.dot(x + dx, y + dy, 0xb9a0f0);
            }
        }
    }
    // Sol vermelho com halo.
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            let d = (x as f32 - 320.0).hypot(y as f32 - 118.0);
            let p = s.get(x, y);
            if d < 104.0 {
                let t = (y as f32 - 14.0) / 208.0;
                let band = (t * 14.0).floor() / 14.0;
                s.put(x, y, mix(hex(0xd8234e), hex(0xff6a4c), band));
            } else if d < 114.0 {
                s.put(x, y, mix(p, hex(0xff8a70), 0.45));
            } else if d < 130.0 {
                s.put(x, y, mix(p, hex(0xff8a70), 0.22));
            } else if d < 150.0 {
                s.put(x, y, mix(p, hex(0xff8a70), 0.1));
            }
        }
    }
    // Nuvens compridas na frente do sol, com a barriga clara.
    let cloud = |s: &mut Sheet, cx: f32, cy: f32, w: f32, top: u32, low: u32| {
        for i in 0..7 {
            let t = i as f32 / 6.0 - 0.5;
            let (x, r) = (cx + t * w, (1.0 - t.abs() * 1.5) * w * 0.085 + 3.0);
            for y in (-r) as i32..=0 {
                let half = (r * r - (y * y) as f32).max(0.0).sqrt() * 1.8;
                for dx in (-half) as i32..=half as i32 {
                    let c = if (y as f32) < -r * 0.45 { top } else { low };
                    s.dot((x + dx as f32) as i32, cy as i32 + y, c);
                }
            }
        }
        for x in (cx - w * 0.62) as i32..(cx + w * 0.62) as i32 {
            s.rect(x, cy as i32, 1, 2, low);
        }
    };
    cloud(&mut s, 150.0, 96.0, 150.0, 0xc15aa8, 0x8a3f98);
    cloud(&mut s, 505.0, 72.0, 170.0, 0xb04fa6, 0x7a3894);
    cloud(&mut s, 250.0, 196.0, 210.0, 0xffb6a0, 0xf27c92);
    cloud(&mut s, 470.0, 210.0, 190.0, 0xffc3a2, 0xf58a92);
    // Monte Fuji com neve.
    let peak = |x: f32| {
        let d = (x - 118.0).abs();
        if d < 13.0 {
            138.0 + (x * 0.9).sin() * 1.5
        } else {
            138.0 + (d - 13.0).powf(0.86) * 1.12
        }
    };
    for x in 0..330 {
        let top = peak(x as f32);
        let deep = ((205.0 - top) / 40.0).clamp(0.0, 1.0);
        let snow = top
            + deep * (22.0 + 9.0 * (x as f32 * 0.42).sin().abs() + 5.0 * (x as f32 * 0.17).sin());
        for y in top as i32..H as i32 {
            let lit = (x as f32) > 118.0 + (y as f32 - 138.0) * 0.12 + (y as f32 * 0.3).sin() * 3.0;
            let c = if (y as f32) < snow {
                if lit { 0xffe3dc } else { 0xb9a2dc }
            } else if lit {
                0x8a5bb0
            } else {
                0x5f4098
            };
            let fog = ((y as f32 - 190.0) / 90.0).clamp(0.0, 0.8);
            s.put(x, y, mix(hex(c), hex(0xffa88c), fog));
        }
    }
    // Morros em camadas, cada vez mais escuros.
    for (k, (base, color, seed)) in [
        (236.0, 0xb35f9e, 3),
        (258.0, 0x81479a, 5),
        (280.0, 0x55348a, 7),
        (300.0, 0x382a70, 9),
    ]
    .into_iter()
    .enumerate()
    {
        for x in 0..W as i32 {
            let fx = x as f32;
            let top = base
                - smooth(fx / 60.0, 0.0, 512, seed) * 34.0
                - smooth(fx / 17.0, 3.0, 512, seed) * 9.0;
            // Pontas de cedros nas cristas mais próximas.
            let tree = if k >= 2 {
                ((fx * 0.55).sin().abs() * 7.0 + chance(x / 3, seed) * 5.0).max(0.0)
            } else {
                0.0
            };
            for y in (top - tree) as i32..H as i32 {
                let fog = ((y as f32 - top) / 70.0).clamp(0.0, 0.42);
                s.put(x, y, mix(hex(color), hex(0xff9c96), fog));
            }
        }
    }
    pagoda(&mut s, 520.0, 296.0);
    // Mar de névoa no vale.
    for i in 0..26 {
        let x = chance(i, 21) * W as f32;
        let y = 292.0 + chance(i, 22) * 26.0;
        let w = 60.0 + chance(i, 23) * 90.0;
        for dx in (-w) as i32..w as i32 {
            let h = ((1.0 - (dx as f32 / w).powi(2)) * 7.0) as i32;
            for dy in -h..h / 2 {
                let (px, py) = ((x + dx as f32) as i32, y as i32 + dy);
                if px >= 0 && px < W as i32 {
                    let under = s.get(px, py);
                    s.put(px, py, mix(under, hex(0xffc2b4), 0.24));
                }
            }
        }
    }
    // Penhasco na frente, com capim.
    let ground = |x: f32| {
        let left =
            306.0 + ((x - 120.0) / 60.0).tanh() * 26.0 + smooth(x / 14.0, 9.0, 512, 12) * 6.0;
        let right = 340.0 + smooth(x / 30.0, 2.0, 512, 14) * 9.0;
        let t = ((x - 190.0) / 80.0).clamp(0.0, 1.0);
        left + (right - left) * t
    };
    for x in 0..W as i32 {
        let top = ground(x as f32);
        let blade = chance(x, 31) * 8.0;
        for y in (top - blade) as i32..H as i32 {
            let d = y as f32 - top;
            let c = if d < 1.5 {
                0x6a3a8e
            } else if d < 5.0 {
                0x3a2468
            } else {
                0x1d1440
            };
            s.dot(x, y, c);
        }
    }
    branch(&mut s);
    s
}

fn pagoda(s: &mut Sheet, x: f32, foot: f32) {
    const WALL: Ramp = Ramp([0x24174e, 0x3a2468, 0x5a3480, 0x8a4a92, 0xffd08a]);
    for floor in 0..5 {
        let k = 1.0 - floor as f32 * 0.13;
        let y = foot - floor as f32 * 21.0;
        let mut p = Part::of(s);
        p.poly_by(
            &[
                (x - 16.0 * k, y - 16.0),
                (x + 16.0 * k, y - 16.0),
                (x + 16.0 * k, y + 2.0),
                (x - 16.0 * k, y + 2.0),
            ],
            WALL,
            |u, _| if u < 0.3 { 3 } else { 2 },
        );
        p.inside();
        for wx in [-9.0, 0.0, 9.0] {
            p.poly(
                &[
                    (x + wx * k - 2.0, y - 9.0),
                    (x + wx * k + 2.0, y - 9.0),
                    (x + wx * k + 2.0, y - 2.0),
                    (x + wx * k - 2.0, y - 2.0),
                ],
                WALL,
                4,
            );
        }
        s.lay(&p);
        let mut p = Part::of(s);
        p.poly(
            &[
                (x - 32.0 * k, y - 16.0),
                (x - 26.0 * k, y - 15.0),
                (x - 14.0 * k, y - 21.0),
                (x, y - 24.0),
                (x + 14.0 * k, y - 21.0),
                (x + 26.0 * k, y - 15.0),
                (x + 32.0 * k, y - 16.0),
                (x + 25.0 * k, y - 10.0),
                (x - 25.0 * k, y - 10.0),
            ],
            WALL,
            1,
        );
        p.inside();
        p.line((x - 24.0 * k, y - 15.0), (x - 6.0, y - 22.0), WALL, 3);
        s.lay(&p);
    }
    let mut p = Part::of(s);
    p.limb((x, foot - 104.0), 1.6, (x, foot - 132.0), 0.7, WALL);
    s.lay(&p);
}

/// Galho de cerejeira entrando pelo canto de cima.
fn branch(s: &mut Sheet) {
    const BARK: Ramp = Ramp([0x160f30, 0x24173e, 0x3a2350, 0x5c3566, 0x8a4c7c]);
    let limbs: [&[Point]; 6] = [
        &[
            (650.0, 16.0),
            (596.0, 34.0),
            (556.0, 28.0),
            (512.0, 44.0),
            (470.0, 40.0),
        ],
        &[(596.0, 34.0), (570.0, 62.0), (534.0, 76.0)],
        &[(556.0, 28.0), (530.0, 14.0), (498.0, 12.0)],
        &[(-10.0, 30.0), (40.0, 40.0), (82.0, 26.0), (128.0, 34.0)],
        &[(40.0, 40.0), (66.0, 62.0), (92.0, 68.0)],
        &[(640.0, 60.0), (612.0, 84.0), (600.0, 112.0)],
    ];
    for limb in limbs {
        let mut p = Part::of(s);
        p.trail(limb, 6.0, 1.4, BARK);
        s.lay(&p);
    }
    for (i, limb) in limbs.iter().enumerate() {
        for k in 0..34 {
            let t = 0.12 + chance(k, 50 + i as i32) * 0.9;
            let f = (t * (limb.len() - 1) as f32).min(limb.len() as f32 - 1.001);
            let (a, b) = (limb[f as usize], limb[f as usize + 1]);
            let q = f.fract();
            let x = a.0 + (b.0 - a.0) * q + (chance(k, 60 + i as i32) - 0.5) * 34.0;
            let y = a.1 + (b.1 - a.1) * q + (chance(k, 70 + i as i32) - 0.5) * 28.0;
            let mut p = Part::of(s);
            let r = 2.4 + chance(k, 80) * 1.6;
            for petal in 0..5 {
                let turn = petal as f32 * TAU / 5.0 + chance(k, 90) * PI;
                let tone = if turn.sin() < 0.0 {
                    4
                } else if turn.cos() < 0.0 {
                    3
                } else {
                    2
                };
                p.disc(
                    (x + turn.cos() * r, y + turn.sin() * r),
                    (r * 0.72, r * 0.72),
                    PINK,
                    tone,
                );
            }
            p.disc((x, y), (1.0, 1.0), RED, 2);
            s.lay(&p);
        }
    }
}

const PW: usize = 192;
const PH: usize = 104;

/// Os três rostos, em quadros de 192×112 (as últimas linhas ficam vazias).
pub fn portraits() -> Sheet {
    let mut frames: Vec<Sheet> = (0..3)
        .map(|i| {
            let mut out = Sheet::new(PW, 112);
            out.paste(&portrait(i), 0, 0);
            out
        })
        .collect();
    frames.extend(crate::busts::frames());
    Sheet::grid(&frames, frames.len())
}

fn portrait(who: usize) -> Sheet {
    let [skin, hair, eyes, coat, trim, _, _, scarf] = class_colors(who);
    let mut s = Sheet::new(PW, PH);
    let stops: [&[(f32, u32)]; 3] = [
        &[(0.0, 0x16143c), (0.6, 0x2f2a78), (1.0, 0x6a4ab0)],
        &[(0.0, 0x2a68c4), (0.6, 0x6ab4ee), (1.0, 0xd2f2ff)],
        &[(0.0, 0x4a0f34), (0.55, 0xb02c3c), (1.0, 0xff9440)],
    ];
    sky(&mut s, stops[who]);
    match who {
        0 => {
            // Lua cheia e pétalas.
            let mut p = Part::of(&s);
            p.disc(
                (140.0, 34.0),
                (27.0, 27.0),
                Ramp([0xf4ecc8, 0xe2d6b4, 0xfff3cc, 0xffffff, 0xffffff]),
                2,
            );
            p.inside();
            p.disc((132.0, 26.0), (6.0, 5.0), CLOTH, 2);
            p.disc((150.0, 42.0), (8.0, 6.0), CLOTH, 2);
            s.lay_soft(&p);
        }
        1 => {
            // Raios de sol.
            for y in 0..PH as i32 {
                for x in 0..PW as i32 {
                    let a = (y as f32 - 110.0).atan2(x as f32 - 96.0);
                    if (a * 22.0 / PI).rem_euclid(2.0) < 1.0 {
                        let p = s.get(x, y);
                        s.put(x, y, mix(p, [255; 4], 0.28));
                    }
                }
            }
        }
        _ => {
            // Labaredas.
            for x in 0..PW as i32 {
                for (k, (rise, c)) in [(62.0, 0xe2453c), (46.0, 0xff8b36), (28.0, 0xffd057)]
                    .into_iter()
                    .enumerate()
                {
                    let f = x as f32;
                    let h = rise
                        * (0.55
                            + 0.45 * ((f * 0.11 + k as f32).sin() * (f * 0.047 + 1.0).cos()).abs())
                        + (f * 0.35).sin() * 5.0;
                    for y in PH as i32 - h as i32..PH as i32 {
                        s.dot(x, y, c);
                    }
                }
            }
        }
    }
    let part = || Part::new(PW, PH);
    let shine = Ramp([hair.0[0], hair.0[3], hair.0[3], hair.0[4], hair.0[4]]);
    let c = 96.0;
    let mirror = |points: &[Point], side: f32| -> Vec<Point> {
        points.iter().map(|p| (c + p.0 * side, p.1)).collect()
    };

    // Cabelo de trás.
    let mut p = part();
    p.ball((c, 44.0), (43.0, 40.0), hair);
    match who {
        0 => {
            p.trail(
                &[
                    (c + 18.0, 10.0),
                    (c + 48.0, 8.0),
                    (c + 68.0, 28.0),
                    (c + 74.0, 58.0),
                ],
                12.0,
                2.0,
                hair,
            );
        }
        1 => {
            for side in [-1.0, 1.0] {
                p.poly(
                    &mirror(
                        &[
                            (24.0, 40.0),
                            (42.0, 44.0),
                            (46.0, 80.0),
                            (36.0, 98.0),
                            (26.0, 80.0),
                        ],
                        side,
                    ),
                    hair,
                    if side < 0.0 { 2 } else { 1 },
                );
            }
        }
        _ => {
            for side in [-1.0, 1.0] {
                p.poly(
                    &mirror(
                        &[
                            (24.0, 20.0),
                            (44.0, 30.0),
                            (62.0, 26.0),
                            (52.0, 44.0),
                            (70.0, 52.0),
                            (54.0, 62.0),
                            (64.0, 86.0),
                            (46.0, 80.0),
                            (40.0, 104.0),
                            (22.0, 80.0),
                        ],
                        side,
                    ),
                    hair,
                    if side < 0.0 { 2 } else { 1 },
                );
            }
        }
    }
    s.lay(&p);

    // Pescoço e ombros.
    let mut p = part();
    p.poly(
        &[
            (c - 13.0, 78.0),
            (c + 13.0, 78.0),
            (c + 17.0, 104.0),
            (c - 17.0, 104.0),
        ],
        skin,
        1,
    );
    s.lay(&p);
    let mut p = part();
    let body = if who == 2 { skin } else { coat };
    p.lit(
        &[
            (c - 66.0, 104.0),
            (c - 56.0, 92.0),
            (c - 22.0, 88.0),
            (c, 100.0),
            (c + 22.0, 88.0),
            (c + 56.0, 92.0),
            (c + 66.0, 104.0),
        ],
        body,
    );
    s.lay(&p);
    let mut p = part();
    match who {
        0 => {
            p.poly(
                &[
                    (c - 32.0, 90.0),
                    (c - 10.0, 84.0),
                    (c + 14.0, 86.0),
                    (c + 34.0, 90.0),
                    (c + 30.0, 104.0),
                    (c - 30.0, 104.0),
                ],
                scarf,
                2,
            );
            p.inside();
            p.poly(
                &[
                    (c - 30.0, 98.0),
                    (c + 6.0, 95.0),
                    (c + 34.0, 88.0),
                    (c + 34.0, 104.0),
                    (c - 30.0, 104.0),
                ],
                scarf,
                1,
            );
            p.line((c - 30.0, 91.0), (c - 6.0, 87.0), scarf, 3);
            p.line((c - 29.0, 92.0), (c - 5.0, 88.0), scarf, 3);
        }
        1 => {
            for side in [-1.0, 1.0] {
                p.ball((c + side * 50.0, 100.0), (24.0, 15.0), STEEL);
            }
            p.poly(
                &[
                    (c - 24.0, 92.0),
                    (c + 24.0, 92.0),
                    (c + 28.0, 104.0),
                    (c - 28.0, 104.0),
                ],
                STEEL,
                2,
            );
            p.inside();
            p.line((c - 74.0, 97.0), (c - 28.0, 97.0), trim, 2);
            p.line((c + 28.0, 97.0), (c + 74.0, 97.0), trim, 2);
            p.line((c - 24.0, 94.0), (c + 24.0, 94.0), trim, 3);
            p.line((c - 24.0, 95.0), (c + 24.0, 95.0), trim, 2);
        }
        _ => {
            for i in 0..13 {
                let x = c - 60.0 + i as f32 * 10.0;
                let y = 98.0 - (1.0 - ((x - c) / 60.0).abs()) * -4.0;
                p.ball((x, y), (9.0, 9.0), trim);
            }
        }
    }
    s.lay(&p);

    // Orelhas e rosto.
    let mut p = part();
    for side in [-1.0, 1.0] {
        p.poly(
            &mirror(
                &[(27.0, 50.0), (34.0, 46.0), (35.0, 56.0), (28.0, 64.0)],
                side,
            ),
            skin,
            if side < 0.0 { 2 } else { 1 },
        );
    }
    s.lay(&p);
    let mut p = part();
    p.ball((c, 42.0), (30.0, 28.0), skin);
    p.poly(
        &[
            (c - 29.5, 44.0),
            (c + 29.5, 44.0),
            (c + 27.5, 62.0),
            (c + 17.0, 78.0),
            (c + 4.0, 86.0),
            (c - 4.0, 86.0),
            (c - 17.0, 78.0),
            (c - 27.5, 62.0),
        ],
        skin,
        2,
    );
    p.inside();
    p.poly(
        &[
            (c + 20.0, 40.0),
            (c + 32.0, 40.0),
            (c + 28.0, 64.0),
            (c + 17.0, 79.0),
            (c + 4.0, 87.0),
            (c + 6.0, 80.0),
            (c + 19.0, 66.0),
        ],
        skin,
        1,
    );
    // Sombra recortada da franja.
    p.poly(
        &[
            (c - 31.0, 20.0),
            (c + 31.0, 20.0),
            (c + 30.0, 48.0),
            (c + 20.0, 42.0),
            (c + 12.0, 50.0),
            (c + 2.0, 43.0),
            (c - 6.0, 52.0),
            (c - 15.0, 43.0),
            (c - 24.0, 50.0),
            (c - 31.0, 44.0),
        ],
        skin,
        1,
    );
    s.lay(&p);

    // Olhos.
    for side in [-1.0_f32, 1.0] {
        let e = |x: f32, y: f32| (c + side * x, y);
        let line = Ramp([INK; 5]);
        let mut p = part();
        p.poly(
            &[
                e(6.0, 60.0),
                e(9.0, 54.0),
                e(17.0, 51.5),
                e(24.0, 54.5),
                e(23.0, 63.0),
                e(16.0, 66.5),
                e(9.0, 65.0),
            ],
            CLOTH,
            3,
        );
        p.inside();
        p.poly(
            &[e(5.0, 50.0), e(26.0, 50.0), e(26.0, 56.0), e(5.0, 57.0)],
            CLOTH,
            1,
        );
        p.disc(e(14.5, 59.5), (6.0, 8.2), eyes, 1);
        p.disc(e(14.5, 62.0), (4.8, 5.4), eyes, 2);
        p.disc(e(14.5, 64.4), (3.4, 2.8), eyes, 3);
        p.disc(e(14.5, 59.0), (2.3, 3.6), line, 0);
        s.lay_soft(&p);
        let mut p = part();
        // Cílios grossos, com a ponta puxada para fora.
        let brow = if who == 1 { 0.0 } else { 2.0 };
        for t in 0..=20 {
            let t = t as f32 / 20.0;
            let x = 5.0 + t * 20.0;
            let y = 57.0 + brow * 0.6 - (t * PI * 0.86).sin() * 6.6 + t * 1.6 - brow * t * 0.5;
            p.disc(e(x, y), (1.3, 1.0 + t * 1.1), line, 0);
        }
        p.poly(&[e(23.0, 53.0), e(29.0, 50.5), e(25.0, 58.0)], line, 0);
        p.line(e(11.0, 66.5), e(20.0, 66.0), skin, 0);
        // Sobrancelha.
        for t in 0..=16 {
            let t = t as f32 / 16.0;
            let y = if who == 1 {
                45.0 - (t * PI).sin() * 2.4 + t
            } else {
                48.0 - t * 5.0 - (t * PI).sin()
            };
            p.disc(e(6.0 + t * 19.0, y), (1.4, 1.7 - t * 0.7), hair, 1);
        }
        s.lay_soft(&p);
        // O brilho fica do mesmo lado nos dois olhos.
        let gx = c + side * 14.5 - 2.6;
        let mut p = part();
        p.disc((gx, 56.0), (2.1, 2.5), CLOTH, 4);
        p.disc((gx + 5.0, 64.0), (1.1, 1.1), CLOTH, 4);
        s.lay_soft(&p);
    }
    // Nariz e boca.
    let mut p = part();
    p.line((c + 1.0, 69.0), (c + 2.0, 71.0), skin, 0);
    p.dots(&[(96, 72), (97, 72)], skin, 1);
    match who {
        0 => {
            p.line((c - 5.0, 77.5), (c + 5.0, 77.0), skin, 0);
            // Cicatriz de duelo.
            p.line((c - 21.0, 63.0), (c - 13.0, 73.0), RED, 1);
            p.line((c - 20.0, 63.0), (c - 12.0, 73.0), skin, 3);
        }
        1 => {
            for t in 0..=12 {
                let t = t as f32 / 12.0;
                p.disc(
                    (c - 6.0 + t * 12.0, 76.0 + (t * PI).sin() * 2.0),
                    (0.8, 0.8),
                    skin,
                    0,
                );
            }
        }
        _ => {
            // Sorriso com um canino e pintura de guerra.
            p.poly(
                &[
                    (c - 9.0, 75.0),
                    (c + 10.0, 73.0),
                    (c + 7.0, 80.0),
                    (c - 1.0, 82.0),
                    (c - 7.0, 79.0),
                ],
                Ramp([0x5a1026; 5]),
                0,
            );
            p.poly(
                &[
                    (c - 8.0, 75.4),
                    (c + 9.0, 73.6),
                    (c + 7.0, 76.6),
                    (c - 7.0, 77.4),
                ],
                CLOTH,
                4,
            );
            p.poly(
                &[(c + 4.0, 76.0), (c + 8.0, 75.6), (c + 6.4, 79.4)],
                CLOTH,
                4,
            );
            for side in [-1.0, 1.0] {
                p.poly(
                    &mirror(
                        &[(17.0, 69.0), (26.0, 66.0), (24.5, 69.0), (17.0, 72.0)],
                        side,
                    ),
                    RED,
                    2,
                );
                p.poly(
                    &mirror(
                        &[(16.0, 74.0), (22.0, 72.0), (20.0, 75.0), (15.0, 77.0)],
                        side,
                    ),
                    RED,
                    2,
                );
            }
        }
    }
    s.lay_soft(&p);

    // Franja em mechas grandes.
    let mut p = part();
    p.poly(
        &[
            (c - 42.0, 46.0),
            (c - 38.0, 20.0),
            (c - 20.0, 4.0),
            (c + 6.0, 0.0),
            (c + 28.0, 8.0),
            (c + 41.0, 26.0),
            (c + 42.0, 48.0),
            (c + 30.0, 34.0),
            (c - 30.0, 34.0),
        ],
        hair,
        2,
    );
    let locks: &[[Point; 3]] = match who {
        0 => &[
            [(-42.0, 30.0), (-24.0, 28.0), (-37.0, 76.0)],
            [(-32.0, 28.0), (-12.0, 26.0), (-25.0, 54.0)],
            [(-20.0, 24.0), (2.0, 24.0), (-7.0, 58.0)],
            [(-4.0, 24.0), (18.0, 24.0), (13.0, 50.0)],
            [(10.0, 24.0), (32.0, 28.0), (27.0, 52.0)],
            [(24.0, 28.0), (42.0, 32.0), (37.0, 74.0)],
            [(-36.0, 24.0), (-22.0, 8.0), (-50.0, 6.0)],
            [(-18.0, 8.0), (8.0, 4.0), (12.0, -10.0)],
            [(4.0, 4.0), (30.0, 12.0), (44.0, -2.0)],
        ],
        1 => &[
            [(-42.0, 30.0), (-26.0, 28.0), (-36.0, 88.0)],
            [(-34.0, 24.0), (-4.0, 20.0), (-24.0, 52.0)],
            [(-18.0, 20.0), (10.0, 20.0), (-9.0, 52.0)],
            [(0.0, 20.0), (24.0, 22.0), (17.0, 49.0)],
            [(14.0, 22.0), (36.0, 28.0), (30.0, 52.0)],
            [(26.0, 28.0), (42.0, 32.0), (37.0, 86.0)],
            [(-6.0, 6.0), (18.0, 6.0), (30.0, -8.0)],
        ],
        _ => &[
            [(-44.0, 28.0), (-26.0, 26.0), (-42.0, 78.0)],
            [(-34.0, 26.0), (-12.0, 24.0), (-29.0, 53.0)],
            [(-18.0, 24.0), (4.0, 22.0), (-3.0, 55.0)],
            [(2.0, 24.0), (22.0, 24.0), (20.0, 50.0)],
            [(16.0, 26.0), (36.0, 28.0), (33.0, 54.0)],
            [(26.0, 28.0), (44.0, 30.0), (44.0, 80.0)],
            [(-38.0, 30.0), (-26.0, 10.0), (-66.0, 10.0)],
            [(-32.0, 14.0), (-12.0, 4.0), (-44.0, -12.0)],
            [(-14.0, 8.0), (8.0, 4.0), (-6.0, -18.0)],
            [(4.0, 6.0), (26.0, 10.0), (32.0, -16.0)],
            [(24.0, 10.0), (40.0, 30.0), (64.0, 6.0)],
        ],
    };
    for lock in locks {
        p.poly(&mirror(lock, 1.0), hair, 2);
    }
    p.inside();
    for lock in locks {
        // Cada mecha tem sombra do lado direito.
        let tip = lock[2];
        if tip.1 > 40.0 {
            let mid = ((lock[0].0 + lock[1].0) / 2.0 + 3.0, 30.0);
            p.poly(&mirror(&[mid, (lock[1].0, lock[1].1), tip], 1.0), hair, 1);
        }
    }
    // Faixa de brilho em zigue-zague, típica de anime.
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let x = c - 34.0 + t * 62.0;
        let y = 24.0 - (t * PI).sin() * 10.0;
        let tall = if i % 2 == 0 { 8.0 } else { 4.5 };
        p.poly(
            &[
                (x - 3.4, y),
                (x, y - tall * 0.4),
                (x + 3.4, y),
                (x, y + tall),
            ],
            shine,
            if t < 0.45 { 4 } else { 1 },
        );
    }
    s.lay(&p);
    match who {
        1 => {
            // Tiara com pedra azul.
            let mut p = part();
            p.poly(
                &[
                    (c - 40.0, 30.0),
                    (c - 20.0, 27.0),
                    (c, 32.0),
                    (c + 20.0, 27.0),
                    (c + 40.0, 30.0),
                    (c + 39.0, 35.0),
                    (c + 18.0, 33.0),
                    (c, 40.0),
                    (c - 18.0, 33.0),
                    (c - 39.0, 35.0),
                ],
                STEEL,
                2,
            );
            p.inside();
            p.line((c - 40.0, 30.0), (c - 20.0, 28.0), STEEL, 4);
            p.line((c - 20.0, 28.0), (c, 33.0), STEEL, 4);
            p.line((c, 33.0), (c + 20.0, 28.0), STEEL, 4);
            s.lay(&p);
            let mut p = part();
            p.ball((c, 35.0), (5.0, 6.4), BLUE);
            p.disc((c - 1.6, 32.4), (1.4, 1.6), CLOTH, 4);
            s.lay(&p);
        }
        2 => {
            // Presa de lobo pendurada no pescoço.
            let mut p = part();
            p.poly(
                &[(c - 4.0, 97.0), (c + 4.0, 97.0), (c + 1.0, 106.0)],
                BONE,
                3,
            );
            s.lay(&p);
        }
        _ => {}
    }
    s
}
