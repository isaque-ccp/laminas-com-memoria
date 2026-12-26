//! O que as técnicas deixam no mundo: cortes que voam, o muro, o fio e quem é arrastado.

use crate::ailment::Theme;
use crate::branch::Branch;
use crate::combat::{Push, Shape};
use crate::data::{EnemyDef, SwordId};
use crate::enemy::{Enemy, EnemyState, EntityId};
use crate::map::Map;
use crate::math::{Vec2, ticks};
use crate::modifier::ModId;
use crate::player::{Action, AttackState, Move, PLAYER_HALF, PLAYER_RADIUS, Phase};
use crate::ranged::Shaft;
use crate::strike::{Blow, land, strike, wound};
use crate::skill::{
    FIREBALL_RADIUS, GUST_RANGE,
    LAMINA_RUBRA_RADIUS, LAMINA_RUBRA_RANGE, LAMINA_RUBRA_SPEED, RISCO_RADIUS, RISCO_RANGE,
    RISCO_SPEED, SERPENT_BITES, SERPENT_RADIUS, SERPENT_RANGE, SERPENT_SPEED, SkillId, TIDE_DEPTH,
    TIDE_DRINK, TIDE_HALF, TIDE_MOST, TIDE_RANGE, TIDE_SPEED, WAVE_RADIUS, WAVE_RANGE, WAVE_SPEED,
};
use crate::world::{DOSE_POWER, Echo, Event, World};

/// Passos que o Crescente tem para achar a mão de quem o lançou.
const RETURN_STEPS: f32 = 240.0;
const SHARDS: i8 = 5;
const SHARD_SPREAD: f32 = 0.28;
const SHARD_RANGE: f32 = 96.0;
const SHARD_SPEED: f32 = 5.0;
const SHARD_RADIUS: f32 = 5.0;
// Frações do golpe original para que os efeitos também acompanhem a velocidade da arma.
const SHARD_POWER: f32 = 0.8;
const TREMOR_POWER: f32 = 1.5;
const RETURNED_SPEED: f32 = 4.5;
const RETURNED_RANGE: f32 = 220.0;

/// Quanto a flecha e o orbe das skills voam, no total e por passo, e o tamanho de cada um. Os das
/// armas estão em `ranged.rs`.
const KUNAI_RANGE: f32 = 170.0;
const KUNAI_SPEED: f32 = 10.0;
pub(crate) const KUNAI_RADIUS: f32 = 2.0;
const ARROW_RANGE: f32 = 150.0;
const ARROW_SPEED: f32 = 6.0;
pub(crate) const ARROW_RADIUS: f32 = 4.0;
const FIREBALL_RANGE: f32 = 140.0;
const GUST_PUSH: f32 = 48.0;
const GUST_SPEED: f32 = 4.0;
pub(crate) const ORB_SPEED: f32 = 3.0;
pub(crate) const ORB_RADIUS: f32 = 6.0;
pub(crate) const DAGGER_RADIUS: f32 = 5.0;

/// Até onde a Presa viva enxerga, quanto vira por passo e quantos passos entre uma mordida e outra.
const SERPENT_SIGHT: f32 = 170.0;
const SERPENT_TURN: f32 = 0.17;
const SERPENT_REST: u32 = 16;
const SERPENT_DOSE_SHARE: f32 = DOSE_POWER / 0.9;

/// Duração do muro e distância dele até quem o ergueu.
pub const RAMPART_S: f32 = 6.0;
const RAMPART_AHEAD: f32 = 30.0;
const BLOCK_GAP: f32 = 15.0;
pub const BLOCK_RADIUS: f32 = 8.0;

pub const THREAD_S: f32 = 5.0;
const THREAD_REACH: f32 = 80.0;
const THREAD_FRIENDS: usize = 3;
const THREAD_PULL: f32 = 10.0;
/// Parte do dano que passa pelo fio.
const THREAD_SHARE: f32 = 0.5;

const BURST_REACH: f32 = 140.0;
const BURST_POWER: f32 = 0.35;
const BURST_PULL: f32 = 8.0;

const SMASH_SHARE: f32 = 1.5 / 2.0;
const SMASH_POSTURE: f32 = 40.0;
/// Quanto a parede precisa segurar o inimigo para ele ser esmagado.
const SMASH_GAP: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveKind {
    Risco,
    /// O corte pesado da Lâmina Rubra.
    LaminaRubra,
    /// O corte do Crescente, indo ou já voltando.
    Crescent { back: bool },
    /// Um estilhaço do muro.
    Shard,
    /// O crescente do duelista, devolvido.
    Returned,
    /// A Maré Rubra, larga e que cura.
    Tide,
    Gust,
    /// A Presa viva, que procura quem morder.
    Serpent,
    Kunai,
    /// A flecha do arco e o orbe do cajado.
    Arrow,
    Orb,
    /// A adaga atirada, que voa por `daggers_fly`.
    Dagger,
}

/// Algo que voa e corta por onde passa.
#[derive(Clone, Debug)]
pub struct Wave {
    pub pos: Vec2,
    pub dir: Vec2,
    pub kind: WaveKind,
    /// Pixels que ainda faltam voar.
    pub(crate) left: f32,
    pub(crate) returning: bool,
    pub(crate) hit: Vec<EntityId>,
    pub(crate) blow: Blow,
    /// Vida que a Maré Rubra já devolveu.
    drunk: f32,
    /// Mordidas que a Presa viva já deu, e passos até a próxima.
    pub(crate) bites: u8,
    pub(crate) rest: u32,
    /// Só os disparos do arco e do cajado: voam por `shafts_fly`.
    pub(crate) shaft: Option<Shaft>,
}

impl Wave {
    pub(crate) fn returned(pos: Vec2, blow: Blow) -> Self {
        Wave::new(pos, WaveKind::Returned, RETURNED_RANGE, blow)
    }

    /// Algo que voa `range` pixels para onde o golpe aponta.
    pub(crate) fn new(pos: Vec2, kind: WaveKind, range: f32, blow: Blow) -> Self {
        Wave {
            pos,
            dir: blow.dir,
            kind,
            left: range,
            returning: false,
            hit: Vec::new(),
            blow,
            drunk: 0.0,
            bites: 0,
            rest: 0,
            shaft: None,
        }
    }

    fn turn_back(&mut self, speed: f32) {
        self.returning = true;
        self.blow.mods.turn_back();
        if let WaveKind::Crescent { back } = &mut self.kind {
            *back = true;
        }
        self.left = RETURN_STEPS * speed;
        self.hit.clear();
    }

    pub fn fireball(&self) -> bool {
        self.kind == WaveKind::Orb && self.shaft.is_none()
    }

    pub fn returning(&self) -> bool {
        self.returning
    }

    /// O modificador de efeito que foi com este disparo.
    pub fn effect(&self) -> Option<ModId> {
        self.blow.mods.effect()
    }

    /// Quanto a Área de quem o soltou aumenta a largura da onda e a explosão.
    pub fn grow(&self) -> f32 {
        1.0 + self.blow.ail.area
    }

    /// Se toca um corpo de raio `size` em `at`.
    fn touches(&self, at: Vec2, size: f32) -> bool {
        let to = at - self.pos;
        let radius = match self.kind {
            WaveKind::Tide | WaveKind::Gust => {
                let ahead = to.dot(self.dir);
                let aside = (to - self.dir * ahead).length();
                let grow = self.grow();
                return ahead.abs() <= TIDE_DEPTH * grow + size
                    && aside <= TIDE_HALF * grow + size;
            }
            WaveKind::Risco => RISCO_RADIUS,
            WaveKind::LaminaRubra => LAMINA_RUBRA_RADIUS,
            WaveKind::Shard => SHARD_RADIUS,
            WaveKind::Serpent => SERPENT_RADIUS,
            WaveKind::Crescent { .. } | WaveKind::Returned => WAVE_RADIUS,
            WaveKind::Kunai => KUNAI_RADIUS,
            WaveKind::Arrow => ARROW_RADIUS,
            WaveKind::Orb => ORB_RADIUS,
            WaveKind::Dagger => DAGGER_RADIUS,
        };
        to.length() <= radius + size
    }

    fn gust(
        &self,
        enemy: &mut Enemy,
        def: &EnemyDef,
        map: &Map,
        hand: Vec2,
        blow: &Blow,
        events: &mut Vec<Event>,
    ) -> Option<i32> {
        if enemy.elite() || enemy.frozen() || enemy.hp <= 0.0 {
            return None;
        }
        let delta = if self.returning {
            let to = hand - enemy.pos;
            to.normalized() * to.length().min(GUST_PUSH)
        } else {
            blow.dir * GUST_PUSH
        };
        let goal = enemy.pos + delta;
        enemy.shift(def, map, delta);
        if (goal - enemy.pos).length() <= SMASH_GAP {
            return None;
        }
        let power = blow.damage.mv * SMASH_SHARE * blow.mods.form_power();
        let mut smash = blow.offshoot(power, SMASH_POSTURE, 0.0, blow.dir);
        // O Leque já marcou o alvo e o efeito já foi aplicado pela rajada.
        smash.mods = Default::default();
        smash_wall(enemy, def, &smash, events)
    }

    /// Se passa por cima de uma poça de raio `radius` em `at`.
    pub(crate) fn washes(&self, at: Vec2, radius: f32) -> bool {
        match self.kind {
            WaveKind::Tide | WaveKind::Gust => self.touches(at, radius),
            _ => (self.pos - at).length() < radius,
        }
    }
}

/// O muro do Tremor.
#[derive(Clone, Debug)]
pub struct Rampart {
    pub blocks: Vec<Vec2>,
    pub left: u32,
    blow: Blow,
}

/// O fio que costura inimigos uns aos outros.
#[derive(Clone, Debug)]
pub struct Thread {
    pub ids: Vec<EntityId>,
    pub left: u32,
}

impl World {
    /// O que um golpe solta no primeiro passo do corte. O que voa se afia só quando acerta.
    pub(crate) fn unleash(&mut self, mv: Move, blow: &Blow, events: &mut Vec<Event>) {
        match mv {
            Move::Skill(SkillId::Risco) => self.launch(WaveKind::Risco, RISCO_RANGE, blow),
            Move::Skill(SkillId::LaminaRubra) => {
                self.launch(WaveKind::LaminaRubra, LAMINA_RUBRA_RANGE, blow);
            }
            Move::Skill(SkillId::Crescente) => {
                self.launch(WaveKind::Crescent { back: false }, WAVE_RANGE, blow);
            }
            Move::Skill(SkillId::MareRubra) => self.launch(WaveKind::Tide, TIDE_RANGE, blow),
            Move::Skill(SkillId::SerpenteViva) => self.launch(WaveKind::Serpent, SERPENT_RANGE, blow),
            Move::Skill(SkillId::Tremor) => {
                self.shatter(blow.dir, events);
                self.raise_rampart(blow, events);
            }
            Move::Skill(SkillId::Kunai) => self.launch(WaveKind::Kunai, KUNAI_RANGE, blow),
            Move::Skill(SkillId::TiroRecuado) => {
                self.launch(WaveKind::Arrow, ARROW_RANGE, blow);
            }
            Move::Skill(SkillId::BolaDeFogo) => self.launch(WaveKind::Orb, FIREBALL_RANGE, blow),
            Move::Skill(SkillId::PalmaDeVento) => self.launch(WaveKind::Gust, GUST_RANGE, blow),
            Move::Light(_) | Move::Heavy | Move::Branch(_) | Move::Transition
                if self.data.sword(blow.sword).kind.shoots() =>
            {
                self.loose(mv, blow, events);
            }
            Move::Heavy | Move::Branch(Branch::PoleVault) => {
                if blow.sword == SwordId::Agulha {
                    let blow = blow.sharpened(&self.player).braced(&self.player);
                    self.burst(&blow, events);
                } else {
                    self.melee_unleash(mv, blow, events);
                }
            }
            Move::Branch(_) if blow.sword == SwordId::Agulha => {
                let blow = blow.sharpened(&self.player).braced(&self.player);
                self.burst(&blow, events);
            }
            _ => {}
        }
    }

    fn launch(&mut self, kind: WaveKind, range: f32, blow: &Blow) {
        let (range, angles) = blow.mods.shots(range);
        for &angle in angles {
            let mut shot = blow.clone();
            shot.dir = shot.dir.turned(angle);
            self.waves.push(Wave::new(self.player.pos, kind, range, shot));
        }
    }

    pub(crate) fn waves_fly(&mut self, events: &mut Vec<Event>) {
        self.shafts_fly(events);
        self.daggers_fly(events);
        let hand = self.player.pos;
        let (mut landed, mut drunk) = (Vec::new(), 0.0);
        let mut player = self.player.clone();
        for wave in self.waves.iter_mut().filter(|w| w.shaft.is_none()) {
            if wave.kind == WaveKind::Dagger {
                continue;
            }
            let speed = match wave.kind {
                WaveKind::Crescent { .. } => WAVE_SPEED,
                WaveKind::Risco => RISCO_SPEED,
                WaveKind::LaminaRubra => LAMINA_RUBRA_SPEED,
                WaveKind::Shard => SHARD_SPEED,
                WaveKind::Returned => RETURNED_SPEED,
                WaveKind::Tide => TIDE_SPEED,
                WaveKind::Gust => GUST_SPEED,
                WaveKind::Serpent => SERPENT_SPEED,
                WaveKind::Kunai => KUNAI_SPEED,
                WaveKind::Arrow => ARROW_SPEED,
                WaveKind::Orb => ORB_SPEED,
                WaveKind::Dagger => 0.0,
            };
            if wave.kind == WaveKind::Serpent {
                wave.rest = wave.rest.saturating_sub(1);
                let seen = self.enemies.iter().filter(|e| e.hp > 0.0 && !e.airborne());
                let seen = seen.map(|e| e.pos - wave.pos);
                let prey = seen.min_by(|a, b| a.length().total_cmp(&b.length()));
                // Depois de morder ela segue reto um pouco, para dar a volta.
                let prey = prey.filter(|to| wave.rest == 0 && to.length() < SERPENT_SIGHT);
                if let Some(to) = prey {
                    let gap = (wave.dir.x * to.y - wave.dir.y * to.x).atan2(wave.dir.dot(to));
                    wave.dir = wave.dir.turned(gap.clamp(-SERPENT_TURN, SERPENT_TURN));
                    wave.blow.dir = wave.dir;
                }
            }
            if wave.returning {
                wave.dir = (hand - wave.pos).normalized();
                wave.blow.dir = wave.dir;
            }
            let from = wave.pos;
            let step = if wave.fireball() {
                speed.min(wave.left)
            } else {
                speed
            };
            let next = wave.pos + wave.dir * step;
            wave.left -= speed;
            if wave.returning {
                wave.pos = next;
                if (hand - next).length() <= speed * 1.5 {
                    wave.left = 0.0;
                }
            } else {
                // O que voa alto passa por cima da água funda, como os disparos das armas.
                let wall = match wave.kind {
                    WaveKind::Kunai | WaveKind::Arrow | WaveKind::Orb => self.map.stops_shots(next),
                    _ => self.map.solid_at(next),
                };
                if !wall {
                    wave.pos = next;
                }
                let turns = matches!(wave.kind, WaveKind::Crescent { .. })
                    || wave.blow.mods.form() == Some(ModId::Retorno);
                if turns && (wall || wave.left <= 0.0) {
                    wave.turn_back(speed);
                    continue;
                }
                if wall && wave.fireball() {
                    wave.left = 0.0;
                } else if wall {
                    if wave.kind == WaveKind::Serpent {
                        // Dá a volta em vez de se quebrar na parede.
                        (wave.dir, wave.rest) = (wave.dir * -1.0, 0);
                    } else {
                        wave.left = 0.0;
                    }
                    continue;
                }
            }
            if wave.fireball() {
                let contact = self.enemies.iter().any(|enemy| {
                    enemy.hp > 0.0
                        && (!enemy.airborne() || enemy.kind.boss())
                        && enemy
                            .touched(self.data.foe(enemy).size, wave.pos, |at, size| {
                                wave.touches(at, size) && self.map.clear(wave.pos, at)
                            })
                            .is_some()
                });
                if !contact && wave.left > 0.0 {
                    continue;
                }
                wave.left = 0.0;
                events.push(Event::Blast {
                    pos: wave.pos,
                    radius: FIREBALL_RADIUS * wave.grow(),
                });
            }
            let single = matches!(wave.kind, WaveKind::Kunai | WaveKind::Arrow);
            // Depois de acertar na volta, só falta chegar à mão.
            if single && !wave.hit.is_empty() {
                continue;
            }
            let first = if single {
                self.enemies
                    .iter()
                    .filter(|e| e.hp > 0.0 && !e.airborne())
                    .filter_map(|enemy| {
                        let size = self.data.foe(enemy).size;
                        let touch = enemy.touched(size, from, |at, size| {
                            // O kunai pode atravessar um alvo pequeno entre dois passos.
                            let along = (at - from).dot(wave.dir).clamp(0.0, speed);
                            (at - (from + wave.dir * along)).length() <= wave.radius() + size
                        })?;
                        Some((enemy.id, touch))
                    })
                    .min_by(|(_, a), (_, b)| {
                        (a.at - from).length().total_cmp(&(b.at - from).length())
                    })
            } else {
                None
            };
            for enemy in &mut self.enemies {
                let def = self.data.foe(enemy);
                let touch = if single {
                    first
                        .filter(|(id, _)| *id == enemy.id)
                        .map(|(_, touch)| touch)
                } else {
                    // O alcance pelas pontas não atravessa paredes.
                    enemy.touched(def.size, wave.pos, |at, size| {
                        if wave.fireball() {
                            return (at - wave.pos).length() <= FIREBALL_RADIUS * wave.grow()
                                && self.map.clear(wave.pos, at);
                        }
                        wave.touches(at, size)
                            && (!matches!(wave.kind, WaveKind::Tide | WaveKind::Gust)
                                || self.map.clear(wave.pos, at))
                    })
                };
                let free = !enemy.airborne() && !wave.hit.contains(&enemy.id) && wave.rest == 0;
                // O último passo ainda corta; só a serpente some na última mordida.
                let alive = wave.kind != WaveKind::Serpent || wave.left > 0.0;
                if let Some(touch) = touch.filter(|_| free && alive) {
                    let mut blow = wave.blow.sharpened(&player).braced(&player);
                    if matches!(wave.kind, WaveKind::Kunai | WaveKind::Arrow | WaveKind::Orb) {
                        blow.ranged = true;
                    }
                    if wave.fireball() && touch.at != wave.pos {
                        blow.dir = (touch.at - wave.pos).normalized();
                    }
                    if wave.kind == WaveKind::Serpent {
                        (wave.bites, wave.rest) = (wave.bites + 1, SERPENT_REST);
                        if wave.bites == SERPENT_BITES {
                            wave.left = 0.0;
                        }
                    } else {
                        wave.hit.push(enemy.id);
                    }
                    if let Some(amount) = land(&mut self.player, enemy, def, (touch, &blow), events)
                    {
                        if wave.kind == WaveKind::Kunai && !enemy.elite() {
                            enemy.rooted = ticks(1.0);
                            if !enemy.stunned() {
                                enemy.state = EnemyState::Recover { left: enemy.rooted };
                            }
                        }
                        if wave.kind == WaveKind::Serpent
                            && !blow.pillars.forbids_ailment(Theme::Venom)
                        {
                            let power = wave.blow.damage.mv
                                * SERPENT_DOSE_SHARE
                                * crate::deeds_b::dose_mult(&blow);
                            enemy.dose(
                                1,
                                blow.pulse(power, Theme::Venom),
                                blow.pillars.max_doses(),
                            );
                        }
                        landed.push(((enemy.id, amount), wave.blow.sword));
                        if wave.kind == WaveKind::Gust
                            && let Some(extra) =
                                wave.gust(enemy, def, &self.map, hand, &blow, events)
                        {
                            landed.push(((enemy.id, extra), blow.sword));
                        }
                        player.relic.take_bastion(blow.stamp);
                        if wave.kind == WaveKind::Tide {
                            let room = player.max_hp * TIDE_MOST - wave.drunk;
                            let life = (amount as f32 * TIDE_DRINK).min(room);
                            wave.drunk += life;
                            drunk += life;
                        }
                    }
                    if single {
                        if !wave.returning && wave.blow.mods.form() == Some(ModId::Retorno) {
                            // A volta sai do alvo, mesmo quando a ida só roçou a borda dele.
                            wave.pos = touch.at;
                            wave.turn_back(speed);
                        } else if !wave.returning {
                            wave.left = 0.0;
                        }
                        break;
                    }
                }
            }
        }
        self.waves.retain(|w| w.left > 0.0);
        self.player.heal(drunk, events);
        self.player.relic = player.relic;
        for (hit, sword) in landed {
            // Estes cortes vêm todos de skills, até o devolvido e os estilhaços: não rendem mana.
            self.player.landed_hit(None, events);
            self.pull_thread(&[hit], sword, events);
        }
    }

    fn raise_rampart(&mut self, blow: &Blow, events: &mut Vec<Event>) {
        let middle = self.player.pos + blow.dir * RAMPART_AHEAD;
        let side = blow.dir.turned(std::f32::consts::FRAC_PI_2);
        let blocks: Vec<Vec2> = [-1.0, 0.0, 1.0]
            .map(|n| middle + side * (n * BLOCK_GAP))
            .into_iter()
            .filter(|at| !self.map.solid_at(*at))
            .collect();
        if blocks.is_empty() {
            return;
        }
        self.rampart = Some(Rampart {
            blocks,
            left: ticks(RAMPART_S),
            blow: blow.clone(),
        });
        events.push(Event::RampartRaised { pos: middle });
    }

    /// Quebra o muro, se houver um, e lança os estilhaços para `dir`.
    fn shatter(&mut self, dir: Vec2, events: &mut Vec<Event>) {
        let Some(rampart) = self.rampart.take() else {
            return;
        };
        let power = rampart.blow.damage.mv / TREMOR_POWER * SHARD_POWER;
        for n in 0..SHARDS {
            let from = rampart.blocks[n as usize * rampart.blocks.len() / SHARDS as usize];
            let dir = dir.turned(f32::from(n - SHARDS / 2) * SHARD_SPREAD);
            let mut blow = rampart.blow.offshoot(power, 12.0, 10.0, dir);
            // O muro espera por segundos: os estilhaços já não são o ataque que o ergueu.
            blow.stamp = None;
            self.waves
                .push(Wave::new(from, WaveKind::Shard, SHARD_RANGE, blow));
        }
        let pos = rampart.blocks[rampart.blocks.len() / 2];
        events.push(Event::RampartBroken { pos });
    }

    /// Só golpes fortes quebram o muro, para um leve não o desperdiçar no meio da luta.
    pub(crate) fn break_rampart(
        &mut self,
        attack: &AttackState,
        from: Vec2,
        shape: Shape,
        blow: &Blow,
        events: &mut Vec<Event>,
    ) {
        let strong = match attack.mv {
            Move::Heavy | Move::Branch(_) | Move::Finisher => true,
            Move::Skill(id) => id != SkillId::Tremor,
            _ => false,
        };
        let reached = self.rampart.as_ref().is_some_and(|r| {
            let mut blocks = r.blocks.iter();
            blocks.any(|at| shape.reaches(from, blow.dir, *at, BLOCK_RADIUS))
        });
        if strong && reached {
            self.shatter(blow.dir, events);
        }
    }

    /// O muro segura quem anda. Um chefe o derruba ao atacar, e fica aberto.
    pub(crate) fn hold_rampart(&mut self, events: &mut Vec<Event>) {
        let Some(rampart) = &mut self.rampart else {
            return;
        };
        rampart.left -= 1;
        let mut fell = None;
        for at in &rampart.blocks {
            for enemy in &mut self.enemies {
                if matches!(enemy.state, EnemyState::Return { .. }) || enemy.airborne() {
                    continue;
                }
                let def = self.data.foe(enemy);
                let gap = enemy.pos - *at;
                let inside = BLOCK_RADIUS + def.size - gap.length();
                if inside <= 0.0 {
                    continue;
                }
                if enemy.kind.boss() && matches!(enemy.state, EnemyState::Strike { .. }) {
                    enemy.stagger(def);
                    fell = Some(*at);
                }
                enemy.shift(def, &self.map, gap.normalized() * inside);
            }
            let gap = self.player.pos - *at;
            let inside = BLOCK_RADIUS + PLAYER_RADIUS - gap.length();
            if inside > 0.0 && self.player.action == Action::Free {
                let out = gap.normalized() * inside;
                self.player.pos = self.map.slide(self.player.pos, PLAYER_HALF, out);
            }
        }
        if let Some(pos) = fell {
            events.push(Event::RampartBroken { pos });
        }
        if fell.is_some() || self.rampart.as_ref().is_some_and(|r| r.left == 0) {
            self.rampart = None;
        }
    }

    /// Costura o inimigo aos mais próximos dele e os puxa para perto.
    pub(crate) fn sew(&mut self, id: EntityId) {
        if let Some(thread) = &mut self.thread
            && thread.ids.contains(&id)
        {
            thread.left = ticks(THREAD_S);
            return;
        }
        let Some(center) = self.enemies.iter().find(|e| e.id == id).map(|e| e.pos) else {
            return;
        };
        let mut near: Vec<(f32, EntityId)> = self
            .enemies
            .iter()
            .filter(|e| e.id != id && e.hp > 0.0)
            .map(|e| ((e.pos - center).length(), e.id))
            .filter(|(far, _)| *far <= THREAD_REACH)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(THREAD_FRIENDS);
        if near.is_empty() {
            return;
        }
        let mut ids = vec![id];
        for (_, friend) in near {
            ids.push(friend);
            if let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == friend) {
                enemy.alert();
                enemy.push = Push::new((center - enemy.pos).normalized(), THREAD_PULL);
            }
        }
        self.thread = Some(Thread {
            ids,
            left: ticks(THREAD_S),
        });
    }

    /// Passa metade do dano de cada costurado aos outros.
    pub(crate) fn pull_thread(
        &mut self,
        landed: &[(EntityId, i32)],
        sword: SwordId,
        events: &mut Vec<Event>,
    ) {
        let Some(thread) = &self.thread else { return };
        for (id, amount) in landed {
            if !thread.ids.contains(id) {
                continue;
            }
            let share = ((*amount as f32 * THREAD_SHARE).round() as i32).max(1);
            for enemy in &mut self.enemies {
                if enemy.id != *id && thread.ids.contains(&enemy.id) {
                    wound(enemy, (share, sword), Echo::Thread, events);
                }
            }
        }
    }

    /// O fio se desfaz com o tempo ou quando sobra um só.
    pub(crate) fn wear_thread(&mut self) {
        let Some(thread) = &mut self.thread else {
            return;
        };
        thread.left -= 1;
        thread
            .ids
            .retain(|id| self.enemies.iter().any(|e| e.id == *id));
        if thread.left == 0 || thread.ids.len() < 2 {
            self.thread = None;
        }
    }

    /// Estoura todos os pontos da Agulha por perto e puxa quem os levava.
    fn burst(&mut self, blow: &Blow, events: &mut Vec<Event>) {
        let from = self.player.pos;
        let mut landed = Vec::new();
        for enemy in &mut self.enemies {
            let toward = from - enemy.pos;
            if enemy.stitches == 0 || toward.length() > BURST_REACH || enemy.airborne() {
                continue;
            }
            let stitches = std::mem::take(&mut enemy.stitches);
            let power = BURST_POWER * f32::from(stitches);
            let pull = blow.offshoot(power, 0.0, BURST_PULL, toward.normalized());
            let def = self.data.foe(enemy);
            events.push(Event::Burst {
                pos: enemy.pos,
                stitches,
            });
            if let Some(amount) = strike(enemy, def, &pull, events) {
                landed.push((enemy.id, amount));
            }
        }
        if !landed.is_empty() {
            self.player.focus = 0;
            self.player.relic.take_bastion(blow.stamp);
        }
        self.pull_thread(&landed, blow.sword, events);
    }

    /// A Investida leva os inimigos que acertou e os esmaga contra a parede.
    pub(crate) fn drag(&mut self, events: &mut Vec<Event>) {
        let Action::Attack(attack) = &mut self.player.action else {
            return;
        };
        let charging = attack.mv == Move::Skill(SkillId::Investida)
            && attack.phase() == Phase::Active
            && !attack.hit.is_empty();
        if !charging {
            return;
        }
        let dir = self.player.facing.vec();
        let last = attack.t == attack.marks().1;
        let sword = attack.sword;
        let power = attack.cast.power * SMASH_SHARE;
        let mut smashed = Vec::new();
        for enemy in &mut self.enemies {
            let held = attack.hit.contains(&enemy.id) && !enemy.elite() && !enemy.frozen();
            if !held {
                continue;
            }
            let def = self.data.foe(enemy);
            let goal = self.player.pos + dir * (PLAYER_RADIUS + def.size + 2.0);
            enemy.rooted = 0;
            enemy.shift(def, &self.map, goal - enemy.pos);
            enemy.stagger(def);
            enemy.push = if last {
                Push::new(dir, 16.0)
            } else {
                Push::default()
            };
            let stuck = (goal - enemy.pos).length() > SMASH_GAP;
            if stuck && !attack.smashed.contains(&enemy.id) {
                attack.smashed.push(enemy.id);
                smashed.push(enemy.id);
            }
        }
        if smashed.is_empty() {
            return;
        }
        let blow =
            crate::strike::blow_of(&attack.clone(), &self.player, self.data.sword(sword), dir)
                .braced(&self.player)
                .offshoot(power, SMASH_POSTURE, 0.0, dir);
        let mut landed = Vec::new();
        for enemy in &mut self.enemies {
            if smashed.contains(&enemy.id) {
                let def = self.data.foe(enemy);
                if let Some(amount) = smash_wall(enemy, def, &blow, events) {
                    landed.push((enemy.id, amount));
                }
            }
        }
        if !landed.is_empty() {
            self.player.relic.take_bastion(blow.stamp);
        }
        self.pull_thread(&landed, sword, events);
    }
}

fn smash_wall(
    enemy: &mut Enemy,
    def: &EnemyDef,
    blow: &Blow,
    events: &mut Vec<Event>,
) -> Option<i32> {
    events.push(Event::Smashed { pos: enemy.pos });
    strike(enemy, def, blow, events)
}
