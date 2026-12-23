//! O que as técnicas deixam no mundo: cortes que voam, o muro, o fio e quem é arrastado.

use crate::combat::{Push, Shape};
use crate::data::{EnemyKind, SwordId};
use crate::enemy::{EnemyState, EntityId};
use crate::math::{Vec2, ticks};
use crate::player::{Action, AttackState, Move, PLAYER_HALF, PLAYER_RADIUS, Phase};
use crate::strike::{Blow, strike, wound};
use crate::technique::{TechniqueId, WAVE_RADIUS, WAVE_RANGE, WAVE_SPEED};
use crate::world::{Echo, Event, World};

/// Passos que o Crescente tem para achar a mão de quem o lançou.
const RETURN_STEPS: f32 = 240.0;
const SHARDS: i8 = 5;
const SHARD_SPREAD: f32 = 0.28;
const SHARD_RANGE: f32 = 96.0;
const SHARD_SPEED: f32 = 5.0;
const SHARD_RADIUS: f32 = 5.0;
const SHARD_POWER: f32 = 0.8;
const RETURNED_SPEED: f32 = 4.5;
const RETURNED_RANGE: f32 = 220.0;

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

const SMASH_POWER: f32 = 1.5;
const SMASH_POSTURE: f32 = 40.0;
/// Quanto a parede precisa segurar o inimigo para ele ser esmagado.
const SMASH_GAP: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveKind {
    /// O corte do Crescente, indo ou já voltando.
    Crescent { back: bool },
    /// Um estilhaço do muro.
    Shard,
    /// O crescente do duelista, devolvido.
    Returned,
}

/// Algo que voa e corta por onde passa.
#[derive(Clone, Debug)]
pub struct Wave {
    pub pos: Vec2,
    pub dir: Vec2,
    pub kind: WaveKind,
    /// Pixels que ainda faltam voar.
    left: f32,
    hit: Vec<EntityId>,
    blow: Blow,
}

impl Wave {
    pub(crate) fn returned(pos: Vec2, blow: Blow) -> Self {
        Wave {
            pos,
            dir: blow.dir,
            kind: WaveKind::Returned,
            left: RETURNED_RANGE,
            hit: Vec::new(),
            blow,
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
            Move::Technique(TechniqueId::Crescente) => self.waves.push(Wave {
                pos: self.player.pos,
                dir: blow.dir,
                kind: WaveKind::Crescent { back: false },
                left: WAVE_RANGE,
                hit: Vec::new(),
                blow: blow.clone(),
            }),
            Move::Technique(TechniqueId::Tremor) => {
                self.shatter(blow.dir, events);
                self.raise_rampart(blow, events);
            }
            Move::Heavy | Move::Branch(_) if blow.sword == SwordId::Agulha => {
                self.burst(&blow.sharpened(&self.player), events);
            }
            _ => {}
        }
    }

    pub(crate) fn waves_fly(&mut self, events: &mut Vec<Event>) {
        let hand = self.player.pos;
        let mut landed = Vec::new();
        let player = self.player.clone();
        for wave in &mut self.waves {
            let (speed, radius) = match wave.kind {
                WaveKind::Crescent { .. } => (WAVE_SPEED, WAVE_RADIUS),
                WaveKind::Shard => (SHARD_SPEED, SHARD_RADIUS),
                WaveKind::Returned => (RETURNED_SPEED, WAVE_RADIUS),
            };
            if wave.kind == (WaveKind::Crescent { back: true }) {
                wave.dir = (hand - wave.pos).normalized();
                wave.blow.dir = wave.dir;
            }
            let next = wave.pos + wave.dir * speed;
            wave.left -= speed;
            match wave.kind {
                WaveKind::Crescent { back: false } => {
                    let wall = self.map.solid_at(next);
                    if !wall {
                        wave.pos = next;
                    }
                    if wall || wave.left <= 0.0 {
                        wave.kind = WaveKind::Crescent { back: true };
                        wave.left = RETURN_STEPS * WAVE_SPEED;
                        wave.hit.clear();
                        continue;
                    }
                }
                WaveKind::Crescent { back: true } => {
                    wave.pos = next;
                    if (hand - next).length() <= speed * 1.5 {
                        wave.left = 0.0;
                    }
                }
                WaveKind::Shard | WaveKind::Returned => {
                    if self.map.solid_at(next) {
                        wave.left = 0.0;
                        continue;
                    }
                    wave.pos = next;
                }
            }
            for enemy in &mut self.enemies {
                let def = self.data.enemy(enemy.kind);
                let near = (enemy.pos - wave.pos).length() <= radius + def.size;
                if near && !enemy.airborne() && !wave.hit.contains(&enemy.id) {
                    wave.hit.push(enemy.id);
                    if let Some(amount) = strike(enemy, def, &wave.blow.sharpened(&player), events)
                    {
                        landed.push(((enemy.id, amount), wave.blow.sword));
                    }
                }
            }
        }
        self.waves.retain(|w| w.left > 0.0);
        for (hit, sword) in landed {
            self.player.landed_hit(true);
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
        for n in 0..SHARDS {
            let from = rampart.blocks[n as usize * rampart.blocks.len() / SHARDS as usize];
            let dir = dir.turned(f32::from(n - SHARDS / 2) * SHARD_SPREAD);
            self.waves.push(Wave {
                pos: from,
                dir,
                kind: WaveKind::Shard,
                left: SHARD_RANGE,
                hit: Vec::new(),
                blow: rampart.blow.offshoot(SHARD_POWER, 12.0, 10.0, dir),
            });
        }
        let pos = rampart.blocks[rampart.blocks.len() / 2];
        events.push(Event::RampartBroken { pos });
    }

    /// Só golpes fortes quebram o muro, para um leve não o desperdiçar no meio da luta.
    pub(crate) fn break_rampart(
        &mut self,
        attack: &AttackState,
        shape: Shape,
        blow: &Blow,
        events: &mut Vec<Event>,
    ) {
        let strong = match attack.mv {
            Move::Heavy | Move::Branch(_) | Move::Finisher => true,
            Move::Technique(id) => id != TechniqueId::Tremor,
            _ => false,
        };
        let from = self.player.pos;
        let reached = self.rampart.as_ref().is_some_and(|r| {
            let mut blocks = r.blocks.iter();
            blocks.any(|at| shape.reaches(from, blow.dir, *at, BLOCK_RADIUS))
        });
        if strong && reached {
            self.shatter(blow.dir, events);
        }
    }

    /// O muro segura quem anda. Bragar o derruba ao atacar, e fica aberto.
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
                let def = self.data.enemy(enemy.kind);
                let gap = enemy.pos - *at;
                let inside = BLOCK_RADIUS + def.size - gap.length();
                if inside <= 0.0 {
                    continue;
                }
                if enemy.kind == EnemyKind::Bragar
                    && matches!(enemy.state, EnemyState::Strike { .. })
                {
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
            let def = self.data.enemy(enemy.kind);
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
        }
        self.pull_thread(&landed, blow.sword, events);
    }

    /// A Investida leva os inimigos que acertou e os esmaga contra a parede.
    pub(crate) fn drag(&mut self, events: &mut Vec<Event>) {
        let Action::Attack(attack) = &mut self.player.action else {
            return;
        };
        let charging = attack.mv == Move::Technique(TechniqueId::Investida)
            && attack.phase() == Phase::Active
            && !attack.hit.is_empty();
        if !charging {
            return;
        }
        let dir = self.player.facing.vec();
        let last = attack.t == attack.marks().1;
        let Some(sword) = self.player.equipped[self.player.active] else {
            return;
        };
        let mut smashed = Vec::new();
        for enemy in &mut self.enemies {
            let held = attack.hit.contains(&enemy.id) && enemy.kind != EnemyKind::Bragar;
            if !held {
                continue;
            }
            let def = self.data.enemy(enemy.kind);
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
                .offshoot(SMASH_POWER, SMASH_POSTURE, 0.0, dir);
        let mut landed = Vec::new();
        for enemy in &mut self.enemies {
            if smashed.contains(&enemy.id) {
                let def = self.data.enemy(enemy.kind);
                events.push(Event::Smashed { pos: enemy.pos });
                if let Some(amount) = strike(enemy, def, &blow, events) {
                    landed.push((enemy.id, amount));
                }
            }
        }
        self.pull_thread(&landed, sword, events);
    }
}
