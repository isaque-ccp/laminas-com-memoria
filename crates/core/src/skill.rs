use serde::{Deserialize, Serialize};

use crate::combat::{PostureHit, Shape};
use crate::data::{ClassId, SwordDef, SwordId};
use crate::math::ticks;
use crate::modifier::ModDef;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SkillId {
    PassoCortante,
    Tremor,
    MilPontos,
    Crescente,
    Roseira,
    Investida,
    MareRubra,
    SerpenteViva,
    Roda,
    Risco,
    Badalada,
    Desafio,
    Machadada,
    LaminaRubra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Tag {
    Blow,
    Area,
    Shot,
    Motion,
    Posture,
    Blood,
    Guard,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillDef {
    pub id: SkillId,
    pub name: String,
    pub text: String,
    pub tags: Vec<Tag>,
    /// Quantos golpes leves cada acerto vale.
    pub power: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillBook {
    pub skills: Vec<SkillDef>,
    pub mods: Vec<ModDef>,
}

pub const RODA_RADIUS: f32 = 34.0;
pub const RISCO_RANGE: f32 = 150.0;
pub const RISCO_RADIUS: f32 = 4.0;
pub const RISCO_SPEED: f32 = 5.0;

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
/// Quanto a Maré Rubra corre, no total e por passo, e o tamanho dela: metade da largura e da
/// espessura.
pub const TIDE_RANGE: f32 = 110.0;
pub const TIDE_SPEED: f32 = 3.6;
pub const TIDE_HALF: f32 = 28.0;
pub const TIDE_DEPTH: f32 = 8.0;
/// Parte do dano que a Maré Rubra devolve em vida, e o máximo por uso, em parte da vida máxima.
pub(crate) const TIDE_DRINK: f32 = 0.20;
pub(crate) const TIDE_MOST: f32 = 0.15;

/// Quanto a Presa viva corre, no total e por passo, o tamanho dela e quantas vezes morde.
pub const SERPENT_RANGE: f32 = 420.0;
pub const SERPENT_SPEED: f32 = 3.6;
pub const SERPENT_RADIUS: f32 = 7.0;
pub const SERPENT_BITES: u8 = 3;

impl SkillId {
    pub const ALL: [SkillId; 14] = [
        SkillId::PassoCortante,
        SkillId::Tremor,
        SkillId::MilPontos,
        SkillId::Crescente,
        SkillId::Roseira,
        SkillId::Investida,
        SkillId::MareRubra,
        SkillId::SerpenteViva,
        SkillId::Roda,
        SkillId::Risco,
        SkillId::Badalada,
        SkillId::Desafio,
        SkillId::Machadada,
        SkillId::LaminaRubra,
    ];

    pub fn of_class(class: ClassId) -> [SkillId; 2] {
        match class {
            ClassId::Ronin => [Self::Roda, Self::Risco],
            ClassId::Knight => [Self::Badalada, Self::Desafio],
            ClassId::Berserker => [Self::Machadada, Self::LaminaRubra],
        }
    }

    pub fn class(self) -> Option<ClassId> {
        ClassId::ALL
            .into_iter()
            .find(|&c| Self::of_class(c).contains(&self))
    }

    /// A técnica que mora em cada espada. As armas de um reino dividem a do chefe dele.
    pub fn taught_by(sword: SwordId) -> SkillId {
        match sword {
            SwordId::VentoRaso => SkillId::PassoCortante,
            SwordId::QuebraMuro => SkillId::Tremor,
            SwordId::Agulha => SkillId::MilPontos,
            SwordId::LuaPartida => SkillId::Crescente,
            SwordId::EspinhoDaRainha => SkillId::Roseira,
            SwordId::Juramento
            | SwordId::FioDaForja
            | SwordId::Aticador
            | SwordId::LancaDoPortao => SkillId::Investida,
            SwordId::UltimaGota
            | SwordId::Podadeira
            | SwordId::FerraoRubro
            | SwordId::HasteCarmesim => SkillId::MareRubra,
            SwordId::Presa | SwordId::LinguaBifida | SwordId::Mandibula | SwordId::CaudaLonga => {
                SkillId::SerpenteViva
            }
        }
    }

    /// A arma que dá a cor a uma skill universal.
    pub fn sword(self) -> Option<SwordId> {
        SwordId::ALL
            .into_iter()
            .find(|s| SkillId::taught_by(*s) == self)
    }

    pub(crate) fn total(self) -> u32 {
        match self {
            SkillId::PassoCortante => ticks(0.35),
            SkillId::Tremor => ticks(0.60),
            SkillId::MilPontos => STAB_WINDUP + STABS * STAB_EVERY + ticks(0.15),
            SkillId::Crescente | SkillId::SerpenteViva => ticks(0.45),
            SkillId::Roseira => ticks(THORNS_S),
            SkillId::Investida | SkillId::MareRubra => ticks(0.50),
            Self::Roda | Self::Risco => ticks(0.40),
            Self::Badalada | Self::Desafio | Self::Machadada | Self::LaminaRubra => ticks(0.50),
        }
    }

    /// Passos em que a preparação e o corte terminam.
    pub(crate) fn marks(self) -> (u32, u32) {
        match self {
            SkillId::MilPontos => (STAB_WINDUP, STAB_WINDUP + STABS * STAB_EVERY),
            _ => (
                (self.total() as f32 * 0.3) as u32,
                (self.total() as f32 * 0.6) as u32,
            ),
        }
    }

    /// Se neste passo do corte uma nova estocada começa e pode acertar os mesmos alvos.
    pub(crate) fn repeats(self, t: u32) -> bool {
        self == SkillId::MilPontos
            && t > STAB_WINDUP
            && (t - STAB_WINDUP - 1).is_multiple_of(STAB_EVERY)
    }

    /// Quanto o jogador avança durante o corte.
    pub(crate) fn dash(self) -> f32 {
        match self {
            SkillId::PassoCortante | SkillId::Investida => 72.0,
            _ => 0.0,
        }
    }

    /// Se nada fere o jogador até o fim do corte.
    pub(crate) fn protects(self) -> bool {
        self.dash() > 0.0
    }

    pub(crate) fn push(self) -> f32 {
        match self {
            SkillId::MilPontos => 1.0,
            SkillId::SerpenteViva => 2.0,
            SkillId::Investida => 0.0,
            _ => 8.0,
        }
    }

    pub(crate) fn posture(self, sword: &SwordDef) -> PostureHit {
        PostureHit::Points(match self {
            SkillId::Tremor => 60.0,
            SkillId::MilPontos => sword.posture,
            _ => sword.posture * 2.0,
        })
    }

    /// O alcance junto ao corpo, ou `None` se a técnica não corta de perto.
    pub(crate) fn shape(self) -> Option<Shape> {
        match self {
            SkillId::PassoCortante | SkillId::Investida => Some(Shape::Thrust { reach: 18.0 }),
            Self::Roda => Some(Shape::Arc {
                reach: RODA_RADIUS,
                cos: -1.1,
            }),
            Self::Risco => None,
            Self::Badalada | Self::Desafio | Self::Machadada | Self::LaminaRubra => {
                Some(Shape::Arc {
                    reach: 32.0,
                    cos: 0.0,
                })
            }
            SkillId::Tremor => Some(Shape::Arc {
                reach: TREMOR_RADIUS,
                cos: -1.1,
            }),
            SkillId::MilPontos => Some(Shape::Thrust { reach: 36.0 }),
            SkillId::Crescente | SkillId::Roseira | SkillId::MareRubra | SkillId::SerpenteViva => {
                None
            }
        }
    }
}
