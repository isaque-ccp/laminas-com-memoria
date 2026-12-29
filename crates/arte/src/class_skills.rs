//! Ícones das oito skills das quatro classes novas, em quadros de 32×32.
//! Ordem fixa: Kunai, Passo Sombrio, Chuva de Flechas, Tiro Recuado, Bola de Fogo,
//! Prisão de Gelo, Palma de Vento e Cem Punhos.

use crate::hands::{Wraps, fist, palm};
use crate::ink::{INK, Part, Ramp, Sheet, paint::*};

const MOON: Ramp = Ramp([0x2a1a6e, 0x6c62b8, 0xb8b0f4, 0xe8e4ff, 0xffffff]);
const FROST: Ramp = Ramp([0x18346e, 0x2f6ec4, 0x66b8f2, 0xb8ecff, 0xffffff]);
const WIND: Ramp = Ramp([0x154a5c, 0x2890a8, 0x66d4e0, 0xbcf8ff, 0xffffff]);

/// Kunai (Assassino): faca losangular de arremesso voando em diagonal com argola e fita rubra.
pub fn kunai() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut wake = Part::of(&s);
    wake.trail(&[(3.2, 18.8), (8.8, 15.2), (14.0, 12.6)], 0.8, 1.3, WISP);
    wake.trail(&[(11.6, 27.6), (17.2, 23.2), (21.6, 19.6)], 0.8, 1.3, BLUE);
    wake.trail(&[(7.0, 25.0), (4.4, 27.2), (3.4, 23.8)], 1.3, 1.5, RED);
    s.lay(&wake);

    let mut hilt = Part::of(&s);
    hilt.limb((9.0, 23.0), 1.5, (14.4, 17.6), 1.6, IRON);
    hilt.ball((6.6, 25.4), (3.4, 3.4), STEEL);
    hilt.inside();
    hilt.disc((6.6, 25.4), (1.5, 1.5), NIGHT, 0);
    s.lay(&hilt);

    let mut blade = Part::of(&s);
    blade.poly(
        &[
            (13.2, 16.0),
            (18.0, 10.0),
            (28.4, 3.8),
            (22.2, 14.2),
            (16.2, 19.0),
        ],
        STEEL,
        2,
    );
    blade.inside();
    blade.poly(
        &[(13.2, 16.0), (18.0, 10.0), (28.4, 3.8), (15.4, 17.4)],
        STEEL,
        4,
    );
    blade.line((15.2, 16.8), (26.4, 5.6), IRON, 1);
    s.lay(&blade);

    s.dot(26, 5, 0xffffff);
    s.dot(27, 4, 0xffffff);
    s.dot(18, 11, 0xffffff);
    s.dot(4, 25, 0xffa184);
    s.outlined(INK)
}

/// Passo Sombrio (Assassino): vulto encapuzado virado à direita surgindo da névoa roxa com corte.
pub fn passo_sombrio() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Rastros de sombra e teleporte correndo da esquerda para o vulto (sem projeção de "bico").
    let mut wisps = Part::of(&s);
    wisps.trail(&[(3.2, 14.0), (7.6, 14.2), (11.2, 15.0)], 0.9, 1.8, PURPLE);
    wisps.trail(&[(3.6, 20.6), (8.4, 20.2), (12.0, 19.4)], 1.0, 2.2, NIGHT);
    wisps.trail(&[(4.4, 26.0), (10.2, 24.6), (14.4, 22.8)], 1.2, 2.6, PURPLE);
    s.lay(&wisps);

    // Capuz e manto do assassino em perfil voltado à direita, com abertura profunda para o rosto.
    let mut cloak = Part::of(&s);
    cloak.lit(
        &[
            (7.2, 11.4),
            (13.2, 5.2),
            (19.0, 6.8),
            (18.6, 13.4),
            (20.0, 16.8),
            (18.0, 26.2),
            (9.4, 25.8),
            (10.6, 15.2),
        ],
        PURPLE,
    );
    cloak.inside();
    // Abertura escura do capuz olhando para a direita.
    cloak.poly(
        &[(12.6, 8.2), (18.6, 8.4), (18.2, 13.6), (13.0, 13.4)],
        NIGHT,
        0,
    );
    // Friso iluminado na borda superior do capuz e gola rubra discreta nos ombros.
    cloak.line((8.8, 10.6), (13.6, 5.8), MOON, 3);
    cloak.line((10.4, 15.8), (19.2, 16.6), RED, 2);
    s.lay(&cloak);

    // Corte curvo brilhante de adaga rasgando à direita.
    let mut slash = Part::of(&s);
    slash.poly(
        &[
            (19.0, 4.6),
            (25.6, 8.2),
            (28.6, 16.2),
            (25.8, 24.6),
            (19.0, 27.6),
            (23.2, 21.0),
            (24.4, 16.0),
            (22.4, 10.0),
        ],
        MOON,
        4,
    );
    slash.inside();
    slash.poly(
        &[
            (20.2, 6.6),
            (24.6, 9.8),
            (26.4, 16.2),
            (23.8, 23.4),
            (24.4, 16.0),
        ],
        PINK,
        3,
    );
    s.lay(&slash);

    // Olhos acesos sob o capuz e brilho no fio do corte.
    s.dot(15, 11, 0xffc8d6);
    s.dot(17, 11, 0xffffff);
    s.dot(26, 15, 0xffffff);
    s.dot(26, 16, 0xffffff);
    s.dot(25, 19, 0xffffff);
    s.outlined(INK)
}

/// Chuva de Flechas (Arqueiro): três flechas retinhas caindo em saraivada sobre um círculo no chão.
pub fn chuva_de_flechas() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Círculo dourado de queda no chão.
    let mut ring = Part::of(&s);
    ring.disc((17.8, 24.8), (10.4, 3.6), GOLD, 2);
    ring.inside();
    ring.disc((17.8, 24.6), (8.2, 2.4), NIGHT, 1);
    ring.disc((17.8, 24.6), (4.6, 1.3), GOLD, 3);
    s.lay(&ring);

    // Três flechas paralelas perfeitamente retas caindo em diagonal.
    let mut arrows = Part::of(&s);
    for (ax, ay, bx, by) in [
        (5.4, 6.6, 12.2, 22.2),
        (12.2, 4.0, 19.0, 23.0),
        (19.4, 5.8, 26.2, 21.8),
    ] {
        arrows.poly(
            &[
                (ax - 1.6, ay + 0.6),
                (ax + 0.4, ay - 1.4),
                (ax + 2.4, ay + 3.0),
                (ax + 0.2, ay + 3.6),
            ],
            AUTUMN,
            3,
        );
        arrows.limb((ax + 1.0, ay + 2.0), 0.9, (bx - 1.0, by - 2.6), 0.9, STRAW);
        arrows.poly(
            &[
                (bx - 2.8, by - 3.6),
                (bx + 1.4, by - 5.2),
                (bx + 0.6, by + 0.4),
            ],
            STEEL,
            4,
        );
    }
    s.lay(&arrows);

    // Dois riscos sutis de vento acompanhando a queda.
    let mut wind = Part::of(&s);
    wind.line((9.0, 8.0), (12.0, 15.0), WISP, 4);
    wind.line((17.0, 8.0), (20.0, 15.0), WISP, 4);
    s.lay_soft(&wind);

    for (x, y) in [(12, 22), (19, 23), (26, 21), (17, 24)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Tiro Recuado (Arqueiro): arco e flecha carregada disparando à direita, com seta de recuo limpa abaixo.
pub fn tiro_recuado() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Seta ciano bem separada embaixo apontando para a esquerda (salto para trás).
    let mut leap = Part::of(&s);
    leap.trail(&[(22.0, 24.4), (16.0, 26.4), (10.4, 24.6)], 1.3, 1.5, WISP);
    leap.poly(&[(4.8, 22.4), (11.4, 20.6), (10.2, 26.8)], WISP, 4);
    s.lay(&leap);

    // Arco recurvo limpo na parte superior.
    let mut bow = Part::of(&s);
    bow.trail(
        &[
            (10.6, 4.4),
            (16.0, 7.2),
            (17.2, 12.2),
            (15.2, 17.2),
            (10.4, 19.2),
        ],
        1.3,
        1.2,
        WOOD,
    );
    bow.line((10.8, 4.8), (10.6, 18.8), CLOTH, 3);
    s.lay(&bow);

    // Flecha forte brilhante disparando para a direita.
    let mut shot = Part::of(&s);
    shot.poly(
        &[(5.4, 12.0), (9.6, 9.6), (10.8, 12.0), (9.6, 14.4)],
        EMBER,
        3,
    );
    shot.limb((8.8, 12.0), 1.4, (23.6, 12.0), 1.4, GOLD);
    shot.poly(
        &[(20.8, 7.2), (29.0, 12.0), (20.8, 16.8), (23.0, 12.0)],
        WISP,
        4,
    );
    shot.trail(&[(17.4, 8.2), (22.4, 9.4)], 0.8, 1.0, EMBER);
    shot.trail(&[(17.4, 15.8), (22.4, 14.6)], 0.8, 1.0, EMBER);
    s.lay(&shot);

    for (x, y) in [(25, 12), (27, 12), (18, 12), (7, 23)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Bola de Fogo (Mago): bola de fogo flamejante com línguas sinuosas coesas e faíscas voando.
pub fn bola_de_fogo() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut flames = Part::of(&s);
    flames.trail(
        &[(4.4, 16.4), (10.0, 10.6), (16.8, 7.0), (22.4, 9.4)],
        1.0,
        3.4,
        FLAME,
    );
    flames.trail(&[(3.8, 24.0), (10.0, 20.6), (16.4, 16.4)], 1.0, 3.8, FLAME);
    flames.trail(&[(10.6, 27.2), (17.8, 24.6), (24.0, 20.4)], 1.0, 3.2, FLAME);
    flames.trail(&[(9.8, 20.4), (15.0, 16.8), (19.6, 15.0)], 1.5, 4.2, EMBER);
    flames.ball((5.6, 11.2), (1.5, 1.5), EMBER);
    flames.ball((14.6, 4.8), (1.3, 1.3), EMBER);
    flames.ball((20.4, 27.6), (1.4, 1.4), EMBER);
    s.lay(&flames);

    let mut core = Part::of(&s);
    core.ball((19.8, 14.6), (7.6, 7.6), EMBER);
    core.inside();
    core.disc((20.6, 14.0), (5.0, 5.0), EMBER, 3);
    core.disc((21.2, 13.4), (2.9, 2.9), EMBER, 4);
    s.lay(&core);

    for (x, y) in [(20, 13), (21, 13), (22, 13), (21, 14), (20, 14)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Prisão de Gelo (Mago): coroa de cristais afiados de gelo subindo em volta de um núcleo frio.
pub fn prisao_de_gelo() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut base = Part::of(&s);
    base.disc((16.0, 24.4), (11.2, 3.8), FROST, 1);
    base.inside();
    base.disc((16.0, 23.8), (8.8, 2.4), FROST, 2);
    s.lay(&base);

    let spikes: [(&[(f32, f32)], usize); 5] = [
        (&[(4.2, 23.6), (6.4, 11.2), (11.0, 16.6), (9.8, 24.8)], 2),
        (&[(27.8, 23.6), (25.6, 11.2), (21.0, 16.6), (22.2, 24.8)], 2),
        (&[(11.4, 25.0), (16.0, 4.2), (20.6, 25.0), (16.0, 27.0)], 3),
        (&[(7.6, 25.2), (11.2, 11.6), (14.8, 25.4)], 3),
        (&[(24.4, 25.2), (20.8, 11.6), (17.2, 25.4)], 2),
    ];
    for (pts, tone) in spikes {
        let mut crystal = Part::of(&s);
        crystal.poly(pts, FROST, tone);
        crystal.inside();
        crystal.line(pts[0], pts[1], FROST, 4);
        crystal.line(pts[1], pts[2], FROST, 1);
        s.lay(&crystal);
    }

    for (x, y) in [
        (16, 6),
        (16, 7),
        (15, 10),
        (14, 14),
        (11, 13),
        (21, 13),
        (7, 13),
    ] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Palma de Vento (Monge): palma vertical em empurrão marcial lançando rajada turquesa.
pub fn palma_de_vento() -> Sheet {
    let mut s = Sheet::new(32, 32);

    let mut gust = Part::of(&s);
    gust.poly(
        &[
            (16.6, 4.6),
            (24.4, 7.6),
            (28.6, 16.0),
            (24.4, 24.4),
            (16.6, 27.4),
            (21.8, 20.8),
            (22.8, 16.0),
            (21.8, 11.2),
        ],
        WIND,
        3,
    );
    gust.inside();
    gust.poly(
        &[
            (20.4, 6.4),
            (25.0, 9.0),
            (28.2, 16.0),
            (25.0, 23.0),
            (20.4, 25.4),
            (24.0, 19.8),
            (24.8, 16.0),
            (24.0, 12.2),
        ],
        WIND,
        4,
    );
    gust.trail(&[(14.4, 8.6), (19.0, 9.4), (22.0, 11.6)], 1.0, 1.3, WIND);
    gust.trail(&[(14.4, 23.4), (19.0, 22.6), (22.0, 20.4)], 1.0, 1.3, WIND);
    s.lay(&gust);

    palm(&mut s, 11.0, 18.0, 1.0, SKIN, CLOTH);

    for (x, y) in [(25, 13), (26, 16), (25, 19), (17, 17)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Cem Punhos (Monge): um punho à frente e dois ecos dele, socando em sequência veloz.
pub fn cem_punhos() -> Sheet {
    let mut s = Sheet::new(32, 32);
    let wraps = Wraps {
        cloth: CLOTH,
        strap: LEATHER,
        cuff: RED,
        skin: SKIN,
    };
    // Os ecos são mais escuros para não disputar com o punho da frente.
    let echo = Wraps {
        cloth: GRAY,
        strap: NIGHT,
        cuff: FLAME,
        skin: TAN,
    };

    let mut streaks = Part::of(&s);
    streaks.trail(&[(2.6, 7.0), (9.0, 7.0)], 0.8, 1.4, EMBER);
    streaks.trail(&[(2.6, 16.0), (8.0, 16.0)], 0.8, 1.6, GOLD);
    streaks.trail(&[(2.4, 25.0), (4.4, 25.0)], 0.8, 1.4, EMBER);
    s.lay(&streaks);

    fist(&mut s, 18.0, 7.0, 0.72, echo);
    fist(&mut s, 13.0, 24.8, 0.72, echo);
    fist(&mut s, 19.5, 16.0, 1.0, wraps);

    for (x, y) in [(28, 11), (29, 16), (28, 21)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}
