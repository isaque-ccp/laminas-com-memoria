//! Os retratos das quatro classes novas: Assassino, Arqueiro, Mago e Monge.
//! Quadros de 192×112 (arte em 192×104, últimas 8 linhas vazias como os originais).

use std::f32::consts::PI;

use crate::heroes::{ARCANE, BEADS, CHARCOAL, FOREST, Hero, SAFFRON, VIOLET, palette};
use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, hex, mix, paint::*};
use crate::scenes::sky;

const PW: usize = 192;
const PH: usize = 104;

pub fn frames() -> Vec<Sheet> {
    Hero::ALL
        .into_iter()
        .map(|hero| {
            let mut out = Sheet::new(PW, 112);
            out.paste(&portrait(hero), 0, 0);
            out
        })
        .collect()
}

fn portrait(hero: Hero) -> Sheet {
    let pal = palette(hero);
    let mut s = Sheet::new(PW, PH);
    backdrop(&mut s, hero);

    let part = || Part::new(PW, PH);
    let shine = Ramp([
        pal.hair.0[0],
        pal.hair.0[3],
        pal.hair.0[3],
        pal.hair.0[4],
        pal.hair.0[4],
    ]);
    let c = 96.0;
    let mirror = |points: &[Point], side: f32| -> Vec<Point> {
        points.iter().map(|p| (c + p.0 * side, p.1)).collect()
    };

    back_layer(&mut s, hero, pal.hair, c, &mirror);

    // Pescoço e ombros.
    let mut p = part();
    p.poly(
        &[
            (c - 13.0, 78.0),
            (c + 13.0, 78.0),
            (c + 17.0, 104.0),
            (c - 17.0, 104.0),
        ],
        pal.skin,
        1,
    );
    s.lay(&p);

    shoulders(&mut s, hero, &pal, c);

    if hero != Hero::Assassin {
        let mut p = part();
        for side in [-1.0, 1.0] {
            p.poly(
                &mirror(
                    &[(27.0, 50.0), (34.0, 46.0), (35.0, 56.0), (28.0, 64.0)],
                    side,
                ),
                pal.skin,
                if side < 0.0 { 2 } else { 1 },
            );
        }
        s.lay(&p);
    }

    // Rosto no mesmo estilo de anime dos três originais.
    let mut p = part();
    p.ball((c, 43.0), (29.5, 27.5), pal.skin);
    p.poly(
        &[
            (c - 29.0, 44.0),
            (c + 29.0, 44.0),
            (c + 26.8, 63.0),
            (c + 16.0, 79.0),
            (c + 4.0, 86.5),
            (c - 4.0, 86.5),
            (c - 16.0, 79.0),
            (c - 26.8, 63.0),
        ],
        pal.skin,
        2,
    );
    p.inside();
    p.poly(
        &[
            (c + 19.0, 40.0),
            (c + 32.0, 40.0),
            (c + 27.5, 64.0),
            (c + 16.5, 79.5),
            (c + 4.0, 87.0),
            (c + 6.0, 80.5),
            (c + 18.5, 66.0),
        ],
        pal.skin,
        1,
    );
    let shade_low = match hero {
        Hero::Assassin | Hero::Mage => 53.0,
        _ => 48.0,
    };
    p.poly(
        &[
            (c - 31.0, 20.0),
            (c + 31.0, 20.0),
            (c + 30.0, shade_low),
            (c + 20.0, shade_low - 6.0),
            (c + 12.0, shade_low + 2.0),
            (c + 2.0, shade_low - 5.0),
            (c - 6.0, shade_low + 3.0),
            (c - 15.0, shade_low - 5.0),
            (c - 24.0, shade_low + 2.0),
            (c - 31.0, shade_low - 4.0),
        ],
        pal.skin,
        1,
    );
    s.lay(&p);

    eyes_and_expression(&mut s, hero, &pal, c);
    front_hair_and_headgear(&mut s, hero, &pal, shine, c, &mirror);
    collar_front(&mut s, hero, c);

    s
}

fn backdrop(s: &mut Sheet, hero: Hero) {
    match hero {
        Hero::Assassin => {
            sky(
                s,
                &[
                    (0.0, 0x100c24),
                    (0.45, 0x26184c),
                    (0.82, 0x4b267a),
                    (1.0, 0x703ca4),
                ],
            );
            for i in 0..24 {
                let x = (chance(i, 11) * PW as f32) as i32;
                let y = (chance(i, 12) * 76.0) as i32;
                s.dot(x, y, if i % 3 == 0 { 0xe8d8ff } else { 0x9b7ce0 });
            }
            // Lua crescente desenhada por distância sem costura no degradê do céu.
            for y in 8..58 {
                for x in 126..176 {
                    let d_out = (x as f32 - 150.0).hypot(y as f32 - 31.0);
                    let d_in = (x as f32 - 142.0).hypot(y as f32 - 27.0);
                    if d_out <= 20.0 && d_in >= 17.5 {
                        s.dot(x, y, if d_out < 17.5 { 0xf4ecff } else { 0xd8c6f8 });
                    }
                }
            }
            for y in 66..PH as i32 {
                for x in 0..PW as i32 {
                    let wave = ((x as f32 * 0.06).sin() + (x as f32 * 0.13).cos()) * 6.0;
                    if y as f32 > 78.0 + wave {
                        let cur = s.get(x, y);
                        s.put(x, y, mix(cur, hex(0x884cd8), 0.28));
                    }
                }
            }
        }
        Hero::Archer => {
            sky(
                s,
                &[
                    (0.0, 0x163c3a),
                    (0.45, 0x2a6e54),
                    (0.8, 0x6ba85a),
                    (1.0, 0xc8e07c),
                ],
            );
            for (cx, top, wide, color) in [
                (18.0, 24.0, 22.0, 0x184236),
                (44.0, 38.0, 20.0, 0x1d4f3d),
                (152.0, 32.0, 24.0, 0x184236),
                (178.0, 20.0, 22.0, 0x143830),
            ] {
                for tier in 0..4 {
                    let ty = top + tier as f32 * 16.0;
                    let w = wide * (0.55 + tier as f32 * 0.24);
                    let mut p = Part::of(s);
                    let pine = Ramp([color; 5]);
                    p.poly(
                        &[(cx, ty), (cx + w, ty + 24.0), (cx - w, ty + 24.0)],
                        pine,
                        0,
                    );
                    s.lay_soft(&p);
                }
            }
            for (lx, ly, c) in [
                (26.0, 22.0, 0xb8e66e),
                (164.0, 48.0, 0x9cd860),
                (34.0, 62.0, 0xd2f088),
                (148.0, 18.0, 0xb8e66e),
            ] {
                let mut p = Part::of(s);
                p.disc((lx, ly), (3.0, 1.5), Ramp([c; 5]), 0);
                s.lay_soft(&p);
            }
        }
        Hero::Mage => {
            sky(
                s,
                &[
                    (0.0, 0x0d1030),
                    (0.5, 0x1b2868),
                    (0.82, 0x304a98),
                    (1.0, 0x6a4478),
                ],
            );
            for y in 0..PH as i32 {
                for x in 0..PW as i32 {
                    let dx = x as f32 - 96.0;
                    let dy = y as f32 - 54.0;
                    let d = dx.hypot(dy);
                    let a = dy.atan2(dx);
                    let ring = (d - 46.0).abs() < 1.6 || (d - 54.0).abs() < 1.3;
                    let ticks = d > 46.0 && d < 54.0 && (a * 12.0 / PI).rem_euclid(2.0) < 0.35;
                    if ring || ticks {
                        let cur = s.get(x, y);
                        s.put(x, y, mix(cur, hex(0xff9b3e), 0.78));
                    } else if (d - 50.0).abs() < 8.0 {
                        let cur = s.get(x, y);
                        s.put(x, y, mix(cur, hex(0xe85a2c), 0.16));
                    }
                }
            }
            // Estrelinhas em brasa ao redor do círculo rúnico.
            for (sx, sy) in [(26, 22), (168, 20), (22, 68), (170, 66), (40, 82), (154, 82)] {
                s.dot(sx, sy, 0xffe490);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    s.dot(sx + dx, sy + dy, 0xff8c38);
                }
            }
            for i in 0..18 {
                let x = (chance(i, 31) * PW as f32) as i32;
                let y = (chance(i, 32) * PH as f32) as i32;
                s.dot(x, y, if i % 2 == 0 { 0xffd260 } else { 0xff8434 });
            }
        }
        Hero::Monk => {
            sky(
                s,
                &[
                    (0.0, 0x7c3418),
                    (0.42, 0xc86a22),
                    (0.76, 0xf2aa3c),
                    (1.0, 0xffe498),
                ],
            );
            for y in 0..PH as i32 {
                for x in 0..PW as i32 {
                    let dx = x as f32 - 96.0;
                    let dy = y as f32 - 56.0;
                    let d = dx.hypot(dy);
                    let a = dy.atan2(dx);
                    let petal = 44.0 + (a * 8.0).cos().abs() * 8.0;
                    if (d - petal).abs() < 2.2 || (d - 36.0).abs() < 1.4 {
                        let cur = s.get(x, y);
                        s.put(x, y, mix(cur, hex(0xfff6d2), 0.62));
                    } else if d < 42.0 {
                        let cur = s.get(x, y);
                        s.put(x, y, mix(cur, hex(0xffea9c), 0.22));
                    }
                }
            }
        }
    }
}

fn back_layer(
    s: &mut Sheet,
    hero: Hero,
    hair: Ramp,
    c: f32,
    mirror: &dyn Fn(&[Point], f32) -> Vec<Point>,
) {
    let mut p = Part::new(PW, PH);
    match hero {
        Hero::Assassin => {
            // Fundo do capuz orgânico e profundo em carvão.
            p.poly(
                &[
                    (c - 46.0, 96.0),
                    (c - 49.0, 50.0),
                    (c - 42.0, 22.0),
                    (c - 22.0, 7.0),
                    (c + 4.0, 2.0),
                    (c + 26.0, 9.0),
                    (c + 44.0, 26.0),
                    (c + 49.0, 50.0),
                    (c + 46.0, 96.0),
                ],
                CHARCOAL,
                1,
            );
            // Cauda longa do cachecol violeta esvoaçando para a direita.
            p.trail(
                &[
                    (c + 30.0, 90.0),
                    (c + 56.0, 78.0),
                    (c + 78.0, 82.0),
                    (c + 92.0, 90.0),
                ],
                11.0,
                3.5,
                VIOLET,
            );
        }
        Hero::Archer => {
            // Aljava e empenas das flechas atrás do ombro direito.
            for (ox, oy) in [(48.0, 34.0), (60.0, 40.0), (70.0, 50.0)] {
                p.limb((c + ox - 14.0, oy + 26.0), 2.5, (c + ox, oy), 2.5, WOOD);
                p.poly(
                    &[
                        (c + ox - 5.0, oy + 2.0),
                        (c + ox + 8.0, oy - 7.0),
                        (c + ox + 10.0, oy + 6.0),
                        (c + ox - 2.0, oy + 10.0),
                    ],
                    CLOTH,
                    3,
                );
                p.line((c + ox - 2.0, oy + 5.0), (c + ox + 7.0, oy - 3.0), RED, 2);
            }
            p.limb((c + 26.0, 90.0), 11.0, (c + 50.0, 56.0), 12.0, LEATHER);
            p.inside();
            p.line((c + 39.0, 57.0), (c + 61.0, 62.0), GOLD, 2);
            s.lay(&p);
            // Pluma curvada de caçador com barriga macia e ponta dourada quente.
            let mut p = Part::new(PW, PH);
            p.poly_by(
                &[
                    (c - 32.0, 34.0),
                    (c - 42.0, 17.0),
                    (c - 58.0, 6.0),
                    (c - 74.0, 2.0),
                    (c - 70.0, 13.0),
                    (c - 61.0, 15.0),
                    (c - 64.0, 21.0),
                    (c - 48.0, 30.0),
                    (c - 35.0, 39.0),
                ],
                RED,
                |_, v| {
                    if v < 0.35 {
                        3
                    } else if v > 0.78 {
                        1
                    } else {
                        2
                    }
                },
            );
            p.inside();
            p.disc((c - 68.0, 7.0), (11.0, 8.0), GOLD, 3);
            p.line((c - 34.0, 34.0), (c - 68.0, 6.0), RED, 4);
            s.lay(&p);
            // Cabelo de trás castanho.
            let mut p = Part::new(PW, PH);
            p.ball((c, 44.0), (42.0, 38.0), hair);
            for side in [-1.0, 1.0] {
                p.poly(
                    &mirror(
                        &[
                            (24.0, 42.0),
                            (44.0, 48.0),
                            (46.0, 74.0),
                            (34.0, 88.0),
                            (24.0, 74.0),
                        ],
                        side,
                    ),
                    hair,
                    if side < 0.0 { 2 } else { 1 },
                );
            }
            s.lay(&p);
            return;
        }
        Hero::Mage => {
            p.poly(
                &[
                    (c - 80.0, 34.0),
                    (c + 80.0, 34.0),
                    (c + 68.0, 47.0),
                    (c - 68.0, 47.0),
                ],
                ARCANE,
                1,
            );
            p.ball((c, 46.0), (42.0, 38.0), hair);
            for side in [-1.0, 1.0] {
                p.poly(
                    &mirror(
                        &[
                            (24.0, 38.0),
                            (44.0, 44.0),
                            (48.0, 86.0),
                            (36.0, 104.0),
                            (24.0, 86.0),
                        ],
                        side,
                    ),
                    hair,
                    if side < 0.0 { 2 } else { 1 },
                );
            }
        }
        Hero::Monk => {
            // Coque alto e bem arredondado no topo, preso por cordão fino.
            p.ball((c, 9.0), (15.5, 11.5), hair);
            p.ball((c, 44.0), (38.0, 35.0), hair);
        }
    }
    s.lay(&p);
}

fn shoulders(s: &mut Sheet, hero: Hero, pal: &crate::heroes::Palette, c: f32) {
    let mut p = Part::new(PW, PH);
    match hero {
        Hero::Assassin => {
            p.lit(
                &[
                    (c - 66.0, 104.0),
                    (c - 56.0, 90.0),
                    (c - 22.0, 86.0),
                    (c, 98.0),
                    (c + 22.0, 86.0),
                    (c + 56.0, 90.0),
                    (c + 66.0, 104.0),
                ],
                CHARCOAL,
            );
            p.inside();
            p.line((c - 58.0, 96.0), (c - 22.0, 91.0), VIOLET, 3);
            p.line((c + 58.0, 96.0), (c + 22.0, 91.0), VIOLET, 2);
            p.line((c - 32.0, 92.0), (c - 12.0, 104.0), STEEL, 2);
            p.line((c + 32.0, 92.0), (c + 12.0, 104.0), IRON, 3);
        }
        Hero::Archer => {
            // Capa curta verde-floresta dobrada nos ombros com correia da aljava.
            p.lit(
                &[
                    (c - 68.0, 104.0),
                    (c - 58.0, 89.0),
                    (c - 24.0, 85.0),
                    (c, 98.0),
                    (c + 24.0, 85.0),
                    (c + 58.0, 89.0),
                    (c + 68.0, 104.0),
                ],
                FOREST,
            );
            p.inside();
            // Dobra da gola da capa curta.
            p.line((c - 56.0, 93.0), (c - 18.0, 98.0), FOREST, 1);
            p.line((c + 56.0, 93.0), (c + 18.0, 98.0), FOREST, 1);
            p.poly(
                &[
                    (c + 16.0, 85.0),
                    (c + 30.0, 88.0),
                    (c + 6.0, 104.0),
                    (c - 10.0, 104.0),
                ],
                LEATHER,
                2,
            );
            p.line((c + 18.0, 86.0), (c - 6.0, 103.0), LEATHER, 3);
            p.disc((c, 96.0), (5.0, 4.5), GOLD, 3);
        }
        Hero::Mage => {
            p.lit(
                &[
                    (c - 70.0, 104.0),
                    (c - 58.0, 88.0),
                    (c - 22.0, 84.0),
                    (c, 98.0),
                    (c + 22.0, 84.0),
                    (c + 58.0, 88.0),
                    (c + 70.0, 104.0),
                ],
                ARCANE,
            );
            p.inside();
            p.poly(
                &[
                    (c - 64.0, 94.0),
                    (c - 22.0, 87.0),
                    (c, 99.0),
                    (c + 22.0, 87.0),
                    (c + 64.0, 94.0),
                    (c + 66.0, 99.0),
                    (c + 22.0, 92.0),
                    (c, 104.0),
                    (c - 22.0, 92.0),
                    (c - 66.0, 99.0),
                ],
                EMBER,
                2,
            );
            p.line((c - 60.0, 94.0), (c - 22.0, 88.0), EMBER, 3);
            p.line((c + 22.0, 88.0), (c + 60.0, 94.0), EMBER, 3);
            p.disc((c, 97.0), (4.8, 4.8), GOLD, 3);
        }
        Hero::Monk => {
            // Ombro esquerdo da imagem nu (pele bronzeada com curva firme) e manto açafrão no outro.
            p.lit(
                &[
                    (c - 68.0, 104.0),
                    (c - 56.0, 87.0),
                    (c - 20.0, 85.0),
                    (c, 98.0),
                    (c + 20.0, 85.0),
                    (c + 56.0, 87.0),
                    (c + 68.0, 104.0),
                ],
                pal.skin,
            );
            p.inside();
            p.line((c - 46.0, 94.0), (c - 22.0, 96.0), pal.skin, 1);
            p.line((c - 55.0, 91.0), (c - 38.0, 89.0), pal.skin, 3);
            // Borda da túnica branca aparecendo junto ao manto açafrão.
            p.poly(
                &[
                    (c + 2.0, 86.0),
                    (c + 15.0, 87.0),
                    (c - 18.0, 104.0),
                    (c - 32.0, 104.0),
                ],
                CLOTH,
                3,
            );
            // Manto açafrão bem drapeado sobre o ombro direito.
            p.lit(
                &[
                    (c + 11.0, 84.0),
                    (c + 60.0, 86.0),
                    (c + 70.0, 104.0),
                    (c - 16.0, 104.0),
                ],
                SAFFRON,
            );
            p.line((c + 15.0, 86.0), (c - 10.0, 103.0), SAFFRON, 3);
            p.line((c + 36.0, 90.0), (c + 16.0, 103.5), SAFFRON, 1);
        }
    }
    s.lay(&p);
}

fn eyes_and_expression(s: &mut Sheet, hero: Hero, pal: &crate::heroes::Palette, c: f32) {
    let line = Ramp([INK; 5]);
    for side in [-1.0_f32, 1.0] {
        let e = |x: f32, y: f32| (c + side * x, y);
        let mut p = Part::new(PW, PH);
        let top_drop = match hero {
            Hero::Assassin => 2.0,
            Hero::Mage => 1.2,
            _ => 0.0,
        };
        p.poly(
            &[
                e(6.0, 60.0),
                e(9.0, 54.0 + top_drop),
                e(17.0, 51.5 + top_drop),
                e(24.0, 54.5 + top_drop),
                e(23.0, 63.0),
                e(16.0, 66.2),
                e(9.0, 64.8),
            ],
            CLOTH,
            3,
        );
        p.inside();
        p.poly(
            &[
                e(5.0, 50.0),
                e(26.0, 50.0),
                e(26.0, 56.5 + top_drop * 0.5),
                e(5.0, 57.5 + top_drop * 0.5),
            ],
            CLOTH,
            1,
        );
        p.disc(e(14.5, 59.8), (5.8, 7.8), pal.eyes, 1);
        p.disc(e(14.5, 62.0), (4.6, 5.2), pal.eyes, 2);
        p.disc(e(14.5, 64.2), (3.2, 2.6), pal.eyes, 3);
        p.disc(e(14.5, 59.2), (2.2, 3.4), line, 0);
        s.lay_soft(&p);

        let mut p = Part::new(PW, PH);
        let brow = match hero {
            Hero::Assassin => 2.4,
            Hero::Archer => 1.4,
            Hero::Mage => 0.8,
            Hero::Monk => 0.2,
        };
        for t in 0..=20 {
            let t = t as f32 / 20.0;
            let x = 5.0 + t * 20.0;
            let y = 57.0 + top_drop + brow * 0.5
                - (t * PI * 0.86).sin() * (6.2 - top_drop * 0.4)
                + t * 1.5
                - brow * t * 0.45;
            p.disc(e(x, y), (1.3, 1.0 + t * 1.0), line, 0);
        }
        p.poly(
            &[
                e(23.0, 53.0 + top_drop),
                e(29.0, 50.8 + top_drop),
                e(25.0, 58.0),
            ],
            line,
            0,
        );
        p.line(e(11.0, 66.2), e(20.0, 65.8), pal.skin, 0);

        for t in 0..=16 {
            let t = t as f32 / 16.0;
            let y = match hero {
                Hero::Assassin => 49.0 - t * 5.2 - (t * PI).sin() * 0.8,
                Hero::Archer => 47.0 - t * 3.8 - (t * PI).sin() * 1.8,
                Hero::Mage => 47.5 - t * 2.0 - (t * PI).sin() * 1.5,
                Hero::Monk => 45.5 - (t * PI).sin() * 2.2 + t * 0.6,
            };
            p.disc(e(6.0 + t * 19.0, y), (1.4, 1.7 - t * 0.7), pal.hair, 1);
        }
        s.lay_soft(&p);

        let gx = c + side * 14.5 - 2.5;
        let mut p = Part::new(PW, PH);
        p.disc((gx, 56.5 + top_drop * 0.5), (2.0, 2.3), CLOTH, 4);
        p.disc((gx + 4.8, 64.0), (1.0, 1.0), CLOTH, 4);
        s.lay_soft(&p);
    }

    let mut p = Part::new(PW, PH);
    p.line((c + 1.0, 69.0), (c + 2.0, 71.0), pal.skin, 0);
    p.dots(&[(96, 72), (97, 72)], pal.skin, 1);
    match hero {
        Hero::Assassin => {
            p.line((c - 5.0, 77.5), (c + 5.0, 77.0), pal.skin, 0);
        }
        Hero::Archer => {
            for t in 0..=12 {
                let t = t as f32 / 12.0;
                p.disc(
                    (c - 5.5 + t * 12.0, 77.2 + (t * PI).sin() * 1.4 - t * 1.8),
                    (0.8, 0.8),
                    pal.skin,
                    0,
                );
            }
        }
        Hero::Mage => {
            for t in 0..=10 {
                let t = t as f32 / 10.0;
                p.disc(
                    (c - 4.5 + t * 9.0, 77.2 + (t * PI).sin() * 0.9),
                    (0.75, 0.75),
                    pal.skin,
                    0,
                );
            }
        }
        Hero::Monk => {
            for t in 0..=12 {
                let t = t as f32 / 12.0;
                p.disc(
                    (c - 6.0 + t * 12.0, 76.5 + (t * PI).sin() * 1.8),
                    (0.85, 0.85),
                    pal.skin,
                    0,
                );
            }
        }
    }
    s.lay_soft(&p);
}

fn front_hair_and_headgear(
    s: &mut Sheet,
    hero: Hero,
    pal: &crate::heroes::Palette,
    shine: Ramp,
    c: f32,
    mirror: &dyn Fn(&[Point], f32) -> Vec<Point>,
) {
    let hair = pal.hair;
    match hero {
        Hero::Assassin => {
            // Mechas afiadas saindo da sombra do capuz.
            let mut p = Part::new(PW, PH);
            let locks: &[[Point; 3]] = &[
                [(-29.0, 30.0), (-15.0, 26.0), (-26.0, 56.0)],
                [(-20.0, 26.0), (-3.0, 24.0), (-13.0, 52.0)],
                [(-6.0, 24.0), (12.0, 24.0), (2.0, 55.0)],
                [(8.0, 26.0), (27.0, 28.0), (21.0, 53.0)],
            ];
            for lock in locks {
                p.poly(&mirror(lock, 1.0), hair, 2);
            }
            p.inside();
            for lock in locks {
                let mid = ((lock[0].0 + lock[1].0) / 2.0 + 2.0, 28.0);
                p.poly(&mirror(&[mid, lock[1], lock[2]], 1.0), hair, 1);
            }
            s.lay(&p);
            // Capuz arredondado e drapeado com dobras orgânicas e forro violeta nítido.
            let mut p = Part::new(PW, PH);
            p.poly_by(
                &[
                    (c - 47.0, 92.0),
                    (c - 49.0, 50.0),
                    (c - 43.0, 22.0),
                    (c - 22.0, 6.0),
                    (c + 4.0, 1.0),
                    (c + 26.0, 8.0),
                    (c + 43.0, 24.0),
                    (c + 49.0, 50.0),
                    (c + 47.0, 92.0),
                    (c + 34.0, 92.0),
                    (c + 33.0, 48.0),
                    (c + 25.0, 29.0),
                    (c + 12.0, 23.0),
                    (c, 27.0),
                    (c - 12.0, 23.0),
                    (c - 25.0, 29.0),
                    (c - 33.0, 48.0),
                    (c - 34.0, 92.0),
                ],
                CHARCOAL,
                |u, v| match u + v * 0.25 {
                    t if t < 0.30 => 3,
                    t if t > 0.78 => 1,
                    _ => 2,
                },
            );
            p.inside();
            // Dobras de tecido e forro violeta acompanhando a curva do capuz.
            p.line((c - 39.0, 28.0), (c - 16.0, 10.0), CHARCOAL, 4);
            p.line((c + 4.0, 3.0), (c - 16.0, 10.0), CHARCOAL, 4);
            p.line((c - 40.0, 66.0), (c - 35.0, 40.0), CHARCOAL, 1);
            p.line((c + 40.0, 66.0), (c + 35.0, 40.0), CHARCOAL, 1);
            // Borda violeta lisa e contínua contornando o recorte interno do capuz.
            p.poly(
                &[
                    (c - 34.0, 49.0),
                    (c - 26.0, 27.0),
                    (c - 12.0, 21.0),
                    (c, 25.0),
                    (c + 12.0, 21.0),
                    (c + 26.0, 27.0),
                    (c + 34.0, 49.0),
                    (c + 31.0, 50.0),
                    (c + 24.0, 30.0),
                    (c + 12.0, 25.0),
                    (c, 29.0),
                    (c - 12.0, 25.0),
                    (c - 24.0, 30.0),
                    (c - 31.0, 50.0),
                ],
                VIOLET,
                2,
            );
            p.line((c - 26.0, 28.0), (c - 12.0, 22.5), VIOLET, 3);
            p.line((c - 12.0, 22.5), (c, 26.5), VIOLET, 3);
            s.lay(&p);
        }
        Hero::Archer => {
            // Faixa de couro curvada por baixo das pontas da franja.
            let mut p = Part::new(PW, PH);
            p.poly(
                &[
                    (c - 40.0, 46.0),
                    (c - 36.0, 20.0),
                    (c - 18.0, 5.0),
                    (c + 8.0, 2.0),
                    (c + 28.0, 10.0),
                    (c + 40.0, 26.0),
                    (c + 40.0, 48.0),
                    (c + 28.0, 34.0),
                    (c - 28.0, 34.0),
                ],
                hair,
                2,
            );
            let upper_locks: &[[Point; 3]] = &[
                [(-40.0, 30.0), (-24.0, 28.0), (-36.0, 76.0)],
                [(26.0, 28.0), (40.0, 32.0), (36.0, 76.0)],
                [(6.0, 6.0), (26.0, 12.0), (42.0, 2.0)],
            ];
            for lock in upper_locks {
                p.poly(&mirror(lock, 1.0), hair, 2);
            }
            p.inside();
            hair_shine(&mut p, c, 21.0, shine);
            s.lay(&p);
            // Bandana curva de couro com broche dourado.
            let mut p = Part::new(PW, PH);
            p.lit(
                &[
                    (c - 39.0, 30.0),
                    (c, 26.5),
                    (c + 39.0, 30.0),
                    (c + 38.0, 36.0),
                    (c, 32.5),
                    (c - 38.0, 36.0),
                ],
                LEATHER,
            );
            p.inside();
            p.line((c - 38.0, 31.0), (c, 27.8), LEATHER, 3);
            p.line((c, 27.8), (c + 38.0, 31.0), LEATHER, 3);
            p.disc((c - 31.0, 32.5), (4.5, 4.0), GOLD, 3);
            s.lay(&p);
            // Mechas da franja passando POR CIMA da faixa para naturalidade de anime.
            let mut p = Part::new(PW, PH);
            let front_locks: &[[Point; 3]] = &[
                [(-31.0, 29.0), (-11.0, 27.0), (-23.0, 53.0)],
                [(-15.0, 27.0), (5.0, 26.0), (-4.0, 55.0)],
                [(2.0, 27.0), (22.0, 28.0), (16.0, 51.0)],
                [(16.0, 29.0), (33.0, 31.0), (29.0, 54.0)],
            ];
            for lock in front_locks {
                p.poly(&mirror(lock, 1.0), hair, 2);
            }
            p.inside();
            for lock in front_locks {
                let mid = ((lock[0].0 + lock[1].0) / 2.0 + 3.0, 32.0);
                p.poly(&mirror(&[mid, lock[1], lock[2]], 1.0), hair, 1);
            }
            s.lay(&p);
        }
        Hero::Mage => {
            // Franja prateada longa com brilho suave sob o chapéu.
            let mut p = Part::new(PW, PH);
            let locks: &[[Point; 3]] = &[
                [(-38.0, 32.0), (-24.0, 30.0), (-34.0, 88.0)],
                [(-28.0, 30.0), (-8.0, 28.0), (-18.0, 53.0)],
                [(-10.0, 28.0), (10.0, 28.0), (2.0, 52.0)],
                [(8.0, 28.0), (28.0, 30.0), (21.0, 53.0)],
                [(24.0, 30.0), (38.0, 32.0), (34.0, 88.0)],
            ];
            for lock in locks {
                p.poly(&mirror(lock, 1.0), hair, 2);
            }
            p.inside();
            for lock in locks {
                let mid = ((lock[0].0 + lock[1].0) / 2.0 + 3.0, 34.0);
                p.poly(&mirror(&[mid, lock[1], lock[2]], 1.0), hair, 1);
            }
            // Brilho sutil nas mechas prateadas laterais.
            p.line((c - 31.0, 44.0), (c - 32.0, 60.0), shine, 4);
            p.line((c + 30.0, 44.0), (c + 31.0, 58.0), shine, 4);
            s.lay(&p);
            // Chapéu largo azul profundo com a ponta dobrada visível dentro do quadro.
            let mut p = Part::new(PW, PH);
            p.poly_by(
                &[
                    (c - 86.0, 33.0),
                    (c - 44.0, 24.0),
                    (c + 44.0, 24.0),
                    (c + 86.0, 33.0),
                    (c + 48.0, 43.0),
                    (c, 36.0),
                    (c - 48.0, 43.0),
                ],
                ARCANE,
                |u, v| {
                    if v > 0.65 {
                        1
                    } else if u < 0.35 {
                        3
                    } else {
                        2
                    }
                },
            );
            p.lit(
                &[
                    (c - 40.0, 30.0),
                    (c - 25.0, 12.0),
                    (c - 6.0, 4.0),
                    (c + 16.0, 2.0),
                    (c + 36.0, 5.0),
                    (c + 52.0, 13.0),
                    (c + 36.0, 15.0),
                    (c + 32.0, 19.0),
                    (c + 40.0, 30.0),
                ],
                ARCANE,
            );
            p.inside();
            p.line((c + 16.0, 12.0), (c + 36.0, 15.0), ARCANE, 1);
            p.line((c - 18.0, 12.0), (c + 14.0, 4.0), ARCANE, 3);
            p.poly(
                &[
                    (c - 42.0, 22.0),
                    (c + 42.0, 22.0),
                    (c + 44.0, 30.0),
                    (c - 44.0, 30.0),
                ],
                EMBER,
                2,
            );
            p.line((c - 40.0, 23.5), (c + 30.0, 23.5), EMBER, 3);
            p.line((c - 82.0, 34.0), (c - 46.0, 41.5), EMBER, 3);
            p.line((c + 46.0, 41.5), (c + 82.0, 34.0), EMBER, 2);
            p.disc((c, 26.0), (5.5, 4.5), GOLD, 3);
            s.lay(&p);
        }
        Hero::Monk => {
            // Cordão açafrão fino e curvo amarrando a base do coque (sem parecer barra reta).
            let mut p = Part::new(PW, PH);
            p.poly(
                &[
                    (c - 15.0, 12.0),
                    (c, 10.5),
                    (c + 15.0, 12.0),
                    (c + 14.0, 16.5),
                    (c, 15.0),
                    (c - 14.0, 16.5),
                ],
                SAFFRON,
                2,
            );
            p.inside();
            p.line((c - 14.0, 13.0), (c + 12.0, 13.0), SAFFRON, 3);
            s.lay(&p);
            // Cabelo curto bem aparado com mechas firmes e brilho de anime.
            let mut p = Part::new(PW, PH);
            p.poly(
                &[
                    (c - 36.0, 44.0),
                    (c - 33.0, 24.0),
                    (c - 18.0, 13.5),
                    (c + 18.0, 13.5),
                    (c + 33.0, 24.0),
                    (c + 36.0, 44.0),
                    (c + 27.0, 33.0),
                    (c - 27.0, 33.0),
                ],
                hair,
                2,
            );
            let locks: &[[Point; 3]] = &[
                [(-35.0, 30.0), (-22.0, 28.0), (-31.0, 58.0)],
                [(-26.0, 27.0), (-9.0, 25.0), (-19.0, 48.0)],
                [(-11.0, 25.0), (8.0, 25.0), (-2.0, 49.0)],
                [(6.0, 25.0), (25.0, 27.0), (17.0, 48.0)],
                [(22.0, 28.0), (35.0, 30.0), (31.0, 58.0)],
            ];
            for lock in locks {
                p.poly(&mirror(lock, 1.0), hair, 2);
            }
            p.inside();
            for lock in locks {
                let mid = ((lock[0].0 + lock[1].0) / 2.0 + 2.5, 30.0);
                p.poly(&mirror(&[mid, lock[1], lock[2]], 1.0), hair, 1);
            }
            hair_shine(&mut p, c, 26.0, shine);
            s.lay(&p);
        }
    }
}

fn collar_front(s: &mut Sheet, hero: Hero, c: f32) {
    match hero {
        Hero::Assassin => {
            // Cachecol violeta grosso com dobras diagonais e broche de prata.
            let mut p = Part::new(PW, PH);
            p.poly(
                &[
                    (c - 40.0, 88.0),
                    (c - 14.0, 82.0),
                    (c + 14.0, 84.0),
                    (c + 40.0, 88.0),
                    (c + 36.0, 104.0),
                    (c - 36.0, 104.0),
                ],
                VIOLET,
                2,
            );
            p.inside();
            p.poly(
                &[
                    (c - 36.0, 97.0),
                    (c + 6.0, 94.0),
                    (c + 40.0, 87.0),
                    (c + 40.0, 104.0),
                    (c - 36.0, 104.0),
                ],
                VIOLET,
                1,
            );
            p.line((c - 36.0, 89.0), (c - 6.0, 85.0), VIOLET, 3);
            p.line((c - 35.0, 90.0), (c - 5.0, 86.0), VIOLET, 3);
            p.line((c - 26.0, 96.0), (c + 18.0, 90.0), VIOLET, 3);
            s.lay(&p);
        }
        Hero::Monk => {
            // Contas grandes e bem definidas em madeira escura ao redor do pescoço.
            for i in 0..9 {
                let t = i as f32 / 8.0 - 0.5;
                let x = c + t * 66.0;
                let y = 98.5 - (t * t) * 44.0;
                let mut p = Part::new(PW, PH);
                p.ball((x, y), (6.0, 6.0), BEADS);
                p.inside();
                p.disc((x - 2.0, y - 2.0), (1.7, 1.5), BEADS, 4);
                s.lay(&p);
            }
        }
        _ => {}
    }
}

fn hair_shine(p: &mut Part, c: f32, base_y: f32, shine: Ramp) {
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let x = c - 32.0 + t * 58.0;
        let y = base_y - (t * PI).sin() * 9.0;
        let tall = if i % 2 == 0 { 7.5 } else { 4.2 };
        p.poly(
            &[
                (x - 3.2, y),
                (x, y - tall * 0.4),
                (x + 3.2, y),
                (x, y + tall),
            ],
            shine,
            if t < 0.45 { 4 } else { 1 },
        );
    }
}
