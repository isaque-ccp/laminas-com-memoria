//! Frascos de vida e de mana: gole lento que pode ser quebrado, efeito ao longo do tempo e
//! recarga com inimigos derrotados.

use serde::{Deserialize, Serialize};

use crate::enemy::Enemy;
use crate::player::{Action, Player};
use crate::world::Event;

pub const FLASK_USES: u8 = 3;
/// Quatro inimigos comuns devolvem um uso.
pub const FLASK_QUARTERS: u8 = 4;
/// Meio segundo bebendo, andando devagar.
pub const DRINK_STEPS: u32 = 30;
pub const DRINK_SPEED: f32 = 0.45;
/// Dois segundos recuperando vida ou mana depois do gole.
pub const SIP_STEPS: u32 = 120;
pub const LIFE_FLASK_SHARE: f32 = 0.35;
pub const MANA_FLASK_SHARE: f32 = 0.50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlaskKind {
    Life,
    Mana,
}

impl FlaskKind {
    pub const ALL: [FlaskKind; 2] = [FlaskKind::Life, FlaskKind::Mana];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// Estado de um frasco: usos prontos e quartos acumulados para o próximo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flask {
    pub uses: u8,
    pub quarters: u8,
}

impl Flask {
    pub const fn full() -> Self {
        Flask {
            uses: FLASK_USES,
            quarters: 0,
        }
    }

    /// Soma quartos de recarga e devolve se recuperou ao menos um uso.
    pub fn charge(&mut self, quarters: u8) -> bool {
        if quarters == 0 || self.uses >= FLASK_USES {
            if self.uses >= FLASK_USES {
                self.quarters = 0;
            }
            return false;
        }
        let total = u16::from(self.quarters) + u16::from(quarters);
        let gained = (total / u16::from(FLASK_QUARTERS)) as u8;
        self.uses = (self.uses + gained).min(FLASK_USES);
        self.quarters = if self.uses >= FLASK_USES {
            0
        } else {
            (total % u16::from(FLASK_QUARTERS)) as u8
        };
        gained > 0
    }

    /// Recusa estados que o jogo nunca gravaria.
    pub(crate) fn valid(self) -> bool {
        self.uses <= FLASK_USES
            && self.quarters < FLASK_QUARTERS
            && (self.uses < FLASK_USES || self.quarters == 0)
    }
}

impl Default for Flask {
    fn default() -> Self {
        Flask::full()
    }
}

/// Efeito em andamento depois de um gole concluído.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sip {
    remaining: f32,
    left: u32,
}

impl Sip {
    fn start(&mut self, amount: f32) {
        self.remaining += amount;
        self.left = SIP_STEPS;
    }

    fn step(&mut self) -> f32 {
        if self.left == 0 {
            return 0.0;
        }
        let amount = if self.left == 1 {
            self.remaining
        } else {
            self.remaining / self.left as f32
        };
        self.remaining -= amount;
        self.left -= 1;
        amount
    }

    fn fraction(self) -> Option<f32> {
        (self.left > 0).then(|| self.left as f32 / SIP_STEPS as f32)
    }
}

/// Quantos quartos um inimigo derrotado devolve aos frascos.
pub(crate) fn quarters_for(enemy: &Enemy, boss_fight: bool, small_kills: &mut u8) -> u8 {
    if enemy.brood || boss_fight {
        return 0;
    }
    if enemy.small() {
        *small_kills = (*small_kills + 1) % 4;
        return u8::from(*small_kills == 0);
    }
    if enemy.elite() && !enemy.leads() {
        FLASK_QUARTERS
    } else {
        1
    }
}

impl Player {
    /// Quanto falta do efeito do frasco, de 1 a 0, ou `None` se não estiver agindo.
    pub fn sipping(&self, kind: FlaskKind) -> Option<f32> {
        self.alive()
            .then(|| self.sips[kind.index()].fraction())
            .flatten()
    }

    /// Se a barra deste frasco já está cheia.
    fn brimming(&self, kind: FlaskKind) -> bool {
        match kind {
            FlaskKind::Life => self.hp >= self.max_hp || self.max_hp <= 0.0,
            FlaskKind::Mana => self.mana >= self.max_mana || self.max_mana <= 0.0,
        }
    }

    pub(crate) fn try_drink(&mut self, kind: FlaskKind, events: &mut Vec<Event>) -> bool {
        let full = self.brimming(kind);
        let has_use = self.flasks[kind.index()].uses > 0;
        if self.action != Action::Free || !has_use || full {
            events.push(Event::FlaskRefused(kind));
            return false;
        }
        self.action = Action::Drink { t: 0, kind };
        true
    }

    pub(crate) fn finish_drink(&mut self, kind: FlaskKind, events: &mut Vec<Event>) {
        self.action = Action::Free;
        // Subir de nível durante o gole enche a barra: o uso fica.
        if self.brimming(kind) {
            events.push(Event::FlaskRefused(kind));
            return;
        }
        let flask = &mut self.flasks[kind.index()];
        flask.uses = flask.uses.saturating_sub(1);
        // O total é fechado no fim do gole para trocar peças durante o efeito não mudar a cura.
        let amount = match kind {
            FlaskKind::Life => self.max_hp * LIFE_FLASK_SHARE * self.heal_mult() * self.pillar_life_flask_mult(),
            FlaskKind::Mana => self.max_mana * MANA_FLASK_SHARE * self.pillar_mana_gain_mult(),
        };
        self.sips[kind.index()].start(amount);
        events.push(Event::FlaskDrank(kind));
    }

    pub(crate) fn break_drink(&mut self, events: &mut Vec<Event>) {
        if let Action::Drink { kind, .. } = self.action {
            self.action = Action::Free;
            events.push(Event::DrinkBroken(kind));
        }
    }

    pub(crate) fn tick_sips(&mut self) {
        let life = self.sips[FlaskKind::Life.index()].step();
        if life > 0.0 {
            self.hp = (self.hp + life).min(self.max_hp);
        }
        let mana = self.sips[FlaskKind::Mana.index()].step();
        if mana > 0.0 {
            self.mana = (self.mana + mana).min(self.max_mana);
        }
    }

    pub(crate) fn refill_flasks(&mut self) {
        self.flasks = [Flask::full(); 2];
        self.clear_sips();
    }

    pub(crate) fn clear_sips(&mut self) {
        self.sips = [Sip::default(); 2];
    }

    pub(crate) fn charge_flasks(&mut self, quarters: u8, events: &mut Vec<Event>) {
        if quarters == 0 {
            return;
        }
        for kind in FlaskKind::ALL {
            if self.flasks[kind.index()].charge(quarters) {
                events.push(Event::FlaskFilled(kind));
            }
        }
    }
}
