//! As cinco armas novas em quatro versões cada: ferreiro, Forja, Sangue e Veneno.
//! Quadros de 80×32 apontando para a direita, seguindo a empunhadura em (16, 16) de `foes::swords`.

use crate::hands::{Wraps, fist};
use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const SOOT: Ramp = Ramp([0x151220, 0x292438, 0x453e56, 0x6b6480, 0x9c96b2]);
const HOT: Ramp = Ramp([0x5a1a14, 0xb03a1c, 0xf0782a, 0xffc257, 0xfff3c4]);
const GARNET: Ramp = Ramp([0x4a0a1e, 0x8c1434, 0xcc2a4a, 0xff8d9c, 0xfff0ee]);
const ROSE: Ramp = Ramp([0x5a0f2c, 0xa81c46, 0xe23a62, 0xff7d94, 0xffd0d6]);
const MOSS_V: Ramp = Ramp([0x17402f, 0x2c7040, 0x5cb04a, 0xa6e868, 0xe6ffc0]);
const TOXIC: Ramp = Ramp([0x0f3a2c, 0x1f7a3f, 0x4fc24a, 0x9cf05a, 0xe8ffb0]);
const VIOLET: Ramp = Ramp([0x2a1450, 0x55309a, 0x8a5cd6, 0xbfa0f6, 0xf0e6ff]);
const FANG: Ramp = Ramp([0x6a5a48, 0xa8977a, 0xdccfae, 0xf4ecd2, 0xffffff]);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Smith,
    Forge,
    Blood,
    Venom,
}

const ORIGINS: [Origin; 4] = [Origin::Smith, Origin::Forge, Origin::Blood, Origin::Venom];

/// Vinte quadros de 80×32 na ordem: Duas Irmãs, Fim de Tarde, Vela de Osso, Caminho Longo e
/// Mãos Vazias; cada uma nas versões ferreiro, Forja, Sangue e Veneno.
pub fn all() -> Vec<Sheet> {
    let mut frames = Vec::with_capacity(20);
    for draw in [
        duas_irmas,
        fim_de_tarde,
        vela_de_osso,
        caminho_longo,
        maos_vazias,
    ] {
        for origin in ORIGINS {
            frames.push(draw(origin));
        }
    }
    frames
}

fn blank() -> (Sheet, Part) {
    (Sheet::new(80, 32), Part::new(80, 32))
}

/// Pétala pequena para as versões do Jardim Carmesim.
fn petal(out: &mut Sheet, at: Point, rx: f32, ry: f32) {
    let (_, mut p) = blank();
    p.ball(at, (rx, ry), PINK);
    out.lay(&p);
}

/// Duas Irmãs: par de adagas curvas curtas e afiadas em formação gêmea.
/// Cabo principal na mão, em (16, 16); a gêmea (a outra mão) vem abaixo e à frente, em (25, 25).
fn duas_irmas(origin: Origin) -> Sheet {
    let (blade, edge, wrap, guard, accent) = match origin {
        Origin::Smith => (STEEL, STEEL, NAVY, GOLD, RED),
        Origin::Forge => (SOOT, HOT, IRON, EMBER, HOT),
        Origin::Blood => (GARNET, PINK, NAVY, GOLD, ROSE),
        Origin::Venom => (VIOLET, TOXIC, MOSS_V, VIOLET, TOXIC),
    };
    let mut out = Sheet::new(80, 32);

    let draw_dagger = |out: &mut Sheet, ox: f32, oy: f32, flip: f32| {
        let (_, mut p) = blank();
        let len = 26.0_f32;
        let steps = 10;
        let curve = |t: f32| oy + flip * (5.2 * t * t - 0.6 * t);
        let mut pts: Vec<Point> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                let half = 3.2 * (1.0 - t * t * 0.85);
                (ox + 6.0 + len * t, curve(t) - flip * half)
            })
            .collect();
        pts.extend((0..=steps).rev().map(|i| {
            let t = i as f32 / steps as f32;
            let half = 2.4 * (1.0 - t.powf(1.4) * 0.92);
            (ox + 6.0 + (len - 1.5) * t, curve(t) + flip * half)
        }));
        p.poly(&pts, blade, 2);
        p.inside();
        for i in 0..=(len as i32) {
            let t = i as f32 / len;
            let x = (ox + 6.0) as i32 + i;
            let y = curve(t);
            let outer = (y - flip * (2.2 * (1.0 - t * t * 0.7))).round() as i32;
            let inner = (y + flip * (1.2 * (1.0 - t * 0.7))).round() as i32;
            p.px(x, outer, edge, 4);
            if origin == Origin::Forge {
                p.px(x, (outer as f32 + flip) as i32, HOT, 3);
                // Realce metálico no dorso enegrecido para destacar na pedra escura.
                p.px(x, inner, IRON, 3);
            } else if origin == Origin::Venom {
                p.px(x, (outer as f32 + flip) as i32, TOXIC, 3);
                if i % 4 == 1 && i < 20 {
                    p.px(x, inner, MOSS_V, 3);
                }
            } else {
                p.px(x, (outer as f32 + flip) as i32, edge, 3);
                p.px(x, inner, blade, 1);
            }
        }
        out.lay(&p);

        let (_, mut p) = blank();
        p.limb((ox - 7.5, oy), 1.7, (ox + 5.0, oy), 1.8, wrap);
        p.inside();
        for dx in [-6, -3, 0, 3] {
            p.dots(
                &[
                    (ox as i32 + dx, oy as i32),
                    (ox as i32 + dx + 1, (oy - flip) as i32),
                ],
                accent,
                3,
            );
        }
        out.lay(&p);

        let (_, mut p) = blank();
        p.trail(
            &[
                (ox + 7.2, oy - flip * 4.0),
                (ox + 5.2, oy),
                (ox + 7.4, oy + flip * 3.2),
            ],
            1.5,
            1.2,
            guard,
        );
        p.ball((ox - 9.2, oy), (2.2, 2.1), guard);
        out.lay(&p);
    };

    draw_dagger(&mut out, 25.0, 25.0, 1.0);
    draw_dagger(&mut out, 16.0, 16.0, -1.0);

    match origin {
        Origin::Forge => {
            out.dot(47, 11, 0xfffbd4);
            out.dot(56, 29, 0xfffbd4);
        }
        Origin::Blood => {
            // Par de pétalas coladas junto à guarda de cada adaga.
            petal(&mut out, (23.8, 11.6), 2.1, 1.2);
            petal(&mut out, (26.2, 12.2), 1.6, 1.0);
            petal(&mut out, (32.8, 28.6), 2.1, 1.2);
            petal(&mut out, (35.2, 28.2), 1.6, 1.0);
        }
        Origin::Venom => {
            out.dot(21, 16, TOXIC.0[4]);
            out.dot(30, 25, TOXIC.0[4]);
        }
        Origin::Smith => {
            out.dot(46, 11, 0xffffff);
            out.dot(55, 29, 0xffffff);
        }
    }

    out.outlined(INK)
}

/// Fim de Tarde: arco recurvo esguio com flecha apoiada na corda.
/// Empunhadura na mão, em (16, 16); a corda puxada fecha no entalhe, em (2, 16).
fn fim_de_tarde(origin: Origin) -> Sheet {
    const NOCK: f32 = 2.5;
    let (limbs, riser, tips, string_c, shaft, head, fletch) = match origin {
        Origin::Smith => (WOOD, LEATHER, GOLD, CLOTH.0[3], STRAW, STEEL, AUTUMN),
        Origin::Forge => (SOOT, IRON, HOT, EMBER.0[3], IRON, HOT, EMBER),
        Origin::Blood => (GARNET, GOLD, PINK, PINK.0[3], GARNET, PINK, ROSE),
        Origin::Venom => (VIOLET, MOSS_V, TOXIC, TOXIC.0[3], VIOLET, FANG, TOXIC),
    };
    let mut out = Sheet::new(80, 32);

    // Corda esticada das pontas recurvas até o entalhe em (16, 16).
    let (_, mut p) = blank();
    p.line((6.4, 4.0), (NOCK, 16.0), CLOTH, 3);
    p.line((NOCK, 16.0), (6.4, 28.0), CLOTH, 3);
    out.lay(&p);
    for y in 3..29 {
        for x in 0..8 {
            if out.full(x, y) {
                out.dot(x, y, string_c);
            }
        }
    }

    // Hastes recurvas suaves com transição elegante até as pontas voltadas à frente.
    let (_, mut p) = blank();
    let upper = [
        (16.5, 13.0),
        (15.5, 9.2),
        (12.0, 6.4),
        (8.0, 4.8),
        (6.6, 3.8),
        (10.8, 2.5),
    ];
    let lower = [
        (16.5, 19.0),
        (15.5, 22.8),
        (12.0, 25.6),
        (8.0, 27.2),
        (6.6, 28.2),
        (10.8, 29.5),
    ];
    p.trail(&upper, 1.9, 1.1, limbs);
    p.trail(&lower, 1.9, 1.1, limbs);
    p.inside();
    match origin {
        Origin::Forge => {
            p.line((15.0, 9.5), (8.0, 4.8), HOT, 3);
            p.line((15.0, 22.5), (8.0, 27.2), HOT, 3);
        }
        Origin::Venom => {
            p.line((14.0, 8.2), (12.2, 6.8), MOSS_V, 3);
            p.line((9.5, 5.4), (7.6, 4.6), TOXIC, 3);
            p.line((14.0, 23.8), (12.2, 25.2), MOSS_V, 3);
            p.line((9.5, 26.6), (7.6, 27.4), TOXIC, 3);
        }
        Origin::Blood => {
            p.line((15.0, 9.5), (8.5, 5.0), ROSE, 3);
            p.line((15.0, 22.5), (8.5, 27.0), ROSE, 3);
        }
        Origin::Smith => {
            p.line((15.0, 9.5), (9.0, 5.2), WOOD, 4);
            p.line((15.0, 22.5), (9.0, 26.8), WOOD, 4);
        }
    }
    out.lay(&p);

    // Pontas recurvas (siyah) metálicas.
    let (_, mut p) = blank();
    p.limb((6.8, 3.8), 1.3, (11.0, 2.5), 1.0, tips);
    p.limb((6.8, 28.2), 1.3, (11.0, 29.5), 1.0, tips);
    out.lay(&p);

    // Empunhadura central esguia em (16.5, 16).
    let (_, mut p) = blank();
    p.limb((16.5, 11.8), 2.2, (16.5, 20.2), 2.2, riser);
    p.inside();
    for y in [14, 16, 18] {
        p.line((15.0, y as f32), (18.0, y as f32), tips, 3);
    }
    out.lay(&p);

    // Flecha fina do entalhe até a ponta, passando por cima da empunhadura.
    let (_, mut p) = blank();
    p.poly(
        &[(1.2, 16.0), (6.6, 13.0), (8.6, 14.5), (4.2, 16.0)],
        fletch,
        3,
    );
    p.poly(
        &[(1.2, 16.0), (6.6, 19.0), (8.6, 17.5), (4.2, 16.0)],
        fletch,
        2,
    );
    p.limb((NOCK, 16.0), 0.95, (38.0, 16.0), 0.95, shaft);
    p.poly(
        &[(35.5, 12.6), (46.5, 16.0), (35.5, 19.4), (38.2, 16.0)],
        head,
        3,
    );
    p.inside();
    p.line((37.0, 15.2), (45.2, 16.0), head, 4);
    if origin == Origin::Forge {
        p.line((19.0, 15.2), (36.0, 15.2), IRON, 4);
    }
    out.lay(&p);

    if origin == Origin::Blood {
        petal(&mut out, (12.5, 6.2), 2.1, 1.3);
        petal(&mut out, (12.5, 25.8), 2.1, 1.3);
    }
    out.dot(44, 16, 0xffffff);
    out.outlined(INK)
}

/// Vela de Osso: cajado de osso com cálice de costelas e chama de vela em gota.
/// Mão no cabo enrolado em (16, 16).
fn vela_de_osso(origin: Origin) -> Sheet {
    let (bone, wrap, collar, wax, flame) = match origin {
        Origin::Smith => (BONE, LEATHER, IRON, CLOTH, EMBER),
        Origin::Forge => (SOOT, IRON, HOT, SOOT, HOT),
        Origin::Blood => (BONE, GARNET, GOLD, BONE, GARNET),
        Origin::Venom => (FANG, VIOLET, VIOLET, FANG, TOXIC),
    };
    let mut out = Sheet::new(80, 32);

    let (_, mut p) = blank();
    p.limb((6.0, 16.0), 2.1, (54.0, 16.0), 2.3, bone);
    p.ball((6.2, 14.8), (2.3, 2.1), bone);
    p.ball((6.2, 17.2), (2.3, 2.1), bone);
    p.ball((32.0, 16.0), (2.7, 2.7), bone);
    p.ball((46.0, 16.0), (2.6, 2.7), bone);
    p.inside();
    match origin {
        Origin::Forge => {
            p.line((25.0, 16.0), (52.0, 16.0), HOT, 3);
            p.line((9.0, 14.4), (52.0, 14.4), IRON, 3);
        }
        Origin::Venom => {
            for x in [27, 33, 39, 45] {
                p.dots(&[(x, 15), (x + 1, 16), (x + 2, 17)], VIOLET, 3);
            }
        }
        Origin::Blood => {
            p.line((45.0, 16.0), (53.5, 16.0), GARNET, 2);
        }
        Origin::Smith => {
            p.line((9.0, 14.5), (52.0, 14.5), BONE, 4);
        }
    }
    out.lay(&p);

    let (_, mut p) = blank();
    p.limb((11.5, 16.0), 2.5, (22.5, 16.0), 2.5, wrap);
    p.inside();
    for x in [13, 16, 19] {
        let trim = if origin == Origin::Venom {
            TOXIC
        } else {
            collar
        };
        p.line((x as f32, 13.6), (x as f32 + 1.5, 18.4), trim, 3);
    }
    out.lay(&p);

    // Costelas curtas abraçando o prato que apara a cera.
    let (_, mut p) = blank();
    p.trail(&[(49.0, 14.5), (51.5, 10.0), (57.0, 9.0)], 1.8, 1.0, bone);
    p.trail(&[(49.0, 17.5), (51.5, 22.0), (57.0, 23.0)], 1.8, 1.0, bone);
    out.lay(&p);
    let (_, mut p) = blank();
    p.limb((53.8, 11.6), 1.6, (53.8, 20.4), 1.6, collar);
    out.lay(&p);

    // Vela: coto de cera mais fino que o prato, com uma gota escorrida.
    let (_, mut p) = blank();
    p.poly(
        &[(55.4, 13.0), (64.6, 13.0), (64.6, 19.0), (55.4, 19.0)],
        wax,
        3,
    );
    p.limb((60.0, 18.6), 1.0, (60.0, 21.0), 1.3, wax);
    p.inside();
    p.line((55.4, 13.0), (64.6, 13.0), wax, 4);
    p.line((55.4, 17.6), (64.0, 17.6), wax, 2);
    p.line((55.4, 18.6), (58.4, 18.6), wax, 1);
    p.line((64.0, 13.0), (64.0, 19.0), wax, 1);
    match origin {
        Origin::Forge => {
            p.line((60.0, 18.0), (60.0, 21.0), HOT, 3);
            p.line((64.0, 13.0), (64.0, 19.0), HOT, 3);
        }
        Origin::Blood => {
            p.line((64.0, 13.0), (64.0, 19.0), GARNET, 2);
            p.line((59.0, 13.6), (63.0, 13.6), GARNET, 3);
        }
        Origin::Venom => {
            p.line((56.0, 13.8), (63.0, 13.8), TOXIC, 3);
        }
        Origin::Smith => {}
    }
    out.lay(&p);

    // Pavio entre a cera e a chama, para a chama não se confundir com a vela.
    out.rect(65, 16, 2, 1, INK);

    let (_, mut p) = blank();
    p.ball((69.4, 16.0), (3.2, 4.2), flame);
    p.poly(
        &[
            (68.6, 12.0),
            (73.5, 13.4),
            (77.6, 15.4),
            (72.6, 18.6),
            (68.8, 19.9),
        ],
        flame,
        2,
    );
    p.inside();
    p.ball((69.4, 16.0), (2.4, 3.0), flame);
    p.poly(
        &[(69.0, 13.6), (74.8, 15.6), (69.0, 18.4)],
        if origin == Origin::Blood { PINK } else { flame },
        3,
    );
    p.ball(
        (69.0, 16.0),
        (1.8, 1.9),
        if origin == Origin::Blood { GOLD } else { flame },
    );
    out.lay(&p);

    if origin == Origin::Blood {
        petal(&mut out, (52.0, 8.6), 2.1, 1.3);
        petal(&mut out, (52.0, 23.4), 2.1, 1.3);
    }
    out.dot(68, 16, 0xffffff);
    out.dot(69, 16, 0xffffff);
    out.dot(69, 15, 0xfffbd4);
    out.outlined(INK)
}

/// Caminho Longo: bastão cilíndrico de madeira com ponteiras metálicas retas e faixas rentes.
/// Mão principal em (16, 16), apoio secundário em (49, 16).
fn caminho_longo(origin: Origin) -> Sheet {
    let (shaft, wrap, cap, ring, accent) = match origin {
        Origin::Smith => (WOOD, CLOTH, STEEL, GOLD, RED),
        Origin::Forge => (SOOT, IRON, IRON, HOT, EMBER),
        Origin::Blood => (BLOOD, NAVY, GOLD, GARNET, PINK),
        Origin::Venom => (MOSS_V, VIOLET, VIOLET, TOXIC, TOXIC),
    };
    let mut out = Sheet::new(80, 32);

    let (_, mut p) = blank();
    p.poly(
        &[(12.0, 14.0), (66.0, 14.0), (66.0, 18.0), (12.0, 18.0)],
        shaft,
        2,
    );
    p.inside();
    p.poly(
        &[(12.0, 14.0), (66.0, 14.0), (66.0, 15.4), (12.0, 15.4)],
        shaft,
        3,
    );
    p.poly(
        &[(12.0, 17.0), (66.0, 17.0), (66.0, 18.0), (12.0, 18.0)],
        shaft,
        1,
    );
    match origin {
        Origin::Forge => {
            for x in [29, 36, 43, 57] {
                p.line((x as f32, 13.8), (x as f32 + 2.0, 18.0), HOT, 3);
            }
        }
        Origin::Venom => {
            for x in [28, 33, 38, 43, 56, 61] {
                p.dots(&[(x, 15), (x + 1, 16), (x + 1, 17)], VIOLET, 3);
            }
        }
        Origin::Blood => {
            p.line((25.0, 15.6), (65.0, 15.6), GARNET, 3);
        }
        Origin::Smith => {
            for x in [28, 37, 57] {
                p.line((x as f32, 15.2), (x as f32 + 5.0, 15.8), WOOD, 1);
            }
        }
    }
    out.lay(&p);

    let (_, mut p) = blank();
    for (x0, x1) in [(13.0, 23.0), (45.0, 53.0)] {
        p.poly(&[(x0, 13.6), (x1, 13.6), (x1, 18.4), (x0, 18.4)], wrap, 2);
    }
    p.inside();
    for x in [14, 17, 20, 46, 49] {
        p.line((x as f32, 13.2), (x as f32 + 2.0, 18.8), accent, 3);
    }
    out.lay(&p);

    let (_, mut p) = blank();
    p.poly(
        &[
            (2.6, 13.6),
            (4.6, 11.8),
            (12.2, 11.8),
            (12.2, 20.2),
            (4.6, 20.2),
            (2.6, 18.4),
        ],
        cap,
        2,
    );
    p.poly(
        &[
            (65.8, 11.8),
            (75.0, 11.8),
            (77.4, 14.0),
            (77.4, 18.0),
            (75.0, 20.2),
            (65.8, 20.2),
        ],
        cap,
        2,
    );
    p.inside();
    p.poly(
        &[(2.6, 11.8), (12.2, 11.8), (12.2, 14.4), (2.6, 14.4)],
        cap,
        4,
    );
    p.poly(
        &[(65.8, 11.8), (77.4, 11.8), (77.4, 14.4), (65.8, 14.4)],
        cap,
        4,
    );
    p.poly(
        &[(2.6, 18.0), (12.2, 18.0), (12.2, 20.2), (2.6, 20.2)],
        cap,
        1,
    );
    p.poly(
        &[(65.8, 18.0), (77.4, 18.0), (77.4, 20.2), (65.8, 20.2)],
        cap,
        1,
    );
    if origin == Origin::Forge {
        // Pontas aquecidas em brasa nas extremidades de ferro enegrecido.
        p.poly(
            &[(2.6, 13.6), (6.5, 12.4), (6.5, 19.6), (2.6, 18.4)],
            HOT,
            3,
        );
        p.poly(
            &[(73.0, 12.0), (77.4, 14.0), (77.4, 18.0), (73.0, 20.0)],
            HOT,
            3,
        );
    }
    out.lay(&p);

    let (_, mut p) = blank();
    p.poly(
        &[(11.0, 11.0), (13.0, 11.0), (13.0, 21.0), (11.0, 21.0)],
        ring,
        3,
    );
    p.poly(
        &[(65.0, 11.0), (67.0, 11.0), (67.0, 21.0), (65.0, 21.0)],
        ring,
        3,
    );
    p.poly(
        &[(72.6, 11.8), (74.2, 11.8), (74.2, 20.2), (72.6, 20.2)],
        ring,
        3,
    );
    out.lay(&p);

    if origin == Origin::Blood {
        // Pétalas delicadas acompanhando a haste sem criar silhueta de guarda de espada.
        petal(&mut out, (62.8, 11.6), 2.1, 1.1);
        petal(&mut out, (69.2, 20.4), 2.0, 1.1);
    }
    if origin == Origin::Forge {
        out.dot(76, 15, 0xfffbd4);
        out.dot(75, 16, 0xfffbd4);
        out.dot(4, 15, 0xfffbd4);
    }
    out.outlined(INK)
}

/// Mãos Vazias: par de punhos enfaixados em guarda, com os dedos de fora e fitas soltas.
/// Punho da frente na mão, em (16, 16); o outro abaixo e à frente, em (35, 23).
fn maos_vazias(origin: Origin) -> Sheet {
    // Em Forja usamos ferro forjado (`IRON`) com faixas em brasa para ler bem na pedra escura.
    let (cloth, strap, cuff) = match origin {
        Origin::Smith => (CLOTH, LEATHER, RED),
        Origin::Forge => (IRON, HOT, EMBER),
        Origin::Blood => (GARNET, PINK, GOLD),
        Origin::Venom => (VIOLET, TOXIC, TOXIC),
    };
    let wraps = Wraps {
        cloth,
        strap,
        cuff,
        skin: SKIN,
    };
    let mut out = Sheet::new(80, 32);

    let draw = |out: &mut Sheet, cx: f32, cy: f32| {
        // Fita solta atrás do pulso.
        let (_, mut p) = blank();
        p.trail(
            &[
                (cx - 10.0, cy + 1.0),
                (cx - 12.0, cy + 5.0),
                (cx - 14.5, cy + 3.8),
                (cx - 17.0, cy + 6.0),
            ],
            1.3,
            0.9,
            cloth,
        );
        out.lay(&p);
        fist(out, cx, cy, 1.0, wraps);
    };

    draw(&mut out, 35.0, 23.0);
    draw(&mut out, 18.5, 14.5);

    if origin == Origin::Blood {
        petal(&mut out, (27.5, 8.0), 2.1, 1.3);
        petal(&mut out, (21.0, 25.0), 2.1, 1.3);
    }

    out.outlined(INK)
}
