//! Terreno, construções e objetos do mundo.

use crate::sprites::{Sheet, noise};

/// Preenche um bloco com uma cor e salpicos de outras duas.
fn speckled(sheet: &mut Sheet, tile: i32, base: char, dark: char, light: char) {
    for y in 0..16 {
        for x in 0..16 {
            let c = match noise(x + tile * 31, y + 7) % 19 {
                0 => dark,
                1 => light,
                _ => base,
            };
            sheet.set(tile * 16 + x, y, c);
        }
    }
}

/// 0-1 terra, 2-4 piso, 5-6 água, 7 ponte, 8-9 portão aberto e fechado, 10-12 telhado de cima,
/// 13-15 telhado de baixo, 16 parede, 17 parede com janela, 18 porta, 19 lápide, 20 cerca
/// deitada, 21 cerca em pé, 22 margem.
pub fn terrain() -> Sheet {
    let mut s = Sheet::new(16 * 23, 16);
    speckled(&mut s, 0, 'm', 't', 'n');
    speckled(&mut s, 1, 'm', 't', 'n');
    s.paste(&Sheet::art(&[".nn.", "nmmt", ".tt."]), 16 + 9, 9);

    for tile in 2..5 {
        for y in 0..16 {
            for x in 0..16 {
                // Lajes de 8×8, com rachaduras em um dos desenhos.
                let edge = x % 8 == 7 || y % 8 == 7;
                let c = if edge {
                    'E'
                } else if x % 8 == 0 || y % 8 == 0 {
                    'L'
                } else if noise(x + tile * 17, y).is_multiple_of(17) {
                    'E'
                } else {
                    'e'
                };
                s.set(tile * 16 + x, y, c);
            }
        }
    }
    s.paste(
        &Sheet::art(&["E....", ".E...", ".EE..", "...E.", "...EE"]),
        48 + 2,
        3,
    );
    s.paste(&Sheet::art(&["3.3.", ".332", "..2."]), 64 + 9, 9);

    for (tile, shift) in [(5, 0), (6, 3)] {
        for y in 0..16 {
            for x in 0..16 {
                s.set(tile * 16 + x, y, 'b');
            }
        }
        for (x, y) in [(1, 3), (9, 6), (4, 11), (12, 14)] {
            for d in 0..4 {
                let at = (x + d + shift) % 16;
                s.set(tile * 16 + at, y, if d == 0 || d == 3 { 'B' } else { 'l' });
            }
        }
    }

    for y in 0..16 {
        for x in 0..16 {
            let c = match y % 5 {
                4 => 'T',
                0 => 'n',
                _ if x == 0 || x == 15 => 'T',
                _ => 't',
            };
            s.set(7 * 16 + x, y, c);
        }
    }

    // Portão: as laterais ficam; as grades sobem e descem.
    for tile in [8, 9] {
        for y in 0..16 {
            for x in 0..16 {
                s.set(
                    tile * 16 + x,
                    y,
                    if x % 8 == 7 || y % 8 == 7 { 'E' } else { 'e' },
                );
            }
        }
    }
    for x in (1..16).step_by(4) {
        for y in 0..16 {
            s.set(9 * 16 + x, y, 'L');
            s.set(9 * 16 + x + 1, y, 'k');
        }
    }
    for x in 0..16 {
        s.set(9 * 16 + x, 4, 'E');
        s.set(9 * 16 + x, 11, 'E');
    }

    for (tile, side, lower) in [
        (10, -1, false),
        (11, 0, false),
        (12, 1, false),
        (13, -1, true),
        (14, 0, true),
        (15, 1, true),
    ] {
        for y in 0..16_i32 {
            for x in 0..16_i32 {
                let outside = match side {
                    -1 => x == 0,
                    1 => x == 15,
                    _ => false,
                };
                let c = if outside || (!lower && y == 0) || (lower && y == 15) {
                    'k'
                } else if !lower && y <= 2 {
                    'o'
                } else if y % 4 == 3 || (x + (y / 4 % 2) * 4) % 8 == 7 {
                    'R'
                } else {
                    'r'
                };
                s.set(tile * 16 + x, y, c);
            }
        }
    }
    for tile in [16, 17, 18] {
        for y in 0..16 {
            for x in 0..16 {
                let c = if y == 15 {
                    'k'
                } else if y <= 1 {
                    'T'
                } else if x == 0 || x == 15 || y == 14 {
                    't'
                } else {
                    'n'
                };
                s.set(tile * 16 + x, y, c);
            }
        }
    }
    let window = Sheet::art(&["kkkkkk", "kYYkYk", "kYYkYk", "kkkkkk", "kYokYk", "kkkkkk"]);
    s.paste(&window, 17 * 16 + 5, 5);
    let door = Sheet::art(&[
        ".kkkkkkkk.",
        "kttttttttk",
        "kttTttTttk",
        "kttTttTttk",
        "kttTttTttk",
        "kttTttTYtk",
        "kttTttTttk",
        "kttTttTttk",
        "kttTttTttk",
        "kttTttTttk",
        "kttTttTttk",
        "kkkkkkkkkk",
    ]);
    s.paste(&door, 18 * 16 + 3, 4);

    let grave = Sheet::art(&[
        "...kkkkkk...",
        "..kLLLLeek..",
        ".kLLLLLeeEk.",
        ".kLLkkLeeEk.",
        ".kLkkkkeeEk.",
        ".kLLkkLeeEk.",
        ".kLLkkLeeEk.",
        ".kLLLLLeeEk.",
        ".kLLLLeeeEk.",
        "zkkkkkkkkkkz",
        ".zzzzzzzzzz.",
    ]);
    s.paste(&grave, 19 * 16 + 2, 3);

    let rail = Sheet::art(&[
        "..kk........kk..",
        ".kntk......kntk.",
        "kkntkkkkkkkkntkk",
        "nnnttnnnnnnnnttn",
        "kkntkkkkkkkkntkk",
        ".kntk......kntk.",
        "kkntkkkkkkkkntkk",
        "nnnttnnnnnnnnttn",
        "kkntkkkkkkkkntkk",
        ".kttk......kttk.",
        ".kkkk......kkkk.",
    ]);
    s.paste(&rail, 20 * 16, 3);
    for y in 0..16 {
        for (x, c) in [(6, 'k'), (7, 'n'), (8, 't'), (9, 'k')] {
            s.set(21 * 16 + x, y, c);
        }
    }
    // Barranco na água logo abaixo da terra.
    for x in 0..16 {
        let deep = 3 + (noise(x, 3) % 2) as i32;
        for y in 0..deep {
            s.set(22 * 16 + x, y, if y == deep - 1 { 'l' } else { 't' });
        }
    }
    s
}

/// Três árvores de 32×32, com o tronco no meio da base.
pub fn trees() -> Sheet {
    let mut sheet = Sheet::new(96, 32);
    for (i, blobs) in [
        [(16, 12, 10), (9, 16, 7), (23, 16, 7), (16, 19, 8)],
        [(15, 11, 9), (9, 17, 7), (22, 15, 8), (16, 20, 8)],
        [(16, 8, 6), (16, 14, 8), (16, 20, 10), (16, 5, 4)],
    ]
    .into_iter()
    .enumerate()
    {
        let left = i as i32 * 32;
        let trunk = Sheet::art(&["kttTk.", "kttTk.", "kttTTk", "kkkkkk"]);
        sheet.paste(&trunk, left + 13, 27);
        let inside = |x: i32, y: i32, grow: i32| {
            blobs
                .iter()
                .any(|&(cx, cy, r)| (x - cx).pow(2) + (y - cy).pow(2) < (r + grow).pow(2))
        };
        for y in 0..32 {
            for x in 0..32 {
                if !inside(x, y, 0) {
                    if inside(x, y, 1) && y < 30 {
                        sheet.set(left + x, y, 'k');
                    }
                    continue;
                }
                // Luz de cima à esquerda, com folhas salpicadas.
                let lit = inside(x + 3, y + 4, -1) && !inside(x - 3, y - 4, -2);
                let shade = !inside(x + 2, y + 4, 0);
                let c = match (lit, shade, noise(x + left, y) % 6) {
                    (_, true, 0..=4) => 'q',
                    (true, _, 0) => '3',
                    (true, _, _) => 'Q',
                    (_, _, 0) => 'q',
                    (_, _, 1) => '2',
                    _ => 'Q',
                };
                sheet.set(left + x, y, c);
            }
        }
        for (x, y) in [(11, 8), (13, 6), (18, 7), (9, 13), (15, 11), (20, 12)] {
            if inside(x, y, -1) {
                sheet.set(left + x, y, '3');
                sheet.set(left + x + 1, y, '3');
            }
        }
    }
    sheet
}

/// 0-1 fogueira acesa, 2 fogueira em brasa, 3-4 baú fechado e aberto, 5-6 pedra com e sem
/// espada, 7 bigorna.
pub fn props() -> Sheet {
    let mut s = Sheet::new(16 * 8, 16);
    let logs = [
        "..kEk......kEk..",
        ".kLekttkkttkeEk.",
        "..kkkTTttTTkkk..",
        ".kLekkkkkkkkeEk.",
        "..kk..kLek..kk..",
    ];
    let flames = [
        [
            "......oo........",
            ".....oYo........",
            ".....oYYo.o.....",
            "....oYYYooo.....",
            "....oYwYYYo.....",
            "...oYYwwYYYo....",
            "...oYwwwwYYo....",
            "...roYwwwYor....",
            "....rooYYor.....",
        ],
        [
            ".........o......",
            "....o...oYo.....",
            "....oo.oYYo.....",
            ".....ooYYYo.....",
            "....oYYYwYo.....",
            "...oYYYwwYYo....",
            "...oYYwwwwYo....",
            "...roYwwwYor....",
            "....roYYoor.....",
        ],
    ];
    for (i, fire) in flames.iter().enumerate() {
        s.paste(&Sheet::art(&logs), i as i32 * 16, 11);
        s.paste(&Sheet::art(fire), i as i32 * 16, 3);
    }
    s.paste(&Sheet::art(&logs), 32, 11);
    let shut = Sheet::art(&[
        ".kkkkkkkkkkkk.",
        "kooottttttoook",
        "kottttttttttok",
        "kottttYYttttok",
        "kkkkkkYYkkkkkk",
        "kottttkkttttok",
        "kottttttttttok",
        "koTTTTTTTTTTok",
        "kooTTTTTTTTook",
        ".kkkkkkkkkkkk.",
    ]);
    s.paste(&shut, 48 + 1, 5);
    let open = Sheet::art(&[
        ".kkkkkkkkkkkk.",
        "kooTTTTTTTTook",
        "koTTTTTTTTTTok",
        "kkkkkkkkkkkkkk",
        "kKKKKKKKKKKKKk",
        "kkkkkkkkkkkkkk",
        "kottttttttttok",
        "koTTTTTTTTTTok",
        "kooTTTTTTTTook",
        ".kkkkkkkkkkkk.",
    ]);
    s.paste(&open, 64 + 1, 5);
    let rock = Sheet::art(&[
        "....kkkkkkk.....",
        "...kLLLLLeek....",
        "..kLLLLeeeeEk...",
        ".kLLLeeeeeeEEk..",
        ".kLeeeeeeeEEEk..",
        "kLeeeeEeeeEEEEk.",
        "kEEEEEEEEEEEEEk.",
        ".kkkkkkkkkkkkk..",
    ]);
    for x in [80, 96] {
        s.paste(&rock, x, 8);
    }
    let hilt = Sheet::art(&[
        "..kkk..", "..krk..", "..kRk..", "kkkRkkk", "kYYYYYk", "kkkwkkk", "..kwk..", "..kLk..",
        "..kwk..",
    ]);
    s.paste(&hilt, 80 + 4, 0);
    s.set(96 + 7, 9, 'k');
    s.set(96 + 8, 9, 'k');
    let anvil = Sheet::art(&[
        "kkkkkkkkkkkk",
        "kLLLLLLLeeEk",
        ".kkLeeeeEkk.",
        "...keeEk....",
        "...keeEk....",
        "..kkeeEEkk..",
        ".kttttttTTk.",
        ".kTTTTTTTTk.",
        ".kkkkkkkkkk.",
    ]);
    s.paste(&anvil, 112 + 2, 6);
    s
}

/// Onda do Tremor em volta de quem o usa, em três quadros de 128×128.
pub fn quake() -> Sheet {
    let mut s = Sheet::new(384, 128);
    for (frame, r) in [(0, 26.0), (1, 42.0), (2, 56.0)] {
        for y in 0..128 {
            for x in 0..128 {
                let (dx, dy) = (x as f32 - 63.5, y as f32 - 63.5);
                let d = dx.hypot(dy) + (noise(x / 4, y / 4) % 5) as f32 - 2.0;
                let c = if (d - r).abs() < 2.0 {
                    'w'
                } else if (d - r + 4.0).abs() < 2.5 {
                    'Y'
                } else if (d - r + 9.0).abs() < 2.5 && noise(x, y).is_multiple_of(2) {
                    't'
                } else {
                    continue;
                };
                s.set(frame * 128 + x, y, c);
            }
        }
    }
    s
}

/// Rastro de estocada, em três quadros de 48×48 virados para a direita.
pub fn thrust() -> Sheet {
    let mut s = Sheet::new(144, 48);
    for (frame, from, to, width) in [(0, 8, 30, 2), (1, 12, 46, 3), (2, 30, 47, 1)] {
        for x in from..=to {
            let along = (x - from) as f32 / (to - from) as f32;
            let half = (width as f32 * (1.0 - along) + 0.6) as i32;
            for d in -half..=half {
                let c = if d.abs() == half && half > 0 {
                    'l'
                } else {
                    'w'
                };
                s.set(frame * 48 + x, 23 + d, c);
            }
        }
    }
    s
}
