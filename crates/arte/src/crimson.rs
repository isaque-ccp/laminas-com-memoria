//! Os habitantes do Jardim Carmesim e o sangue que eles usam. Todos olham para a esquerda.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, blade, paint::*};

const CELL: usize = 64;
const HAIR: Ramp = Ramp([INK, 0x1d1533, 0x30264f, 0x55478a, 0x9486cf]);
const GHOST: Ramp = Ramp([0x6b4a66, 0xd8b4c2, 0xf8e6e4, 0xfff7f2, 0xffffff]);
const WINE: Ramp = Ramp([0x2a0a2e, 0x5a1846, 0x8c2a5a, 0xc85078, 0xffa8b4]);
const ROBE: Ramp = Ramp([0x130c26, 0x2a1a42, 0x46295f, 0x6d4488, 0xa57cc0]);

/// Colunas: 4 rastejando, preparo, bote, 2 bebendo e atordoada.
pub fn leech() -> Sheet {
    // Altura da cabeça, quanto o corpo estica e quanto incha.
    let mut poses = Vec::new();
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        poses.push((41.0 + a.sin() * 1.5, a.sin() * 3.0, 0.0, a));
    }
    poses.push((30.0, -7.0, 0.6, 1.0));
    poses.push((42.0, 9.0, -0.8, 2.0));
    poses.push((52.0, 1.0, 1.0, 0.0));
    poses.push((52.0, 0.0, 2.6, 1.5));
    poses.push((51.0, 2.0, -0.6, 0.0));
    let last = poses.len() - 1;
    let frames: Vec<Sheet> = poses
        .into_iter()
        .enumerate()
        .map(|(i, (head, reach, swell, wave))| {
            let mut out = Sheet::new(CELL, CELL);
            // Do rabo à cabeça.
            let spine = |t: f32| -> Point {
                let x = 52.0 - (36.0 + reach) * t;
                let rise = ((t - 0.45).max(0.0) / 0.55).powi(2);
                let hump = (t * PI * 2.0 + wave).sin().max(0.0) * 3.0;
                (x, 50.0 - hump - (50.0 - head) * rise)
            };
            let wide = |t: f32| 3.0 + (t * PI).sin() * 5.0 + swell * (t * PI).sin() + t * 2.0;
            let mut p = Part::new(CELL, CELL);
            for k in 0..=24 {
                let t = k as f32 / 24.0;
                p.ball(spine(t), (wide(t) * 0.9, wide(t)), WINE);
            }
            p.inside();
            // Anéis do corpo e o brilho molhado das costas.
            for k in 1..9 {
                let t = k as f32 / 9.0;
                let ((x, y), r) = (spine(t), wide(t));
                p.line((x, y - r), (x + 2.0, y + r), WINE, 1);
            }
            for k in 2..22 {
                let t = k as f32 / 24.0;
                let ((x, y), r) = (spine(t), wide(t));
                if k % 3 != 0 {
                    p.disc((x, y - r * 0.62), (1.6, 0.9), WINE, 4);
                }
            }
            out.lay(&p);
            // Boca redonda, com dentes claros em volta.
            let (x, y) = spine(1.0);
            let mouth = if i == 5 { 5.4 } else { 3.8 };
            let mut p = Part::new(CELL, CELL);
            p.disc((x - 2.5, y), (mouth * 0.8, mouth), BONE, 3);
            p.inside();
            p.disc((x - 3.0, y), (mouth * 0.5, mouth * 0.66), BLOOD, 0);
            out.lay(&p);
            let (ex, ey) = (x as i32 + 3, (y - wide(1.0) * 0.55) as i32);
            if i == last {
                out.rect(ex - 1, ey, 3, 1, INK);
            } else {
                out.rect(ex - 1, ey - 1, 3, 3, INK);
                out.rect(ex - 1, ey - 1, 2, 2, 0xffd36a);
            }
            out.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

/// Colunas: 4 parado, 4 andando, preparo, lançamento e atordoado.
pub fn acolyte() -> Sheet {
    struct Pose {
        down: f32,
        lean: f32,
        hands: [Point; 2],
        orb: f32,
        wind: f32,
    }
    let rest = |i: usize| Pose {
        down: [0.0, 0.0, 1.0, 1.0][i],
        lean: 0.0,
        hands: [(24.0, 41.0), (36.0, 41.0)],
        orb: 2.0,
        wind: i as f32 * TAU / 4.0,
    };
    let mut poses: Vec<Pose> = (0..4).map(rest).collect();
    poses.extend((0..4).map(|i| Pose {
        lean: -2.0,
        ..rest(i)
    }));
    poses.push(Pose {
        down: 1.0,
        lean: 1.5,
        hands: [(18.0, 15.0), (41.0, 15.0)],
        orb: 5.0,
        wind: 1.0,
    });
    poses.push(Pose {
        down: 2.0,
        lean: -4.0,
        hands: [(13.0, 35.0), (39.0, 42.0)],
        orb: 0.0,
        wind: 3.0,
    });
    poses.push(Pose {
        down: 5.0,
        lean: 3.0,
        hands: [(24.0, 50.0), (42.0, 50.0)],
        orb: 0.0,
        wind: 0.0,
    });
    let last = poses.len() - 1;
    let frames: Vec<Sheet> = poses
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let part = || Part::new(CELL, CELL);
            // A barra do manto fica no chão, e o corpo se inclina a partir dela.
            let up = |x: f32, y: f32| {
                let high = ((57.0 - y) / 40.0).clamp(0.0, 1.0);
                (32.0 + x + s.lean * high, y + s.down * high)
            };
            let ups = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| up(p.0, p.1)).collect() };
            let wave = |k: f32| (s.wind + k * 1.4).sin();
            let mut out = Sheet::new(CELL, CELL);
            let arm = |out: &mut Sheet, from: Point, hand: Point| {
                let mut p = part();
                let mid = ((from.0 + hand.0) / 2.0, (from.1 + hand.1) / 2.0 + 1.5);
                p.limb(from, 3.2, mid, 4.2, ROBE);
                p.limb(mid, 4.2, hand, 4.8, ROBE);
                p.inside();
                p.disc(hand, (4.2, 2.2), BLOOD, 2);
                out.lay(&p);
                let mut p = part();
                p.ball(hand, (2.1, 2.1), GHOST);
                out.lay(&p);
            };
            arm(&mut out, up(6.0, 33.0), s.hands[1]);
            let mut p = part();
            p.lit(
                &ups(&[
                    (-7.0, 30.0),
                    (7.0, 30.0),
                    (10.0, 44.0),
                    (14.0 + wave(0.0), 56.0),
                    (6.0, 57.5),
                    (0.0, 56.0),
                    (-6.0, 57.5),
                    (-13.0 + wave(1.0), 56.0),
                    (-9.0, 44.0),
                ]),
                ROBE,
            );
            p.inside();
            // Barra manchada, faixa e dobras.
            p.poly(
                &ups(&[(-16.0, 53.0), (16.0, 52.0), (16.0, 59.0), (-16.0, 59.0)]),
                BLOOD,
                1,
            );
            for x in [-11.0, -5.0, 2.0, 8.0] {
                p.line(up(x, 53.0), up(x + 2.0, 49.0 + wave(x)), BLOOD, 1);
            }
            p.line(up(-1.0, 45.0), up(-3.0, 56.0), ROBE, 1);
            p.line(up(5.0, 45.0), up(8.0, 56.0), ROBE, 1);
            p.poly(
                &ups(&[(-11.0, 41.0), (11.0, 41.0), (11.0, 45.0), (-11.0, 45.0)]),
                BLOOD,
                2,
            );
            p.line(up(-11.0, 42.0), up(5.0, 42.0), BLOOD, 3);
            out.lay(&p);
            // Capuz pontudo e máscara branca com uma lágrima.
            let mut p = part();
            p.ball(up(0.0, 23.0), (11.0, 11.5), ROBE);
            p.poly(&ups(&[(-4.0, 13.0), (5.0, 12.0), (12.0, 5.0)]), ROBE, 2);
            p.poly(
                &ups(&[(-10.0, 25.0), (11.0, 25.0), (9.0, 35.0), (-8.0, 35.0)]),
                ROBE,
                1,
            );
            out.lay(&p);
            let mut p = part();
            p.ball(up(-3.0, 24.0), (7.0, 8.0), GHOST);
            p.poly(&ups(&[(-9.0, 26.0), (3.0, 26.0), (-3.0, 34.0)]), GHOST, 2);
            out.lay(&p);
            let (x, y) = up(-3.0, 24.0);
            let (x, y) = (x.round() as i32, y.round() as i32);
            for ex in [-5, 1] {
                if i == last {
                    out.rect(x + ex, y + 1, 4, 1, INK);
                } else {
                    out.rect(x + ex, y, 4, 2, INK);
                    out.rect(x + ex + 1, y, 1, 1, 0xff5a5a);
                }
            }
            out.rect(x + 2, y + 2, 1, 5, 0xb92340);
            out.rect(x - 2, y - 6, 2, 2, 0xb92340);
            arm(&mut out, up(-6.0, 33.0), s.hands[0]);
            if s.orb > 0.0 {
                // O sangue que flutua entre as mãos.
                let at = (
                    (s.hands[0].0 + s.hands[1].0) / 2.0,
                    s.hands[0].1.min(s.hands[1].1) - s.orb - 1.0,
                );
                orb(&mut out, at, s.orb);
            }
            out.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

fn orb(out: &mut Sheet, at: Point, r: f32) {
    let mut p = Part::of(out);
    p.ball(at, (r, r), BLOOD);
    p.disc(
        (at.0 - r * 0.35, at.1 - r * 0.35),
        (r * 0.3, r * 0.3),
        BLOOD,
        4,
    );
    out.lay(&p);
}

pub(crate) const LADY_W: usize = 128;
pub(crate) const LADY_H: usize = 96;

#[derive(Clone, Copy)]
pub(crate) struct Lady {
    pub down: f32,
    pub lean: f32,
    /// Mão da frente e mão de trás, contadas do meio do corpo.
    pub hands: [Point; 2],
    pub wind: f32,
    /// Ângulo da lâmina de sangue na mão da frente.
    pub blade: Option<f32>,
    /// Sangue juntado sobre a mão da frente.
    pub orb: f32,
    pub eyes_shut: bool,
    pub mouth: bool,
    pub kneeling: bool,
}

/// Colunas: 4 parada, 4 deslizando, junta sangue, lança, crava os espinhos, bebe, ergue a lâmina,
/// 2 cortando e atordoada.
pub fn akane() -> Sheet {
    let rest = Lady {
        down: 0.0,
        lean: 0.0,
        hands: [(-13.0, 57.0), (12.0, 58.0)],
        wind: 0.0,
        blade: None,
        orb: 0.0,
        eyes_shut: false,
        mouth: false,
        kneeling: false,
    };
    let mut poses = Vec::new();
    for i in 0..4 {
        let down = [0.0, 0.5, 1.0, 0.5][i];
        poses.push(Lady {
            down,
            hands: [(-13.0, 57.0 + down), (12.0, 58.0 + down)],
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    for i in 0..4 {
        poses.push(Lady {
            lean: -4.0,
            hands: [(-10.0, 56.0), (16.0, 55.0)],
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    poses.push(Lady {
        lean: 3.0,
        hands: [(-15.0, 27.0), (15.0, 50.0)],
        orb: 6.0,
        wind: 1.0,
        ..rest
    });
    poses.push(Lady {
        lean: -6.0,
        hands: [(-29.0, 44.0), (17.0, 52.0)],
        wind: 3.0,
        mouth: true,
        ..rest
    });
    poses.push(Lady {
        down: 3.0,
        lean: -2.0,
        hands: [(-19.0, 68.0), (18.0, 67.0)],
        wind: 2.0,
        ..rest
    });
    poses.push(Lady {
        lean: 3.0,
        hands: [(-24.0, 40.0), (25.0, 40.0)],
        wind: 0.5,
        eyes_shut: true,
        mouth: true,
        ..rest
    });
    poses.push(Lady {
        lean: 4.0,
        hands: [(-19.0, 35.0), (16.0, 52.0)],
        blade: Some(-0.40 * PI),
        wind: 1.0,
        ..rest
    });
    for (hand, angle, wind) in [
        ((-22.0, 50.0), 0.98 * PI, 3.0),
        ((-18.0, 60.0), 0.80 * PI, 4.0),
    ] {
        poses.push(Lady {
            down: 2.0,
            lean: -7.0,
            hands: [hand, (18.0, 50.0)],
            blade: Some(angle),
            wind,
            mouth: true,
            ..rest
        });
    }
    poses.push(Lady {
        down: 11.0,
        lean: -3.0,
        hands: [(-15.0, 70.0), (9.0, 62.0)],
        eyes_shut: true,
        kneeling: true,
        ..rest
    });
    let frames: Vec<Sheet> = poses.iter().map(lady).collect();
    Sheet::grid(&frames, 8)
}

pub(crate) fn lady(s: &Lady) -> Sheet {
    let part = || Part::new(LADY_W, LADY_H);
    const FLOOR: f32 = 88.0;
    let up = |x: f32, y: f32| {
        let high = ((FLOOR - y) / 55.0).clamp(0.0, 1.2);
        (64.0 + x + s.lean * high, y + s.down * high.min(1.0))
    };
    let ups = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| up(p.0, p.1)).collect() };
    let wave = |k: f32| (s.wind + k * 1.3).sin();
    let mut out = Sheet::new(LADY_W, LADY_H);

    // Cabelo solto, até abaixo da cintura.
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-9.0, 24.0),
            (10.0, 24.0),
            (14.0, 40.0),
            (16.0 + wave(0.0), 56.0),
            (21.0 + wave(1.0) * 2.0, 70.0),
            (24.0 + wave(2.0) * 2.5, 78.0),
            (17.0 + wave(1.5) * 2.0, 75.0),
            (15.0 + wave(2.0) * 2.0, 80.0),
            (10.0 + wave(1.0), 72.0),
            (4.0, 74.0),
            (-6.0, 56.0),
        ]),
        HAIR,
        |u, v| if u > 0.78 || v > 0.86 { 1 } else { 2 },
    );
    p.inside();
    for x in [8.0, 12.0] {
        p.line(up(x, 40.0), up(x + 6.0 + wave(1.0), 72.0), HAIR, 3);
    }
    out.lay(&p);

    // Manga comprida: abre no pulso e pende.
    let sleeve = |out: &mut Sheet, from: Point, hand: Point| {
        let hand = up(hand.0, hand.1);
        let way = (hand.0 - from.0, hand.1 - from.1);
        let mid = (from.0 + way.0 * 0.55, from.1 + way.1 * 0.55 + 1.0);
        let drop = if s.kneeling { 9.0 } else { 17.0 };
        let mut p = part();
        p.limb(from, 4.4, mid, 4.8, CLOTH);
        p.lit(
            &[
                (from.0 + way.0 * 0.25, from.1 + way.1 * 0.25 - 3.0),
                (hand.0, hand.1 - 4.0),
                (hand.0 + 1.0, hand.1 + 4.0),
                (hand.0 + 4.0 + wave(0.0), hand.1 + drop),
                (hand.0 + 11.0 + wave(1.0), hand.1 + drop - 1.0),
                (mid.0 + 5.0, mid.1 + 5.0),
            ],
            CLOTH,
        );
        p.inside();
        // A barra da manga está encharcada.
        for k in 0..18 {
            let x = hand.0 - 3.0 + k as f32;
            let high = drop - 6.0 - (k as f32 * 1.7).sin() * 2.5;
            p.line((x, hand.1 + high), (x, hand.1 + drop + 2.0), BLOOD, 2);
        }
        out.lay(&p);
        let mut p = part();
        p.ball(hand, (2.6, 2.6), GHOST);
        out.lay(&p);
    };
    sleeve(&mut out, up(7.0, 46.0), s.hands[1]);

    // Saia do quimono, que se espalha no chão.
    let (wide, waist) = if s.kneeling {
        (25.0, 66.0)
    } else {
        (17.0, 58.0)
    };
    let mut p = part();
    p.lit(
        &ups(&[
            (-8.0, waist),
            (8.0, waist),
            (12.0, 72.0),
            (wide + 6.0 + wave(0.0), 86.0),
            (wide - 4.0, 89.0),
            (4.0, 87.5),
            (-5.0, 89.0),
            (-wide + wave(1.0), 87.0),
            (-11.0, 72.0),
        ]),
        CLOTH,
    );
    p.inside();
    p.line(up(-3.0, waist), up(-8.0, 88.0), CLOTH, 1);
    p.line(up(4.0, waist), up(9.0, 88.0), CLOTH, 1);
    p.line(up(-5.0, waist + 4.0), up(-12.0, 86.0), CLOTH, 4);
    // O sangue sobe pela barra em línguas.
    for k in 0..64 {
        let x = k as f32 - 30.0;
        let high = 5.0 + (x * 0.55).sin() * 3.0 + (x * 0.21 + 1.0).sin() * 3.5;
        p.line(up(x, 90.0), up(x, 90.0 - high.max(1.0)), BLOOD, 2);
        p.line(up(x, 90.0), up(x, 90.0 - high * 0.45), BLOOD, 1);
    }
    for (x, y, r) in [(6.0, 70.0, 1.8), (9.0, 75.0, 1.2), (-7.0, 74.0, 1.4)] {
        p.disc(up(x, y), (r, r * 1.3), BLOOD, 2);
    }
    out.lay(&p);

    // Tronco, gola cruzada e faixa larga.
    let mut p = part();
    p.lit(
        &ups(&[
            (-9.0, 42.0),
            (9.0, 42.0),
            (9.0, waist + 1.0),
            (-9.0, waist + 1.0),
        ]),
        CLOTH,
    );
    p.inside();
    p.poly(&ups(&[(-6.0, 41.0), (4.0, 41.0), (-1.0, 50.0)]), GHOST, 2);
    p.line(up(-6.0, 41.0), up(0.0, 52.0), BLOOD, 2);
    p.line(up(-5.0, 41.0), up(1.0, 52.0), BLOOD, 2);
    p.line(up(5.0, 41.0), up(-3.0, 52.0), BLOOD, 2);
    p.line(up(4.0, 41.0), up(-4.0, 52.0), BLOOD, 3);
    out.lay(&p);
    let mut p = part();
    p.lit(
        &ups(&[
            (-9.5, waist - 7.0),
            (9.5, waist - 7.0),
            (9.5, waist + 1.5),
            (-9.5, waist + 1.5),
        ]),
        BLOOD,
    );
    p.inside();
    p.line(up(-10.0, waist - 3.0), up(10.0, waist - 3.0), GOLD, 2);
    out.lay(&p);

    let held = |out: &mut Sheet| {
        let Some(angle) = s.blade else { return };
        let hand = up(s.hands[0].0, s.hands[0].1);
        let (sin, cos) = angle.sin_cos();
        let from = (hand.0 + cos * 2.0, hand.1 + sin * 2.0);
        blade(out, from, angle, 34.0, 2.6, BLOOD);
        // Gotas que se soltam do fio.
        for (k, side) in [(12.0, 4.0), (21.0, 5.0), (29.0, 4.5)] {
            let mut p = part();
            let at = (from.0 + cos * k - sin * side, from.1 + sin * k + cos * side);
            p.disc(at, (1.3, 1.6), BLOOD, 3);
            out.lay(&p);
        }
    };
    let raised = s.hands[0].1 < 36.0;
    if raised {
        held(&mut out);
        sleeve(&mut out, up(-7.0, 46.0), s.hands[0]);
    }

    // Rosto pálido, franja reta e uma camélia.
    let mut p = part();
    p.ball(up(-1.0, 31.0), (9.4, 10.0), GHOST);
    p.poly(&ups(&[(-9.0, 34.0), (7.0, 34.0), (-2.0, 42.5)]), GHOST, 2);
    p.inside();
    p.poly(
        &ups(&[(5.0, 24.0), (10.0, 24.0), (8.0, 40.0), (3.0, 40.0)]),
        GHOST,
        1,
    );
    out.lay(&p);
    let (x, y) = up(-1.0, 31.0);
    let (x, y) = (x.round() as i32, y.round() as i32);
    for ex in [-7, 1] {
        if s.eyes_shut {
            out.rect(x + ex, y + 3, 4, 1, INK);
            out.dot(x + ex - 1, y + 2, INK);
        } else {
            out.rect(x + ex - 1, y, 5, 1, INK);
            out.rect(x + ex, y + 1, 3, 3, 0xd3203f);
            out.rect(x + ex + 1, y + 1, 1, 3, INK);
            out.dot(x + ex, y + 1, 0xffffff);
            // A pintura vermelha no canto do olho.
            out.dot(x + ex + 3, y + 1, 0xb92340);
            out.dot(x + ex + 4, y, 0xb92340);
        }
    }
    if s.mouth {
        out.rect(x - 3, y + 6, 4, 3, 0x7a1534);
        out.rect(x - 3, y + 6, 4, 1, 0xe24a55);
    } else {
        out.rect(x - 3, y + 7, 3, 1, 0xb92340);
    }
    let mut p = part();
    p.poly(
        &ups(&[
            (-11.0, 30.0),
            (-10.0, 23.0),
            (-5.0, 19.0),
            (2.0, 18.0),
            (8.0, 21.0),
            (11.0, 28.0),
            (11.0, 31.0),
            (9.0, 29.0),
            (-10.0, 29.0),
        ]),
        HAIR,
        2,
    );
    // Mechas dos lados do rosto.
    p.poly(
        &ups(&[(-11.0, 27.0), (-8.0, 28.0), (-8.5, 45.0), (-11.0, 47.0)]),
        HAIR,
        2,
    );
    p.poly(
        &ups(&[
            (7.0, 27.0),
            (12.0, 27.0),
            (13.0, 48.0),
            (8.0 + wave(0.0), 50.0),
        ]),
        HAIR,
        2,
    );
    p.inside();
    p.line(up(-8.0, 23.0), up(5.0, 21.0), HAIR, 4);
    p.line(up(-7.0, 24.0), up(3.0, 22.0), HAIR, 3);
    for x in [-6.0, -1.0, 4.0] {
        p.line(up(x, 25.0), up(x, 29.0), HAIR, 1);
    }
    p.line(up(9.0, 30.0), up(10.0, 46.0), HAIR, 3);
    out.lay(&p);
    let mut p = part();
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0 - PI / 2.0;
        p.ball(
            up(9.0 + a.cos() * 2.8, 22.0 + a.sin() * 2.8),
            (2.6, 2.6),
            RED,
        );
    }
    p.disc(up(9.0, 22.0), (1.5, 1.5), GOLD, 3);
    out.lay(&p);

    if !raised {
        held(&mut out);
        sleeve(&mut out, up(-7.0, 46.0), s.hands[0]);
    }
    if s.orb > 0.0 {
        let hand = up(s.hands[0].0, s.hands[0].1);
        orb(&mut out, (hand.0, hand.1 - s.orb - 3.0), s.orb);
    }
    out.outlined(INK)
}

/// Quadros de 64×64. Linha 1: 4 poças e 4 poças borbulhando. Linha 2: 4 espinhos subindo e
/// 2 lanças apontando para a direita.
pub fn hemo() -> Sheet {
    let mut frames = Vec::new();
    for bubbling in [false, true] {
        for i in 0..4 {
            frames.push(pool(i, bubbling));
        }
    }
    for tall in [0.35, 0.75, 1.0, 0.55] {
        frames.push(thorns(tall));
    }
    for i in 0..2 {
        frames.push(lance(i as f32));
    }
    frames.resize(16, Sheet::new(CELL, CELL));
    Sheet::grid(&frames, 8)
}

fn pool(step: i32, bubbling: bool) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    let mut p = Part::new(CELL, CELL);
    let spots = [
        (32.0, 32.0, 19.0, 11.0),
        (22.0, 36.0, 11.0, 7.0),
        (44.0, 29.0, 9.0, 6.0),
        (39.0, 39.0, 11.0, 5.0),
    ];
    for (x, y, rx, ry) in spots {
        p.disc((x, y), (rx, ry), BLOOD, 1);
    }
    for (x, y, rx, ry) in spots {
        p.disc((x, y), (rx - 2.5, ry - 2.0), BLOOD, 2);
    }
    p.inside();
    // O reflexo corre devagar pela borda de cima.
    let slide = step as f32 * 1.5;
    p.disc((25.0 + slide, 27.0), (6.0, 1.6), BLOOD, 3);
    p.disc((23.0 + slide, 26.5), (2.4, 0.9), BLOOD, 4);
    p.disc((42.0 - slide * 0.5, 36.0), (3.5, 1.0), BLOOD, 3);
    out.lay(&p);
    // Um fio claro separa a poça do chão vermelho.
    let mut out = out.outlined(0xffb9b0);
    if bubbling {
        let bubbles = [
            (24.0, 31.0, 4.0),
            (38.0, 29.0, 5.0),
            (31.0, 37.0, 3.6),
            (45.0, 34.0, 3.0),
        ];
        for (k, (x, y, r)) in bubbles.into_iter().enumerate() {
            let t = ((step + k as i32) % 4) as f32 / 3.0;
            let mut p = Part::new(CELL, CELL);
            let r = r * (0.5 + t * 0.6);
            p.ball((x, y - t * 9.0), (r, r), BLOOD);
            p.disc(
                (x - r * 0.3, y - t * 9.0 - r * 0.3),
                (r * 0.3, r * 0.3),
                CLOTH,
                3,
            );
            out.lay(&p);
        }
        out = out.outlined(0xffffff);
    }
    out
}

fn thorns(tall: f32) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    // De trás para a frente: posição do pé, altura e inclinação.
    let spikes = [
        (22.0, 38.0, 24.0, -3.0),
        (41.0, 38.0, 26.0, 4.0),
        (32.0, 41.0, 36.0, 0.0),
        (16.0, 46.0, 21.0, -6.0),
        (48.0, 46.0, 22.0, 6.0),
        (25.0, 50.0, 28.0, -3.0),
        (39.0, 50.0, 27.0, 3.0),
        (32.0, 54.0, 19.0, 1.0),
    ];
    for (x, y, high, lean) in spikes {
        let mut p = Part::new(CELL, CELL);
        let tip = (x + lean * tall, y - high * tall);
        p.poly(&[(x - 4.0, y), tip, (x + 4.0, y), (x, y + 2.0)], BLOOD, 2);
        p.inside();
        p.poly(&[(x, y + 2.0), tip, (x + 5.0, y)], BLOOD, 1);
        p.line((x - 2.0, y - 1.0), tip, BLOOD, 4);
        out.lay(&p);
        let (tx, ty) = (tip.0 as i32, tip.1 as i32);
        out.rect(tx, ty, 1, 4, 0xffffff);
    }
    out.outlined(INK)
}

fn lance(step: f32) -> Sheet {
    let mut out = Sheet::new(CELL, CELL);
    let mut p = Part::new(CELL, CELL);
    p.trail(
        &[(6.0, 32.0 + step * 2.0), (18.0, 31.0 + step), (34.0, 32.0)],
        1.0,
        3.4,
        BLOOD,
    );
    p.poly(
        &[
            (32.0, 26.0),
            (46.0, 29.0),
            (60.0, 32.0),
            (46.0, 35.0),
            (32.0, 38.0),
            (37.0, 32.0),
        ],
        BLOOD,
        2,
    );
    p.inside();
    p.line((12.0, 32.0), (57.0, 32.0), CLOTH, 3);
    p.line((34.0, 31.0), (52.0, 31.0), BLOOD, 4);
    out.lay(&p);
    out.outlined(INK).outlined(0xffd9d2)
}
