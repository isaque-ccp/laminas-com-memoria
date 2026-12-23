use crate::data::{BossDef, EnemyDef};
use crate::enemy::{Enemy, EnemyState};
use crate::map::Map;
use crate::math::{Rng, Vec2, ticks};
use crate::player::PLAYER_RADIUS;
use crate::trick::LANDING;

/// Os golpes do Mestre Bragar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossMove {
    TripleSlash,
    Guard,
    Charge,
    Tremor,
    /// Salta sobre o jogador e cai com um tremor.
    Leap,
    Rest,
}

/// Sequências de cada fase. Todas terminam em uma pausa.
const PHASE_ONE: [&[BossMove]; 3] = [
    &[BossMove::TripleSlash],
    &[BossMove::Guard, BossMove::TripleSlash],
    &[BossMove::Charge],
];
const PHASE_TWO: [&[BossMove]; 6] = [
    &[BossMove::Charge, BossMove::Charge],
    &[BossMove::TripleSlash, BossMove::Tremor],
    &[BossMove::Guard, BossMove::Tremor],
    &[BossMove::Charge, BossMove::Tremor],
    &[BossMove::Leap, BossMove::TripleSlash],
    &[BossMove::Charge, BossMove::Leap],
];
/// Se não alcançar o jogador nesse tempo, golpeia assim mesmo.
const APPROACH_S: f32 = 2.5;
const TREMOR_S: f32 = 0.13;
const OPENING_S: f32 = 1.0;

/// O que Bragar está fazendo. O corpo dele é um inimigo comum da partida.
#[derive(Clone, Debug)]
pub struct Boss {
    pub phase: u8,
    pub move_: BossMove,
    /// Passos desde o começo do golpe atual.
    pub t: u32,
    /// O que falta da sequência e o último sorteio, para não repetir.
    plan: &'static [BossMove],
    last: usize,
    slash: usize,
}

/// O que um passo de Bragar causou.
#[derive(Default)]
pub(crate) struct BossStep {
    /// Um golpe ainda não recebido está alcançando o jogador.
    pub touching: bool,
    pub quake: bool,
    pub new_phase: bool,
}

impl Boss {
    /// Começa a luta com uma pequena pausa.
    pub(crate) fn new(body: &mut Enemy) -> Self {
        body.state = EnemyState::Recover {
            left: ticks(OPENING_S),
        };
        Boss {
            phase: 1,
            move_: BossMove::Rest,
            t: 0,
            plan: &[],
            last: usize::MAX,
            slash: 0,
        }
    }

    pub(crate) fn step(
        &mut self,
        body: &mut Enemy,
        (def, tuning): (&EnemyDef, &BossDef),
        (target, margin): (Option<Vec2>, f32),
        map: &Map,
        rng: &mut Rng,
    ) -> BossStep {
        let mut out = BossStep::default();
        self.t += 1;
        body.settle(def, map);
        if self.phase == 1 && body.hp <= def.hp * tuning.phase_two_at {
            self.phase = 2;
            self.last = usize::MAX;
            out.new_phase = true;
        }
        let to_target = target.map_or(Vec2::ZERO, |t| t - body.pos);
        let distance = to_target.length();
        let aim = if to_target == Vec2::ZERO {
            body.dir
        } else {
            to_target.normalized()
        };

        match body.state {
            EnemyState::Stunned { left: 0 } => {
                body.posture = def.posture;
                self.begin(BossMove::Rest, body, tuning);
            }
            EnemyState::Stunned { left } => {
                self.plan = &[];
                body.state = EnemyState::Stunned { left: left - 1 };
            }
            // Um aparo interrompeu a sequência.
            EnemyState::Recover { .. } if self.move_ != BossMove::Rest => {
                self.plan = &[];
                self.begin(BossMove::Rest, body, tuning);
            }
            EnemyState::Recover { left: 0 | 1 } => {
                let plans: &[&'static [BossMove]] = if self.phase == 1 {
                    &PHASE_ONE
                } else {
                    &PHASE_TWO
                };
                let mut pick = rng.below(plans.len());
                if pick == self.last {
                    pick = (pick + 1) % plans.len();
                }
                self.last = pick;
                self.plan = plans[pick];
                self.next(body, tuning);
            }
            EnemyState::Recover { left } => body.state = EnemyState::Recover { left: left - 1 },
            EnemyState::Windup { left } => {
                body.dir = aim;
                body.state = if left > 1 {
                    EnemyState::Windup { left: left - 1 }
                } else {
                    body.landed = false;
                    out.quake = self.move_ == BossMove::Tremor;
                    EnemyState::Strike {
                        left: if self.move_ == BossMove::Leap {
                            body.take_off(target, tuning.leap_s)
                        } else {
                            self.strike_steps(tuning)
                        },
                    }
                };
            }
            EnemyState::Strike { left } => {
                let lunge = match self.move_ {
                    BossMove::TripleSlash => tuning.slash_lunge,
                    BossMove::Charge => tuning.charge_lunge,
                    _ => 0.0,
                };
                if self.move_ == BossMove::Leap {
                    body.fly(def, map, left);
                } else {
                    body.advance(def, map, lunge / self.strike_steps(tuning) as f32);
                }
                let gap = target.map_or(f32::INFINITY, |t| (t - body.pos).length()) - margin;
                let close = def.size + PLAYER_RADIUS;
                out.touching = !body.landed
                    && match self.move_ {
                        BossMove::Tremor => gap < tuning.tremor_radius,
                        BossMove::Leap => left <= LANDING && gap < tuning.leap_radius,
                        BossMove::TripleSlash => {
                            gap < close
                                || (gap < close + tuning.slash_reach && aim.dot(body.dir) > 0.3)
                        }
                        _ => gap < close + 2.0,
                    };
                if left > 1 {
                    body.state = EnemyState::Strike { left: left - 1 };
                } else if self.move_ == BossMove::TripleSlash && self.slash < 2 {
                    self.slash += 1;
                    body.state = self.slash_windup(tuning);
                } else {
                    self.next(body, tuning);
                }
            }
            EnemyState::Idle | EnemyState::Chase | EnemyState::Return { .. } => {
                body.dir = aim;
                if self.move_ == BossMove::Guard {
                    if self.t >= ticks(tuning.guard_s) {
                        self.next(body, tuning);
                    }
                } else if distance <= def.range || self.t >= ticks(APPROACH_S) {
                    body.state = self.slash_windup(tuning);
                } else {
                    body.advance(def, map, def.speed / crate::math::TICK_RATE);
                }
            }
        }
        // Só abre a guarda ao golpear, ao descansar ou atordoado.
        body.guarding = matches!(body.state, EnemyState::Chase | EnemyState::Windup { .. });
        out
    }

    /// Passa ao próximo golpe da sequência, ou descansa.
    fn next(&mut self, body: &mut Enemy, tuning: &BossDef) {
        let next = match self.plan.split_first() {
            Some((next, rest)) => {
                self.plan = rest;
                *next
            }
            None => BossMove::Rest,
        };
        self.begin(next, body, tuning);
    }

    /// Começa um golpe agora.
    pub fn begin(&mut self, next: BossMove, body: &mut Enemy, tuning: &BossDef) {
        self.move_ = next;
        self.t = 0;
        self.slash = 0;
        body.special = next == BossMove::Leap;
        body.state = match next {
            BossMove::TripleSlash | BossMove::Guard => EnemyState::Chase,
            BossMove::Charge => EnemyState::Windup {
                left: ticks(tuning.charge_windup_s),
            },
            BossMove::Tremor => EnemyState::Windup {
                left: ticks(tuning.tremor_windup_s),
            },
            BossMove::Leap => EnemyState::Windup {
                left: ticks(tuning.leap_windup_s),
            },
            BossMove::Rest => EnemyState::Recover {
                left: ticks(tuning.rest_s[usize::from(self.phase) - 1]),
            },
        };
    }

    fn slash_windup(&self, tuning: &BossDef) -> EnemyState {
        EnemyState::Windup {
            left: ticks(tuning.slash_windups[self.slash]),
        }
    }

    fn strike_steps(&self, tuning: &BossDef) -> u32 {
        ticks(match self.move_ {
            BossMove::Charge => tuning.charge_s,
            BossMove::Tremor => TREMOR_S,
            _ => tuning.slash_s,
        })
    }
}
