//! O golpe final em quem está com a postura quebrada, um para cada espada.

use crate::data::SwordId;
use crate::enemy::{EntityId, MAX_DOSES};
use crate::lands::Realm;
use crate::math::Vec2;
use crate::player::{Action, Around, Phase};
use crate::soul::{FULL_MOON, MAX_CANDLES, MAX_ROSES, MAX_STRING};
use crate::strike::{Blow, strike};
use crate::world::{BURN_POWER, DOSE_PACE, DOSE_POWER, Event, World};

pub(crate) const TIME_S: f32 = 0.55;
/// Distância em que o golpe final encontra o alvo.
pub(crate) const REACH: f32 = 40.0;
/// A que distância o jogador para dele, e quanto a Vento Raso passa além.
const STOP: f32 = 16.0;
const PASS: f32 = 26.0;

/// A onda da Quebra-Muro.
pub const WALL_RADIUS: f32 = 44.0;
const WALL_POWER: f32 = 1.2;
const WALL_POSTURE: f32 = 40.0;
/// Quantos pontos a Agulha deixa, e até onde.
const SEAMS: u8 = 3;
const SEAM_REACH: f32 = 70.0;
/// Força de cada pulso de sangue, a mesma das rosas.
pub(crate) const BLEED_POWER: f32 = 0.45;
/// Parte da vida que a Juramento devolve.
const HEAL: f32 = 0.15;
/// E a que as armas comuns do Sangue devolvem.
const DRINK: f32 = 0.06;
/// Até onde as armas comuns da Forja espalham o fogo.
pub const BLAZE_RADIUS: f32 = 52.0;

pub(crate) fn power(sword: SwordId) -> f32 {
    match sword {
        SwordId::VentoRaso | SwordId::Agulha => 6.0,
        SwordId::QuebraMuro => 3.2,
        SwordId::LuaPartida => 5.2,
        SwordId::EspinhoDaRainha => 4.5,
        SwordId::Juramento => 3.0,
        _ => 5.2,
    }
}

/// Quanto o jogador anda na preparação e no corte, com o alvo a `to`.
pub(crate) fn advance(sword: SwordId, to: Vec2) -> [Vec2; 2] {
    let (dir, far) = (to.normalized(), to.length());
    match sword {
        SwordId::VentoRaso => [Vec2::ZERO, dir * (far + PASS)],
        _ => [dir * (far - STOP).max(0.0), Vec2::ZERO],
    }
}

impl World {
    /// Quem está perto do jogador neste passo.
    pub(crate) fn around(&self) -> Around {
        let from = self.player.pos;
        let closest = |a: &Vec2, b: &Vec2| (*a - from).length().total_cmp(&(*b - from).length());
        let broken = self.enemies.iter().filter(|e| {
            let near = (e.pos - from).length() <= REACH;
            e.stunned() && near && self.map.clear(from, e.pos)
        });
        Around {
            nearest: self.enemies.iter().map(|e| e.pos).min_by(closest),
            broken: broken
                .map(|e| (e.id, e.pos))
                .min_by(|a, b| closest(&a.1, &b.1)),
        }
    }

    /// Quem levaria um golpe final se o pesado fosse apertado agora.
    pub fn finishable(&self) -> Option<EntityId> {
        self.player.sword()?;
        self.around().broken.map(|(id, _)| id)
    }

    /// Mantém o alvo parado até o golpe final chegar.
    pub(crate) fn hold_target(&mut self) {
        let Action::Attack(attack) = &self.player.action else {
            return;
        };
        if attack.phase() == Phase::Recovery {
            return;
        }
        let target = attack.target;
        if let Some(enemy) = self.enemies.iter_mut().find(|e| Some(e.id) == target) {
            enemy.hold();
        }
    }

    /// O que cada espada faz a mais quando o golpe final acerta.
    pub(crate) fn finish(&mut self, id: EntityId, blow: &Blow, events: &mut Vec<Event>) {
        let Some(target) = self.enemies.iter_mut().find(|e| e.id == id) else {
            return;
        };
        let pos = target.pos;
        let pace = self.data.sword(blow.sword).light_s;
        let realm = self.player.realm_of(blow.sword);
        target.stand_up(self.data.foe(target));
        events.push(Event::Finished {
            pos,
            sword: blow.sword,
        });
        match blow.sword {
            SwordId::VentoRaso => self.player.soul.fill_wind(),
            SwordId::LuaPartida => self.player.soul.moon = FULL_MOON,
            SwordId::EspinhoDaRainha => {
                let pulse = blow.offshoot(BLEED_POWER, 0.0, 0.0, blow.dir).amount();
                target.cut_open(MAX_ROSES, pulse, blow.sword);
            }
            SwordId::Juramento => {
                self.player.heal(self.player.max_hp * HEAL, events);
            }
            SwordId::UltimaGota => {
                let life = self.player.soul.take_all_drops();
                self.player.heal(life, events);
            }
            SwordId::Agulha => {
                for enemy in &mut self.enemies {
                    if (enemy.pos - pos).length() <= SEAM_REACH {
                        (0..SEAMS).for_each(|_| enemy.stitch());
                    }
                }
            }
            SwordId::QuebraMuro => {
                let mut landed = Vec::new();
                for enemy in &mut self.enemies {
                    let def = self.data.foe(enemy);
                    let away = enemy.pos - pos;
                    if enemy.id == id || away.length() > WALL_RADIUS + def.size {
                        continue;
                    }
                    let wave = blow.offshoot(WALL_POWER, WALL_POSTURE, 14.0, away.normalized());
                    if let Some(amount) = strike(enemy, def, &wave, events) {
                        landed.push((enemy.id, amount));
                    }
                }
                self.pull_thread(&landed, blow.sword, events);
            }
            // O arco e o cajado enchem o que guardam, além do efeito do reino.
            SwordId::FimDeTarde => {
                self.player.soul.string = MAX_STRING;
                self.finish_of_realm(realm, (id, pos, pace), blow, events);
            }
            SwordId::VelaDeOsso => {
                self.player.soul.candles = MAX_CANDLES;
                self.finish_of_realm(realm, (id, pos, pace), blow, events);
            }
            SwordId::DuasIrmas | SwordId::CaminhoLongo | SwordId::MaosVazias => {
                self.melee_finish((id, pos), blow, events);
                self.finish_of_realm(realm, (id, pos, pace), blow, events);
            }
            // As outras seguem o reino delas.
            _ => self.finish_of_realm(realm, (id, pos, pace), blow, events),
        }
    }

    /// O golpe final das armas comuns de um reino, com o alvo `id`, que estava em `pos`.
    fn finish_of_realm(
        &mut self,
        realm: Option<Realm>,
        (id, pos, pace): (EntityId, Vec2, f32),
        blow: &Blow,
        events: &mut Vec<Event>,
    ) {
        match realm {
            Some(Realm::Blood) => self.player.heal(self.player.max_hp * DRINK, events),
            Some(Realm::Forge) => {
                let pulse = blow
                    .offshoot(BURN_POWER * 2.0 / pace, 0.0, 0.0, blow.dir)
                    .amount();
                for enemy in &mut self.enemies {
                    if (enemy.pos - pos).length() <= BLAZE_RADIUS {
                        enemy.ignite(pulse, blow.sword);
                    }
                }
            }
            Some(Realm::Venom) => {
                let pulse = blow
                    .offshoot(DOSE_POWER * DOSE_PACE / pace, 0.0, 0.0, blow.dir)
                    .amount();
                if let Some(target) = self.enemies.iter_mut().find(|e| e.id == id) {
                    target.dose(MAX_DOSES, pulse, blow.sword);
                }
            }
            None => {}
        }
    }
}
