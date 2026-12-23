//! Fonte do jogo. A ordem dos caracteres está em `assets/sprites/font.txt`.

use crate::ink::Sheet;

pub const ORDER: &str = include_str!("../../../assets/sprites/font.txt");
const CELL_W: i32 = 8;
const CELL_H: i32 = 12;
const PER_ROW: usize = 16;

/// Letra sem acento: linha em que começa e desenho, com `/` entre as linhas.
fn shape(c: char) -> (i32, &'static str) {
    let tall = |s| (3, s);
    let low = |s| (5, s);
    match c {
        'A' => tall(".##./#..#/#..#/####/#..#/#..#/#..#"),
        'B' => tall("###./#..#/#..#/###./#..#/#..#/###."),
        'C' => tall(".###/#.../#.../#.../#.../#.../.###"),
        'D' => tall("###./#..#/#..#/#..#/#..#/#..#/###."),
        'E' => tall("####/#.../#.../###./#.../#.../####"),
        'F' => tall("####/#.../#.../###./#.../#.../#..."),
        'G' => tall(".###/#.../#.../#.##/#..#/#..#/.###"),
        'H' => tall("#..#/#..#/#..#/####/#..#/#..#/#..#"),
        'I' => tall("###/.#./.#./.#./.#./.#./###"),
        'J' => tall("..##/...#/...#/...#/...#/#..#/.##."),
        'K' => tall("#..#/#..#/#.#./##../#.#./#..#/#..#"),
        'L' => tall("#.../#.../#.../#.../#.../#.../####"),
        'M' => tall("#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#"),
        'N' => tall("#..#/##.#/##.#/#.##/#.##/#..#/#..#"),
        'O' => tall(".##./#..#/#..#/#..#/#..#/#..#/.##."),
        'P' => tall("###./#..#/#..#/###./#.../#.../#..."),
        'Q' => tall(".##./#..#/#..#/#..#/#..#/#.#./.#.#"),
        'R' => tall("###./#..#/#..#/###./#.#./#..#/#..#"),
        'S' => tall(".###/#.../#.../.##./...#/...#/###."),
        'T' => tall("#####/..#../..#../..#../..#../..#../..#.."),
        'U' => tall("#..#/#..#/#..#/#..#/#..#/#..#/.##."),
        'V' => tall("#...#/#...#/#...#/#...#/.#.#./.#.#./..#.."),
        'W' => tall("#...#/#...#/#...#/#.#.#/#.#.#/##.##/#...#"),
        'X' => tall("#..#/#..#/.##./.##./.##./#..#/#..#"),
        'Y' => tall("#...#/#...#/.#.#./..#../..#../..#../..#.."),
        'Z' => tall("####/...#/..#./.#../#.../#.../####"),
        'a' => low(".##./...#/.###/#..#/.###"),
        'b' => tall("#.../#.../###./#..#/#..#/#..#/###."),
        'c' => low(".##/#../#../#../.##"),
        'd' => tall("...#/...#/.###/#..#/#..#/#..#/.###"),
        'e' => low(".##./#..#/####/#.../.###"),
        'f' => tall(".##/#../###/#../#../#../#.."),
        'g' => low(".###/#..#/#..#/.###/...#/.##."),
        'h' => tall("#.../#.../###./#..#/#..#/#..#/#..#"),
        'i' => tall("#/./#/#/#/#/#"),
        'ı' => low("#/#/#/#/#"),
        'j' => tall(".#/../.#/.#/.#/.#/.#/#."),
        'k' => tall("#.../#.../#..#/#.#./##../#.#./#..#"),
        'l' => tall("#./#./#./#./#./#./.#"),
        'm' => low("####./#.#.#/#.#.#/#.#.#/#.#.#"),
        'n' => low("###./#..#/#..#/#..#/#..#"),
        'o' => low(".##./#..#/#..#/#..#/.##."),
        'p' => low("###./#..#/#..#/###./#.../#..."),
        'q' => low(".###/#..#/#..#/.###/...#/...#"),
        'r' => low("#.#/##./#../#../#.."),
        's' => low(".###/#.../.##./...#/###."),
        't' => tall(".#./.#./###/.#./.#./.#./..#"),
        'u' => low("#..#/#..#/#..#/#..#/.###"),
        'v' => low("#...#/#...#/.#.#./.#.#./..#.."),
        'w' => low("#...#/#.#.#/#.#.#/#.#.#/.#.#."),
        'x' => low("#..#/#..#/.##./#..#/#..#"),
        'y' => low("#..#/#..#/#..#/.###/...#/.##."),
        'z' => low("####/..#./.#../#.../####"),
        '0' => tall(".##./#..#/#..#/#..#/#..#/#..#/.##."),
        '1' => tall(".#./##./.#./.#./.#./.#./###"),
        '2' => tall(".##./#..#/...#/..#./.#../#.../####"),
        '3' => tall("###./...#/...#/.##./...#/...#/###."),
        '4' => tall("#..#/#..#/#..#/####/...#/...#/...#"),
        '5' => tall("####/#.../###./...#/...#/...#/###."),
        '6' => tall(".##./#.../#.../###./#..#/#..#/.##."),
        '7' => tall("####/...#/...#/..#./..#./.#../.#.."),
        '8' => tall(".##./#..#/#..#/.##./#..#/#..#/.##."),
        '9' => tall(".##./#..#/#..#/.###/...#/...#/.##."),
        '.' => (9, "#"),
        ',' => (9, ".#/#."),
        '!' => tall("#/#/#/#/#/./#"),
        '?' => tall(".##./#..#/...#/..#./.#../..../.#.."),
        ':' => (5, "#/././#"),
        ';' => (5, ".#/../../.#/#."),
        '-' => (7, "###"),
        '–' => (7, "#####"),
        '\'' => tall("#/#"),
        '"' => tall("#.#/#.#"),
        '(' => tall(".#/#./#./#./#./#./.#"),
        ')' => tall("#./.#/.#/.#/.#/.#/#."),
        '/' => tall("...#/...#/..#./..#./.#../.#../#..."),
        '+' => (5, "..#../..#../#####/..#../..#.."),
        '%' => tall("##..#/##.#./...#./..#../.#.../.#.##/#..##"),
        '×' => (6, "#.#/.#./#.#"),
        '…' => (9, "#.#.#"),
        '←' => (4, "..#../.#.../#####/.#.../..#.."),
        '→' => (4, "..#../...#./#####/...#./..#.."),
        '↑' => (4, "..#../.###./#.#.#/..#../..#.."),
        '↓' => (4, "..#../..#../#.#.#/.###./..#.."),
        _ => panic!("a fonte não tem '{c}'"),
    }
}

/// Letra de base e sinal de uma letra acentuada.
fn split(c: char) -> (char, Option<char>) {
    let (bases, marks) = ("AAAAEEIOOOUCaaaaeeiooouc", "´`^~´^´´^~´¸´`^~´^´´^~´¸");
    match "ÁÀÂÃÉÊÍÓÔÕÚÇáàâãéêíóôõúç".chars().position(|a| a == c) {
        Some(i) => {
            let base = bases.chars().nth(i).expect("uma base por letra");
            (if base == 'i' { 'ı' } else { base }, marks.chars().nth(i))
        }
        None => (c, None),
    }
}

fn mark(c: char) -> &'static str {
    match c {
        '´' => "..#/.#.",
        '`' => "#../.#.",
        '^' => ".#./#.#",
        '~' => ".#.#/#.#.",
        _ => "..#./.##.",
    }
}

fn width(art: &str) -> i32 {
    art.split('/').next().map_or(0, str::len) as i32
}

pub fn font() -> Sheet {
    let glyphs: Vec<char> = ORDER.chars().filter(|c| *c != '\n').collect();
    let rows = glyphs.len().div_ceil(PER_ROW);
    // As medidas de uma folha são sempre múltiplas de 16.
    let height = (rows * CELL_H as usize).next_multiple_of(16);
    let mut sheet = Sheet::new(PER_ROW * CELL_W as usize, height);
    for (i, &c) in glyphs.iter().enumerate() {
        let left = (i % PER_ROW) as i32 * CELL_W;
        let top = (i / PER_ROW) as i32 * CELL_H;
        let mut stamp = |art: &str, x: i32, y: i32| {
            for (dy, row) in art.split('/').enumerate() {
                for (dx, _) in row.chars().enumerate().filter(|(_, p)| *p == '#') {
                    sheet.dot(left + x + dx as i32, top + y + dy as i32, 0xffffff);
                }
            }
        };
        let (base, sign) = split(c);
        let (row, art) = shape(base);
        let sign = sign.map(|s| (s, mark(s)));
        let whole = width(art).max(sign.map_or(0, |(_, m)| width(m)));
        stamp(art, (whole - width(art)) / 2, row);
        if let Some((s, m)) = sign {
            let y = match s {
                '¸' => 10,
                _ if row == 3 => 0,
                _ => 2,
            };
            stamp(m, (whole - width(m) + 1) / 2, y);
        }
    }
    doubled(&sheet)
}

/// Dobra o tamanho arredondando os degraus, para as curvas das letras ficarem lisas.
pub fn doubled(small: &Sheet) -> Sheet {
    let mut big = Sheet::new(small.w * 2, small.h * 2);
    for y in 0..small.h as i32 {
        for x in 0..small.w as i32 {
            let p = small.get(x, y);
            let (up, down) = (small.get(x, y - 1), small.get(x, y + 1));
            let (left, right) = (small.get(x - 1, y), small.get(x + 1, y));
            let pick = |a, b, c, d| if a == b && a != c && b != d { a } else { p };
            big.put(x * 2, y * 2, pick(left, up, down, right));
            big.put(x * 2 + 1, y * 2, pick(up, right, left, down));
            big.put(x * 2, y * 2 + 1, pick(down, left, right, up));
            big.put(x * 2 + 1, y * 2 + 1, pick(right, down, up, left));
        }
    }
    big
}
