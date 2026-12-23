//! O mundo: texturas do chão, água, muros, casas, árvores, plantas e objetos.

use std::f32::consts::{PI, TAU};

use crate::ink::{INK, Part, Point, Ramp, Sheet, chance, hex, mix, noise, paint::*, smooth};

/// Lado de uma textura do chão. O jogo a repete sem emenda.
pub const WEAVE: i32 = 128;

/// Grama, terra batida, lajes de pedra e tábuas da ponte, lado a lado.
pub fn ground() -> Sheet {
    let mut sheet = Sheet::new(WEAVE as usize * 4, WEAVE as usize);
    for (i, texture) in [grass(), earth(), slabs(), planks()].iter().enumerate() {
        sheet.paste(texture, i as i32 * WEAVE, 0);
    }
    sheet
}

/// Chão do Jardim Carmesim: musgo pálido e terra cor de vinho, lado a lado.
pub fn garden() -> Sheet {
    let mut sheet = Sheet::new(WEAVE as usize * 2, WEAVE as usize);
    sheet.paste(&pale_moss(), 0, 0);
    sheet.paste(&wine_earth(), WEAVE, 0);
    sheet
}

fn pale_moss() -> Sheet {
    let mut sheet = weave(|x, y| {
        let n = smooth(x as f32 / 16.0, y as f32 / 16.0, 8, 41) * 0.65
            + smooth(x as f32 / 5.0, y as f32 / 5.33, 24, 42) * 0.35;
        match n {
            n if n < 0.36 => 0x9d92ad,
            n if n > 0.66 => 0xbdb3c4,
            _ => 0xaea3b9,
        }
    });
    for i in 0..130 {
        let x = (chance(i, 43) * WEAVE as f32) as i32;
        let y = (chance(i, 44) * WEAVE as f32) as i32;
        let tall = 2 + (noise(i, 45) % 3) as i32;
        // Uma em cada nove folhas é vermelha.
        let (light, dark) = match noise(i, 46) % 9 {
            0 => (0xc8485c, 0x84304e),
            1..=3 => (0xe2dae2, 0x8c809f),
            _ => (0xccc2d0, 0x9488a6),
        };
        for k in 0..tall {
            let c = if k > tall / 2 { light } else { dark };
            wrap(&mut sheet, x - k / 2, y - k, c);
            wrap(&mut sheet, x + 2 + k / 2, y - k, c);
        }
        wrap(&mut sheet, x + 1, y, dark);
        wrap(&mut sheet, x + 1, y - tall, light);
    }
    sheet
}

fn wine_earth() -> Sheet {
    let mut sheet = earth();
    for p in &mut sheet.pixels {
        // A mesma terra batida, com a luz levada para o vinho.
        let bright = (f32::from(p[0]) + f32::from(p[1]) + f32::from(p[2])) / 765.0;
        *p = mix(hex(0x4a2440), hex(0xa87884), (bright - 0.38) / 0.45);
    }
    sheet
}

pub fn weave(f: impl Fn(i32, i32) -> u32) -> Sheet {
    let mut sheet = Sheet::new(WEAVE as usize, WEAVE as usize);
    for y in 0..WEAVE {
        for x in 0..WEAVE {
            sheet.dot(x, y, f(x, y));
        }
    }
    sheet
}

/// Pinta um ponto que dá a volta na borda da textura.
pub fn wrap(sheet: &mut Sheet, x: i32, y: i32, rgb: u32) {
    sheet.dot(x.rem_euclid(WEAVE), y.rem_euclid(WEAVE), rgb);
}

fn grass() -> Sheet {
    let mut sheet = weave(|x, y| {
        let n = smooth(x as f32 / 16.0, y as f32 / 16.0, 8, 1) * 0.65
            + smooth(x as f32 / 5.0, y as f32 / 5.33, 24, 2) * 0.35;
        match n {
            n if n < 0.36 => 0x559a55,
            n if n > 0.66 => 0x70b45b,
            _ => 0x62a858,
        }
    });
    // Folhinhas em "v", com a ponta clara e a base escura.
    for i in 0..150 {
        let x = (chance(i, 1) * WEAVE as f32) as i32;
        let y = (chance(i, 2) * WEAVE as f32) as i32;
        let tall = 2 + (noise(i, 3) % 3) as i32;
        let (light, dark) = if noise(i, 4).is_multiple_of(3) {
            (0xa4d86c, 0x458c50)
        } else {
            (0x86c763, 0x4c9152)
        };
        for k in 0..tall {
            let c = if k > tall / 2 { light } else { dark };
            wrap(&mut sheet, x - k / 2, y - k, c);
            wrap(&mut sheet, x + 2 + k / 2, y - k, c);
        }
        wrap(&mut sheet, x + 1, y, dark);
        wrap(&mut sheet, x + 1, y - tall, light);
    }
    sheet
}

pub fn earth() -> Sheet {
    let mut sheet = weave(|x, y| {
        let n = smooth(x as f32 / 12.8, y as f32 / 9.14, 10, 5) * 0.6
            + smooth(x as f32 / 4.0, y as f32 / 4.0, 32, 6) * 0.4;
        match n {
            n if n < 0.34 => 0xc08d62,
            n if n > 0.68 => 0xe0b584,
            _ => 0xd2a273,
        }
    });
    for i in 0..46 {
        // Pedrinhas com luz e sombra.
        let x = (chance(i, 11) * WEAVE as f32) as i32;
        let y = (chance(i, 12) * WEAVE as f32) as i32;
        let w = 2 + (noise(i, 13) % 3) as i32;
        let colors = if noise(i, 14).is_multiple_of(3) {
            [0xc9c3c0, 0x9d93a0]
        } else {
            [0xecca9c, 0xb27f5c]
        };
        for k in 0..w {
            wrap(&mut sheet, x + k, y, colors[0]);
            wrap(
                &mut sheet,
                x + k,
                y + 1,
                if k == w - 1 { 0x9a6a50 } else { colors[1] },
            );
            wrap(&mut sheet, x + k, y + 2, 0x9a6a50);
        }
    }
    sheet
}

/// Pedra mais próxima e a segunda mais próxima, em uma grade torta que se repete.
pub fn cells(x: f32, y: f32, across: i32, seed: i32, drift: f32) -> (f32, f32, i32, Point) {
    let size = WEAVE as f32 / across as f32;
    let (cx, cy) = ((x / size).floor() as i32, (y / size).floor() as i32);
    let mut best = (f32::MAX, f32::MAX, 0, (0.0, 0.0));
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (gx, gy) = (cx + dx, cy + dy);
            let (wx, wy) = (gx.rem_euclid(across), gy.rem_euclid(across));
            let id = wy * across + wx + seed * 1000;
            let turn = drift + chance(id, 7) * TAU;
            let px = (gx as f32 + 0.5 + (chance(id, 1) - 0.5) * 0.6 + turn.cos() * 0.16) * size;
            let py = (gy as f32 + 0.5 + (chance(id, 2) - 0.5) * 0.6 + turn.sin() * 0.16) * size;
            let d = (px - x).hypot(py - y);
            if d < best.0 {
                best = (d, best.0, id, (x - px, y - py));
            } else if d < best.1 {
                best.1 = d;
            }
        }
    }
    best
}

fn slabs() -> Sheet {
    weave(|x, y| {
        let (d, next, id, (dx, dy)) = cells(x as f32 + 0.5, y as f32 + 0.5, 6, 1, 0.0);
        let gap = next - d;
        let moss = smooth(x as f32 / 16.0, y as f32 / 16.0, 8, 9);
        if gap < 1.6 {
            return if moss > 0.56 { 0x4f7a58 } else { 0x55557a };
        }
        if gap < 3.4 && dx + dy > 0.0 {
            return if moss > 0.62 { 0x679463 } else { 0x74759a };
        }
        if gap < 3.4 && dx + dy < -2.0 {
            return 0xc3c7d6;
        }
        if moss > 0.74 && gap < 6.0 {
            return 0x7da56a;
        }
        if noise(x, y).is_multiple_of(61) {
            return 0x8285a5;
        }
        [0x9a9eb8, 0xa4a8bf, 0x9094b1, 0xadb0c2][id as usize % 4]
    })
}

fn planks() -> Sheet {
    weave(|x, y| {
        let (row, py) = (y / 16, y % 16);
        // Emenda das tábuas em lugares diferentes de cada fileira.
        let seam = (x + row * 40) % 64;
        let grain = smooth(x as f32 / 8.0, y as f32 / 2.0, 16, 21 + row);
        match (py, seam) {
            (15, _) => 0x3a1a2c,
            (14, _) => 0x6c3a38,
            (_, 0) => 0x5a2c33,
            (0 | 1, _) => 0xd99b66,
            (4 | 10, 3 | 60) => 0x4a2230,
            _ if grain > 0.7 => 0xa7654a,
            _ if grain < 0.25 => 0xc98656,
            _ => 0xb97650,
        }
    })
}

/// Oito quadros de água de 128×128 que se repetem no espaço e no tempo.
pub fn water() -> Sheet {
    liquid([0xdffcff, 0x7fdcf2, 0x4fb0e2, 0x2c74c0, 0x3a92d2, 0x3383ca])
}

/// Os lagos do Jardim Carmesim: a mesma água, em sangue.
pub fn blood() -> Sheet {
    liquid([0xc8404e, 0xa82a42, 0x9c223c, 0x641030, 0x861c38, 0x761634])
}

/// Espuma, brilho, reflexo, fundo, raso e a cor do meio.
pub fn liquid([foam, shine, gleam, deep_c, shallow, plain]: [u32; 6]) -> Sheet {
    let frames: Vec<Sheet> = (0..8)
        .map(|i| {
            let time = i as f32 * TAU / 8.0;
            weave(|x, y| {
                // Reflexos mais largos que altos.
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let (d, next, _, _) = cells(fx, fy, 5, 3, time);
                let (d2, next2, _, _) = cells(fx + 40.0, fy + 13.0, 7, 4, -time);
                let deep = smooth(fx / 32.0, fy / 32.0, 4, 31);
                let (gap, gap2) = (next - d, next2 - d2);
                if gap < 1.1 && gap2 < 5.5 {
                    foam
                } else if gap < 1.5 {
                    shine
                } else if gap2 < 1.0 {
                    gleam
                } else if deep > 0.6 {
                    deep_c
                } else if deep < 0.35 {
                    shallow
                } else {
                    plain
                }
            })
        })
        .collect();
    Sheet::grid(&frames, 4)
}

/// Muros de 32×64: três frentes, frente com estandarte, dois topos e o portão selado.
pub fn walls() -> Sheet {
    const TOP: i32 = 12;
    const FACE: i32 = 44;
    let top = |sheet: &mut Sheet, seed: i32, until: i32| {
        for y in TOP..until {
            for x in 0..32 {
                let row = (y - TOP) / 16;
                let bx = (x + row * 9 + seed * 5) % 32;
                let by = (y - TOP) % 16;
                let mossy = smooth(x as f32 / 8.0, y as f32 / 8.0, 64, 40 + seed) > 0.68;
                let c = if bx % 16 == 15 || by == 15 {
                    0x7c7f9e
                } else if bx % 16 == 0 || by == 0 {
                    0xd9dde4
                } else if mossy {
                    0x92b47c
                } else if noise(x + seed * 40, y).is_multiple_of(17) {
                    0xa9adc2
                } else {
                    0xbcc0cf
                };
                sheet.dot(x, y, c);
            }
        }
    };
    let front = |seed: i32| {
        let mut sheet = Sheet::new(32, 64);
        top(&mut sheet, seed, FACE);
        for y in FACE..64 {
            for x in 0..32 {
                let row = (y - FACE) / 10;
                let bx = (x + row * 7 + seed * 11) % 32;
                let split = 13 + (noise(row, seed) % 7) as i32;
                let by = (y - FACE) % 10;
                let left = bx == 0 || bx == split;
                let right = bx == 31 || bx == split - 1;
                let moss = y > 56 && smooth(x as f32 / 5.0, y as f32 / 5.0, 64, 50 + seed) > 0.52;
                let c = if y == FACE {
                    0x34325a
                } else if by == 9 || right {
                    0x3a3860
                } else if moss {
                    0x4d7f5c
                } else if by == 0 || left {
                    0x8f93b2
                } else if noise(x + seed * 40, y).is_multiple_of(13) {
                    0x595a80
                } else {
                    0x6c6e92
                };
                sheet.dot(x, y, c);
            }
        }
        sheet
    };
    let mut frames = vec![front(0), front(1), front(2)];
    // Estandarte vermelho com uma lua.
    let mut banner = front(0);
    let mut p = Part::new(32, 64);
    p.poly_by(
        &[
            (8.0, 40.0),
            (24.0, 40.0),
            (24.0, 60.0),
            (16.0, 63.5),
            (8.0, 60.0),
        ],
        RED,
        |u, _| {
            if u < 0.2 {
                3
            } else if u > 0.8 {
                1
            } else {
                2
            }
        },
    );
    p.inside();
    p.disc((16.0, 50.0), (4.6, 4.6), GOLD, 2);
    p.disc((17.8, 48.8), (3.6, 3.6), RED, 2);
    banner.lay(&p);
    let mut p = Part::new(32, 64);
    p.limb((6.0, 40.0), 1.4, (26.0, 40.0), 1.4, WOOD);
    banner.lay(&p);
    frames.push(banner);
    for seed in [3, 4] {
        let mut sheet = Sheet::new(32, 64);
        top(&mut sheet, seed, FACE);
        frames.push(sheet);
    }
    // Portão: estacas vermelhas com um selo de papel.
    let mut gate = Sheet::new(32, 64);
    for i in 0..4 {
        let x = 4.0 + i as f32 * 8.0;
        let mut p = Part::new(32, 64);
        p.poly_by(
            &[
                (x - 3.5, 63.5),
                (x - 3.5, 20.0),
                (x, 12.0),
                (x + 3.5, 20.0),
                (x + 3.5, 63.5),
            ],
            FLAME,
            |u, _| {
                if u < 0.35 {
                    3
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        gate.lay(&p);
    }
    for y in [28.0, 50.0] {
        let mut p = Part::new(32, 64);
        p.poly_by(
            &[(0.0, y), (32.0, y), (32.0, y + 5.0), (0.0, y + 5.0)],
            WOOD,
            |_, v| if v < 0.3 { 3 } else { 2 },
        );
        gate.lay(&p);
    }
    let mut p = Part::new(32, 64);
    p.poly(
        &[(12.0, 30.0), (20.0, 30.0), (20.0, 48.0), (12.0, 48.0)],
        CLOTH,
        3,
    );
    p.inside();
    p.line((16.0, 33.0), (16.0, 45.0), RED, 2);
    p.line((14.0, 35.0), (18.0, 35.0), RED, 2);
    p.line((14.0, 39.0), (18.0, 39.0), RED, 2);
    p.line((13.0, 43.0), (19.0, 43.0), RED, 2);
    gate.lay(&p);
    frames.push(gate);
    Sheet::grid(&frames, frames.len())
}

/// Peças de casa em quadros de 48×128: telhado esquerdo, meio e direito; parede lisa, janela de
/// papel, porta com cortina e treliça.
pub fn house() -> Sheet {
    const W: usize = 48;
    const H: usize = 128;
    const EAVE: f32 = 112.0;
    // Telhas em canaletas verticais, com fileiras arredondadas.
    let tiles = |x: i32, y: i32, dark: bool| {
        let (cx, row) = (x.rem_euclid(8), y.rem_euclid(9));
        let base = match (row, cx) {
            (8, _) | (_, 7) => 0,
            (7, 1..=5) => 1,
            (_, 0 | 1) => 3,
            (0 | 1, 2 | 3) => 4,
            (_, 5 | 6) => 1,
            _ => 2,
        };
        if dark && base > 0 {
            (base - 1).max(1)
        } else {
            base
        }
    };
    let mut frames = Vec::new();
    for piece in 0..3 {
        let mut sheet = Sheet::new(W, H);
        for y in 0..H as i32 {
            for x in 0..W as i32 {
                // `out` é a distância da ponta do beiral, só nas peças laterais.
                let out = match piece {
                    0 => x as f32,
                    1 => 200.0,
                    _ => (W as i32 - 1 - x) as f32,
                };
                if piece == 1 && x >= 32 {
                    continue;
                }
                let fy = y as f32;
                let lift = if out < 26.0 {
                    ((26.0 - out) / 26.0).powi(2) * 13.0
                } else {
                    0.0
                };
                let ridge = 22.0;
                let t = ((fy - ridge) / (EAVE - lift - ridge)).clamp(0.0, 1.0);
                // A lateral desce em curva da cumeeira até a ponta.
                let side = 24.0 * (1.0 - t).powf(0.55);
                if out < side || fy < ridge || fy > EAVE - lift {
                    continue;
                }
                let tone = tiles(
                    if piece == 2 { x + 4 } else { x },
                    y + (lift * 0.8) as i32,
                    piece == 2 && out < 30.0,
                );
                let mut c = TILE.0[tone];
                let below = EAVE - lift - fy;
                if below < 3.0 {
                    c = [INK, TILE.0[1], TILE.0[3]][below as usize];
                } else if below < 8.0 {
                    // Pontas redondas das telhas no beiral.
                    let cx = (x.rem_euclid(8) - 3).abs();
                    c = if cx <= 2 {
                        TILE.0[if below > 5.0 { 4 } else { 2 }]
                    } else {
                        TILE.0[0]
                    };
                }
                if out < side + 3.0 {
                    c = TILE.0[if piece == 0 { 4 } else { 3 }];
                }
                if out < side + 1.0 {
                    c = TILE.0[0];
                }
                sheet.dot(x, y, c);
            }
        }
        // Cumeeira grossa e enfeite dourado na ponta.
        let (from, to) = match piece {
            0 => (24.0, 48.0),
            1 => (-2.0, 34.0),
            _ => (0.0, 24.0),
        };
        let mut p = Part::new(W, H);
        p.poly_by(
            &[(from, 17.0), (to, 17.0), (to, 25.0), (from, 25.0)],
            TILE,
            |_, v| match v {
                v if v < 0.3 => 4,
                v if v < 0.6 => 2,
                _ => 1,
            },
        );
        sheet.lay(&p);
        if piece != 1 {
            let x = if piece == 0 { 23.0 } else { 25.0 };
            let s = if piece == 0 { -1.0 } else { 1.0 };
            let mut p = Part::new(W, H);
            p.poly(
                &[
                    (x - s * 5.0, 26.0),
                    (x + s * 3.0, 26.0),
                    (x + s * 5.0, 17.0),
                    (x + s * 8.0, 8.0),
                    (x + s * 1.0, 13.0),
                    (x - s * 4.0, 15.0),
                ],
                GOLD,
                2,
            );
            p.inside();
            p.line((x + s * 7.0, 9.0), (x + s * 1.0, 15.0), GOLD, 4);
            sheet.lay(&p);
        }
        if piece == 1 {
            // A peça do meio se repete, então não ganha contorno nas laterais.
            for x in 0..32 {
                sheet.dot(x, 16, INK);
            }
        } else {
            sheet = sheet.outlined(INK);
        }
        frames.push(sheet);
    }
    let base = || {
        let mut sheet = Sheet::new(W, H);
        // Reboco claro entre vigas escuras, com base de pedra.
        sheet.rect(0, 88, 32, 40, 0xf5ead8);
        for y in 88..128 {
            for x in 0..32 {
                if smooth(x as f32 / 6.0, y as f32 / 6.0, 64, 61) > 0.72 {
                    sheet.dot(x, y, 0xe6d5c2);
                }
            }
        }
        sheet.rect(0, 88, 32, 14, 0xb79aa6);
        for x in [0, 30] {
            sheet.rect(x, 88, 2, 40, 0x59303a);
        }
        sheet.rect(0, 119, 32, 2, 0x7c4a40);
        sheet.rect(0, 121, 32, 6, 0x7b7d9c);
        sheet.rect(0, 121, 32, 1, 0xa9aebf);
        for x in [7, 18, 27] {
            sheet.rect(x, 122, 1, 5, 0x4d4d70);
        }
        sheet.rect(0, 127, 32, 1, INK);
        sheet
    };
    frames.push(base());
    let mut window = base();
    window.rect(4, 101, 24, 17, 0x3a1c2c);
    for y in 0..13 {
        for x in 0..20 {
            let c = if x % 5 == 4 || y % 5 == 4 {
                0x9a5a3c
            } else if y < 4 {
                0xffd98a
            } else {
                0xfff0bd
            };
            window.dot(6 + x, 103 + y, c);
        }
    }
    window.rect(3, 118, 26, 2, 0xa66d4c);
    frames.push(window);
    let mut door = base();
    door.rect(3, 97, 26, 31, 0x2a1529);
    for x in 0..22 {
        for y in 0..29 {
            let c = if x == 10 || x == 11 {
                0x2a1529
            } else if y % 7 == 6 || x % 5 == 0 {
                0x7c4a40
            } else {
                0xe9c98f
            };
            door.dot(5 + x, 98 + y, c);
        }
    }
    // Cortina curta de pano com um círculo branco.
    let mut p = Part::new(W, H);
    for (a, b) in [(3.0, 11.0), (12.0, 20.0), (21.0, 29.0)] {
        p.poly_by(
            &[(a, 97.0), (b, 97.0), (b, 111.0), (a, 110.0)],
            BLUE,
            |u, v| {
                if v < 0.15 || u > 0.75 { 1 } else { 2 }
            },
        );
    }
    p.inside();
    p.disc((16.0, 103.5), (3.4, 3.4), CLOTH, 3);
    door.lay(&p);
    // Lanterna vermelha pendurada.
    let mut p = Part::new(W, H);
    p.ball((28.0, 107.0), (4.0, 5.0), FLAME);
    p.inside();
    for y in [104.0, 107.0, 110.0] {
        p.line((24.0, y), (32.0, y), FLAME, 1);
    }
    p.disc((27.5, 107.0), (1.6, 2.6), EMBER, 4);
    door.lay(&p);
    door.rect(26, 101, 4, 1, INK);
    door.rect(26, 112, 4, 1, INK);
    frames.push(door);
    let mut lattice = base();
    lattice.rect(4, 101, 24, 17, 0x3a1c2c);
    for x in 0..6 {
        lattice.rect(5 + x * 4, 102, 2, 15, 0xa66d4c);
        lattice.rect(5 + x * 4, 102, 1, 15, 0xcf9a68);
    }
    lattice.rect(4, 109, 24, 1, 0x7c4a40);
    frames.push(lattice);
    Sheet::grid(&frames, frames.len())
}

pub const TREE_W: usize = 96;
pub const TREE_H: usize = 128;
const ROOT: f32 = 120.0;

/// Um tufo de folhas de borda recortada, com a luz quebrada em folhinhas.
fn clump(out: &mut Sheet, (cx, cy): Point, (rx, ry): Point, leaf: Ramp, seed: i32) {
    let mut p = Part::of(out);
    for y in (cy - ry * 1.25) as i32..=(cy + ry * 1.25) as i32 {
        for x in (cx - rx * 1.25) as i32..=(cx + rx * 1.25) as i32 {
            let (u, v) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let angle = v.atan2(u);
            let edge = 1.0
                + 0.09 * (angle * 7.0 + seed as f32).sin()
                + 0.07 * (angle * 12.0 - seed as f32 * 2.0).sin();
            let d = u.hypot(v) / edge;
            if d > 1.0 {
                continue;
            }
            let bits = smooth(x as f32 / 2.6, y as f32 / 2.2, 512, seed) - 0.5;
            let l = -u * 0.45 - v * 0.72 + (1.0 - d * d).max(0.0).sqrt() * 0.42 + bits * 0.75;
            let tone = match l {
                l if l < -0.18 => 1,
                l if l < 0.52 => 2,
                l if l < 0.92 => 3,
                _ => 4,
            };
            p.px(
                x,
                y,
                Ramp([leaf.0[1], leaf.0[1], leaf.0[2], leaf.0[3], leaf.0[4]]),
                tone,
            );
        }
    }
    out.lay(&p);
}

pub fn trunk(out: &mut Sheet, points: &[Point], from: f32, to: f32, bark: Ramp) {
    let mut p = Part::of(out);
    // Raízes que abrem no chão.
    let (x, y) = points[0];
    for (dx, r) in [(-7.0, 2.0), (7.0, 2.0), (-3.0, 2.6), (3.5, 2.6)] {
        p.limb((x, y - 7.0), from * 0.8, (x + dx, y), r, bark);
    }
    p.trail(points, from, to, bark);
    p.inside();
    for i in 0..26 {
        let t = chance(i, 91);
        let k = (t * (points.len() - 1) as f32) as usize;
        let f = t * (points.len() - 1) as f32 - k as f32;
        let (a, b) = (points[k], points[(k + 1).min(points.len() - 1)]);
        let at = (
            a.0 + (b.0 - a.0) * f + (chance(i, 92) - 0.5) * from * 1.6,
            a.1 + (b.1 - a.1) * f,
        );
        p.line(at, (at.0, at.1 + 2.0), bark, if i % 3 == 0 { 3 } else { 1 });
    }
    out.lay(&p);
}

pub fn broad(leaf: Ramp, bark: Ramp, seed: i32, shape: &[(f32, f32, f32, f32)]) -> Sheet {
    let mut out = Sheet::new(TREE_W, TREE_H);
    let s = if seed % 2 == 0 { 1.0 } else { -1.0 };
    trunk(
        &mut out,
        &[
            (48.0, ROOT),
            (47.0 + s, 104.0),
            (48.0 - s * 2.0, 88.0),
            (48.0, 74.0),
        ],
        5.4,
        4.0,
        bark,
    );
    for (x, y) in [(-17.0, 70.0), (16.0, 68.0)] {
        let mut p = Part::of(&out);
        p.trail(
            &[(48.0, 90.0), (48.0 + x * 0.6, 80.0), (48.0 + x, y)],
            3.2,
            1.6,
            bark,
        );
        out.lay(&p);
    }
    for (i, &(x, y, rx, ry)) in shape.iter().enumerate() {
        clump(
            &mut out,
            (48.0 + x * s, y),
            (rx, ry),
            leaf,
            seed * 17 + i as i32,
        );
    }
    out.outlined(mix_rgb(leaf.0[0], INK, 0.35))
}

fn mix_rgb(a: u32, b: u32, t: f32) -> u32 {
    let [r, g, b, _] = mix(hex(a), hex(b), t);
    u32::from_be_bytes([0, r, g, b])
}

/// As duas copas das árvores de folha: tufos com centro e raios.
pub const ROUND: [(f32, f32, f32, f32); 9] = [
    (0.0, 40.0, 26.0, 20.0),
    (-25.0, 58.0, 17.0, 14.0),
    (25.0, 56.0, 17.0, 14.0),
    (-13.0, 72.0, 17.0, 12.0),
    (14.0, 72.0, 17.0, 12.0),
    (-17.0, 40.0, 17.0, 14.0),
    (18.0, 39.0, 17.0, 14.0),
    (1.0, 57.0, 20.0, 15.0),
    (-3.0, 29.0, 17.0, 13.0),
];
pub const WIDE: [(f32, f32, f32, f32); 9] = [
    (-6.0, 44.0, 24.0, 17.0),
    (-29.0, 63.0, 15.0, 11.0),
    (28.0, 60.0, 16.0, 12.0),
    (-14.0, 74.0, 18.0, 11.0),
    (13.0, 75.0, 18.0, 11.0),
    (20.0, 44.0, 18.0, 14.0),
    (-22.0, 49.0, 16.0, 12.0),
    (3.0, 59.0, 21.0, 14.0),
    (5.0, 33.0, 19.0, 13.0),
];

/// Colunas: dois desenhos de cada. Linhas: cerejeira, bordo, árvore verde, cedro, pinheiro,
/// bambu e árvore seca.
pub fn trees() -> Sheet {
    let mut frames = Vec::new();
    for (leaf, bark, seed) in [(PINK, WOOD, 2), (AUTUMN, WOOD, 5), (LEAF, LEATHER, 8)] {
        frames.push(broad(leaf, bark, seed, &ROUND));
        frames.push(broad(leaf, bark, seed + 1, &WIDE));
    }
    for seed in 0..2 {
        frames.push(cedar(seed));
    }
    for seed in 0..2 {
        frames.push(pine(seed));
    }
    for seed in 0..2 {
        frames.push(bamboo(seed));
    }
    for seed in 0..2 {
        frames.push(bare(seed));
    }
    Sheet::grid(&frames, 2)
}

/// Árvores do Jardim Carmesim: tronco branco com copa vermelha e, embaixo, sem folhas.
pub fn garden_trees() -> Sheet {
    let frames = [
        broad(BLOOD, PALE, 2, &ROUND),
        broad(BLOOD, PALE, 3, &WIDE),
        bare_of(0, PALE, BLOOD),
        bare_of(1, PALE, BLOOD),
    ];
    Sheet::grid(&frames, 2)
}

fn cedar(seed: i32) -> Sheet {
    const DEEP: Ramp = Ramp([0x102b38, 0x1b4d48, 0x2c7354, 0x51a062, 0x93cf7b]);
    let mut out = Sheet::new(TREE_W, TREE_H);
    trunk(&mut out, &[(48.0, ROOT), (48.0, 90.0)], 5.0, 4.0, LEATHER);
    let tall = 8.0 + seed as f32 * 8.0;
    let layers = 7;
    for i in (0..layers).rev() {
        let t = i as f32 / (layers - 1) as f32;
        let y = tall + t * (88.0 - tall);
        let half = 7.0 + t * 22.0;
        let mut p = Part::of(&out);
        let mut points = vec![(48.0, y - 12.0)];
        let teeth = 7;
        for k in 0..=teeth {
            let f = k as f32 / teeth as f32;
            let x = 48.0 + half - f * half * 2.0;
            let droop = 14.0 - (f - 0.5).abs() * 9.0 + (noise(k + seed * 9, i) % 3) as f32;
            points.push((x, y + droop));
            if k < teeth {
                points.push((x - half / teeth as f32, y + droop - 6.0));
            }
        }
        p.poly_by(&points, DEEP, |u, v| match -u * 0.9 - v * 0.5 {
            l if l > -0.42 => 3,
            l if l > -0.95 => 2,
            _ => 1,
        });
        p.inside();
        for k in 0..12 {
            let x = 48.0 + (chance(k, i + seed * 20) - 0.5) * half * 1.7;
            let yy = y + chance(k + 30, i) * 8.0;
            p.line(
                (x, yy),
                (x - 1.0, yy + 3.0),
                DEEP,
                if x < 46.0 { 4 } else { 3 },
            );
            p.line((x + 2.0, yy + 1.0), (x + 2.0, yy + 4.0), DEEP, 1);
        }
        out.lay(&p);
    }
    out.outlined(0x14223a)
}

fn pine(seed: i32) -> Sheet {
    const NEEDLE: Ramp = Ramp([0x12333f, 0x1f5a4e, 0x34865a, 0x66b566, 0xaede80]);
    let mut out = Sheet::new(TREE_W, TREE_H);
    let s = if seed == 0 { 1.0 } else { -1.0 };
    let x = |v: f32| 48.0 + v * s;
    // Tronco torto e copas em nuvem.
    trunk(
        &mut out,
        &[
            (48.0, ROOT),
            (x(5.0), 102.0),
            (x(-5.0), 84.0),
            (x(4.0), 64.0),
            (x(-2.0), 44.0),
        ],
        5.2,
        2.6,
        WOOD,
    );
    for (a, b) in [
        ((-3.0, 82.0), (-25.0, 72.0)),
        ((2.0, 68.0), (25.0, 58.0)),
        ((0.0, 56.0), (-19.0, 46.0)),
    ] {
        let mut p = Part::of(&out);
        p.limb((x(a.0), a.1), 2.6, (x(b.0), b.1), 1.4, WOOD);
        out.lay(&p);
    }
    for (i, (px, py, rx, ry)) in [
        (-26.0, 70.0, 18.0, 8.5),
        (26.0, 56.0, 18.0, 8.5),
        (6.0, 74.0, 15.0, 7.0),
        (-20.0, 45.0, 17.0, 8.5),
        (17.0, 37.0, 16.0, 8.0),
        (-2.0, 28.0, 20.0, 10.0),
    ]
    .into_iter()
    .enumerate()
    {
        clump(
            &mut out,
            (x(px), py),
            (rx, ry),
            NEEDLE,
            200 + i as i32 + seed * 10,
        );
    }
    out.outlined(0x14223a)
}

fn bamboo(seed: i32) -> Sheet {
    const CANE: Ramp = Ramp([0x1c4a3c, 0x3f8a4a, 0x79bd58, 0xb9e27a, 0xe9fab4]);
    let mut out = Sheet::new(TREE_W, TREE_H);
    let canes = [
        (-19.0, 30.0, -5.0),
        (15.0, 22.0, 5.0),
        (-7.0, 14.0, -3.0),
        (22.0, 40.0, 7.0),
        (4.0, 24.0, 2.0),
    ];
    for (i, (dx, top, bend)) in canes.into_iter().enumerate() {
        let dx = if seed == 0 { dx } else { -dx };
        let x = 48.0 + dx;
        let foot = ROOT - (i % 3) as f32 * 4.0;
        let at = |t: f32| (x + bend * t * t, foot + (top - foot) * t);
        let mut p = Part::of(&out);
        for k in 0..10 {
            p.limb(
                at(k as f32 / 10.0),
                2.5,
                at((k + 1) as f32 / 10.0),
                2.2,
                CANE,
            );
        }
        p.inside();
        for k in 1..8 {
            let (nx, ny) = at(k as f32 / 8.0);
            p.line((nx - 3.0, ny), (nx + 3.0, ny), CANE, 1);
            p.line((nx - 3.0, ny + 1.0), (nx + 3.0, ny + 1.0), CANE, 4);
        }
        out.lay(&p);
        // Folhas finas em leque.
        for k in 0..9 {
            let t = 0.42 + k as f32 * 0.068;
            let (lx, ly) = at(t);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let mut p = Part::of(&out);
            for (len, drop) in [(15.0, 5.0), (12.0, 10.0), (12.0, -1.0)] {
                let tip = (lx + side * len, ly + drop);
                p.poly(
                    &[
                        (lx, ly),
                        (lx + side * len * 0.4, ly + drop * 0.2 - 2.6),
                        tip,
                        (lx + side * len * 0.4, ly + drop * 0.6 + 2.0),
                    ],
                    LEAF,
                    if side < 0.0 { 3 } else { 2 },
                );
            }
            out.lay(&p);
        }
    }
    out.outlined(0x173a3a)
}

fn bare(seed: i32) -> Sheet {
    const DRY: Ramp = Ramp([0x1d1836, 0x3c3456, 0x62577c, 0x8f84a5, 0xc0b8cf]);
    bare_of(seed, DRY, CLOTH)
}

/// Árvore sem folhas, com tiras de papel amarradas nos galhos.
pub fn bare_of(seed: i32, bark: Ramp, paper: Ramp) -> Sheet {
    let mut out = Sheet::new(TREE_W, TREE_H);
    let s = if seed == 0 { 1.0 } else { -1.0 };
    let x = |v: f32| 48.0 + v * s;
    trunk(
        &mut out,
        &[
            (48.0, ROOT),
            (x(-3.0), 100.0),
            (x(3.0), 80.0),
            (x(-2.0), 62.0),
        ],
        6.0,
        3.6,
        bark,
    );
    let branches: [&[Point]; 7] = [
        &[(-2.0, 64.0), (-12.0, 50.0), (-14.0, 34.0), (-24.0, 24.0)],
        &[(-13.0, 42.0), (-4.0, 32.0), (-5.0, 20.0)],
        &[(0.0, 66.0), (12.0, 52.0), (20.0, 44.0), (22.0, 28.0)],
        &[(18.0, 46.0), (30.0, 40.0), (36.0, 30.0)],
        &[(2.0, 82.0), (18.0, 74.0), (30.0, 62.0)],
        &[(-2.0, 88.0), (-18.0, 78.0), (-32.0, 72.0), (-36.0, 60.0)],
        &[(8.0, 55.0), (6.0, 38.0), (12.0, 24.0)],
    ];
    for branch in branches {
        let points: Vec<Point> = branch.iter().map(|p| (x(p.0), p.1)).collect();
        let mut p = Part::of(&out);
        p.trail(&points, 2.8, 0.8, bark);
        out.lay(&p);
    }
    // Tiras de papel de oração amarradas nos galhos.
    for (px, py) in [(-24.0, 26.0), (30.0, 41.0), (-32.0, 73.0)] {
        let mut p = Part::of(&out);
        let (px, py) = (x(px), py);
        p.poly(
            &[
                (px - 1.5, py),
                (px + 2.0, py),
                (px + 3.0, py + 5.0),
                (px, py + 6.0),
                (px + 1.0, py + 11.0),
                (px - 2.0, py + 10.0),
            ],
            paper,
            2,
        );
        out.lay(&p);
    }
    out.outlined(INK)
}

pub fn sprig(f: impl FnOnce(&mut Sheet)) -> Sheet {
    let mut sheet = Sheet::new(32, 32);
    f(&mut sheet);
    sheet
}

/// Folhas finas saindo de um ponto do chão.
pub fn blades(sheet: &mut Sheet, x: f32, y: f32, count: i32, tall: f32, sway: f32, leaf: Ramp) {
    for i in 0..count {
        let t = i as f32 / (count - 1).max(1) as f32 - 0.5;
        let high = tall * (1.0 - t.abs() * 0.7) * (0.85 + chance(i, x as i32) * 0.3);
        let tip = (x + t * tall * 1.3 + sway, y - high);
        let mut p = Part::of(sheet);
        p.poly(
            &[
                (x + t * 6.0 - 1.4, y),
                (x + t * 9.0 + sway * 0.3 - 0.9, y - high * 0.55),
                tip,
                (x + t * 9.0 + sway * 0.3 + 1.1, y - high * 0.5),
                (x + t * 6.0 + 1.4, y),
            ],
            leaf,
            2 + (i as usize) % 2,
        );
        sheet.lay(&p);
    }
}

fn bloom(sheet: &mut Sheet, x: i32, y: i32, petal: Ramp, heart: Ramp) {
    for (dx, dy, tone) in [
        (0, -2, 3),
        (-2, 0, 3),
        (2, 0, 2),
        (0, 2, 1),
        (-1, -1, 4),
        (1, -1, 3),
        (-1, 1, 2),
        (1, 1, 2),
        (0, -1, 3),
        (-1, 0, 3),
        (1, 0, 2),
        (0, 1, 2),
    ] {
        sheet.dot(x + dx, y + dy, petal.0[tone]);
    }
    sheet.dot(x, y, heart.0[3]);
}

/// Plantas e miudezas de 32×32 que enfeitam o chão, sem atrapalhar o caminho.
pub fn decor() -> Sheet {
    const FRESH: Ramp = Ramp([0x2f7a4c, 0x3f8f50, 0x5cb055, 0x97d565, 0xd3f28c]);
    const DRY: Ramp = Ramp([0x4c4a6c, 0x5f6a80, 0x86919a, 0xb3b9ae, 0xdcdcc4]);
    let frames = vec![
        // 0 a 2: capim ao vento.
        sprig(|s| blades(s, 16.0, 29.0, 7, 14.0, 0.0, FRESH)),
        sprig(|s| blades(s, 16.0, 29.0, 7, 14.0, 1.6, FRESH)),
        sprig(|s| blades(s, 16.0, 29.0, 7, 14.0, 3.0, FRESH)),
        // 3 a 5: flores.
        sprig(|s| {
            blades(s, 15.0, 28.0, 5, 8.0, 0.0, FRESH);
            bloom(s, 9, 19, CLOTH, GOLD);
            bloom(s, 18, 16, CLOTH, GOLD);
            bloom(s, 23, 23, CLOTH, GOLD);
        }),
        sprig(|s| {
            blades(s, 16.0, 28.0, 5, 8.0, 0.0, FRESH);
            bloom(s, 10, 17, PINK, GOLD);
            bloom(s, 20, 20, PINK, GOLD);
            bloom(s, 14, 24, PINK, GOLD);
        }),
        sprig(|s| {
            blades(s, 16.0, 28.0, 7, 11.0, 0.0, FRESH);
            bloom(s, 9, 16, PURPLE, GOLD);
            bloom(s, 17, 12, BLUE, GOLD);
            bloom(s, 23, 18, PURPLE, GOLD);
        }),
        // 6: lírio-aranha, a flor vermelha dos cemitérios.
        sprig(|s| {
            for (x, y) in [(10.0, 13.0), (20.0, 9.0), (25.0, 17.0)] {
                let mut p = Part::of(s);
                p.limb((x + (16.0 - x) * 0.4, 29.0), 0.8, (x, y), 0.8, FRESH);
                s.lay_soft(&p);
                for k in 0..9 {
                    let a = PI + PI * k as f32 / 8.0;
                    let mut p = Part::of(s);
                    p.trail(
                        &[
                            (x, y),
                            (x + a.cos() * 3.4, y + a.sin() * 3.4),
                            (x + a.cos() * 5.4, y + a.sin() * 3.6 - 1.0),
                        ],
                        0.75,
                        0.6,
                        RED,
                    );
                    s.lay_soft(&p);
                }
                s.dot(x as i32, y as i32 - 1, 0xffc070);
            }
        }),
        // 7: cogumelos.
        sprig(|s| {
            for (x, y, r) in [(12.0, 22.0, 5.0), (21.0, 25.0, 3.6)] {
                let mut p = Part::of(s);
                p.limb((x, y), 1.7, (x, y + 4.0), 2.0, CLOTH);
                s.lay(&p);
                let mut p = Part::of(s);
                p.poly_by(
                    &[
                        (x - r, y),
                        (x - r * 0.8, y - r * 0.8),
                        (x, y - r * 1.2),
                        (x + r * 0.8, y - r * 0.8),
                        (x + r, y),
                    ],
                    RED,
                    |u, _| if u < 0.4 { 3 } else { 2 },
                );
                p.inside();
                p.dots(
                    &[
                        (x as i32 - 2, y as i32 - 3),
                        (x as i32 + 1, y as i32 - 4),
                        (x as i32 + 2, y as i32 - 2),
                    ],
                    CLOTH,
                    3,
                );
                s.lay(&p);
            }
            *s = s.clone().outlined(INK);
        }),
        // 8: pedras com musgo.
        sprig(|s| {
            for (x, y, rx, ry) in [(12.0, 24.0, 7.0, 5.0), (22.0, 26.0, 4.5, 3.4)] {
                let mut p = Part::of(s);
                p.ball((x, y), (rx, ry), STONE);
                p.inside();
                p.disc((x - 1.0, y - ry), (rx * 0.7, 2.0), MOSS, 3);
                s.lay(&p);
            }
            *s = s.clone().outlined(INK);
        }),
        // 9: arbusto.
        sprig(|s| {
            clump(s, (10.0, 23.0), (8.0, 6.0), LEAF, 301);
            clump(s, (21.0, 23.0), (8.0, 6.0), LEAF, 302);
            clump(s, (16.0, 18.0), (9.0, 7.0), LEAF, 303);
            for (x, y) in [(11, 19), (19, 15), (22, 22), (15, 23)] {
                bloom(s, x, y, PINK, GOLD);
            }
            *s = s.clone().outlined(0x1c3340);
        }),
        // 10: capim seco das ruínas.
        sprig(|s| blades(s, 16.0, 29.0, 6, 12.0, 0.0, DRY)),
        // 11: vitória-régia com flor de lótus.
        sprig(|s| {
            let mut p = Part::of(s);
            p.disc((14.0, 19.0), (11.0, 6.0), LEAF, 2);
            p.inside();
            p.disc((12.0, 17.5), (7.0, 3.0), LEAF, 3);
            for a in [0.4_f32, 1.4, 2.5, 3.6, 4.6] {
                p.line(
                    (14.0, 19.0),
                    (14.0 + a.cos() * 11.0, 19.0 + a.sin() * 6.0),
                    LEAF,
                    1,
                );
            }
            s.lay(&p);
            for x in 14..26 {
                s.pixels[(19 * 32 + x) as usize] = [0; 4];
            }
            for (dx, tone) in [(-5.0, 2), (5.0, 1), (-2.5, 3), (2.5, 2), (0.0, 4)] {
                let mut p = Part::of(s);
                p.poly(
                    &[
                        (15.0, 18.0),
                        (15.0 + dx - 1.6, 13.0),
                        (15.0 + dx * 1.2, 9.0 + dx.abs() * 0.7),
                        (15.0 + dx + 1.6, 13.0),
                    ],
                    PINK,
                    tone,
                );
                s.lay(&p);
            }
        }),
        // 12: ossos e uma espada fincada.
        sprig(|s| {
            let mut p = Part::of(s);
            p.limb((22.0, 27.0), 1.2, (18.0, 10.0), 1.2, IRON);
            p.limb((15.0, 13.0), 1.0, (22.0, 11.0), 1.0, LEATHER);
            p.limb((18.0, 10.0), 1.0, (17.0, 5.0), 1.0, RED);
            s.lay(&p);
            let mut p = Part::of(s);
            p.ball((10.0, 25.0), (4.4, 4.0), BONE);
            s.lay(&p);
            s.rect(7, 25, 2, 2, INK);
            s.rect(11, 25, 2, 2, INK);
            *s = s.clone().outlined(INK);
        }),
        // 13: lascas de pedra.
        sprig(|s| {
            for (x, y, r) in [(9.0, 25.0, 4.0), (17.0, 27.0, 3.0), (23.0, 24.0, 4.6)] {
                let mut p = Part::of(s);
                p.lit(
                    &[
                        (x - r, y + 2.0),
                        (x - r * 0.6, y - r),
                        (x + r * 0.5, y - r * 1.1),
                        (x + r, y + 2.0),
                    ],
                    STONE,
                );
                s.lay(&p);
            }
            *s = s.clone().outlined(INK);
        }),
        // 14: samambaia.
        sprig(|s| {
            for a in [-0.95_f32, -0.5, 0.0, 0.5, 0.95] {
                let mut p = Part::of(s);
                let tip = (16.0 + a * 14.0, 14.0 + a.abs() * 7.0);
                p.trail(&[(16.0, 29.0), (16.0 + a * 8.0, 18.0), tip], 1.0, 0.6, MOSS);
                for k in 1..6 {
                    let t = k as f32 / 6.0;
                    let (x, y) = (
                        16.0 + (tip.0 - 16.0) * t,
                        29.0 + (tip.1 - 29.0) * t - (1.0 - t) * t * 10.0,
                    );
                    p.line((x - 3.0, y + 1.0), (x + 3.0, y + 1.0), MOSS, 3);
                }
                s.lay(&p);
            }
        }),
        // 15: folha de bordo caída e pétalas.
        sprig(|s| {
            for (x, y) in [(8, 20), (19, 26), (24, 17)] {
                for (dx, dy, tone) in [
                    (0, 0, 3),
                    (1, 0, 2),
                    (-1, 0, 2),
                    (0, -1, 3),
                    (0, 1, 1),
                    (-2, -1, 2),
                    (2, -1, 2),
                ] {
                    s.dot(x + dx, y + dy, AUTUMN.0[tone]);
                }
            }
        }),
    ];
    Sheet::grid(&frames, 8)
}

const PROP: usize = 64;

pub fn prop(f: impl FnOnce(&mut Sheet)) -> Sheet {
    let mut sheet = Sheet::new(PROP, PROP);
    f(&mut sheet);
    sheet
}

/// Objetos de 64×64, com a base em y = 56. A ordem está em `render.rs`.
pub fn props() -> Sheet {
    let mut frames = Vec::new();
    let hearth = |s: &mut Sheet| {
        // Lenha cruzada e um anel de pedras.
        for (a, b) in [
            ((20.0, 52.0), (43.0, 45.0)),
            ((21.0, 45.0), (44.0, 52.0)),
            ((32.0, 43.0), (32.0, 54.0)),
        ] {
            let mut p = Part::of(s);
            p.limb(a, 2.8, b, 2.8, WOOD);
            p.inside();
            p.disc(b, (1.6, 1.6), STRAW, 2);
            s.lay(&p);
        }
        for i in 0..9 {
            let a = i as f32 * TAU / 9.0 + 0.3;
            let mut p = Part::of(s);
            p.ball(
                (32.0 + a.cos() * 15.0, 50.0 + a.sin() * 6.0),
                (4.2, 3.4),
                STONE,
            );
            s.lay(&p);
        }
    };
    for i in 0..6 {
        frames.push(prop(|s| {
            hearth(s);
            *s = s.clone().outlined(INK);
            let time = i as f32 * TAU / 6.0;
            for (tone, wide, tall) in [
                (1, 11.0, 33.0),
                (2, 8.6, 27.0),
                (3, 6.0, 19.0),
                (4, 3.4, 11.0),
            ] {
                for y in 0..tall as i32 {
                    let t = y as f32 / tall;
                    let shape = wide * (1.0 - t).powf(0.75) * (0.75 + 0.5 * (t * PI).sin());
                    let lick =
                        (t * 5.0 - time).sin() * 3.4 * t + (t * 9.0 - time * 2.0).sin() * 1.3 * t;
                    for x in (-shape) as i32..=shape as i32 {
                        s.dot(32 + x + lick as i32, 49 - y, EMBER.0[tone]);
                    }
                }
            }
            for k in 0..4 {
                let rise = (i * 5 + k * 9) % 30;
                let x = 32 + ((k * 7 + rise) % 17) - 8;
                s.dot(x, 24 - rise / 2, EMBER.0[3]);
            }
        }));
    }
    frames.push(prop(|s| {
        hearth(s);
        *s = s.clone().outlined(INK);
    }));
    // Baú de laca com cantos dourados, fechado e aberto.
    for open in [false, true] {
        frames.push(prop(|s| {
            let mut p = Part::of(s);
            p.poly_by(
                &[(16.0, 39.0), (48.0, 39.0), (47.0, 56.0), (17.0, 56.0)],
                FLAME,
                |u, v| {
                    if v > 0.85 || u > 0.88 {
                        1
                    } else if u < 0.08 {
                        3
                    } else {
                        2
                    }
                },
            );
            p.inside();
            for x in [16.0, 44.0] {
                p.poly(
                    &[(x, 39.0), (x + 4.0, 39.0), (x + 4.0, 56.0), (x, 56.0)],
                    GOLD,
                    2,
                );
            }
            p.line((16.0, 55.0), (48.0, 55.0), GOLD, 1);
            s.lay(&p);
            let mut p = Part::of(s);
            if open {
                p.poly(
                    &[(15.0, 28.0), (49.0, 28.0), (48.0, 39.0), (16.0, 39.0)],
                    NIGHT,
                    1,
                );
                p.poly_by(
                    &[(14.0, 21.0), (50.0, 21.0), (49.0, 29.0), (15.0, 29.0)],
                    FLAME,
                    |_, v| if v < 0.4 { 3 } else { 2 },
                );
                p.inside();
                p.disc((32.0, 38.0), (12.0, 3.0), GOLD, 3);
                p.disc((30.0, 38.0), (6.0, 1.6), GOLD, 4);
            } else {
                p.poly_by(
                    &[
                        (14.0, 40.0),
                        (15.0, 32.0),
                        (20.0, 27.0),
                        (44.0, 27.0),
                        (49.0, 32.0),
                        (50.0, 40.0),
                    ],
                    FLAME,
                    |u, v| {
                        if u + v * 0.4 < 0.4 {
                            3
                        } else if u > 0.85 || v > 0.85 {
                            1
                        } else {
                            2
                        }
                    },
                );
                p.inside();
                for x in [15.0, 45.0] {
                    p.poly(
                        &[(x, 26.0), (x + 4.0, 26.0), (x + 4.0, 41.0), (x, 41.0)],
                        GOLD,
                        2,
                    );
                }
                p.line((14.0, 39.0), (50.0, 39.0), GOLD, 2);
            }
            s.lay(&p);
            if !open {
                let mut p = Part::of(s);
                p.ball((32.0, 40.0), (4.6, 5.0), GOLD);
                p.inside();
                p.line((32.0, 39.0), (32.0, 42.0), INK_ONLY, 0);
                s.lay(&p);
            }
            *s = s.clone().outlined(INK);
        }));
    }
    // Pedra sagrada com corda, com e sem a espada.
    for sword in [true, false] {
        frames.push(prop(|s| {
            let mut p = Part::of(s);
            p.ball((32.0, 48.0), (17.0, 10.0), STONE);
            p.ball((27.0, 43.0), (12.0, 9.0), STONE);
            p.ball((38.0, 44.0), (10.0, 8.0), STONE);
            p.inside();
            p.disc((22.0, 54.0), (9.0, 3.0), MOSS, 2);
            p.disc((24.0, 37.0), (6.0, 2.0), MOSS, 3);
            s.lay(&p);
            if sword {
                crate::ink::blade(s, (32.0, 20.0), PI / 2.0, 22.0, 1.8, CLOTH);
                let mut p = Part::of(s);
                p.limb((32.0, 9.0), 1.6, (32.0, 17.0), 1.6, LEAF);
                p.ball((32.0, 18.5), (6.0, 3.0), PINK);
                p.ball((32.0, 7.5), (2.4, 2.4), PINK);
                s.lay(&p);
            } else {
                s.rect(31, 36, 3, 4, INK);
            }
            let mut p = Part::of(s);
            p.trail(
                &[(15.0, 45.0), (24.0, 49.0), (40.0, 49.0), (49.0, 45.0)],
                2.2,
                2.2,
                STRAW,
            );
            p.inside();
            for x in (14..50).step_by(4) {
                p.line((x as f32, 44.0), (x as f32 + 2.0, 52.0), STRAW, 1);
            }
            s.lay(&p);
            for x in [23.0, 32.0, 41.0] {
                let mut p = Part::of(s);
                p.poly(
                    &[
                        (x - 2.0, 50.0),
                        (x + 2.0, 50.0),
                        (x + 3.0, 53.0),
                        (x, 54.0),
                        (x + 2.0, 58.0),
                        (x - 2.0, 57.0),
                    ],
                    CLOTH,
                    3,
                );
                s.lay(&p);
            }
            *s = s.clone().outlined(INK);
        }));
    }
    // Três lápides.
    for kind in 0..3 {
        frames.push(prop(|s| {
            let box_ = |s: &mut Sheet, x: f32, y: f32, w: f32, h: f32| {
                let mut p = Part::of(s);
                p.poly_by(
                    &[(x - w, y - h), (x + w, y - h), (x + w, y), (x - w, y)],
                    STONE,
                    |u, v| {
                        if v < 0.12 {
                            4
                        } else if u < 0.2 {
                            3
                        } else if u > 0.75 {
                            1
                        } else {
                            2
                        }
                    },
                );
                s.lay(&p);
            };
            if kind == 1 {
                // Tábuas compridas de oração atrás da pedra.
                for (x, top) in [(24.0, 16.0), (39.0, 20.0)] {
                    let mut p = Part::of(s);
                    p.poly_by(
                        &[
                            (x - 2.5, 52.0),
                            (x - 2.5, top + 3.0),
                            (x, top),
                            (x + 2.5, top + 3.0),
                            (x + 2.5, 52.0),
                        ],
                        STRAW,
                        |u, _| if u > 0.6 { 1 } else { 2 },
                    );
                    p.inside();
                    for y in [22.0, 26.0, 31.0] {
                        p.line((x - 1.0, y), (x + 1.0, y), INK_ONLY, 0);
                    }
                    s.lay(&p);
                }
            }
            box_(s, 32.0, 56.0, 12.0, 6.0);
            box_(s, 32.0, 50.0, 9.0, 5.0);
            if kind == 2 {
                // Pilha redonda.
                for (y, r) in [(41.0, 8.0), (32.0, 6.4), (25.0, 4.6)] {
                    let mut p = Part::of(s);
                    p.ball((32.0, y), (r, r * 0.72), STONE);
                    s.lay(&p);
                }
            } else {
                box_(s, 32.0, 45.0, 6.5, 23.0);
                for y in [27, 31, 35, 39] {
                    s.rect(30, y, 4, 1, STONE.0[0]);
                    s.rect(31, y - 1, 1, 3, STONE.0[0]);
                }
            }
            let mut p = Part::of(s);
            p.disc((24.0, 55.0), (5.0, 2.0), MOSS, 2);
            p.disc((39.0, 50.0), (3.0, 1.4), MOSS, 3);
            s.lay_soft(&p);
            // Incenso aceso.
            s.rect(43, 50, 1, 6, 0x8a5040);
            s.dot(43, 49, 0xff8b36);
            *s = s.clone().outlined(INK);
        }));
    }
    // Lanterna de pedra.
    frames.push(prop(|s| {
        for (y, w, h) in [(56.0, 9.0, 4.0), (52.0, 3.6, 14.0), (38.0, 7.0, 3.5)] {
            let mut p = Part::of(s);
            p.poly_by(
                &[
                    (32.0 - w, y - h),
                    (32.0 + w, y - h),
                    (32.0 + w, y),
                    (32.0 - w, y),
                ],
                STONE,
                |u, v| {
                    if v < 0.15 {
                        4
                    } else if u < 0.25 {
                        3
                    } else if u > 0.7 {
                        1
                    } else {
                        2
                    }
                },
            );
            s.lay(&p);
        }
        let mut p = Part::of(s);
        p.poly(
            &[(27.0, 26.0), (37.0, 26.0), (37.0, 34.5), (27.0, 34.5)],
            STONE,
            1,
        );
        p.inside();
        p.poly(
            &[(28.5, 27.0), (35.5, 27.0), (35.5, 34.0), (28.5, 34.0)],
            EMBER,
            3,
        );
        p.disc((32.0, 31.0), (2.0, 2.4), EMBER, 4);
        s.lay(&p);
        let mut p = Part::of(s);
        p.poly_by(
            &[
                (20.0, 27.0),
                (23.0, 22.0),
                (30.0, 17.0),
                (34.0, 17.0),
                (41.0, 22.0),
                (44.0, 27.0),
                (32.0, 25.0),
            ],
            STONE,
            |u, v| {
                if u + v * 0.4 < 0.45 {
                    4
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
        let mut p = Part::of(s);
        p.ball((32.0, 15.0), (2.6, 3.2), STONE);
        s.lay(&p);
        *s = s.clone().outlined(INK);
    }));
    // Cerca de bambu: lado a lado, de pé e mourão com lanterna de papel.
    const REED: Ramp = Ramp([0x4a3322, 0x9c7a3c, 0xd0b058, 0xeed88a, 0xfff4c0]);
    let cane = |s: &mut Sheet, a: Point, b: Point, r: f32| {
        let mut p = Part::of(s);
        p.limb(a, r, b, r, REED);
        s.lay(&p);
    };
    frames.push(prop(|s| {
        for y in [36.0, 48.0] {
            cane(s, (16.0, y), (48.0, y), 1.6);
        }
        for i in 0..5 {
            let x = 18.0 + i as f32 * 7.0;
            cane(s, (x, 55.0), (x, 30.0 + (i % 2) as f32 * 2.0), 1.9);
            for y in [36, 48] {
                s.rect(x as i32 - 2, y - 1, 4, 2, 0x59303a);
            }
        }
    }));
    frames.push(prop(|s| {
        cane(s, (32.0, 26.0), (32.0, 58.0), 1.5);
        cane(s, (32.0, 54.0), (32.0, 32.0), 2.4);
        s.rect(29, 36, 6, 2, 0x59303a);
    }));
    frames.push(prop(|s| {
        let mut p = Part::of(s);
        p.limb((32.0, 56.0), 2.2, (32.0, 14.0), 2.0, WOOD);
        p.limb((32.0, 15.0), 1.4, (42.0, 15.0), 1.4, WOOD);
        s.lay(&p);
        let mut p = Part::of(s);
        p.ball((41.0, 25.0), (6.0, 7.6), EMBER);
        p.inside();
        p.disc((40.0, 25.0), (3.6, 5.0), EMBER, 4);
        for y in [20.0, 23.0, 26.0, 29.0] {
            p.line((34.0, y), (48.0, y), EMBER, 2);
        }
        s.lay(&p);
        s.rect(38, 17, 6, 2, INK);
        s.rect(38, 32, 6, 2, INK);
        *s = s.clone().outlined(INK);
    }));
    // Braseiro da arena.
    frames.push(prop(|s| {
        for (a, b) in [
            ((26.0, 38.0), (21.0, 56.0)),
            ((38.0, 38.0), (43.0, 56.0)),
            ((32.0, 38.0), (32.0, 57.0)),
        ] {
            let mut p = Part::of(s);
            p.limb(a, 1.6, b, 1.4, IRON);
            s.lay(&p);
        }
        let mut p = Part::of(s);
        p.poly_by(
            &[(19.0, 32.0), (45.0, 32.0), (40.0, 42.0), (24.0, 42.0)],
            IRON,
            |u, v| {
                if v < 0.25 {
                    4
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
        *s = s.clone().outlined(INK);
    }));
    // Corrimão vermelho da ponte: uma parte por bloco, com o mourão embaixo.
    frames.push(prop(|s| {
        let mut p = Part::of(s);
        p.poly_by(
            &[(29.0, 12.0), (35.0, 12.0), (35.0, 50.0), (29.0, 50.0)],
            RED,
            |u, _| {
                if u < 0.35 {
                    3
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
        let mut p = Part::of(s);
        p.poly_by(
            &[(28.0, 36.0), (36.0, 36.0), (36.0, 58.0), (28.0, 58.0)],
            RED,
            |u, _| {
                if u < 0.35 {
                    3
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
        let mut p = Part::of(s);
        p.ball((32.0, 35.0), (5.0, 4.0), GOLD);
        s.lay(&p);
        // O contorno só dos lados, para as partes se emendarem.
        let done = s.clone().outlined(INK);
        for y in 13..PROP as i32 {
            for x in 0..PROP as i32 {
                s.put(x, y, done.get(x, y));
            }
        }
    }));
    // Placa de dois braços, um para cada lado.
    frames.push(prop(|s| {
        let mut p = Part::of(s);
        p.limb((32.0, 57.0), 2.6, (32.0, 14.0), 2.2, WOOD);
        s.lay(&p);
        for (tip, y) in [(51.0, 21.0), (13.0, 32.0)] {
            let back = 64.0 - tip;
            let tail = if tip > 32.0 { back + 9.0 } else { back - 9.0 };
            let neck = if tip > 32.0 { tip - 6.0 } else { tip + 6.0 };
            let mut p = Part::of(s);
            p.poly_by(
                &[
                    (tail, y - 5.0),
                    (neck, y - 5.0),
                    (tip, y),
                    (neck, y + 5.0),
                    (tail, y + 5.0),
                ],
                STRAW,
                |_, v| {
                    if v < 0.25 {
                        3
                    } else if v > 0.8 {
                        1
                    } else {
                        2
                    }
                },
            );
            p.inside();
            for k in 0..3 {
                let x = 27.0 + k as f32 * 5.0;
                p.line((x, y - 1.5), (x + 2.0, y - 1.5), WOOD, 1);
                p.line((x, y + 1.5), (x + 3.0, y + 1.5), WOOD, 1);
            }
            s.lay(&p);
        }
        *s = s.clone().outlined(INK);
    }));
    // Santuário de madeira com telhado vermelho: velas acesas e, depois da prece, flores.
    for lit in [true, false] {
        frames.push(prop(|s| {
            let slab = |s: &mut Sheet, x: f32, y: f32, w: f32, h: f32, ramp: Ramp| {
                let mut p = Part::of(s);
                p.poly_by(
                    &[(x - w, y - h), (x + w, y - h), (x + w, y), (x - w, y)],
                    ramp,
                    |u, v| {
                        if v < 0.18 {
                            3
                        } else if u > 0.8 || v > 0.85 {
                            1
                        } else {
                            2
                        }
                    },
                );
                s.lay(&p);
            };
            slab(s, 32.0, 58.0, 19.0, 6.0, STONE);
            slab(s, 32.0, 52.0, 15.0, 5.0, STONE);
            slab(s, 32.0, 47.0, 11.0, 19.0, WOOD);
            let mut p = Part::of(s);
            p.poly(
                &[(26.0, 33.0), (38.0, 33.0), (38.0, 46.0), (26.0, 46.0)],
                NIGHT,
                0,
            );
            p.inside();
            let glow = if lit { EMBER } else { NIGHT };
            p.disc((32.0, 41.0), (4.0, 5.0), glow, if lit { 3 } else { 2 });
            p.disc((32.0, 42.0), (2.0, 3.0), glow, if lit { 4 } else { 3 });
            s.lay(&p);
            let mut p = Part::of(s);
            p.poly_by(
                &[
                    (12.0, 31.0),
                    (20.0, 25.0),
                    (28.0, 14.0),
                    (36.0, 14.0),
                    (44.0, 25.0),
                    (52.0, 31.0),
                    (44.0, 32.0),
                    (20.0, 32.0),
                ],
                RED,
                |u, v| {
                    if v < 0.2 || (u < 0.45 && v < 0.6) {
                        3
                    } else if v > 0.85 {
                        1
                    } else {
                        2
                    }
                },
            );
            p.inside();
            for x in [22.0, 27.0, 32.0, 37.0, 42.0] {
                p.line((32.0 + (x - 32.0) * 0.4, 15.0), (x, 31.0), RED, 1);
            }
            s.lay(&p);
            slab(s, 32.0, 15.0, 7.0, 3.0, GOLD);
            for x in [18.0, 46.0] {
                if lit {
                    let mut p = Part::of(s);
                    p.limb((x, 52.0), 1.6, (x, 46.0), 1.6, CLOTH);
                    s.lay(&p);
                    s.rect(x as i32 - 1, 40, 2, 4, EMBER.0[3]);
                    s.rect(x as i32 - 1, 42, 2, 2, EMBER.0[4]);
                } else {
                    let mut p = Part::of(s);
                    p.limb((x, 52.0), 1.0, (x, 47.0), 1.0, LEAF);
                    p.ball((x, 45.0), (3.2, 2.8), PINK);
                    s.lay(&p);
                }
            }
            *s = s.clone().outlined(INK);
        }));
    }
    Sheet::grid(&frames, 6)
}

const INK_ONLY: Ramp = Ramp([INK; 5]);

/// Portais vermelhos: o da ponte, com 160 pixels entre os pilares, e o da arena, com 128.
pub fn torii() -> Sheet {
    let frames = [160.0, 128.0].map(|gap| arch(gap, RED, IRON, STRAW, CLOTH));
    Sheet::grid(&frames, 1)
}

/// O portal do Jardim Carmesim e, embaixo, quatro quadros do véu de sangue que o fecha.
pub fn portal() -> Sheet {
    let mut frames = vec![arch(128.0, PALE, BLOOD, BLOOD, CLOTH)];
    frames.extend((0..4).map(veil));
    Sheet::grid(&frames, 1)
}

/// Os portais entre os mundos, um por linha na ordem de `Place`: o arco, quatro quadros do
/// redemoinho e o arco lacrado.
pub fn gates() -> Sheet {
    let looks = [
        (RED, IRON, STRAW, GOLD, PINK),
        (WOOD, LEAF, STRAW, LEAF, LEAF),
        (STONE, GRAY, PALE, WISP, MOSS),
        (PALE, BLOOD, BLOOD, BLOOD, AUTUMN),
        (PURPLE, NIGHT, LEAF, PURPLE, LEAF),
    ];
    let mut frames = Vec::new();
    for (row, (post, roof, straw, light, tuft)) in looks.into_iter().enumerate() {
        let mut gate = arch(128.0, post, roof, straw, CLOTH);
        tufts(&mut gate, tuft, row as i32);
        frames.push(gate);
        frames.extend((0..4).map(|step| swirl(step, light, row == 4)));
        frames.push(sealed(light));
    }
    Sheet::grid(&frames, 6)
}

/// Folhas, musgo ou flores que cresceram no telhado e no pé dos pilares.
fn tufts(gate: &mut Sheet, ramp: Ramp, seed: i32) {
    for i in 0..15 {
        let (a, b) = (chance(i, 70 + seed), chance(i, 90 + seed));
        let foot = i % 3 == 0;
        let (x, y) = if foot {
            let side = if i % 2 == 0 { 56.0 } else { 184.0 };
            (side + (a - 0.5) * 26.0, 164.0 + b * 4.0)
        } else {
            let x = 42.0 + a * 156.0;
            let t = (x - 120.0) / 90.0;
            (x, 17.0 - t * t * 13.0 + b * 5.0)
        };
        let mut p = Part::of(gate);
        p.ball((x, y), (4.0 + b * 4.0, 3.0 + a * 2.0), ramp);
        gate.lay(&p);
    }
}

/// Se o ponto está no vão do portal.
fn doorway(x: i32, y: i32) -> bool {
    let bow = ((x as f32 - 120.0) / 57.0).powi(2) * 7.0;
    (64..=176).contains(&x) && (72.0 + bow..=164.0).contains(&(y as f32))
}

/// Dois braços de luz girando no vão. Os do Pântano têm a borda verde.
fn swirl(step: i32, light: Ramp, mixed: bool) -> Sheet {
    let mut s = Sheet::new(240, 176);
    for y in 70..166 {
        for x in 62..178 {
            if !doorway(x, y) {
                continue;
            }
            let (dx, dy) = ((x as f32 - 120.0) / 58.0, (y as f32 - 118.0) / 48.0);
            let far = dx.hypot(dy);
            // Meia volta em quatro quadros: com dois braços iguais, o fim emenda no começo.
            let turn = dy.atan2(dx) / PI + far.sqrt() * 2.6 - step as f32 / 4.0;
            let grain = chance(x / 2, y / 2) * 0.12;
            let arm = turn.rem_euclid(1.0) + grain;
            let tone = match arm {
                _ if far < 0.16 => 4,
                a if a < 0.14 => 4,
                a if a < 0.38 => 3,
                a if a < 0.68 => 2,
                _ => 1,
            };
            let tone = if far > 0.95 && tone > 1 {
                tone - 1
            } else {
                tone
            };
            let green = mixed && far > 0.16 && (0.45..0.86).contains(&arm);
            let ramp = if green { LEAF } else { light };
            s.dot(x, y, ramp.0[tone]);
        }
    }
    s
}

/// O vão escuro, com cordas cruzadas e papéis de lacre.
fn sealed(light: Ramp) -> Sheet {
    let mut s = Sheet::new(240, 176);
    for y in 70..166 {
        for x in 62..178 {
            if doorway(x, y) {
                let n = smooth(x as f32 / 14.0, y as f32 / 10.0, 32, 77);
                let tone = usize::from(n > 0.55);
                s.dot(x, y, if n > 0.8 { light.0[0] } else { NIGHT.0[tone] });
            }
        }
    }
    for (a, b) in [
        ((64.0, 84.0), (176.0, 150.0)),
        ((176.0, 84.0), (64.0, 150.0)),
    ] {
        let mut p = Part::of(&s);
        p.limb(a, 3.6, b, 3.6, STRAW);
        p.inside();
        for i in 0..18 {
            let t = i as f32 / 18.0;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            p.line((x - 2.0, y - 4.0), (x + 2.0, y + 4.0), STRAW, 1);
        }
        s.lay(&p);
    }
    let mut p = Part::of(&s);
    p.poly(
        &[(109.0, 98.0), (131.0, 98.0), (131.0, 137.0), (109.0, 137.0)],
        CLOTH,
        2,
    );
    p.inside();
    kanji(&mut p, 112.0, 105.0, 1.35, RED, 2);
    s.lay(&p);
    s.outlined(INK)
}

/// Fios de sangue que escorrem entre os pilares, com frestas.
fn veil(step: i32) -> Sheet {
    const DROP: i32 = 24;
    let mut s = Sheet::new(240, 176);
    for x in 66..174 {
        let strand = x / 3;
        let sway = ((x as f32 / 17.0) + step as f32 * TAU / 4.0).sin() * 1.5;
        let end = 160 - (noise(strand, 5) % 9) as i32;
        let slip = (noise(strand, 6) % DROP as u32) as i32;
        for y in 74 + sway as i32..end {
            let run = (y - slip - step * DROP / 4).rem_euclid(DROP);
            let tone = match (x % 3, run) {
                (_, 0..=2) => 4,
                (0, _) => 3,
                (2, _) => 1,
                (_, 3..=9) => 3,
                _ => 2,
            };
            let open = noise(strand, 7).is_multiple_of(5) && run > 13;
            if !open {
                s.dot(x, y, BLOOD.0[tone]);
            }
        }
    }
    s.outlined(BLOOD.0[0])
}

/// Um portal com `gap` pixels entre os pilares.
fn arch(gap: f32, post: Ramp, roof: Ramp, straw: Ramp, paper: Ramp) -> Sheet {
    let mut s = Sheet::new(240, 176);
    let (l, r) = (120.0 - gap / 2.0, 120.0 + gap / 2.0);
    for x in [l, r] {
        let lean = if x < 120.0 { 3.0 } else { -3.0 };
        let mut p = Part::of(&s);
        p.poly_by(
            &[
                (x - 7.0, 160.0),
                (x - 6.0 + lean, 36.0),
                (x + 6.0 + lean, 36.0),
                (x + 7.0, 160.0),
            ],
            post,
            |u, _| {
                if u < 0.28 {
                    3
                } else if u > 0.72 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
        let mut p = Part::of(&s);
        p.poly_by(
            &[
                (x - 10.0, 168.0),
                (x - 9.0, 152.0),
                (x + 9.0, 152.0),
                (x + 10.0, 168.0),
            ],
            IRON,
            |u, v| {
                if v < 0.15 {
                    4
                } else if u > 0.7 {
                    1
                } else {
                    2
                }
            },
        );
        s.lay(&p);
    }
    let mut p = Part::of(&s);
    p.poly_by(
        &[
            (l - 8.0, 56.0),
            (r + 8.0, 56.0),
            (r + 8.0, 66.0),
            (l - 8.0, 66.0),
        ],
        post,
        |_, v| {
            if v < 0.25 {
                3
            } else if v > 0.75 {
                1
            } else {
                2
            }
        },
    );
    s.lay(&p);
    // Placa no meio.
    let mut p = Part::of(&s);
    p.poly(
        &[(111.0, 40.0), (129.0, 40.0), (129.0, 64.0), (111.0, 64.0)],
        GOLD,
        2,
    );
    p.inside();
    p.poly(
        &[(113.0, 42.0), (127.0, 42.0), (127.0, 62.0), (113.0, 62.0)],
        NIGHT,
        1,
    );
    kanji(&mut p, 114.0, 44.0, 1.0, GOLD, 3);
    s.lay(&p);
    // Trave de cima, curva, com telhado escuro.
    let curve = |x: f32| {
        let t = (x - 120.0) / (gap / 2.0 + 26.0);
        -t * t * 13.0
    };
    for (y0, y1, ramp) in [(26.0, 38.0, post), (16.0, 26.0, roof)] {
        let mut p = Part::of(&s);
        let (a, b) = (l - 25.0, r + 25.0);
        let mut points = Vec::new();
        for i in 0..=16 {
            let x = a + (b - a) * i as f32 / 16.0;
            points.push((x, y0 + curve(x)));
        }
        for i in (0..=16).rev() {
            let x = a + (b - a) * i as f32 / 16.0;
            points.push((x - (x - 120.0).signum() * 4.0, y1 + curve(x)));
        }
        p.poly(&points, ramp, 2);
        p.inside();
        for i in 0..(b - a) as i32 {
            let x = a + i as f32;
            p.px(x as i32, (y0 + curve(x) + 0.5) as i32, ramp, 4);
            p.px(x as i32, (y0 + curve(x) + 1.5) as i32, ramp, 3);
            p.px(x as i32, (y1 + curve(x) - 1.5) as i32, ramp, 1);
        }
        s.lay(&p);
    }
    // Corda grossa de palha com papéis.
    let mut p = Part::of(&s);
    let rope: Vec<Point> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            (l + 8.0 + (r - l - 16.0) * t, 68.0 + (t * PI).sin() * 12.0)
        })
        .collect();
    for pair in rope.windows(2) {
        p.limb(pair[0], 3.4, pair[1], 3.4, straw);
    }
    p.inside();
    for x in (l as i32..r as i32).step_by(6) {
        p.line((x as f32, 64.0), (x as f32 + 5.0, 84.0), straw, 1);
    }
    s.lay(&p);
    for t in [0.2_f32, 0.4, 0.6, 0.8] {
        let (x, y) = (l + 8.0 + (r - l - 16.0) * t, 71.0 + (t * PI).sin() * 12.0);
        let mut p = Part::of(&s);
        p.poly(
            &[
                (x - 3.0, y),
                (x + 3.0, y),
                (x + 5.0, y + 6.0),
                (x + 1.0, y + 7.0),
                (x + 4.0, y + 14.0),
                (x - 1.0, y + 14.0),
                (x - 4.0, y + 20.0),
                (x - 4.0, y + 7.0),
            ],
            paper,
            3,
        );
        s.lay(&p);
    }
    s.outlined(INK)
}

/// O ideograma de lâmina, 刃, em uma caixa de 12×16.
pub fn kanji(p: &mut Part, x: f32, y: f32, k: f32, ramp: Ramp, tone: usize) {
    let at = |a: f32, b: f32| (x + a * k, y + b * k);
    let r = 0.8 * k;
    let strokes: [&[Point]; 4] = [
        &[
            (1.0, 3.0),
            (10.5, 3.0),
            (10.0, 12.0),
            (8.0, 15.0),
            (6.5, 13.5),
        ],
        &[(5.6, 3.0), (4.8, 9.0), (1.0, 15.0)],
        &[(1.6, 7.0), (4.0, 9.5)],
        &[(1.0, 3.0), (2.0, 2.6)],
    ];
    for stroke in strokes {
        for pair in stroke.windows(2) {
            let (a, b) = (at(pair[0].0, pair[0].1), at(pair[1].0, pair[1].1));
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) * 2.0).ceil() as i32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                p.disc(
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
                    (r, r),
                    ramp,
                    tone,
                );
            }
        }
    }
}
