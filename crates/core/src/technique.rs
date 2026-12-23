use serde::{Deserialize, Serialize};

use crate::combat::{PostureHit, Shape};
use crate::data::{SwordDef, SwordId};
use crate::math::ticks;

/// As técnicas guardadas nas espadas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechniqueId {
    PassoCortante,
    Tremor,
    MilPontos,
    Crescente,
    Roseira,
    Investida,
}

/// Quantas estocadas têm os Mil Pontos, e de quantos em quantos passos.
const STABS: u32 = 8;
const STAB_EVERY: u32 = 4;
const STAB_WINDUP: u32 = 7;
pub const TREMOR_RADIUS: f32 = 48.0;
/// Duração da Roseira.
pub const THORNS_S: f32 = 1.0;
/// Quanto o Crescente voa antes de voltar, em pixels, no total e por passo.
pub const WAVE_RANGE: f32 = 120.0;
pub const WAVE_SPEED: f32 = 4.0;
pub const WAVE_RADIUS: f32 = 10.0;

impl TechniqueId {
    pub const ALL: [TechniqueId; 6] = [
        TechniqueId::PassoCortante,
        TechniqueId::Tremor,
        TechniqueId::MilPontos,
        TechniqueId::Crescente,
        TechniqueId::Roseira,
        TechniqueId::Investida,
    ];

    /// A técnica que mora em cada espada.
    pub fn of(sword: SwordId) -> TechniqueId {
        match sword {
            SwordId::VentoRaso => TechniqueId::PassoCortante,
            SwordId::QuebraMuro => TechniqueId::Tremor,
            SwordId::Agulha => TechniqueId::MilPontos,
            SwordId::LuaPartida => TechniqueId::Crescente,
            SwordId::EspinhoDaRainha => TechniqueId::Roseira,
            SwordId::Juramento => TechniqueId::Investida,
        }
    }

    pub fn sword(self) -> SwordId {
        SwordId::ALL
            .into_iter()
            .find(|s| TechniqueId::of(*s) == self)
            .expect("toda técnica tem espada")
    }

    pub(crate) fn power(self) -> f32 {
        match self {
            TechniqueId::PassoCortante => 1.6,
            TechniqueId::Tremor => 1.5,
            TechniqueId::MilPontos => 0.5,
            TechniqueId::Crescente => 1.4,
            TechniqueId::Investida => 2.0,
            TechniqueId::Roseira => 1.8,
        }
    }

    pub(crate) fn total(self) -> u32 {
        match self {
            TechniqueId::PassoCortante => ticks(0.35),
            TechniqueId::Tremor => ticks(0.60),
            TechniqueId::MilPontos => STAB_WINDUP + STABS * STAB_EVERY + ticks(0.15),
            TechniqueId::Crescente => ticks(0.45),
            TechniqueId::Roseira => ticks(THORNS_S),
            TechniqueId::Investida => ticks(0.50),
        }
    }

    /// Passos em que a preparação e o corte terminam.
    pub(crate) fn marks(self) -> (u32, u32) {
        match self {
            TechniqueId::MilPontos => (STAB_WINDUP, STAB_WINDUP + STABS * STAB_EVERY),
            _ => (
                (self.total() as f32 * 0.3) as u32,
                (self.total() as f32 * 0.6) as u32,
            ),
        }
    }

    /// Se neste passo do corte uma nova estocada começa e pode acertar os mesmos alvos.
    pub(crate) fn repeats(self, t: u32) -> bool {
        self == TechniqueId::MilPontos
            && t > STAB_WINDUP
            && (t - STAB_WINDUP - 1).is_multiple_of(STAB_EVERY)
    }

    /// Quanto o jogador avança durante o corte.
    pub(crate) fn dash(self) -> f32 {
        match self {
            TechniqueId::PassoCortante | TechniqueId::Investida => 72.0,
            _ => 0.0,
        }
    }

    /// Se nada fere o jogador até o fim do corte.
    pub(crate) fn protects(self) -> bool {
        self.dash() > 0.0
    }

    pub(crate) fn push(self) -> f32 {
        match self {
            TechniqueId::MilPontos => 1.0,
            TechniqueId::Investida => 0.0,
            _ => 8.0,
        }
    }

    pub(crate) fn posture(self, sword: &SwordDef) -> PostureHit {
        PostureHit::Points(match self {
            TechniqueId::Tremor => 60.0,
            TechniqueId::MilPontos => sword.posture,
            _ => sword.posture * 2.0,
        })
    }

    /// O alcance junto ao corpo, ou `None` se a técnica não corta de perto.
    pub(crate) fn shape(self) -> Option<Shape> {
        match self {
            TechniqueId::PassoCortante | TechniqueId::Investida => {
                Some(Shape::Thrust { reach: 18.0 })
            }
            TechniqueId::Tremor => Some(Shape::Arc {
                reach: TREMOR_RADIUS,
                cos: -1.1,
            }),
            TechniqueId::MilPontos => Some(Shape::Thrust { reach: 36.0 }),
            TechniqueId::Crescente | TechniqueId::Roseira => None,
        }
    }
}
