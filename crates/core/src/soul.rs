use crate::data::SwordId;
use crate::math::ticks;

pub const MAX_WIND: u8 = 5;
const WIND_S: f32 = 2.0;
/// Quanto cada ponto de vento acelera o passo e encurta o golpe leve.
const WIND_WALK: f32 = 0.06;
const WIND_SWING: f32 = 0.04;
/// Fim de Tarde: flechas seguidas sem errar, e quanto cada uma encurta o leve e a puxada.
pub const MAX_STRING: u8 = 5;
const STRING_HASTE: f32 = 0.05;
/// Vela de Osso: velas que os orbes acendem. Com todas, o pesado sai sem carregar.
pub const MAX_CANDLES: u8 = 3;
/// Caminho Longo: passos de ritmo. Mãos Vazias: calor, quanto cada ponto encurta o leve e quanto
/// duram sem acertar.
pub const MAX_PACE: u8 = 4;
pub const MAX_HEAT: u8 = 5;
const HEAT_HASTE: f32 = 0.05;
const HEAT_S: f32 = 4.0;
/// Fases da lua até a cheia.
pub const FULL_MOON: u8 = 3;
pub const MAX_ROSES: u8 = 3;
pub const MAX_OATH: f32 = 60.0;
/// Força guardada que vale um ponto a mais no golpe pesado.
const OATH_PER_POWER: f32 = 25.0;
/// Quando o pesado da Quebra-Muro passa ao segundo e ao terceiro nível.
const CHARGE_LEVELS_S: [f32; 2] = [0.5, 1.0];
/// Em quantos golpes leves a Última Gota busca a vida de volta, e até quando.
pub const MAX_DROPS: u8 = 3;
const DROPS_S: f32 = 5.0;
/// O gole das armas do Sangue, em parte da vida máxima, e o tempo entre dois.
pub const SIP: f32 = 0.02;
pub const SIP_S: f32 = 4.0;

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
    /// Última Gota: golpes leves que ainda trazem vida, e quanta falta trazer.
    pub drops: u8,
    pub owed: f32,
    drops_left: u32,
    /// Passos até as armas do Sangue poderem beber de novo.
    sip_wait: u32,
    /// Fim de Tarde: flechas seguidas sem errar.
    pub string: u8,
    /// Vela de Osso: velas acesas.
    pub candles: u8,
    /// Duas Irmãs: uma delas no ar, e o fio que a esquiva deu.
    pub thrown: bool,
    pub honed: bool,
    /// Caminho Longo: o ritmo, e se o último golpe foi pesado.
    pub pace: u8,
    pub(crate) last_heavy: Option<bool>,
    /// Mãos Vazias: o calor dos punhos.
    pub heat: u8,
    heat_left: u32,
}

impl Soul {
    pub(crate) fn step(&mut self) {
        self.wind_left = self.wind_left.saturating_sub(1);
        if self.wind_left == 0 {
            self.wind = 0;
        }
        self.sip_wait = self.sip_wait.saturating_sub(1);
        self.drops_left = self.drops_left.saturating_sub(1);
        if self.drops_left == 0 {
            (self.drops, self.owed) = (0, 0.0);
        }
        self.heat_left = self.heat_left.saturating_sub(1);
        if self.heat_left == 0 {
            self.heat = 0;
        }
    }

    /// Acertos esquentam os punhos.
    pub(crate) fn warm(&mut self, heat: u8) {
        self.heat = self.heat.saturating_add(heat).min(MAX_HEAT);
        self.heat_left = ticks(HEAT_S);
    }

    /// Guarda a vida que as gotas vão trazer: a que foi gasta e um pouco mais. A gasta se soma à que
    /// ainda não voltou, mas o ganho não, para muitos pesados seguidos não virarem uma cura enorme.
    pub(crate) fn spill(&mut self, life: f32, gain: f32) {
        self.owed += life + if self.drops == 0 { gain } else { 0.0 };
        self.drops = MAX_DROPS;
        self.drops_left = ticks(DROPS_S);
    }

    /// Um golpe leve recolhe uma gota. Devolve a vida que ela traz.
    pub(crate) fn take_drop(&mut self) -> f32 {
        if self.drops == 0 {
            return 0.0;
        }
        let life = self.owed / f32::from(self.drops);
        self.drops -= 1;
        self.owed -= life;
        life
    }

    /// Recolhe tudo de uma vez.
    pub(crate) fn take_all_drops(&mut self) -> f32 {
        self.drops = 0;
        std::mem::take(&mut self.owed)
    }

    /// Um gole das armas do Sangue, em parte da vida máxima. Só um a cada tanto.
    pub(crate) fn sip(&mut self) -> f32 {
        if self.sip_wait > 0 {
            return 0.0;
        }
        self.sip_wait = ticks(SIP_S);
        SIP
    }

    /// Se o próximo acerto de uma arma do Sangue já traz vida.
    pub fn thirsty(&self) -> bool {
        self.sip_wait == 0
    }

    /// Passos que faltam para as gotas secarem.
    pub fn drops_left(&self) -> u32 {
        self.drops_left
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
            SwordId::FimDeTarde => 1.0 - STRING_HASTE * f32::from(self.string),
            SwordId::MaosVazias => 1.0 - HEAT_HASTE * f32::from(self.heat),
            _ => 1.0,
        }
    }

    /// Quanto do medidor de `sword` está cheio, de 0 a 1. A Quebra-Muro, a Agulha, a Presa e as
    /// armas comuns dos reinos não guardam nada no jogador.
    pub fn filled(&self, sword: SwordId) -> f32 {
        match sword {
            SwordId::VentoRaso => f32::from(self.wind) / f32::from(MAX_WIND),
            SwordId::LuaPartida => f32::from(self.moon) / f32::from(FULL_MOON),
            SwordId::EspinhoDaRainha => f32::from(self.roses) / f32::from(MAX_ROSES),
            SwordId::Juramento => self.oath / MAX_OATH,
            SwordId::UltimaGota => f32::from(self.drops) / f32::from(MAX_DROPS),
            SwordId::FimDeTarde => f32::from(self.string) / f32::from(MAX_STRING),
            SwordId::VelaDeOsso => f32::from(self.candles) / f32::from(MAX_CANDLES),
            SwordId::DuasIrmas => f32::from(u8::from(self.honed)),
            SwordId::CaminhoLongo => f32::from(self.pace) / f32::from(MAX_PACE),
            SwordId::MaosVazias => f32::from(self.heat) / f32::from(MAX_HEAT),
            _ => 0.0,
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
    /// Vida gasta na Última Gota.
    Blood,
    /// Arco solto fora do brilho, ou cajado solto da carga: a força que juntou.
    Draw(f32),
    /// Arco solto no brilho.
    Glint,
    /// O orbe grande que sai das três velas.
    Candles,
}

impl Gift {
    /// Multiplicador do golpe pesado.
    pub(crate) fn power(self) -> f32 {
        match self {
            Gift::None | Gift::FullMoon | Gift::Charge(0 | 1) | Gift::Glint => 1.8,
            Gift::Draw(power) => power,
            Gift::Candles => crate::ranged::STAFF_FULL,
            Gift::Charge(2) | Gift::Blood => 2.6,
            Gift::Charge(_) => 3.6,
            Gift::Oath(force) => 1.8 + force / OATH_PER_POWER,
        }
    }
}

/// Nível da carga depois de segurar o pesado por `t` passos.
pub fn charge_level(t: u32) -> u8 {
    1 + CHARGE_LEVELS_S.iter().filter(|s| t >= ticks(**s)).count() as u8
}
