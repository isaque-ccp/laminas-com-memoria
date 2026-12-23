//! Inimigos e moradores.

use crate::sprites::{FRONT, FRONT_LEGS, Sheet};

/// Lobo de lado, virado para a esquerda: dois passos, preparo e bote.
pub fn wolf() -> Sheet {
    let head_body = [
        "................",
        "................",
        "................",
        "..k.k...........",
        ".kEkEk........k.",
        ".kEEEEk......kEk",
        "kEYEEEEkkkkkkkEk",
        "kEEEEEEEEEEEEEEk",
        ".kLLkEEEEEEEEEk.",
        "..kkkLEEEEEEEk..",
        "....kLLLLEEEEk..",
        "....kEkkkkkEEk..",
    ];
    let legs = [
        [
            "....kEk...kEEk..",
            "....kEk...kkEk..",
            "....kLk....kLk..",
            "....kkk....kkk..",
        ],
        [
            "...kEkkk.kEkkEk.",
            "..kEk.kEkEk.kEk.",
            "..kLk.kLkLk.kLk.",
            "..kkk.kkkkk.kkk.",
        ],
    ];
    let body = Sheet::art(&head_body);
    let mut sheet = Sheet::new(64, 16);
    for (i, legs) in legs.iter().enumerate() {
        let x = i as i32 * 16;
        sheet.paste(&Sheet::art(legs), x, 12);
        sheet.paste(&body, x, 0);
    }
    // Agachado para saltar, com os olhos acesos.
    sheet.paste(&Sheet::art(&legs[1]), 32, 12);
    sheet.paste(&body, 33, 2);
    sheet.set(35, 8, 'r');
    // Esticado no ar.
    let leap = Sheet::art(&[
        "................",
        "................",
        "................",
        "..k.k...........",
        ".kEkEk........kk",
        "kErEEEkkkkkkkkEk",
        "kEEEEEEEEEEEEEk.",
        "kwkwEEEEEEEEEk..",
        ".kkkLLLEEEEEEk..",
        "..kELkkkkkkEEkk.",
        ".kEkkk....kkEEk.",
        "kLk.........kkLk",
        "kk............kk",
        "................",
        "................",
        "................",
    ]);
    sheet.paste(&leap, 48, 0);
    sheet
}

const BONES: [&str; 12] = [
    "................",
    "....kkkkkkk.....",
    "...kwwwwwwwk....",
    "..kwwwwwwwwwk...",
    "..kwkkwwkkwwk...",
    "..kwkrwwkrwwk...",
    "..kwwwkkwwwLk...",
    "...kwkwkwkLk....",
    "....kkkkkkk.....",
    "...kLwLwLwLk....",
    "..kwkkwwwkkwk...",
    "..kwkLwLwLkwk...",
];
const BONE_LEGS: [[&str; 4]; 2] = [
    [
        "..kkkkLwLkkk....",
        "....kwkkkwk.....",
        "....kwk.kwk.....",
        "...kwwk.kwwk....",
    ],
    [
        "..kkkkLwLkkk....",
        "...kwkk.kwk.....",
        "..kwwk..kkwk....",
        "..kkk....kwwk...",
    ],
];

/// Esqueleto de frente: dois passos, guarda, preparo e golpe.
fn bones(cloth: Option<(char, char)>) -> Sheet {
    let mut body = Sheet::art(&BONES);
    if let Some((light, dark)) = cloth {
        // Faixa na testa e manto do duelista.
        for x in 3..12 {
            body.set(x, 3, if x < 9 { light } else { dark });
        }
        for (x, y) in [(12, 4), (13, 5), (13, 6), (14, 7)] {
            body.set(x, y, light);
        }
        for y in 9..12 {
            for x in 4..11 {
                let c = if (x + y) % 3 == 0 { dark } else { light };
                body.set(x, y, c);
            }
        }
    }
    let mut sheet = Sheet::new(16 * 5, 16);
    for (i, (legs, dx, dy)) in [(0, 0, 0), (1, 0, 0), (0, 0, 1), (1, 1, 1), (1, -1, 1)]
        .into_iter()
        .enumerate()
    {
        let x = i as i32 * 16;
        sheet.paste(&Sheet::art(&BONE_LEGS[legs]), x, 12);
        sheet.paste(&body, x + dx, dy);
    }
    if cloth.is_none() {
        // Escudo erguido enquanto defende.
        let shield = Sheet::art(&[
            ".kkkkk.", "kttYttk", "kttYttk", "kYYYYYk", "kttYttk", ".ktYtk.", "..kkk..",
        ]);
        sheet.paste(&shield, 32, 8);
    }
    sheet
}

pub fn skeleton() -> Sheet {
    bones(None)
}

pub fn duelist() -> Sheet {
    bones(Some(('u', 'U')))
}

const BRAGAR: [&str; 28] = [
    "...........kkkkkkkk.............",
    "..........kLLLLLLeEk............",
    ".........kLLLLLLLeeEk...........",
    "....kk...kLkkkkkkkeEk...kk......",
    "...kwwk..kLksYssYskEk..kwwk.....",
    "...kwwwkkkekssSSsskEkkkwwwk.....",
    "....kwwwkkkkooooookkkkwwwk......",
    ".....kkkkRkooooooookRkkkk.......",
    "....kLLLekRkoooooookRkLeeEk.....",
    "...kLLLLeekkkooooookkkLeeeEk....",
    "..kLLLeeeEkLLkooookLekeeeeEEk...",
    "..kLLeeeEkLLLLkookLLeekeeeEEk...",
    "..kkkeeEkkLLLeekkLLeeekkeEkkk...",
    ".kssSkkkkeLLeeeeeeeeeEkkkksSSk..",
    ".ksssSk.kReeeeeeeeeeERk.kssSSk..",
    ".ksssSk.kRReeeeeeeeERRk.kssSSk..",
    ".kkttTk.kRRRkkkkkkRRRRk.kttTkk..",
    ".kttTTk.kttttYYYYttttTk.kttTTk..",
    ".kkkkk..kRRRrYkkYrRRRRk..kkkkk..",
    "........kRRrrrkkrrrRRRk.........",
    "........kRRrrrrrrrrRRRk.........",
    "........kRRrrkkkkrrRRRk.........",
    "........kEEeek..keeEEk..........",
    "........kLeeEk..kLeeEk..........",
    "........kLeeEk..kLeeEk..........",
    ".......kkeeEEk..kkeeEEk.........",
    ".......kttTTTk..kttTTTk.........",
    ".......kkkkkkk..kkkkkkk.........",
];

/// Mestre Bragar, em quadros de 32×32: parado, passo, preparo, golpe, guarda e atordoado.
pub fn bragar() -> Sheet {
    let body = Sheet::art(&BRAGAR);
    let mut sheet = Sheet::new(32 * 6, 32);
    let poses = [
        (1.0, 1.0),
        (1.0, 0.96),
        (1.04, 0.90),
        (1.06, 0.94),
        (0.97, 1.0),
        (1.05, 0.86),
    ];
    for (i, (sx, sy)) in poses.into_iter().enumerate() {
        let x = i as i32 * 32;
        sheet.paste(&body.stretched(sx, sy), x, 4);
        if i == 5 {
            // Estrelas em volta do elmo.
            for (sx, sy) in [(6, 5), (15, 2), (25, 6)] {
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    sheet.set(x + sx + dx, sy + dy, 'Y');
                }
            }
        }
    }
    sheet
}

/// Ferreiro e dois moradores, com dois quadros de respiração cada.
pub fn people() -> Sheet {
    let person = |swaps: &[(char, char)]| {
        let mut one = Sheet::new(16, 16);
        one.paste(&Sheet::art(&FRONT_LEGS[0]), 0, 12);
        one.paste(&Sheet::art(&FRONT), 0, 0);
        one.recolored(swaps)
    };
    let smith = {
        let mut s = person(&[
            ('K', 'T'),
            ('h', 't'),
            ('r', 't'),
            ('R', 'T'),
            ('b', 'E'),
            ('B', 'D'),
        ]);
        // Barba e avental.
        for x in 6..10 {
            s.set(x, 7, 'T');
        }
        for y in 9..12 {
            for x in 6..10 {
                s.set(x, y, 't');
            }
        }
        s
    };
    let elder = person(&[
        ('K', 'L'),
        ('h', 'w'),
        ('r', 'g'),
        ('R', 'G'),
        ('b', 'G'),
        ('B', 'T'),
    ]);
    let girl = person(&[
        ('K', 'o'),
        ('h', 'Y'),
        ('r', 'w'),
        ('R', 'L'),
        ('b', 'u'),
        ('B', 'U'),
    ]);
    let mut sheet = Sheet::new(16 * 6, 16);
    for (i, one) in [smith, elder, girl].iter().enumerate() {
        sheet.paste(one, i as i32 * 32, 0);
        sheet.paste(&one.stretched(1.0, 0.95), i as i32 * 32 + 16, 0);
    }
    sheet
}
