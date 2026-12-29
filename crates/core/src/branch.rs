//! Golpes pesados que saem no meio de um combo.

use crate::combat::Shape;
use crate::data::SwordKind;
use crate::math::Vec2;

/// De quantos em quantos passos sai cada estocada da Trinca.
const STAB_EVERY: u32 = 3;
/// Até onde vai a onda do cajado, a partir de quem a solta.
pub const NOVA_RADIUS: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    /// Katana: um saque rápido que empurra longe.
    Draw,
    /// Katana: um giro em toda a volta.
    Spin,
    /// Montante: uma ombrada que interrompe.
    Shoulder,
    /// Montante: um salto com a lâmina à frente.
    Leap,
    /// Rapieira: uma estocada longa que recua.
    Retreat,
    /// Rapieira: três estocadas seguidas.
    Triple,
    /// Lança: uma varrida larga que afasta quem cerca.
    Sweep,
    /// Lança: uma corrida que atravessa tudo na linha.
    Skewer,
    /// Arco: um chute que afasta.
    Kick,
    /// Arco: três flechas em leque.
    Fan,
    /// Cajado: um orbe que fica parado, girando.
    Orbit,
    /// Cajado: uma onda em volta.
    Nova,
    /// Adagas: um salto por cima do alvo, que cai atrás dele.
    Vault,
    /// Adagas: um giro com as duas.
    Whirl,
    /// Bastão: um salto com a vara, que cai batendo.
    PoleVault,
    /// Bastão: um giro que acerta várias vezes e segura quem cerca.
    Windmill,
    /// Punhos: uma joelhada que avança.
    Knee,
    /// Punhos: quatro socos seguidos.
    Flurry,
}

impl Branch {
    /// O golpe que sai depois de `lights` golpes leves.
    pub(crate) fn of(kind: SwordKind, lights: u8) -> Option<Branch> {
        Some(match (kind, lights) {
            (SwordKind::Katana, 1) => Branch::Draw,
            (SwordKind::Katana, 2) => Branch::Spin,
            (SwordKind::Greatsword, 1) => Branch::Shoulder,
            (SwordKind::Greatsword, 2) => Branch::Leap,
            (SwordKind::Rapier, 1) => Branch::Retreat,
            (SwordKind::Rapier, 2) => Branch::Triple,
            (SwordKind::Lance, 1) => Branch::Sweep,
            (SwordKind::Lance, 2) => Branch::Skewer,
            (SwordKind::Bow, 1) => Branch::Kick,
            (SwordKind::Bow, 2) => Branch::Fan,
            (SwordKind::Staff, 1) => Branch::Orbit,
            (SwordKind::Staff, 2) => Branch::Nova,
            (SwordKind::Daggers, 1) => Branch::Vault,
            (SwordKind::Daggers, 2) => Branch::Whirl,
            (SwordKind::Pole, 1) => Branch::PoleVault,
            (SwordKind::Pole, 2) => Branch::Windmill,
            (SwordKind::Fists, 1) => Branch::Knee,
            (SwordKind::Fists, 2) => Branch::Flurry,
            _ => return None,
        })
    }

    pub(crate) fn power(self) -> f32 {
        match self {
            Branch::Draw => 1.6,
            Branch::Spin => 2.0,
            Branch::Shoulder => 1.2,
            Branch::Leap => 2.1,
            Branch::Retreat => 1.5,
            Branch::Triple => 0.8,
            Branch::Sweep => 1.4,
            Branch::Skewer => 1.9,
            Branch::Kick => 1.2,
            // Um alvo só leva uma das três.
            Branch::Fan => 1.6,
            // De cada vez que o orbe parado acerta.
            Branch::Orbit => 0.5,
            Branch::Nova => 1.6,
            Branch::Vault => 1.8,
            // De cada lâmina.
            Branch::Whirl => 1.0,
            Branch::PoleVault => 2.3,
            // De cada volta.
            Branch::Windmill => 0.8,
            Branch::Knee => 1.5,
            // De cada soco.
            Branch::Flurry => 0.5,
        }
    }

    pub(crate) fn push(self) -> f32 {
        match self {
            Branch::Draw => 22.0,
            Branch::Sweep => 24.0,
            Branch::Triple => 3.0,
            Branch::Shoulder | Branch::Leap => 14.0,
            Branch::Spin | Branch::Retreat | Branch::Skewer => 10.0,
            Branch::Kick => 30.0,
            Branch::Fan => 6.0,
            Branch::Orbit => 2.0,
            Branch::Nova => 20.0,
            Branch::Vault | Branch::Windmill => 0.0,
            Branch::Flurry => 1.0,
            Branch::Whirl => 5.0,
            Branch::PoleVault => 16.0,
            Branch::Knee => 12.0,
        }
    }

    /// Multiplica a postura que a espada tira.
    pub(crate) fn posture(self) -> f32 {
        match self {
            Branch::Shoulder | Branch::Knee => 2.5,
            Branch::Triple | Branch::Whirl | Branch::Windmill => 1.0,
            Branch::Flurry => 0.5,
            Branch::Orbit => 0.5,
            _ => 2.0,
        }
    }

    /// Duração, em vezes a do golpe leve.
    pub(crate) fn time(self) -> f32 {
        match self {
            Branch::Draw | Branch::Kick => 1.0,
            Branch::Shoulder => 0.8,
            Branch::Sweep | Branch::Fan | Branch::Orbit => 1.2,
            Branch::Spin | Branch::Leap | Branch::Retreat | Branch::Skewer | Branch::Nova => 1.5,
            Branch::Triple => 2.0,
            Branch::Vault | Branch::Whirl => 2.0,
            Branch::PoleVault => 1.6,
            Branch::Windmill => 2.0,
            Branch::Knee => 1.4,
            Branch::Flurry => 2.4,
        }
    }

    /// Quanto o jogador anda na preparação e no corte.
    pub(crate) fn advance(self, dir: Vec2) -> [Vec2; 2] {
        match self {
            Branch::Draw | Branch::Spin | Branch::Triple | Branch::Sweep => [dir * 6.0, Vec2::ZERO],
            Branch::Shoulder => [Vec2::ZERO, dir * 18.0],
            Branch::Leap => [dir * 30.0, Vec2::ZERO],
            Branch::Retreat => [Vec2::ZERO, dir * -26.0],
            Branch::Skewer => [Vec2::ZERO, dir * 40.0],
            Branch::Kick => [dir * 6.0, Vec2::ZERO],
            // O salto das adagas é mirado em `aim_branch`.
            Branch::Vault => [Vec2::ZERO, dir * 36.0],
            Branch::PoleVault => [dir * 44.0, Vec2::ZERO],
            Branch::Knee => [Vec2::ZERO, dir * 30.0],
            Branch::Flurry => [dir * 6.0, Vec2::ZERO],
            Branch::Fan | Branch::Orbit | Branch::Nova | Branch::Whirl | Branch::Windmill => {
                [Vec2::ZERO; 2]
            }
        }
    }

    pub(crate) fn shape(self, reach: f32) -> Shape {
        match self {
            Branch::Draw => Shape::Arc {
                reach: reach + 6.0,
                cos: 0.5,
            },
            Branch::Spin => Shape::Arc {
                reach: reach + 6.0,
                cos: -1.1,
            },
            Branch::Shoulder => Shape::Arc {
                reach: 18.0,
                cos: 0.2,
            },
            Branch::Leap => Shape::Arc {
                reach: reach + 6.0,
                cos: 0.3,
            },
            Branch::Retreat => Shape::Thrust { reach: 48.0 },
            Branch::Triple => Shape::Thrust { reach: reach + 4.0 },
            Branch::Sweep => Shape::Arc {
                reach: reach - 4.0,
                cos: -0.3,
            },
            Branch::Skewer => Shape::Thrust { reach },
            Branch::Kick => Shape::Arc {
                reach: reach + 4.0,
                cos: 0.3,
            },
            Branch::Nova => Shape::Arc {
                reach: NOVA_RADIUS,
                cos: -1.1,
            },
            Branch::Vault | Branch::Whirl => Shape::Arc {
                reach: reach + 6.0,
                cos: -1.1,
            },
            Branch::PoleVault | Branch::Windmill => Shape::Arc { reach, cos: -1.1 },
            Branch::Knee => Shape::Arc {
                reach: reach + 4.0,
                cos: 0.2,
            },
            Branch::Flurry => Shape::Arc {
                reach: reach + 2.0,
                cos: 0.3,
            },
            // Saem como disparos: não cortam de perto.
            Branch::Fan | Branch::Orbit => Shape::Thrust { reach: 0.0 },
        }
    }

    /// Se uma nova estocada começa a `since` passos do início do corte.
    pub(crate) fn repeats(self, since: u32) -> bool {
        match self {
            Branch::Triple => since.is_multiple_of(STAB_EVERY),
            Branch::Whirl => since == 6,
            Branch::Windmill => since > 0 && since.is_multiple_of(5) && since <= 10,
            Branch::Flurry => since > 0 && since.is_multiple_of(2) && since <= 6,
            _ => false,
        }
    }
}
