//! O que o jogador já viu do mapa.

use crate::map::{Map, TILE, tile_of};
use crate::math::Vec2;

/// Lado de cada retalho do mapa, em blocos. Um retalho é visto inteiro ou não é visto.
pub const PATCH: usize = 2;
/// Até onde se enxerga, em blocos: quase a tela inteira.
const REACH: (f32, f32) = (10.0, 6.5);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    w: usize,
    h: usize,
    cells: Vec<bool>,
    /// Os retalhos onde dá para chegar a pé. Só eles contam para a porcentagem.
    walkable: Vec<bool>,
}

impl Seen {
    pub fn new(map: &Map) -> Self {
        let (w, h) = (map.w.div_ceil(PATCH), map.h.div_ceil(PATCH));
        let mut open = map.clone();
        open.open_all();
        let mut walkable = vec![false; w * h];
        let start = map.origin();
        for (i, _) in open.flood(start).iter().enumerate().filter(|(_, s)| **s) {
            walkable[i / map.w / PATCH * w + i % map.w / PATCH] = true;
        }
        Seen {
            w,
            h,
            cells: vec![false; w * h],
            walkable,
        }
    }

    /// Revela o que se vê deste ponto.
    pub fn look(&mut self, from: Vec2) {
        let (x, y) = (from.x / TILE, from.y / TILE);
        let side = PATCH as f32;
        let span = |at: f32, reach: f32, most: usize| {
            let first = ((at - reach) / side).floor().max(0.0) as usize;
            let last = ((at + reach) / side).ceil().max(0.0) as usize;
            first..last.min(most)
        };
        for row in span(y, REACH.1, self.h) {
            for col in span(x, REACH.0, self.w) {
                let dx = ((col as f32 + 0.5) * side - x) / REACH.0;
                let dy = ((row as f32 + 0.5) * side - y) / REACH.1;
                if dx * dx + dy * dy <= 1.0 {
                    self.cells[row * self.w + col] = true;
                }
            }
        }
    }

    /// Quantos retalhos o mapa tem de largura e de altura.
    pub fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    /// Se este retalho já foi visto. Fora do mapa, nunca.
    pub fn patch(&self, col: i32, row: i32) -> bool {
        let inside = col >= 0 && row >= 0 && (col as usize) < self.w && (row as usize) < self.h;
        inside && self.cells[row as usize * self.w + col as usize]
    }

    /// Se este ponto do mundo já foi visto.
    pub fn at(&self, p: Vec2) -> bool {
        let (x, y) = tile_of(p);
        let side = PATCH as i32;
        self.patch(x.div_euclid(side), y.div_euclid(side))
    }

    /// Quanto do mundo já foi visto, de 0 a 1.
    pub fn share(&self) -> f32 {
        let ground = || self.walkable.iter().zip(&self.cells).filter(|(w, _)| **w);
        let seen = ground().filter(|(_, seen)| **seen).count();
        seen as f32 / ground().count().max(1) as f32
    }

    /// Uma linha de texto por linha do mapa, com quatro retalhos em cada letra.
    pub(crate) fn rows(&self) -> Vec<String> {
        let digit = |four: &[bool]| {
            let bits = (0..4).fold(0, |n, i| n * 2 + u32::from(four.get(i) == Some(&true)));
            char::from_digit(bits, 16).unwrap_or('0')
        };
        let line = |row: &[bool]| row.chunks(4).map(digit).collect();
        self.cells.chunks(self.w).map(line).collect()
    }

    /// Recebe o que foi guardado. O que não couber, porque o mapa mudou, é ignorado.
    pub(crate) fn restore(&mut self, rows: &[String]) {
        for (line, row) in rows.iter().zip(self.cells.chunks_mut(self.w)) {
            for (letter, four) in line.chars().zip(row.chunks_mut(4)) {
                let bits = letter.to_digit(16).unwrap_or(0);
                for (i, cell) in four.iter_mut().enumerate() {
                    *cell |= bits >> (3 - i) & 1 == 1;
                }
            }
        }
    }
}
