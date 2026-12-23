//! O que os inimigos deixam ao cair: nove amuletos e a gota de vida. E os bônus dos chefes.

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const VIAL: Ramp = Ramp([0x4a0a1e, 0x9a1430, 0xd8264a, 0xff6a7a, 0xffd6d8]);

/// O cordão que segura os amuletos.
fn cord(s: &mut Sheet, y: f32) {
    let mut p = Part::of(s);
    p.trail(
        &[(16.0, y), (10.0, 6.0), (16.0, 3.0), (22.0, 6.0), (16.0, y)],
        0.8,
        0.8,
        LEATHER,
    );
    s.lay_soft(&p);
}

fn fang() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 11.0);
    let mut p = Part::of(&s);
    let curve: [Point; 4] = [(14.0, 11.0), (14.5, 17.0), (17.0, 22.5), (21.5, 27.0)];
    p.trail(&curve, 4.6, 0.7, BONE);
    s.lay(&p);
    let mut top = Part::of(&s);
    top.limb((10.5, 11.0), 2.0, (18.5, 10.0), 2.0, GOLD);
    s.lay(&top);
    let mut tip = Part::of(&s);
    tip.limb((19.5, 25.0), 1.2, (21.6, 27.2), 0.6, VIAL);
    s.lay_soft(&tip);
    s.outlined(INK)
}

fn shell() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 9.0);
    // Três costelas presas a um osso do meio.
    for y in [12.0, 17.0, 22.0] {
        let wide = 9.5 - (y - 12.0) * 0.28;
        for side in [-1.0, 1.0] {
            let mut p = Part::of(&s);
            let at = |x: f32, dy: f32| (16.0 + side * x, y + dy);
            p.trail(
                &[at(1.0, 0.0), at(wide * 0.7, -0.6), at(wide, 3.6)],
                1.9,
                1.1,
                BONE,
            );
            s.lay(&p);
        }
    }
    let mut p = Part::of(&s);
    p.limb((16.0, 9.0), 2.1, (16.0, 27.0), 1.6, IRON);
    s.lay(&p);
    s.outlined(INK)
}

fn heart() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 10.0);
    let mut p = Part::of(&s);
    p.poly(&[(7.4, 18.0), (24.6, 18.0), (16.0, 28.0)], JADE, 2);
    p.ball((11.6, 15.6), (5.2, 5.0), JADE);
    p.ball((20.4, 15.6), (5.2, 5.0), JADE);
    p.inside();
    p.limb((16.0, 15.0), 0.6, (16.0, 26.0), 0.5, LEAF);
    p.limb((16.0, 21.0), 0.5, (20.5, 17.0), 0.4, LEAF);
    p.limb((16.0, 19.0), 0.5, (12.0, 16.0), 0.4, LEAF);
    s.lay(&p);
    s.dot(10, 13, 0xffffff);
    s.dot(11, 13, 0xd8ffc4);
    s.outlined(INK)
}

fn feather() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    let vane: [Point; 6] = [
        (24.0, 4.0),
        (26.0, 11.0),
        (20.0, 20.0),
        (11.0, 24.0),
        (10.0, 17.0),
        (15.0, 9.0),
    ];
    p.lit(&vane, WISP);
    s.lay(&p);
    let mut quill = Part::of(&s);
    quill.limb((23.0, 6.0), 0.5, (6.5, 28.0), 0.9, CLOTH);
    s.lay_soft(&quill);
    // Falhas na pena.
    for (x, y) in [(23, 15), (22, 16), (12, 14), (13, 14), (17, 21), (17, 22)] {
        s.dot(x, y, 0x3b7be0);
    }
    s.outlined(INK)
}

fn vial() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut glass = Part::of(&s);
    glass.limb((16.0, 8.0), 3.0, (16.0, 14.0), 3.0, STEEL);
    glass.ball((16.0, 20.0), (8.0, 7.6), STEEL);
    s.lay(&glass);
    let mut blood = Part::of(&s);
    blood.ball((16.0, 20.8), (6.4, 5.8), VIAL);
    s.lay_soft(&blood);
    let mut cork = Part::of(&s);
    cork.limb((14.0, 5.6), 2.2, (18.0, 5.6), 2.2, LEATHER);
    s.lay(&cork);
    for (x, y) in [(11, 17), (11, 18), (12, 16)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

fn coin() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.ball((16.0, 16.0), (10.5, 10.5), GOLD);
    p.inside();
    p.disc((16.0, 16.0), (7.8, 7.8), GOLD, 1);
    p.disc((16.0, 16.0), (7.0, 7.0), GOLD, 2);
    s.lay(&p);
    // O furo quadrado das moedas antigas.
    s.rect(13, 13, 6, 6, INK);
    for k in 0..6 {
        s.dot(13 + k, 18, 0xb0702a);
        s.dot(18, 13 + k, 0xb0702a);
    }
    for (x, y) in [
        (15, 10),
        (16, 10),
        (15, 21),
        (16, 21),
        (10, 15),
        (10, 16),
        (21, 15),
        (21, 16),
    ] {
        s.dot(x, y, 0xfffbd0);
    }
    s.outlined(INK)
}

fn orb() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.poly(&[(16.0, 7.0), (21.0, 17.0), (11.0, 17.0)], JADE, 3);
    p.ball((16.0, 19.0), (5.8, 5.8), JADE);
    s.lay(&p);
    for (x, y) in [(13, 17), (13, 18), (14, 16)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(0x0f3d4d)
}

fn ember() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 10.0);
    let mut p = Part::of(&s);
    p.poly(
        &[
            (16.0, 8.0),
            (23.0, 14.0),
            (24.5, 21.0),
            (17.0, 28.0),
            (9.0, 24.0),
            (8.0, 15.0),
        ],
        IRON,
        1,
    );
    p.inside();
    p.poly(
        &[(16.0, 11.0), (21.0, 16.0), (17.0, 25.0), (11.0, 20.0)],
        EMBER,
        2,
    );
    p.poly(
        &[(16.0, 14.0), (19.0, 17.0), (16.0, 22.0), (13.0, 19.0)],
        EMBER,
        4,
    );
    s.lay(&p);
    for (x, y) in [(10, 14), (23, 20), (13, 26)] {
        s.dot(x, y, 0xff8b36);
    }
    s.outlined(INK)
}

fn tear() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 9.0);
    let mut p = Part::of(&s);
    p.poly(&[(16.0, 8.0), (22.5, 19.0), (9.5, 19.0)], VIAL, 3);
    p.ball((16.0, 20.5), (7.2, 7.2), VIAL);
    s.lay(&p);
    let mut cap = Part::of(&s);
    cap.limb((13.5, 9.0), 1.8, (18.5, 9.0), 1.8, GOLD);
    s.lay(&cap);
    for (x, y) in [(12, 18), (12, 19), (13, 17)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

fn scale() -> Sheet {
    let mut s = Sheet::new(32, 32);
    cord(&mut s, 9.0);
    for (x, y, r) in [(11.5, 15.0, 6.0), (20.5, 15.0, 6.0), (16.0, 20.5, 7.4)] {
        let mut p = Part::of(&s);
        p.poly(
            &[(x - r, y - 2.0), (x + r, y - 2.0), (x, y + r * 1.15)],
            PURPLE,
            2,
        );
        p.ball((x, y - 1.0), (r, r * 0.8), PURPLE);
        p.inside();
        p.line((x, y - r), (x, y + r), PURPLE, 4);
        s.lay(&p);
    }
    s.outlined(INK)
}

/// Os bônus dos chefes, em quadros de 32×32, na ordem de `Boon`.
pub fn boons() -> Sheet {
    let mut frames = Vec::new();
    let mut add = |draw: &dyn Fn(&mut Part)| {
        let mut s = Sheet::new(32, 32);
        let mut p = Part::of(&s);
        draw(&mut p);
        s.lay(&p);
        frames.push(s.outlined(INK));
    };
    // Pele de ferro: um escudo.
    add(&|p| {
        p.lit(
            &[
                (6.0, 6.0),
                (26.0, 6.0),
                (25.0, 18.0),
                (16.0, 28.0),
                (7.0, 18.0),
            ],
            IRON,
        );
        p.inside();
        p.poly(
            &[
                (11.0, 10.0),
                (21.0, 10.0),
                (20.0, 17.0),
                (16.0, 22.0),
                (12.0, 17.0),
            ],
            EMBER,
            2,
        );
    });
    // Braço da bigorna: um martelo.
    add(&|p| {
        p.limb((8.0, 27.0), 1.8, (19.0, 13.0), 1.8, WOOD);
        p.limb((13.0, 6.5), 5.0, (25.0, 16.0), 5.0, IRON);
        p.limb((11.0, 5.0), 3.0, (13.0, 6.5), 4.0, EMBER);
    });
    // Fôlego do fole: três ventos.
    add(&|p| {
        for (y, x) in [(9.0, 26.0), (16.0, 22.0), (23.0, 26.0)] {
            p.trail(
                &[
                    (5.0, y),
                    (14.0, y - 2.0),
                    (x - 2.0, y),
                    (x, y - 4.0),
                    (x - 4.0, y - 5.0),
                ],
                2.2,
                0.8,
                WISP,
            );
        }
    });
    // Sangue espesso: um coração.
    add(&|p| {
        p.poly(&[(6.6, 17.0), (25.4, 17.0), (16.0, 28.0)], VIAL, 2);
        p.ball((11.2, 13.6), (6.0, 6.0), VIAL);
        p.ball((20.8, 13.6), (6.0, 6.0), VIAL);
    });
    // Sede mansa: uma taça.
    add(&|p| {
        p.limb((16.0, 18.0), 1.6, (16.0, 27.0), 1.6, GOLD);
        p.limb((11.0, 27.5), 1.6, (21.0, 27.5), 1.6, GOLD);
        p.lit(&[(7.0, 7.0), (25.0, 7.0), (21.0, 19.0), (11.0, 19.0)], GOLD);
        p.inside();
        p.poly(
            &[(7.0, 9.0), (25.0, 9.0), (24.0, 13.0), (8.0, 13.0)],
            VIAL,
            2,
        );
    });
    // Véu rubro: uma lua com gotas.
    add(&|p| {
        p.ball((16.0, 16.0), (10.5, 10.5), VIAL);
        p.disc((20.0, 13.0), (8.4, 8.4), NIGHT, 1);
        for (x, y) in [(20.0, 11.0), (23.0, 17.0), (18.0, 17.0)] {
            p.ball((x, y), (1.6, 2.2), VIAL);
        }
    });
    // Pele nova: três escamas claras.
    add(&|p| {
        for (x, y) in [(11.0, 11.0), (21.0, 11.0), (16.0, 19.0)] {
            p.poly(&[(x - 6.4, y), (x + 6.4, y), (x, y + 9.0)], PURPLE, 2);
            p.ball((x, y - 1.0), (6.4, 4.8), PURPLE);
            p.line((x, y - 5.0), (x, y + 8.0), PURPLE, 4);
        }
    });
    // Presa paciente: um dente com veneno na ponta.
    add(&|p| {
        p.trail(
            &[(9.0, 6.0), (17.0, 9.0), (21.0, 15.0), (20.0, 22.0)],
            5.4,
            1.0,
            BONE,
        );
        p.ball((19.6, 25.0), (3.2, 3.4), JADE);
    });
    // Escama dourada: uma só, que brilha.
    add(&|p| {
        p.poly(&[(6.0, 12.0), (26.0, 12.0), (16.0, 28.0)], GOLD, 2);
        p.ball((16.0, 11.0), (10.0, 7.4), GOLD);
        p.inside();
        p.line((16.0, 4.0), (16.0, 27.0), GOLD, 4);
        p.disc((12.0, 9.0), (2.4, 1.6), GOLD, 4);
    });
    Sheet::grid(&frames, frames.len())
}

/// Quadros de 32×32, na ordem de `CharmKind`, e no fim a gota.
pub fn loot() -> Sheet {
    let frames = [
        fang(),
        shell(),
        heart(),
        feather(),
        vial(),
        coin(),
        ember(),
        tear(),
        scale(),
        orb(),
    ];
    Sheet::grid(&frames, frames.len())
}
