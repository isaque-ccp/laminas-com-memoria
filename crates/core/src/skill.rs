use serde::{Deserialize, Serialize};

use crate::ailment::Theme;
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
    Kunai,
    PassoSombrio,
    ChuvaDeFlechas,
    TiroRecuado,
    BolaDeFogo,
    PrisaoDeGelo,
    PalmaDeVento,
    CemPunhos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Tag {
    Blow,
    Area,
    Shot,
    Motion,
    Posture,
    Blood,
    Guard,
    Ambush,
    Elemental,
}

impl Tag {
    pub const ALL: [Tag; 9] = [
        Tag::Blow,
        Tag::Area,
        Tag::Shot,
        Tag::Motion,
        Tag::Posture,
        Tag::Blood,
        Tag::Guard,
        Tag::Ambush,
        Tag::Elemental,
    ];

    /// Máscara de bits para guardar as categorias de uma skill no começo do uso.
    pub fn mask(tags: &[Tag]) -> u16 {
        tags.iter().fold(0, |acc, &t| acc | (1 << t as u32))
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct SkillDef {
    pub id: SkillId,
    pub name: String,
    pub text: String,
    pub tags: Vec<Tag>,
    /// Quantos golpes leves cada acerto vale.
    pub power: f32,
    /// A mana que um uso gasta.
    pub cost: f32,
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
pub const BADALADA_RADIUS: f32 = 46.0;
pub const BADALADA_COS: f32 = 0.5;
/// A postura que o Tremor tira.
const SHAKE_POSTURE: f32 = 60.0;
/// A Badalada e o Desafio quebram um guarda de castelo quase tão depressa quanto a melhor de antes,
/// os Mil Pontos com um montante.
const BADALADA_POSTURE: f32 = 70.0;
const DESAFIO_POSTURE: f32 = 65.0;
pub const DESAFIO_PULL_RADIUS: f32 = 80.0;
pub const DESAFIO_SPOT: f32 = 18.0;
pub const DESAFIO_RADIUS: f32 = 34.0;
pub const DESAFIO_COS: f32 = 0.0;
pub const MACHADADA_LEAP: f32 = 44.0;
pub const MACHADADA_RADIUS: f32 = 38.0;
pub const LAMINA_RUBRA_RANGE: f32 = 140.0;
pub const LAMINA_RUBRA_RADIUS: f32 = 12.0;
pub const LAMINA_RUBRA_SPEED: f32 = 3.5;
pub const LAMINA_RUBRA_COST: f32 = 0.06;

pub const CHUVA_RADIUS: f32 = 30.0;
pub const PRISAO_RADIUS: f32 = 42.0;
pub const FIREBALL_RADIUS: f32 = 28.0;
pub const GUST_RANGE: f32 = 80.0;
pub const FIST_REACH: f32 = 30.0;
const FIST_WINDUP: u32 = 4;
const FIST_EVERY: u32 = 5;
const FIST_END: u32 = FIST_WINDUP + 10 * FIST_EVERY;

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

impl crate::player::AttackState {
    /// Número do soco e passos desde que ele saiu durante Cem Punhos.
    pub fn fist_step(&self) -> (u32, u32) {
        let step = self.t.saturating_sub(FIST_WINDUP + 1);
        (step / FIST_EVERY, step % FIST_EVERY)
    }
}

impl SkillId {
    pub const ALL: [SkillId; 22] = [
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
        SkillId::Kunai,
        SkillId::PassoSombrio,
        SkillId::ChuvaDeFlechas,
        SkillId::TiroRecuado,
        SkillId::BolaDeFogo,
        SkillId::PrisaoDeGelo,
        SkillId::PalmaDeVento,
        SkillId::CemPunhos,
    ];

    /// O status de tipo que aumenta o dano direto dela.
    pub fn theme(self) -> Option<Theme> {
        match self {
            Self::BolaDeFogo => Some(Theme::Fire),
            Self::SerpenteViva => Some(Theme::Venom),
            Self::LaminaRubra | Self::MareRubra => Some(Theme::Blood),
            _ => None,
        }
    }

    pub fn of_class(class: ClassId) -> [SkillId; 2] {
        match class {
            ClassId::Ronin => [Self::Roda, Self::Risco],
            ClassId::Knight => [Self::Badalada, Self::Desafio],
            ClassId::Berserker => [Self::Machadada, Self::LaminaRubra],
            ClassId::Assassin => [Self::Kunai, Self::PassoSombrio],
            ClassId::Archer => [Self::ChuvaDeFlechas, Self::TiroRecuado],
            ClassId::Mage => [Self::BolaDeFogo, Self::PrisaoDeGelo],
            ClassId::Monk => [Self::PalmaDeVento, Self::CemPunhos],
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
            SwordId::DuasIrmas => SkillId::Kunai,
            SwordId::FimDeTarde => SkillId::TiroRecuado,
            SwordId::VelaDeOsso => SkillId::BolaDeFogo,
            SwordId::CaminhoLongo => SkillId::PalmaDeVento,
            SwordId::MaosVazias => SkillId::CemPunhos,
        }
    }

    /// A arma que dá a cor a uma skill universal.
    pub fn sword(self) -> Option<SwordId> {
        // Uma skill de classe tem a cor de quem a usa, mesmo que uma arma também a ensine.
        let universal = self.class().is_none();
        SwordId::ALL
            .into_iter()
            .find(|s| universal && SkillId::taught_by(*s) == self)
    }

    pub(crate) fn total(self) -> u32 {
        match self {
            SkillId::PassoCortante => ticks(0.35),
            SkillId::Tremor => ticks(0.60),
            SkillId::MilPontos => STAB_WINDUP + STABS * STAB_EVERY + ticks(0.15),
            SkillId::Crescente | SkillId::SerpenteViva => ticks(0.45),
            SkillId::Roseira => ticks(THORNS_S),
            SkillId::Investida | SkillId::MareRubra => ticks(0.50),
            Self::Roda => ticks(0.40),
            // Curto, ele vencia os chefes bem mais que qualquer técnica de antes.
            Self::Risco => ticks(0.75),
            Self::Machadada => ticks(0.55),
            Self::Badalada | Self::Desafio => ticks(0.50),
            // Um corte pesado, no tempo do pesado de um montante. Mais curto, o Berserker com Sangria
            // terminava a Akane depressa demais.
            Self::LaminaRubra => ticks(0.90),
            Self::Kunai => ticks(0.35),
            Self::PassoSombrio | Self::PalmaDeVento => ticks(0.45),
            Self::TiroRecuado | Self::BolaDeFogo => ticks(0.50),
            Self::PrisaoDeGelo => ticks(0.55),
            Self::ChuvaDeFlechas => ticks(0.60),
            Self::CemPunhos => FIST_END + ticks(0.10),
        }
    }

    /// Passos em que a preparação e o corte terminam.
    pub(crate) fn marks(self) -> (u32, u32) {
        match self {
            Self::CemPunhos => (FIST_WINDUP, FIST_END),
            SkillId::MilPontos => (STAB_WINDUP, STAB_WINDUP + STABS * STAB_EVERY),
            SkillId::PassoSombrio => (ticks(0.15), ticks(0.27)),
            // A Machadada salta na preparação e cai no primeiro passo do corte.
            SkillId::Machadada => (ticks(0.25), ticks(0.37)),
            // O corte sai depressa, mas a recuperação é longa.
            SkillId::Risco => (ticks(0.12), ticks(0.24)),
            _ => (
                (self.total() as f32 * 0.3) as u32,
                (self.total() as f32 * 0.6) as u32,
            ),
        }
    }

    /// Se neste passo do corte uma nova estocada começa e pode acertar os mesmos alvos.
    pub(crate) fn repeats(self, t: u32) -> bool {
        let (windup, every) = match self {
            Self::MilPontos => (STAB_WINDUP, STAB_EVERY),
            Self::CemPunhos => (FIST_WINDUP, FIST_EVERY),
            _ => return false,
        };
        t > windup && (t - windup - 1).is_multiple_of(every)
    }

    /// Quanto o jogador salta na preparação, antes de cair batendo.
    pub(crate) fn leap(self) -> f32 {
        match self {
            SkillId::Machadada => MACHADADA_LEAP,
            SkillId::TiroRecuado => -40.0,
            _ => 0.0,
        }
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
            Self::CemPunhos => 3.0,
            Self::PalmaDeVento | Self::PrisaoDeGelo => 0.0,
            SkillId::SerpenteViva => 2.0,
            SkillId::Investida | SkillId::Desafio | SkillId::ChuvaDeFlechas => 0.0,
            SkillId::LaminaRubra => 12.0,
            _ => 8.0,
        }
    }

    pub(crate) fn posture(self, sword: &SwordDef) -> PostureHit {
        PostureHit::Points(match self {
            SkillId::Tremor | Self::PrisaoDeGelo => SHAKE_POSTURE,
            SkillId::Badalada => BADALADA_POSTURE,
            SkillId::Desafio => DESAFIO_POSTURE,
            SkillId::MilPontos => sword.posture,
            Self::CemPunhos => sword.posture * 0.4,
            _ => sword.posture * 2.0,
        })
    }

    /// O alcance junto ao corpo, ou `None` se a técnica não corta de perto.
    pub(crate) fn shape(self) -> Option<Shape> {
        let around = |reach| Some(Shape::Arc { reach, cos: -1.1 });
        match self {
            SkillId::PassoCortante | SkillId::Investida => Some(Shape::Thrust { reach: 18.0 }),
            SkillId::Tremor => around(TREMOR_RADIUS),
            SkillId::MilPontos => Some(Shape::Thrust { reach: 36.0 }),
            Self::Roda => around(RODA_RADIUS),
            Self::Machadada => around(MACHADADA_RADIUS),
            Self::PassoSombrio => Some(Shape::Thrust { reach: 26.0 }),
            Self::ChuvaDeFlechas => around(CHUVA_RADIUS),
            Self::PrisaoDeGelo => around(PRISAO_RADIUS),
            Self::CemPunhos => Some(Shape::Thrust { reach: FIST_REACH }),
            Self::Badalada => Some(Shape::Arc {
                reach: BADALADA_RADIUS,
                cos: BADALADA_COS,
            }),
            Self::Desafio => Some(Shape::Arc {
                reach: DESAFIO_RADIUS,
                cos: DESAFIO_COS,
            }),
            Self::Crescente
            | Self::Roseira
            | Self::MareRubra
            | Self::SerpenteViva
            | Self::Risco
            | Self::LaminaRubra
            | Self::Kunai
            | Self::TiroRecuado
            | Self::BolaDeFogo
            | Self::PalmaDeVento => None,
        }
    }
}
