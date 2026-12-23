//! Desenhos iniciais, feitos com letras: cada letra é uma cor da paleta.

use crate::{creatures, font, world};

type Rgba = [u8; 4];

const PALETTE: &[(char, u32)] = &[
    ('k', 0x1a1423), // contorno
    ('K', 0x2e2540), // cabelo
    ('h', 0x55447a), // brilho do cabelo
    ('s', 0xf2c69b), // pele
    ('S', 0xd19a76),
    ('w', 0xf7f3e3), // branco
    ('r', 0xd8434f), // vermelho
    ('R', 0x942c45),
    ('b', 0x3f6ea5), // azul
    ('B', 0x28446f),
    ('l', 0x8fd0e8),
    ('g', 0x4fae6a), // verde do slime
    ('G', 0x2c7a5c),
    ('y', 0xa9e08a),
    ('1', 0x5d8a48), // grama
    ('2', 0x4f7a43),
    ('3', 0x74a052),
    ('e', 0x8b8fa3), // pedra
    ('E', 0x5e6078),
    ('L', 0xb9bfcc),
    ('D', 0x3f3f56),
    ('t', 0x8a5a3c), // madeira e couro
    ('T', 0x5a3a33),
    ('o', 0xf09a3e), // laranja
    ('Y', 0xf9de6b), // amarelo
    ('z', 0x2f4a35), // sombra na grama
    ('m', 0xa9794f), // terra e madeira clara
    ('n', 0xcfa574),
    ('q', 0x2b5d3a), // folhas
    ('Q', 0x3f7d45),
    ('u', 0x7d58b0), // manto do duelista
    ('U', 0x4f3a80),
];

fn color(c: char) -> Rgba {
    if c == '.' {
        return [0; 4];
    }
    let (_, rgb) = PALETTE
        .iter()
        .find(|(k, _)| *k == c)
        .unwrap_or_else(|| panic!("cor '{c}'"));
    let [_, r, g, b] = rgb.to_be_bytes();
    [r, g, b, 255]
}

#[derive(Clone)]
pub struct Sheet {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<Rgba>,
}

impl Sheet {
    pub fn new(w: usize, h: usize) -> Self {
        Sheet {
            w,
            h,
            pixels: vec![[0; 4]; w * h],
        }
    }

    pub fn art(rows: &[&str]) -> Self {
        let w = rows[0].len();
        let mut sheet = Sheet::new(w, rows.len());
        for (y, row) in rows.iter().enumerate() {
            assert_eq!(row.len(), w, "linha {y} fora da medida: {row}");
            for (x, c) in row.chars().enumerate() {
                sheet.pixels[y * w + x] = color(c);
            }
        }
        sheet
    }

    pub fn set(&mut self, x: i32, y: i32, c: char) {
        self.put(x, y, color(c));
    }

    fn put(&mut self, x: i32, y: i32, p: Rgba) {
        if p[3] > 0 && x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.pixels[y as usize * self.w + x as usize] = p;
        }
    }

    fn get(&self, x: usize, y: usize) -> Rgba {
        self.pixels[y * self.w + x]
    }

    pub fn paste(&mut self, other: &Sheet, x: i32, y: i32) {
        for oy in 0..other.h {
            for ox in 0..other.w {
                self.put(x + ox as i32, y + oy as i32, other.get(ox, oy));
            }
        }
    }

    fn mirrored(&self) -> Sheet {
        let mut out = Sheet::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.put((self.w - 1 - x) as i32, y as i32, self.get(x, y));
            }
        }
        out
    }

    /// Troca cores da paleta por outras.
    pub fn recolored(&self, swaps: &[(char, char)]) -> Sheet {
        let swap = |p: &Rgba| {
            swaps
                .iter()
                .find(|(from, _)| color(*from) == *p)
                .map_or(*p, |(_, to)| color(*to))
        };
        Sheet {
            w: self.w,
            h: self.h,
            pixels: self.pixels.iter().map(swap).collect(),
        }
    }

    /// Achata ou estica, mantendo os pés no chão e o corpo no meio.
    pub fn stretched(&self, sx: f32, sy: f32) -> Sheet {
        let mut out = Sheet::new(self.w, self.h);
        let (cx, floor) = (self.w as f32 / 2.0, self.h as f32);
        for y in 0..self.h {
            for x in 0..self.w {
                let from_x = cx + (x as f32 + 0.5 - cx) / sx;
                let from_y = floor - (floor - y as f32 - 0.5) / sy;
                if from_x >= 0.0 && from_y >= 0.0 && from_x < self.w as f32 {
                    out.put(
                        x as i32,
                        y as i32,
                        self.get(from_x as usize, from_y as usize),
                    );
                }
            }
        }
        out
    }

    pub fn png(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.w as u32, self.h as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut w| w.write_image_data(self.pixels.as_flattened()))
            .expect("gravar em memória não falha");
        bytes
    }
}

/// Todas as folhas, com o nome do arquivo sem extensão.
pub fn all() -> Vec<(&'static str, Sheet)> {
    vec![
        ("player", player()),
        ("slime", slime()),
        ("swords", swords()),
        ("tiles", tiles()),
        ("fx", fx()),
        ("slash", slash()),
        ("digits", digits()),
        ("wolf", creatures::wolf()),
        ("skeleton", creatures::skeleton()),
        ("duelist", creatures::duelist()),
        ("bragar", creatures::bragar()),
        ("people", creatures::people()),
        ("terrain", world::terrain()),
        ("trees", world::trees()),
        ("props", world::props()),
        ("quake", world::quake()),
        ("thrust", world::thrust()),
        ("font", font::font()),
    ]
}

pub const FRONT: [&str; 12] = [
    "................",
    ".....kkkkkk.....",
    "....kKKhhKKk....",
    "...kKhhKKKKKk...",
    "...kKKKKKKKKk...",
    "...kKsKssKsKk...",
    "...kSskssksSk...",
    "....kssssssk....",
    ".....krrrrk.....",
    "....kbrrrrbk....",
    "...kbbbrRbbbk...",
    "...ksbbBBbbsk...",
];
pub const FRONT_LEGS: [[&str; 4]; 2] = [
    [
        "....kBBBBBBk....",
        "....kBBkkBBk....",
        "....kTTkkTTk....",
        "....kkk..kkk....",
    ],
    [
        "....kBBBBBBk....",
        "....kBBkkBBk....",
        "....kkkkkTTk....",
        "........kkkk....",
    ],
];
const SIDE: [&str; 12] = [
    "................",
    ".....kkkkkk.....",
    "....kKKhhKKk....",
    "...kKKhhKKKKk...",
    "...kKKKKKKKKk...",
    "...kKKKKssKsk...",
    "...kKKKSskssk...",
    "....kKKssssk....",
    "..rrrrrrrrk.....",
    ".rRrkbbrrbk.....",
    "....kbbbbbbk....",
    "....kbbsSbbk....",
];
const SIDE_LEGS: [[&str; 4]; 2] = [
    [
        "....kBBBBBBk....",
        ".....kBBBBk.....",
        ".....kTTTTk.....",
        ".....kkkkkk.....",
    ],
    [
        "....kBBBBBBk....",
        "...kBBkkkBBk....",
        "...kTTk..kTTk...",
        "...kkk...kkkk...",
    ],
];
const BACK: [&str; 12] = [
    "................",
    ".....kkkkkk.....",
    "....kKKKKKKk....",
    "...kKKhhhKKKk...",
    "...kKhhKKKKKk...",
    "...kKKKKKKKKk...",
    "...kKKKKKKKKk...",
    "....kKKKKKKk....",
    ".....krrrrk.....",
    "....kbrRRrbk....",
    "...kbbbrRbbbk...",
    "...ksbbrrbbsk...",
];
const ROLL: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    ".....kkkkkk.....",
    "....kKKhbbbk....",
    "...kKhKKkbbBk...",
    "...kKKsskrbBk...",
    "...kKssrrrBBk...",
    "...kbbrrkBBTk...",
    "...kbbbkBBTTk...",
    "....kBBBBTTk....",
    ".....kkkkkk.....",
    "................",
    "................",
];

/// As três classes, uma embaixo da outra: Ronin, Cavaleiro e Berserker.
fn player() -> Sheet {
    let ronin = swordsman();
    // Aço e plumas; depois, cabelo de fogo e couro.
    let knight = ronin.recolored(&[
        ('K', 'E'),
        ('h', 'L'),
        ('b', 'e'),
        ('B', 'D'),
        ('r', 'b'),
        ('R', 'B'),
    ]);
    let berserker = ronin.recolored(&[
        ('K', 'R'),
        ('h', 'o'),
        ('b', 't'),
        ('B', 'T'),
        ('r', 'Y'),
        ('R', 'o'),
    ]);
    let mut sheet = Sheet::new(ronin.w, ronin.h * 3);
    for (i, class) in [&ronin, &knight, &berserker].into_iter().enumerate() {
        sheet.paste(class, 0, (i * ronin.h) as i32);
    }
    sheet
}

/// Linhas: frente, lado direito e costas. Colunas: parado, 4 de caminhada, preparo, golpe,
/// defesa, esquiva e dano.
fn swordsman() -> Sheet {
    let mut sheet = Sheet::new(16 * 10, 16 * 3);
    let views = [
        (FRONT, FRONT_LEGS, false),
        (SIDE, SIDE_LEGS, true),
        (BACK, FRONT_LEGS, false),
    ];
    for (row, (body, legs, side)) in views.iter().enumerate() {
        let body = Sheet::art(body);
        let stand = Sheet::art(&legs[0]);
        let step = Sheet::art(&legs[1]);
        let other = if *side { step.clone() } else { step.mirrored() };
        // Pernas, deslocamento do corpo.
        let frames: [(&Sheet, i32, i32); 8] = [
            (&stand, 0, 0),
            (&step, 0, 0),
            (&stand, 0, -1),
            (&other, 0, 0),
            (&stand, 0, -1),
            (&step, if *side { -1 } else { 0 }, 1),
            (&step, i32::from(*side), if row == 2 { -1 } else { 1 }),
            (&stand, 0, 1),
        ];
        let y = row as i32 * 16;
        for (col, (legs, dx, dy)) in frames.into_iter().enumerate() {
            let x = col as i32 * 16;
            sheet.paste(legs, x, y + 12);
            // Quando o corpo sobe, a cintura continua ligada às pernas.
            for px in 0..16 {
                sheet.put(x + px + dx, y + 11, body.get(px as usize, 11));
            }
            sheet.paste(&body, x + dx, y + dy);
        }
        sheet.paste(&Sheet::art(&ROLL), 16 * 8, y);
        sheet.paste(&stand, 16 * 9, y + 12);
        sheet.paste(&body, 16 * 9 - i32::from(*side), y + 1);
        // Olhos fechados de dor.
        let eyes: &[(i32, i32)] = match row {
            0 => &[(5, 7), (6, 7), (9, 7), (10, 7)],
            1 => &[(9, 7), (10, 7)],
            _ => &[],
        };
        for &(ex, ey) in eyes {
            sheet.set(16 * 9 + ex, y + ey, 'k');
        }
    }
    sheet
}

/// Parado, respirando, preparando e saltando.
fn slime() -> Sheet {
    let base = Sheet::art(&[
        "................",
        "................",
        "................",
        "................",
        "................",
        ".....kkkkkk.....",
        "...kkgyyygggkk..",
        "..kgyywyggggggk.",
        "..kgywyggggggGk.",
        ".kgyyggkggkggGGk",
        ".kgggggkggkgggGk",
        ".kggggggggggggGk",
        ".kgggggGggggGGGk",
        ".kGgggGGGGGGGGGk",
        "..kkGGGGGGGGGkk.",
        "....kkkkkkkkk...",
    ]);
    let mut sheet = Sheet::new(64, 16);
    let poses = [(1.0, 1.0), (1.0, 0.85), (1.05, 0.62), (0.85, 1.25)];
    for (i, (sx, sy)) in poses.into_iter().enumerate() {
        sheet.paste(&base.stretched(sx, sy), i as i32 * 16, 0);
    }
    sheet
}

/// Uma espada por linha, na ordem dos dados do jogo, apontando para a direita.
fn swords() -> Sheet {
    let katana = |cloth: &str, blade: &str| {
        Sheet::art(&[
            "....kkkkkkkkkkk.",
            &format!("k{cloth}Y{}k", "w".repeat(10)),
            &format!("k{cloth}Y{}k.", blade.repeat(9)),
            "....kkkkkkkkkk..",
        ])
    };
    let broad = |grip: &str, face: &str, edge: &str| {
        Sheet::art(&[
            "...kkkkkkkkkkk..",
            &format!("..kYk{}k.", "w".repeat(9)),
            &format!("k{grip}Yk{}k", face.repeat(11)),
            &format!("k{grip}Yk{}k", edge.repeat(11)),
            &format!("..kYk{}k.", edge.repeat(9)),
            "...kkkkkkkkkkk..",
        ])
    };
    let rapier = |guard: char, grip: &str| {
        let g = guard;
        Sheet::art(&[
            "..kkk...........",
            &format!(".k{g}{g}{g}kkkkkkkkkk."),
            &format!("k{grip}{g}{g}{}k", "w".repeat(11)),
            &format!(".k{g}{g}{g}kkkkkkkkkk."),
            "..kkk...........",
        ])
    };
    let all = [
        katana("rRr", "L"),
        broad("t", "L", "e"),
        rapier('Y', "R"),
        katana("bBb", "l"),
        rapier('r', "G"),
        broad("R", "o", "R"),
    ];
    let mut sheet = Sheet::new(16, 16 * all.len());
    for (i, sword) in all.iter().enumerate() {
        sheet.paste(sword, 0, i as i32 * 16 + (16 - sword.h as i32) / 2);
    }
    sheet
}

/// Número fixo por posição, para o chão variar sem parecer repetido.
pub fn noise(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^ (n >> 16)
}

/// Três gramas, uma flor, topo de muro e frente de muro.
fn tiles() -> Sheet {
    let mut sheet = Sheet::new(16 * 6, 16);
    for tile in 0..4 {
        for y in 0..16 {
            for x in 0..16 {
                let c = match noise(x + tile * 16, y) % 23 {
                    0 => '2',
                    1 => '3',
                    _ => '1',
                };
                sheet.set(tile * 16 + x, y, c);
            }
        }
    }
    let tuft = Sheet::art(&["3..3.", ".3.32", ".332.", "..2.."]);
    sheet.paste(&tuft, 16 + 3, 4);
    sheet.paste(&tuft.mirrored(), 16 + 9, 10);
    sheet.paste(&tuft, 32 + 8, 3);
    let flower = Sheet::art(&[".w.", "wYw", ".w.", ".2."]);
    sheet.paste(&flower, 48 + 4, 3);
    sheet.paste(&flower, 48 + 10, 9);

    for (tile, light, base, dark) in [(4, 'L', 'e', 'E'), (5, 'e', 'E', 'D')] {
        for y in 0..16 {
            for x in 0..16 {
                // Tijolos de 8×4 com fileiras alternadas.
                let (row, shift) = (y / 4, (y / 4 % 2) * 4);
                let (bx, by) = ((x + shift) % 8, y % 4);
                let c = if bx == 7 || by == 3 {
                    dark
                } else if by == 0 {
                    light
                } else if noise((x + shift) / 8 + tile * 9, row).is_multiple_of(5) && by == 2 {
                    dark
                } else {
                    base
                };
                sheet.set(tile * 16 + x, y, c);
            }
        }
    }
    sheet
}

/// Aviso, duas faíscas, duas poeiras, brilho e sombra.
fn fx() -> Sheet {
    let mut sheet = Sheet::new(16 * 7, 16);
    let alert = Sheet::art(&[
        "kkkkk", "kYYok", "kYYok", "kYYok", "kYYok", "kYok.", "kkkkk", "kYYok", "kYYok", "kkkkk",
    ]);
    sheet.paste(&alert, 5, 3);
    for (frame, inner, outer) in [(1, 0, 4), (2, 4, 7)] {
        for d in inner..=outer {
            let c = if d == outer {
                'o'
            } else if d > 2 {
                'Y'
            } else {
                'w'
            };
            for (sx, sy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                sheet.set(frame * 16 + 8 + sx * d, 8 + sy * d, c);
            }
            if d < outer {
                for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
                    sheet.set(frame * 16 + 8 + sx * d * 3 / 4, 8 + sy * d * 3 / 4, c);
                }
            }
        }
    }
    for (frame, r) in [(3, 3), (4, 2)] {
        let spread = if frame == 3 { 3 } else { 5 };
        for (cx, cy) in [(8 - spread, 10), (8 + spread, 10), (8, 8)] {
            for y in -r..=r {
                for x in -r..=r {
                    if x * x + y * y < r * r {
                        sheet.set(frame * 16 + cx + x, cy + y, if y < 0 { 'w' } else { 'L' });
                    }
                }
            }
        }
    }
    let glint = Sheet::art(&[
        "...w...", "...w...", "..wYw..", "wwYwYww", "..wYw..", "...w...", "...w...",
    ]);
    sheet.paste(&glint, 80 + 4, 4);
    for y in -2..=2_i32 {
        for x in -6..=6_i32 {
            if x * x + 7 * y * y <= 36 {
                sheet.set(96 + 8 + x, 8 + y, 'z');
            }
        }
    }
    sheet
}

/// Rastro do corte em arco, em quatro quadros de 48×48 virados para a direita.
fn slash() -> Sheet {
    let mut sheet = Sheet::new(48 * 4, 48);
    // Começo e fim do rastro em graus, e largura no meio.
    let frames = [
        (-62.0, -5.0, 6.0),
        (-55.0, 58.0, 9.0),
        (-20.0, 64.0, 6.0),
        (20.0, 66.0, 2.5),
    ];
    for (frame, (from, to, width)) in frames.into_iter().enumerate() {
        for y in 0..48 {
            for x in 0..48 {
                let (dx, dy) = (x as f32 - 23.5, y as f32 - 23.5);
                let angle = dy.atan2(dx).to_degrees();
                if angle < from || angle > to {
                    continue;
                }
                // Fino na cauda e mais cheio perto da ponta da espada.
                let along: f32 = (angle - from) / (to - from);
                let thick = width * (along * std::f32::consts::PI * 0.85).sin().max(0.12);
                let depth = 23.0 - dx.hypot(dy);
                let c = if !(0.0..=thick).contains(&depth) {
                    continue;
                } else if depth < 1.0 || frame == 3 {
                    'l'
                } else if depth < thick * 0.75 {
                    'w'
                } else {
                    'l'
                };
                sheet.set((frame * 48) as i32 + x, y, c);
            }
        }
    }
    sheet
}

/// Algarismos de 5×7 com contorno, no canto de cada quadro.
fn digits() -> Sheet {
    const SHAPES: [[&str; 5]; 10] = [
        ["www", "w.w", "w.w", "w.w", "www"],
        [".w.", "ww.", ".w.", ".w.", "www"],
        ["www", "..w", "www", "w..", "www"],
        ["www", "..w", ".ww", "..w", "www"],
        ["w.w", "w.w", "www", "..w", "..w"],
        ["www", "w..", "www", "..w", "www"],
        ["www", "w..", "www", "w.w", "www"],
        ["www", "..w", "..w", ".w.", ".w."],
        ["www", "w.w", "www", "w.w", "www"],
        ["www", "w.w", "www", "..w", "www"],
    ];
    let mut sheet = Sheet::new(160, 16);
    for (i, rows) in SHAPES.iter().enumerate() {
        let shape = Sheet::art(rows);
        let x = i as i32 * 16;
        for py in 0..5 {
            for px in 0..3 {
                if shape.get(px, py)[3] > 0 {
                    for (ox, oy) in (0..9).map(|n| (n % 3, n / 3)) {
                        sheet.set(x + px as i32 + ox, py as i32 + oy, 'k');
                    }
                }
            }
        }
        sheet.paste(&shape, x + 1, 1);
    }
    sheet
}
