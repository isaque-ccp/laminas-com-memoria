use crate::combat::Push;
use crate::data::{ClassId, SwordDef, SwordId, SwordKind};
use crate::enemy::EntityId;
use crate::input::Input;
use crate::map::Map;
use crate::math::{Dir8, TICK_RATE, Vec2, ticks, vec2};
use crate::world::Event;

const WALK_SPEED: f32 = 80.0;
const DODGE_DISTANCE: f32 = 56.0;
const DODGE_S: f32 = 0.35;
const DODGE_SAFE_S: f32 = 0.2;
const DODGE_COST: f32 = 20.0;
const HEAVY_COST: f32 = 25.0;
const STAMINA_PER_S: f32 = 35.0;
const STAMINA_WAIT_S: f32 = 0.5;
/// O pesado dura mais que o leve da mesma espada.
const HEAVY_TIME: f32 = 1.6;
/// Quanto o jogador avança durante a preparação de um golpe, para acompanhar o empurrão no alvo.
const ATTACK_ADVANCE: f32 = 4.5;
const GLINT_FROM_S: f32 = 0.5;
const GLINT_TO_S: f32 = 0.65;
/// Segurar o corte carregado além disso solta o golpe.
const CHARGE_MAX_S: f32 = 1.0;
const HURT_S: f32 = 0.25;
const HURT_SAFE_S: f32 = 0.75;
const HURT_PUSH: f32 = 12.0;

/// Metade do corpo do jogador que bate nas paredes.
pub const PLAYER_HALF: Vec2 = vec2(5.0, 4.0);
/// Raio do corpo que recebe golpes.
pub const PLAYER_RADIUS: f32 = 5.0;

/// O que o jogador está fazendo. `t` conta os passos já feitos da ação.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Free,
    Dodge {
        t: u32,
        dir: Vec2,
    },
    /// Segurando o golpe pesado da katana.
    Charge {
        t: u32,
    },
    Attack(AttackState),
    Hurt {
        t: u32,
    },
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Windup,
    Active,
    Recovery,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttackState {
    pub heavy: bool,
    pub crit: bool,
    /// Posição no combo de golpes leves, de 1 a 3. Zero no pesado.
    pub combo: u8,
    pub t: u32,
    pub total: u32,
    /// Quem este golpe já acertou.
    pub hit: Vec<EntityId>,
    queued: Option<Queued>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Queued {
    Light,
    Heavy,
}

impl AttackState {
    fn new(sword: &SwordDef, heavy: bool, crit: bool, combo: u8) -> Self {
        let seconds = if heavy {
            sword.light_s * HEAVY_TIME
        } else {
            sword.light_s
        };
        AttackState {
            heavy,
            crit,
            combo,
            t: 0,
            total: ticks(seconds),
            hit: Vec::new(),
            queued: None,
        }
    }

    /// 30% de preparação, 30% cortando e 40% de recuperação.
    pub fn phase(&self) -> Phase {
        let done = self.t as f32 / self.total as f32;
        if done <= 0.3 {
            Phase::Windup
        } else if done <= 0.6 {
            Phase::Active
        } else {
            Phase::Recovery
        }
    }

    pub(crate) fn mv(&self) -> f32 {
        match (self.heavy, self.combo) {
            (true, _) => 1.8,
            (false, 3) => 1.5,
            _ => 1.0,
        }
    }
}

/// Se soltar o corte carregado agora causa crítico.
pub fn on_glint(t: u32) -> bool {
    (ticks(GLINT_FROM_S)..=ticks(GLINT_TO_S)).contains(&t)
}

#[derive(Clone, Debug)]
pub struct Player {
    pub pos: Vec2,
    pub facing: Dir8,
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub action: Action,
    pub class: ClassId,
    pub sword: SwordId,
    /// Verdadeiro se o jogador andou no último passo.
    pub walking: bool,
    stamina_wait: u32,
    /// Passos de proteção que faltam depois de levar dano.
    safe: u32,
    push: Push,
    heavy_was_down: bool,
}

impl Player {
    pub fn new(pos: Vec2, class: ClassId, max_hp: f32, sword: SwordId) -> Self {
        Player {
            pos,
            facing: Dir8::Down,
            hp: max_hp,
            max_hp,
            stamina: 100.0,
            max_stamina: 100.0,
            action: Action::Free,
            class,
            sword,
            walking: false,
            stamina_wait: 0,
            safe: 0,
            push: Push::default(),
            heavy_was_down: false,
        }
    }

    pub fn alive(&self) -> bool {
        self.action != Action::Dead
    }

    pub fn invulnerable(&self) -> bool {
        let dodging = matches!(self.action, Action::Dodge { t, .. } if t <= ticks(DODGE_SAFE_S));
        dodging || self.recently_hurt() || !self.alive()
    }

    /// Protegido por ter acabado de levar dano.
    pub fn recently_hurt(&self) -> bool {
        self.safe > 0
    }

    pub(crate) fn step(
        &mut self,
        input: &Input,
        sword: &SwordDef,
        map: &Map,
        events: &mut Vec<Event>,
    ) {
        let heavy_pressed = input.heavy && !self.heavy_was_down;
        self.heavy_was_down = input.heavy;
        self.walking = false;
        if !self.alive() {
            return;
        }
        self.recover_stamina();
        self.safe = self.safe.saturating_sub(1);
        let pushed = self.push.advance();
        self.pos = map.slide(self.pos, PLAYER_HALF, pushed);

        let stick = if input.mv.length() > 1.0 {
            input.mv.normalized()
        } else {
            input.mv
        };
        self.start_action(input, heavy_pressed, stick, sword, events);
        self.advance_action(input, heavy_pressed, stick, sword, map);
    }

    /// Começa uma ação nova, se a atual permitir.
    fn start_action(
        &mut self,
        input: &Input,
        heavy_pressed: bool,
        stick: Vec2,
        sword: &SwordDef,
        events: &mut Vec<Event>,
    ) {
        let free = self.action == Action::Free;
        let recovering = matches!(&self.action, Action::Attack(a) if a.phase() == Phase::Recovery);

        if input.dodge && (free || recovering) && self.spend(DODGE_COST) {
            self.face(stick);
            let dir = if stick == Vec2::ZERO {
                self.facing.vec()
            } else {
                stick.normalized()
            };
            self.action = Action::Dodge { t: 0, dir };
            events.push(Event::Dodged);
        } else if free && heavy_pressed {
            self.start_heavy(stick, sword);
        } else if free && input.light {
            self.start_light(stick, sword, 1);
        }
    }

    fn start_light(&mut self, stick: Vec2, sword: &SwordDef, combo: u8) {
        self.face(stick);
        self.action = Action::Attack(AttackState::new(sword, false, false, combo));
    }

    fn start_heavy(&mut self, stick: Vec2, sword: &SwordDef) {
        if !self.spend(HEAVY_COST) {
            return;
        }
        self.face(stick);
        self.action = if sword.kind == SwordKind::Katana {
            Action::Charge { t: 0 }
        } else {
            Action::Attack(AttackState::new(sword, true, false, 0))
        };
    }

    fn advance_action(
        &mut self,
        input: &Input,
        heavy_pressed: bool,
        stick: Vec2,
        sword: &SwordDef,
        map: &Map,
    ) {
        match &mut self.action {
            Action::Free => {
                if stick != Vec2::ZERO {
                    self.walking = true;
                    self.pos = map.slide(self.pos, PLAYER_HALF, stick * (WALK_SPEED / TICK_RATE));
                    self.face(stick);
                }
            }
            Action::Dodge { t, dir } => {
                let total = ticks(DODGE_S);
                self.pos = map.slide(
                    self.pos,
                    PLAYER_HALF,
                    *dir * (DODGE_DISTANCE / total as f32),
                );
                *t += 1;
                if *t >= total {
                    self.action = Action::Free;
                }
            }
            Action::Charge { t } => {
                if input.heavy && *t < ticks(CHARGE_MAX_S) {
                    *t += 1;
                    self.face(stick);
                } else {
                    let mut attack = AttackState::new(sword, true, on_glint(*t), 0);
                    attack.t = 1;
                    self.action = Action::Attack(attack);
                }
            }
            Action::Attack(attack) => {
                attack.t += 1;
                if attack.phase() == Phase::Windup {
                    let steps = (attack.total as f32 * 0.3).floor();
                    let advance = self.facing.vec() * (ATTACK_ADVANCE / steps);
                    self.pos = map.slide(self.pos, PLAYER_HALF, advance);
                } else {
                    if heavy_pressed {
                        attack.queued = Some(Queued::Heavy);
                    } else if input.light {
                        attack.queued = Some(Queued::Light);
                    }
                }
                if attack.t >= attack.total {
                    let (queued, combo) = (attack.queued, attack.combo);
                    self.action = Action::Free;
                    match queued {
                        Some(Queued::Light) => self.start_light(stick, sword, combo % 3 + 1),
                        Some(Queued::Heavy) => self.start_heavy(stick, sword),
                        None => {}
                    }
                }
            }
            Action::Hurt { t } => {
                *t += 1;
                if *t >= ticks(HURT_S) {
                    self.action = Action::Free;
                }
            }
            Action::Dead => {}
        }
    }

    /// Recebe um golpe vindo da direção `dir`. Quem chama confere a invencibilidade.
    pub(crate) fn hurt(&mut self, amount: f32, dir: Vec2, events: &mut Vec<Event>) {
        self.hp = (self.hp - amount).max(0.0);
        self.push = Push::new(dir, HURT_PUSH);
        self.safe = ticks(HURT_SAFE_S);
        self.action = Action::Hurt { t: 0 };
        events.push(Event::PlayerHurt {
            amount: amount.round() as i32,
        });
        if self.hp == 0.0 {
            self.action = Action::Dead;
            events.push(Event::Died);
        }
    }

    fn face(&mut self, stick: Vec2) {
        self.facing = Dir8::from_vec(stick).unwrap_or(self.facing);
    }

    fn recover_stamina(&mut self) {
        if self.stamina_wait > 0 {
            self.stamina_wait -= 1;
        } else {
            self.stamina = (self.stamina + STAMINA_PER_S / TICK_RATE).min(self.max_stamina);
        }
    }

    /// Gasta fôlego e devolve `true`, ou devolve `false` sem gastar nada se não houver o bastante.
    fn spend(&mut self, cost: f32) -> bool {
        if self.stamina < cost {
            return false;
        }
        self.stamina -= cost;
        self.stamina_wait = ticks(STAMINA_WAIT_S);
        true
    }
}
