use crate::combat::{PostureHit, Push};
use crate::data::{EnemyDef, EnemyKind, SwordId};
use crate::map::Map;
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;

pub type EntityId = u32;

const STUN_S: f32 = 1.5;
const POSTURE_WAIT_S: f32 = 3.0;

/// `left` conta os passos que faltam para o estado acabar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EnemyState {
    Idle,
    Chase,
    /// Aviso antes do ataque.
    Windup {
        left: u32,
    },
    Strike {
        left: u32,
    },
    Recover {
        left: u32,
    },
    /// Postura quebrada: não age e recebe mais dano.
    Stunned {
        left: u32,
    },
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: EntityId,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub hp: f32,
    pub posture: f32,
    pub state: EnemyState,
    /// Para onde olha e ataca.
    pub dir: Vec2,
    pub(crate) push: Push,
    /// As espadas que já o acertaram, para dividirem a experiência.
    pub(crate) hit_by: Vec<SwordId>,
    /// Se o ataque atual já foi recebido ou defendido.
    pub(crate) landed: bool,
    /// Passos que faltam para a postura voltar.
    posture_wait: u32,
}

impl Enemy {
    pub(crate) fn new(id: EntityId, def: &EnemyDef, pos: Vec2) -> Self {
        Enemy {
            id,
            kind: def.kind,
            pos,
            hp: def.hp,
            posture: def.posture,
            state: EnemyState::Idle,
            dir: vec2(0.0, 1.0),
            push: Push::default(),
            hit_by: Vec::new(),
            landed: false,
            posture_wait: 0,
        }
    }

    pub fn stunned(&self) -> bool {
        matches!(self.state, EnemyState::Stunned { .. })
    }

    /// Reduz a postura. Devolve `true` se ela quebrou agora.
    pub(crate) fn shake(&mut self, def: &EnemyDef, hit: PostureHit) -> bool {
        if self.stunned() {
            return false;
        }
        self.posture -= match hit {
            PostureHit::Points(points) => points,
            PostureHit::Fraction(part) => def.posture * part,
            PostureHit::Break if self.kind == EnemyKind::Bragar => def.posture * 0.4,
            PostureHit::Break => self.posture,
        };
        self.posture_wait = ticks(POSTURE_WAIT_S);
        if self.posture > 0.0 {
            return false;
        }
        self.posture = 0.0;
        self.state = EnemyState::Stunned {
            left: ticks(STUN_S),
        };
        true
    }

    /// Interrompe o que estiver fazendo e descansa.
    pub(crate) fn stagger(&mut self, def: &EnemyDef) {
        if !self.stunned() {
            self.state = EnemyState::Recover {
                left: ticks(def.rest_s),
            };
        }
    }

    /// Avança um passo. `target` é o jogador, se estiver vivo.
    /// Devolve `true` quando um ataque ainda não recebido está encostando nele.
    pub(crate) fn step(&mut self, def: &EnemyDef, target: Option<Vec2>, map: &Map) -> bool {
        let half = vec2(def.size - 1.0, def.size - 2.0);
        let pushed = self.push.advance();
        self.pos = map.slide(self.pos, half, pushed);
        self.recover_posture(def);

        let to_target = target.map(|t| t - self.pos);
        let distance = to_target.map_or(f32::INFINITY, Vec2::length);
        let aim = to_target.map(Vec2::normalized).filter(|d| *d != Vec2::ZERO);

        match self.state {
            EnemyState::Idle | EnemyState::Chase => {
                if distance > def.sight {
                    self.state = EnemyState::Idle;
                    return false;
                }
                self.dir = aim.unwrap_or(self.dir);
                if distance <= def.range {
                    self.state = EnemyState::Windup {
                        left: ticks(def.windup_s),
                    };
                } else {
                    self.state = EnemyState::Chase;
                    self.pos = map.slide(self.pos, half, self.dir * (def.speed / TICK_RATE));
                }
                false
            }
            EnemyState::Windup { left } => {
                // Mira até o fim do aviso; depois o ataque sai em linha reta.
                self.dir = aim.unwrap_or(self.dir);
                self.state = match left {
                    0 | 1 => {
                        self.landed = false;
                        EnemyState::Strike {
                            left: ticks(def.lunge_s),
                        }
                    }
                    _ => EnemyState::Windup { left: left - 1 },
                };
                false
            }
            EnemyState::Strike { left } => {
                let step = def.lunge / ticks(def.lunge_s) as f32;
                self.pos = map.slide(self.pos, half, self.dir * step);
                self.state = match left {
                    0 | 1 => EnemyState::Recover {
                        left: ticks(def.rest_s),
                    },
                    _ => EnemyState::Strike { left: left - 1 },
                };
                let near =
                    target.is_some_and(|t| (t - self.pos).length() < def.size + PLAYER_RADIUS);
                near && !self.landed
            }
            EnemyState::Recover { left } => {
                self.state = match left {
                    0 | 1 => EnemyState::Chase,
                    _ => EnemyState::Recover { left: left - 1 },
                };
                false
            }
            EnemyState::Stunned { left } => {
                self.state = match left {
                    0 => {
                        self.posture = def.posture;
                        EnemyState::Chase
                    }
                    _ => EnemyState::Stunned { left: left - 1 },
                };
                false
            }
        }
    }

    fn recover_posture(&mut self, def: &EnemyDef) {
        if self.stunned() {
            return;
        }
        if self.posture_wait > 0 {
            self.posture_wait -= 1;
        } else if self.posture < def.posture {
            self.posture = def.posture;
        }
    }
}
