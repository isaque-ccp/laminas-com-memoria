use crate::math::Vec2;

/// Tudo o que entra na conta do dano de um golpe.
#[derive(Clone, Copy, Debug)]
pub struct DamageInput {
    pub base: f32,
    /// Multiplicador do golpe: leve, terceiro do combo, pesado ou técnica.
    pub mv: f32,
    pub level: u32,
    pub strength: u32,
    pub sword_level: u32,
    pub class_mult: f32,
    pub posture_broken: bool,
    pub crit: bool,
    /// O que o Dano do crítico soma ao dobro.
    pub cruel: f32,
}

pub fn damage(d: &DamageInput) -> i32 {
    let growth = |per_level: f32, levels: u32| 1.0 + per_level * levels as f32;
    let total = d.base
        * d.mv
        * growth(0.08, d.level - 1)
        * growth(0.04, d.strength)
        * growth(0.06, d.sword_level - 1)
        * d.class_mult
        * if d.posture_broken { 1.5 } else { 1.0 }
        * if d.crit { 2.0 + d.cruel } else { 1.0 };
    total.round() as i32
}

/// A área que um golpe alcança, a partir de quem ataca.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Tudo a até `reach`, dentro do ângulo cujo cosseno é `cos` para cada lado.
    Arc { reach: f32, cos: f32 },
    /// Uma linha reta e estreita.
    Thrust { reach: f32 },
}

/// Metade da largura de uma estocada.
const THRUST_HALF: f32 = 4.0;

impl Shape {
    /// O mesmo desenho, alcançando `times` vezes mais longe.
    pub(crate) fn grown(self, times: f32) -> Shape {
        match self {
            Shape::Arc { reach, cos } => Shape::Arc {
                reach: reach * times,
                cos,
            },
            Shape::Thrust { reach } => Shape::Thrust {
                reach: reach * times,
            },
        }
    }

    /// Se o golpe virado para `dir` alcança um corpo de raio `size`.
    pub fn reaches(self, from: Vec2, dir: Vec2, target: Vec2, size: f32) -> bool {
        let to = target - from;
        let distance = to.length();
        if distance <= size {
            return true;
        }
        match self {
            Shape::Arc { reach, cos } => {
                distance <= reach + size && to.normalized().dot(dir) >= cos
            }
            Shape::Thrust { reach } => {
                let ahead = to.dot(dir);
                let aside = (to - dir * ahead).length();
                ahead > 0.0 && ahead <= reach + size && aside <= THRUST_HALF + size
            }
        }
    }
}

/// Quanto um golpe abala a postura do alvo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PostureHit {
    Points(f32),
    /// Uma parte da postura máxima.
    Fraction(f32),
    /// Zera a postura de inimigos comuns e tira 40% da do Mestre.
    Break,
}

/// Empurrão que perde força a cada passo e percorre `distance` no total.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Push(Vec2);

impl Push {
    const KEEP: f32 = 0.8;

    pub fn new(dir: Vec2, distance: f32) -> Self {
        Push(dir * (distance * (1.0 - Self::KEEP)))
    }

    /// O deslocamento deste passo.
    pub fn advance(&mut self) -> Vec2 {
        let now = self.0;
        self.0 = if now.length() < 0.05 {
            Vec2::ZERO
        } else {
            now * Self::KEEP
        };
        now
    }
}
