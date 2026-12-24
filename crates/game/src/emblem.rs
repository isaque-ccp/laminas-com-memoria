//! O símbolo e a cor de cada classe, pequenos o bastante para marcar uma skill ou um nome.

use laminas_core::data::ClassId;
use macroquad::prelude::*;

/// Cada `#` é um pixel.
fn art(class: ClassId) -> [&'static str; 7] {
    match class {
        // Uma katana na diagonal.
        ClassId::Ronin => [
            "......#", ".....##", "....##.", "#..##..", ".###...", "..##...", ".##.#..",
        ],
        // Um escudo.
        ClassId::Knight => [
            "#######", "###.###", "##...##", "###.###", ".##.##.", "..###..", "...#...",
        ],
        // Um machado.
        ClassId::Berserker => [
            "..##...", ".####..", "#####..", ".####..", "..###..", "....#..", ".....#.",
        ],
        // Uma adaga de ponta para baixo.
        ClassId::Assassin => [
            "...#...", "...#...", ".#####.", "..###..", "..###..", "..###..", "...#...",
        ],
        // Uma flecha.
        ClassId::Archer => [
            "...####", ".....##", "....#.#", "...#..#", "#.#....", ".#.....", "#.#....",
        ],
        // Uma estrela.
        ClassId::Mage => [
            "...#...", "...#...", "..###..", "#######", "..###..", "..#.#..", ".#...#.",
        ],
        // Um punho fechado.
        ClassId::Monk => [
            ".#.#.#.", "#######", "#######", "##.....", "######.", ".#####.", "..###..",
        ],
    }
}

pub fn color(class: ClassId) -> Color {
    let (r, g, b) = match class {
        ClassId::Ronin => (0.92, 0.40, 0.46),
        ClassId::Knight => (0.56, 0.74, 0.98),
        ClassId::Berserker => (0.96, 0.58, 0.26),
        ClassId::Assassin => (0.74, 0.54, 0.96),
        ClassId::Archer => (0.52, 0.84, 0.46),
        ClassId::Mage => (0.42, 0.86, 0.90),
        ClassId::Monk => (0.98, 0.82, 0.40),
    };
    Color::new(r, g, b, 1.0)
}

/// Desenha o símbolo com o canto em (`x`, `y`).
pub fn draw(class: ClassId, x: f32, y: f32, color: Color) {
    for (row, line) in art(class).into_iter().enumerate() {
        for (col, pixel) in line.bytes().enumerate() {
            if pixel == b'#' {
                draw_rectangle(x + col as f32, y + row as f32, 1.0, 1.0, color);
            }
        }
    }
}
