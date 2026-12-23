//! Golpes pesados que saem no meio de um combo.

use crate::combat::Shape;
use crate::data::SwordKind;
use crate::math::Vec2;

/// De quantos em quantos passos sai cada estocada da Trinca.
const STAB_EVERY: u32 = 3;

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
        }
    }

    pub(crate) fn push(self) -> f32 {
        match self {
            Branch::Draw => 22.0,
            Branch::Triple => 3.0,
            Branch::Shoulder | Branch::Leap => 14.0,
            Branch::Spin | Branch::Retreat => 10.0,
        }
    }

    /// Multiplica a postura que a espada tira.
    pub(crate) fn posture(self) -> f32 {
        match self {
            Branch::Shoulder => 2.5,
            Branch::Triple => 1.0,
            _ => 2.0,
        }
    }

    /// Duração, em vezes a do golpe leve.
    pub(crate) fn time(self) -> f32 {
        match self {
            Branch::Draw => 1.0,
            Branch::Shoulder => 0.8,
            Branch::Spin | Branch::Leap | Branch::Retreat => 1.5,
            Branch::Triple => 2.0,
        }
    }

    /// Quanto o jogador anda na preparação e no corte.
    pub(crate) fn advance(self, dir: Vec2) -> [Vec2; 2] {
        match self {
            Branch::Draw | Branch::Spin | Branch::Triple => [dir * 6.0, Vec2::ZERO],
            Branch::Shoulder => [Vec2::ZERO, dir * 18.0],
            Branch::Leap => [dir * 30.0, Vec2::ZERO],
            Branch::Retreat => [Vec2::ZERO, dir * -26.0],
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
        }
    }

    /// Se uma nova estocada começa a `since` passos do início do corte.
    pub(crate) fn repeats(self, since: u32) -> bool {
        self == Branch::Triple && since.is_multiple_of(STAB_EVERY)
    }
}
