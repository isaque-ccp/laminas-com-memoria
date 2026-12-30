//! Os bichos e as assombrações das dez áreas: javali de musgo, arqueiro de ossos, lanterna
//! assombrada e Galhada, o cervo antigo, com as raízes dele e a flecha do arqueiro.
//! Todos virados para a esquerda, como os outros inimigos; o jogo espelha.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const CELL: usize = 64;
/// Largura do arqueiro, a mesma do esqueleto, para caber o arco.
const WIDE: usize = 96;
/// O quadro do Galhada, o mesmo dos guardas grandes. O casco fica em 88.
const BIG_W: usize = 128;
const BIG_H: usize = 112;
const HOOF: f32 = 88.0;

/// Couro e pelo do lado de longe, um tom abaixo.
const DARK_WOOD: Ramp = Ramp([0x1e0f22, 0x3a1f30, 0x5a3438, 0x7c4a40, 0xa66d4c]);
const DARK_FUR: Ramp = Ramp([0x24162c, 0x4a3445, 0x6b5058, 0x8f7468, 0xb9a088]);
const DARK_BONE: Ramp = Ramp([0x3a2c44, 0x7d6e78, 0xb8a690, 0xd8c8aa, 0xe9dcbf]);

/// Gira um ponto em volta da origem. Ângulo negativo puxa o alto para a esquerda.
fn turn((x, y): Point, angle: f32) -> Point {
    let (s, c) = angle.sin_cos();
    (x * c - y * s, x * s + y * c)
}

/// Estrelinhas de tontura em volta de um ponto.
fn stars(out: &mut Sheet, (x, y): Point, phase: f32) {
    for k in 0..3 {
        let a = phase + k as f32 * TAU / 3.0;
        let sx = (x + a.cos() * 8.0).round() as i32;
        let sy = (y + a.sin() * 2.5).round() as i32;
        out.rect(sx - 1, sy, 3, 1, GOLD.0[3]);
        out.rect(sx, sy - 1, 1, 3, GOLD.0[3]);
        out.dot(sx, sy, GOLD.0[4]);
    }
}

/// Nuvenzinhas de poeira levantada pelos cascos.
fn dust(out: &mut Sheet, spots: &[(f32, f32, f32)]) {
    let mut p = Part::of(out);
    for &(x, y, r) in spots {
        p.ball((x, y), (r, r * 0.8), FUR);
    }
    out.lay(&p);
}

#[derive(Clone, Copy)]
struct Hog {
    /// Patas: frente perto, frente longe, trás perto, trás longe (deslocamento e altura).
    paws: [Point; 4],
    y: f32,
    /// Quanto a frente desce: cabeça baixa para a investida.
    tilt: f32,
    head: Point,
    tail: f32,
    angry: bool,
    dazed: bool,
    dust: Option<Point>,
}

/// Javali de Musgo. 4 parado, 4 andando, galope, raspando o chão, investida e tonto.
pub fn boar() -> Sheet {
    let still = Hog {
        paws: [(0.0, 0.0), (3.0, 0.0), (0.0, 0.0), (3.0, 0.0)],
        y: 0.0,
        tilt: 0.0,
        head: (0.0, 0.0),
        tail: 0.0,
        angry: false,
        dazed: false,
        dust: None,
    };
    let mut hogs = Vec::new();
    for i in 0..4 {
        let d = [0.0, 0.0, 1.0, 1.0][i];
        hogs.push(Hog {
            y: d,
            head: (0.0, d),
            tail: i as f32 * PI / 2.0,
            ..still
        });
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let paw = |shift: f32| {
            let t = a + shift;
            (t.cos() * 4.0, t.sin().max(0.0) * 3.0)
        };
        hogs.push(Hog {
            paws: [paw(0.0), paw(PI), paw(PI), paw(0.0)],
            y: -a.sin().abs(),
            head: (0.0, a.sin() * 0.6),
            tail: a,
            ..still
        });
    }
    // Galope esticado.
    hogs.push(Hog {
        paws: [(-8.0, 4.0), (-5.0, 6.0), (7.0, 3.0), (10.0, 5.0)],
        y: -2.0,
        tilt: 1.5,
        head: (-1.0, 2.0),
        tail: -2.0,
        angry: true,
        ..still
    });
    // Raspa o chão com a pata da frente: o aviso.
    hogs.push(Hog {
        paws: [(7.0, 3.0), (2.0, 0.0), (-1.0, 0.0), (2.0, 0.0)],
        y: 1.0,
        tilt: 2.5,
        head: (0.0, 3.0),
        tail: 1.0,
        angry: true,
        dust: Some((38.0, 53.0)),
        ..still
    });
    // Investida, patas juntas e cabeça baixa.
    hogs.push(Hog {
        paws: [(4.0, 5.0), (7.0, 3.0), (-5.0, 3.0), (-2.0, 6.0)],
        y: -3.0,
        tilt: 3.0,
        head: (-1.0, 4.0),
        tail: -3.0,
        angry: true,
        dust: Some((53.0, 52.0)),
        ..still
    });
    // Tonto.
    hogs.push(Hog {
        paws: [(-3.0, 0.0), (3.0, 0.0), (-2.0, 0.0), (4.0, 0.0)],
        y: 3.0,
        tilt: 2.0,
        head: (1.0, 4.0),
        dazed: true,
        ..still
    });
    let frames: Vec<Sheet> = hogs
        .iter()
        .enumerate()
        .map(|(i, h)| hog(h, i as f32))
        .collect();
    Sheet::grid(&frames, frames.len())
}

fn hog(h: &Hog, phase: f32) -> Sheet {
    let part = || Part::new(CELL, CELL);
    let mut out = Sheet::new(CELL, CELL);
    let front = (30.0, 40.0 + h.y + h.tilt);
    let back = (46.0, 41.0 + h.y - h.tilt * 0.5);
    if let Some((x, y)) = h.dust {
        dust(
            &mut out,
            &[(x, y, 3.0), (x + 4.0, y - 2.0, 2.4), (x + 7.0, y, 2.0)],
        );
    }
    let leg = |out: &mut Sheet, hip: Point, paw: Point, ramp: Ramp| {
        let foot = (hip.0 + paw.0, 54.0 - paw.1);
        let mut p = part();
        p.limb(hip, 3.6, foot, 2.4, ramp);
        p.disc((foot.0 - 0.5, foot.1 + 0.5), (2.4, 1.6), IRON, 1);
        out.lay(&p);
    };
    // Rabo enrolado e patas do lado de longe.
    let wag = h.tail.sin();
    let mut p = part();
    p.trail(
        &[
            (back.0 + 8.0, back.1 - 3.0),
            (back.0 + 12.0, back.1 - 5.0 - wag),
            (back.0 + 11.0, back.1 - 8.0 - wag),
        ],
        1.5,
        1.0,
        WOOD,
    );
    out.lay(&p);
    leg(&mut out, (front.0 + 3.0, front.1 + 4.0), h.paws[1], DARK_WOOD);
    leg(&mut out, (back.0 + 2.0, back.1 + 4.0), h.paws[3], DARK_WOOD);
    // Corpo pesado, com o cangote alto.
    let mut p = part();
    p.limb(front, 10.0, back, 9.0, WOOD);
    p.ball((front.0 - 1.0, front.1 - 2.0), (11.0, 10.5), WOOD);
    p.inside();
    p.poly(
        &[
            (front.0 - 12.0, front.1 + 5.0),
            (back.0 + 10.0, back.1 + 4.0),
            (back.0 + 10.0, back.1 + 12.0),
            (front.0 - 12.0, front.1 + 12.0),
        ],
        WOOD,
        1,
    );
    out.lay(&p);
    leg(&mut out, (front.0 - 1.0, front.1 + 5.0), h.paws[0], WOOD);
    leg(&mut out, (back.0 - 1.0, back.1 + 5.0), h.paws[2], WOOD);
    // Musgo no dorso, com folhas espetadas.
    let ridge = |t: f32| {
        let x = front.0 - 5.0 + (back.0 - front.0 + 9.0) * t;
        let top = front.1 - 12.0 + (back.1 - 9.0 - (front.1 - 12.0)) * t;
        (x, top)
    };
    let mut p = part();
    for (t, lean) in [(0.12, -2.0), (0.45, 0.5), (0.78, 2.0)] {
        let (x, top) = ridge(t);
        p.poly(
            &[
                (x - 2.0, top + 1.0),
                (x + lean - 0.5, top - 6.0),
                (x + 2.0, top + 0.5),
            ],
            LEAF,
            3,
        );
    }
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let (x, top) = ridge(t);
        p.ball((x, top + 1.5), (4.8 - t, 3.6 - t * 0.6), MOSS);
    }
    p.inside();
    for k in 0..5 {
        let (x, top) = ridge(k as f32 / 4.0 + 0.1);
        p.disc((x - 1.0, top), (1.2, 0.8), MOSS, 4);
    }
    out.lay(&p);
    // Cabeça, focinho e presas.
    let (hx, hy) = (front.0 - 11.0 + h.head.0, front.1 + 1.0 + h.head.1);
    let mut p = part();
    p.poly(
        &[(hx + 1.0, hy - 5.0), (hx + 7.0, hy - 4.0), (hx + 5.0, hy - 11.0)],
        WOOD,
        2,
    );
    p.ball((hx, hy), (8.0, 7.0), WOOD);
    p.limb((hx - 4.0, hy + 1.5), 4.6, (hx - 10.0, hy + 2.5), 3.6, WOOD);
    p.inside();
    p.disc((hx - 12.5, hy + 2.5), (1.8, 3.2), LEATHER, 3);
    p.poly(
        &[(hx - 12.0, hy + 5.0), (hx + 6.0, hy + 3.0), (hx + 6.0, hy + 8.0), (hx - 12.0, hy + 8.0)],
        WOOD,
        1,
    );
    out.lay(&p);
    let mut p = part();
    p.trail(
        &[
            (hx - 6.0, hy + 5.5),
            (hx - 9.5, hy + 5.5),
            (hx - 11.5, hy + 3.0),
            (hx - 11.0, hy - 0.5),
        ],
        1.6,
        0.8,
        BONE,
    );
    out.lay(&p);
    let (x, y) = (hx.round() as i32, hy.round() as i32);
    out.dot(x - 13, y + 2, INK);
    out.dot(x - 13, y + 4, INK);
    if h.dazed {
        for (dx, dy) in [(-5, -3), (-3, -1), (-3, -3), (-5, -1), (-4, -2)] {
            out.dot(x + dx, y + dy, INK);
        }
        stars(&mut out, (hx + 2.0, hy - 13.0), phase);
    } else {
        out.rect(x - 5, y - 2, 3, 2, INK);
        out.dot(x - 5, y - 2, if h.angry { 0xff5a4a } else { 0xffd057 });
        if h.angry {
            out.rect(x - 6, y - 4, 4, 1, INK);
        }
    }
    out.outlined(INK)
}

#[derive(Clone, Copy)]
struct Aim {
    down: f32,
    lean: f32,
    /// Altura do salto para trás.
    hop: f32,
    feet: [Point; 2],
    /// A mão do arco e para onde a flecha aponta.
    bow: Point,
    aim: f32,
    /// A mão que puxa a corda; parada ao lado do corpo quando não há.
    other: Point,
    draw: f32,
    arrow: bool,
    wind: f32,
    dazed: bool,
}

/// Arqueiro de Ossos. 4 parado, 4 andando, salto para trás, puxando, soltando e atordoado.
pub fn bone_archer() -> Sheet {
    let rest = Aim {
        down: 0.0,
        lean: 0.0,
        hop: 0.0,
        feet: [(-4.0, 0.0), (4.0, 0.0)],
        bow: (35.0, 44.0),
        aim: PI - 0.2,
        other: (55.0, 46.0),
        draw: 0.0,
        arrow: false,
        wind: 0.0,
        dazed: false,
    };
    let mut aims = Vec::new();
    for i in 0..4 {
        let down = [0.0, 0.0, 1.0, 1.0][i];
        aims.push(Aim {
            down,
            bow: (35.0, 44.0 + down),
            other: (55.0, 46.0 + down),
            wind: i as f32 * TAU / 4.0,
            ..rest
        });
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let (s, c) = a.sin_cos();
        aims.push(Aim {
            down: -s.abs(),
            lean: -1.0,
            feet: [
                (-4.0 * c - 1.0, s.max(0.0) * 4.0),
                (4.0 * c + 1.0, (-s).max(0.0) * 4.0),
            ],
            bow: (34.0 + c, 44.0),
            other: (55.0 - c, 46.0),
            wind: a,
            ..rest
        });
    }
    // Salto para trás, longe de quem chega perto.
    aims.push(Aim {
        hop: 5.0,
        lean: 3.0,
        feet: [(-2.0, 4.0), (6.0, 2.0)],
        bow: (38.0, 40.0),
        aim: PI - 0.25,
        other: (57.0, 40.0),
        wind: 2.0,
        ..rest
    });
    // Puxando o arco: a flecha encaixada na altura do rosto.
    aims.push(Aim {
        lean: 1.0,
        feet: [(-7.0, 0.0), (6.0, 0.0)],
        bow: (27.0, 34.0),
        aim: PI,
        other: (42.0, 34.0),
        draw: 1.0,
        arrow: true,
        wind: 1.0,
        ..rest
    });
    // Soltando: a corda volta e a mão de trás voa para longe.
    aims.push(Aim {
        lean: 1.0,
        feet: [(-7.0, 0.0), (6.0, 0.0)],
        bow: (27.0, 34.0),
        aim: PI,
        other: (59.0, 30.0),
        wind: 3.0,
        ..rest
    });
    // Atordoado, arco caído.
    aims.push(Aim {
        down: 4.0,
        lean: 1.0,
        bow: (40.0, 50.0),
        aim: PI * 0.62,
        other: (55.0, 50.0),
        dazed: true,
        ..rest
    });
    let frames: Vec<Sheet> = aims
        .iter()
        .enumerate()
        .map(|(i, a)| archer(a, i as f32))
        .collect();
    Sheet::grid(&frames, frames.len())
}

fn archer(a: &Aim, phase: f32) -> Sheet {
    const C: f32 = WIDE as f32 / 2.0;
    let part = || Part::new(WIDE, CELL);
    let up = |x: f32, y: f32| (C + x + a.lean, y + a.down - a.hop);
    let ups = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| up(p.0, p.1)).collect() };
    let lift = |p: Point| (p.0, p.1 - a.hop);
    let wave = |i: f32| (a.wind + i * 1.3).sin();
    let mut out = Sheet::new(WIDE, CELL);

    // Capa rasgada que desce do capuz.
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-2.0, 24.0),
            (8.0, 26.0),
            (11.0, 36.0),
            (13.0 + wave(0.0), 46.0),
            (10.0, 44.0),
            (9.0 + wave(1.0), 50.0),
            (5.0, 46.0),
            (2.0, 49.0),
            (0.0, 40.0),
        ]),
        MOSS,
        |u, _| if u > 0.6 { 1 } else { 2 },
    );
    out.lay(&p);
    // Aljava nas costas, com flechas de osso.
    let mut p = part();
    for (k, dx) in [0.0_f32, 2.0, 4.0].iter().enumerate() {
        p.limb(up(5.0 + dx, 33.0), 0.7, up(3.0 + dx, 25.0 - k as f32), 0.7, BONE);
        p.poly(
            &ups(&[
                (2.0 + dx, 26.0 - k as f32),
                (4.5 + dx, 26.0 - k as f32),
                (3.0 + dx, 22.0 - k as f32),
            ]),
            LEAF,
            2,
        );
    }
    p.limb(up(6.0, 30.0), 2.6, up(10.0, 42.0), 2.3, LEATHER);
    out.lay(&p);
    // Pernas finas de osso e trapos na cintura.
    let hip = 45.0 + a.down * 0.6 - a.hop;
    for i in [1, 0] {
        let (dx, rise) = a.feet[i];
        let foot = (C + dx + a.lean * 0.3, 54.0 - rise - a.hop);
        let top = (C + if i == 0 { -2.0 } else { 2.0 } + a.lean, hip);
        let knee = ((top.0 + foot.0) / 2.0 - 1.0 - rise * 0.4, (top.1 + foot.1) / 2.0);
        let mut p = part();
        p.limb(top, 1.5, knee, 1.3, BONE);
        p.limb(knee, 1.3, foot, 1.2, BONE);
        p.disc(knee, (1.7, 1.7), BONE, 3);
        p.ball((foot.0 - 1.0, foot.1 + 0.8), (2.8, 1.5), BONE);
        out.lay(&p);
    }
    let arm = |out: &mut Sheet, from: Point, hand: Point| {
        let elbow = ((from.0 + hand.0) / 2.0 + 1.0, (from.1 + hand.1) / 2.0 + 2.0);
        let mut p = part();
        p.limb(from, 1.4, elbow, 1.3, BONE);
        p.limb(elbow, 1.3, hand, 1.2, BONE);
        p.ball(hand, (2.0, 2.0), BONE);
        out.lay(&p);
    };
    arm(&mut out, up(5.0, 35.0), lift(a.other));
    // Costelas à mostra sob o capuz.
    let mut p = part();
    p.poly(
        &ups(&[(-5.0, 32.0), (5.0, 32.0), (4.0, 43.0), (-4.0, 43.0)]),
        NIGHT,
        1,
    );
    p.inside();
    p.line(up(0.0, 32.0), up(0.0, 43.0), BONE, 2);
    for y in [34.0, 37.0, 40.0] {
        p.line(up(-4.5, y), up(4.0, y + 0.5), BONE, 3);
    }
    out.lay(&p);
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-5.5, 43.0),
            (5.5, 43.0),
            (7.0, 48.0),
            (4.0, 47.0),
            (2.0, 50.0),
            (-1.0, 47.0),
            (-4.0, 50.0),
            (-7.0, 47.0),
        ]),
        MOSS,
        |u, _| if u > 0.7 { 1 } else { 2 },
    );
    out.lay(&p);
    // Capuz pontudo: a casca por trás, com o rosto fundo no escuro.
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-10.0, 24.0),
            (-9.0, 16.0),
            (-3.0, 11.0),
            (5.0, 10.5),
            (14.0, 7.0),
            (11.0, 16.0),
            (11.0, 28.0),
            (8.0, 34.0),
            (5.0, 30.0),
            (3.5, 35.0),
            (1.0, 30.0),
            (-4.0, 32.0),
            (-9.0, 30.0),
        ]),
        MOSS,
        |u, v| match u + v * 0.4 {
            t if t < 0.45 => 3,
            t if t > 1.0 => 1,
            _ => 2,
        },
    );
    p.inside();
    p.disc(up(-3.0, 24.0), (6.5, 7.0), NIGHT, 0);
    out.lay(&p);
    // Crânio menor que o do guerreiro, metido no capuz.
    let mut p = part();
    p.ball(up(-3.0, 23.0), (5.6, 5.4), BONE);
    p.poly(
        &ups(&[(-7.5, 25.0), (1.0, 25.0), (0.0, 30.0), (-5.5, 30.0)]),
        BONE,
        2,
    );
    out.lay(&p);
    let (x, y) = up(0.0, 0.0);
    let (x, y) = (x.round() as i32, y.round() as i32);
    for ex in [-7, -3] {
        out.rect(x + ex, y + 22, 3, 2, INK);
        if !a.dazed {
            out.dot(x + ex, y + 22, 0x7cc957);
            out.dot(x + ex + 1, y + 22, 0xe6ffc0);
        }
    }
    out.dot(x - 4, y + 25, INK);
    for tx in [-6, -4, -2] {
        out.dot(x + tx, y + 28, BONE.0[0]);
    }
    // Aba do capuz por cima da testa.
    let mut p = part();
    p.poly_by(
        &ups(&[
            (-10.5, 21.0),
            (-9.0, 15.0),
            (-3.0, 11.0),
            (5.0, 10.5),
            (3.0, 15.0),
            (-4.0, 17.5),
            (-8.0, 21.0),
        ]),
        MOSS,
        |u, _| if u < 0.5 { 3 } else { 2 },
    );
    out.lay(&p);
    // Arco de osso na mão da frente.
    let (s, c) = a.aim.sin_cos();
    let (d, n) = ((c, s), (-s, c));
    let hand = lift(a.bow);
    let along = |t: f32| {
        let back = t * t * (4.0 + a.draw * 3.0);
        (
            hand.0 + n.0 * 12.0 * t - d.0 * back,
            hand.1 + n.1 * 12.0 * t - d.1 * back,
        )
    };
    let half = |from: f32| -> Vec<Point> { (0..=4).map(|k| along(from * k as f32 / 4.0)).collect() };
    let nock = (
        hand.0 - d.0 * (4.0 + a.draw * 11.0),
        hand.1 - d.1 * (4.0 + a.draw * 11.0),
    );
    let mut p = part();
    p.trail(&half(1.0), 1.8, 0.9, BONE);
    p.trail(&half(-1.0), 1.8, 0.9, BONE);
    p.disc(along(1.0), (1.4, 1.4), BONE, 3);
    p.disc(along(-1.0), (1.4, 1.4), BONE, 3);
    p.limb(
        (hand.0 - n.0 * 2.0, hand.1 - n.1 * 2.0),
        1.5,
        (hand.0 + n.0 * 2.0, hand.1 + n.1 * 2.0),
        1.5,
        LEATHER,
    );
    if a.arrow {
        let tip = (hand.0 + d.0 * 6.0, hand.1 + d.1 * 6.0);
        p.limb(nock, 0.8, tip, 0.8, BONE);
        p.poly(
            &[
                (tip.0 + n.0 * 2.0, tip.1 + n.1 * 2.0),
                (tip.0 + d.0 * 5.0, tip.1 + d.1 * 5.0),
                (tip.0 - n.0 * 2.0, tip.1 - n.1 * 2.0),
            ],
            BONE,
            4,
        );
    }
    out.lay(&p);
    arm(&mut out, up(-5.0, 35.0), hand);
    if a.dazed {
        stars(&mut out, up(-1.0, 10.0), phase);
    }
    let mut out = out.outlined(INK);
    // A corda, fina e clara, por cima de tudo.
    let string = |out: &mut Sheet, from: Point, to: Point| {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).ceil().max(1.0) as i32;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let x = from.0 + (to.0 - from.0) * t;
            let y = from.1 + (to.1 - from.1) * t;
            out.dot(x.floor() as i32, y.floor() as i32, CLOTH.0[2]);
        }
    };
    let (top, low) = (along(-1.0), along(1.0));
    if a.draw > 0.0 {
        string(&mut out, top, nock);
        string(&mut out, nock, low);
    } else {
        string(&mut out, top, low);
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Eye {
    Open,
    Narrow,
    Wide,
    Shut,
}

#[derive(Clone, Copy)]
struct Lamp {
    bob: f32,
    tilt: f32,
    size: Point,
    /// 0 apagada, 1 fraca, 2 acesa, 3 inchada.
    glow: usize,
    eye: Eye,
    jet: bool,
    sway: f32,
}

/// Lanterna Assombrada. 4 flutuando, 4 avançando inclinada, encolhida, inchando a chama,
/// cuspindo fogo e apagada.
pub fn lantern() -> Sheet {
    let still = Lamp {
        bob: 0.0,
        tilt: 0.0,
        size: (1.0, 1.0),
        glow: 2,
        eye: Eye::Open,
        jet: false,
        sway: 0.0,
    };
    let mut lamps = Vec::new();
    for i in 0..4 {
        lamps.push(Lamp {
            bob: [0.0, -1.0, -2.0, -1.0][i],
            sway: (i as f32 * PI / 2.0).sin() * 1.5,
            ..still
        });
    }
    for i in 0..4 {
        lamps.push(Lamp {
            bob: [0.0, -1.0, 0.0, 1.0][i],
            tilt: -0.28,
            sway: 3.0 + (i as f32 * PI / 2.0).sin(),
            ..still
        });
    }
    lamps.push(Lamp {
        bob: 3.0,
        size: (0.92, 0.8),
        glow: 1,
        eye: Eye::Narrow,
        ..still
    });
    lamps.push(Lamp {
        bob: 3.0,
        size: (1.1, 1.1),
        glow: 3,
        eye: Eye::Wide,
        ..still
    });
    lamps.push(Lamp {
        tilt: -0.15,
        glow: 3,
        eye: Eye::Wide,
        jet: true,
        sway: 2.0,
        ..still
    });
    lamps.push(Lamp {
        bob: 5.0,
        tilt: 0.38,
        glow: 0,
        eye: Eye::Shut,
        ..still
    });
    let frames: Vec<Sheet> = lamps.iter().map(lamp).collect();
    Sheet::grid(&frames, frames.len())
}

fn lamp(l: &Lamp) -> Sheet {
    let part = || Part::new(CELL, CELL);
    let mut out = Sheet::new(CELL, CELL);
    let at = |x: f32, y: f32| {
        let (rx, ry) = turn(((x - 32.0) * l.size.0, (y - 30.0) * l.size.1), l.tilt);
        (32.0 + rx, 30.0 + ry + l.bob)
    };
    let ats = |v: &[Point]| -> Vec<Point> { v.iter().map(|p| at(p.0, p.1)).collect() };
    // Rabo de fogo-fátuo por baixo: é o que a faz flutuar.
    if l.glow > 0 {
        let mut p = part();
        p.trail(
            &ats(&[
                (32.0, 42.0),
                (32.0 + l.sway * 0.5, 47.0),
                (32.0 + l.sway, 51.0),
                (32.0 + l.sway * 1.6, 54.0),
            ]),
            3.4,
            0.8,
            EMBER,
        );
        p.inside();
        p.trail(&ats(&[(32.0, 42.0), (32.0 + l.sway * 0.5, 47.0)]), 1.6, 0.6, EMBER);
        out.lay(&p);
    }
    // Pé quebrado, base, caixa da luz, telhado e a gota de pedra no alto.
    let mut p = part();
    p.poly(
        &ats(&[
            (27.0, 39.0),
            (37.0, 39.0),
            (36.0, 44.0),
            (34.0, 42.0),
            (32.0, 45.0),
            (30.0, 42.0),
            (28.0, 44.0),
        ]),
        STONE,
        1,
    );
    p.lit(&ats(&[(19.0, 35.5), (45.0, 35.5), (43.0, 40.0), (21.0, 40.0)]), STONE);
    out.lay(&p);
    let mut p = part();
    p.lit(&ats(&[(22.0, 20.0), (42.0, 20.0), (42.0, 36.0), (22.0, 36.0)]), STONE);
    p.inside();
    let (paper, tone) = match l.glow {
        0 => (NIGHT, 1),
        1 => (STRAW, 2),
        2 => (STRAW, 3),
        _ => (EMBER, 3),
    };
    p.poly(&ats(&[(25.0, 23.0), (39.0, 23.0), (39.0, 34.0), (25.0, 34.0)]), paper, tone);
    if l.glow >= 2 {
        let (cx, cy) = at(32.0, 28.5);
        p.disc((cx, cy), (6.0 * l.size.0, 5.0 * l.size.1), EMBER, if l.glow == 3 { 4 } else { 3 });
    }
    // Rachaduras na pedra e um rasgo no papel.
    for line in [
        [(23.0, 21.0), (26.0, 25.0)],
        [(26.0, 25.0), (25.0, 30.0)],
        [(41.0, 25.0), (38.0, 29.0)],
        [(38.0, 29.0), (39.5, 33.0)],
        [(29.0, 36.0), (31.0, 39.0)],
    ] {
        p.line(at(line[0].0, line[0].1), at(line[1].0, line[1].1), STONE, 0);
    }
    out.lay(&p);
    let mut p = part();
    p.lit(
        &ats(&[
            (14.0, 18.0),
            (18.0, 21.0),
            (46.0, 21.0),
            (50.0, 18.0),
            (43.0, 14.5),
            (32.0, 11.5),
            (21.0, 14.5),
        ]),
        STONE,
    );
    p.ball(at(32.0, 10.0), (2.8, 2.8), STONE);
    p.inside();
    for (x, y) in [(20.0, 17.5), (27.0, 14.5), (40.0, 16.0), (45.0, 19.0)] {
        p.disc(at(x, y), (2.2, 1.3), MOSS, 2);
    }
    out.lay(&p);
    // Chamas lambendo as beiradas quando ela incha.
    if l.glow == 3 {
        let mut p = part();
        for (x, y, h) in [(15.0, 18.0, 6.0), (49.0, 18.0, 6.0), (32.0, 8.0, 5.0), (23.0, 21.0, 4.0)] {
            p.poly(
                &ats(&[(x - 2.5, y), (x - 1.0, y - h * 0.6), (x + 0.5, y - h), (x + 2.5, y)]),
                EMBER,
                3,
            );
        }
        out.lay(&p);
    }
    // Fogo cuspido pela janela.
    if l.jet {
        let mut p = part();
        p.poly(
            &ats(&[
                (25.0, 24.5),
                (25.0, 33.5),
                (14.0, 37.0),
                (6.0, 33.0),
                (10.0, 30.0),
                (5.0, 26.0),
                (13.0, 22.0),
            ]),
            EMBER,
            2,
        );
        p.inside();
        p.poly(&ats(&[(25.0, 26.0), (25.0, 32.0), (13.0, 33.0), (9.0, 29.5), (14.0, 26.0)]), EMBER, 3);
        p.poly(&ats(&[(25.0, 27.5), (25.0, 30.5), (16.0, 30.0)]), EMBER, 4);
        out.lay(&p);
    }
    // O olho vivo dentro da lanterna.
    let (ex, ey) = at(32.0, 28.5);
    let (x, y) = (ex.round() as i32, ey.round() as i32);
    match l.eye {
        Eye::Shut => {
            out.rect(x - 3, y, 6, 1, INK);
        }
        Eye::Narrow => {
            out.rect(x - 4, y - 1, 8, 3, INK);
            out.rect(x - 3, y, 6, 1, EMBER.0[4]);
            out.dot(x - 1, y, RED.0[2]);
        }
        Eye::Open | Eye::Wide => {
            // Um olho só, redondo, de pupila em fenda.
            let r = if l.eye == Eye::Wide { 4.6 } else { 3.6 };
            let mut p = part();
            p.ball((ex, ey), (r, r + 0.6), RED);
            out.lay(&p);
            out.rect(x, y - r as i32 + 1, 1, r as i32 * 2 - 1, INK);
            out.dot(x - 2, y - 2, 0xffffff);
        }
    }
    if l.glow == 0 {
        // Fumaça de quem se apagou.
        let mut p = part();
        p.ball(at(33.0, 6.0), (2.2, 2.0), GRAY);
        p.ball(at(35.0, 3.0), (1.6, 1.4), GRAY);
        out.lay(&p);
    }
    out.outlined(INK)
}

#[derive(Clone, Copy)]
struct Deer {
    paws: [Point; 4],
    y: f32,
    /// Positivo baixa a frente; negativo empina.
    tilt: f32,
    head: Point,
    /// Inclinação da galhada: negativa aponta as pontas para a frente.
    rake: f32,
    glow: f32,
    dazed: bool,
    dust: Option<Point>,
    cracks: bool,
}

/// Galhada, o Cervo Antigo. 4 parado, 4 andando, abaixando a galhada, 2 correndo, aviso do coice,
/// coice, erguendo as patas, batendo no chão e tonto.
pub fn stag() -> Sheet {
    let still = Deer {
        paws: [(0.0, 0.0), (4.0, 0.0), (0.0, 0.0), (4.0, 0.0)],
        y: 0.0,
        tilt: 0.0,
        head: (0.0, 0.0),
        rake: 0.0,
        glow: 1.0,
        dazed: false,
        dust: None,
        cracks: false,
    };
    let mut deer_poses = Vec::new();
    for i in 0..4 {
        let d = [0.0, 0.0, 1.0, 1.0][i];
        deer_poses.push(Deer {
            y: d,
            head: (0.0, d),
            glow: 1.0 + (i as f32 * PI / 2.0).sin() * 0.3,
            ..still
        });
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        let paw = |shift: f32| {
            let t = a + shift;
            (t.cos() * 6.0, t.sin().max(0.0) * 4.0)
        };
        deer_poses.push(Deer {
            paws: [paw(0.0), paw(PI), paw(PI), paw(0.0)],
            y: -a.sin().abs(),
            head: (-1.0, a.sin()),
            ..still
        });
    }
    // Abaixa a galhada: o aviso da investida.
    deer_poses.push(Deer {
        paws: [(-5.0, 0.0), (-2.0, 0.0), (5.0, 0.0), (8.0, 0.0)],
        y: 1.0,
        tilt: 2.0,
        head: (-4.0, 15.0),
        rake: -0.8,
        glow: 1.4,
        ..still
    });
    // Correndo, em dois tempos.
    deer_poses.push(Deer {
        paws: [(-12.0, 6.0), (-8.0, 8.0), (10.0, 3.0), (13.0, 5.0)],
        y: -3.0,
        tilt: 1.5,
        head: (-4.0, 14.0),
        rake: -0.8,
        glow: 1.4,
        dust: Some((104.0, 86.0)),
        ..still
    });
    deer_poses.push(Deer {
        paws: [(6.0, 6.0), (9.0, 4.0), (-7.0, 6.0), (-4.0, 4.0)],
        y: -1.0,
        tilt: 2.0,
        head: (-4.0, 15.0),
        rake: -0.8,
        glow: 1.4,
        ..still
    });
    // Aviso do coice: o peso vai para a frente e as patas de trás se encolhem.
    deer_poses.push(Deer {
        paws: [(-3.0, 0.0), (0.0, 0.0), (-6.0, 3.0), (-3.0, 4.0)],
        y: 1.0,
        tilt: 3.0,
        head: (-3.0, 7.0),
        rake: -0.3,
        glow: 1.2,
        ..still
    });
    // Coice para trás.
    deer_poses.push(Deer {
        paws: [(-4.0, 0.0), (-1.0, 0.0), (16.0, 13.0), (20.0, 11.0)],
        y: 2.0,
        tilt: 5.0,
        head: (-5.0, 11.0),
        rake: -0.45,
        glow: 1.2,
        dust: Some((44.0, 87.0)),
        ..still
    });
    // Empina, erguendo as patas da frente: o aviso das raízes.
    deer_poses.push(Deer {
        paws: [(-6.0, 15.0), (-3.0, 12.0), (-3.0, 0.0), (0.0, 0.0)],
        y: -1.0,
        tilt: -4.0,
        head: (3.0, 1.0),
        rake: 0.4,
        glow: 1.8,
        ..still
    });
    // Bate no chão: a terra racha.
    deer_poses.push(Deer {
        paws: [(-8.0, 0.0), (-5.0, 0.0), (3.0, 0.0), (6.0, 0.0)],
        y: 3.0,
        tilt: 3.0,
        head: (-4.0, 10.0),
        rake: -0.5,
        glow: 1.8,
        dust: Some((42.0, 87.0)),
        cracks: true,
        ..still
    });
    // Tonto.
    deer_poses.push(Deer {
        paws: [(-4.0, 0.0), (4.0, 0.0), (-3.0, 0.0), (5.0, 0.0)],
        y: 4.0,
        tilt: 3.0,
        head: (-2.0, 14.0),
        rake: -0.5,
        glow: 0.5,
        dazed: true,
        ..still
    });
    let frames: Vec<Sheet> = deer_poses
        .iter()
        .enumerate()
        .map(|(i, d)| deer(d, i as f32))
        .collect();
    Sheet::grid(&frames, frames.len())
}

/// Uma galhada: a vara principal e as pontas, de baixo para cima, com a base na origem.
type Rack = [&'static [Point]; 5];
const NEAR_RACK: Rack = [
    &[(0.0, 0.0), (-4.0, -8.0), (-6.0, -16.0), (-4.0, -25.0), (0.0, -31.0)],
    &[(-4.0, -8.0), (-13.0, -12.0)],
    &[(-6.0, -16.0), (-15.0, -22.0)],
    &[(-4.0, -25.0), (-9.0, -33.0)],
    &[(0.0, -31.0), (4.0, -37.0)],
];
const FAR_RACK: Rack = [
    &[(3.0, 0.0), (9.0, -8.0), (13.0, -16.0), (13.0, -25.0), (9.0, -32.0)],
    &[(9.0, -8.0), (18.0, -11.0)],
    &[(13.0, -16.0), (22.0, -21.0)],
    &[(13.0, -25.0), (20.0, -31.0)],
    &[(9.0, -32.0), (11.0, -38.0)],
];

fn rack(out: &mut Sheet, base: Point, rake: f32, glow: f32, shape: &Rack, bone: Ramp) {
    let place = |&(x, y): &Point| {
        let (rx, ry) = turn((x * 1.15, y * 0.74), rake);
        (base.0 + rx, base.1 + ry)
    };
    let mut p = Part::of(out);
    for (k, line) in shape.iter().enumerate() {
        let points: Vec<Point> = line.iter().map(place).collect();
        let (from, to) = if k == 0 { (2.6, 1.5) } else { (1.6, 0.9) };
        p.trail(&points, from, to, bone);
    }
    p.inside();
    // Musgo agarrado nas forquilhas.
    for at in [shape[1][0], shape[2][0]] {
        p.disc(place(&at), (2.4, 1.8), MOSS, 2);
    }
    out.lay(&p);
    // Luz verde nas pontas.
    let mut p = Part::of(out);
    for line in &shape[1..] {
        let tip = place(&line[line.len() - 1]);
        p.disc(tip, (1.2 * glow + 0.4, 1.2 * glow + 0.4), JADE, 3);
    }
    out.lay(&p);
    for line in &shape[1..] {
        let (x, y) = place(&line[line.len() - 1]);
        out.dot(x.floor() as i32, y.floor() as i32, JADE.0[4]);
    }
}

fn deer(d: &Deer, phase: f32) -> Sheet {
    let part = || Part::new(BIG_W, BIG_H);
    let mut out = Sheet::new(BIG_W, BIG_H);
    let front = (58.0, 58.0 + d.y + d.tilt);
    let back = (88.0, 60.0 + d.y - d.tilt * 0.6);
    if d.cracks {
        // Rachaduras com luz verde saindo da terra.
        let mut p = part();
        for (dx, dy) in [(-16.0, 3.0), (-8.0, 6.0), (6.0, 5.0), (14.0, 2.0)] {
            p.line((46.0, 89.0), (46.0 + dx, 89.0 + dy), JADE, 2);
        }
        out.lay(&p);
    }
    if let Some((x, y)) = d.dust {
        dust(
            &mut out,
            &[(x, y, 4.0), (x + 6.0, y - 3.0, 3.2), (x - 6.0, y - 1.0, 3.0)],
        );
    }
    let leg = |out: &mut Sheet, hip: Point, paw: Point, rear: bool, ramp: Ramp| {
        let foot = (hip.0 + paw.0, HOOF - paw.1);
        let knee = (
            (hip.0 + foot.0) / 2.0 + if rear { 4.0 } else { -2.0 },
            (hip.1 + foot.1) / 2.0 - 1.0,
        );
        let mut p = part();
        p.limb(hip, if rear { 5.5 } else { 4.5 }, knee, 2.6, ramp);
        p.limb(knee, 2.4, foot, 1.8, ramp);
        p.disc((foot.0 - 0.5, foot.1 + 0.5), (2.6, 1.8), IRON, 1);
        out.lay(&p);
    };
    // Rabo, patas de longe.
    let mut p = part();
    p.ball((back.0 + 11.0, back.1 - 6.0), (3.0, 4.0), PALE);
    out.lay(&p);
    leg(&mut out, (front.0 + 3.0, front.1 + 6.0), d.paws[1], false, DARK_FUR);
    leg(&mut out, (back.0 + 2.0, back.1 + 5.0), d.paws[3], true, DARK_FUR);
    // Cabeça: base da galhada e direção do focinho.
    let (hx, hy) = (front.0 - 20.0 + d.head.0, front.1 - 19.0 + d.head.1);
    let snout = turn((-11.0, 4.0), d.rake * 0.7);
    let base = {
        let o = turn((3.0, -5.0), d.rake * 0.7);
        (hx + o.0, hy + o.1)
    };
    rack(&mut out, (base.0 + 2.0, base.1), d.rake, d.glow, &FAR_RACK, DARK_BONE);
    // Corpo com manto de musgo.
    let mut p = part();
    p.limb(front, 12.0, back, 11.0, FUR);
    p.ball((front.0 - 1.0, front.1 - 2.0), (13.0, 12.5), FUR);
    p.inside();
    p.poly(
        &[
            (front.0 - 14.0, front.1 + 6.0),
            (back.0 + 12.0, back.1 + 5.0),
            (back.0 + 12.0, back.1 + 14.0),
            (front.0 - 14.0, front.1 + 14.0),
        ],
        PALE,
        1,
    );
    out.lay(&p);
    leg(&mut out, (front.0 - 2.0, front.1 + 7.0), d.paws[0], false, FUR);
    leg(&mut out, (back.0 - 1.0, back.1 + 6.0), d.paws[2], true, FUR);
    let ridge = |t: f32| {
        let x = front.0 - 6.0 + (back.0 - front.0 + 12.0) * t;
        let top = front.1 - 14.0 + (back.1 - 11.0 - (front.1 - 14.0)) * t;
        (x, top)
    };
    let mut p = part();
    for k in 0..4 {
        let (x, top) = ridge(0.1 + k as f32 * 0.27);
        let wave = (phase * 0.7 + k as f32).sin();
        p.trail(
            &[(x, top + 3.0), (x + 0.5, top + 9.0), (x + 1.0 + wave * 0.5, top + 14.0)],
            2.2,
            0.9,
            MOSS,
        );
    }
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let (x, top) = ridge(t);
        p.ball((x, top + 2.0), (6.0 - t * 1.5, 4.2 - t), MOSS);
    }
    for (t, lean) in [(0.05, -2.0), (0.35, 1.0), (0.7, 2.5)] {
        let (x, top) = ridge(t);
        p.poly(&[(x - 2.0, top + 1.0), (x + lean, top - 6.0), (x + 2.5, top + 1.0)], LEAF, 3);
    }
    p.inside();
    for k in 0..6 {
        let (x, top) = ridge(k as f32 / 5.0 + 0.08);
        p.disc((x - 1.0, top + 0.5), (1.5, 0.9), MOSS, 4);
    }
    out.lay(&p);
    // Pescoço com barba de musgo.
    let mut p = part();
    p.limb((front.0 - 5.0, front.1 - 5.0), 8.0, (hx + 3.0, hy + 3.0), 5.0, FUR);
    for k in 0..3 {
        let t = k as f32 / 2.0;
        let x = front.0 - 9.0 + (hx + 1.0 - (front.0 - 9.0)) * t;
        let y = front.1 + 2.0 + (hy + 6.0 - (front.1 + 2.0)) * t;
        p.poly(&[(x - 3.0, y), (x + 3.0, y), (x - 0.5, y + 6.0)], MOSS, 2);
    }
    out.lay(&p);
    let mut p = part();
    p.poly(
        &[(hx + 2.0, hy - 3.0), (hx + 11.0, hy - 5.0), (hx + 5.0, hy + 1.0)],
        FUR,
        2,
    );
    p.ball((hx, hy), (7.0, 6.0), FUR);
    p.limb(
        (hx + snout.0 * 0.3, hy + snout.1 * 0.3),
        4.0,
        (hx + snout.0, hy + snout.1),
        2.8,
        FUR,
    );
    p.inside();
    p.disc((hx + snout.0 * 1.1, hy + snout.1 * 1.1), (2.2, 2.2), IRON, 1);
    out.lay(&p);
    let (x, y) = (hx.round() as i32, hy.round() as i32);
    if d.dazed {
        for (dx, dy) in [(-4, -2), (-2, 0), (-2, -2), (-4, 0), (-3, -1)] {
            out.dot(x + dx, y + dy, INK);
        }
    } else {
        out.rect(x - 4, y - 2, 3, 2, INK);
        out.dot(x - 4, y - 2, 0x74e39a);
        out.dot(x - 3, y - 2, 0xd8ffc4);
    }
    rack(&mut out, base, d.rake, d.glow, &NEAR_RACK, BONE);
    if d.dazed {
        stars(&mut out, (hx, hy - 9.0), phase);
    }
    out.outlined(INK)
}

/// As raízes do Galhada: rachadura de aviso, broto, erguidas e murchas. O pé fica em 54.
pub fn roots() -> Sheet {
    let mut frames = Vec::new();
    for step in 0..4 {
        let mut s = Sheet::new(CELL, CELL);
        if step < 2 {
            let mut p = Part::of(&s);
            for (dx, dy) in [(-17.0, 1.0), (-9.0, 4.0), (-2.0, -3.0), (7.0, 4.0), (16.0, 0.0), (10.0, -3.0)] {
                let mid = (32.0 + dx * 0.5 + 1.0, 54.0 + dy * 0.5 - 1.0);
                p.limb((32.0, 54.0), 1.3, mid, 0.9, JADE);
                p.limb(mid, 0.9, (32.0 + dx, 54.0 + dy), 0.5, JADE);
            }
            s.lay(&p);
        }
        // Base, altura e curva de cada raiz.
        let spots: &[(f32, f32, f32)] = match step {
            0 => &[],
            1 => &[(21.0, 7.0, 1.0), (29.0, 9.0, -1.0), (37.0, 8.0, 1.0), (44.0, 6.0, -1.0)],
            _ => &[
                (16.0, 22.0, 1.0),
                (24.0, 34.0, -1.0),
                (32.0, 28.0, 1.0),
                (40.0, 36.0, -1.0),
                (48.0, 20.0, 1.0),
            ],
        };
        let wood = if step == 3 { GRAY } else { WOOD };
        for &(x, high, curl) in spots {
            let inward = if x < 32.0 { 1.0 } else { -1.0 };
            let points: Vec<Point> = (0..=5)
                .map(|k| {
                    let t = k as f32 / 5.0;
                    if step == 3 {
                        // Murcha: tomba para o lado.
                        (x + inward * t * t * high * 0.5, 54.0 - high * 0.55 * (t * PI * 0.6).sin())
                    } else {
                        (x + curl * (t * PI * 0.9).sin() * high / 6.0, 54.0 - high * t)
                    }
                })
                .collect();
            let mut p = Part::of(&s);
            p.trail(&points, 3.4, 0.9, wood);
            if step >= 2 {
                // Espinhos.
                for k in [2, 3] {
                    let (px, py) = points[k];
                    p.poly(&[(px, py - 1.5), (px - curl * 4.0, py - 3.0), (px, py + 1.0)], wood, 2);
                }
            }
            p.inside();
            if step == 2 {
                let (mx, my) = points[1];
                p.disc((mx, my), (3.0, 2.2), MOSS, 2);
            }
            s.lay(&p);
            if step == 2 {
                let (tx, ty) = points[5];
                let mut p = Part::of(&s);
                p.disc((tx, ty), (1.6, 1.6), JADE, 3);
                s.lay(&p);
            }
        }
        if step >= 1 {
            // Torrões de terra em volta.
            let mut p = Part::of(&s);
            for (x, r) in [(13.0, 2.0), (26.0, 2.4), (35.0, 1.8), (51.0, 2.2)] {
                p.ball((x, 55.0), (r, r * 0.75), WOOD);
            }
            s.lay(&p);
        }
        frames.push(s.outlined(INK));
    }
    Sheet::grid(&frames, frames.len())
}

/// A flecha do Arqueiro de Ossos, apontando para a direita. 2 quadros de 32×32.
pub fn bone_arrow() -> Sheet {
    let frames: Vec<Sheet> = (0..2)
        .map(|i| {
            let flap = i as f32;
            let mut s = Sheet::new(32, 32);
            let mut p = Part::of(&s);
            p.poly(
                &[(4.0, 16.0), (8.0, 12.5 - flap), (11.5, 13.5), (8.5, 16.0)],
                MOSS,
                3,
            );
            p.poly(
                &[(4.0, 16.0), (8.0, 19.5 + flap), (11.5, 18.5), (8.5, 16.0)],
                MOSS,
                2,
            );
            p.limb((6.0, 16.0), 1.1, (22.0, 16.0), 1.1, BONE);
            p.disc((14.0, 16.0), (1.6, 1.6), BONE, 2);
            p.poly(&[(20.5, 12.5), (29.0, 16.0), (20.5, 19.5), (22.5, 16.0)], BONE, 3);
            p.inside();
            p.line((22.0, 15.0), (28.0, 16.0), BONE, 4);
            s.lay(&p);
            s.dot(27, 16, if i == 0 { 0xffffff } else { JADE.0[3] });
            s.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}
