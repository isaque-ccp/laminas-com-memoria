use crate::math::Vec2;

/// Comandos do jogador em um passo.
///
/// `light`, `skills`, `flasks`, `dodge`, `swap` e `interact` valem só no passo em que
/// o botão desce. `heavy`, `guard` e `interact_held` ficam verdadeiros enquanto segurados.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub mv: Vec2,
    pub light: bool,
    pub heavy: bool,
    pub skills: [bool; 3],
    pub flasks: [bool; 2],
    pub dodge: bool,
    pub guard: bool,
    pub swap: bool,
    pub interact: bool,
    pub interact_held: bool,
}
