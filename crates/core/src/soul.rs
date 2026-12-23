use crate::data::SwordId;
use crate::math::ticks;

pub const MAX_WIND: u8 = 5;
const WIND_S: f32 = 2.0;
/// Quanto cada ponto de vento acelera o passo e encurta o golpe leve.
const WIND_WALK: f32 = 0.06;
const WIND_SWING: f32 = 0.04;
/// Fases da lua até a cheia.
pub const FULL_MOON: u8 = 3;
pub const MAX_ROSES: u8 = 3;
pub const MAX_OATH: f32 = 60.0;
/// Força guardada que vale um ponto a mais no golpe pesado.
const OATH_PER_POWER: f32 = 25.0;
/// Quando o pesado da Quebra-Muro passa ao segundo e ao terceiro nível.
const CHARGE_LEVELS_S: [f32; 2] = [0.5, 1.0];

/// O que as espadas guardam durante a luta. Cada uma só usa o que é seu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Soul {
    /// Vento Raso: acertos sem parar.
    pub wind: u8,
    wind_left: u32,
    /// Lua Partida: combos completos.
    pub moon: u8,
    /// Espinho da Rainha: golpes aparados.
    pub roses: u8,
    /// Juramento: força dos golpes bloqueados.
    pub oath: f32,
}

impl Soul {
    pub(crate) fn step(&mut self) {
        self.wind_left = self.wind_left.saturating_sub(1);
        if self.wind_left == 0 {
            self.wind = 0;
        }
    }

    pub(crate) fn blow_wind(&mut self) {
        self.wind = (self.wind + 1).min(MAX_WIND);
        self.wind_left = ticks(WIND_S);
    }

    pub(crate) fn fill_wind(&mut self) {
        self.wind = MAX_WIND;
        self.wind_left = ticks(WIND_S);
    }

    pub(crate) fn lose_wind(&mut self) {
        self.wind = 0;
    }

    pub(crate) fn wax(&mut self) {
        self.moon = (self.moon + 1).min(FULL_MOON);
    }

    pub(crate) fn grow_rose(&mut self) {
        self.roses = (self.roses + 1).min(MAX_ROSES);
    }

    pub(crate) fn swear(&mut self, force: f32) {
        self.oath = (self.oath + force).min(MAX_OATH);
    }

    /// Multiplica o passo de quem segura `sword`.
    pub(crate) fn stride(&self, sword: Option<SwordId>) -> f32 {
        match sword {
            Some(SwordId::VentoRaso) => 1.0 + WIND_WALK * f32::from(self.wind),
            _ => 1.0,
        }
    }

    /// Multiplica a duração dos golpes leves de `sword`.
    pub(crate) fn haste(&self, sword: SwordId) -> f32 {
        match sword {
            SwordId::VentoRaso => 1.0 - WIND_SWING * f32::from(self.wind),
            _ => 1.0,
        }
    }

    /// Quanto do medidor de `sword` está cheio, de 0 a 1. A Quebra-Muro e a Agulha não guardam nada
    /// no jogador.
    pub fn filled(&self, sword: SwordId) -> f32 {
        match sword {
            SwordId::VentoRaso => f32::from(self.wind) / f32::from(MAX_WIND),
            SwordId::LuaPartida => f32::from(self.moon) / f32::from(FULL_MOON),
            SwordId::EspinhoDaRainha => f32::from(self.roses) / f32::from(MAX_ROSES),
            SwordId::Juramento => self.oath / MAX_OATH,
            SwordId::QuebraMuro | SwordId::Agulha => 0.0,
        }
    }
}

/// O que a espada põe a mais em um golpe pesado.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Gift {
    #[default]
    None,
    /// Nível da carga da Quebra-Muro, de 1 a 3.
    Charge(u8),
    FullMoon,
    /// Força guardada pela Juramento.
    Oath(f32),
}

impl Gift {
    /// Multiplicador do golpe pesado.
    pub(crate) fn power(self) -> f32 {
        match self {
            Gift::None | Gift::FullMoon | Gift::Charge(0 | 1) => 1.8,
            Gift::Charge(2) => 2.6,
            Gift::Charge(_) => 3.6,
            Gift::Oath(force) => 1.8 + force / OATH_PER_POWER,
        }
    }
}

/// Nível da carga depois de segurar o pesado por `t` passos.
pub fn charge_level(t: u32) -> u8 {
    1 + CHARGE_LEVELS_S.iter().filter(|s| t >= ticks(**s)).count() as u8
}
