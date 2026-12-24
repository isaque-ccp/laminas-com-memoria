//! Inimigos, virados para a esquerda; o jogo espelha quando eles olham para a direita.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, blade, paint::*};

const CELL: usize = 64;
/// Largura de quem segura uma espada.
const WIDE: usize = 96;

fn part() -> Part {
    Part::new(CELL, CELL)
}

/// Colunas: 4 parado, preparo, 2 no ar e pouso.
pub fn slime() -> Sheet {
    let poses = [
        (1.0, 1.0, 0.0),
        (1.03, 0.95, 0.0),
        (1.07, 0.88, 0.0),
        (1.03, 0.95, 0.0),
        (1.22, 0.62, 0.0),
        (0.82, 1.22, 5.0),
        (0.92, 1.08, 9.0),
        (1.25, 0.6, 0.0),
    ];
    let frames: Vec<Sheet> = poses
        .into_iter()
        .enumerate()
        .map(|(i, (sx, sy, up))| {
            let floor = 56.0 - up;
            let (rx, ry) = (14.0 * sx, 11.5 * sy);
            let cy = floor - ry;
            let mut out = Sheet::new(CELL, CELL);
            let mut p = part();
            // Gota com a base achatada.
            p.ball((32.0, cy), (rx, ry), JADE);
            p.poly(
                &[
                    (32.0 - rx * 0.97, cy + 1.0),
                    (32.0 + rx * 0.97, cy + 1.0),
                    (32.0 + rx * 1.02, floor - 2.0),
                    (32.0 + rx * 0.8, floor),
                    (32.0 - rx * 0.8, floor),
                    (32.0 - rx * 1.02, floor - 2.0),
                ],
                JADE,
                2,
            );
            p.inside();
            // Núcleo, luz que atravessa o corpo e brilho.
            p.disc((32.0, floor + 1.0), (rx * 1.0, ry * 0.32), JADE, 1);
            p.disc(
                (32.0 - rx * 0.45, cy - ry * 0.45),
                (rx * 0.32, ry * 0.26),
                JADE,
                4,
            );
            p.disc((32.0 - rx * 0.72, cy), (1.6, 2.2), JADE, 3);
            p.disc((32.0 + rx * 0.55, cy + ry * 0.2), (1.5, 1.5), JADE, 3);
            p.disc((32.0 + rx * 0.3, cy - ry * 0.55), (1.1, 1.1), JADE, 3);
            out.lay(&p);
            // Rosto virado para onde ele vai.
            let angry = i == 4 || i == 5 || i == 6;
            let (ex, ey) = (32.0 - rx * 0.3, (cy + ry * 0.12).round());
            for side in [-1.0, 1.0] {
                let x = (ex + side * 5.0).round() as i32;
                let y = ey as i32;
                out.rect(x - 1, y - 2, 3, 5, INK);
                out.dot(x - 1, y - 2, 0xffffff);
                out.dot(x, y + 2, 0x2f6f8f);
                if angry {
                    let s = side as i32;
                    out.dot(x - 2 * s, y - 4, INK);
                    out.dot(x - s, y - 4, INK);
                    out.dot(x, y - 4 - 1, INK);
                    out.dot(x + s, y - 5, INK);
                }
            }
            let (mx, my) = (ex.round() as i32, ey as i32 + 3);
            if angry {
                out.rect(mx - 2, my, 5, 3, 0x7d1f45);
                out.dot(mx - 2, my, 0xffffff);
                out.dot(mx + 2, my, 0xffffff);
            } else {
                out.rect(mx - 1, my, 3, 1, INK);
            }
            for side in [-1, 1] {
                out.rect(mx + side * 8 - 1, my, 2, 1, 0xff9cb4);
            }
            // Uma folha na cabeça.
            let sway = (i as f32 * PI / 2.0).sin();
            let top = cy - ry;
            let mut p = part();
            p.limb((32.0, top + 1.0), 0.9, (33.0 + sway, top - 4.0), 0.9, LEAF);
            p.poly(
                &[
                    (33.0 + sway, top - 4.0),
                    (37.0 + sway, top - 9.0),
                    (43.0 + sway, top - 8.0),
                    (39.0 + sway, top - 3.0),
                ],
                LEAF,
                3,
            );
            p.poly(
                &[
                    (33.0 + sway, top - 4.0),
                    (29.0 + sway, top - 8.0),
                    (25.0 + sway, top - 7.0),
                    (28.0 + sway, top - 3.0),
                ],
                LEAF,
                2,
            );
            out.lay(&p);
            out.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

struct Run {
    /// Patas: frente perto, frente longe, trás perto, trás longe (deslocamento e altura).
    paws: [Point; 4],
    y: f32,
    head: Point,
    jaw: f32,
    tail: f32,
    tilt: f32,
}

/// Okami. Colunas: 2 parado, 4 correndo, preparo e bote.
pub fn wolf() -> Sheet {
    let still = Run {
        paws: [(0.0, 0.0), (3.0, 0.0), (0.0, 0.0), (3.0, 0.0)],
        y: 0.0,
        head: (0.0, 0.0),
        jaw: 0.0,
        tail: 0.0,
        tilt: 0.0,
    };
    let mut runs = vec![
        Run { ..still },
        Run {
            y: 1.0,
            head: (0.0, 1.0),
            tail: 2.0,
            ..still
        },
    ];
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let paw = |shift: f32| {
            let t = a + shift;
            (t.cos() * 6.0, t.sin().max(0.0) * 4.0)
        };
        runs.push(Run {
            paws: [paw(0.0), paw(0.6), paw(PI), paw(PI + 0.6)],
            y: -(a.sin().abs() * 1.5),
            head: (-1.0, a.sin()),
            jaw: 0.5,
            tail: a.cos() * 2.0,
            tilt: a.sin() * 0.6,
        });
    }
    runs.push(Run {
        paws: [(-4.0, 0.0), (-1.0, 0.0), (3.0, 0.0), (6.0, 0.0)],
        y: 5.0,
        head: (2.0, 4.0),
        jaw: 1.5,
        tail: -4.0,
        tilt: 2.0,
    });
    runs.push(Run {
        paws: [(-12.0, 9.0), (-9.0, 7.0), (11.0, 4.0), (14.0, 6.0)],
        y: -4.0,
        head: (-5.0, 0.0),
        jaw: 4.0,
        tail: -3.0,
        tilt: -2.0,
    });
    const PELT: Ramp = Ramp([0x1b1a3a, 0x353862, 0x545c90, 0x8290bf, 0xb9c8e6]);
    const PALE: Ramp = Ramp([0x3d3b66, 0x9d9fc4, 0xdcdff0, 0xf8f8ff, 0xffffff]);
    let frames: Vec<Sheet> = runs
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let mut out = Sheet::new(CELL, CELL);
            let (front, back) = ((23.0, 42.0 + r.y + r.tilt), (42.0, 42.0 + r.y - r.tilt));
            let leg = |out: &mut Sheet, hip: Point, paw: Point, rear: bool, ramp: Ramp| {
                let foot = (hip.0 + paw.0 - 1.0, 54.0 - paw.1);
                let knee = (
                    (hip.0 + foot.0) / 2.0 + if rear { 3.0 } else { -1.0 },
                    (hip.1 + foot.1) / 2.0 + 0.5,
                );
                let mut p = part();
                p.limb(hip, 3.8, knee, 2.4, ramp);
                p.limb(knee, 2.3, foot, 1.8, ramp);
                p.ball((foot.0 - 1.0, foot.1 + 0.6), (2.8, 1.8), PALE);
                out.lay(&p);
            };
            // Cauda peluda, patas de longe, corpo, patas de perto, pescoço e cabeça.
            let mut p = part();
            p.trail(
                &[
                    (back.0 + 3.0, back.1 - 3.0),
                    (back.0 + 9.0, back.1 - 8.0 - r.tail),
                    (back.0 + 15.0, back.1 - 12.0 - r.tail * 1.5),
                ],
                3.0,
                2.0,
                PELT,
            );
            p.ball(
                (back.0 + 11.0, back.1 - 10.0 - r.tail * 1.2),
                (5.0, 4.0),
                PELT,
            );
            p.poly(
                &[
                    (back.0 + 12.0, back.1 - 14.0 - r.tail),
                    (back.0 + 21.0, back.1 - 16.0 - r.tail * 1.7),
                    (back.0 + 15.0, back.1 - 8.0 - r.tail),
                ],
                PALE,
                2,
            );
            out.lay(&p);
            leg(
                &mut out,
                (front.0 + 3.0, front.1 + 1.0),
                r.paws[1],
                false,
                IRON,
            );
            leg(&mut out, (back.0 + 1.0, back.1), r.paws[3], true, IRON);
            let mut p = part();
            p.limb(front, 7.4, back, 6.0, PELT);
            p.ball((back.0 + 0.5, back.1 - 0.5), (6.5, 6.5), PELT);
            // Pelos do lombo.
            for k in 0..5 {
                let x = front.0 + 1.0 + k as f32 * 4.4;
                let y = front.1 - 6.0 + (back.1 - front.1) * k as f32 / 5.0;
                p.poly(
                    &[(x - 2.5, y + 2.0), (x + 2.5, y + 2.0), (x + 4.5, y - 3.0)],
                    PELT,
                    2,
                );
            }
            p.inside();
            p.poly(
                &[
                    (front.0 - 6.0, front.1 + 4.0),
                    (back.0, back.1 + 3.5),
                    (back.0, back.1 + 9.0),
                    (front.0 - 6.0, front.1 + 10.0),
                ],
                PALE,
                1,
            );
            // Marcas vermelhas de espírito.
            p.trail(
                &[
                    (back.0 - 2.0, back.1 - 4.0),
                    (back.0 + 3.0, back.1 - 2.0),
                    (back.0 + 1.0, back.1 + 2.0),
                ],
                1.0,
                0.7,
                RED,
            );
            out.lay(&p);
            leg(
                &mut out,
                (front.0 - 1.0, front.1 + 2.0),
                r.paws[0],
                false,
                PELT,
            );
            leg(
                &mut out,
                (back.0 - 1.0, back.1 + 1.0),
                r.paws[2],
                true,
                PELT,
            );
            // Juba clara.
            let (hx, hy) = (front.0 - 6.0 + r.head.0, front.1 - 8.0 + r.head.1);
            let mut p = part();
            p.limb(
                (front.0 - 1.0, front.1 - 1.0),
                7.0,
                (hx + 2.0, hy + 2.0),
                6.0,
                PALE,
            );
            for (x, y) in [(-5.0, 5.0), (-3.0, 8.5), (0.0, 10.0)] {
                p.poly(
                    &[
                        (front.0 + x - 3.0, front.1 + y - 6.0),
                        (front.0 + x + 3.0, front.1 + y - 5.0),
                        (front.0 + x - 2.0, front.1 + y),
                    ],
                    PALE,
                    2,
                );
            }
            out.lay(&p);
            let mut p = part();
            // Orelhas, crânio e focinho.
            p.poly(
                &[
                    (hx + 0.0, hy - 4.0),
                    (hx + 6.0, hy - 3.0),
                    (hx + 6.0, hy - 12.0),
                ],
                PELT,
                1,
            );
            p.poly(
                &[
                    (hx - 4.0, hy - 4.0),
                    (hx + 2.0, hy - 5.0),
                    (hx + 1.0, hy - 13.0),
                ],
                PELT,
                2,
            );
            p.poly(
                &[
                    (hx - 2.0, hy - 5.0),
                    (hx + 1.0, hy - 6.0),
                    (hx + 0.6, hy - 10.0),
                ],
                RED,
                2,
            );
            p.ball((hx, hy), (6.8, 5.8), PELT);
            p.limb((hx - 4.0, hy + 1.2), 3.4, (hx - 10.0, hy + 2.0), 2.2, PELT);
            p.inside();
            p.poly(
                &[
                    (hx - 13.0, hy + 2.4),
                    (hx - 2.0, hy + 1.6),
                    (hx + 3.0, hy + 6.0),
                    (hx - 12.0, hy + 6.0),
                ],
                PALE,
                2,
            );
            p.line((hx - 3.0, hy - 5.0), (hx - 6.0, hy - 1.0), RED, 2);
            p.line((hx - 2.0, hy - 5.0), (hx - 5.0, hy - 1.0), RED, 3);
            out.lay(&p);
            if r.jaw > 1.0 {
                let mut p = part();
                p.limb(
                    (hx - 3.0, hy + 4.0 + r.jaw * 0.4),
                    1.8,
                    (hx - 9.0, hy + 4.0 + r.jaw),
                    1.3,
                    PALE,
                );
                out.lay(&p);
                let (x, y) = (hx as i32, hy as i32);
                out.rect(x - 9, y + 4, 6, r.jaw as i32, 0x8f1d3a);
                for dx in [-10, -8, -5] {
                    out.dot(x + dx, y + 4, 0xffffff);
                    out.dot(x + dx, y + 5, 0xffffff);
                }
            }
            let (x, y) = (hx.round() as i32, hy.round() as i32);
            out.rect(x - 13, y + 1, 2, 2, INK);
            out.rect(x - 4, y - 1, 3, 1, INK);
            out.dot(x - 4, y, if i >= 6 { 0xff5a4a } else { 0xffe066 });
            out.dot(x - 3, y, INK);
            out.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

#[derive(Clone, Copy)]
pub struct Stance {
    pub down: f32,
    pub lean: f32,
    pub feet: [Point; 2],
    /// Mão da arma, ângulo da lâmina e a outra mão.
    pub hand: Point,
    pub angle: f32,
    pub other: Point,
    pub shield: bool,
    pub wind: f32,
}

/// 4 parado, 4 andando, guarda, preparo, golpe e atordoado.
pub fn warrior_stances() -> Vec<Stance> {
    let rest = Stance {
        down: 0.0,
        lean: 0.0,
        feet: [(-4.0, 0.0), (4.0, 0.0)],
        hand: (23.0, 44.0),
        angle: 0.80 * PI,
        other: (42.0, 44.0),
        shield: false,
        wind: 0.0,
    };
    let mut all = Vec::new();
    for i in 0..4 {
        let down = [0.0, 0.0, 1.0, 1.0][i];
        all.push(Stance {
            down,
            hand: (23.0, 44.0 + down),
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let (s, c) = a.sin_cos();
        all.push(Stance {
            down: -s.abs(),
            lean: -1.0,
            feet: [
                (-4.0 * c - 1.0, s.max(0.0) * 4.0),
                (4.0 * c + 1.0, (-s).max(0.0) * 4.0),
            ],
            hand: (23.0 + c, 44.0),
            wind: a,
            ..rest
        });
    }
    all.push(Stance {
        down: 2.0,
        hand: (25.0, 40.0),
        angle: -0.62 * PI,
        other: (24.0, 42.0),
        shield: true,
        ..rest
    });
    all.push(Stance {
        down: 1.0,
        lean: 2.0,
        feet: [(-6.0, 0.0), (6.0, 0.0)],
        hand: (42.0, 29.0),
        angle: -0.30 * PI,
        other: (39.0, 32.0),
        wind: 1.0,
        ..rest
    });
    all.push(Stance {
        down: 3.0,
        lean: -4.0,
        feet: [(-10.0, 0.0), (7.0, 0.0)],
        hand: (17.0, 43.0),
        angle: 0.96 * PI,
        other: (21.0, 43.0),
        wind: 3.0,
        ..rest
    });
    all.push(Stance {
        down: 4.0,
        lean: 2.0,
        feet: [(-6.0, 0.0), (6.0, 0.0)],
        hand: (22.0, 50.0),
        angle: 0.62 * PI,
        other: (44.0, 48.0),
        ..rest
    });
    all
}

/// Esqueleto ashigaru, com chapéu de ferro, e o duelista do cemitério, com chapéu de palha.
fn undead(s: &Stance, duelist: bool) -> Sheet {
    const C: f32 = WIDE as f32 / 2.0;
    let part = || Part::new(WIDE, CELL);
    // As posições das mãos foram marcadas em um quadro de 64.
    let shift = C - 32.0;
    let s = &Stance {
        hand: (s.hand.0 + shift, s.hand.1),
        other: (s.other.0 + shift, s.other.1),
        ..*s
    };
    let up = |x: f32, y: f32| (C + x + s.lean, y + s.down);
    let ups = |points: &[Point]| -> Vec<Point> { points.iter().map(|p| up(p.0, p.1)).collect() };
    let mut out = Sheet::new(WIDE, CELL);
    let (coat, sash) = if duelist {
        (PURPLE, NIGHT)
    } else {
        (RED, IRON)
    };
    let wave = |i: f32| (s.wind + i * 1.3).sin();
    if duelist {
        // Capa rasgada e cabelo comprido ao vento.
        let mut p = part();
        p.poly_by(
            &ups(&[
                (-6.0, 32.0),
                (7.0, 32.0),
                (14.0, 42.0 + wave(0.0)),
                (20.0, 50.0 + wave(1.0)),
                (14.0, 49.0),
                (13.0, 55.0),
                (8.0, 51.0),
                (4.0, 55.0),
                (0.0, 50.0),
            ]),
            NIGHT,
            |u, _| if u > 0.7 { 1 } else { 2 },
        );
        out.lay(&p);
    }
    // Pernas de osso sob a calça rasgada.
    let hip = 45.0 + s.down * 0.6;
    for i in [1, 0] {
        let (dx, lift) = s.feet[i];
        let foot = (C + dx + s.lean * 0.3, 54.0 - lift);
        let top = (C + if i == 0 { -2.5 } else { 2.5 }, hip);
        let mid = ((top.0 + foot.0) / 2.0 - lift * 0.4, (top.1 + foot.1) / 2.0);
        let mut p = part();
        p.limb(mid, 1.6, foot, 1.5, BONE);
        p.ball(
            (foot.0 - 1.0, foot.1 + 0.8),
            (3.0, 1.7),
            if duelist { STRAW } else { BONE },
        );
        out.lay(&p);
        let mut p = part();
        p.limb(top, 3.6, (mid.0, mid.1 + 0.5), 3.4, sash);
        out.lay(&p);
    }
    let arm = |out: &mut Sheet, from: Point, hand: Point| {
        let elbow = ((from.0 + hand.0) / 2.0 + 1.0, (from.1 + hand.1) / 2.0 + 2.0);
        let mut p = part();
        p.limb(from, 1.7, elbow, 1.6, BONE);
        p.limb(elbow, 1.6, hand, 1.4, BONE);
        p.ball(hand, (2.3, 2.3), BONE);
        out.lay(&p);
        let mut p = part();
        if duelist {
            p.limb(
                from,
                3.4,
                (
                    elbow.0 * 0.8 + hand.0 * 0.2,
                    elbow.1 * 0.8 + hand.1 * 0.2 + 1.0,
                ),
                4.4,
                coat,
            );
        } else {
            p.poly_by(
                &[
                    (from.0 - 4.5, from.1 - 3.0),
                    (from.0 + 4.5, from.1 - 3.0),
                    (from.0 + 5.0, from.1 + 4.0),
                    (from.0 - 5.0, from.1 + 4.0),
                ],
                coat,
                |_, v| if (v * 3.0) as i32 % 2 == 0 { 2 } else { 1 },
            );
        }
        out.lay(&p);
    };
    arm(&mut out, up(6.0, 36.0), s.other);
    // Costelas e armadura.
    let mut p = part();
    p.lit(
        &ups(&[(-6.5, 32.0), (6.5, 32.0), (6.0, 45.0), (-6.0, 45.0)]),
        if duelist { coat } else { IRON },
    );
    p.inside();
    if duelist {
        p.poly(
            &ups(&[(-4.0, 32.0), (3.0, 32.0), (-0.5, 42.0)]),
            INK_RAMP,
            2,
        );
        for y in [35.0, 38.0] {
            p.line(up(-2.5, y), up(1.5, y), BONE, 2);
        }
        p.poly(
            &ups(&[(-7.0, 42.0), (7.0, 42.0), (7.0, 45.0), (-7.0, 45.0)]),
            GOLD,
            1,
        );
    } else {
        for y in [35.0, 38.0, 41.0, 44.0] {
            p.line(up(-7.0, y), up(7.0, y), RED, 2);
        }
    }
    out.lay(&p);
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-6.5, 44.0),
            (6.5, 44.0),
            (8.5, 49.0),
            (5.0, 48.0),
            (2.0, 51.0),
            (-1.0, 48.0),
            (-4.0, 51.0),
            (-8.5, 48.0),
        ]),
        coat,
        |u, _| if u > 0.7 { 1 } else { 2 },
    );
    out.lay(&p);
    // Arma: atrás da cabeça no preparo, na frente nos outros quadros.
    let sword = |out: &mut Sheet| {
        let (sin, cos) = s.angle.sin_cos();
        let mut p = part();
        p.limb(
            (s.hand.0 - cos * 4.5, s.hand.1 - sin * 4.5),
            1.3,
            (s.hand.0 + cos * 2.0, s.hand.1 + sin * 2.0),
            1.3,
            if duelist { PURPLE } else { LEATHER },
        );
        p.limb(
            (
                s.hand.0 + cos * 3.0 - sin * 2.6,
                s.hand.1 + sin * 3.0 + cos * 2.6,
            ),
            1.0,
            (
                s.hand.0 + cos * 3.0 + sin * 2.6,
                s.hand.1 + sin * 3.0 - cos * 2.6,
            ),
            1.0,
            GOLD,
        );
        out.lay(&p);
        blade(
            out,
            (s.hand.0 + cos * 4.0, s.hand.1 + sin * 4.0),
            s.angle,
            if duelist { 23.0 } else { 17.0 },
            1.8,
            if duelist { WISP } else { STEEL },
        );
    };
    let raised = s.hand.1 < 32.0;
    if raised {
        sword(&mut out);
    }
    // Crânio com olhos em brasa.
    let mut p = part();
    p.ball(up(-1.0, 22.0), (9.0, 8.6), BONE);
    p.poly(
        &ups(&[(-8.0, 25.0), (5.0, 25.0), (3.5, 32.0), (-6.5, 32.0)]),
        BONE,
        2,
    );
    p.inside();
    p.poly(
        &ups(&[(3.0, 18.0), (9.0, 18.0), (4.0, 33.0), (2.0, 33.0)]),
        BONE,
        1,
    );
    p.poly(
        &ups(&[(-9.0, 14.0), (9.0, 14.0), (9.0, 20.0), (-9.0, 20.0)]),
        BONE,
        1,
    );
    out.lay(&p);
    let (x, y) = up(0.0, 0.0);
    let (x, y) = (x.round() as i32, y.round() as i32);
    let glow = if duelist {
        [0x3b7be0, 0xbdf2ff]
    } else {
        [0xd93a48, 0xffc070]
    };
    for ex in [-7, 0] {
        out.rect(x + ex, y + 22, 4, 4, INK);
        out.rect(x + ex, y + 23, 3, 2, glow[0]);
        out.dot(x + ex + 1, y + 23, glow[1]);
    }
    out.rect(x - 3, y + 27, 2, 2, INK);
    for tx in [-6, -4, -2, 0, 2] {
        out.dot(x + tx, y + 30, BONE.0[0]);
        out.dot(x + tx, y + 31, BONE.0[0]);
    }
    if duelist {
        // Fogo-fátuo na nuca e chapéu de palha largo.
        let mut p = part();
        p.trail(
            &ups(&[
                (7.0, 22.0),
                (12.0, 27.0),
                (13.0 + wave(0.0), 35.0),
                (15.0 + wave(1.0), 41.0),
            ]),
            3.4,
            0.8,
            NIGHT,
        );
        out.lay(&p);
        let mut p = part();
        p.poly_by(
            &ups(&[
                (-19.0, 21.0),
                (-9.0, 13.0),
                (-1.0, 8.0),
                (8.0, 13.0),
                (18.0, 21.0),
                (0.0, 23.0),
            ]),
            STRAW,
            |u, v| match u + v * 0.3 {
                t if t < 0.38 => 3,
                t if t > 0.85 => 1,
                _ => 2,
            },
        );
        p.inside();
        for tx in [-13.0, -6.0, 0.0, 6.0, 12.0] {
            p.line(up(-1.0, 9.0), up(tx, 22.0), STRAW, 1);
        }
        p.line(up(-16.0, 20.0), up(14.0, 20.0), PURPLE, 2);
        out.lay(&p);
    } else {
        let mut p = part();
        p.poly_by(
            &ups(&[
                (-15.0, 20.0),
                (-8.0, 14.0),
                (-1.0, 10.0),
                (6.0, 14.0),
                (13.0, 20.0),
                (0.0, 21.5),
            ]),
            IRON,
            |u, v| match u + v * 0.3 {
                t if t < 0.38 => 4,
                t if t > 0.8 => 1,
                _ => 2,
            },
        );
        p.inside();
        p.disc(up(-2.0, 16.5), (2.2, 2.0), GOLD, 2);
        out.lay(&p);
    }
    if !raised {
        sword(&mut out);
    }
    arm(&mut out, up(-6.5, 36.0), s.hand);
    if s.shield && !duelist {
        let mut p = part();
        p.ball((20.0 + shift, 41.0 + s.down * 0.5), (8.0, 9.5), WOOD);
        p.inside();
        p.disc((20.0 + shift, 42.0), (3.2, 3.6), GOLD, 2);
        p.disc((20.0 + shift, 42.0), (1.6, 1.8), RED, 2);
        out.lay(&p);
    }
    out.outlined(INK)
}

const INK_RAMP: Ramp = Ramp([INK, INK, INK, 0x3a2c50, 0x6b5b86]);

pub fn skeleton() -> Sheet {
    let frames: Vec<Sheet> = warrior_stances().iter().map(|s| undead(s, false)).collect();
    Sheet::grid(&frames, frames.len())
}

pub fn duelist() -> Sheet {
    let frames: Vec<Sheet> = warrior_stances().iter().map(|s| undead(s, true)).collect();
    Sheet::grid(&frames, frames.len())
}

pub(crate) const BIG: usize = 192;

#[derive(Clone, Copy)]
pub(crate) struct Lord {
    pub down: f32,
    pub lean: f32,
    pub feet: [Point; 2],
    pub hands: [Point; 2],
    pub angle: f32,
    pub wind: f32,
    pub mouth: bool,
    pub dazed: bool,
    pub shows: Shows,
}

/// O que entra no desenho de Bragar. Na queda, o corpo queima e a espada fica.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Shows {
    All,
    Body,
    Sword,
}

/// Mestre Bragar: general de armadura vermelha, elmo de lua dourada e a espada Juramento.
/// Colunas: 4 parado, 4 andando, preparo, 2 de golpe, guarda, atordoado, investida e tremor.
pub fn bragar() -> Sheet {
    let rest = Lord {
        down: 0.0,
        lean: 0.0,
        feet: [(-13.0, 0.0), (13.0, 0.0)],
        hands: [(48.0, 104.0), (112.0, 104.0)],
        angle: 0.68 * PI,
        wind: 0.0,
        mouth: false,
        dazed: false,
        shows: Shows::All,
    };
    let mut poses = Vec::new();
    for i in 0..4 {
        let down = [0.0, 1.0, 2.0, 1.0][i];
        poses.push(Lord {
            down,
            hands: [(48.0, 104.0 + down), (112.0, 104.0 + down)],
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let (s, c) = a.sin_cos();
        poses.push(Lord {
            down: -s.abs() * 2.0,
            lean: -2.0 + s * 1.5,
            feet: [
                (-13.0 - c * 5.0, s.max(0.0) * 8.0),
                (13.0 + c * 5.0, (-s).max(0.0) * 8.0),
            ],
            hands: [(47.0, 104.0 + c * 2.0), (112.0, 104.0 - c * 3.0)],
            wind: a,
            ..rest
        });
    }
    // Preparo: espada erguida atrás do ombro.
    poses.push(Lord {
        down: 3.0,
        lean: 5.0,
        feet: [(-17.0, 0.0), (17.0, 0.0)],
        hands: [(106.0, 62.0), (98.0, 70.0)],
        angle: -0.28 * PI,
        mouth: true,
        wind: 1.0,
        ..rest
    });
    for (angle, hand, lean) in [
        (0.98 * PI, (46.0, 92.0), -8.0),
        (0.80 * PI, (44.0, 104.0), -9.0),
    ] {
        poses.push(Lord {
            down: 7.0,
            lean,
            feet: [(-24.0, 0.0), (17.0, 0.0)],
            hands: [hand, (hand.0 + 11.0, hand.1 - 1.0)],
            angle,
            mouth: true,
            wind: 3.0,
            ..rest
        });
    }
    // Guarda: lâmina atravessada na frente do corpo.
    poses.push(Lord {
        down: 5.0,
        feet: [(-16.0, 0.0), (16.0, 0.0)],
        hands: [(98.0, 104.0), (58.0, 84.0)],
        angle: -0.84 * PI,
        ..rest
    });
    poses.push(Lord {
        down: 13.0,
        lean: 3.0,
        feet: [(-17.0, 0.0), (17.0, 0.0)],
        hands: [(50.0, 118.0), (114.0, 116.0)],
        angle: 0.80 * PI,
        dazed: true,
        ..rest
    });
    // Investida, com a ponta para a frente, e o salto do tremor.
    poses.push(Lord {
        down: 9.0,
        lean: -13.0,
        feet: [(-22.0, 2.0), (24.0, 0.0)],
        hands: [(50.0, 100.0), (64.0, 98.0)],
        angle: 1.0 * PI,
        mouth: true,
        wind: 4.0,
        ..rest
    });
    poses.push(Lord {
        down: 14.0,
        lean: -3.0,
        feet: [(-20.0, 0.0), (20.0, 0.0)],
        hands: [(60.0, 108.0), (68.0, 104.0)],
        angle: 0.55 * PI,
        mouth: true,
        wind: 2.0,
        ..rest
    });
    let frames: Vec<Sheet> = poses.iter().map(lord).collect();
    Sheet::grid(&frames, 5)
}

pub(crate) fn lord(s: &Lord) -> Sheet {
    const C: f32 = BIG as f32 / 2.0;
    const FLOOR: f32 = 146.0;
    let part = || Part::new(BIG, BIG);
    // As posições das mãos foram marcadas em um quadro de 160.
    let shift = C - 80.0;
    let s = &Lord {
        hands: s.hands.map(|(x, y)| (x + shift, y)),
        ..*s
    };
    let up = |x: f32, y: f32| (C + x + s.lean, y + s.down);
    let ups = |points: &[Point]| -> Vec<Point> { points.iter().map(|p| up(p.0, p.1)).collect() };
    let wave = |i: f32| (s.wind + i * 1.3).sin();
    let mut out = Sheet::new(BIG, BIG);

    // Capa de general.
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-24.0, 66.0),
            (26.0, 66.0),
            (36.0, 96.0 + wave(0.0) * 2.0),
            (44.0, 124.0 + wave(1.0) * 3.0),
            (32.0, 120.0),
            (26.0, 132.0),
            (10.0, 126.0),
            (-8.0, 132.0),
            (-22.0, 124.0),
            (-34.0, 128.0 + wave(2.0) * 2.0),
        ]),
        NIGHT,
        |u, v| {
            if u > 0.78 || v > 0.9 {
                1
            } else if u < 0.2 {
                3
            } else {
                2
            }
        },
    );
    p.inside();
    for x in [-14.0, 6.0, 24.0] {
        p.line(up(x, 70.0), up(x * 1.4, 130.0), NIGHT, 1);
    }
    out.lay(&p);

    // Pernas com caneleiras.
    let hip = 108.0 + s.down * 0.6;
    for i in [1, 0] {
        let (dx, lift) = s.feet[i];
        let foot = (C + dx, FLOOR - 4.0 - lift);
        let top = (C + if i == 0 { -9.0 } else { 9.0 } + s.lean * 0.5, hip);
        let knee = (
            (top.0 + foot.0) / 2.0 + if i == 0 { -2.0 } else { 2.0 },
            (top.1 + foot.1) / 2.0 - lift * 0.3,
        );
        let mut p = part();
        p.limb(top, 10.0, knee, 9.0, NAVY);
        out.lay(&p);
        let mut p = part();
        p.limb(knee, 7.0, (foot.0, foot.1 - 3.0), 6.0, IRON);
        p.inside();
        for k in [-3.0, 0.0, 3.0] {
            p.line(
                (knee.0 + k, knee.1 + 2.0),
                (foot.0 + k, foot.1 - 4.0),
                IRON,
                1,
            );
        }
        p.line(
            (knee.0 - 8.0, knee.1 + 4.0),
            (knee.0 + 8.0, knee.1 + 4.0),
            GOLD,
            2,
        );
        out.lay(&p);
        let mut p = part();
        p.ball((foot.0 - 2.0, foot.1), (9.0, 4.5), LEATHER);
        out.lay(&p);
        let mut p = part();
        p.ball(knee, (6.0, 5.0), RED);
        p.inside();
        p.disc(knee, (2.0, 2.0), GOLD, 3);
        out.lay(&p);
    }

    // Placas de armadura amarradas, que balançam na saia.
    let plate = |out: &mut Sheet, points: &[Point], rows: i32| {
        let mut p = part();
        p.poly_by(points, RED, |u, v| {
            let row = (v * rows as f32 * 3.0) as i32;
            match (row % 3, u) {
                (2, _) => 0,
                (0, u) if u < 0.7 => 3,
                (_, u) if u > 0.8 => 1,
                _ => 2,
            }
        });
        let (x0, x1) = (points[0].0, points[1].0);
        p.inside();
        let n = ((x1 - x0) / 5.0) as i32;
        for k in 1..n {
            let t = k as f32 / n as f32;
            let a = (x0 + (x1 - x0) * t, points[0].1);
            let last = points.len() - 1;
            let b = (
                points[last].0 + (points[2].0 - points[last].0) * t,
                points[2].1,
            );
            for r in 0..rows * 2 {
                let q = (r as f32 + 0.5) / (rows as f32 * 2.0);
                p.px(
                    (a.0 + (b.0 - a.0) * q) as i32,
                    (a.1 + (b.1 - a.1) * q) as i32,
                    GOLD,
                    2,
                );
            }
        }
        out.lay(&p);
    };
    for (x, w) in [(18.0, 12.0), (-18.0, 12.0)] {
        plate(
            &mut out,
            &ups(&[
                (x - w * 0.7, 100.0),
                (x + w * 0.7, 100.0),
                (x * 1.25 + w * 0.9, 121.0),
                (x * 1.25 - w * 0.9, 121.0),
            ]),
            4,
        );
    }
    plate(
        &mut out,
        &ups(&[(-9.0, 100.0), (9.0, 100.0), (11.0, 123.0), (-11.0, 123.0)]),
        4,
    );

    // Braço de longe.
    let arm = |out: &mut Sheet, from: Point, hand: Point| {
        let side = (from.0 - C - s.lean).signum();
        let elbow = (
            (from.0 + hand.0) / 2.0 + side * 4.0,
            (from.1 + hand.1) / 2.0 + 4.0,
        );
        let mut p = part();
        p.limb(from, 9.0, elbow, 8.0, NAVY);
        out.lay(&p);
        let mut p = part();
        p.limb(elbow, 7.6, hand, 6.0, IRON);
        p.inside();
        p.line((elbow.0 - 6.0, elbow.1), (hand.0 - 4.0, hand.1), IRON, 3);
        out.lay(&p);
        let mut p = part();
        p.ball(hand, (6.4, 6.0), TAN);
        p.inside();
        for k in [-3.0, 0.0, 3.0] {
            p.line((hand.0 + k, hand.1), (hand.0 + k, hand.1 + 5.0), TAN, 1);
        }
        out.lay(&p);
        // Ombreira em placas.
        let (x, y) = from;
        plate(
            out,
            &[
                (x - 13.0, y - 9.0),
                (x + 13.0, y - 9.0),
                (x + 15.0 + side * 3.0, y + 15.0),
                (x - 15.0 + side * 3.0, y + 15.0),
            ],
            4,
        );
    };
    let sword = |out: &mut Sheet| {
        let (sin, cos) = s.angle.sin_cos();
        let (hx, hy) = s.hands[0];
        let mut p = part();
        p.limb(
            (hx - cos * 16.0, hy - sin * 16.0),
            2.8,
            (hx + cos * 5.0, hy + sin * 5.0),
            2.8,
            LEATHER,
        );
        p.ball((hx - cos * 17.0, hy - sin * 17.0), (4.0, 4.0), GOLD);
        out.lay(&p);
        blade(
            out,
            (hx + cos * 8.0, hy + sin * 8.0),
            s.angle,
            56.0,
            6.4,
            AUTUMN,
        );
        // Sulco de aço no meio da lâmina de brasa.
        let mut p = part();
        p.limb(
            (hx + cos * 12.0, hy + sin * 12.0),
            2.0,
            (hx + cos * 52.0, hy + sin * 52.0),
            1.2,
            STEEL,
        );
        out.lay_soft(&p);
        let mut p = part();
        p.limb(
            (hx + cos * 7.0 - sin * 9.0, hy + sin * 7.0 + cos * 9.0),
            2.6,
            (hx + cos * 7.0 + sin * 9.0, hy + sin * 7.0 - cos * 9.0),
            2.6,
            GOLD,
        );
        out.lay(&p);
    };
    if s.shows == Shows::Sword {
        let mut alone = Sheet::new(BIG, BIG);
        sword(&mut alone);
        return alone.outlined(INK);
    }
    let sword = |out: &mut Sheet| {
        if s.shows == Shows::All {
            sword(out);
        }
    };
    let raised = s.hands[0].1 < 80.0;
    if raised {
        sword(&mut out);
    }
    arm(&mut out, up(26.0, 76.0), s.hands[1]);

    // Peito.
    let mut p = part();
    p.ball(up(0.0, 84.0), (25.0, 21.0), RED);
    p.inside();
    for y in [74.0, 80.0, 86.0, 92.0, 98.0] {
        p.line(up(-26.0, y), up(26.0, y), RED, 0);
        p.line(up(-26.0, y + 1.0), up(10.0, y + 1.0), RED, 3);
    }
    for x in [-18.0, -10.0, 10.0, 18.0] {
        for y in [76.0, 82.0, 88.0, 94.0] {
            let (px, py) = up(x, y);
            p.line((px, py), (px, py + 2.0), GOLD, 2);
        }
    }
    out.lay(&p);
    // Corda sagrada na cintura.
    let mut p = part();
    p.limb(up(-21.0, 101.0), 4.0, up(21.0, 101.0), 4.0, CLOTH);
    p.inside();
    for x in (-24..24).step_by(5) {
        p.line(up(x as f32, 97.0), up(x as f32 + 3.0, 105.0), CLOTH, 1);
    }
    out.lay(&p);
    let mut p = part();
    p.ball(up(0.0, 101.0), (6.0, 6.0), GOLD);
    p.inside();
    p.disc(up(1.5, 100.0), (3.4, 3.4), RED, 2);
    out.lay(&p);

    // Cabeça: rosto, barba ruiva em pontas e elmo.
    let mut p = part();
    p.ball(up(0.0, 53.0), (15.0, 14.0), TAN);
    p.inside();
    p.poly(
        &ups(&[(-15.0, 40.0), (15.0, 40.0), (15.0, 48.0), (-15.0, 48.0)]),
        TAN,
        1,
    );
    p.poly(
        &ups(&[(8.0, 40.0), (15.0, 40.0), (15.0, 66.0), (6.0, 66.0)]),
        TAN,
        1,
    );
    out.lay(&p);
    let mut p = part();
    p.poly(
        &ups(&[
            (-15.0, 54.0),
            (-9.0, 59.0),
            (0.0, 58.0),
            (9.0, 59.0),
            (15.0, 54.0),
            (14.0, 66.0),
            (17.0 + wave(0.0), 74.0),
            (9.0, 72.0),
            (8.0 + wave(1.0), 82.0),
            (2.0, 75.0),
            (0.0, 88.0 + wave(0.5)),
            (-3.0, 75.0),
            (-9.0 + wave(1.0), 82.0),
            (-9.0, 72.0),
            (-17.0 + wave(0.0), 74.0),
            (-14.0, 66.0),
        ]),
        AUTUMN,
        2,
    );
    p.inside();
    for (x, y) in [(-10.0, 70.0), (-5.0, 80.0), (1.0, 84.0)] {
        p.line(up(x * 0.6, 60.0), up(x, y), AUTUMN, 3);
        p.line(up(x * 0.6 + 7.0, 60.0), up(x + 9.0, y - 3.0), AUTUMN, 1);
    }
    out.lay(&p);
    let (x, y) = up(0.0, 0.0);
    let (x, y) = (x.round() as i32, y.round() as i32);
    if s.mouth {
        out.rect(x - 5, y + 62, 10, 5, 0x5a1026);
        out.rect(x - 4, y + 62, 8, 1, 0xffffff);
        out.rect(x - 3, y + 66, 6, 1, 0xff8a8a);
    } else {
        out.rect(x - 4, y + 62, 8, 1, 0x5a1026);
    }
    out.rect(x - 1, y + 54, 3, 3, TAN.0[1]);
    for side in [-1, 1] {
        let at = |i: i32| if side < 0 { x - 10 + i } else { x + 9 - i };
        if s.dazed {
            for (i, dy) in [
                (0, 0),
                (1, 1),
                (2, 2),
                (3, 3),
                (0, 3),
                (1, 2),
                (2, 1),
                (3, 0),
            ] {
                out.dot(at(i + 1), y + 50 + dy, INK);
            }
            continue;
        }
        // Sobrancelhas de fogo e olhos dourados.
        for i in 0..8 {
            let dy = i / 3;
            out.dot(at(i), y + 47 + dy, AUTUMN.0[1]);
            out.dot(at(i), y + 48 + dy, AUTUMN.0[2]);
            out.dot(at(i), y + 49 + dy, INK);
        }
        for i in 2..6 {
            out.dot(at(i), y + 51, 0xfff3c0);
            out.dot(at(i), y + 52, 0xfff3c0);
        }
        out.rect(at(4).min(at(5)), y + 51, 2, 2, 0xd9482e);
        out.dot(at(4), y + 51, INK);
    }
    // Abas laterais, casco e lua dourada.
    for side in [-1.0, 1.0] {
        let mut p = part();
        p.poly_by(
            &ups(&[
                (side * 11.0, 40.0),
                (side * 19.0, 40.0),
                (side * 28.0, 58.0),
                (side * 17.0, 60.0),
            ]),
            RED,
            |_, v| if (v * 9.0) as i32 % 3 == 2 { 0 } else { 2 },
        );
        out.lay(&p);
    }
    let mut p = part();
    p.ball(up(0.0, 33.0), (18.0, 13.0), IRON);
    p.poly(
        &ups(&[
            (-20.0, 36.0),
            (20.0, 36.0),
            (17.0, 43.0),
            (0.0, 40.0),
            (-17.0, 43.0),
        ]),
        IRON,
        2,
    );
    p.inside();
    p.poly(
        &ups(&[
            (-20.0, 43.0),
            (0.0, 40.5),
            (20.0, 43.0),
            (20.0, 50.0),
            (-20.0, 50.0),
        ]),
        IRON,
        0,
    );
    p.inside();
    for x in [-10.0, 0.0, 10.0] {
        p.line(up(x * 0.3, 22.0), up(x, 40.0), IRON, 1);
        p.line(up(x * 0.3 - 1.0, 22.0), up(x - 1.0, 40.0), IRON, 3);
    }
    p.line(up(-19.0, 38.0), up(18.0, 38.0), GOLD, 2);
    p.line(up(-19.0, 39.0), up(18.0, 39.0), GOLD, 1);
    out.lay(&p);
    let mut p = part();
    for side in [-1.0, 1.0] {
        p.poly(
            &ups(&[
                (side * 2.0, 36.0),
                (side * 13.0, 30.0),
                (side * 24.0, 8.0),
                (side * 19.0, 26.0),
                (side * 9.0, 38.0),
                (0.0, 41.0),
            ]),
            GOLD,
            2,
        );
        p.poly(
            &ups(&[(side * 13.0, 30.0), (side * 24.0, 8.0), (side * 17.0, 24.0)]),
            GOLD,
            if side < 0.0 { 4 } else { 3 },
        );
    }
    out.lay(&p);
    let mut p = part();
    p.ball(up(0.0, 34.0), (5.0, 5.0), RED);
    out.lay(&p);

    if !raised {
        sword(&mut out);
    }
    arm(&mut out, up(-26.0, 76.0), s.hands[0]);
    out.outlined(INK)
}

/// Uma espada por linha, na ordem dos dados do jogo, apontando para a direita. A mão fica em
/// (16, 16) em quadros de 80×32.
pub fn swords() -> Sheet {
    let mut frames = vec![
        katana(38.0, RED, STEEL, GOLD),
        great(LEATHER, STEEL, IRON, GOLD),
        rapier(GOLD, RED, STEEL),
        katana(48.0, NAVY, WISP, STEEL),
        rapier(PINK, LEAF, CLOTH),
        great(RED, AUTUMN, STEEL, GOLD),
        katana(
            41.0,
            NAVY,
            Ramp([0x4a0a1e, 0x8c1434, 0xcc2a4a, 0xff8d9c, 0xfff0ee]),
            GOLD,
        ),
        crate::serpent::sword(),
        // Forja: aço que ainda está quente.
        katana(45.0, IRON, HOT, STEEL),
        rapier(IRON, LEATHER, HOT),
        lance(LEATHER, STEEL, HOT, Head::Gate),
        // Sangue: lâminas de jardim.
        hooked(NAVY, GARNET, GOLD),
        rapier(GARNET, NAVY, PINK),
        lance(NAVY, GARNET, GOLD, Head::Crescent),
        // Veneno: osso, escama e roxo.
        forked(MOSS, VIOLET, BRASS),
        jaw(MOSS, FANG, VIOLET),
        lance(VIOLET, FANG, MOSS, Head::Tail),
    ];
    frames.extend(crate::arms::all());
    Sheet::grid(&frames, 1)
}

const HOT: Ramp = Ramp([0x5a1a14, 0xb03a1c, 0xf0782a, 0xffc257, 0xfff3c4]);
const GARNET: Ramp = Ramp([0x4a0a1e, 0x8c1434, 0xcc2a4a, 0xff8d9c, 0xfff0ee]);
const MOSS: Ramp = Ramp([0x17402f, 0x2c7040, 0x5cb04a, 0xa6e868, 0xe6ffc0]);
const VIOLET: Ramp = Ramp([0x2a1450, 0x55309a, 0x8a5cd6, 0xbfa0f6, 0xf0e6ff]);
const FANG: Ramp = Ramp([0x6a5a48, 0xa8977a, 0xdccfae, 0xf4ecd2, 0xffffff]);
const BRASS: Ramp = Ramp([0x5a3a14, 0x9a6a20, 0xd8a03a, 0xf6d272, 0xfff6c8]);

/// A ponta de cada lança.
enum Head {
    /// Folha larga com travessa, como a de um portão.
    Gate,
    /// Lua deitada, afiada por dentro.
    Crescent,
    /// Um ferrão curvo com farpas.
    Tail,
}

/// A haste passa dos dois lados da mão, então ela alcança mais do que qualquer espada.
fn lance(shaft: Ramp, blade: Ramp, trim: Ramp, head: Head) -> Sheet {
    let (mut out, mut p) = long();
    p.limb((2.0, 16.0), 1.5, (57.0, 16.0), 1.5, shaft);
    p.inside();
    for x in [10, 13, 16, 19, 22] {
        p.line((x as f32, 14.5), (x as f32 + 1.5, 17.5), trim, 3);
    }
    out.lay(&p);
    let (_, mut p) = long();
    match head {
        Head::Gate => {
            let leaf = [
                (54.0, 14.0),
                (60.0, 9.5),
                (77.0, 16.0),
                (60.0, 22.5),
                (54.0, 18.0),
            ];
            p.poly(&leaf, blade, 2);
            p.inside();
            p.line((56.0, 16.0), (74.0, 16.0), trim, 3);
            p.line((60.0, 10.5), (75.0, 15.5), blade, 4);
        }
        Head::Crescent => {
            let moon = [
                (56.0, 14.0),
                (57.0, 6.0),
                (64.0, 3.5),
                (62.0, 9.0),
                (64.0, 13.0),
                (77.0, 16.0),
                (64.0, 19.0),
                (62.0, 23.0),
                (64.0, 28.5),
                (57.0, 26.0),
                (56.0, 18.0),
            ];
            p.poly(&moon, blade, 2);
            p.inside();
            p.line((60.0, 16.0), (75.0, 16.0), blade, 4);
            p.line((58.5, 7.0), (59.0, 13.0), blade, 4);
        }
        Head::Tail => {
            let sting = [
                (54.0, 13.5),
                (62.0, 11.0),
                (60.0, 6.5),
                (68.0, 10.5),
                (77.0, 19.0),
                (66.0, 18.5),
                (60.0, 23.5),
                (61.0, 18.5),
                (54.0, 18.5),
            ];
            p.poly(&sting, blade, 2);
            p.inside();
            p.line((56.0, 14.5), (74.0, 17.5), blade, 4);
            p.dots(&[(58, 16), (61, 16), (64, 16)], trim, 3);
        }
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.limb((54.0, 12.5), 1.6, (54.0, 19.5), 1.6, trim);
    p.ball((3.0, 16.0), (2.0, 2.0), trim);
    out.lay(&p);
    out.outlined(INK)
}

/// O cabo e a guarda dos montantes de forma própria.
fn grip(out: &mut Sheet, wrap: Ramp, guard: Ramp) {
    let (_, mut p) = long();
    p.limb((6.0, 16.0), 2.2, (22.0, 16.0), 2.2, wrap);
    p.inside();
    for x in [8, 11, 14, 17] {
        p.line((x as f32, 14.0), (x as f32 + 2.0, 18.0), wrap, 1);
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.ball((5.0, 16.0), (3.0, 3.0), guard);
    p.limb((22.0, 9.0), 2.0, (22.0, 23.0), 2.0, guard);
    out.lay(&p);
}

/// Podadeira: um gancho de poda do tamanho de uma pessoa.
fn hooked(wrap: Ramp, blade: Ramp, guard: Ramp) -> Sheet {
    let (mut out, mut p) = long();
    let shape = [
        (23.0, 11.0),
        (54.0, 10.0),
        (66.0, 5.0),
        (77.0, 7.0),
        (76.0, 17.0),
        (71.0, 25.5),
        (69.0, 17.0),
        (62.0, 20.0),
        (23.0, 21.0),
    ];
    p.poly(&shape, blade, 2);
    p.inside();
    p.line((24.0, 12.0), (55.0, 11.0), blade, 1);
    p.line((55.0, 11.0), (67.0, 6.5), blade, 1);
    p.line((24.0, 19.5), (61.0, 18.8), blade, 4);
    p.line((61.0, 18.8), (69.0, 15.5), blade, 4);
    p.line((70.5, 17.0), (71.5, 23.0), blade, 4);
    for x in [31, 40, 49] {
        p.dots(&[(x, 15), (x + 1, 14), (x + 2, 15), (x + 1, 16)], guard, 3);
    }
    out.lay(&p);
    grip(&mut out, wrap, guard);
    out.outlined(INK)
}

/// Mandíbula: um osso com os dentes ainda no lugar.
fn jaw(wrap: Ramp, bone: Ramp, guard: Ramp) -> Sheet {
    let (mut out, mut p) = long();
    for x in [30.0, 38.0, 46.0, 54.0, 62.0] {
        p.poly(
            &[(x - 3.5, 16.0), (x + 3.5, 16.0), (x + 1.5, 26.0)],
            bone,
            3,
        );
    }
    out.lay(&p);
    let (_, mut p) = long();
    let shape = [
        (23.0, 11.5),
        (40.0, 8.5),
        (62.0, 8.0),
        (77.0, 13.5),
        (68.0, 18.0),
        (23.0, 19.0),
    ];
    p.poly(&shape, bone, 2);
    p.inside();
    p.line((25.0, 12.0), (42.0, 9.5), bone, 4);
    p.line((42.0, 9.5), (62.0, 9.0), bone, 4);
    p.line((26.0, 16.5), (66.0, 15.5), guard, 2);
    out.lay(&p);
    grip(&mut out, wrap, guard);
    out.outlined(INK)
}

/// Língua Bífida: uma katana que se abre em duas pontas.
fn forked(wrap: Ramp, steel: Ramp, guard: Ramp) -> Sheet {
    let mut out = bare_katana(38.0, wrap, steel, guard);
    let (_, mut p) = long();
    p.limb((56.0, 13.5), 2.0, (76.0, 7.5), 0.5, steel);
    p.limb((56.0, 13.5), 2.0, (77.0, 17.0), 0.5, steel);
    p.inside();
    p.line((57.0, 13.0), (74.0, 8.0), steel, 4);
    p.line((57.0, 14.5), (75.0, 17.0), steel, 4);
    out.lay(&p);
    out.outlined(INK)
}

fn long() -> (Sheet, Part) {
    (Sheet::new(80, 32), Part::new(80, 32))
}

fn katana(len: f32, wrap: Ramp, steel: Ramp, guard: Ramp) -> Sheet {
    bare_katana(len, wrap, steel, guard).outlined(INK)
}

fn bare_katana(len: f32, wrap: Ramp, steel: Ramp, guard: Ramp) -> Sheet {
    let (mut out, mut p) = long();
    // Lâmina curva, com o fio claro embaixo.
    let curve = |t: f32| 16.0 - 3.0 * t * t;
    let steps = 12;
    let mut points: Vec<Point> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            (22.0 + len * t, curve(t) - 2.0 * (1.0 - t * 0.35))
        })
        .collect();
    points.extend((0..=steps).rev().map(|i| {
        let t = i as f32 / steps as f32;
        (22.0 + (len - 3.0) * t, curve(t) + 2.0)
    }));
    p.poly(&points, steel, 2);
    p.inside();
    for i in 0..=(len as i32) {
        let t = i as f32 / len;
        let (x, y) = (22 + i, curve(t));
        p.px(x, (y - 1.6) as i32, steel, 1);
        p.px(
            x,
            (y + 0.6 + if i % 6 < 3 { 0.0 } else { 0.6 }) as i32,
            steel,
            3,
        );
        p.px(x, (y + 1.6) as i32, steel, 4);
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.limb((7.0, 17.0), 1.9, (21.0, 16.0), 1.9, wrap);
    p.inside();
    for x in [9, 13, 17] {
        p.dots(&[(x, 16), (x + 1, 15), (x + 1, 17)], CLOTH, 2);
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.disc((21.5, 16.0), (1.8, 4.6), guard, 2);
    p.disc((21.0, 15.0), (1.0, 2.6), guard, 3);
    out.lay(&p);
    out
}

fn great(wrap: Ramp, face: Ramp, groove: Ramp, guard: Ramp) -> Sheet {
    let (mut out, mut p) = long();
    p.poly(
        &[
            (23.0, 10.5),
            (66.0, 10.5),
            (75.0, 15.0),
            (68.0, 21.5),
            (23.0, 21.5),
        ],
        face,
        2,
    );
    p.inside();
    p.poly(
        &[
            (23.0, 10.0),
            (67.0, 10.0),
            (75.0, 14.0),
            (75.0, 13.0),
            (23.0, 13.0),
        ],
        face,
        4,
    );
    p.poly(
        &[(23.0, 19.0), (70.0, 19.0), (68.0, 22.0), (23.0, 22.0)],
        face,
        1,
    );
    p.poly(
        &[
            (25.0, 14.5),
            (60.0, 14.5),
            (63.0, 16.0),
            (60.0, 17.5),
            (25.0, 17.5),
        ],
        groove,
        2,
    );
    for x in [30, 38, 46, 54] {
        p.dots(&[(x, 15), (x + 1, 16), (x + 2, 15)], groove, 3);
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.limb((6.0, 16.0), 2.2, (22.0, 16.0), 2.2, wrap);
    p.inside();
    for x in [8, 11, 14, 17] {
        p.line((x as f32, 14.0), (x as f32 + 2.0, 18.0), wrap, 1);
    }
    out.lay(&p);
    let (_, mut p) = long();
    p.ball((5.0, 16.0), (3.0, 3.0), guard);
    p.limb((22.0, 7.0), 2.0, (22.0, 25.0), 2.0, guard);
    out.lay(&p);
    out.outlined(INK)
}

fn rapier(guard: Ramp, wrap: Ramp, steel: Ramp) -> Sheet {
    let (mut out, mut p) = long();
    p.poly(
        &[
            (22.0, 14.4),
            (58.0, 15.0),
            (68.0, 16.2),
            (58.0, 17.4),
            (22.0, 17.6),
        ],
        steel,
        2,
    );
    p.inside();
    p.line((22.0, 15.0), (66.0, 16.0), steel, 4);
    out.lay(&p);
    let (_, mut p) = long();
    p.limb((8.0, 16.0), 1.7, (20.0, 16.0), 1.7, wrap);
    out.lay(&p);
    let (_, mut p) = long();
    // Guarda em cesto, com um arco sobre a mão.
    p.ball((21.0, 16.0), (4.0, 6.4), guard);
    p.trail(&[(20.0, 21.0), (13.0, 22.0), (8.0, 18.0)], 1.1, 1.1, guard);
    p.ball((7.0, 16.0), (2.4, 2.4), guard);
    out.lay(&p);
    out.outlined(INK)
}
