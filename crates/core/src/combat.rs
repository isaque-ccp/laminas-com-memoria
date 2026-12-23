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
        * if d.crit { 2.0 } else { 1.0 };
    total.round() as i32
}

/// Se um corte em arco, de 60° para cada lado de `dir`, alcança um corpo de raio `size`.
pub fn arc_reaches(from: Vec2, dir: Vec2, reach: f32, target: Vec2, size: f32) -> bool {
    let to = target - from;
    let distance = to.length();
    if distance <= size {
        return true;
    }
    distance <= reach + size && to.normalized().dot(dir) >= 0.5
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
