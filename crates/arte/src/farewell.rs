//! Os quadros da queda dos chefes: Bragar queima até virar cinzas e Akane se desfaz em pétalas.

use std::f32::consts::{PI, TAU};

use crate::crimson::{LADY_H, LADY_W, Lady, lady};
use crate::foes::{BIG, Lord, Shows, lord};
use crate::ink::{INK, Part, Point, Sheet, chance, paint::*};

/// Quantos quadros cada corpo leva para sumir.
const STEPS: usize = 7;

/// Colunas: ferido, ajoelhado, cabeça baixa, 7 queimando, as cinzas e a espada sozinha.
pub fn bragar() -> Sheet {
    let hurt = Lord {
        down: 9.0,
        lean: 5.0,
        feet: [(-17.0, 0.0), (17.0, 0.0)],
        hands: [(44.0, 112.0), (98.0, 96.0)],
        angle: 0.74 * PI,
        wind: 2.0,
        mouth: true,
        dazed: false,
        shows: Shows::All,
    };
    // A espada fincada no chão segura o peso dele.
    let kneel = Lord {
        down: 25.0,
        lean: -3.0,
        feet: [(-20.0, 0.0), (22.0, 0.0)],
        hands: [(54.0, 88.0), (112.0, 128.0)],
        angle: 0.5 * PI,
        wind: 0.5,
        ..hurt
    };
    let bowed = Lord {
        down: 30.0,
        lean: -7.0,
        mouth: false,
        dazed: true,
        ..kneel
    };
    let body = lord(&Lord {
        shows: Shows::Body,
        ..bowed
    });
    let mut frames = vec![lord(&hurt), lord(&kneel), lord(&bowed)];
    let ash = ashes();
    for step in 1..=STEPS {
        let gone = step as f32 / STEPS as f32;
        let mut out = Sheet::new(BIG, BIG);
        // O monte de cinzas cresce por baixo enquanto o corpo some.
        let low = ((1.0 - gone) * 24.0) as i32;
        out.paste(&ash, 0, low);
        for y in 147..BIG as i32 {
            for x in 0..BIG as i32 {
                out.pixels[y as usize * BIG + x as usize] = [0; 4];
            }
        }
        // Queima de cima para baixo.
        let burnt = burn(&body, gone, 2, |_, v| v, &FIRE);
        out.paste(&burnt, 0, 0);
        frames.push(out);
    }
    frames.push(ash);
    frames.push(lord(&Lord {
        shows: Shows::Sword,
        ..bowed
    }));
    Sheet::grid(&frames, 4)
}

/// As cores da beira que some, da mais nova à mais velha.
const FIRE: [u32; 5] = [0xfff8d2, 0xffd36a, 0xff8148, 0xa82438, 0x3a2c50];
const PETALS: [u32; 5] = [0xffd0dc, 0xff7a92, 0xe23c56, 0xb92340, 0x7a1534];

/// Some com o desenho aos poucos. `when` diz, de 0 a 1, a ordem em que cada ponto do corpo vai.
fn burn(
    body: &Sheet,
    gone: f32,
    grain: i32,
    when: impl Fn(f32, f32) -> f32,
    rim: &[u32; 5],
) -> Sheet {
    let (w, h) = (body.w as i32, body.h as i32);
    let full: Vec<(i32, i32)> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|&(x, y)| body.full(x, y))
        .collect();
    let span = |of: fn(&(i32, i32)) -> i32| {
        let all = full.iter().map(of);
        (all.clone().min().unwrap() as f32, all.max().unwrap() as f32)
    };
    let ((x0, x1), (y0, y1)) = (span(|p| p.0), span(|p| p.1));
    let mut out = Sheet::new(body.w, body.h);
    for (x, y) in full {
        let (u, v) = ((x as f32 - x0) / (x1 - x0), (y as f32 - y0) / (y1 - y0));
        let rough = chance(x / grain + 71, y / grain - 13);
        let order = when(u, v) * 0.70 + rough * 0.20;
        // Quanto tempo faz que o fogo passou por aqui.
        let age = gone - order;
        if age < 0.0 {
            out.put(x, y, body.get(x, y));
        } else if age < 0.10 {
            out.dot(x, y, rim[(age / 0.10 * 5.0) as usize % 5]);
        }
    }
    out
}

/// Um monte de cinzas com a lua dourada do elmo por cima.
fn ashes() -> Sheet {
    let mut out = Sheet::new(BIG, BIG);
    let mut p = Part::new(BIG, BIG);
    p.poly_by(
        &[
            (58.0, 146.0),
            (66.0, 138.0),
            (78.0, 135.0),
            (87.0, 128.0),
            (98.0, 127.0),
            (108.0, 133.0),
            (121.0, 137.0),
            (132.0, 146.0),
        ],
        GRAY,
        |u, v| {
            if v > 0.8 || u > 0.82 {
                1
            } else if v < 0.3 && u < 0.6 {
                3
            } else {
                2
            }
        },
    );
    p.inside();
    for k in 0..46 {
        let x = 60 + (chance(k, 3) * 70.0) as i32;
        let y = 128 + (chance(k, 9) * 18.0) as i32;
        // Brasas que ainda não apagaram.
        let (ramp, tone) = if k % 4 == 0 { (FLAME, 3) } else { (GRAY, 4) };
        p.px(x, y, ramp, tone);
    }
    out.lay(&p);
    // Um pedaço da armadura e a lua, meio enterrados.
    let mut p = Part::new(BIG, BIG);
    p.poly(
        &[
            (108.0, 134.0),
            (119.0, 131.0),
            (124.0, 140.0),
            (110.0, 143.0),
        ],
        RED,
        2,
    );
    p.inside();
    p.line((109.0, 138.0), (122.0, 135.0), RED, 0);
    p.line((112.0, 134.0), (114.0, 142.0), GOLDEN, 2);
    out.lay(&p);
    let mut p = Part::new(BIG, BIG);
    let horn = |side: f32| -> Vec<Point> {
        [
            (0.0, 10.0),
            (11.0, 5.0),
            (19.0, -14.0),
            (15.0, 6.0),
            (6.0, 14.0),
        ]
        .iter()
        .map(|(x, y)| (88.0 + side * x + y * 0.25, 126.0 + y - side * x * 0.22))
        .collect()
    };
    p.poly(&horn(-1.0), GOLDEN, 2);
    p.poly(&horn(1.0), GOLDEN, 2);
    p.ball((90.0, 136.0), (5.0, 5.0), GOLDEN);
    p.inside();
    p.disc((90.0, 136.0), (2.6, 2.6), RED, 3);
    out.lay(&p);
    out.outlined(INK)
}

/// Colunas: de braços abertos, 7 se desfazendo, a flor em 2 inclinações e a flor no chão.
pub fn akane() -> Sheet {
    let pose = Lady {
        down: 0.0,
        lean: 2.0,
        hands: [(-25.0, 45.0), (26.0, 45.0)],
        wind: 0.5,
        blade: None,
        orb: 0.0,
        eyes_shut: true,
        mouth: false,
        kneeling: false,
    };
    let body = lady(&pose);
    let mut frames = vec![body.clone()];
    for step in 1..=STEPS {
        let gone = step as f32 / STEPS as f32;
        // Vai das barras da roupa para o rosto, com as mangas antes do peito.
        let when = |u: f32, v: f32| (1.0 - v) * 0.8 + (0.5 - (u - 0.5).abs()) * 0.4;
        frames.push(burn(&body, gone, 4, when, &PETALS));
    }
    for tilt in [-0.5, 0.5] {
        let mut out = Sheet::new(LADY_W, LADY_H);
        camellia(&mut out, (64.0, 48.0), 1.0, tilt);
        frames.push(out.outlined(INK));
    }
    // No chão, com duas pétalas soltas.
    let mut out = Sheet::new(LADY_W, LADY_H);
    for (x, y) in [(50.0, 88.0), (77.0, 86.0), (72.0, 91.0)] {
        let mut p = Part::new(LADY_W, LADY_H);
        p.ball((x, y), (3.0, 1.8), RED);
        out.lay(&p);
    }
    camellia(&mut out, (63.0, 84.0), 0.72, 0.2);
    frames.push(out.outlined(INK));
    frames.push(Sheet::new(LADY_W, LADY_H));
    Sheet::grid(&frames, 4)
}

/// A camélia do cabelo, vista de perto. `flat` achata a flor.
fn camellia(out: &mut Sheet, (x, y): Point, flat: f32, tilt: f32) {
    let mut p = Part::new(LADY_W, LADY_H);
    for (dx, dy) in [(-7.0, 3.0), (7.0, 4.0)] {
        p.ball((x + dx, y + dy * flat + 1.0), (4.0, 2.2), LEAF);
    }
    out.lay(&p);
    for (count, far, size) in [(6, 5.2, 4.2), (5, 2.4, 3.2)] {
        for k in 0..count {
            let a = k as f32 * TAU / count as f32 + tilt;
            let mut p = Part::new(LADY_W, LADY_H);
            p.ball(
                (x + a.cos() * far, y + a.sin() * far * flat),
                (size, size * flat),
                RED,
            );
            out.lay(&p);
        }
    }
    let mut p = Part::new(LADY_W, LADY_H);
    p.ball((x, y), (2.2, 2.0 * flat), GOLDEN);
    out.lay(&p);
}
