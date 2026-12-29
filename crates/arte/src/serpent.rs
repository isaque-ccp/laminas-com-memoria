//! Murasaki, a Serpente: a cabeça em 16 direções e o que a luta dela deixa no chão. O corpo é
//! desenhado pelo jogo, anel por anel, porque muda de forma a cada passo.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, paint::*};
use crate::venom::{TOXIC, VIPER};

const HEAD: usize = 112;
const CELL: usize = 64;
const TURNS: usize = 16;
const THROAT: Ramp = Ramp([0x2a0a2c, 0x5a1440, 0x942a5c, 0xd05a84, 0xffa8bc]);
/// O verde vivo da presa e da serpente da espada.
const FANG: Ramp = Ramp([0x174a34, 0x3f9a50, 0x9cf05a, 0xe0ffa8, 0xffffff]);

#[derive(Clone, Copy, PartialEq)]
enum Face {
    Calm,
    Tongue,
    /// Boca aberta, com o pescoço recuado.
    Open,
    /// O bote.
    Bite,
    /// Verde na garganta.
    Spit,
    Stunned,
}

/// Um lugar na cabeça: quanto para a frente e quanto para o lado do meio dela.
struct Axes {
    ahead: Point,
}

impl Axes {
    fn at(&self, front: f32, side: f32) -> Point {
        let (c, s) = self.ahead;
        // Visto um pouco de frente: o que está ao longo da tela encolhe.
        (
            56.0 + c * front - s * side,
            56.0 + (s * front + c * side) * 0.90,
        )
    }

    fn around(&self, front: f32, (long, wide): Point) -> Vec<Point> {
        (0..28)
            .map(|i| i as f32 / 28.0 * TAU)
            .map(|a| self.at(front + a.cos() * long, a.sin() * wide))
            .collect()
    }
}

fn below((x, y): Point, drop: f32) -> Point {
    (x, y + drop)
}

fn head(turn: usize, face: Face) -> Sheet {
    let a = turn as f32 / TURNS as f32 * TAU;
    let on = Axes {
        ahead: (a.cos(), a.sin()),
    };
    let mut s = Sheet::new(HEAD, HEAD);
    let gape = match face {
        Face::Open | Face::Spit => 0.7,
        Face::Bite => 1.0,
        _ => 0.0,
    };

    // O capuz aberto, com dois olhos falsos.
    let hood = on.around(-17.0, (17.0, 33.0 + gape * 3.0));
    let mut p = Part::of(&s);
    let low: Vec<Point> = hood.iter().map(|at| below(*at, 4.0)).collect();
    p.poly(&low, TOXIC, 1);
    s.lay(&p);
    let mut p = Part::of(&s);
    p.lit(&hood, VIPER);
    p.inside();
    for side in [-1.0, 1.0] {
        let at = on.at(-18.0, side * 21.0);
        p.disc(at, (7.4, 6.8), VIPER, 0);
        p.disc(at, (5.8, 5.2), TOXIC, 2);
        p.disc(at, (3.8, 3.4), TOXIC, 3);
        p.limb(
            on.at(-21.0, side * 21.0),
            1.1,
            on.at(-15.0, side * 21.0),
            1.1,
            VIPER,
        );
        // Nervuras que abrem para a borda.
        for k in 0..3 {
            let wide = 9.0 + k as f32 * 8.0;
            p.line(
                on.at(-6.0, side * 7.0),
                on.at(-34.0, side * wide),
                VIPER,
                if k == 1 { 3 } else { 1 },
            );
        }
    }
    s.lay(&p);

    if face == Face::Tongue {
        let mut p = Part::of(&s);
        p.limb(on.at(20.0, 0.0), 1.4, on.at(36.0, 0.0), 1.0, THROAT);
        for side in [-1.0, 1.0] {
            p.limb(on.at(36.0, 0.0), 1.0, on.at(43.0, side * 5.0), 0.8, THROAT);
        }
        s.lay(&p);
    }
    // A mandíbula verde aparece embaixo, e avança quando a boca abre.
    let mut p = Part::of(&s);
    let chin = 21.0 + gape * 12.0;
    let drop = 4.0 + gape * 2.0;
    for side in [-1.0, 1.0] {
        let wide = 1.0 + gape * 0.35;
        p.limb(
            below(on.at(-4.0, side * 9.0 * wide), drop),
            9.0,
            below(on.at(chin, side * 3.4 * wide), drop),
            5.6,
            TOXIC,
        );
    }
    p.limb(
        below(on.at(-2.0, 0.0), drop),
        10.0,
        below(on.at(chin, 0.0), drop),
        6.0,
        TOXIC,
    );
    s.lay(&p);
    if gape > 0.0 {
        let mut p = Part::of(&s);
        let deep = on.around(13.0 + gape * 4.0, (13.0 + gape * 7.0, 8.6 + gape * 2.0));
        let deep: Vec<Point> = deep.into_iter().map(|at| below(at, 2.0)).collect();
        p.poly(&deep, THROAT, 1);
        p.inside();
        let glow = below(on.at(17.0 + gape * 5.0, 0.0), 2.0);
        if face == Face::Spit {
            p.disc(glow, (9.0, 8.4), TOXIC, 2);
            p.disc(glow, (6.6, 6.0), TOXIC, 3);
            p.disc(glow, (4.0, 3.6), TOXIC, 4);
        } else {
            p.disc(glow, (5.0, 4.6), THROAT, 0);
        }
        s.lay(&p);
        // Duas presas pequenas embaixo.
        for side in [-1.0, 1.0] {
            fang(&mut s, &on, (chin - 1.0, side * 7.0), -9.0, 2.0);
        }
    }

    // O crânio: bochechas largas e focinho curto, que recua ao abrir a boca.
    let snout = 21.0 - gape * 11.0;
    let mut p = Part::of(&s);
    for side in [-1.0, 1.0] {
        p.limb(
            on.at(-13.0, side * 9.0),
            9.6,
            on.at(-2.0, side * 9.6),
            9.6,
            PURPLE,
        );
        p.limb(
            on.at(-2.0, side * 8.0),
            9.4,
            on.at(snout, side * 3.0),
            6.2,
            PURPLE,
        );
    }
    p.limb(on.at(-12.0, 0.0), 12.0, on.at(snout, 0.0), 7.0, PURPLE);
    p.inside();
    // Placas claras no alto da cabeça e uma linha no meio.
    for (front, long, wide) in [
        (-11.0, 6.0, 5.6),
        (-1.0, 5.4, 4.6),
        (8.0 - gape * 3.0, 4.0, 3.2),
    ] {
        let plate = [
            on.at(front - long, 0.0),
            on.at(front, -wide),
            on.at(front + long, 0.0),
            on.at(front, wide),
        ];
        p.poly(&plate, PURPLE, 3);
        p.line(plate[0], plate[1], PURPLE, 4);
        p.line(plate[1], plate[2], PURPLE, 4);
        p.line(plate[2], plate[3], PURPLE, 1);
        p.line(plate[3], plate[0], PURPLE, 1);
    }
    for side in [-1.0, 1.0] {
        for k in 0..3 {
            let at = on.at(-15.0 + k as f32 * 4.4, side * (13.0 - k as f32 * 0.6));
            p.disc(at, (1.5, 1.4), PURPLE, 1);
        }
        p.disc(on.at(snout + 3.0, side * 3.0), (1.3, 1.2), VIPER, 0);
    }
    s.lay(&p);
    if gape > 0.0 {
        for side in [-1.0, 1.0] {
            let long = 13.0 + gape * 5.0;
            fang(&mut s, &on, (snout + 1.0, side * 6.4), long, 3.0);
        }
    }

    for side in [-1.0, 1.0] {
        let eye = on.at(5.0 - gape * 4.0, side * 11.0);
        let mut p = Part::of(&s);
        if face == Face::Stunned {
            p.disc(eye, (4.6, 4.2), VIPER, 1);
            p.line(
                (eye.0 - 2.5, eye.1 - 2.5),
                (eye.0 + 2.5, eye.1 + 2.5),
                BONE,
                3,
            );
            p.line(
                (eye.0 + 2.5, eye.1 - 2.5),
                (eye.0 - 2.5, eye.1 + 2.5),
                BONE,
                3,
            );
            s.lay(&p);
            continue;
        }
        p.disc(eye, (5.0, 4.6), TOXIC, 2);
        p.disc(eye, (3.8, 3.4), TOXIC, 4);
        p.inside();
        p.limb(
            on.at(1.5 - gape * 4.0, side * 11.0),
            0.9,
            on.at(8.5 - gape * 4.0, side * 11.0),
            0.9,
            VIPER,
        );
        s.lay(&p);
        // Sobrancelha pesada, que dá o olhar bravo.
        let mut p = Part::of(&s);
        p.limb(
            on.at(-2.0 - gape * 4.0, side * 10.4),
            2.4,
            on.at(10.0 - gape * 4.0, side * 6.4),
            1.4,
            VIPER,
        );
        s.lay(&p);
    }
    s.outlined(INK)
}

/// Uma presa que nasce em `root` e aponta `long` pixels para a frente.
fn fang(s: &mut Sheet, on: &Axes, (front, side): Point, long: f32, wide: f32) {
    let bend = side.signum() * 1.6;
    let mut p = Part::of(s);
    p.poly(
        &[
            on.at(front, side - wide),
            on.at(front, side + wide),
            on.at(front + long * 0.6, side + wide * 0.5 - bend),
            on.at(front + long, side - bend * 1.6),
            on.at(front + long * 0.6, side - wide * 0.5 - bend),
        ],
        BONE,
        3,
    );
    s.lay(&p);
}

/// A cabeça, em quadros de 112×112: 16 direções por linha, da direita e no sentido do relógio. Uma
/// linha por pose: calma, com a língua, boca aberta, bote, cuspe e atordoada.
pub fn murasaki() -> Sheet {
    let faces = [
        Face::Calm,
        Face::Tongue,
        Face::Open,
        Face::Bite,
        Face::Spit,
        Face::Stunned,
    ];
    let frames: Vec<Sheet> = faces
        .into_iter()
        .flat_map(|face| (0..TURNS).map(move |turn| head(turn, face)))
        .collect();
    Sheet::grid(&frames, TURNS)
}

/// Folha de lótus na água, com a flor aberta ou cortada. `sway` mexe as pétalas.
fn lotus(open: bool, sway: f32) -> Sheet {
    let mut s = Sheet::new(CELL, CELL);
    let mut p = Part::of(&s);
    p.disc((32.0, 45.0), (22.0, 10.5), LEAF, 1);
    p.disc((32.0, 44.0), (20.5, 9.2), LEAF, 2);
    p.inside();
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + 0.3;
        p.line(
            (32.0, 44.0),
            (32.0 + a.cos() * 21.0, 44.0 + a.sin() * 9.6),
            LEAF,
            if k % 2 == 0 { 3 } else { 1 },
        );
    }
    s.lay(&p);
    if !open {
        // Sobra o talo com um botão fechado.
        let mut p = Part::of(&s);
        p.limb((32.0, 44.0), 1.8, (33.0, 34.0), 1.4, LEAF);
        s.lay(&p);
        let mut p = Part::of(&s);
        p.poly(&[(29.0, 34.0), (37.0, 34.0), (33.5, 24.0)], PINK, 1);
        p.ball((33.0, 34.0), (4.0, 3.4), PINK);
        s.lay(&p);
        return s.outlined(INK);
    }
    // Três coroas de pétalas, de trás para a frente.
    for (count, long, wide, lift, tone) in [
        (7, 21.0, 5.0, 2.0, 1),
        (6, 16.0, 4.6, 5.0, 2),
        (4, 10.5, 4.0, 8.0, 3),
    ] {
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let a = PI + t * PI + (sway * 0.06) * (t - 0.5);
            let foot = (32.0 + a.cos() * 4.0, 44.0 - lift * 0.5);
            let tip = (
                32.0 + a.cos() * long + sway,
                43.0 + a.sin() * long * 0.95 - lift * 0.3,
            );
            let side = (-(tip.1 - foot.1), tip.0 - foot.0);
            let size = side.0.hypot(side.1).max(0.1);
            let side = (side.0 / size * wide, side.1 / size * wide);
            let mid = ((foot.0 + tip.0) / 2.0, (foot.1 + tip.1) / 2.0);
            let mut p = Part::of(&s);
            p.poly(
                &[
                    foot,
                    (mid.0 - side.0, mid.1 - side.1),
                    tip,
                    (mid.0 + side.0, mid.1 + side.1),
                ],
                PINK,
                tone,
            );
            p.inside();
            p.line(mid, tip, PINK, 4);
            s.lay(&p);
        }
    }
    let mut p = Part::of(&s);
    p.ball((32.0, 40.0), (5.4, 4.0), GOLD);
    s.lay(&p);
    s.outlined(INK)
}

/// O buraco por onde ela entra: escamas quebradas em volta do escuro.
fn hole() -> Sheet {
    let mut s = Sheet::new(CELL, CELL);
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU + chance(k, 3) * 0.3;
        let (x, y) = (32.0 + a.cos() * 24.0, 34.0 + a.sin() * 15.0);
        let r = 4.0 + chance(k, 4) * 3.0;
        let mut p = Part::of(&s);
        p.lit(
            &[
                (x - r, y + r * 0.5),
                (x - r * 0.4, y - r),
                (x + r * 0.8, y - r * 0.6),
                (x + r, y + r * 0.6),
            ],
            VIPER,
        );
        s.lay(&p);
    }
    let mut p = Part::of(&s);
    p.disc((32.0, 34.0), (23.0, 14.0), VIPER, 0);
    p.inside();
    p.disc((32.0, 40.0), (17.0, 9.0), TOXIC, 0);
    s.lay(&p);
    s.outlined(INK)
}

/// Uma poça verde que borbulha, em quatro passos.
fn puddle(step: i32) -> Sheet {
    let mut s = Sheet::new(CELL, CELL);
    let blobs: Vec<(f32, f32, f32)> = (0..9)
        .map(|k| {
            let a = k as f32 / 9.0 * TAU;
            let r = 7.0 + chance(k, 21) * 4.0;
            (32.0 + a.cos() * 19.0, 32.0 + a.sin() * 18.0, r)
        })
        .chain([(32.0, 32.0, 22.0)])
        .collect();
    for (grow, tone) in [(0.0, 1), (-2.2, 2)] {
        let mut p = Part::of(&s);
        for (x, y, r) in &blobs {
            p.disc((*x, *y), (r + grow, r + grow), TOXIC, tone);
        }
        s.lay_soft(&p);
    }
    let mut p = Part::of(&s);
    let slide = step as f32 * 1.4;
    for (x, y, rx) in [(23.0, 19.0, 7.0), (42.0, 28.0, 5.0), (26.0, 42.0, 6.0)] {
        p.disc((x + slide, y), (rx, 1.6), TOXIC, 3);
        p.disc((x - 1.0 + slide, y - 0.4), (rx * 0.4, 0.9), TOXIC, 4);
    }
    // Uma mancha roxa boia no meio.
    p.disc((37.0 - slide, 38.0), (6.0, 2.0), PURPLE, 2);
    p.disc((36.0 - slide, 37.6), (3.0, 1.0), PURPLE, 3);
    s.lay_soft(&p);
    for (k, (x, y, r)) in [(20.0, 31.0, 4.2), (40.0, 20.0, 3.6), (34.0, 47.0, 3.8)]
        .into_iter()
        .enumerate()
    {
        let t = ((step + k as i32) % 4) as f32 / 3.0;
        let r = r * (0.5 + t * 0.5);
        let mut p = Part::of(&s);
        p.ball((x, y - t * 3.0), (r, r), TOXIC);
        s.lay(&p);
    }
    s.outlined(TOXIC.0[0])
}

/// A Presa viva: a lâmina vira uma serpente que ondula para a direita.
fn living(step: usize) -> Sheet {
    let mut s = Sheet::new(CELL, CELL);
    let phase = step as f32 / 4.0 * TAU;
    let body: Vec<Point> = (0..=14)
        .map(|i| i as f32 / 14.0)
        .map(|t| {
            let sway = (t * 7.0 + phase).sin() * 7.0 * (1.0 - t * 0.55);
            (6.0 + t * 38.0, 32.0 + sway)
        })
        .collect();
    let mut p = Part::of(&s);
    p.trail(&body, 1.4, 4.6, FANG);
    s.lay(&p);
    let (x, y) = body[14];
    let mut p = Part::of(&s);
    p.ball((x + 4.0, y), (8.0, 6.0), FANG);
    p.poly(
        &[(x + 6.0, y - 5.5), (x + 17.0, y - 1.5), (x + 6.0, y + 0.5)],
        FANG,
        3,
    );
    p.poly(
        &[(x + 6.0, y + 5.5), (x + 15.0, y + 3.0), (x + 6.0, y + 0.5)],
        FANG,
        2,
    );
    p.inside();
    p.disc((x + 5.0, y - 2.6), (1.8, 1.6), VIPER, 0);
    s.lay(&p);
    s.outlined(INK)
}

/// Quadros de 64×64: a lótus em dois balanços e cortada, o buraco, quatro da poça e quatro da Presa
/// viva.
pub fn serpent() -> Sheet {
    let mut frames = vec![
        lotus(true, -0.8),
        lotus(true, 0.8),
        lotus(false, 0.0),
        hole(),
    ];
    frames.extend((0..4).map(puddle));
    frames.extend((0..4).map(living));
    Sheet::grid(&frames, 4)
}

/// A Presa: um dente comprido e curvo, com um sulco de veneno, preso a um cabo de escamas.
pub fn sword() -> Sheet {
    let mut out = Sheet::new(80, 32);
    let curve = |t: f32| 16.0 + 4.6 * t * t - 3.2 * t;
    let edge = |half: f32| {
        (0..=14).map(move |i| i as f32 / 14.0).map(move |t| {
            let thin = 1.0 - t.powi(2);
            (22.0 + 47.0 * t, curve(t) + half * thin)
        })
    };
    let mut p = Part::of(&out);
    let shape: Vec<Point> = edge(-3.2)
        .chain(edge(3.2).collect::<Vec<_>>().into_iter().rev())
        .collect();
    p.poly(&shape, BONE, 2);
    p.inside();
    for i in 0..=47 {
        let t = i as f32 / 47.0;
        let y = curve(t);
        p.px(22 + i, (y - 2.0 * (1.0 - t)) as i32, BONE, 4);
        p.px(22 + i, y as i32, TOXIC, if i % 7 < 4 { 3 } else { 2 });
        p.px(22 + i, (y + 1.0) as i32, TOXIC, 2);
        p.px(22 + i, (y + 2.4 * (1.0 - t)) as i32, BONE, 1);
    }
    out.lay(&p);
    let mut p = Part::of(&out);
    p.limb((7.0, 17.0), 2.0, (20.0, 16.0), 2.0, VIPER);
    p.inside();
    for x in [9, 12, 15, 18] {
        p.line((x as f32, 14.0), (x as f32 + 1.0, 18.5), VIPER, 4);
    }
    out.lay(&p);
    // A guarda é a boca de uma cobra que morde a lâmina.
    let mut p = Part::of(&out);
    p.poly(
        &[(17.0, 15.0), (22.0, 8.0), (30.0, 10.5), (24.0, 14.5)],
        PURPLE,
        3,
    );
    p.poly(
        &[(17.0, 17.0), (22.0, 24.0), (30.0, 21.5), (24.0, 17.5)],
        PURPLE,
        2,
    );
    p.ball((19.0, 16.0), (3.4, 4.6), PURPLE);
    p.disc((20.5, 13.2), (1.2, 1.2), TOXIC, 4);
    out.lay(&p);
    let mut p = Part::of(&out);
    p.ball((5.6, 17.0), (2.4, 2.4), TOXIC);
    out.lay(&p);
    out.outlined(INK)
}
