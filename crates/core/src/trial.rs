//! As provações: três ondas de inimigos que guardam uma espada que não é de chefe.

use crate::data::EnemyKind::{self, *};
use crate::data::SwordId;
use crate::enemy::{EnemyState, EntityId};
use crate::map::{Marker, TILE};
use crate::math::{Vec2, ticks, vec2};
use crate::world::{Event, World};

/// Sair desta distância é desistir.
pub const TRIAL_REACH: f32 = 230.0;
/// A pausa antes de cada onda.
const BREATH_S: f32 = 1.4;
/// A que distância do prêmio os inimigos aparecem.
const RINGS: [f32; 4] = [84.0, 68.0, 52.0, 36.0];

/// Meio corpo do maior inimigo de uma onda.
const BODY: f32 = 9.0;

/// Uma provação em andamento.
#[derive(Clone, Debug)]
pub struct Trial {
    /// O baú ou a pedra que a começou.
    pub prize: Marker,
    pub at: Vec2,
    /// A onda atual, a partir de zero.
    pub wave: usize,
    pub(crate) sword: SwordId,
    foes: Vec<EntityId>,
    /// Passos até a onda aparecer.
    wait: u32,
}

impl Trial {
    pub fn waves(prize: Marker) -> &'static [&'static [EnemyKind]] {
        match prize {
            // A oeste, a matilha.
            Marker::Chest(0) => &[
                &[Wolf, Wolf, Wolf],
                &[Skeleton, Wolf, Wolf],
                &[Skeleton, Skeleton, Wolf, Wolf],
            ],
            // A leste, os mortos.
            Marker::Chest(_) => &[
                &[Skeleton, Skeleton],
                &[Skeleton, Skeleton, Wolf],
                &[Skeleton, Skeleton, Skeleton, Slime, Slime],
            ],
            // Nas ruínas, a Jardineira.
            _ => &[
                &[Skeleton, Skeleton],
                &[Skeleton, Wolf, Wolf, Skeleton],
                &[Gardener],
            ],
        }
    }
}

impl World {
    pub(crate) fn fits_on(&self, ground: &[bool], p: Vec2, body: f32, dry: bool) -> bool {
        let open = |at: Vec2| {
            let i = (at.y / TILE) as usize * self.map.w + (at.x / TILE) as usize;
            !self.map.solid_at(at) && ground.get(i) == Some(&true) && (!dry || !self.green_at(at))
        };
        // O corpo pode cobrir um bloco inteiro entre os cantos.
        let offsets = [-body, 0.0, body];
        offsets.iter().all(|&x| offsets.iter().all(|&y| open(p + vec2(x, y))))
    }

    pub(crate) fn begin_trial(&mut self, prize: Marker, sword: SwordId, events: &mut Vec<Event>) {
        let Some(at) = self.map.first(prize) else {
            return;
        };
        self.trial = Some(Trial {
            prize,
            at,
            wave: 0,
            sword,
            foes: Vec::new(),
            wait: ticks(BREATH_S),
        });
        events.push(Event::TrialWave(0));
    }

    /// Anda com a provação: chama a próxima onda, entrega a espada ou percebe que o jogador saiu.
    pub(crate) fn watch_trial(&mut self, events: &mut Vec<Event>) {
        let Some(mut trial) = self.trial.take() else {
            return;
        };
        if !self.player.alive() {
            // Ao acordar, todos já voltaram para os seus lugares.
            return;
        }
        if (self.player.pos - trial.at).length() > TRIAL_REACH {
            self.enemies.retain(|e| !trial.foes.contains(&e.id));
            events.push(Event::TrialLost);
            return;
        }
        // Quem veio pela espada não desiste dela.
        for foe in &mut self.enemies {
            if foe.state == EnemyState::Idle && trial.foes.contains(&foe.id) {
                foe.state = EnemyState::Chase;
            }
        }
        if trial.wait > 0 {
            trial.wait -= 1;
            if trial.wait == 0 {
                self.call_wave(&mut trial);
            }
        } else if !self.enemies.iter().any(|e| trial.foes.contains(&e.id)) {
            trial.wave += 1;
            if trial.wave == Trial::waves(trial.prize).len() {
                match trial.prize {
                    Marker::Chest(n) => self.flags.chests[usize::from(n)] = true,
                    _ => self.flags.stone = true,
                }
                let level = self.place.area_level().unwrap_or_else(|| {
                    Trial::waves(trial.prize).iter().flat_map(|wave| wave.iter())
                        .map(|&kind| self.data.enemy(kind).level).max().unwrap_or(1)
                });
                self.find_sword(trial.sword, level, events);
                return;
            }
            trial.wait = ticks(BREATH_S);
            events.push(Event::TrialWave(trial.wave));
        }
        self.trial = Some(trial);
    }

    /// Põe a onda em volta do prêmio, só onde dá para chegar a pé.
    fn call_wave(&mut self, trial: &mut Trial) {
        let kinds = Trial::waves(trial.prize)[trial.wave];
        let ground = self.map.flood(self.player.pos);
        let free = |p| self.fits_on(&ground, p, BODY, false);
        let mut spots = Vec::new();
        for (n, _) in kinds.iter().enumerate() {
            let turn = n as f32 / kinds.len() as f32 * std::f32::consts::TAU + 0.6;
            let ways = (0..12).flat_map(|k| {
                let turn = turn + k as f32 * 0.52;
                RINGS.map(|far| trial.at + vec2(turn.cos(), turn.sin()) * far)
            });
            // Nunca em cima do jogador, para o primeiro golpe ter aviso.
            let apart = |p: &Vec2| (*p - self.player.pos).length() > 30.0;
            let found = ways.filter(|p| free(*p)).find(apart);
            spots.push(found.unwrap_or(trial.at + vec2(0.0, TILE)));
        }
        trial.foes = kinds
            .iter()
            .zip(spots)
            .map(|(kind, at)| {
                let id = self.spawn(*kind, at);
                if let Some(foe) = self.enemies.last_mut() {
                    foe.state = EnemyState::Chase;
                }
                id
            })
            .collect();
    }
}
