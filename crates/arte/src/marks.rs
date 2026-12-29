//! Marcas pequenas (32×32) para o que as cinco armas novas guardam, acrescentadas a `souls.png`.
//! Ordem dos pares (aceso, apagado):
//! 21-22: adagas afiadas (Duas Irmãs)
//! 23-24: flechas seguidas, até 5 (Fim de Tarde)
//! 25-26: velas, até 3 (Vela de Osso)
//! 27-28: bastão alternado (Caminho Longo)
//! 29-30: punhos aquecidos (Mãos Vazias)

use crate::ink::{INK, Part, Ramp, Sheet, paint::*};

const WIND: Ramp = Ramp([0x1f4a6a, 0x4a9cc0, 0x8fdcf0, 0xd2f6ff, 0xffffff]);

/// Mesmo cinza-azulado usado em `souls.rs` para uma marca gasta ou apagada.
fn dimmed(sheet: &Sheet) -> Sheet {
    let mut out = sheet.clone();
    for p in &mut out.pixels {
        if p[3] > 0 {
            let light = (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3;
            let v = 52 + light / 5;
            *p = [v as u8, v as u8, (v + 18) as u8, 255];
        }
    }
    out
}

/// Dez quadros de 32×32: cinco pares (aceso, apagado) na ordem das cinco armas novas.
pub fn all() -> Vec<Sheet> {
    let sharpened = sharpened_dagger();
    let arrow = arrow_streak();
    let pole = alternating_pole();
    let fist = warm_fist();
    vec![
        dimmed_pair(sharpened),
        dimmed_pair(arrow),
        [candle_lit(), candle_unlit()],
        dimmed_pair(pole),
        dimmed_pair(fist),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn dimmed_pair(full: Sheet) -> [Sheet; 2] {
    let empty = dimmed(&full);
    [full, empty]
}

/// Adaga curva afiada com estrela de brilho no fio (Duas Irmãs).
fn sharpened_dagger() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut p = Part::of(&s);
    p.poly(
        &[
            (9.8, 20.6),
            (13.6, 13.0),
            (19.6, 7.6),
            (26.6, 5.6),
            (22.8, 12.6),
            (17.8, 18.0),
            (13.2, 23.0),
        ],
        STEEL,
        2,
    );
    p.inside();
    p.poly(
        &[
            (10.2, 20.0),
            (13.6, 13.0),
            (19.6, 7.6),
            (26.6, 5.6),
            (18.6, 13.2),
        ],
        STEEL,
        4,
    );
    s.lay(&p);

    let mut hilt = Part::of(&s);
    hilt.limb((5.4, 26.2), 1.6, (10.4, 21.4), 1.7, NAVY);
    hilt.limb((8.2, 18.2), 1.5, (14.4, 24.4), 1.5, GOLD);
    s.lay(&hilt);

    let mut glint = Part::of(&s);
    let (gx, gy) = (20.4, 9.2);
    glint.poly(
        &[
            (gx, gy - 5.2),
            (gx + 1.4, gy - 1.4),
            (gx + 5.2, gy),
            (gx + 1.4, gy + 1.4),
            (gx, gy + 5.2),
            (gx - 1.4, gy + 1.4),
            (gx - 5.2, gy),
            (gx - 1.4, gy - 1.4),
        ],
        GOLD,
        4,
    );
    s.lay(&glint);
    s.dot(20, 9, 0xffffff);
    s.dot(21, 9, 0xffffff);
    s.outlined(INK)
}

/// Flecha brilhante para a contagem de até 5 flechas seguidas (Fim de Tarde).
fn arrow_streak() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut fletch = Part::of(&s);
    fletch.poly(
        &[(4.6, 22.8), (11.0, 18.4), (11.6, 21.0), (6.4, 25.4)],
        AUTUMN,
        3,
    );
    fletch.poly(
        &[(7.0, 26.0), (11.6, 21.0), (13.6, 22.4), (9.6, 27.4)],
        AUTUMN,
        2,
    );
    s.lay(&fletch);

    let mut arrow = Part::of(&s);
    arrow.limb((8.2, 23.8), 1.25, (21.6, 10.4), 1.25, STRAW);
    arrow.poly(
        &[(17.0, 7.6), (27.2, 4.8), (24.4, 15.0), (21.2, 10.8)],
        GOLD,
        3,
    );
    arrow.inside();
    arrow.line((18.8, 8.6), (26.2, 5.6), GOLD, 4);
    s.lay(&arrow);

    s.dot(25, 6, 0xffffff);
    s.dot(24, 7, 0xffffff);
    s.outlined(INK)
}

/// Vela de osso acesa (até 3 velas para a Vela de Osso).
fn candle_lit() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut wax = Part::of(&s);
    wax.lit(
        &[(11.0, 15.0), (21.0, 15.0), (21.4, 27.4), (10.6, 27.4)],
        BONE,
    );
    wax.ball((12.4, 21.2), (1.8, 2.6), BONE);
    wax.ball((19.4, 18.6), (1.5, 2.0), BONE);
    wax.inside();
    wax.line((13.0, 16.0), (13.0, 26.5), BONE, 4);
    s.lay(&wax);

    let mut flame = Part::of(&s);
    flame.poly(
        &[
            (16.0, 4.0),
            (20.6, 10.6),
            (19.6, 15.0),
            (16.0, 16.4),
            (12.4, 15.0),
            (11.4, 10.6),
        ],
        EMBER,
        2,
    );
    flame.inside();
    flame.poly(
        &[(16.0, 7.4), (18.6, 12.2), (16.0, 15.4), (13.4, 12.2)],
        EMBER,
        3,
    );
    flame.ball((16.0, 13.0), (1.8, 2.0), EMBER);
    s.lay(&flame);

    s.dot(16, 12, 0xffffff);
    s.dot(16, 13, 0xffffff);
    s.outlined(INK)
}

/// Vela apagada: mesmo corpo de vela com pavio curto apagado e luz suave para ler na pedra escura.
fn candle_unlit() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut wax = Part::of(&s);
    wax.lit(
        &[(11.0, 15.0), (21.0, 15.0), (21.4, 27.4), (10.6, 27.4)],
        BONE,
    );
    wax.ball((12.4, 21.2), (1.8, 2.6), BONE);
    wax.ball((19.4, 18.6), (1.5, 2.0), BONE);
    wax.inside();
    wax.line((13.0, 16.0), (13.0, 26.5), BONE, 4);
    s.lay(&wax);

    let mut wick = Part::of(&s);
    wick.limb((16.0, 11.4), 0.9, (16.0, 15.0), 0.9, NIGHT);
    s.lay(&wick);

    dimmed(&s.outlined(INK))
}

/// Bastão alternado (Caminho Longo): bastão inclinado com duas setas curvas em ciclo (leve/pesado).
fn alternating_pole() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut arcs = Part::of(&s);
    arcs.trail(
        &[(6.0, 13.8), (8.8, 7.2), (16.2, 5.4), (22.0, 7.8)],
        1.3,
        1.6,
        WIND,
    );
    arcs.poly(&[(25.6, 10.2), (19.6, 9.8), (22.8, 4.6)], WIND, 4);

    arcs.trail(
        &[(26.0, 18.2), (23.2, 24.8), (15.8, 26.6), (10.0, 24.2)],
        1.3,
        1.6,
        GOLD,
    );
    arcs.poly(&[(6.4, 21.8), (12.4, 22.2), (9.2, 27.4)], GOLD, 4);
    s.lay(&arcs);

    let mut pole = Part::of(&s);
    pole.limb((6.6, 23.6), 2.0, (25.4, 8.4), 2.0, WOOD);
    pole.limb((5.4, 24.6), 2.3, (8.6, 22.0), 2.3, STEEL);
    pole.limb((23.4, 10.0), 2.3, (26.6, 7.4), 2.3, GOLD);
    s.lay(&pole);

    s.dot(23, 8, 0xffffff);
    s.dot(8, 23, 0xffffff);
    s.outlined(INK)
}

/// Punho aquecido (Mãos Vazias): punho cerrado erguido com línguas de calor em volta dos nós.
fn warm_fist() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut heat = Part::of(&s);
    heat.poly(
        &[
            (7.4, 21.6),
            (5.6, 13.8),
            (9.8, 7.2),
            (12.4, 9.6),
            (16.0, 3.6),
            (19.6, 9.6),
            (22.2, 7.2),
            (26.4, 13.8),
            (24.4, 21.8),
            (16.0, 24.4),
        ],
        EMBER,
        2,
    );
    heat.inside();
    heat.poly(
        &[
            (9.2, 18.0),
            (10.6, 9.6),
            (16.0, 6.0),
            (21.4, 9.6),
            (22.8, 18.0),
        ],
        EMBER,
        3,
    );
    s.lay(&heat);

    // Punho cerrado com quatro nós arredondados no topo, polegar dourado dobrado e pulso enfaixado.
    let mut fist = Part::of(&s);
    fist.poly(
        &[(12.2, 22.4), (19.8, 22.4), (19.4, 27.6), (12.6, 27.6)],
        CLOTH,
        2,
    );
    fist.lit(
        &[
            (9.6, 13.6),
            (11.6, 10.8),
            (20.4, 10.8),
            (22.6, 13.6),
            (22.0, 20.6),
            (19.2, 23.2),
            (12.8, 23.2),
            (10.0, 20.6),
        ],
        GOLD,
    );
    fist.inside();
    for x in [11.6, 14.5, 17.5, 20.4] {
        fist.ball((x, 12.6), (1.7, 1.8), GOLD);
    }
    for x in [13, 16, 19] {
        fist.line((x as f32, 11.4), (x as f32, 15.6), LEATHER, 1);
    }
    // Polegar dobrado no mesmo tom dourado quente com contorno firme.
    fist.poly(
        &[(10.4, 16.6), (18.8, 16.2), (18.4, 19.8), (10.6, 20.0)],
        GOLD,
        3,
    );
    fist.line((10.4, 16.4), (18.6, 16.2), LEATHER, 1);
    fist.line((10.6, 19.8), (18.4, 19.6), LEATHER, 1);
    fist.line((12.4, 24.4), (19.4, 25.6), RED, 2);
    s.lay(&fist);

    for (x, y) in [(16, 6), (11, 12), (14, 12), (17, 12), (20, 12)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}
