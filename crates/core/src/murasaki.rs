//! Os golpes de Murasaki, a Serpente. O corpo dela na partida é a cabeça, e os anéis a seguem.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::blood::{Burst, roomy};
use crate::boss::{Boss, BossMove, BossStep, Plan, Stage};
use crate::data::{EnemyDef, GameData, MurasakiDef};
use crate::enemy::{COIL_GAP, Enemy, EnemyState, coil_size};
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::{Action, PLAYER_HALF, PLAYER_RADIUS};
use crate::world::{Event, World};

const PHASE_ONE: [Plan; 6] = [
    &[BossMove::Bite],
    &[BossMove::Spit, BossMove::Bite],
    &[BossMove::Tail, BossMove::Bite],
    &[BossMove::Burrow],
    &[BossMove::Coil],
    &[BossMove::Breath],
];
const PHASE_TWO: [Plan; 6] = [
    &[BossMove::Bite, BossMove::Bite],
    &[BossMove::Spit, BossMove::Tail],
    &[BossMove::Burrow, BossMove::Bite],
    &[BossMove::Coil],
    &[BossMove::Tail, BossMove::Spit, BossMove::Bite],
    &[BossMove::Breath, BossMove::Bite],
];
const PHASE_THREE: [Plan; 6] = [
    &[BossMove::Bite, BossMove::Coil],
    &[BossMove::Spit, BossMove::Bite, BossMove::Coil],
    &[BossMove::Burrow, BossMove::Burrow],
    &[BossMove::Tail, BossMove::Bite],
    &[BossMove::Burrow, BossMove::Tail, BossMove::Spit],
    &[BossMove::Breath, BossMove::Breath],
];
/// Quanto ela vira por passo, em radianos, andando e mirando.
const TURN: f32 = 0.075;
const TAKE_AIM: f32 = 0.16;
/// Se não chegar perto nesse tempo, dá o bote assim mesmo.
const HUNT_S: f32 = 2.2;
/// A parte da corrida do cerco em que ela ainda se aproxima.
const CLOSING: f32 = 0.42;
/// Folga entre o jogador preso e o corpo dela.
const RING_ROOM: f32 = 14.0;
/// Metade da largura da rabada.
const TAIL_HALF: f32 = 7.0;
/// Quantas vezes tenta achar lugar para cada globo.
const TRIES: usize = 8;

/// Gira `from` até `to`, no máximo `most` radianos.
fn turned_to(from: Vec2, to: Vec2, most: f32) -> Vec2 {
    if to == Vec2::ZERO {
        return from;
    }
    let gap = (from.x * to.y - from.y * to.x).atan2(from.dot(to));
    from.turned(gap.clamp(-most, most))
}

/// A distância de um ponto a um segmento.
fn off_line(at: Vec2, (from, to): (Vec2, Vec2)) -> f32 {
    let line = to - from;
    let share = (at - from).dot(line) / line.dot(line).max(1.0);
    (from + line * share.clamp(0.0, 1.0) - at).length()
}

impl Boss {
    /// Um passo da luta dela.
    pub(crate) fn slither(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        (target, margin): (Option<Vec2>, f32),
        mut stage: Stage,
    ) -> BossStep {
        let (def, her) = (data.enemy(self.kind), &data.murasaki);
        let mut out = BossStep::default();
        self.t += 1;
        body.recover_posture(def);
        let due = [her.phase_two_at, her.phase_three_at, 0.0][usize::from(self.phase) - 1];
        if body.hp > 0.0 && body.hp <= def.hp * due {
            self.phase += 1;
            self.last = usize::MAX;
            self.sheds |= self.phase == 2;
            out.new_phase = true;
        }
        let stuck = self.move_ == BossMove::Bite && self.part == 1;
        match body.state {
            EnemyState::Stunned { left: 0 } => {
                body.posture = def.posture;
                self.begin(BossMove::Rest, body, data);
            }
            EnemyState::Stunned { left } => {
                self.plan = &[];
                self.move_ = BossMove::Rest;
                body.weak = None;
                body.state = EnemyState::Stunned { left: left - 1 };
            }
            // Um aparo interrompeu a sequência.
            EnemyState::Recover { .. } if self.move_ != BossMove::Rest && !stuck => {
                self.interrupt(body, data);
            }
            EnemyState::Recover { left: 0 | 1 } => {
                if self.move_ == BossMove::Rest {
                    self.choose(&mut stage);
                }
                self.follow(body, data, target);
            }
            EnemyState::Recover { left } => body.state = EnemyState::Recover { left: left - 1 },
            EnemyState::Idle | EnemyState::Chase | EnemyState::Return { .. } => {
                self.prowl(body, data, target, &mut stage);
            }
            EnemyState::Windup { left } => {
                self.warn(body, data, (target, left), &mut stage, &mut out);
            }
            EnemyState::Strike { left } => {
                let gap = target.map_or(f32::INFINITY, |t| (t - body.pos).length()) - margin;
                let reached = match self.move_ {
                    BossMove::Bite => {
                        let step = her.bite_lunge / ticks(her.bite_s) as f32;
                        body.advance(def, stage.map, step);
                        gap < def.size + PLAYER_RADIUS + 2.0
                    }
                    BossMove::Tail => {
                        let line = self.sweep(body, data, left);
                        let far = target.map_or(f32::INFINITY, |t| off_line(t, line));
                        far - margin < TAIL_HALF + PLAYER_RADIUS
                    }
                    BossMove::Burrow => gap < her.burrow_radius,
                    BossMove::Breath => {
                        let done = 1.0 - left as f32 / ticks(her.breath_s) as f32;
                        body.dir = self.breath_at(her, done);
                        let off = target.map_or(body.dir * f32::INFINITY, |t| t - body.pos);
                        // Uma esquiva na borda do cone ainda conta.
                        let edge =
                            her.breath_half + (PLAYER_RADIUS + margin) / off.length().max(20.0);
                        gap < her.breath_reach + PLAYER_RADIUS
                            && body.dir.dot(off.normalized()) > edge.cos()
                    }
                    _ => false,
                };
                out.touching = reached && !body.landed;
                if left > 1 {
                    body.state = EnemyState::Strike { left: left - 1 };
                } else if self.move_ == BossMove::Bite && self.plan.first() != Some(&BossMove::Coil)
                {
                    self.part = 1;
                    body.state = EnemyState::Recover {
                        left: ticks(her.bite_stuck_s[usize::from(self.phase) - 1]),
                    };
                } else {
                    self.follow(body, data, target);
                }
            }
        }
        self.drag_body(body, her.tail_coils);
        body.guarding = false;
        out
    }

    fn choose(&mut self, stage: &mut Stage) {
        let plans = match self.phase {
            1 => &PHASE_ONE,
            2 => &PHASE_TWO,
            _ => &PHASE_THREE,
        };
        let mut pick = stage.rng.below(plans.len());
        if pick == self.last {
            pick = (pick + 1) % plans.len();
        }
        self.last = pick;
        self.plan = plans[pick];
    }

    /// Passa ao próximo golpe da sequência, ou descansa.
    fn follow(&mut self, body: &mut Enemy, data: &GameData, target: Option<Vec2>) {
        let next = if std::mem::take(&mut self.sheds) {
            BossMove::Shed
        } else if let Some((next, rest)) = self.plan.split_first() {
            self.plan = rest;
            *next
        } else {
            BossMove::Rest
        };
        // Longe do rabo, ela dá o bote no lugar da rabada.
        let count = data.murasaki.tail_coils;
        let pivot = body.coils[body.coils.len() - count];
        let reach = count as f32 * COIL_GAP + 16.0;
        let near = target.is_some_and(|t| (t - pivot).length() < reach);
        let next = match next {
            BossMove::Tail if !near => BossMove::Bite,
            _ => next,
        };
        self.begin(next, body, data);
    }

    /// Anda com a cabeça ondulando, virando aos poucos para `way`.
    fn glide(&self, body: &mut Enemy, def: &EnemyDef, way: Vec2, haste: f32, stage: &Stage) {
        body.dir = turned_to(body.dir, way, TURN * haste);
        let sway = (self.t as f32 * 0.13).sin() * 0.55;
        let step = body.dir.turned(sway) * (def.speed * haste / TICK_RATE);
        body.shift(def, stage.map, step);
    }

    /// Entre um golpe e outro: rodeia o jogador, chega perto ou já começa o aviso.
    fn prowl(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        target: Option<Vec2>,
        stage: &mut Stage,
    ) {
        let (def, her) = (data.enemy(self.kind), &data.murasaki);
        let phase = usize::from(self.phase) - 1;
        let to = target.map_or(body.dir, |t| t - body.pos);
        let (aim, far) = (to.normalized(), to.length());
        let windup = |seconds: f32| EnemyState::Windup {
            left: ticks(seconds),
        };
        match self.move_ {
            BossMove::Bite | BossMove::Spit | BossMove::Breath => {
                let glides = if self.move_ == BossMove::Bite {
                    her.glide_s
                } else {
                    her.glide_s * 0.6
                };
                let (hunting, late) = (self.t >= ticks(glides), self.t >= ticks(HUNT_S));
                let range = match self.move_ {
                    BossMove::Breath => her.breath_reach * 0.8,
                    _ => her.bite_range,
                };
                if hunting && (far <= range || late) {
                    if self.move_ == BossMove::Breath {
                        // Começa do lado para onde ela já olha.
                        let right = aim.x * body.dir.y - aim.y * body.dir.x > 0.0;
                        (self.aim, self.angle) = (aim, if right { -1.0 } else { 1.0 });
                    }
                    body.state = windup(match self.move_ {
                        BossMove::Breath => her.breath_windup_s,
                        BossMove::Bite => her.bite_windup_s[phase],
                        _ => her.spit_windup_s,
                    });
                    return;
                }
                let side = vec2(-aim.y, aim.x);
                let side = side * if side.dot(body.dir) < 0.0 { -1.0 } else { 1.0 };
                let inward = ((far - her.glide_at) / 40.0).clamp(-1.0, 1.0);
                let way = if hunting { aim } else { side + aim * inward };
                self.glide(body, def, way.normalized(), her.haste[phase], stage);
            }
            BossMove::Tail => {
                let from = body.coils.len() - her.tail_coils;
                let (pivot, tip) = (body.coils[from], body.coils[body.coils.len() - 1]);
                let away = target.map_or(body.dir, |t| t - pivot).normalized();
                self.aim = if away == Vec2::ZERO { body.dir } else { away };
                let out = tip - pivot;
                // Começa do lado em que o rabo já está.
                let left = self.aim.x * out.y - self.aim.y * out.x < 0.0;
                self.angle = if left { -1.0 } else { 1.0 };
                body.state = windup(her.tail_windup_s);
            }
            BossMove::Coil => {
                let room = her.ring_radius + def.size;
                let center = target.unwrap_or(body.pos);
                body.mark = stage.map.room_of(self.kind).map_or(center, |(a, b)| {
                    vec2(
                        center.x.clamp(a.x + room, b.x - room),
                        center.y.clamp(a.y + room, b.y - room),
                    )
                });
                let out = body.pos - body.mark;
                (self.angle, self.far) = (out.y.atan2(out.x), out.length());
                // Corre para o lado em que já está virada.
                self.aim = vec2(
                    if out.x * body.dir.y - out.y * body.dir.x < 0.0 {
                        -1.0
                    } else {
                        1.0
                    },
                    0.0,
                );
                body.state = windup(her.ring_s);
            }
            BossMove::Burrow => {
                body.mark = body.pos;
                body.state = windup(her.burrow_windup_s);
            }
            BossMove::Shed => body.state = windup(her.shed_s),
            _ => self.interrupt(body, data),
        }
    }

    /// Um passo do aviso, e o começo do golpe no fim dele.
    fn warn(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        (target, left): (Option<Vec2>, u32),
        stage: &mut Stage,
        out: &mut BossStep,
    ) {
        let (def, her) = (data.enemy(self.kind), &data.murasaki);
        let phase = usize::from(self.phase) - 1;
        let aim = target.map_or(body.dir, |t| t - body.pos).normalized();
        let last = left <= 1;
        body.state = EnemyState::Windup {
            left: left.saturating_sub(1),
        };
        let strike = |seconds: f32| EnemyState::Strike {
            left: ticks(seconds),
        };
        match (self.move_, self.part) {
            (BossMove::Bite, _) => {
                let lock = ticks(her.bite_lock_s);
                if left > lock {
                    body.dir = turned_to(body.dir, aim, TAKE_AIM);
                    let steps = ticks(her.bite_windup_s[phase]) - lock;
                    body.advance(def, stage.map, -her.bite_back / steps as f32);
                }
                if last {
                    body.landed = false;
                    body.state = strike(her.bite_s);
                }
            }
            (BossMove::Spit, _) => {
                body.dir = turned_to(body.dir, aim, TAKE_AIM);
                if last {
                    self.spit(body, data, target.unwrap_or(body.pos), stage);
                    body.state = strike(0.2);
                }
            }
            (BossMove::Breath, _) => {
                body.dir = turned_to(body.dir, self.breath_at(her, 0.0), TAKE_AIM);
                if last {
                    body.landed = false;
                    body.state = strike(her.breath_s);
                    stage.events.push(Event::Breathed { pos: body.pos });
                }
            }
            (BossMove::Tail, _) => {
                self.sweep(body, data, ticks(her.tail_s) + left);
                if last {
                    body.landed = false;
                    body.state = strike(her.tail_s);
                }
            }
            (BossMove::Coil, 0) => {
                let total = ticks(her.ring_s) as f32;
                let near = ((total - left as f32) / (total * CLOSING)).min(1.0);
                let far = self.far + (her.ring_radius - self.far) * near;
                let speed = her.ring_speed / TICK_RATE;
                self.angle += self.aim.x * speed / far.max(her.ring_radius);
                let out = vec2(self.angle.cos(), self.angle.sin());
                let goal = body.mark + out * far;
                body.dir = vec2(-out.y, out.x) * self.aim.x;
                body.shift(def, stage.map, goal - body.pos);
                let caught = target
                    .is_some_and(|t| (t - body.mark).length() < her.ring_radius - RING_ROOM * 0.5);
                if last && caught {
                    self.part = 1;
                    body.loosened = 0;
                    // O trecho que brilha fica do outro lado da cabeça.
                    body.weak = Some(body.coils.len() / 2);
                    body.state = EnemyState::Windup {
                        left: ticks(her.hold_s),
                    };
                    stage.events.push(Event::Ringed { pos: body.mark });
                } else if last {
                    self.follow(body, data, target);
                }
            }
            (BossMove::Coil, _) => {
                if body.loosened >= her.ring_hits {
                    let pos = body.weak.map_or(body.pos, |n| body.coils[n]);
                    stage.events.push(Event::RingBroken { pos });
                    self.interrupt(body, data);
                    body.state = EnemyState::Recover {
                        left: ticks(her.loose_s),
                    };
                } else if last {
                    out.crushed = true;
                    self.follow(body, data, target);
                }
            }
            (BossMove::Burrow, 0) if last => {
                self.part = 1;
                body.submerged = true;
                body.state = EnemyState::Windup {
                    left: ticks(her.burrow_in_s),
                };
                stage.events.push(Event::Burrowed { pos: body.pos });
            }
            (BossMove::Burrow, 0) => {}
            (BossMove::Burrow, 1) => {
                // O corpo escorre para dentro do buraco, um anel atrás do outro.
                let length = body.coils.len() as f32 * COIL_GAP;
                let pull = length / ticks(her.burrow_in_s) as f32 * 1.1;
                let mut ahead = body.pos;
                for coil in &mut body.coils {
                    let was = *coil;
                    let way = ahead - *coil;
                    *coil += way.normalized() * way.length().min(pull);
                    ahead = was;
                }
                if last {
                    let center = target.unwrap_or(body.pos);
                    let exit = if roomy(stage.map, center) {
                        center
                    } else {
                        body.home
                    };
                    self.part = 2;
                    (body.pos, body.mark) = (exit, exit);
                    body.coils.fill(exit);
                    body.state = EnemyState::Windup {
                        left: ticks(her.burrow_rise_s),
                    };
                    stage.events.push(Event::Cracked { pos: exit });
                }
            }
            (BossMove::Burrow, _) if last => {
                body.submerged = false;
                body.landed = false;
                body.state = strike(her.burrow_s);
                let radius = her.burrow_radius;
                stage.events.push(Event::Emerged {
                    pos: body.pos,
                    radius,
                });
            }
            (BossMove::Burrow, _) => {}
            (BossMove::Shed, _) if last => {
                self.skin = body.coils[1..=her.skin_coils].to_vec();
                stage.events.push(Event::Shed { pos: body.pos });
                self.follow(body, data, target);
            }
            (BossMove::Shed, _) => {
                // Rasteja para fora da pele, para o meio da sala ou em frente.
                let room = stage.map.room_of(self.kind);
                let middle = room.map_or(body.home, |(a, b)| (a + b) * 0.5) - body.pos;
                let way = if middle.length() > 40.0 {
                    middle.normalized()
                } else {
                    body.dir
                };
                self.glide(body, def, way, her.haste[phase], stage);
            }
            _ => self.interrupt(body, data),
        }
    }

    /// Cospe um globo embaixo do jogador e os outros em volta, dentro da arena.
    fn spit(&self, body: &Enemy, data: &GameData, target: Vec2, stage: &mut Stage) {
        let (def, her) = (data.enemy(self.kind), &data.murasaki);
        let mut spots = vec![target];
        for _ in 1..her.spit_globs[usize::from(self.phase) - 1] {
            for _ in 0..TRIES {
                let turn = stage.rng.below(360) as f32 / 360.0 * TAU;
                let far = her.spit_radius * 1.6
                    + stage
                        .rng
                        .below((her.spit_spread - her.spit_radius * 1.6) as usize)
                        as f32;
                let spot = target + vec2(turn.cos(), turn.sin()) * far;
                let apart = |s: &Vec2| (*s - spot).length() > her.spit_radius * 1.5;
                if spots.iter().all(apart) && roomy(stage.map, spot) {
                    spots.push(spot);
                    break;
                }
            }
        }
        for spot in spots {
            let place = (spot, her.spit_radius);
            let (wait, harm) = (ticks(her.spit_delay_s), def.damage * her.spit_power);
            stage.blood.mark(Burst::Venom, place, wait, harm);
        }
        stage.events.push(Event::Spat { pos: body.pos });
    }

    /// Põe o rabo no ponto da meia volta em que faltam `left` passos. Devolve a linha que ele ocupa.
    fn sweep(&self, body: &mut Enemy, data: &GameData, left: u32) -> (Vec2, Vec2) {
        let her = &data.murasaki;
        let total = ticks(her.tail_s) as f32;
        let from = body.coils.len() - her.tail_coils;
        let pivot = body.coils[from];
        let done = 1.0 - (left as f32 / total).min(1.0);
        let turn = self.angle * (FRAC_PI_2 - PI * done);
        let warning = left as f32 > total;
        let mut tip = pivot;
        for n in from + 1..body.coils.len() {
            let far = (n - from) as f32 * COIL_GAP;
            // A ponta chega um pouco depois do começo do rabo, como um chicote.
            let lag = self.angle * (n - from) as f32 * 0.03;
            let goal = pivot + self.aim.turned(turn + lag) * far;
            // No aviso, o rabo vai para o lugar e treme.
            let share = if warning { 0.14 } else { 1.0 };
            let shake = if warning {
                vec2((left as f32 * 1.9 + n as f32).sin() * 0.9, 0.0)
            } else {
                Vec2::ZERO
            };
            let gap = goal - body.coils[n];
            body.coils[n] += gap * share + shake;
            tip = body.coils[n];
        }
        (pivot, tip)
    }

    /// Para onde o sopro aponta quando já passou a parte `done` dele.
    pub fn breath_at(&self, her: &MurasakiDef, done: f32) -> Vec2 {
        self.aim.turned(self.angle * her.breath_turn * (done - 0.5))
    }

    /// O raio da meia volta da rabada.
    pub fn tail_reach(data: &GameData) -> f32 {
        (data.murasaki.tail_coils - 1) as f32 * COIL_GAP
    }

    /// Cada anel segue o da frente, sem passar da distância entre os dois.
    fn drag_body(&self, body: &mut Enemy, tail: usize) {
        if body.submerged {
            return;
        }
        let sweeping = self.move_ == BossMove::Tail && body.attacking();
        let count = body.coils.len() - if sweeping { tail - 1 } else { 0 };
        let mut ahead = body.pos;
        for coil in &mut body.coils[..count] {
            let way = *coil - ahead;
            let far = way.length();
            if far > COIL_GAP {
                *coil = ahead + way * (COIL_GAP / far);
            }
            ahead = *coil;
        }
    }

    /// O centro do cerco, enquanto ele está fechado.
    pub fn ring(&self, body: &Enemy) -> Option<Vec2> {
        let closed = self.move_ == BossMove::Coil && self.part == 1;
        (closed && matches!(body.state, EnemyState::Windup { .. })).then_some(body.mark)
    }
}

impl World {
    /// O corpo da serpente e a pele que ela largou barram o caminho. Dá para esquivar por cima, menos
    /// com o cerco fechado.
    pub(crate) fn press_coils(&mut self) {
        let Some(boss) = &self.boss else { return };
        let Some(body) = self.enemies.iter().find(|e| e.kind == boss.kind) else {
            return;
        };
        if body.coils.is_empty() || !self.player.alive() {
            return;
        }
        if let Some(center) = boss.ring(body) {
            let most = self.data.murasaki.ring_radius - RING_ROOM;
            let out = self.player.pos - center;
            if out.length() > most {
                let back = center + out.normalized() * most - self.player.pos;
                self.player.pos = self.map.slide(self.player.pos, PLAYER_HALF, back);
            }
            return;
        }
        let leaps = match &self.player.action {
            Action::Dodge { .. } => true,
            Action::Attack(attack) => attack.dashes(),
            _ => false,
        };
        if leaps {
            return;
        }
        let count = body.coils.len();
        let solid = !body.submerged;
        let coils = body.coils.iter().enumerate().filter(|_| solid);
        let coils = coils.map(|(n, at)| (*at, coil_size(n, count)));
        let skin = boss.skin.iter().map(|at| (*at, SKIN_SIZE));
        let mut pushed = Vec2::ZERO;
        for (at, size) in coils.chain(skin) {
            let gap = self.player.pos + pushed - at;
            let inside = size + PLAYER_RADIUS - 2.0 - gap.length();
            if inside > 0.0 {
                let way = if gap == Vec2::ZERO {
                    vec2(0.0, 1.0)
                } else {
                    gap.normalized()
                };
                pushed += way * inside.min(MOST_PUSH);
            }
        }
        self.player.pos = self.map.slide(self.player.pos, PLAYER_HALF, pushed);
    }
}

/// O tamanho de cada anel da pele antiga, e o mais que o corpo empurra em um passo.
pub const SKIN_SIZE: f32 = 8.0;
const MOST_PUSH: f32 = 3.0;
