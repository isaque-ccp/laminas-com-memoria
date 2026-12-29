//! O veneno do reino de Murasaki: o verde do chão enche um medidor, e as flores de lótus o limpam.

use crate::combat::Shape;
use crate::data::EnemyKind;
use crate::gear::AffixKind;
use crate::map::Marker;
use crate::math::{TICK_RATE, Vec2, ticks};
use crate::player::{Action, PLAYER_RADIUS, Player};
use crate::world::{Event, World};

/// Quanto dura uma poça verde.
pub const PUDDLE_S: f32 = 7.0;
/// Tempo no verde até o medidor encher, e fora dele até esvaziar.
const FILL_S: f32 = 2.4;
const EMPTY_S: f32 = 4.0;
/// Cheio, o veneno age por este tempo e tira esta parte da vida por segundo.
pub const SICK_S: f32 = 8.0;
const DRAIN: f32 = 0.01;
/// O quanto um frasco ou um globo que acerta enche.
pub(crate) const SPLASH: f32 = 0.35;
/// O quanto a mordida da Víbora enche.
pub(crate) const VIPER_BITE: f32 = 0.30;
/// A poça que o Sapo de Esporos deixa ao estourar.
pub(crate) const SPORES: f32 = 24.0;
/// Tempo até uma lótus cortada voltar, e o tamanho dela.
pub const LOTUS_S: f32 = 18.0;
const LOTUS_SIZE: f32 = 9.0;

/// Uma poça verde. Ninguém a desfaz; ela seca sozinha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puddle {
    pub pos: Vec2,
    pub radius: f32,
    pub left: u32,
}

/// O verde no chão deste lugar.
#[derive(Clone, Debug, Default)]
pub struct Venom {
    pub puddles: Vec<Puddle>,
    /// Quanto o verde já avançou a partir das paredes do trono, em pixels.
    pub tide: f32,
    /// As flores cortadas, e quanto falta para cada uma voltar.
    pub cut: Vec<(Vec2, u32)>,
}

impl Venom {
    pub(crate) fn clear(&mut self) {
        *self = Venom::default();
    }

    pub(crate) fn spill(&mut self, pos: Vec2, radius: f32) {
        self.puddles.push(Puddle {
            pos,
            radius,
            left: ticks(PUDDLE_S),
        });
    }
}

impl Player {
    /// Enche o medidor de veneno. Cheio, ele passa a agir.
    pub(crate) fn take_venom(&mut self, amount: f32, events: &mut Vec<Event>) {
        if self.ethereal_body() {
            return;
        }
        let amount = amount * (1.0 - self.stat(AffixKind::VenomRes));
        if self.sick {
            // Mais veneno faz o tempo recomeçar.
            self.venom = (self.venom + amount).min(1.0);
            return;
        }
        self.venom += amount;
        if self.venom >= 1.0 {
            (self.venom, self.sick) = (1.0, true);
            events.push(Event::Poisoned);
        }
    }

    pub(crate) fn clean_venom(&mut self) {
        (self.venom, self.sick) = (0.0, false);
    }

    /// O tempo do veneno, fora do verde. Nunca mata: para em 1 de vida.
    fn wear_venom(&mut self, in_green: bool) {
        if self.sick && self.hp > 1.0 {
            let drain = DRAIN * (1.0 - self.stat(AffixKind::VenomRes));
            self.hp = (self.hp - self.life_whole() * drain / TICK_RATE).max(1.0);
        }
        if in_green || self.venom <= 0.0 {
            return;
        }
        let seconds = if self.sick { SICK_S } else { EMPTY_S };
        self.venom -= 1.0 / (seconds * TICK_RATE);
        if self.venom <= 0.0 {
            self.clean_venom();
        }
    }
}

impl World {
    /// Se o chão é verde neste ponto.
    pub fn green_at(&self, at: Vec2) -> bool {
        let inside = |p: &Puddle| (p.pos - at).length() < p.radius;
        self.map.shallow_at(at) || self.venom.puddles.iter().any(inside) || self.under_tide(at)
    }

    /// Se o verde que sobe das paredes já cobre este ponto.
    fn under_tide(&self, at: Vec2) -> bool {
        let tide = self.venom.tide;
        let room = self.map.room_of(EnemyKind::Murasaki);
        tide > 0.0
            && room.is_some_and(|(a, b)| {
                let near = (at.x - a.x).min(b.x - at.x).min(at.y - a.y).min(b.y - at.y);
                (0.0..tide).contains(&near)
            })
    }

    /// As flores de lótus deste lugar, e se cada uma está aberta.
    pub fn lotus(&self) -> impl Iterator<Item = (Vec2, bool)> + '_ {
        let all = self.map.markers().iter();
        let all = all.filter(|(marker, _)| *marker == Marker::Lotus);
        all.map(|(_, at)| (*at, !self.venom.cut.iter().any(|(gone, _)| gone == at)))
    }

    /// Cortar uma lótus limpa o veneno. Sem veneno, a flor fica inteira para depois.
    pub(crate) fn cut_lotus(
        &mut self,
        from: Vec2,
        shape: Shape,
        dir: Vec2,
        events: &mut Vec<Event>,
    ) {
        if self.player.venom <= 0.0 {
            return;
        }
        let hit = self
            .lotus()
            .find(|(at, open)| *open && shape.reaches(from, dir, *at, LOTUS_SIZE));
        if let Some((pos, _)) = hit {
            self.venom.cut.push((pos, ticks(LOTUS_S)));
            self.player.clean_venom();
            events.push(Event::LotusCut { pos });
        }
    }

    /// Passa o tempo das poças, do medidor e das flores.
    pub(crate) fn venom_flows(&mut self, events: &mut Vec<Event>) {
        for puddle in &mut self.venom.puddles {
            puddle.left -= 1;
        }
        self.venom.puddles.retain(|p| p.left > 0);
        for (_, left) in &mut self.venom.cut {
            *left -= 1;
        }
        self.venom.cut.retain(|(_, left)| *left > 0);
        let rising = |b: &crate::boss::Boss| b.kind == EnemyKind::Murasaki && b.phase == 3;
        if self.boss.as_ref().is_some_and(rising) {
            let her = &self.data.murasaki;
            let more = her.tide / (her.tide_s * TICK_RATE);
            self.venom.tide = (self.venom.tide + more).min(her.tide);
        }
        if !self.player.alive() {
            return;
        }
        // Quem esquiva passa por cima.
        let feet = self.player.pos
            + Vec2 {
                x: 0.0,
                y: PLAYER_RADIUS * 0.6,
            };
        let leaps = matches!(self.player.action, Action::Dodge { .. });
        let in_green = !leaps && self.green_at(feet);
        if in_green {
            self.player.take_venom(1.0 / (FILL_S * TICK_RATE), events);
        }
        self.player.wear_venom(in_green);
    }
}
