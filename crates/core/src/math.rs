use std::ops::{Add, AddAssign, Mul, Sub};

/// Passos do jogo por segundo.
pub const TICK_RATE: f32 = 60.0;

/// Converte segundos em passos do jogo.
pub fn ticks(seconds: f32) -> u32 {
    (seconds * TICK_RATE).round() as u32
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl Vec2 {
    pub const ZERO: Vec2 = vec2(0.0, 0.0);

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    /// Gira `angle` radianos, no sentido do relógio na tela.
    pub fn turned(self, angle: f32) -> Vec2 {
        let (sin, cos) = angle.sin_cos();
        vec2(self.x * cos - self.y * sin, self.x * sin + self.y * cos)
    }

    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// Mesma direção com tamanho 1, ou zero se não houver direção.
    pub fn normalized(self) -> Vec2 {
        let len = self.length();
        if len > 0.0001 {
            self * (1.0 / len)
        } else {
            Vec2::ZERO
        }
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        vec2(self.x + o.x, self.y + o.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        vec2(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        vec2(self.x * k, self.y * k)
    }
}

/// Oito direções. O eixo `y` cresce para baixo, como na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir8 {
    Right,
    DownRight,
    Down,
    DownLeft,
    Left,
    UpLeft,
    Up,
    UpRight,
}

impl Dir8 {
    const ALL: [Dir8; 8] = [
        Dir8::Right,
        Dir8::DownRight,
        Dir8::Down,
        Dir8::DownLeft,
        Dir8::Left,
        Dir8::UpLeft,
        Dir8::Up,
        Dir8::UpRight,
    ];

    /// A direção mais próxima de `v`, ou `None` se `v` for zero.
    pub fn from_vec(v: Vec2) -> Option<Dir8> {
        if v.length() < 0.0001 {
            return None;
        }
        let eighth = (v.y.atan2(v.x) / std::f32::consts::FRAC_PI_4).round() as i32;
        Some(Self::ALL[eighth.rem_euclid(8) as usize])
    }

    pub fn vec(self) -> Vec2 {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match self {
            Dir8::Right => vec2(1.0, 0.0),
            Dir8::DownRight => vec2(D, D),
            Dir8::Down => vec2(0.0, 1.0),
            Dir8::DownLeft => vec2(-D, D),
            Dir8::Left => vec2(-1.0, 0.0),
            Dir8::UpLeft => vec2(-D, -D),
            Dir8::Up => vec2(0.0, -1.0),
            Dir8::UpRight => vec2(D, -D),
        }
    }
}

/// Sorteios que se repetem com a mesma semente.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        // Espalha sementes vizinhas e evita o zero, de onde o sorteio não sairia.
        Rng(seed.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub(crate) fn state(&self) -> std::num::NonZeroU64 {
        self.0.try_into().expect("o sorteio nunca passa por zero")
    }

    pub(crate) fn resume(state: std::num::NonZeroU64) -> Self {
        Self(state.get())
    }

    /// Um sorteio à parte, que parte de onde este está e não o desloca.
    pub(crate) fn aside(&self) -> Rng {
        Rng::new(self.0)
    }

    /// Um número de 0 a `n - 1`.
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_seed() >> 32) as usize) % n
    }

    /// Uma semente não nula para um sorteio independente.
    pub(crate) fn next_seed(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}
