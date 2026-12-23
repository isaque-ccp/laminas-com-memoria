use crate::combat::{PostureHit, Push};
use crate::data::{EnemyDef, EnemyKind, SwordId};
use crate::map::Map;
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;

pub type EntityId = u32;

const STUN_S: f32 = 1.5;
const POSTURE_WAIT_S: f32 = 3.0;
/// Quem persegue desiste além destas medidas, em vezes a distância em que percebe o jogador.
const LOSES_SIGHT: f32 = 1.5;
const LEASH: f32 = 3.5;
/// Se não chegar em casa nesse tempo, reaparece lá.
const RETURN_S: f32 = 6.0;
/// Distância em que os lobos rodeiam o jogador.
const CIRCLE: f32 = 60.0;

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
    /// Perdeu o jogador de vista e volta para casa.
    Return {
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
    /// Onde nasceu e para onde volta.
    pub home: Vec2,
    /// Se está com a guarda alta contra golpes leves.
    pub guarding: bool,
    /// Golpes que ainda faltam antes da pausa e passos até poder atacar de novo.
    strikes_left: u32,
    wait: u32,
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
            home: pos,
            guarding: false,
            strikes_left: 0,
            wait: 0,
            push: Push::default(),
            hit_by: Vec::new(),
            landed: false,
            posture_wait: 0,
        }
    }

    /// Se está avisando ou dando um golpe.
    pub fn attacking(&self) -> bool {
        matches!(
            self.state,
            EnemyState::Windup { .. } | EnemyState::Strike { .. }
        )
    }

    /// Reage a um golpe, mesmo que ainda não tenha visto o jogador.
    pub(crate) fn alert(&mut self) {
        if matches!(self.state, EnemyState::Idle | EnemyState::Return { .. }) {
            self.state = EnemyState::Chase;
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

    /// Empurrões e postura, que andam em qualquer estado.
    pub(crate) fn settle(&mut self, def: &EnemyDef, map: &Map) {
        let pushed = self.push.advance();
        self.shift(def, map, pushed);
        self.recover_posture(def);
    }

    pub(crate) fn shift(&mut self, def: &EnemyDef, map: &Map, delta: Vec2) {
        self.pos = map.slide(self.pos, vec2(def.size - 1.0, def.size - 2.0), delta);
    }

    /// Anda `pixels` para onde olha.
    pub(crate) fn advance(&mut self, def: &EnemyDef, map: &Map, pixels: f32) {
        self.shift(def, map, self.dir * pixels);
    }

    /// Avança um passo. `target` é o jogador, se estiver vivo. Sem `may_attack`, espera a vez.
    /// Devolve `true` quando um ataque ainda não recebido está encostando nele.
    pub(crate) fn step(
        &mut self,
        def: &EnemyDef,
        target: Option<Vec2>,
        map: &Map,
        may_attack: bool,
    ) -> bool {
        self.settle(def, map);
        let to_target = target.map(|t| t - self.pos);
        let distance = to_target.map_or(f32::INFINITY, Vec2::length);
        let aim = to_target.map(Vec2::normalized).filter(|d| *d != Vec2::ZERO);

        if self.state == EnemyState::Idle
            && distance <= def.sight
            && target.is_some_and(|t| map.clear(self.pos, t))
        {
            self.state = EnemyState::Chase;
        }
        let mut touching = false;
        match self.state {
            EnemyState::Idle => {}
            EnemyState::Chase => {
                self.dir = aim.unwrap_or(self.dir);
                let from_home = (self.pos - self.home).length();
                if distance > def.sight * LOSES_SIGHT || from_home > def.sight * LEASH {
                    self.state = EnemyState::Return {
                        left: ticks(RETURN_S),
                    };
                } else {
                    self.chase(def, target, map, may_attack);
                }
            }
            EnemyState::Return { left } => {
                let home = self.home - self.pos;
                if left == 0 || home.length() < 2.0 {
                    self.pos = self.home;
                    self.hp = def.hp;
                    self.posture = def.posture;
                    self.hit_by.clear();
                    self.state = EnemyState::Idle;
                } else {
                    self.dir = home.normalized();
                    self.advance(def, map, def.speed * 1.4 / TICK_RATE);
                    self.state = EnemyState::Return { left: left - 1 };
                }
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
            }
            EnemyState::Strike { left } => {
                self.advance(def, map, def.lunge / ticks(def.lunge_s) as f32);
                let gap = target.map_or(f32::INFINITY, |t| (t - self.pos).length());
                touching = !self.landed && gap < def.size + PLAYER_RADIUS;
                self.state = if left > 1 {
                    EnemyState::Strike { left: left - 1 }
                } else if self.strikes_left > 1 && target.is_some() {
                    self.strikes_left -= 1;
                    EnemyState::Windup {
                        left: ticks(def.windup_s),
                    }
                } else {
                    EnemyState::Recover {
                        left: ticks(def.rest_s),
                    }
                };
            }
            EnemyState::Recover { left } => {
                self.state = if left > 1 {
                    EnemyState::Recover { left: left - 1 }
                } else {
                    // Tempos diferentes, para a matilha não atacar em ritmo fixo.
                    self.wait = if def.circles {
                        30 + self.id * 37 % 50
                    } else {
                        0
                    };
                    EnemyState::Chase
                };
            }
            EnemyState::Stunned { left: 0 } => {
                self.posture = def.posture;
                self.state = EnemyState::Chase;
            }
            EnemyState::Stunned { left } => self.state = EnemyState::Stunned { left: left - 1 },
        }
        self.guarding = def.blocks_light && self.state == EnemyState::Chase;
        touching
    }

    /// Aproxima-se, rodeia ou começa um ataque.
    fn chase(&mut self, def: &EnemyDef, target: Option<Vec2>, map: &Map, may_attack: bool) {
        let distance = target.map_or(f32::INFINITY, |t| (t - self.pos).length());
        self.wait = self.wait.saturating_sub(1);
        let ready = may_attack && self.wait == 0 && target.is_some_and(|t| map.clear(self.pos, t));
        if ready && distance <= def.range {
            self.strikes_left = def.strikes;
            self.state = EnemyState::Windup {
                left: ticks(def.windup_s),
            };
            return;
        }
        let ring = if def.circles { CIRCLE } else { def.range };
        let speed = def.speed / TICK_RATE;
        if !ready && distance < ring + 12.0 {
            let side = if self.id.is_multiple_of(2) { 1.0 } else { -1.0 };
            let around = vec2(-self.dir.y, self.dir.x) * side;
            let inward = self.dir * ((distance - ring) / 12.0).clamp(-1.0, 1.0);
            self.shift(def, map, (around * 0.7 + inward) * speed);
        } else {
            self.advance(def, map, speed);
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
