//! Os castelos de Bragar e de Akane: soldados, guardas, muros, pisos, lava e fachadas.

use std::f32::consts::{PI, TAU};

use crate::foes::{Stance, warrior_stances};
use crate::ink::{INK, Part, Point, Ramp, Sheet, blade, chance, noise, paint::*, smooth};
use crate::land::{WEAVE, liquid, weave};

const SOOT: Ramp = Ramp([0x140d1c, 0x2a2030, 0x443642, 0x6a5258, 0x9c7c74]);
const VIPER: Ramp = Ramp([0x1a0d35, 0x35205f, 0x553690, 0x8459c4, 0xbf95f0]);
const TOXIC: Ramp = Ramp([0x0f3a2c, 0x1f7a3f, 0x4fc24a, 0x9cf05a, 0xe8ffb0]);
const WINE: Ramp = Ramp([0x2a0a2e, 0x5a1846, 0x8c2a5a, 0xc85078, 0xffa8b4]);
const ROBE: Ramp = Ramp([0x130c26, 0x2a1a42, 0x46295f, 0x6d4488, 0xa57cc0]);
const GHOST: Ramp = Ramp([0x6b4a66, 0xd8b4c2, 0xf8e6e4, 0xfff7f2, 0xffffff]);

/// O quadro dos soldados. O pé fica em 88, no meio.
const W: usize = 128;
const H: usize = 112;
const FOOT: f32 = 88.0;

#[derive(Clone, Copy, PartialEq)]
enum Head {
    /// Capacete com chifres.
    Horned,
    /// Máscara de ferro com a boca em brasa.
    Furnace,
    /// Cabeça de serpente com crista.
    Crested,
    /// Rosto pálido com cabelo preso e agulhas.
    Bun,
    /// Capuz alto com um halo de sangue.
    Halo,
    /// Chapéu largo de cogumelo.
    Cap,
    /// Coroa de espinhos com rosas.
    Thorned,
}

#[derive(Clone, Copy, PartialEq)]
enum Arm {
    Spear(Ramp),
    Hammer,
    Cane,
    Flask,
    Shears,
}

struct Kit {
    /// O tamanho em relação a um esqueleto.
    big: f32,
    coat: Ramp,
    plate: Ramp,
    sash: Ramp,
    skin: Ramp,
    head: Head,
    arm: Arm,
    robe: bool,
    tower: bool,
    eyes: [u32; 2],
}

fn soldiers(kit: &Kit) -> Sheet {
    let frames: Vec<Sheet> = warrior_stances().iter().map(|s| soldier(s, kit)).collect();
    Sheet::grid(&frames, frames.len())
}

/// Um soldado em uma pose. As medidas são as do esqueleto, em um quadro de 64, e crescem com `big`.
fn soldier(s: &Stance, kit: &Kit) -> Sheet {
    let k = kit.big;
    let part = || Part::new(W, H);
    let at = |x: f32, y: f32| (64.0 + (x - 32.0) * k, FOOT + (y - 54.0) * k);
    let up = |x: f32, y: f32| at(32.0 + x + s.lean, y + s.down);
    let ups = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| up(p.0, p.1)).collect() };
    let wave = |i: f32| (s.wind + i * 1.3).sin();
    let hands = [at(s.hand.0, s.hand.1), at(s.other.0, s.other.1)];
    let mut out = Sheet::new(W, H);

    if kit.robe {
        let mut p = part();
        p.lit(
            &ups(&[
                (-6.5, 34.0),
                (6.5, 34.0),
                (10.0, 45.0),
                (13.0 + wave(0.0), 54.0 - s.down),
                (5.0, 55.5 - s.down),
                (-1.0, 54.0 - s.down),
                (-7.0, 55.5 - s.down),
                (-13.0 + wave(1.0), 54.0 - s.down),
                (-9.0, 45.0),
            ]),
            kit.coat,
        );
        p.inside();
        p.poly(
            &ups(&[(-16.0, 51.5), (16.0, 51.0), (16.0, 58.0), (-16.0, 58.0)]),
            kit.sash,
            1,
        );
        for x in [-6.0, 0.0, 6.0] {
            p.line(up(x, 44.0), up(x * 1.5, 54.0), kit.coat, 1);
        }
        out.lay(&p);
    } else {
        let hip = 45.0 + s.down * 0.6;
        for i in [1, 0] {
            let (dx, lift) = s.feet[i];
            let foot = (32.0 + dx + s.lean * 0.3, 53.0 - lift);
            let top = (32.0 + if i == 0 { -3.0 } else { 3.0 }, hip);
            let mid = ((top.0 + foot.0) / 2.0 - lift * 0.4, (top.1 + foot.1) / 2.0);
            let mut p = part();
            p.limb(
                at(top.0, top.1),
                3.8 * k,
                at(mid.0, mid.1),
                3.2 * k,
                kit.sash,
            );
            p.limb(
                at(mid.0, mid.1),
                2.8 * k,
                at(foot.0, foot.1),
                2.6 * k,
                kit.plate,
            );
            p.ball(
                at(foot.0 - 1.5, foot.1 + 0.6),
                (4.0 * k, 2.0 * k),
                kit.plate,
            );
            out.lay(&p);
        }
    }

    let sleeve = |out: &mut Sheet, from: Point, hand: Point| {
        let mid = (
            (from.0 + hand.0) / 2.0 + k,
            (from.1 + hand.1) / 2.0 + 2.0 * k,
        );
        let bare = kit.head == Head::Furnace;
        let mut p = part();
        p.limb(
            from,
            3.0 * k,
            mid,
            2.7 * k,
            if bare { kit.skin } else { kit.coat },
        );
        p.limb(
            mid,
            2.6 * k,
            hand,
            2.2 * k,
            if kit.robe { kit.coat } else { kit.plate },
        );
        out.lay(&p);
        let mut p = part();
        p.ball(hand, (2.6 * k, 2.6 * k), kit.skin);
        out.lay(&p);
        if !kit.robe {
            // Ombreira em lâminas.
            let mut p = part();
            p.ball((from.0, from.1 - k), (5.4 * k, 4.6 * k), kit.plate);
            p.inside();
            p.line(
                (from.0 - 6.0 * k, from.1 + k),
                (from.0 + 6.0 * k, from.1 + k),
                kit.sash,
                2,
            );
            out.lay(&p);
        }
    };
    sleeve(&mut out, up(6.5, 35.0), hands[1]);

    // Tronco.
    let mut p = part();
    p.lit(
        &ups(&[(-7.5, 31.5), (7.5, 31.5), (7.0, 46.0), (-7.0, 46.0)]),
        if kit.robe { kit.coat } else { kit.plate },
    );
    p.inside();
    if kit.robe {
        p.poly(
            &ups(&[(-4.0, 31.0), (3.0, 31.0), (-0.5, 40.0)]),
            kit.sash,
            3,
        );
    } else {
        for y in [35.0, 38.5, 42.0] {
            p.line(up(-8.0, y), up(8.0, y), kit.plate, 1);
            p.line(up(-8.0, y - 1.0), up(8.0, y - 1.0), kit.plate, 3);
        }
        p.disc(up(-1.0, 37.0), (2.6 * k, 2.6 * k), GOLD, 2);
    }
    p.poly(
        &ups(&[(-9.0, 42.5), (9.0, 42.5), (9.0, 46.5), (-9.0, 46.5)]),
        kit.sash,
        2,
    );
    out.lay(&p);
    if !kit.robe {
        let mut p = part();
        for x in [-6.5, -2.0, 2.5] {
            p.lit(
                &ups(&[(x, 45.0), (x + 4.0, 45.0), (x + 4.6, 51.0), (x - 0.6, 51.0)]),
                kit.coat,
            );
        }
        out.lay(&p);
    }

    let raised = s.hand.1 < 32.0;
    if raised {
        weapon(&mut out, s, kit, hands[0]);
    }
    head(&mut out, s, kit, &up);
    if !raised {
        weapon(&mut out, s, kit, hands[0]);
    }
    sleeve(&mut out, up(-7.0, 35.0), hands[0]);
    if kit.tower {
        // Na guarda e no aviso, o escudo cobre o corpo. No golpe, fica para trás.
        let open = s.angle > 0.9 * PI || s.down > 3.5;
        let (x, y) = if open {
            (43.0, 43.0)
        } else {
            (19.0 + s.lean, 40.0)
        };
        let mut p = part();
        p.lit(
            &[
                at(x - 7.0, y - 13.0),
                at(x + 1.0, y - 16.0),
                at(x + 7.0, y - 12.0),
                at(x + 7.0, y + 13.0),
                at(x - 6.0, y + 14.0),
            ],
            IRON,
        );
        p.inside();
        p.line(at(x, y - 15.0), at(x, y + 14.0), IRON, 1);
        for dy in [-9.0, 9.0] {
            p.line(at(x - 8.0, y + dy), at(x + 8.0, y + dy), IRON, 3);
        }
        p.disc(at(x, y), (4.6 * k, 4.6 * k), EMBER, 1);
        p.disc(at(x, y), (3.0 * k, 3.0 * k), EMBER, 3);
        out.lay(&p);
    }
    out.outlined(INK)
}

fn weapon(out: &mut Sheet, s: &Stance, kit: &Kit, hand: Point) {
    let k = kit.big;
    let (sin, cos) = s.angle.sin_cos();
    let along = |far: f32, side: f32| {
        (
            hand.0 + (cos * far - sin * side) * k,
            hand.1 + (sin * far + cos * side) * k,
        )
    };
    let mut p = Part::of(out);
    match kit.arm {
        Arm::Spear(steel) => {
            p.limb(along(-15.0, 0.0), 1.2 * k, along(20.0, 0.0), 1.2 * k, WOOD);
            out.lay(&p);
            let mut p = Part::of(out);
            p.limb(
                along(18.0, -3.0),
                1.2 * k,
                along(18.0, 3.0),
                1.2 * k,
                kit.sash,
            );
            out.lay(&p);
            blade(out, along(19.0, 0.0), s.angle, 13.0 * k, 2.4 * k, steel);
        }
        Arm::Hammer => {
            p.limb(along(-7.0, 0.0), 1.5 * k, along(17.0, 0.0), 1.5 * k, WOOD);
            out.lay(&p);
            let mut p = Part::of(out);
            p.lit(
                &[
                    along(15.0, -9.0),
                    along(25.0, -9.0),
                    along(25.0, 9.0),
                    along(15.0, 9.0),
                ],
                IRON,
            );
            p.inside();
            for side in [-9.0, 6.0] {
                p.poly(
                    &[
                        along(15.0, side),
                        along(25.0, side),
                        along(25.0, side + 3.0),
                        along(15.0, side + 3.0),
                    ],
                    EMBER,
                    3,
                );
            }
            out.lay(&p);
        }
        Arm::Cane => {
            p.limb(along(-12.0, 0.0), 1.2 * k, along(18.0, 0.0), 1.2 * k, BONE);
            out.lay(&p);
            let mut p = Part::of(out);
            p.trail(
                &[
                    along(17.0, 0.0),
                    along(23.0, 3.0),
                    along(26.0, -1.0),
                    along(22.0, -4.0),
                ],
                2.0 * k,
                1.0 * k,
                WINE,
            );
            out.lay(&p);
            let mut p = Part::of(out);
            p.ball(along(21.0, 0.0), (3.0 * k, 3.0 * k), BLOOD);
            out.lay(&p);
        }
        Arm::Flask => {
            let at = (hand.0 - 2.0 * k, hand.1 - 4.0 * k);
            p.ball(at, (4.6 * k, 4.6 * k), TOXIC);
            p.limb(
                (at.0, at.1 - 4.0 * k),
                1.6 * k,
                (at.0, at.1 - 7.5 * k),
                1.6 * k,
                GHOST,
            );
            out.lay(&p);
            for n in 0..3 {
                let t = s.wind + n as f32 * 2.1;
                let (x, y) = (at.0 + t.cos() * 3.0 * k, at.1 - (11.0 + n as f32 * 3.0) * k);
                out.rect(x as i32, y as i32, 2, 2, TOXIC.0[3]);
            }
        }
        Arm::Shears => {
            for side in [-1.0, 1.0] {
                blade(
                    out,
                    along(2.0, side * 1.6),
                    s.angle + side * 0.12,
                    21.0 * k,
                    1.7 * k,
                    STEEL,
                );
            }
            let mut p = Part::of(out);
            p.ball(along(3.0, 0.0), (2.2 * k, 2.2 * k), GOLD);
            out.lay(&p);
        }
    }
}

fn head(out: &mut Sheet, s: &Stance, kit: &Kit, up: &impl Fn(f32, f32) -> Point) {
    let k = kit.big;
    let ups = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| up(p.0, p.1)).collect() };
    let wave = |i: f32| (s.wind + i * 1.3).sin();
    let r = |x: f32, y: f32| (x * k, y * k);
    let part = || Part::new(W, H);

    // O que fica atrás da cabeça.
    let mut p = part();
    match kit.head {
        Head::Halo => {
            p.disc(up(0.0, 19.0), r(15.0, 15.0), GOLD, 2);
            p.disc(up(0.0, 19.0), r(12.0, 12.0), BLOOD, 1);
            p.disc(up(0.0, 19.0), r(10.5, 10.5), BLOOD, 0);
        }
        Head::Bun => {
            p.ball(up(3.0, 13.0), r(6.5, 5.5), NIGHT);
            p.limb(up(-5.0, 9.0), k, up(12.0, 15.0), k, GOLD);
            p.trail(
                &ups(&[(6.0, 22.0), (10.0, 31.0), (11.0 + wave(0.0), 40.0)]),
                4.0 * k,
                1.4 * k,
                NIGHT,
            );
        }
        Head::Thorned => {
            p.trail(
                &ups(&[
                    (4.0, 20.0),
                    (11.0, 28.0),
                    (12.0 + wave(0.0), 38.0),
                    (15.0 + wave(1.0), 46.0),
                ]),
                5.0 * k,
                1.6 * k,
                WINE,
            );
        }
        _ => {}
    }
    out.lay(&p);

    let mut p = part();
    p.ball(up(-1.0, 23.0), r(8.4, 8.6), kit.skin);
    out.lay(&p);
    let eye = |out: &mut Sheet, dx: f32, dy: f32| {
        let (x, y) = up(dx, dy);
        let (x, y) = (x.round() as i32, y.round() as i32);
        let shut = s.angle > 0.5 * PI && s.angle < 0.7 * PI && s.down > 3.0;
        let side = (3.2 * k) as i32;
        if shut {
            out.rect(x - 1, y + 1, side + 1, 1, INK);
        } else {
            out.rect(x - 1, y - 1, side + 1, side, INK);
            out.rect(x, y, side - 1, side - 2, kit.eyes[0]);
            out.dot(x, y, kit.eyes[1]);
        }
    };
    let mut p = part();
    match kit.head {
        Head::Horned => {
            for side in [-1.0, 1.0] {
                p.trail(
                    &ups(&[(side * 6.0, 15.0), (side * 11.0, 11.0), (side * 11.5, 4.0)]),
                    2.4 * k,
                    0.7 * k,
                    GOLD,
                );
            }
            p.ball(up(-1.0, 17.5), r(10.0, 7.5), kit.plate);
            p.poly_by(
                &ups(&[
                    (-13.0, 21.0),
                    (-9.0, 16.0),
                    (8.0, 16.0),
                    (12.0, 21.5),
                    (0.0, 20.0),
                ]),
                kit.plate,
                |u, _| if u < 0.4 { 3 } else { 1 },
            );
            p.disc(up(-2.0, 14.5), r(2.0, 2.0), kit.sash, 3);
            // Máscara no queixo.
            p.poly(
                &ups(&[(-9.0, 26.0), (6.0, 26.0), (3.0, 32.5), (-6.0, 32.5)]),
                kit.sash,
                1,
            );
        }
        Head::Furnace => {
            p.ball(up(-1.0, 20.0), r(9.6, 9.0), kit.plate);
            p.poly(
                &ups(&[(-10.0, 24.0), (7.0, 24.0), (5.0, 33.0), (-8.0, 33.0)]),
                kit.plate,
                2,
            );
            for x in [-6.5, -3.0, 0.5, 4.0] {
                p.line(up(x, 27.0), up(x, 32.0), EMBER, 3);
                p.line(up(x + 1.0, 27.0), up(x + 1.0, 32.0), EMBER, 2);
            }
            // Duas chaminés curtas.
            for x in [2.0, 7.0] {
                p.limb(up(x, 13.0), 2.0 * k, up(x + 1.0, 7.0), 2.2 * k, IRON);
            }
        }
        Head::Crested => {
            p.ball(up(-1.0, 18.0), r(9.6, 8.0), kit.plate);
            // O focinho e a crista em leque.
            p.lit(
                &ups(&[(-14.0, 25.0), (-8.0, 18.0), (2.0, 20.0), (-3.0, 28.0)]),
                kit.plate,
            );
            for n in 0..4 {
                let t = n as f32;
                p.lit(
                    &ups(&[
                        (1.0 + t * 2.0, 13.0 + t * 2.0),
                        (6.0 + t * 3.0 + wave(t), 5.0 + t * 4.5),
                        (7.0 + t * 1.5, 16.0 + t * 2.5),
                    ]),
                    TOXIC,
                );
            }
        }
        Head::Bun => {
            p.ball(up(0.0, 17.5), r(9.4, 6.6), NIGHT);
            p.poly(
                &ups(&[(4.0, 18.0), (9.0, 18.0), (7.0, 30.0), (4.0, 27.0)]),
                NIGHT,
                2,
            );
            p.poly(&ups(&[(-10.0, 17.0), (-6.0, 17.0), (-7.0, 23.0)]), NIGHT, 2);
        }
        Head::Halo => {
            p.poly(
                &ups(&[
                    (-10.0, 24.0),
                    (-5.0, 9.0),
                    (2.0, 1.0),
                    (9.0, 10.0),
                    (10.0, 27.0),
                    (5.0, 22.0),
                    (-3.0, 16.0),
                ]),
                kit.coat,
                2,
            );
            p.line(up(2.0, 2.0), up(6.0, 24.0), GOLD, 2);
            p.line(up(3.0, 2.0), up(7.0, 24.0), GOLD, 2);
        }
        Head::Cap => {
            p.poly(
                &ups(&[(4.0, 18.0), (9.0, 18.0), (9.0, 32.0), (5.0, 29.0)]),
                kit.sash,
                2,
            );
            p.poly_by(
                &ups(&[
                    (-18.0, 21.0),
                    (-13.0, 12.0),
                    (-4.0, 6.0),
                    (6.0, 7.0),
                    (14.0, 13.0),
                    (17.0, 21.0),
                    (0.0, 19.0),
                ]),
                VIPER,
                |u, v| match u + v * 0.3 {
                    t if t < 0.35 => 3,
                    t if t > 0.9 => 1,
                    _ => 2,
                },
            );
            for (x, y, w) in [(-9.0, 14.0, 2.4), (0.0, 10.0, 2.8), (8.0, 14.0, 2.2)] {
                p.disc(up(x, y), r(w, w * 0.8), TOXIC, 3);
            }
        }
        Head::Thorned => {
            p.ball(up(0.0, 17.5), r(9.4, 6.6), WINE);
            p.poly(
                &ups(&[(4.0, 18.0), (9.0, 18.0), (8.0, 31.0), (5.0, 28.0)]),
                WINE,
                2,
            );
            for x in [-8.0, -3.0, 2.0, 7.0] {
                p.poly(&ups(&[(x - 1.6, 14.0), (x + 1.6, 14.0), (x, 7.5)]), LEAF, 3);
            }
            p.limb(up(-9.0, 15.5), 1.2 * k, up(9.0, 14.5), 1.2 * k, LEAF);
            for x in [-5.0, 5.0] {
                p.ball(up(x, 14.5), r(2.8, 2.6), RED);
            }
        }
    }
    out.lay(&p);
    let low = if kit.head == Head::Furnace {
        21.0
    } else {
        23.0
    };
    eye(out, -7.0, low);
    eye(out, 0.0, low);
}

pub fn guard() -> Sheet {
    soldiers(&Kit {
        big: 1.0,
        coat: FLAME,
        plate: IRON,
        sash: SOOT,
        skin: SOOT,
        head: Head::Horned,
        arm: Arm::Spear(STEEL),
        robe: false,
        tower: false,
        eyes: [0xff8b36, 0xfffbd4],
    })
}

pub fn scaled() -> Sheet {
    soldiers(&Kit {
        big: 1.05,
        coat: PURPLE,
        plate: VIPER,
        sash: TOXIC,
        skin: JADE,
        head: Head::Horned,
        arm: Arm::Spear(TOXIC),
        robe: false,
        tower: false,
        eyes: [0x9cf05a, 0xe8ffb0],
    })
}

pub fn warden() -> Sheet {
    soldiers(&Kit {
        big: 1.38,
        coat: RED,
        plate: IRON,
        sash: GOLD,
        skin: SOOT,
        head: Head::Horned,
        arm: Arm::Spear(EMBER),
        robe: false,
        tower: true,
        eyes: [0xff8b36, 0xfffbd4],
    })
}

pub fn bellows() -> Sheet {
    soldiers(&Kit {
        big: 1.45,
        coat: LEATHER,
        plate: SOOT,
        sash: FLAME,
        skin: TAN,
        head: Head::Furnace,
        arm: Arm::Hammer,
        robe: false,
        tower: false,
        eyes: [0xffd057, 0xfffbd4],
    })
}

pub fn matron() -> Sheet {
    soldiers(&Kit {
        big: 1.4,
        coat: WINE,
        plate: WINE,
        sash: BLOOD,
        skin: GHOST,
        head: Head::Bun,
        arm: Arm::Cane,
        robe: true,
        tower: false,
        eyes: [0xd93a48, 0xffa184],
    })
}

pub fn high_acolyte() -> Sheet {
    soldiers(&Kit {
        big: 1.38,
        coat: ROBE,
        plate: ROBE,
        sash: BLOOD,
        skin: GHOST,
        head: Head::Halo,
        arm: Arm::Cane,
        robe: true,
        tower: false,
        eyes: [0xb92340, 0xff8f86],
    })
}

pub fn apothecary() -> Sheet {
    soldiers(&Kit {
        big: 1.35,
        coat: VIPER,
        plate: VIPER,
        sash: TOXIC,
        skin: PALE,
        head: Head::Cap,
        arm: Arm::Flask,
        robe: true,
        tower: false,
        eyes: [0x4fc24a, 0xe8ffb0],
    })
}

pub fn captain() -> Sheet {
    soldiers(&Kit {
        big: 1.4,
        coat: PURPLE,
        plate: VIPER,
        sash: GOLD,
        skin: JADE,
        head: Head::Crested,
        arm: Arm::Spear(TOXIC),
        robe: false,
        tower: false,
        eyes: [0xffdf74, 0xfffbd0],
    })
}

pub fn gardener() -> Sheet {
    soldiers(&Kit {
        big: 1.2,
        coat: MOSS,
        plate: MOSS,
        sash: PINK,
        skin: GHOST,
        head: Head::Thorned,
        arm: Arm::Shears,
        robe: true,
        tower: false,
        eyes: [0xd93a48, 0xffc8d6],
    })
}

/// Os pisos: placas de ferro da Fortaleza e mármore do Palácio.
pub fn halls() -> Sheet {
    let mut sheet = Sheet::new(WEAVE as usize * 2, WEAVE as usize);
    let plates = weave(|x, y| {
        let (bx, by) = (x.rem_euclid(32), y.rem_euclid(32));
        let id = noise(x.div_euclid(32), y.div_euclid(32));
        let rivet = [4, 27].contains(&bx) && [4, 27].contains(&by);
        let grate = id.is_multiple_of(5) && (8..24).contains(&bx) && (8..24).contains(&by);
        match () {
            () if bx == 0 || by == 0 => 0x241a28,
            () if bx == 1 || by == 1 => 0x6b5a66,
            () if rivet => 0x8a7478,
            () if grate && by % 4 < 2 => 0xc0502c,
            () if grate => 0x2a1c26,
            () if noise(x, y).is_multiple_of(37) => 0x3e323e,
            () => [0x4a3d4a, 0x51434e, 0x463a46][id as usize % 3],
        }
    });
    let marble = weave(|x, y| {
        let (bx, by) = (x.rem_euclid(32), y.rem_euclid(32));
        let dark = (x.div_euclid(32) + y.div_euclid(32)).rem_euclid(2) == 0;
        let vein = smooth(x as f32 / 8.0, y as f32 / 8.0, 16, 91);
        let diamond = (bx - 16).abs() + (by - 16).abs();
        match () {
            () if bx == 0 || by == 0 => 0x5e4660,
            () if bx == 1 || by == 1 => 0xd9c6cf,
            () if dark && (3..6).contains(&diamond) => 0x9c2f4c,
            () if (0.49..0.515).contains(&vein) => 0x9d8398,
            () if dark => 0x8d7690,
            () => 0xad97a8,
        }
    });
    sheet.paste(&plates, 0, 0);
    sheet.paste(&marble, WEAVE, 0);
    sheet
}

pub fn lava() -> Sheet {
    liquid([0xfff3a8, 0xffc94a, 0xff9a36, 0x9c2430, 0xf2602c, 0xd8432c])
}

/// Muros em quadros de 32×64: três frentes, a do estandarte, dois topos e a grade.
fn rampart(
    top: impl Fn(i32, i32, i32) -> u32,
    face: impl Fn(i32, i32, i32) -> u32,
    banner: impl Fn(&mut Part),
) -> Sheet {
    const TOP: i32 = 12;
    const FACE: i32 = 44;
    let paint = |seed: i32, front: bool| {
        let mut s = Sheet::new(32, 64);
        for x in 0..32 {
            for y in TOP..FACE {
                s.dot(x, y, top(x, y - TOP, seed));
            }
            for y in FACE..if front { 64 } else { FACE } {
                s.dot(x, y, face(x, y - FACE, seed));
            }
        }
        s
    };
    let mut frames: Vec<Sheet> = (0..3).map(|n| paint(n, true)).collect();
    let mut flag = paint(0, true);
    let mut p = Part::new(32, 64);
    banner(&mut p);
    flag.lay(&p);
    let mut p = Part::new(32, 64);
    p.limb((6.0, 40.0), 1.4, (26.0, 40.0), 1.4, GOLD);
    flag.lay(&p);
    frames.push(flag);
    frames.extend([3, 4].map(|n| paint(n, false)));
    // A grade dos guardas: barras com pontas e um cadeado.
    let mut bars = Sheet::new(32, 64);
    for x in [4.0, 12.0, 20.0, 28.0] {
        let mut p = Part::new(32, 64);
        p.limb((x, 26.0), 1.8, (x, 62.0), 1.8, IRON);
        p.poly(&[(x - 3.0, 26.0), (x + 3.0, 26.0), (x, 17.0)], IRON, 3);
        bars.lay(&p);
    }
    for y in [34.0, 54.0] {
        let mut p = Part::new(32, 64);
        p.limb((0.0, y), 1.6, (32.0, y), 1.6, IRON);
        bars.lay(&p);
    }
    let mut p = Part::new(32, 64);
    p.ball((16.0, 44.0), (5.0, 5.0), GOLD);
    p.inside();
    p.disc((16.0, 44.0), (1.4, 2.4), INK_ONLY, 0);
    bars.lay(&p);
    frames.push(bars.outlined(INK));
    Sheet::grid(&frames, frames.len())
}

const INK_ONLY: Ramp = Ramp([INK; 5]);
const CLOTH_CUT: [Point; 5] = [
    (8.0, 40.0),
    (24.0, 40.0),
    (24.0, 60.0),
    (16.0, 63.5),
    (8.0, 60.0),
];

/// Tijolos queimados com brasa entre eles, e o estandarte da bigorna.
pub fn keep() -> Sheet {
    rampart(
        |x, y, seed| {
            let row = y / 16;
            let (bx, by) = ((x + row * 9 + seed * 5) % 16, y % 16);
            match () {
                () if bx == 15 || by == 15 => 0x281e2c,
                () if bx == 0 || by == 0 => 0x84707a,
                () if noise(x + seed * 40, y).is_multiple_of(23) => 0x4d404c,
                () => 0x5f505c,
            }
        },
        |x, y, seed| {
            let row = y / 7;
            let (bx, by) = ((x + (row % 2) * 6 + seed * 3) % 12, y % 7);
            let hot = smooth(x as f32 / 5.0, y as f32 / 5.0, 64, 95 + seed) > 0.60;
            match () {
                () if y == 0 => 0x140d1c,
                () if (by == 6 || bx == 11) && hot => 0xe0602c,
                () if by == 6 || bx == 11 => 0x1f1622,
                () if by == 0 || bx == 0 => 0x5a4852,
                () => 0x3d303a,
            }
        },
        |p| {
            p.lit(&CLOTH_CUT, FLAME);
            p.inside();
            // Uma bigorna.
            p.poly(
                &[(10.0, 46.0), (23.0, 46.0), (20.0, 50.0), (12.0, 50.0)],
                GOLD,
                3,
            );
            p.poly(
                &[(14.0, 50.0), (18.0, 50.0), (20.0, 55.0), (12.0, 55.0)],
                GOLD,
                2,
            );
        },
    )
}

/// Paredes brancas com vigas escuras e telhas vermelhas, e o estandarte da gota.
pub fn court() -> Sheet {
    rampart(
        |x, y, seed| {
            let bx = (x + seed) % 8;
            let by = y % 10;
            match () {
                () if bx == 7 => 0x3a0a24,
                () if by == 9 => 0x5c1230,
                () if bx < 2 => 0xc4405a,
                () if by == 0 => 0xa83450,
                () => 0x8c2440,
            }
        },
        |x, y, seed| match () {
            () if y < 2 => 0x2a0a22,
            () if y < 4 => 0x6e3048,
            () if (x + seed * 8) % 32 < 3 || y > 17 => 0x4a2238,
            () if (x + seed * 8) % 32 == 3 => 0xa58ca0,
            () if noise(x + seed * 40, y).is_multiple_of(19) => 0xc8b6c2,
            () => 0xe0d2d8,
        },
        |p| {
            p.lit(&CLOTH_CUT, PALE);
            p.inside();
            p.poly(&[(16.0, 43.0), (20.0, 51.0), (12.0, 51.0)], BLOOD, 2);
            p.disc((16.0, 52.0), (4.6, 4.6), BLOOD, 2);
            p.disc((14.6, 51.0), (1.2, 1.4), BLOOD, 4);
        },
    )
}

const FRONT_W: usize = 448;
const FRONT_H: usize = 320;

/// A frente da Fortaleza da Forja: chaminés, janelas em brasa e a boca de um forno como porta.
pub fn fortress() -> Sheet {
    let mut s = Sheet::new(FRONT_W, FRONT_H);
    let mid = FRONT_W as f32 / 2.0;
    let brick = |s: &Sheet, points: &[Point]| {
        let mut p = Part::of(s);
        p.lit(points, SOOT);
        p.inside();
        for row in 0..FRONT_H as i32 / 12 {
            let y = row * 12;
            p.line((0.0, y as f32), (FRONT_W as f32, y as f32), SOOT, 1);
            for n in 0..FRONT_W as i32 / 24 + 1 {
                let x = (n * 24 + row % 2 * 12) as f32;
                p.line((x, y as f32), (x, y as f32 + 11.0), SOOT, 1);
                if noise(n, row + 700).is_multiple_of(9) {
                    p.line(
                        (x + 2.0, y as f32 + 2.0),
                        (x + 20.0, y as f32 + 2.0),
                        SOOT,
                        3,
                    );
                }
            }
        }
        p
    };
    // Chaminés, atrás de tudo.
    for (x, top, wide) in [
        (92.0, 74.0, 20.0),
        (110.0, 104.0, 14.0),
        (334.0, 98.0, 15.0),
        (364.0, 68.0, 21.0),
    ] {
        let p = brick(
            &s,
            &[
                (x - wide, 210.0),
                (x - wide * 0.8, top),
                (x + wide * 0.8, top),
                (x + wide, 210.0),
            ],
        );
        s.lay(&p);
        let mut p = Part::of(&s);
        p.limb((x - wide * 0.9, top), 5.0, (x + wide * 0.9, top), 5.0, IRON);
        s.lay(&p);
        let mut p = Part::of(&s);
        p.disc((x, top - 1.0), (wide * 0.62, 3.0), EMBER, 3);
        s.lay_soft(&p);
    }
    // Corpo principal com ameias, e a torre do meio.
    let battlements = |x0: f32, x1: f32, top: f32| {
        let mut v = vec![(x0, 319.0), (x0, top)];
        let count = ((x1 - x0) / 32.0).round() as i32;
        for n in 0..count {
            let x = x0 + n as f32 * 32.0;
            v.extend([
                (x + 18.0, top),
                (x + 18.0, top + 12.0),
                (x + 32.0, top + 12.0),
                (x + 32.0, top),
            ]);
        }
        v.push((x1, 319.0));
        v
    };
    let p = brick(&s, &battlements(4.0, 444.0, 150.0));
    s.lay(&p);
    let p = brick(&s, &battlements(128.0, 320.0, 84.0));
    s.lay(&p);
    for x in [22.0, 426.0] {
        let p = brick(
            &s,
            &[
                (x - 20.0, 319.0),
                (x - 18.0, 128.0),
                (x + 18.0, 128.0),
                (x + 20.0, 319.0),
            ],
        );
        s.lay(&p);
        let mut p = Part::of(&s);
        p.lit(&[(x - 26.0, 130.0), (x, 88.0), (x + 26.0, 130.0)], IRON);
        s.lay(&p);
    }
    // Vigas de ferro com rebites.
    for y in [172.0, 240.0] {
        let mut p = Part::of(&s);
        p.limb((6.0, y), 5.0, (442.0, y), 5.0, IRON);
        s.lay(&p);
        for n in 0..18 {
            s.rect(14 + n * 25, y as i32 - 1, 3, 3, 0xc4cce2);
        }
    }
    // Janelas em brasa.
    let mut window = |x: f32, y: f32, r: f32| {
        let mut p = Part::of(&s);
        p.disc((x, y), (r, r), IRON, 1);
        p.poly(
            &[
                (x - r, y),
                (x + r, y),
                (x + r, y + r * 1.6),
                (x - r, y + r * 1.6),
            ],
            IRON,
            1,
        );
        p.disc((x, y), (r - 4.0, r - 4.0), EMBER, 3);
        p.poly(
            &[
                (x - r + 4.0, y),
                (x + r - 4.0, y),
                (x + r - 4.0, y + r * 1.6 - 4.0),
                (x - r + 4.0, y + r * 1.6 - 4.0),
            ],
            EMBER,
            2,
        );
        p.line((x, y - r), (x, y + r * 1.6), IRON, 1);
        p.line((x - r, y + 2.0), (x + r, y + 2.0), IRON, 1);
        s.lay(&p);
    };
    for x in [60.0, 104.0, 344.0, 388.0] {
        window(x, 200.0, 12.0);
    }
    for x in [162.0, 286.0] {
        window(x, 124.0, 13.0);
    }
    // O brasão: martelo e bigorna.
    let mut p = Part::of(&s);
    p.ball((mid, 128.0), (32.0, 32.0), IRON);
    p.inside();
    p.disc((mid, 128.0), (26.0, 26.0), RED, 1);
    p.poly(
        &[
            (mid - 20.0, 130.0),
            (mid + 18.0, 130.0),
            (mid + 8.0, 139.0),
            (mid - 10.0, 139.0),
        ],
        GOLD,
        3,
    );
    p.poly(
        &[
            (mid - 6.0, 139.0),
            (mid + 5.0, 139.0),
            (mid + 12.0, 149.0),
            (mid - 13.0, 149.0),
        ],
        GOLD,
        2,
    );
    p.limb((mid - 10.0, 124.0), 2.0, (mid + 12.0, 108.0), 2.0, WOOD);
    p.limb((mid + 8.0, 104.0), 6.0, (mid + 16.0, 114.0), 6.0, STEEL);
    s.lay(&p);
    // A porta: um arco com dentes de fornalha.
    let arch = |grow: f32| {
        (0..=24)
            .map(|i| PI + i as f32 / 24.0 * PI)
            .map(|a| {
                (
                    mid + a.cos() * (62.0 + grow),
                    234.0 + a.sin() * (52.0 + grow),
                )
            })
            .chain([(mid + 62.0 + grow, 319.0), (mid - 62.0 - grow, 319.0)])
            .collect::<Vec<Point>>()
    };
    for (grow, ramp) in [(16.0, IRON), (7.0, EMBER)] {
        let mut p = Part::of(&s);
        p.lit(&arch(grow), ramp);
        s.lay(&p);
    }
    let mut p = Part::of(&s);
    p.poly_by(&arch(0.0), SOOT, |_, v| usize::from(v > 0.86));
    p.inside();
    for (y, rx, tone) in [(312.0, 54.0, 1), (316.0, 42.0, 2), (319.0, 26.0, 3)] {
        p.disc((mid, y), (rx, 9.0), EMBER, tone);
    }
    s.lay(&p);
    for n in 0..6 {
        let x = mid - 50.0 + n as f32 * 20.0;
        let mut p = Part::of(&s);
        p.lit(&[(x - 6.0, 186.0), (x + 6.0, 186.0), (x, 212.0)], IRON);
        s.lay(&p);
    }
    s.outlined(INK)
}

/// A frente do Palácio Carmesim: três telhados vermelhos, paredes brancas e a lua de sangue.
pub fn palace() -> Sheet {
    let mut s = Sheet::new(FRONT_W, FRONT_H);
    let mid = FRONT_W as f32 / 2.0;
    // A lua atrás do telhado mais alto.
    let mut p = Part::of(&s);
    p.ball((mid, 56.0), (52.0, 52.0), BLOOD);
    p.inside();
    p.disc((mid - 16.0, 42.0), (9.0, 7.0), BLOOD, 3);
    p.disc((mid + 20.0, 60.0), (6.0, 5.0), BLOOD, 1);
    s.lay(&p);
    let wall = |s: &mut Sheet, half: f32, top: f32, low: f32| {
        let mut p = Part::of(s);
        p.lit(
            &[
                (mid - half, top),
                (mid + half, top),
                (mid + half, low),
                (mid - half, low),
            ],
            PALE,
        );
        p.inside();
        let mut x = mid - half;
        while x <= mid + half {
            p.limb((x, top), 2.6, (x, low), 2.6, WINE);
            x += half / 4.0;
        }
        p.limb(
            (mid - half, low - 10.0),
            3.0,
            (mid + half, low - 10.0),
            3.0,
            WINE,
        );
        s.lay(&p);
    };
    let roof = |s: &mut Sheet, half: f32, top: f32, low: f32| {
        let mut p = Part::of(s);
        // As pontas sobem.
        p.poly_by(
            &[
                (mid - half * 0.62, top),
                (mid + half * 0.62, top),
                (mid + half * 0.86, low - 12.0),
                (mid + half + 12.0, low - 18.0),
                (mid + half, low),
                (mid, low + 5.0),
                (mid - half, low),
                (mid - half - 12.0, low - 18.0),
                (mid - half * 0.86, low - 12.0),
            ],
            RED,
            |u, v| match v + u * 0.2 {
                t if t < 0.3 => 3,
                t if t > 0.9 => 1,
                _ => 2,
            },
        );
        p.inside();
        let mut x = -half;
        while x <= half {
            p.line((mid + x * 0.62, top), (mid + x, low + 5.0), BLOOD, 1);
            x += 9.0;
        }
        s.lay(&p);
        let mut p = Part::of(s);
        p.limb(
            (mid - half * 0.64, top),
            4.6,
            (mid + half * 0.64, top),
            4.6,
            NIGHT,
        );
        for side in [-1.0, 1.0] {
            p.ball((mid + side * half * 0.66, top - 4.0), (6.0, 7.0), GOLD);
        }
        s.lay(&p);
    };
    wall(&mut s, 84.0, 88.0, 134.0);
    roof(&mut s, 112.0, 50.0, 96.0);
    wall(&mut s, 142.0, 142.0, 206.0);
    roof(&mut s, 172.0, 112.0, 158.0);
    wall(&mut s, 206.0, 214.0, 319.0);
    roof(&mut s, 212.0, 182.0, 232.0);
    // Janelas de papel acesas por dentro.
    let mut paper = |x: f32, y: f32, w: f32, h: f32| {
        let mut p = Part::of(&s);
        p.poly(
            &[
                (x - w, y - h),
                (x + w, y - h),
                (x + w, y + h),
                (x - w, y + h),
            ],
            PINK,
            3,
        );
        p.inside();
        for n in [-1.0, 0.0, 1.0] {
            p.line((x + n * w * 0.5, y - h), (x + n * w * 0.5, y + h), WINE, 2);
        }
        p.line((x - w, y), (x + w, y), WINE, 2);
        s.lay(&p);
    };
    for x in [-52.0, -18.0, 18.0, 52.0] {
        paper(mid + x, 112.0, 11.0, 10.0);
    }
    for x in [-108.0, -66.0, 66.0, 108.0] {
        paper(mid + x, 180.0, 14.0, 13.0);
    }
    for x in [-172.0, -120.0, 120.0, 172.0] {
        paper(mid + x, 268.0, 18.0, 22.0);
    }
    // A porta: um portal vermelho com cortinas de sangue.
    let mut p = Part::of(&s);
    p.poly(
        &[
            (mid - 66.0, 319.0),
            (mid - 66.0, 238.0),
            (mid + 66.0, 238.0),
            (mid + 66.0, 319.0),
        ],
        WINE,
        0,
    );
    p.inside();
    for (y, rx, tone) in [(314.0, 52.0, 1), (319.0, 36.0, 2)] {
        p.disc((mid, y), (rx, 9.0), BLOOD, tone);
    }
    s.lay(&p);
    for side in [-1.0, 1.0] {
        let mut p = Part::of(&s);
        p.lit(
            &[
                (mid + side * 64.0, 240.0),
                (mid + side * 14.0, 240.0),
                (mid + side * 36.0, 272.0),
                (mid + side * 52.0, 318.0),
                (mid + side * 64.0, 318.0),
            ],
            BLOOD,
        );
        s.lay(&p);
        let mut p = Part::of(&s);
        p.limb(
            (mid + side * 68.0, 236.0),
            7.0,
            (mid + side * 70.0, 317.0),
            8.0,
            RED,
        );
        s.lay(&p);
        // Lanternas penduradas.
        let mut p = Part::of(&s);
        p.ball((mid + side * 92.0, 262.0), (9.0, 12.0), FLAME);
        p.limb(
            (mid + side * 92.0, 246.0),
            2.0,
            (mid + side * 92.0, 251.0),
            3.0,
            GOLD,
        );
        s.lay(&p);
    }
    let mut p = Part::of(&s);
    p.lit(
        &[
            (mid - 92.0, 226.0),
            (mid + 92.0, 226.0),
            (mid + 82.0, 242.0),
            (mid - 82.0, 242.0),
        ],
        RED,
    );
    s.lay(&p);
    let mut p = Part::of(&s);
    p.ball((mid, 234.0), (13.0, 13.0), GOLD);
    p.inside();
    p.poly(
        &[(mid, 224.0), (mid + 6.0, 236.0), (mid - 6.0, 236.0)],
        BLOOD,
        2,
    );
    p.disc((mid, 237.0), (6.4, 6.0), BLOOD, 2);
    s.lay(&p);
    s.outlined(INK)
}

/// O fogo e o veneno que sobem dos círculos: três quadros de 64×64 de cada. O pé fica em 54.
pub fn bursts() -> Sheet {
    let mut frames = Vec::new();
    for (ramp, seed) in [(EMBER, 11), (TOXIC, 23)] {
        for tall in [0.45, 1.0, 0.7] {
            let mut s = Sheet::new(64, 64);
            for n in 0..7 {
                let a = chance(n, seed);
                let x = 32.0 + (n as f32 - 3.0) * 6.4 + (a - 0.5) * 4.0;
                let high = (18.0 + a * 24.0 - (n as f32 - 3.0).abs() * 3.0) * tall;
                let sway = (a * TAU).sin() * 4.0;
                let base = 54.0 - (n % 2) as f32 * 3.0;
                for (grow, tone) in [(1.0, 1), (0.72, 2), (0.42, 3)] {
                    let mut p = Part::of(&s);
                    p.poly(
                        &[
                            (x - 5.4 * grow, base),
                            (x - 4.0 * grow + sway * 0.4, base - high * 0.5 * grow),
                            (x + sway, base - high * grow),
                            (x + 4.0 * grow + sway * 0.4, base - high * 0.45 * grow),
                            (x + 5.4 * grow, base),
                        ],
                        ramp,
                        tone,
                    );
                    s.lay_soft(&p);
                }
            }
            frames.push(s.outlined(ramp.0[0]));
        }
    }
    Sheet::grid(&frames, frames.len())
}
