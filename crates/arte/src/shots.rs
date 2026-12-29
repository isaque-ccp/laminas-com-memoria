//! Projéteis e efeitos das novas armas e skills, em quadros de 64×64 (uma faixa de 25 quadros).
//! Ordem fixa:
//!  0: flecha (Fim de Tarde)
//!  1: flecha carregada (Fim de Tarde / Tiro Recuado)
//!  2: orbe pequeno (Vela de Osso)
//!  3: orbe grande (Vela de Osso)
//!  4..8: adaga arremessada girando em 4 quadros (Duas Irmãs)
//!  8: kunai (Kunai)
//!  9..13: bola de fogo em 4 quadros (Bola de Fogo)
//! 13..17: cristais de gelo crescendo em 4 quadros (Prisão de Gelo)
//! 17..21: palma de vento em 4 quadros (Palma de Vento)
//! 21..25: impacto de punho em 4 quadros (Mãos Vazias / Cem Punhos)

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::hands::{Wraps, fist, palm};
use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const CELL: usize = 64;
const FROST: Ramp = Ramp([0x18346e, 0x2f6ec4, 0x66b8f2, 0xb8ecff, 0xffffff]);
const WIND: Ramp = Ramp([0x154a5c, 0x2890a8, 0x66d4e0, 0xbcf8ff, 0xffffff]);
const ARCANE: Ramp = Ramp([0x3a2068, 0x7b4ad4, 0xc298ff, 0xf2e4ff, 0xffffff]);

pub fn shots() -> Sheet {
    let mut frames = Vec::with_capacity(25);
    frames.push(arrow());
    frames.push(charged_arrow());
    frames.push(small_orb());
    frames.push(big_orb());
    for step in 0..4 {
        frames.push(thrown_dagger(step));
    }
    frames.push(kunai());
    for step in 0..4 {
        frames.push(fireball(step));
    }
    for step in 0..4 {
        frames.push(ice_crystals(step));
    }
    for step in 0..4 {
        frames.push(wind_palm(step));
    }
    for step in 0..4 {
        frames.push(fist_impact(step));
    }
    Sheet::grid(&frames, frames.len())
}

fn cell() -> Sheet {
    Sheet::new(CELL, CELL)
}

fn rotate((x, y): Point, angle: f32) -> Point {
    let (s, c) = angle.sin_cos();
    let (dx, dy) = (x - 32.0, y - 32.0);
    (32.0 + dx * c - dy * s, 32.0 + dx * s + dy * c)
}

/// 0: Flecha simples apontando para a direita, centrada em (32, 32).
fn arrow() -> Sheet {
    let mut s = cell();
    let mut p = Part::of(&s);
    p.poly(
        &[(12.0, 32.0), (19.5, 26.6), (23.5, 28.6), (17.5, 32.0)],
        AUTUMN,
        3,
    );
    p.poly(
        &[(12.0, 32.0), (19.5, 37.4), (23.5, 35.4), (17.5, 32.0)],
        AUTUMN,
        2,
    );
    p.limb((14.5, 32.0), 1.5, (43.0, 32.0), 1.5, WOOD);
    p.poly(
        &[(39.5, 27.0), (53.0, 32.0), (39.5, 37.0), (42.8, 32.0)],
        STEEL,
        3,
    );
    p.inside();
    p.line((40.5, 30.8), (51.5, 32.0), STEEL, 4);
    s.lay(&p);
    s.dot(50, 32, 0xffffff);
    s.outlined(INK)
}

/// 1: Flecha carregada no brilho: mais comprida, dourada-celeste, com cone de ar rompido.
fn charged_arrow() -> Sheet {
    let mut s = cell();
    let mut aura = Part::of(&s);
    aura.trail(&[(7.0, 32.0), (24.0, 32.0), (44.0, 32.0)], 1.0, 3.2, WISP);
    aura.trail(&[(27.0, 21.8), (38.0, 26.2), (47.0, 30.2)], 0.9, 2.0, WISP);
    aura.trail(&[(27.0, 42.2), (38.0, 37.8), (47.0, 33.8)], 0.9, 2.0, WISP);
    aura.trail(&[(14.0, 25.8), (24.0, 28.6)], 0.8, 1.3, GOLD);
    aura.trail(&[(14.0, 38.2), (24.0, 35.4)], 0.8, 1.3, GOLD);
    s.lay(&aura);

    let mut p = Part::of(&s);
    p.poly(
        &[(9.5, 32.0), (19.0, 25.8), (22.5, 28.6), (15.0, 32.0)],
        EMBER,
        3,
    );
    p.poly(
        &[(9.5, 32.0), (19.0, 38.2), (22.5, 35.4), (15.0, 32.0)],
        EMBER,
        2,
    );
    p.limb((12.0, 32.0), 1.8, (46.5, 32.0), 1.9, GOLD);
    p.poly(
        &[(40.0, 25.4), (58.0, 32.0), (40.0, 38.6), (44.2, 32.0)],
        WISP,
        4,
    );
    p.inside();
    p.line((18.0, 32.0), (56.0, 32.0), GOLD, 4);
    s.lay(&p);

    for (x, y) in [(55, 32), (52, 32), (48, 32), (44, 32)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// 2: Orbe pequeno da Vela de Osso: esfera de chama-osso com fiapo sinuoso atrás.
fn small_orb() -> Sheet {
    let mut s = cell();
    let mut wisp = Part::of(&s);
    wisp.trail(
        &[(14.5, 33.5), (20.5, 30.2), (26.5, 31.4), (31.0, 32.0)],
        0.9,
        2.8,
        ARCANE,
    );
    wisp.trail(&[(18.5, 26.8), (24.5, 27.6), (29.5, 29.8)], 0.8, 1.8, EMBER);
    wisp.ball((16.5, 38.0), (1.4, 1.4), EMBER);
    s.lay(&wisp);

    let mut orb = Part::of(&s);
    orb.ball((34.5, 32.0), (8.2, 8.2), EMBER);
    orb.inside();
    orb.disc((35.2, 31.4), (5.6, 5.6), EMBER, 3);
    orb.disc((35.8, 30.8), (3.2, 3.2), BONE, 4);
    s.lay(&orb);

    s.dot(35, 30, 0xffffff);
    s.dot(36, 31, 0xffffff);
    s.outlined(INK)
}

/// 3: Orbe grande carregado da Vela de Osso: vórtice arcano-brasa espiralando em volta do núcleo.
fn big_orb() -> Sheet {
    let mut s = cell();
    let mut swirl = Part::of(&s);
    for k in 0..3 {
        let base = k as f32 * TAU / 3.0 - 0.3;
        let pts: Vec<Point> = (0..=9)
            .map(|i| {
                let t = i as f32 / 9.0;
                let a = base + t * 1.65;
                let r = 10.5 + t * 11.5;
                (32.0 + a.cos() * r, 32.0 + a.sin() * r)
            })
            .collect();
        let ramp = if k == 1 { EMBER } else { ARCANE };
        swirl.trail(&pts, 4.2, 1.1, ramp);
    }
    swirl.ball((14.0, 21.0), (1.9, 1.9), EMBER);
    swirl.ball((50.0, 42.0), (1.9, 1.9), ARCANE);
    swirl.ball((46.0, 16.0), (1.6, 1.6), EMBER);
    s.lay(&swirl);

    let mut core = Part::of(&s);
    core.ball((32.0, 32.0), (14.0, 14.0), ARCANE);
    core.inside();
    core.disc((32.0, 32.0), (11.2, 11.2), EMBER, 2);
    core.disc((32.0, 31.4), (8.2, 8.2), EMBER, 3);
    core.disc((31.2, 30.6), (4.8, 4.8), BONE, 4);
    s.lay(&core);

    for (x, y) in [(30, 30), (31, 30), (32, 30), (31, 31), (32, 31)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// 4..8: Adaga curva girando no ar (4 fases de 90° com único arco limpo de velocidade na ponta).
fn thrown_dagger(step: usize) -> Sheet {
    let mut s = cell();
    let angle = step as f32 * FRAC_PI_2;

    let mut dagger = Part::of(&s);
    let blade_raw: [Point; 7] = [
        (31.0, 29.0),
        (41.0, 27.6),
        (52.0, 25.2),
        (48.8, 31.5),
        (40.0, 33.8),
        (31.0, 34.4),
        (29.5, 32.0),
    ];
    let blade: Vec<Point> = blade_raw.into_iter().map(|pt| rotate(pt, angle)).collect();
    dagger.poly(&blade, STEEL, 2);
    dagger.inside();
    let edge_raw: [Point; 4] = [(31.5, 29.4), (41.5, 28.0), (51.5, 25.6), (41.0, 31.4)];
    let edge: Vec<Point> = edge_raw.into_iter().map(|pt| rotate(pt, angle)).collect();
    dagger.poly(&edge, STEEL, 4);
    s.lay(&dagger);

    let mut hilt = Part::of(&s);
    hilt.limb(
        rotate((18.5, 32.0), angle),
        2.0,
        rotate((29.5, 32.0), angle),
        2.1,
        NAVY,
    );
    hilt.limb(
        rotate((30.2, 26.2), angle),
        1.8,
        rotate((30.2, 37.8), angle),
        1.8,
        GOLD,
    );
    hilt.ball(rotate((17.0, 32.0), angle), (2.3, 2.3), GOLD);
    s.lay(&hilt);

    let tip = rotate((50.0, 26.2), angle);
    s.dot(tip.0 as i32, tip.1 as i32, 0xffffff);
    let mut s = s.outlined(INK);

    // Único arco fino acompanhando o rastro da ponta da lâmina.
    let mut smear = Part::of(&s);
    let arc_pts: Vec<Point> = (0..=11)
        .map(|i| {
            let a = angle - 2.35 + i as f32 * 0.20;
            (32.0 + a.cos() * 21.0, 32.0 + a.sin() * 21.0)
        })
        .collect();
    smear.trail(&arc_pts, 0.5, 2.0, WISP);
    s.lay_soft(&smear);
    s.outlined(BLUE.0[0])
}

/// 8: Kunai voando para a direita com argola e fita vermelha ondulando.
fn kunai() -> Sheet {
    let mut s = cell();
    let mut tail = Part::of(&s);
    tail.trail(
        &[(8.0, 33.0), (11.5, 29.4), (15.5, 33.2), (19.0, 32.0)],
        1.3,
        1.7,
        RED,
    );
    s.lay(&tail);

    let mut hilt = Part::of(&s);
    hilt.ball((19.5, 32.0), (4.2, 4.2), STEEL);
    hilt.inside();
    hilt.disc((19.5, 32.0), (1.8, 1.8), NIGHT, 0);
    s.lay(&hilt);

    let mut grip = Part::of(&s);
    grip.limb((22.8, 32.0), 2.0, (31.5, 32.0), 2.1, IRON);
    s.lay(&grip);

    let mut blade = Part::of(&s);
    blade.poly(
        &[
            (30.5, 29.8),
            (37.5, 25.0),
            (54.5, 32.0),
            (37.5, 39.0),
            (30.5, 34.2),
        ],
        STEEL,
        2,
    );
    blade.inside();
    blade.poly(
        &[(30.5, 29.8), (37.5, 25.0), (54.5, 32.0), (30.5, 32.0)],
        STEEL,
        4,
    );
    blade.line((32.0, 32.0), (52.0, 32.0), IRON, 1);
    s.lay(&blade);

    s.dot(52, 32, 0xffffff);
    s.dot(50, 31, 0xffffff);
    s.outlined(INK)
}

/// 9..13: Bola de fogo com línguas fundidas à esfera em 4 quadros animados.
fn fireball(step: usize) -> Sheet {
    let mut s = cell();
    let phase = step as f32 * FRAC_PI_2;
    let s1 = phase.sin();
    let s2 = phase.cos();

    let mut fire = Part::of(&s);
    fire.trail(
        &[
            (9.0 + s2 * 2.0, 32.0 + s1 * 2.5),
            (18.0, 30.0 - s1 * 2.0),
            (28.0, 32.0 + s2 * 1.5),
            (40.0, 32.0),
        ],
        1.1,
        9.2,
        FLAME,
    );
    fire.trail(
        &[
            (13.5 - s1 * 2.5, 20.5 + s2 * 2.2),
            (22.5, 21.0 - s2 * 1.5),
            (36.0, 24.5),
        ],
        0.9,
        4.8,
        FLAME,
    );
    fire.trail(
        &[
            (14.5 + s1 * 2.5, 43.5 - s2 * 2.2),
            (23.5, 43.0 + s2 * 1.5),
            (36.0, 39.5),
        ],
        0.9,
        4.8,
        FLAME,
    );
    // Camada interna em brasa laranja fundindo a cauda à cabeça da esfera sem degrau duro.
    fire.trail(
        &[
            (16.5 + s1 * 1.5, 32.0 - s2 * 1.5),
            (27.5, 32.0 + s1 * 1.4),
            (40.5, 32.0),
        ],
        1.3,
        8.6,
        EMBER,
    );
    fire.ball((40.5, 32.0), (11.2, 10.6 + s2 * 0.4), EMBER);
    fire.inside();
    fire.disc((41.8, 31.6), (7.8, 7.2), EMBER, 3);
    fire.disc((43.0, 31.2), (4.4, 4.0), EMBER, 4);
    s.lay(&fire);

    let mut sparks = Part::of(&s);
    for (sx, sy) in [
        (10.0 + step as f32 * 2.5, 16.5 + s1 * 2.0),
        (16.0 - step as f32 * 1.5, 48.0 - s2 * 2.0),
        (23.0 + s2 * 2.0, 14.5 + s1 * 1.5),
    ] {
        sparks.ball((sx, sy), (1.7, 1.7), EMBER);
    }
    s.lay(&sparks);

    for (x, y) in [(42, 31), (43, 31), (43, 32), (44, 31)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// 13..17: Cristais de gelo crescendo do chão em 4 quadros (pé em y = 52).
fn ice_crystals(step: usize) -> Sheet {
    let mut s = cell();
    let tall = [0.36_f32, 0.70, 1.0, 0.96][step];
    let wide = [0.75_f32, 0.92, 1.0, 1.04][step];

    let mut base = Part::of(&s);
    base.disc((32.0, 51.0), (19.0 * wide, 6.2 * wide), FROST, 1);
    base.inside();
    base.disc((32.0, 50.2), (14.5 * wide, 4.2 * wide), FROST, 2);
    s.lay(&base);

    let shards: [(f32, f32, f32, f32, f32); 7] = [
        (20.0, 47.0, 25.0, -5.0, 4.6),
        (44.0, 47.0, 26.0, 5.0, 4.6),
        (32.0, 48.0, 39.0, 0.0, 6.6),
        (14.5, 51.0, 20.0, -7.5, 4.2),
        (49.5, 51.0, 21.0, 7.5, 4.2),
        (24.5, 53.0, 30.0, -2.5, 5.4),
        (39.5, 53.0, 29.0, 2.5, 5.4),
    ];
    for (x, y, h, lean, hw) in shards {
        let mut p = Part::of(&s);
        let tip = (x + lean * tall, y - h * tall);
        let mid_y = y - h * tall * 0.25;
        p.poly(
            &[
                (x - hw, y),
                (x - hw * 0.72, mid_y),
                tip,
                (x + hw * 0.72, mid_y),
                (x + hw, y),
                (x, y + 2.5),
            ],
            FROST,
            2,
        );
        p.inside();
        p.poly(
            &[(x - hw, y), (x - hw * 0.72, mid_y), tip, (x, y + 2.5)],
            FROST,
            3,
        );
        p.poly(
            &[(x, y + 2.5), tip, (x + hw * 0.72, mid_y), (x + hw, y)],
            FROST,
            1,
        );
        p.line((x - hw * 0.5, y - 2.0), tip, FROST, 4);
        s.lay(&p);
        s.dot(tip.0 as i32, (tip.1 + 1.0) as i32, 0xffffff);
    }

    // Quadro 3: estilhaços cintilando ao lado das pontas (não pousados em cima como cruzes).
    if step == 3 {
        let mut glint = Part::of(&s);
        for (gx, gy, r) in [(11.5, 19.0, 2.4_f32), (52.5, 19.5, 2.4), (38.5, 12.0, 2.8)] {
            glint.poly(
                &[
                    (gx, gy - r),
                    (gx + r * 0.32, gy - r * 0.32),
                    (gx + r, gy),
                    (gx + r * 0.32, gy + r * 0.32),
                    (gx, gy + r),
                    (gx - r * 0.32, gy + r * 0.32),
                    (gx - r, gy),
                    (gx - r * 0.32, gy - r * 0.32),
                ],
                FROST,
                4,
            );
        }
        s.lay(&glint);
    }

    s.outlined(INK)
}

/// 17..21: Palma de vento larga avançando para a direita em 4 quadros.
fn wind_palm(step: usize) -> Sheet {
    let mut s = cell();
    match step {
        // Quadro 0: marca luminosa de palma aberta lançando a frente curva de vento.
        0 => {
            let mut gust = Part::of(&s);
            gust.poly(
                &[
                    (28.0, 14.0),
                    (40.0, 18.0),
                    (46.5, 32.0),
                    (40.0, 46.0),
                    (28.0, 50.0),
                    (35.5, 40.0),
                    (37.5, 32.0),
                    (35.5, 24.0),
                ],
                WIND,
                3,
            );
            gust.inside();
            gust.poly(
                &[
                    (34.0, 16.5),
                    (41.5, 20.5),
                    (46.0, 32.0),
                    (41.5, 43.5),
                    (34.0, 47.5),
                    (39.5, 38.0),
                    (40.5, 32.0),
                    (39.5, 26.0),
                ],
                WIND,
                4,
            );
            s.lay(&gust);
            // A mão é de vento: a do Monge quem desenha é o boneco.
            palm(&mut s, 23.0, 33.0, 1.15, WIND, WIND);
            s.dot(44, 32, 0xffffff);
        }
        // Quadros 1 e 2: grande crescente larga de vento turquesa com fitas curvas enroladas.
        1 | 2 => {
            let wide = if step == 1 { 21.0 } else { 25.0 };
            let front = if step == 1 { 49.0 } else { 54.0 };
            let thick = if step == 1 { 10.5 } else { 8.0 };
            let mut wave = Part::of(&s);
            let mut pts = Vec::new();
            for i in 0..=10 {
                let f = i as f32 / 10.0 * 2.0 - 1.0;
                let curve = (1.0 - f * f) * 11.0;
                pts.push((front - 11.0 + curve, 32.0 + f * wide));
            }
            for i in (0..=10).rev() {
                let f = i as f32 / 10.0 * 2.0 - 1.0;
                let curve = (1.0 - f * f) * 9.0;
                pts.push((front - thick - 10.0 + curve, 32.0 + f * (wide * 0.90)));
            }
            wave.poly(&pts, WIND, 3);
            wave.inside();
            let edge: Vec<Point> = (0..=10)
                .map(|i| {
                    let f = i as f32 / 10.0 * 2.0 - 1.0;
                    let curve = (1.0 - f * f) * 11.0;
                    (front - 12.5 + curve, 32.0 + f * (wide * 0.96))
                })
                .collect();
            wave.trail(&edge, 1.8, 2.2, WIND);
            for &(x, y) in &edge[2..9] {
                wave.px(x as i32, y as i32, WIND, 4);
            }
            s.lay(&wave);

            // Espirais de ar elegantes em S varrendo para trás (sem formato de garfo).
            let mut curls = Part::of(&s);
            let x_back = front - thick - 4.0;
            curls.trail(
                &[
                    (x_back - 21.0, 21.0),
                    (x_back - 14.0, 14.0),
                    (x_back - 4.0, 16.5),
                    (x_back + 2.0, 22.0),
                ],
                0.8,
                2.0,
                WIND,
            );
            curls.trail(
                &[
                    (x_back - 21.0, 43.0),
                    (x_back - 14.0, 50.0),
                    (x_back - 4.0, 47.5),
                    (x_back + 2.0, 42.0),
                ],
                0.8,
                2.0,
                WIND,
            );
            curls.trail(
                &[
                    (x_back - 16.0, 32.0),
                    (x_back - 8.0, 29.5),
                    (x_back + 1.0, 32.0),
                ],
                0.8,
                1.6,
                WIND,
            );
            s.lay(&curls);
            s.dot(front as i32 - 2, 32, 0xffffff);
        }
        // Quadro 3: dois grandes espirais suaves e arco fino se dissipando no ar.
        _ => {
            let mut wisps = Part::of(&s);
            wisps.trail(
                &[
                    (24.0, 14.0),
                    (35.0, 9.5),
                    (46.0, 12.5),
                    (50.0, 19.0),
                    (44.0, 22.0),
                ],
                0.8,
                1.9,
                WIND,
            );
            let arc: Vec<Point> = (0..=8)
                .map(|i| {
                    let f = i as f32 / 8.0 * 2.0 - 1.0;
                    (55.0 - f * f * 12.0, 32.0 + f * 16.0)
                })
                .collect();
            wisps.trail(&arc, 1.0, 2.0, WIND);
            wisps.trail(
                &[
                    (24.0, 50.0),
                    (35.0, 54.5),
                    (46.0, 51.5),
                    (50.0, 45.0),
                    (44.0, 42.0),
                ],
                0.8,
                1.9,
                WIND,
            );
            s.lay(&wisps);
            s.dot(54, 32, 0xffffff);
        }
    }
    s.outlined(INK)
}

/// 21..25: Impacto de punho para a direita em 4 quadros (Mãos Vazias / Cem Punhos).
fn fist_impact(step: usize) -> Sheet {
    let mut s = cell();
    match step {
        // Quadro 0: o punho chegando, com a primeira faísca nos dedos.
        0 => {
            let mut wake = Part::of(&s);
            wake.limb((6.0, 26.5), 0.7, (17.0, 26.5), 1.5, GOLD);
            wake.limb((4.0, 32.0), 0.7, (15.0, 32.0), 1.7, GOLD);
            wake.limb((6.0, 37.5), 0.7, (17.0, 37.5), 1.5, GOLD);
            s.lay(&wake);
            let gold = Wraps {
                cloth: GOLD,
                strap: EMBER,
                cuff: EMBER,
                skin: STRAW,
            };
            fist(&mut s, 30.0, 32.0, 1.2, gold);
            let mut spark = Part::of(&s);
            spark.poly(
                &[(40.0, 32.0), (42.5, 29.5), (46.0, 32.0), (42.5, 34.5)],
                GOLD,
                4,
            );
            s.lay(&spark);
        }
        // Quadro 1: estouro em estrela no ponto do golpe.
        1 => {
            let mut p = Part::of(&s);
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0;
                let long = if k % 2 == 0 { 23.0 } else { 15.0 };
                let tip = (33.0 + a.cos() * long, 32.0 + a.sin() * long);
                let b1 = (33.0 + (a - 0.5).cos() * 8.0, 32.0 + (a - 0.5).sin() * 8.0);
                let b2 = (33.0 + (a + 0.5).cos() * 8.0, 32.0 + (a + 0.5).sin() * 8.0);
                p.poly(&[b1, tip, b2], GOLD, 3);
            }
            p.ball((33.0, 32.0), (11.0, 11.0), EMBER);
            p.inside();
            p.disc((33.0, 32.0), (8.0, 8.0), GOLD, 3);
            p.disc((33.0, 32.0), (5.0, 5.0), GOLD, 4);
            s.lay(&p);
            s.rect(31, 30, 5, 5, 0xffffff);
        }
        // Quadro 2: o anel de choque se abre em quatro pedaços.
        2 => {
            let mut p = Part::of(&s);
            for k in 0..4 {
                let mid = k as f32 * TAU / 4.0;
                let arc: Vec<Point> = (0..=6)
                    .map(|i| {
                        let a = mid - 0.55 + i as f32 / 6.0 * 1.1;
                        (33.0 + a.cos() * 19.0, 32.0 + a.sin() * 19.0)
                    })
                    .collect();
                p.trail(&arc[..4], 0.8, 2.6, GOLD);
                p.trail(&arc[3..], 2.6, 0.8, GOLD);
                let a = mid + TAU / 8.0;
                p.limb(
                    (33.0 + a.cos() * 9.0, 32.0 + a.sin() * 9.0),
                    1.8,
                    (33.0 + a.cos() * 16.0, 32.0 + a.sin() * 16.0),
                    0.7,
                    EMBER,
                );
            }
            p.ball((33.0, 32.0), (4.0, 4.0), EMBER);
            s.lay(&p);
            s.rect(32, 31, 2, 2, 0xffffff);
        }
        // Quadro 3: só faíscas, longe do ponto do golpe, se apagando.
        _ => {
            let mut p = Part::of(&s);
            for k in 0..8 {
                let a = k as f32 * TAU / 8.0 + 0.3;
                let (near, far) = if k % 2 == 0 {
                    (21.0, 27.0)
                } else {
                    (19.0, 22.0)
                };
                p.limb(
                    (33.0 + a.cos() * near, 32.0 + a.sin() * near),
                    1.6,
                    (33.0 + a.cos() * far, 32.0 + a.sin() * far),
                    0.8,
                    if k % 2 == 0 { GOLD } else { EMBER },
                );
            }
            s.lay(&p);
        }
    }
    s.outlined(INK)
}
