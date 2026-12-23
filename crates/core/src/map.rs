use crate::math::{Vec2, vec2};

/// Lado de um bloco, em pixels.
pub const TILE: f32 = 16.0;

/// Blocos do mundo, sólidos ou livres.
#[derive(Clone, Debug)]
pub struct Map {
    pub w: usize,
    pub h: usize,
    solid: Vec<bool>,
}

impl Map {
    /// Sala vazia cercada por um bloco de parede.
    pub fn room(w: usize, h: usize) -> Self {
        let solid = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                x == 0 || y == 0 || x == w - 1 || y == h - 1
            })
            .collect();
        Map { w, h, solid }
    }

    /// Fora do mapa tudo é sólido.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return true;
        }
        self.solid[y as usize * self.w + x as usize]
    }

    /// Se o bloco sob um ponto do mundo é sólido.
    pub fn solid_at(&self, p: Vec2) -> bool {
        self.solid((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
    }

    pub fn center(&self) -> Vec2 {
        vec2(self.w as f32 * TILE / 2.0, self.h as f32 * TILE / 2.0)
    }

    fn blocked(&self, pos: Vec2, half: Vec2) -> bool {
        // Encostar na borda de um bloco não é entrar nele.
        const EDGE: f32 = 0.001;
        let first = |v: f32| ((v + EDGE) / TILE).floor() as i32;
        let last = |v: f32| ((v - EDGE) / TILE).floor() as i32;
        (first(pos.y - half.y)..=last(pos.y + half.y))
            .any(|y| (first(pos.x - half.x)..=last(pos.x + half.x)).any(|x| self.solid(x, y)))
    }

    /// Move um corpo de meia-medida `half`, um eixo por vez, encostando nas paredes.
    pub fn slide(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        // Avanços longos vão aos poucos, para não pular por cima de uma parede.
        let pieces = (delta.length() / (TILE / 2.0)).ceil().max(1.0);
        let piece = delta * (1.0 / pieces);
        (0..pieces as u32).fold(pos, |p, _| self.slide_piece(p, half, piece))
    }

    fn slide_piece(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        let mut p = pos;
        p.x += delta.x;
        if self.blocked(p, half) {
            p.x = snap(pos.x, half.x, delta.x);
        }
        p.y += delta.y;
        if self.blocked(p, half) {
            p.y = snap(pos.y, half.y, delta.y);
        }
        p
    }
}

/// Encosta o corpo na borda do bloco em que ele já está. Vale para passos menores que um bloco.
fn snap(from: f32, half: f32, delta: f32) -> f32 {
    if delta > 0.0 {
        ((from + half - 0.001) / TILE).floor() * TILE + TILE - half
    } else {
        ((from - half + 0.001) / TILE).floor() * TILE + half
    }
}
