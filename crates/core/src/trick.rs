//! O ataque especial de cada inimigo, o tempo lento da esquiva perfeita e os cortes que voam até
//! o jogador.

use crate::field::BLOCK_RADIUS;
use crate::math::{Vec2, ticks};
use crate::player::PLAYER_RADIUS;
use crate::strike::{return_shot, take_shot};
use crate::world::{Event, World};

/// Um em cada tantos ataques é o especial.
pub(crate) const TRICK_EVERY: u32 = 3;
/// Passos no chão, no fim de um salto, em que a queda acerta.
pub(crate) const LANDING: u32 = 4;
/// Até onde um salto alcança.
pub(crate) const LEAP_RANGE: f32 = 110.0;
/// O aviso do segundo bote do lobo.
pub(crate) const AGAIN_S: f32 = 0.30;

/// Folga em volta do golpe que ainda vale como esquiva perfeita.
const PERFECT_MARGIN: f32 = 6.0;
/// Quanto dura o tempo lento, e de quantos em quantos passos os inimigos andam nele.
pub const SLOW_S: f32 = 0.9;
const SLOW_EVERY: u32 = 3;

const SHOT_SPEED: f32 = 2.6;
const SHOT_RANGE: f32 = 170.0;
pub const SHOT_RADIUS: f32 = 8.0;
/// Parte do dano do duelista que o crescente dele leva.
const SHOT_POWER: f32 = 0.9;

/// O crescente do duelista em pleno voo.
#[derive(Clone, Debug)]
pub struct Shot {
    pub pos: Vec2,
    pub dir: Vec2,
    pub(crate) damage: f32,
    /// Pixels que ainda faltam voar.
    left: f32,
    /// Se já foi esquivado e não acerta mais.
    dodged: bool,
}

impl Shot {
    pub(crate) fn new(pos: Vec2, dir: Vec2, damage: f32) -> Self {
        Shot {
            pos,
            dir,
            damage: damage * SHOT_POWER,
            left: SHOT_RANGE,
            dodged: false,
        }
    }
}

impl World {
    /// Se o tempo lento segura os inimigos neste passo.
    pub(crate) fn slowed(&mut self) -> bool {
        self.slow = self.slow.saturating_sub(1);
        !self.slow.is_multiple_of(SLOW_EVERY)
    }

    /// Quanto o golpe de um inimigo passa do corpo do jogador e ainda vale para a esquiva.
    pub(crate) fn margin(&self) -> f32 {
        if self.player.fresh_dodge() {
            PERFECT_MARGIN
        } else {
            0.0
        }
    }

    /// O jogador escapou de um golpe no último instante.
    pub(crate) fn dodged(&mut self, events: &mut Vec<Event>) {
        if self.player.dodge_perfectly() {
            self.slow = ticks(SLOW_S);
            events.push(Event::PerfectDodge {
                pos: self.player.pos,
            });
        }
    }

    pub(crate) fn shots_fly(&mut self, events: &mut Vec<Event>) {
        let margin = self.margin();
        let blocks = self.rampart.as_ref().map_or(&[][..], |r| &r.blocks);
        let (mut escaped, mut returned) = (false, Vec::new());
        for shot in &mut self.shots {
            shot.pos += shot.dir * SHOT_SPEED;
            shot.left -= SHOT_SPEED;
            let walled = blocks
                .iter()
                .any(|at| (*at - shot.pos).length() < BLOCK_RADIUS + SHOT_RADIUS);
            if walled || self.map.solid_at(shot.pos) {
                shot.left = 0.0;
                events.push(Event::ShotBroken { pos: shot.pos });
                continue;
            }
            let gap = (shot.pos - self.player.pos).length();
            if shot.dodged || gap >= SHOT_RADIUS + PLAYER_RADIUS + margin {
                continue;
            }
            if self.player.fresh_dodge() {
                shot.dodged = true;
                escaped = true;
            } else if !self.player.invulnerable() {
                shot.left = 0.0;
                if take_shot(&mut self.player, shot, &self.data, events) {
                    returned.push(shot.clone());
                }
            }
        }
        self.shots.retain(|s| s.left > 0.0);
        for shot in returned {
            self.waves
                .extend(return_shot(&self.player, &shot, &self.data));
            events.push(Event::Returned { pos: shot.pos });
        }
        if escaped {
            self.dodged(events);
        }
    }
}
