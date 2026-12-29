//! Ícones das vinte peças de armadura e anéis: cinco espaços em quatro famílias.
//! Ordem dos quadros: `slot * 4 + family`, com espaços (capacete, luva, cinto, bota, anel)
//! e famílias (Andarilho, Forja, Sangue, Veneno).

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

const VIAL: Ramp = Ramp([0x4a0a1e, 0x9a1430, 0xd8264a, 0xff6a7a, 0xffd6d8]);
const TOXIC: Ramp = Ramp([0x0f3a2c, 0x1f7a3f, 0x4fc24a, 0x9cf05a, 0xe8ffb0]);

// --- Capacete (0..3) ---

fn straw_hat() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Sombra funda sob a aba do chapéu, mantendo a silhueta cônica limpa do kasa.
    let mut under = Part::of(&s);
    under.disc((16.0, 21.8), (12.4, 3.0), WOOD, 1);
    under.disc((16.0, 22.0), (9.2, 1.8), LEATHER, 0);
    s.lay(&under);

    // Cone simétrico de palha trançada (sugegasa).
    let mut crown = Part::of(&s);
    let dome: [Point; 9] = [
        (16.0, 6.4),
        (21.4, 10.8),
        (26.8, 15.8),
        (29.2, 20.0),
        (23.2, 21.8),
        (16.0, 22.2),
        (8.8, 21.8),
        (2.8, 20.0),
        (5.2, 15.8),
    ];
    crown.poly_by(&dome, STRAW, |u, v| match u + v * 0.18 {
        t if t < 0.34 => 3,
        t if t > 0.72 => 1,
        _ => 2,
    });
    crown.inside();
    // Fios radiais do trançado de palha.
    for (tx, tone) in [
        (5.6, 3),
        (9.2, 4),
        (12.8, 3),
        (19.2, 1),
        (22.8, 1),
        (26.4, 1),
    ] {
        crown.line((16.0, 7.4), (tx, 21.4), STRAW, tone);
    }
    // Corda trançada cingindo a copa com pequeno nó lateral.
    crown.trail(
        &[
            (7.4, 15.8),
            (11.6, 17.2),
            (16.0, 17.6),
            (20.4, 17.2),
            (24.6, 15.8),
        ],
        1.5,
        1.5,
        LEATHER,
    );
    crown.ball((22.4, 16.8), (1.7, 1.5), WOOD);
    s.lay(&crown);

    // Remate de madeira no vértice do cone.
    let mut tip = Part::of(&s);
    tip.ball((16.0, 7.2), (2.4, 1.5), WOOD);
    s.lay(&tip);
    s.dot(14, 7, STRAW.0[4]);
    s.outlined(INK)
}

fn guard_helm() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Protetor de nuca (shikoro) aberto nas duas laterais, deixando o centro vazado para o rosto.
    let mut neck = Part::of(&s);
    neck.lit(
        &[(5.4, 17.6), (11.6, 17.6), (11.2, 26.6), (3.8, 25.2)],
        IRON,
    );
    neck.lit(
        &[(20.4, 17.6), (26.6, 17.6), (28.2, 25.2), (20.8, 26.6)],
        IRON,
    );
    neck.inside();
    neck.line((4.6, 21.2), (11.4, 21.2), IRON, 0);
    neck.line((20.6, 21.2), (27.4, 21.2), IRON, 0);
    neck.line((4.0, 23.8), (11.2, 23.8), IRON, 0);
    neck.line((20.8, 23.8), (28.0, 23.8), IRON, 0);
    s.lay(&neck);

    // Sombra rasa logo sob a pala, deixando o vão do queixo vazado na silhueta.
    let mut dark = Part::of(&s);
    dark.poly(
        &[(10.4, 17.2), (21.6, 17.2), (21.0, 21.0), (11.0, 21.0)],
        NIGHT,
        0,
    );
    s.lay(&dark);

    // Copa de ferro arredondada.
    let mut bowl = Part::of(&s);
    bowl.ball((16.0, 14.4), (9.2, 6.8), IRON);
    bowl.inside();
    bowl.line((16.0, 7.6), (16.0, 18.0), IRON, 1);
    bowl.line((11.2, 8.6), (10.2, 17.2), IRON, 3);
    s.lay(&bowl);

    // Pala frontal (mabizashi) sobre o vão do rosto.
    let mut brow = Part::of(&s);
    brow.trail(&[(7.6, 17.8), (16.0, 16.0), (24.4, 17.8)], 1.5, 1.5, STEEL);
    s.lay(&brow);

    // Chifres em meia-lua de brasa (kuwagata) nascendo do broche frontal.
    let mut crest = Part::of(&s);
    crest.trail(&[(16.0, 13.0), (11.2, 9.4), (7.6, 4.4)], 2.1, 0.8, EMBER);
    crest.trail(&[(16.0, 13.0), (20.8, 9.4), (24.4, 4.4)], 2.1, 0.8, EMBER);
    crest.ball((16.0, 13.0), (2.4, 2.2), EMBER);
    s.lay(&crest);
    s.dot(15, 12, EMBER.0[4]);
    s.dot(16, 12, EMBER.0[4]);
    s.outlined(INK)
}

fn acolyte_hood() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Capuz pontudo e manto de ombros em vermelho carmesim, com recorte na base.
    let mut hood = Part::of(&s);
    hood.lit(
        &[
            (23.6, 4.2),
            (24.6, 11.0),
            (25.2, 19.0),
            (27.8, 25.8),
            (20.6, 27.4),
            (16.0, 25.6),
            (11.4, 27.4),
            (4.2, 25.8),
            (6.8, 19.0),
            (8.2, 11.4),
            (14.8, 6.2),
        ],
        VIAL,
    );
    hood.inside();
    hood.line((14.2, 7.6), (22.6, 5.4), VIAL, 3);
    hood.line((7.6, 22.4), (10.8, 26.8), BLOOD, 1);
    hood.line((24.0, 22.0), (21.0, 26.8), BLOOD, 0);
    s.lay(&hood);

    // Abertura escura em arco ogival do rosto.
    let mut opening = Part::of(&s);
    opening.poly(
        &[
            (15.6, 10.6),
            (20.2, 14.6),
            (20.4, 21.8),
            (15.6, 23.4),
            (10.8, 21.8),
            (11.0, 14.6),
        ],
        NIGHT,
        0,
    );
    s.lay(&opening);

    // Coroa/presas de osso no alto do arco e fecho de osso no pescoço.
    let mut bone = Part::of(&s);
    bone.poly(&[(11.8, 12.6), (15.6, 9.2), (19.4, 12.6), (15.6, 11.6)], BONE, 3);
    bone.limb((11.0, 24.4), 1.6, (20.6, 24.4), 1.6, BONE);
    bone.ball((15.8, 24.4), (2.2, 2.0), BONE);
    s.lay(&bone);
    s.dot(15, 24, VIAL.0[3]);
    s.dot(16, 24, VIAL.0[2]);
    s.outlined(INK)
}

fn scaled_hood() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Crista dorsal verde-veneno subindo pela curva do capuz.
    let mut fin = Part::of(&s);
    fin.poly(&[(12.8, 9.0), (16.4, 3.8), (19.8, 8.6)], TOXIC, 3);
    fin.poly(&[(18.0, 9.4), (23.2, 5.4), (23.4, 11.6)], TOXIC, 2);
    fin.poly(&[(8.8, 11.2), (10.6, 6.2), (14.0, 9.6)], TOXIC, 3);
    s.lay(&fin);

    // Capuz de escamas roxas com pontas nos ombros e recorte na gola.
    let mut hood = Part::of(&s);
    hood.lit(
        &[
            (16.0, 7.6),
            (23.6, 11.2),
            (25.4, 19.0),
            (28.0, 25.8),
            (20.8, 27.4),
            (16.0, 25.8),
            (11.2, 27.4),
            (4.0, 25.8),
            (6.6, 19.0),
            (8.4, 11.2),
        ],
        PURPLE,
    );
    hood.inside();
    // Escamas sobrepostas no capuz e nos ombros.
    for (cx, cy) in [
        (11.4, 12.0),
        (20.6, 12.0),
        (8.8, 17.8),
        (23.2, 17.8),
        (8.6, 23.6),
        (23.4, 23.6),
    ] {
        hood.disc((cx, cy), (3.2, 2.2), PURPLE, 1);
        hood.disc((cx - 0.5, cy - 0.5), (2.4, 1.6), PURPLE, 3);
    }
    s.lay(&hood);

    // Abertura escura em arco do rosto, limpa (sem parecer rosto).
    let mut opening = Part::of(&s);
    opening.poly(
        &[
            (16.0, 11.2),
            (20.6, 15.0),
            (20.6, 21.8),
            (16.0, 23.2),
            (11.4, 21.8),
            (11.4, 15.0),
        ],
        NIGHT,
        0,
    );
    s.lay(&opening);

    // Fecho de presa/gema verde na gola e friso verde na barra dos ombros.
    let mut trim = Part::of(&s);
    trim.limb((5.6, 25.8), 1.0, (11.2, 26.8), 1.0, TOXIC);
    trim.limb((20.8, 26.8), 1.0, (26.4, 25.8), 1.0, TOXIC);
    trim.poly(&[(13.2, 23.2), (18.8, 23.2), (16.0, 27.2)], TOXIC, 3);
    s.lay(&trim);
    s.dot(15, 24, TOXIC.0[4]);
    s.dot(16, 24, TOXIC.0[4]);
    s.outlined(INK)
}

// --- Luva (4..7) ---

/// Silhueta base de luva erguida: polegar bem destacado à esquerda, quatro dedos separados
/// no topo, palma e punho acinturado.
fn glove_body(s: &mut Sheet, main: Ramp, cuff: Ramp, finger_tip: Option<Ramp>) {
    // Quatro dedos mais esguios e com vales visíveis no topo para manter silhueta de mão em 16 px.
    let fingers: [(f32, f32, f32); 4] = [
        (11.2, 6.4, 1.45),
        (14.8, 4.4, 1.5),
        (18.6, 5.0, 1.45),
        (22.4, 7.6, 1.35),
    ];
    let mut hand = Part::of(s);
    for (fx, top_y, r) in fingers {
        hand.limb((fx, top_y), r, (fx, 13.6), r + 0.25, main);
    }
    // Polegar longo e bem destacado para fora à esquerda.
    hand.trail(&[(11.4, 18.8), (7.4, 16.0), (4.4, 12.6)], 2.2, 1.55, main);
    // Palma / dorso da mão afinando no pulso antes do punho.
    hand.lit(
        &[
            (10.0, 12.2),
            (23.8, 12.2),
            (23.0, 21.4),
            (11.2, 21.4),
        ],
        main,
    );
    s.lay(&hand);

    if let Some(tip) = finger_tip {
        let mut tips = Part::of(s);
        for (fx, top_y, r) in fingers {
            tips.ball((fx, top_y + 0.7), (r, r * 1.15), tip);
        }
        tips.ball((4.4, 12.6), (1.55, 1.55), tip);
        s.lay_soft(&tips);
    }

    // Punho alargado na base, criando cintura clara no pulso.
    let mut wrist = Part::of(s);
    wrist.lit(
        &[
            (10.2, 21.2),
            (24.0, 21.2),
            (25.4, 27.4),
            (8.8, 27.4),
        ],
        cuff,
    );
    s.lay(&wrist);
}

fn worn_gloves() -> Sheet {
    let mut s = Sheet::new(32, 32);
    glove_body(&mut s, LEATHER, LEATHER, None);
    // Faixa de reforço costurada no dorso da mão (sem parecer um rosto).
    let mut patch = Part::of(&s);
    patch.lit(
        &[(11.4, 14.2), (22.6, 14.2), (22.2, 17.4), (11.8, 17.4)],
        STRAW,
    );
    patch.inside();
    patch.line((12.4, 15.8), (21.6, 15.8), LEATHER, 1);
    s.lay(&patch);
    // Corda de palha enrolada no punho com nó lateral.
    let mut rope = Part::of(&s);
    rope.limb((9.8, 22.8), 1.35, (24.4, 22.4), 1.35, STRAW);
    rope.limb((9.2, 25.6), 1.35, (25.0, 25.2), 1.35, STRAW);
    rope.ball((24.8, 24.0), (1.7, 1.7), STRAW);
    s.lay(&rope);
    // Separação entre os dedos.
    for x in [13, 17, 20] {
        s.dot(x, 10, LEATHER.0[0]);
    }
    s.outlined(INK)
}

fn ember_gauntlets() -> Sheet {
    let mut s = Sheet::new(32, 32);
    glove_body(&mut s, IRON, IRON, None);
    // Placas metálicas nos nós dos dedos com fendas de brasa acesas.
    let mut plates = Part::of(&s);
    plates.limb((11.0, 13.0), 1.5, (22.6, 13.0), 1.5, STEEL);
    plates.limb((11.8, 14.4), 1.1, (22.0, 14.4), 1.1, EMBER);
    // Gema/respiro de brasa em losango no dorso e filete no punho.
    plates.poly(
        &[(17.0, 16.0), (19.6, 18.4), (17.0, 20.6), (14.4, 18.4)],
        EMBER,
        3,
    );
    plates.limb((10.4, 24.6), 1.2, (23.8, 24.6), 1.2, EMBER);
    s.lay(&plates);
    for (x, y) in [(13, 14), (17, 14), (20, 14), (17, 18)] {
        s.dot(x, y, EMBER.0[4]);
    }
    s.dot(11, 22, STEEL.0[4]);
    s.outlined(INK)
}

fn pruner_gloves() -> Sheet {
    let mut s = Sheet::new(32, 32);
    glove_body(&mut s, VIAL, BLOOD, None);
    // Garras afiadas de osso nas pontas dos dedos (podadora).
    let mut claws = Part::of(&s);
    for (fx, top_y) in [(11.2, 5.2), (14.8, 3.4), (18.6, 4.0), (22.4, 6.4)] {
        claws.poly(
            &[(fx - 1.3, top_y + 2.4), (fx, top_y), (fx + 1.3, top_y + 2.4)],
            BONE,
            3,
        );
    }
    claws.poly(&[(3.0, 11.2), (5.8, 11.6), (4.2, 14.0)], BONE, 3);
    // Espinhos de osso nos nós dos dedos e fecho de osso no punho.
    for fx in [12.4, 16.8, 21.0] {
        claws.poly(&[(fx - 1.2, 14.8), (fx, 12.6), (fx + 1.2, 14.8)], BONE, 3);
    }
    claws.limb((10.4, 24.4), 1.4, (23.8, 24.4), 1.4, BONE);
    s.lay(&claws);
    s.dot(16, 24, VIAL.0[2]);
    s.dot(17, 24, VIAL.0[3]);
    s.outlined(INK)
}

fn apothecary_gloves() -> Sheet {
    let mut s = Sheet::new(32, 32);
    glove_body(&mut s, PURPLE, PURPLE, Some(TOXIC));
    // Padrão limpo de escamas em V no dorso e filete verde no punho.
    let mut detail = Part::of(&s);
    detail.line((12.5, 14.2), (16.8, 17.6), PURPLE, 1);
    detail.line((21.2, 14.2), (16.8, 17.6), PURPLE, 1);
    detail.line((13.0, 13.4), (16.8, 16.4), PURPLE, 3);
    detail.line((20.6, 13.4), (16.8, 16.4), PURPLE, 3);
    detail.line((13.2, 17.4), (16.8, 20.2), PURPLE, 1);
    detail.line((20.4, 17.4), (16.8, 20.2), PURPLE, 1);
    detail.limb((10.0, 24.0), 1.35, (24.0, 24.0), 1.35, TOXIC);
    s.lay(&detail);
    for (x, y) in [(11, 6), (15, 4), (19, 5), (4, 12)] {
        s.dot(x, y, TOXIC.0[4]);
    }
    s.outlined(INK)
}

// --- Cinto (8..11) ---

/// Faixa horizontal em laço 3D de cintura com vão aberto entre o aro de trás e a faixa da frente.
fn belt_loop(s: &mut Sheet, band: Ramp) {
    let mut back = Part::of(s);
    back.trail(
        &[
            (4.4, 15.2),
            (8.6, 8.6),
            (16.0, 7.2),
            (23.4, 8.6),
            (27.6, 15.2),
        ],
        1.8,
        1.8,
        band,
    );
    back.inside();
    back.poly(&[(3.0, 5.0), (29.0, 5.0), (29.0, 16.0), (3.0, 16.0)], band, 1);
    s.lay(&back);

    let mut front = Part::of(s);
    front.lit(
        &[
            (3.4, 13.8),
            (9.0, 15.6),
            (16.0, 16.2),
            (23.0, 15.6),
            (28.6, 13.8),
            (28.6, 19.6),
            (23.0, 21.4),
            (16.0, 22.0),
            (9.0, 21.4),
            (3.4, 19.6),
        ],
        band,
    );
    s.lay(&front);
}

fn braided_rope() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Laço de trás da corda bem aberto para ler como cinto.
    let mut back = Part::of(&s);
    back.trail(
        &[
            (5.4, 15.4),
            (9.4, 8.8),
            (16.0, 7.4),
            (22.6, 8.8),
            (26.6, 15.4),
        ],
        1.8,
        1.8,
        WOOD,
    );
    s.lay(&back);

    // Pontas trançadas caindo do nó central.
    let mut tails = Part::of(&s);
    tails.trail(&[(14.2, 19.8), (12.0, 23.6), (10.2, 26.8)], 1.9, 1.3, STRAW);
    tails.trail(&[(17.8, 19.8), (20.0, 23.6), (21.8, 26.8)], 1.9, 1.3, STRAW);
    s.lay(&tails);

    // Corda grossa trançada na frente.
    let mut front = Part::of(&s);
    front.trail(
        &[
            (5.4, 16.0),
            (10.0, 18.2),
            (16.0, 18.8),
            (22.0, 18.2),
            (26.6, 16.0),
        ],
        2.7,
        2.7,
        STRAW,
    );
    front.inside();
    for x in [6.8, 10.2, 21.8, 25.2] {
        front.line((x - 1.4, 14.4), (x + 1.4, 21.0), WOOD, 1);
        front.line((x - 0.4, 14.4), (x + 2.0, 20.2), STRAW, 4);
    }
    s.lay(&front);

    // Nó duplo no centro.
    let mut knot = Part::of(&s);
    knot.ball((14.2, 18.4), (2.6, 2.7), STRAW);
    knot.ball((17.8, 18.4), (2.6, 2.7), STRAW);
    knot.ball((16.0, 17.2), (2.2, 2.0), LEATHER);
    s.lay(&knot);
    s.outlined(INK)
}

fn bellows_belt() -> Sheet {
    let mut s = Sheet::new(32, 32);
    belt_loop(&mut s, IRON);

    // Rebites de aço nas laterais do cinto.
    for (x, y) in [(6, 17), (9, 18), (23, 18), (26, 17)] {
        s.dot(x, y, STEEL.0[4]);
        s.dot(x, y + 1, IRON.0[0]);
    }

    // Fivela pesada de ferro com miolo em brasa viva, deixando o vão superior do cinto bem aberto.
    let mut buckle = Part::of(&s);
    buckle.lit(
        &[(11.4, 14.8), (20.6, 14.8), (20.6, 24.0), (11.4, 24.0)],
        IRON,
    );
    buckle.inside();
    buckle.poly(
        &[(13.4, 16.6), (18.6, 16.6), (18.6, 22.2), (13.4, 22.2)],
        EMBER,
        2,
    );
    buckle.poly(
        &[(14.6, 17.8), (17.4, 17.8), (17.4, 21.0), (14.6, 21.0)],
        EMBER,
        3,
    );
    s.lay(&buckle);
    s.dot(15, 19, EMBER.0[4]);
    s.dot(16, 19, EMBER.0[4]);
    s.dot(15, 20, EMBER.0[4]);
    s.dot(12, 15, STEEL.0[4]);
    s.outlined(INK)
}

fn crimson_sash() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Pontas da faixa caindo do centro.
    let mut tails = Part::of(&s);
    tails.lit(
        &[(14.2, 20.0), (17.0, 21.0), (12.8, 27.6), (8.8, 26.2)],
        VIAL,
    );
    tails.lit(
        &[(17.8, 20.0), (23.2, 26.2), (19.2, 27.6), (15.0, 21.0)],
        BLOOD,
    );
    s.lay(&tails);

    belt_loop(&mut s, VIAL);

    // Fecho de osso esculpido (obidome) com gema rubra.
    let mut clasp = Part::of(&s);
    clasp.lit(
        &[(12.0, 14.8), (20.0, 14.8), (19.4, 22.0), (12.6, 22.0)],
        BONE,
    );
    clasp.inside();
    clasp.ball((16.0, 18.4), (1.9, 1.9), VIAL);
    s.lay(&clasp);
    s.dot(15, 17, VIAL.0[4]);
    s.outlined(INK)
}

fn vial_belt() -> Sheet {
    let mut s = Sheet::new(32, 32);
    belt_loop(&mut s, PURPLE);

    // Três frascos verdes de veneno pendurados na frente do cinto.
    for (vx, vy, r) in [(9.0, 21.2, 2.7), (16.0, 22.2, 3.2), (23.0, 21.2, 2.7)] {
        let mut glass = Part::of(&s);
        glass.limb((vx, vy - 5.0), 1.35, (vx, vy - 2.6), 1.35, STEEL);
        glass.ball((vx, vy), (r, r * 1.08), TOXIC);
        s.lay(&glass);
        let mut cork = Part::of(&s);
        cork.limb((vx - 1.0, vy - 6.0), 1.05, (vx + 1.0, vy - 6.0), 1.05, LEATHER);
        s.lay(&cork);
        s.dot((vx - 1.0) as i32, (vy - 1.0) as i32, 0xffffff);
    }
    s.outlined(INK)
}

// --- Bota (12..15) ---

/// Silhueta em L de uma bota voltada para a direita: cano à esquerda, pé avançando à direita.
fn boot_base(s: &mut Sheet, upper: Ramp, sole: Ramp, toe_lift: f32) {
    let mut body = Part::of(s);
    body.lit(
        &[
            (7.2, 6.2),
            (16.8, 6.2),
            (17.4, 17.2),
            (24.5, 19.5 - toe_lift * 0.4),
            (27.8, 21.2 - toe_lift),
            (27.2, 24.8),
            (18.0, 25.0),
            (16.0, 25.6),
            (6.8, 25.6),
        ],
        upper,
    );
    s.lay(&body);

    // Sola grossa com recorte de salto.
    let mut base = Part::of(s);
    base.poly(
        &[(6.4, 24.4), (16.0, 24.4), (16.0, 27.2), (6.6, 27.2)],
        sole,
        1,
    );
    base.poly(
        &[
            (16.0, 23.8),
            (27.6, 23.6),
            (27.0, 26.6),
            (18.2, 26.6),
            (16.0, 25.8),
        ],
        sole,
        2,
    );
    s.lay(&base);
}

fn sandals() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Faixa de pano na canela (kyahan) mantendo a silhueta em L das botas.
    let mut wrap = Part::of(&s);
    wrap.lit(
        &[
            (8.0, 6.6),
            (16.6, 6.6),
            (17.2, 18.8),
            (24.0, 21.2),
            (24.0, 23.6),
            (7.6, 23.6),
        ],
        FUR,
    );
    s.lay(&wrap);

    // Sola grossa de palha trançada (waraji), erguida na ponta.
    let mut sole = Part::of(&s);
    sole.lit(
        &[
            (6.2, 22.8),
            (23.5, 22.8),
            (28.0, 20.8),
            (27.8, 24.4),
            (22.5, 26.6),
            (6.6, 26.6),
        ],
        STRAW,
    );
    sole.inside();
    for x in [9, 13, 17, 21, 25] {
        sole.line((x as f32, 23.2), (x as f32 - 1.0, 26.4), WOOD, 1);
    }
    s.lay(&sole);

    // Cordas cruzadas na canela e no peito do pé.
    let mut laces = Part::of(&s);
    for (a, b) in [
        ((7.8, 9.6), (16.8, 13.2)),
        ((16.8, 9.6), (7.8, 13.2)),
        ((7.8, 15.2), (17.0, 18.8)),
        ((17.0, 15.2), (7.8, 18.8)),
        ((14.5, 20.4), (25.6, 22.2)),
    ] {
        laces.limb(a, 1.05, b, 1.05, STRAW);
    }
    laces.limb((7.6, 7.6), 1.3, (17.0, 7.6), 1.3, LEATHER);
    s.lay(&laces);
    s.outlined(INK)
}

fn iron_boots() -> Sheet {
    let mut s = Sheet::new(32, 32);
    boot_base(&mut s, IRON, IRON, 0.0);

    // Caneleira dobrada e chapas articuladas de ferro.
    let mut cuff = Part::of(&s);
    cuff.lit(&[(5.8, 5.4), (18.2, 5.4), (17.6, 10.6), (6.4, 10.6)], IRON);
    cuff.inside();
    cuff.line((6.4, 9.4), (17.6, 9.4), EMBER, 2);
    s.lay(&cuff);

    // Fivela de brasa no tornozelo e friso de brasa na frente da caneleira.
    let mut ember = Part::of(&s);
    ember.poly(
        &[(15.0, 11.4), (17.2, 11.4), (17.4, 17.6), (15.4, 17.6)],
        EMBER,
        2,
    );
    ember.poly(
        &[(18.6, 18.4), (21.6, 20.4), (19.6, 22.6), (16.6, 20.6)],
        EMBER,
        3,
    );
    s.lay(&ember);
    s.dot(16, 13, EMBER.0[4]);
    s.dot(19, 20, EMBER.0[4]);
    s.dot(8, 7, STEEL.0[4]);
    s.dot(9, 14, STEEL.0[3]);
    s.dot(9, 15, STEEL.0[3]);
    s.outlined(INK)
}

fn palace_shoes() -> Sheet {
    let mut s = Sheet::new(32, 32);
    // Ponta curvada para cima de sapato do palácio.
    boot_base(&mut s, VIAL, BLOOD, 2.8);

    // Ponta enrolada para cima.
    let mut curl = Part::of(&s);
    curl.trail(&[(25.0, 21.2), (28.2, 19.0), (26.4, 16.4)], 2.0, 1.2, VIAL);
    s.lay_soft(&curl);

    // Gola de osso esculpido, salto de osso e broche de osso no tornozelo.
    let mut bone = Part::of(&s);
    bone.lit(&[(6.2, 5.6), (17.8, 5.6), (17.2, 10.4), (6.6, 10.4)], BONE);
    bone.poly(
        &[(16.2, 17.8), (19.6, 19.2), (17.8, 22.2), (14.6, 20.6)],
        BONE,
        3,
    );
    bone.poly(
        &[(6.6, 24.4), (11.6, 24.4), (11.2, 27.0), (6.8, 27.0)],
        BONE,
        2,
    );
    s.lay(&bone);
    s.dot(12, 8, VIAL.0[2]);
    s.dot(17, 20, VIAL.0[3]);
    s.outlined(INK)
}

fn marsh_boots() -> Sheet {
    let mut s = Sheet::new(32, 32);
    boot_base(&mut s, PURPLE, TOXIC, 0.0);

    // Cano dobrado com escamas roxas bem definidas.
    let mut cuff = Part::of(&s);
    cuff.lit(&[(5.8, 5.4), (18.2, 5.4), (17.6, 11.4), (6.4, 11.4)], PURPLE);
    cuff.inside();
    for (cx, cy) in [(9.0, 8.8), (14.6, 8.8)] {
        cuff.disc((cx, cy), (2.7, 2.1), PURPLE, 1);
        cuff.disc((cx - 0.5, cy - 0.5), (2.0, 1.4), PURPLE, 3);
    }
    s.lay(&cuff);

    // Fivela verde no tornozelo e lama tóxica respingada na barra da sola.
    let mut slime = Part::of(&s);
    slime.ball((17.0, 18.8), (2.2, 1.8), TOXIC);
    slime.limb((8.0, 24.6), 1.3, (26.4, 24.4), 1.3, TOXIC);
    s.lay(&slime);
    s.dot(16, 18, TOXIC.0[4]);
    s.dot(12, 23, TOXIC.0[3]);
    s.dot(22, 24, TOXIC.0[4]);
    s.outlined(INK)
}

// --- Anel (16..19) ---

/// Aro elíptico liso com sombreamento 3D no mesmo ângulo de luz de `ink.rs` e centro vazado largo.
fn ring_band(s: &mut Sheet, band: Ramp, rx: f32, ry: f32, half_w: f32) {
    let (cx, cy) = (16.0_f32, 19.0_f32);
    let mut hoop = Part::of(s);
    for y in 0..32 {
        for x in 0..32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let r = (dx / rx).hypot(dy / ry);
            if r < 0.001 {
                continue;
            }
            // Distância aproximada em pixels até o contorno da elipse.
            let grad = (dx / (rx * rx)).hypot(dy / (ry * ry));
            let dist = (r - 1.0) / grad;
            if dist.abs() <= half_w {
                let u = dist / half_w;
                let (nx0, ny0) = ((dx / (rx * rx)) / grad, (dy / (ry * ry)) / grad);
                let nz = (1.0 - u * u).max(0.0).sqrt();
                let (nx, ny) = (nx0 * u, ny0 * u);
                let l = nx * -0.52 + ny * -0.70 + nz * 0.49;
                let tone = match l {
                    l if l < 0.12 => 1,
                    l if l < 0.72 => 2,
                    _ => 3,
                };
                hoop.px(x, y, band, tone);
            }
        }
    }
    s.lay(&hoop);
}

fn rope_ring() -> Sheet {
    let mut s = Sheet::new(32, 32);
    ring_band(&mut s, STRAW, 8.3, 7.2, 2.35);

    // Frisos diagonais de corda torcida contidos dentro do aro.
    let mut twist = Part::of(&s);
    for y in 10..29 {
        for x in 5..27 {
            if s.full(x, y) && (x + y) % 4 == 0 {
                twist.px(x, y, WOOD, 1);
            } else if s.full(x, y) && (x + y) % 4 == 2 && x < 18 && y < 22 {
                twist.px(x, y, STRAW, 4);
            }
        }
    }
    s.lay_soft(&twist);

    // Nó trançado no topo do anel.
    let mut knot = Part::of(&s);
    knot.ball((13.0, 10.6), (2.9, 2.3), STRAW);
    knot.ball((19.0, 10.6), (2.9, 2.3), STRAW);
    knot.ball((16.0, 8.2), (3.1, 2.7), STRAW);
    knot.ball((16.0, 10.2), (1.9, 1.7), LEATHER);
    s.lay(&knot);
    s.dot(15, 7, STRAW.0[4]);
    s.outlined(INK)
}

fn ember_ring() -> Sheet {
    let mut s = Sheet::new(32, 32);
    ring_band(&mut s, IRON, 8.3, 7.2, 2.45);
    // Brilho metálico no ombro esquerdo do aro.
    for (x, y) in [(8, 15), (9, 14), (8, 16)] {
        s.dot(x, y, STEEL.0[4]);
    }

    // Engaste de ferro com pedra de brasa acesa no topo.
    let mut mount = Part::of(&s);
    mount.lit(
        &[(10.4, 11.4), (21.6, 11.4), (19.6, 14.2), (12.4, 14.2)],
        IRON,
    );
    s.lay(&mount);

    let mut gem = Part::of(&s);
    gem.poly(
        &[(16.0, 4.4), (20.8, 8.8), (16.0, 13.0), (11.2, 8.8)],
        EMBER,
        2,
    );
    gem.inside();
    gem.poly(
        &[(16.0, 5.8), (19.2, 8.8), (16.0, 11.6), (12.8, 8.8)],
        EMBER,
        3,
    );
    s.lay(&gem);
    for (x, y) in [(15, 7), (16, 7), (15, 8)] {
        s.dot(x, y, EMBER.0[4]);
    }
    s.outlined(INK)
}

fn ruby_ring() -> Sheet {
    let mut s = Sheet::new(32, 32);
    ring_band(&mut s, BONE, 8.3, 7.2, 2.25);

    // Rubi lapidado preso por garras de osso no topo.
    let mut gem = Part::of(&s);
    gem.poly(
        &[
            (13.0, 5.0),
            (19.0, 5.0),
            (21.4, 8.6),
            (18.6, 12.6),
            (13.4, 12.6),
            (10.6, 8.6),
        ],
        VIAL,
        2,
    );
    gem.inside();
    gem.poly(
        &[(13.2, 5.2), (17.4, 5.2), (15.8, 9.2), (11.6, 8.6)],
        VIAL,
        3,
    );
    s.lay(&gem);

    let mut prongs = Part::of(&s);
    prongs.limb((10.8, 12.2), 1.1, (12.4, 9.6), 0.9, BONE);
    prongs.limb((21.2, 12.2), 1.1, (19.6, 9.6), 0.9, BONE);
    s.lay(&prongs);
    s.dot(13, 6, 0xffffff);
    s.dot(14, 6, VIAL.0[4]);
    s.dot(13, 7, VIAL.0[4]);
    s.outlined(INK)
}

fn serpent_ring() -> Sheet {
    let mut s = Sheet::new(32, 32);
    ring_band(&mut s, PURPLE, 8.3, 7.2, 2.35);

    // Escamas discretas ao longo do corpo da serpente enrolada.
    let mut scales = Part::of(&s);
    for y in 12..28 {
        for x in 6..26 {
            if s.full(x, y) && (x + y) % 5 == 0 {
                scales.px(x, y, PURPLE, 1);
            }
        }
    }
    s.lay_soft(&scales);

    // Cabeça triangular de víbora coroando o aro, com olhos e presa verdes.
    let mut head = Part::of(&s);
    head.lit(
        &[
            (16.0, 4.2),
            (21.6, 7.6),
            (20.4, 12.2),
            (16.0, 13.8),
            (11.6, 12.2),
            (10.4, 7.6),
        ],
        PURPLE,
    );
    head.inside();
    head.line((16.0, 4.8), (16.0, 13.0), PURPLE, 3);
    s.lay(&head);

    // Olhos de veneno e presa/gota verde na boca.
    let mut venom = Part::of(&s);
    venom.ball((13.4, 8.4), (1.4, 1.2), TOXIC);
    venom.ball((18.6, 8.4), (1.4, 1.2), TOXIC);
    venom.poly(&[(14.4, 11.8), (17.6, 11.8), (16.0, 14.4)], TOXIC, 3);
    s.lay_soft(&venom);
    s.dot(13, 8, TOXIC.0[4]);
    s.dot(18, 8, TOXIC.0[4]);
    s.dot(16, 12, TOXIC.0[4]);
    s.outlined(INK)
}

/// Uma linha de vinte quadros de 32×32, no índice `slot * 4 + family`.
pub fn wear() -> Sheet {
    let frames = [
        // Capacete
        straw_hat(),
        guard_helm(),
        acolyte_hood(),
        scaled_hood(),
        // Luva
        worn_gloves(),
        ember_gauntlets(),
        pruner_gloves(),
        apothecary_gloves(),
        // Cinto
        braided_rope(),
        bellows_belt(),
        crimson_sash(),
        vial_belt(),
        // Bota
        sandals(),
        iron_boots(),
        palace_shoes(),
        marsh_boots(),
        // Anel
        rope_ring(),
        ember_ring(),
        ruby_ring(),
        serpent_ring(),
    ];
    Sheet::grid(&frames, frames.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_drawn_and_none_repeats() {
        const CELL: usize = 32;
        const COUNT: usize = 20;
        let sheet = wear();
        assert_eq!((sheet.w, sheet.h), (CELL * COUNT, CELL));

        let mut frames = Vec::with_capacity(COUNT);
        for i in 0..COUNT {
            let mut pixels = Vec::with_capacity(CELL * CELL);
            let mut painted = 0usize;
            for y in 0..CELL {
                for x in 0..CELL {
                    let px = sheet.get((i * CELL + x) as i32, y as i32);
                    pixels.push(px);
                    if px[3] > 0 {
                        painted += 1;
                        let on_edge = x == 0 || x == CELL - 1 || y == 0 || y == CELL - 1;
                        assert!(!on_edge, "quadro {i} encostou na borda em ({x}, {y})");
                    }
                }
            }
            assert!(
                painted >= 80,
                "quadro {i} tem só {painted} pixels pintados (mínimo 80)"
            );
            for (prev, other) in frames.iter().enumerate() {
                assert_ne!(other, &pixels, "quadro {i} é igual ao quadro {prev}");
            }
            frames.push(pixels);
        }
    }
}
