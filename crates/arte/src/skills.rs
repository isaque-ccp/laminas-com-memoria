//! Ícones das catorze skills e dos seis modificadores, em quadros de 32×32.
//! Ordem dos quadros: as 14 skills de `SkillId::ALL` (oito universais, depois duas de cada
//! classe), seguidas pelos 6 modificadores de `ModId::ALL` (três de forma, três de efeito).

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const VIAL: Ramp = Ramp([0x4a0a1e, 0x9a1430, 0xd8264a, 0xff6a7a, 0xffd6d8]);
const TOXIC: Ramp = Ramp([0x0f3a2c, 0x1f7a3f, 0x4fc24a, 0x9cf05a, 0xe8ffb0]);
const MOON: Ramp = Ramp([0x2a1a6e, 0x6c62b8, 0xb8b0f4, 0xe8e4ff, 0xffffff]);
const ROSE: Ramp = Ramp([0x5a0f2c, 0xa81c46, 0xe23a62, 0xff7d94, 0xffd0d6]);
const THORN: Ramp = Ramp([0x1c3524, 0x2f5a34, 0x4a8a44, 0x7fba5c, 0xc8e88a]);

type DrawFn = fn() -> Sheet;

/// Ordem fixa dos vinte e oito quadros na folha `skills.png`.
const TABLE: [(&str, DrawFn); 28] = [
    // Universais (0..8)
    ("PassoCortante", passo_cortante),
    ("Tremor", tremor),
    ("MilPontos", mil_pontos),
    ("Crescente", crescente),
    ("Roseira", roseira),
    ("Investida", investida),
    ("MareRubra", mare_rubra),
    ("SerpenteViva", serpente_viva),
    // Classe: Ronin, Cavaleiro, Berserker (8..14)
    ("Roda", roda),
    ("Risco", risco),
    ("Badalada", badalada),
    ("Desafio", desafio),
    ("Machadada", machadada),
    ("LaminaRubra", lamina_rubra),
    // Classe: Assassino, Arqueiro, Mago, Monge (14..22)
    ("Kunai", crate::class_skills::kunai),
    ("PassoSombrio", crate::class_skills::passo_sombrio),
    ("ChuvaDeFlechas", crate::class_skills::chuva_de_flechas),
    ("TiroRecuado", crate::class_skills::tiro_recuado),
    ("BolaDeFogo", crate::class_skills::bola_de_fogo),
    ("PrisaoDeGelo", crate::class_skills::prisao_de_gelo),
    ("PalmaDeVento", crate::class_skills::palma_de_vento),
    ("CemPunhos", crate::class_skills::cem_punhos),
    // Modificadores: forma e efeito (22..28)
    ("Leque", mod_leque),
    ("Retorno", mod_retorno),
    ("Pavio", mod_pavio),
    ("Brasa", mod_brasa),
    ("Peconha", mod_peconha),
    ("Sangria", mod_sangria),
];

// --- Universais (0..8) ---

/// Passo Cortante (Vento Raso): avanço veloz de katana com rajadas de vento ficando atrás.
fn passo_cortante() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Rajadas de vento horizontais/enroladas ficando para trás à esquerda (ecoando Vento Raso),
    // sem fechar arco em volta da espada para nunca lembrar um arco e flecha.
    let mut gust = Part::of(&s);
    gust.trail(
        &[(3.4, 9.6), (9.8, 9.2), (15.0, 9.6), (13.4, 6.4), (9.8, 6.0)],
        1.0,
        1.5,
        WISP,
    );
    gust.trail(&[(3.2, 15.2), (9.4, 14.8), (13.2, 14.6)], 0.9, 1.4, BLUE);
    gust.trail(
        &[(14.4, 24.4), (21.6, 23.6), (26.4, 21.0), (24.6, 18.2)],
        1.0,
        1.6,
        WISP,
    );
    s.lay(&gust);

    // Katana diagonal firme cortando de baixo-esquerda para cima-direita.
    let mut blade = Part::of(&s);
    blade.poly(
        &[
            (10.0, 20.6),
            (23.4, 7.2),
            (28.4, 4.2),
            (26.0, 9.8),
            (12.6, 23.2),
        ],
        STEEL,
        2,
    );
    blade.inside();
    blade.poly(
        &[
            (10.0, 20.6),
            (23.4, 7.2),
            (28.4, 4.2),
            (24.6, 8.6),
            (11.4, 21.8),
        ],
        STEEL,
        4,
    );
    s.lay(&blade);

    // Cabo vermelho e guarda dourada lembrando a Vento Raso.
    let mut hilt = Part::of(&s);
    hilt.limb((4.4, 27.0), 1.7, (10.2, 21.4), 1.7, RED);
    hilt.limb((8.4, 18.4), 1.5, (14.0, 24.0), 1.5, GOLD);
    s.lay(&hilt);

    s.dot(26, 6, 0xffffff);
    s.dot(27, 5, 0xffffff);
    s.outlined(INK)
}

/// Tremor (Quebra-Muro): montante cravado no chão abrindo ondas douradas e rochas.
fn tremor() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Onda de choque elíptica dourada espalhando-se pelo chão.
    let mut ring = Part::of(&s);
    ring.disc((16.0, 22.8), (12.8, 5.4), GOLD, 2);
    ring.inside();
    ring.disc((16.0, 22.2), (11.4, 4.3), GOLD, 3);
    ring.disc((16.0, 23.0), (8.2, 2.7), STONE, 1);
    ring.disc((16.0, 23.0), (5.0, 1.6), EMBER, 3);
    // Pontas de impacto saindo dos lados do anel.
    ring.poly(&[(3.2, 22.5), (6.8, 20.6), (6.8, 24.4)], GOLD, 3);
    ring.poly(&[(28.8, 22.5), (25.2, 20.6), (25.2, 24.4)], GOLD, 3);
    s.lay(&ring);

    // Estilhaços de pedra saltando com recorte angular firme.
    let mut rocks = Part::of(&s);
    rocks.lit(
        &[(3.4, 17.6), (6.2, 13.0), (9.4, 15.8), (6.4, 19.2)],
        STONE,
    );
    rocks.lit(
        &[(22.6, 15.8), (25.8, 13.0), (28.6, 17.6), (25.6, 19.2)],
        STONE,
    );
    s.lay(&rocks);

    // Lâmina pesada do Quebra-Muro cravada na vertical.
    let mut sword = Part::of(&s);
    sword.lit(
        &[
            (13.2, 10.4),
            (18.8, 10.4),
            (18.2, 21.2),
            (16.0, 23.6),
            (13.8, 21.2),
        ],
        STEEL,
    );
    sword.inside();
    sword.line((16.0, 11.0), (16.0, 22.2), IRON, 1);
    sword.line((14.2, 11.0), (14.2, 21.0), STEEL, 4);
    s.lay(&sword);

    // Guarda e pomo dourados no topo.
    let mut hilt = Part::of(&s);
    hilt.limb((10.2, 10.4), 1.6, (21.8, 10.4), 1.6, GOLD);
    hilt.limb((16.0, 4.8), 1.5, (16.0, 9.6), 1.5, LEATHER);
    hilt.ball((16.0, 4.4), (2.2, 2.0), GOLD);
    s.lay(&hilt);

    s.dot(15, 22, 0xffffff);
    s.dot(16, 22, 0xfffbd0);
    s.outlined(INK)
}

/// Mil Pontos (Agulha): leque cerrado de estocadas finas e brilhantes saindo do florete.
fn mil_pontos() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Quatro estocadas afiadas saindo em feixe da guarda do florete.
    let thrusts: [(Point, Point, Ramp); 4] = [
        ((10.4, 17.2), (21.6, 5.2), STEEL),
        ((11.6, 18.6), (26.4, 9.6), CLOTH),
        ((12.4, 20.4), (27.0, 16.4), CLOTH),
        ((11.6, 22.2), (24.8, 23.6), STEEL),
    ];
    let mut rays = Part::of(&s);
    for (a, b, ramp) in thrusts {
        rays.limb(a, 0.85, b, 1.35, ramp);
    }
    s.lay(&rays);

    // Estrelas douradas nas pontas das estocadas.
    let mut tips = Part::of(&s);
    for (x, y) in [(21.6, 5.2), (26.4, 9.6), (27.0, 16.4), (24.8, 23.6)] {
        tips.poly(
            &[
                (x, y - 2.4),
                (x + 0.85, y - 0.85),
                (x + 2.4, y),
                (x + 0.85, y + 0.85),
                (x, y + 2.4),
                (x - 0.85, y + 0.85),
                (x - 2.4, y),
                (x - 0.85, y - 0.85),
            ],
            GOLD,
            3,
        );
    }
    s.lay_soft(&tips);

    // Guarda em cesto dourada e cabo vermelho da Agulha.
    let mut hilt = Part::of(&s);
    hilt.limb((4.2, 26.6), 1.6, (9.4, 21.6), 1.6, RED);
    hilt.ball((10.6, 20.2), (3.5, 3.6), GOLD);
    hilt.inside();
    hilt.disc((10.0, 19.6), (1.5, 1.5), GOLD, 4);
    s.lay(&hilt);

    for (x, y) in [(22, 5), (26, 10), (27, 16), (25, 24)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Crescente (Lua Partida): onda em meia-lua luminosa cortando para a direita.
fn crescente() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Meia-lua cortante principal com borda branca-prateada.
    let mut arc = Part::of(&s);
    for y in 2..30 {
        for x in 2..30 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let outer = (px - 14.8).hypot(py - 16.0);
            let inner = (px - 9.0).hypot(py - 16.0);
            if outer <= 12.8 && inner >= 9.4 {
                let edge = 12.8 - outer;
                let tone = if edge < 2.2 {
                    4
                } else if edge < 4.4 {
                    3
                } else if edge < 6.4 {
                    2
                } else {
                    1
                };
                let ramp = if edge < 3.6 { MOON } else { WISP };
                arc.px(x, y, ramp, tone);
            }
        }
    }
    s.lay(&arc);

    // Rastros curtos e desencontrados atrás da meia-lua (sem formar tridente).
    let mut wake = Part::of(&s);
    wake.trail(&[(3.5, 13.0), (8.2, 13.0), (12.0, 13.8)], 0.7, 1.3, BLUE);
    wake.trail(&[(5.5, 17.8), (11.0, 17.4), (15.0, 16.8)], 0.8, 1.5, WISP);
    wake.ball((5.4, 21.8), (1.3, 1.3), MOON);
    wake.ball((7.2, 9.2), (1.1, 1.1), MOON);
    s.lay(&wake);

    for (x, y) in [(25, 12), (26, 15), (26, 16), (25, 20)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Roseira (Espinho da Rainha): rosa brilhante protegida por coroa de espinhos salientes.
fn roseira() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Seis espinhos salientes e afiados formando guarda em volta.
    let mut briar = Part::of(&s);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 - PI / 6.0;
        let base = (16.0 + a.cos() * 8.6, 16.0 + a.sin() * 8.6);
        let tip = (16.0 + a.cos() * 13.6, 16.0 + a.sin() * 13.6);
        let perp = (-a.sin() * 2.5, a.cos() * 2.5);
        briar.poly(
            &[
                (base.0 + perp.0, base.1 + perp.1),
                tip,
                (base.0 - perp.0, base.1 - perp.1),
            ],
            LEAF,
            3,
        );
    }
    for k in 0..28 {
        let a = k as f32 * TAU / 28.0;
        let (cx, cy) = (16.0 + a.cos() * 9.4, 16.0 + a.sin() * 9.4);
        briar.ball((cx, cy), (2.2, 2.2), THORN);
    }
    s.lay(&briar);

    // Rosa bem luminosa no centro para sobressair mesmo apagada.
    let mut flower = Part::of(&s);
    for k in 0..5 {
        let a = k as f32 * TAU / 5.0 - 0.5;
        let at = (16.0 + a.cos() * 4.0, 16.0 + a.sin() * 3.8);
        flower.ball(at, (4.4, 4.1), ROSE);
    }
    flower.ball((16.0, 15.6), (3.8, 3.6), PINK);
    flower.inside();
    flower.disc((16.0, 16.2), (1.8, 1.6), ROSE, 1);
    flower.disc((14.8, 14.4), (1.6, 1.5), PINK, 4);
    s.lay(&flower);

    s.dot(14, 13, 0xffffff);
    s.dot(15, 13, 0xffffff);
    s.outlined(INK)
}

/// Investida (Juramento / Forja): arrancada de montante em brasa com rastro de fogo atrás.
fn investida() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Línguas de fogo e faíscas arrastadas atrás da espada (assimetria de movimento veloz).
    let mut fire = Part::of(&s);
    fire.trail(&[(3.2, 10.0), (10.8, 8.6), (19.5, 11.0)], 0.9, 2.2, FLAME);
    fire.trail(&[(5.4, 23.0), (13.4, 22.4), (21.0, 19.6)], 0.8, 2.0, FLAME);
    fire.trail(&[(3.0, 15.8), (8.2, 13.6), (14.6, 13.4)], 0.9, 1.8, EMBER);
    fire.ball((5.0, 6.2), (1.3, 1.3), EMBER);
    fire.ball((8.4, 25.8), (1.2, 1.2), EMBER);
    s.lay(&fire);

    // Lâmina comprida do montante Juramento em brasa investindo para a direita.
    let mut sword = Part::of(&s);
    sword.lit(
        &[
            (9.8, 13.4),
            (23.6, 13.0),
            (28.8, 16.0),
            (23.6, 19.0),
            (9.8, 18.6),
        ],
        EMBER,
    );
    sword.inside();
    sword.poly(
        &[(10.0, 13.4), (23.8, 13.2), (28.8, 16.0), (10.0, 16.0)],
        EMBER,
        4,
    );
    sword.line((11.0, 16.0), (25.5, 16.0), STEEL, 4);
    s.lay(&sword);

    // Cabo vermelho, pomo e guarda dourados da Juramento.
    let mut hilt = Part::of(&s);
    hilt.limb((4.4, 16.0), 1.4, (9.2, 16.0), 1.4, RED);
    hilt.ball((4.0, 16.0), (1.8, 1.8), GOLD);
    hilt.limb((9.8, 10.6), 1.4, (9.8, 21.4), 1.4, GOLD);
    s.lay(&hilt);

    s.dot(27, 16, 0xffffff);
    s.dot(25, 15, 0xffffff);
    s.outlined(INK)
}

/// Maré Rubra (Última Gota / Sangue): onda carmesim em rolo com crista de espuma clara.
fn mare_rubra() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Corpo curvo da onda quebrando para a direita com túnel escuro bem escavado e base ondulada.
    let mut wave = Part::of(&s);
    wave.lit(
        &[
            (3.4, 26.2),
            (4.4, 17.4),
            (8.6, 9.6),
            (15.6, 6.2),
            (22.6, 7.6),
            (27.0, 13.4),
            (23.6, 16.4),
            (21.4, 12.6),
            (16.6, 11.4),
            (13.2, 14.8),
            (13.8, 19.8),
            (19.0, 22.0),
            (24.8, 21.2),
            (28.2, 23.4),
            (26.6, 26.8),
            (17.2, 25.8),
            (8.6, 26.8),
        ],
        VIAL,
    );
    wave.inside();
    wave.poly(
        &[(3.4, 22.4), (28.2, 22.4), (28.2, 27.0), (3.4, 27.0)],
        BLOOD,
        1,
    );
    // Frisos claros acompanhando a curva da água para ler também em tons de cinza.
    wave.trail(
        &[(6.4, 21.0), (8.2, 14.0), (13.4, 8.8), (20.4, 8.6)],
        0.9,
        1.4,
        VIAL,
    );
    wave.trail(&[(10.2, 23.0), (16.2, 23.4), (23.8, 23.6)], 0.8, 1.0, VIAL);
    s.lay(&wave);

    // Crista larga de espuma clara e respingos rubros.
    let mut foam = Part::of(&s);
    foam.trail(
        &[(12.2, 7.6), (17.8, 6.6), (23.2, 8.4), (26.6, 13.0)],
        1.1,
        1.8,
        PINK,
    );
    foam.ball((27.2, 7.8), (1.7, 1.7), PINK);
    foam.ball((22.4, 4.4), (1.3, 1.3), PINK);
    foam.ball((25.8, 17.8), (1.4, 1.4), VIAL);
    s.lay_soft(&foam);

    for (x, y) in [
        (14, 7),
        (17, 6),
        (20, 7),
        (23, 8),
        (25, 10),
        (26, 12),
        (27, 7),
    ] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Serpente Viva (Presa / Veneno): víbora verde dando o bote com presas brancas e língua.
fn serpente_viva() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Corpo grosso em S saindo de baixo-esquerda e erguendo o bote.
    let mut body = Part::of(&s);
    let spine: [Point; 6] = [
        (4.6, 26.8),
        (12.2, 25.4),
        (7.4, 18.6),
        (12.2, 12.6),
        (16.6, 9.6),
        (20.6, 9.2),
    ];
    body.trail(&spine, 2.0, 3.6, TOXIC);
    s.lay(&body);

    // Dorso roxo escamado lembrando a espada Presa.
    let mut ridge = Part::of(&s);
    ridge.trail(
        &[(6.4, 25.8), (7.6, 18.4), (11.8, 12.8), (16.4, 9.8)],
        1.1,
        1.6,
        PURPLE,
    );
    s.lay_soft(&ridge);

    // Cabeça triangular de víbora dando o bote com boca aberta.
    let mut head = Part::of(&s);
    head.lit(
        &[
            (15.6, 7.4),
            (22.0, 5.2),
            (28.4, 8.8),
            (24.0, 12.2),
            (16.6, 12.2),
        ],
        TOXIC,
    );
    head.lit(
        &[(17.8, 13.8), (26.6, 18.2), (21.6, 19.2), (16.2, 15.8)],
        TOXIC,
    );
    s.lay(&head);

    // Presas brancas longas e língua bífida rubra.
    let mut fangs = Part::of(&s);
    fangs.poly(&[(25.0, 10.6), (27.4, 10.4), (26.0, 15.6)], BONE, 4);
    fangs.poly(&[(21.8, 11.2), (23.8, 11.2), (22.6, 14.8)], BONE, 3);
    s.lay(&fangs);
    let mut tongue = Part::of(&s);
    tongue.line((23.0, 14.6), (28.5, 14.2), VIAL, 3);
    s.lay_soft(&tongue);

    s.dot(21, 7, EMBER.0[4]);
    s.dot(22, 7, EMBER.0[3]);
    s.dot(26, 15, 0xffffff);
    s.outlined(INK)
}

// --- Classe: Ronin (8..10), Cavaleiro (10..12), Berserker (12..14) ---

/// Roda (Ronin): corte circular completo em 360° com miolo vazado.
fn roda() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Dois arcos cortantes girando em volta de um centro vazado.
    let mut ring = Part::of(&s);
    for y in 2..30 {
        for x in 2..30 {
            let (dx, dy) = (x as f32 + 0.5 - 16.0, y as f32 + 0.5 - 16.0);
            let r = dx.hypot(dy);
            let a = dy.atan2(dx).rem_euclid(TAU);
            let half = a % PI;
            let span = PI * 0.87;
            if half > span {
                continue;
            }
            let t = half / span;
            let outer = 12.8;
            let thick = 1.4 + 4.8 * t.powf(0.65);
            let inner = outer - thick;
            if r >= inner && r <= outer {
                let edge = outer - r;
                let (ramp, tone) = if edge < 1.9 && t > 0.30 {
                    (STEEL, 4)
                } else if edge < 3.2 {
                    (WISP, 3)
                } else if edge < 4.7 {
                    (BLUE, 2)
                } else {
                    (NAVY, 2)
                };
                ring.px(x, y, ramp, tone);
            }
        }
    }
    s.lay(&ring);

    // Pivô central discreto com detalhe vermelho do Ronin.
    let mut hub = Part::of(&s);
    hub.ball((16.0, 16.0), (2.4, 2.4), RED);
    s.lay(&hub);
    s.dot(15, 15, 0xffa184);

    for (x, y) in [(5, 12), (26, 20), (6, 11), (25, 21)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Risco (Ronin): tiro em linha fina e penetrante atravessando o quadro.
fn risco() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Rastro fino de linha perfurante atravessando de ponta a ponta (esquerda -> direita).
    let mut beam = Part::of(&s);
    beam.poly(
        &[
            (3.0, 15.2),
            (22.0, 14.0),
            (28.8, 16.0),
            (22.0, 18.0),
            (3.0, 16.8),
        ],
        WISP,
        3,
    );
    beam.inside();
    beam.poly(
        &[
            (4.0, 15.6),
            (22.5, 14.8),
            (28.6, 16.0),
            (22.5, 17.2),
            (4.0, 16.4),
        ],
        STEEL,
        4,
    );
    s.lay(&beam);

    // Cone de ar rompido atrás da ponta cortante (mostra direção e perfuração em 16 px).
    let mut cone = Part::of(&s);
    cone.trail(&[(17.0, 8.4), (21.2, 12.4), (24.4, 14.8)], 0.9, 1.5, BLUE);
    cone.trail(&[(17.0, 23.6), (21.2, 19.6), (24.4, 17.2)], 0.9, 1.5, BLUE);
    // Pequenos estilhaços de ar rasgado ao longo da linha.
    cone.trail(&[(8.5, 11.2), (12.0, 13.0)], 0.7, 1.0, WISP);
    cone.trail(&[(8.5, 20.8), (12.0, 19.0)], 0.7, 1.0, WISP);
    s.lay(&cone);

    // Clarão estrelado na ponta dianteira do disparo fino.
    let mut tip = Part::of(&s);
    tip.poly(
        &[
            (23.6, 11.4),
            (25.2, 14.6),
            (29.0, 16.0),
            (25.2, 17.4),
            (23.6, 20.6),
            (22.4, 17.2),
            (20.0, 16.0),
            (22.4, 14.8),
        ],
        WISP,
        4,
    );
    s.lay_soft(&tip);

    for (x, y) in [(24, 16), (26, 16), (27, 16), (14, 16), (18, 16)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Badalada (Cavaleiro): sino de guerra dourado ecoando ondas sonoras em cone.
fn badalada() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Duas ondas sonoras curvas espalhando-se em cone para a direita.
    let mut waves = Part::of(&s);
    for (r, thick, ramp, tone) in [(10.2, 2.3, GOLD, 3), (15.6, 2.4, WISP, 3)] {
        for y in 2..30 {
            for x in 11..30 {
                let (dx, dy) = (x as f32 + 0.5 - 11.8, y as f32 + 0.5 - 17.0);
                let dist = dx.hypot(dy);
                let ang = dy.atan2(dx);
                if (dist - r).abs() <= thick * 0.5 && (-0.82..=0.82).contains(&ang) {
                    waves.px(x, y, ramp, tone);
                }
            }
        }
    }
    s.lay(&waves);

    // Argola de ferro no topo do sino inclinado.
    let mut top = Part::of(&s);
    top.ball((8.6, 6.2), (2.2, 2.2), IRON);
    s.lay(&top);

    // Corpo clássico de sino com copa arredondada, cintura e boca aberta.
    let mut bell = Part::of(&s);
    bell.lit(
        &[
            (7.0, 7.6),
            (11.4, 7.0),
            (14.0, 10.2),
            (15.2, 14.8),
            (18.6, 18.4),
            (16.4, 21.8),
            (9.0, 23.6),
            (4.2, 21.2),
            (5.4, 16.0),
            (5.2, 11.0),
        ],
        GOLD,
    );
    bell.inside();
    bell.line((7.6, 9.0), (6.4, 19.6), GOLD, 4);
    bell.line((13.4, 10.6), (16.4, 18.8), GOLD, 1);
    // Borda escura da boca do sino.
    bell.poly(
        &[(5.4, 20.6), (17.2, 18.2), (16.2, 21.8), (8.8, 23.4)],
        GOLD,
        1,
    );
    s.lay(&bell);

    // Badalo de aço batendo na borda direita.
    let mut clapper = Part::of(&s);
    clapper.ball((14.6, 22.0), (2.2, 2.2), STEEL);
    s.lay(&clapper);
    s.dot(14, 21, 0xffffff);
    s.dot(26, 15, 0xffffff);
    s.dot(26, 19, 0xffffff);
    s.outlined(INK)
}

/// Desafio (Cavaleiro): quatro setas grandes puxando inimigos para um impacto central.
fn desafio() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Quatro setas bem abertas nos cantos, com pontas grandes voltadas para dentro e folga
    // limpa antes do centro para a direção do puxão ficar óbvia em 16 px.
    let mut arrows = Part::of(&s);
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let outer = (16.0 + sx * 12.6, 16.0 + sy * 12.6);
        let neck = (16.0 + sx * 8.8, 16.0 + sy * 8.8);
        let tip = (16.0 + sx * 5.0, 16.0 + sy * 5.0);
        arrows.limb(outer, 1.55, neck, 1.55, WISP);
        let (px, py) = (-sy * 3.8, sx * 3.8);
        arrows.poly(
            &[tip, (neck.0 + px, neck.1 + py), (neck.0 - px, neck.1 - py)],
            GOLD,
            3,
        );
    }
    s.lay(&arrows);

    // Núcleo compacto de choque no centro (separado das pontas pelo contorno).
    let mut core = Part::of(&s);
    core.ball((16.0, 16.0), (3.4, 3.4), GOLD);
    core.inside();
    core.disc((16.0, 16.0), (1.8, 1.8), GOLD, 4);
    s.lay(&core);

    s.dot(15, 15, 0xffffff);
    s.dot(16, 16, 0xfffbd0);
    s.outlined(INK)
}

/// Machadada (Berserker): machado pesado caindo em arco flamejante sobre um estouro no chão.
fn machadada() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Arco de queda vindo de cima-esquerda acompanhando o golpe.
    let mut arc = Part::of(&s);
    arc.trail(
        &[
            (3.6, 13.5),
            (6.4, 6.8),
            (13.8, 4.0),
            (21.8, 6.0),
            (26.2, 11.4),
        ],
        1.1,
        2.6,
        FLAME,
    );
    arc.trail(&[(6.8, 8.0), (14.0, 5.0), (21.4, 7.0)], 0.8, 1.4, EMBER);
    s.lay(&arc);

    // Estouro compacto de impacto no chão, separado do gume para não fundir em 16 px.
    let mut impact = Part::of(&s);
    impact.poly(
        &[
            (11.6, 28.0),
            (14.6, 24.4),
            (17.8, 26.2),
            (21.0, 23.6),
            (23.6, 26.2),
            (27.6, 24.0),
            (26.4, 28.4),
            (13.2, 28.4),
        ],
        EMBER,
        3,
    );
    s.lay(&impact);

    // Cabo de madeira firme segurando o machado inclinado para baixo-direita.
    let mut haft = Part::of(&s);
    haft.limb((4.4, 24.0), 1.7, (20.0, 10.6), 1.8, WOOD);
    s.lay(&haft);

    // Cabeça larga de machado de ferro com gume curvo em aço claro caindo.
    let mut head = Part::of(&s);
    head.lit(
        &[
            (14.4, 12.0),
            (21.2, 9.4),
            (27.2, 13.8),
            (26.6, 20.6),
            (20.6, 22.8),
            (16.8, 19.2),
            (17.2, 15.4),
        ],
        IRON,
    );
    head.inside();
    head.poly(
        &[
            (21.8, 10.2),
            (27.2, 13.8),
            (26.6, 20.6),
            (21.2, 22.4),
            (23.6, 19.2),
            (24.0, 14.4),
        ],
        STEEL,
        4,
    );
    s.lay(&head);

    s.dot(25, 16, 0xffffff);
    s.dot(24, 19, 0xffffff);
    s.dot(21, 25, 0xffffff);
    s.dot(21, 26, 0xfffbd4);
    s.outlined(INK)
}

/// Lâmina Rubra (Berserker): lâmina larga carmesim pingando sangue.
fn lamina_rubra() -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Lâmina pesada e larga toda em carmesim brilhante.
    let mut blade = Part::of(&s);
    blade.lit(
        &[
            (7.8, 19.0),
            (15.8, 9.4),
            (24.0, 4.0),
            (28.4, 4.6),
            (26.6, 12.2),
            (19.0, 20.2),
            (12.2, 24.0),
        ],
        VIAL,
    );
    blade.inside();
    // Fio largo bem claro na borda superior para destacar mesmo apagada.
    blade.poly(
        &[
            (8.6, 18.4),
            (15.8, 9.4),
            (24.0, 4.0),
            (28.4, 4.6),
            (24.2, 8.6),
            (16.6, 14.4),
            (10.8, 20.2),
        ],
        VIAL,
        4,
    );
    blade.line((13.4, 20.6), (24.6, 10.6), BLOOD, 0);
    s.lay(&blade);

    // Guarda escura e cabo.
    let mut hilt = Part::of(&s);
    hilt.limb((4.0, 27.0), 1.7, (9.2, 21.8), 1.7, IRON);
    hilt.limb((6.8, 18.0), 1.7, (13.0, 24.4), 1.7, IRON);
    s.lay(&hilt);

    // Duas gotas limpas de sangue pingando da lâmina.
    let mut drops = Part::of(&s);
    drops.poly(&[(21.4, 19.2), (23.8, 23.6), (19.0, 23.6)], VIAL, 3);
    drops.ball((21.4, 24.4), (2.4, 2.4), VIAL);
    drops.poly(&[(26.6, 15.2), (28.2, 18.6), (25.0, 18.6)], VIAL, 3);
    drops.ball((26.6, 19.0), (1.7, 1.7), VIAL);
    s.lay(&drops);

    for (x, y) in [(25, 5), (26, 5), (20, 9), (21, 23)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

// --- Modificadores (14..20): família em gema lapidada / engaste ---

/// Base comum dos modificadores: uma gema hexagonal lapidada com aro metálico fino e
/// base pequena, dando folga ampla para o símbolo brilhar em 16 px.
fn mod_gem(rim: Ramp, facet: Ramp) -> Sheet {
    let mut s = Sheet::new(32, 32);

    // Silhueta hexagonal lapidada de gema (ponta no alto e base achatada no engaste).
    let outer: [Point; 6] = [
        (16.0, 2.8),
        (28.2, 9.6),
        (28.2, 22.4),
        (16.0, 29.2),
        (3.8, 22.4),
        (3.8, 9.6),
    ];
    let mut frame = Part::of(&s);
    frame.poly_by(&outer, rim, |u, v| match u + v {
        t if t < 0.72 => 2,
        t if t < 1.32 => 1,
        _ => 0,
    });
    frame.inside();
    // Faceta estreita na cor do elemento.
    let mid: [Point; 6] = [
        (16.0, 4.8),
        (26.2, 10.5),
        (26.2, 21.5),
        (16.0, 27.2),
        (5.8, 21.5),
        (5.8, 10.5),
    ];
    frame.poly_by(&mid, facet, |u, v| if u + v < 0.95 { 2 } else { 1 });
    // Poço escuro amplo para o símbolo interno dominar o contraste.
    let well: [Point; 6] = [
        (16.0, 6.2),
        (24.8, 11.2),
        (24.8, 20.8),
        (16.0, 25.8),
        (7.2, 20.8),
        (7.2, 11.2),
    ];
    frame.poly(&well, NIGHT, 0);
    s.lay(&frame);

    // Pequenas garras de engaste no alto e na base da gema.
    let mut mount = Part::of(&s);
    mount.limb((13.6, 3.6), 1.2, (18.4, 3.6), 1.2, rim);
    mount.limb((12.4, 28.2), 1.4, (19.6, 28.2), 1.4, rim);
    s.lay_soft(&mount);

    // Brilhos discretos de lapidação no topo-esquerda.
    for (x, y) in [(13, 4), (10, 6), (6, 9)] {
        s.dot(x, y, rim.0[4]);
    }
    s
}

/// Leque (forma): três disparos abertos em leque.
fn mod_leque() -> Sheet {
    let mut s = mod_gem(STEEL, BLUE);
    let mut p = Part::of(&s);
    let origin = (8.8, 16.0);
    for tip in [(21.6, 9.0), (24.0, 16.0), (21.6, 23.0)] {
        p.limb(origin, 1.3, tip, 1.1, WISP);
        let (dx, dy) = (tip.0 - origin.0, tip.1 - origin.1);
        let len = dx.hypot(dy);
        let (ux, uy) = (dx / len, dy / len);
        let (px, py) = (-uy * 2.5, ux * 2.5);
        let back = (tip.0 - ux * 3.2, tip.1 - uy * 3.2);
        p.poly(
            &[
                (tip.0 + ux * 1.4, tip.1 + uy * 1.4),
                (back.0 + px, back.1 + py),
                (back.0 - px, back.1 - py),
            ],
            WISP,
            4,
        );
    }
    p.ball(origin, (2.2, 2.2), WISP);
    s.lay(&p);
    s.dot(8, 15, 0xffffff);
    s.dot(24, 16, 0xffffff);
    s.outlined(INK)
}

/// Retorno (forma): arco em U que vai e volta para quem lançou.
fn mod_retorno() -> Sheet {
    let mut s = mod_gem(STEEL, PURPLE);
    let mut p = Part::of(&s);
    // Haste de ida mais fina em cima, curva larga à direita e volta forte embaixo.
    p.trail(
        &[
            (9.4, 11.2),
            (18.6, 11.2),
            (22.4, 13.6),
            (22.4, 18.6),
            (18.6, 21.0),
            (12.6, 21.0),
        ],
        1.4,
        1.9,
        MOON,
    );
    p.poly(&[(7.6, 21.0), (13.6, 16.6), (13.6, 25.0)], MOON, 4);
    s.lay(&p);
    s.dot(9, 21, 0xffffff);
    s.dot(21, 14, 0xffffff);
    s.outlined(INK)
}

/// Pavio (forma): carga armada clara com pavio aceso e estrela de faísca grande.
fn mod_pavio() -> Sheet {
    let mut s = mod_gem(STEEL, GOLD);
    let mut p = Part::of(&s);
    // Carga esférica de aço claro para não sumir no poço escuro em 16 px.
    p.ball((13.0, 19.8), (4.8, 4.6), STEEL);
    p.inside();
    p.disc((13.0, 19.8), (2.2, 2.0), EMBER, 3);
    s.lay(&p);

    // Pavio curvo e estrela de faísca bem brilhante.
    let mut fuse = Part::of(&s);
    fuse.trail(
        &[(15.0, 15.6), (16.8, 12.2), (20.2, 11.2)],
        1.2,
        1.1,
        STRAW,
    );
    fuse.poly(
        &[
            (20.8, 6.4),
            (22.2, 9.8),
            (25.4, 11.2),
            (22.2, 12.6),
            (20.8, 16.0),
            (19.4, 12.6),
            (16.2, 11.2),
            (19.4, 9.8),
        ],
        EMBER,
        3,
    );
    s.lay(&fuse);
    for (x, y) in [(20, 11), (21, 11), (21, 10), (11, 18)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Brasa (efeito): chama viva em brasa com recorte nítido.
fn mod_brasa() -> Sheet {
    let mut s = mod_gem(GOLD, FLAME);
    let mut p = Part::of(&s);
    p.poly(
        &[
            (16.0, 6.2),
            (18.6, 13.4),
            (22.4, 10.6),
            (23.0, 17.6),
            (20.4, 23.0),
            (16.0, 24.8),
            (11.6, 23.0),
            (9.0, 17.6),
            (10.4, 11.0),
            (13.6, 14.4),
        ],
        EMBER,
        2,
    );
    p.inside();
    p.poly(
        &[
            (16.0, 10.2),
            (19.6, 17.0),
            (18.6, 22.8),
            (16.0, 24.2),
            (13.4, 22.8),
            (12.4, 17.0),
        ],
        EMBER,
        3,
    );
    p.ball((16.0, 19.8), (2.6, 3.2), EMBER);
    s.lay(&p);
    for (x, y) in [(15, 19), (16, 19), (16, 20), (16, 18), (16, 17)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Peçonha (efeito): duas gotas verdes bem separadas (duas doses de veneno).
fn mod_peconha() -> Sheet {
    let mut s = mod_gem(GOLD, PURPLE);
    let mut p = Part::of(&s);
    // Gota principal afiada à esquerda/baixo.
    p.poly(&[(12.2, 8.8), (16.4, 18.2), (8.0, 18.2)], TOXIC, 3);
    p.ball((12.2, 19.4), (4.4, 4.3), TOXIC);
    // Segunda gota afiada bem destacada à direita/cima.
    p.poly(&[(20.4, 7.6), (23.6, 14.8), (17.2, 14.8)], TOXIC, 3);
    p.ball((20.4, 15.8), (3.3, 3.2), TOXIC);
    s.lay(&p);

    for (x, y) in [(10, 18), (11, 17), (19, 14), (20, 14)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Sangria (efeito): gota rubra grande e pontuda, simples e legível em 16 px.
fn mod_sangria() -> Sheet {
    let mut s = mod_gem(GOLD, BLOOD);
    let mut p = Part::of(&s);
    p.poly(&[(16.0, 6.4), (22.0, 17.6), (10.0, 17.6)], VIAL, 3);
    p.ball((16.0, 19.0), (6.2, 5.8), VIAL);
    p.inside();
    p.disc((13.4, 17.8), (2.0, 2.8), VIAL, 4);
    s.lay(&p);

    for (x, y) in [(13, 16), (13, 17), (14, 15), (13, 18)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Uma linha de vinte quadros de 32×32, na ordem de `TABLE`.
pub fn skills() -> Sheet {
    let frames: Vec<Sheet> = TABLE.iter().map(|(_, draw)| draw()).collect();
    Sheet::grid(&frames, frames.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CELL: usize = 32;

    #[test]
    fn frame_order_matches_skills_then_modifiers() {
        let names: Vec<&str> = TABLE.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            names,
            vec![
                "PassoCortante",
                "Tremor",
                "MilPontos",
                "Crescente",
                "Roseira",
                "Investida",
                "MareRubra",
                "SerpenteViva",
                "Roda",
                "Risco",
                "Badalada",
                "Desafio",
                "Machadada",
                "LaminaRubra",
                "Kunai",
                "PassoSombrio",
                "ChuvaDeFlechas",
                "TiroRecuado",
                "BolaDeFogo",
                "PrisaoDeGelo",
                "PalmaDeVento",
                "CemPunhos",
                "Leque",
                "Retorno",
                "Pavio",
                "Brasa",
                "Peconha",
                "Sangria",
            ]
        );
    }

    #[test]
    fn every_icon_is_drawn_and_none_repeats() {
        let count = TABLE.len();
        assert_eq!(count, 28);
        let sheet = skills();
        assert_eq!((sheet.w, sheet.h), (CELL * count, CELL));

        let mut seen = Vec::with_capacity(count);
        for (i, (name, _)) in TABLE.iter().enumerate() {
            let mut pixels = Vec::with_capacity(CELL * CELL);
            let mut painted = 0usize;
            let mut bright = 0usize;
            for y in 0..CELL {
                for x in 0..CELL {
                    let px = sheet.get((i * CELL + x) as i32, y as i32);
                    pixels.push(px);
                    if px[3] > 0 {
                        assert_eq!(px[3], 255, "quadro {i} ({name}) tem alpha parcial");
                        painted += 1;
                        let on_edge = x == 0 || x == CELL - 1 || y == 0 || y == CELL - 1;
                        assert!(
                            !on_edge,
                            "quadro {i} ({name}) encostou na borda em ({x}, {y})"
                        );
                        let lum = (u32::from(px[0]) * 3 + u32::from(px[1]) * 6 + u32::from(px[2]))
                            / 10;
                        if lum >= 135 {
                            bright += 1;
                        }
                    }
                }
            }
            assert!(
                painted >= 120,
                "quadro {i} ({name}) tem só {painted} pixels pintados (mínimo 120)"
            );
            assert!(
                bright >= 24,
                "quadro {i} ({name}) tem só {bright} pixels claros para ler no fundo escuro"
            );
            for (prev, other) in seen.iter().enumerate() {
                assert_ne!(
                    other, &pixels,
                    "quadro {i} ({name}) é igual ao quadro {prev} ({})",
                    TABLE[prev].0
                );
            }
            seen.push(pixels);
        }
    }

    #[test]
    fn modifiers_share_a_gem_family_silhouette() {
        let sheet = skills();
        let mask = |idx: usize| -> Vec<bool> {
            (0..CELL * CELL)
                .map(|k| sheet.get((idx * CELL + k % CELL) as i32, (k / CELL) as i32)[3] > 0)
                .collect()
        };
        let first_mod = mask(22);
        assert!(
            first_mod.iter().filter(|&&b| b).count() >= 120,
            "primeiro modificador está vazio"
        );
        // Todos os 6 modificadores dividem a mesma moldura de gema.
        for (idx, (name, _)) in TABLE.iter().enumerate().skip(23) {
            let cur = mask(idx);
            let shared = first_mod
                .iter()
                .zip(cur.iter())
                .filter(|&(&a, &b)| a && b)
                .count();
            let union = first_mod
                .iter()
                .zip(cur.iter())
                .filter(|&(&a, &b)| a || b)
                .count()
                .max(1);
            let iou = shared as f32 / union as f32;
            assert!(
                iou >= 0.72,
                "modificador {idx} ({name}) foge da silhueta da família (IoU {iou:.2})",
            );
        }
    }
}
