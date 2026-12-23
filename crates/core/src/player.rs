use crate::data::ClassId;
use crate::input::Input;
use crate::map::Map;
use crate::math::{Dir8, TICK_RATE, Vec2, ticks, vec2};

const WALK_SPEED: f32 = 80.0;
const DODGE_DISTANCE: f32 = 56.0;
const DODGE_S: f32 = 0.35;
const DODGE_SAFE_S: f32 = 0.2;
const DODGE_COST: f32 = 20.0;
const STAMINA_PER_S: f32 = 35.0;
const STAMINA_WAIT_S: f32 = 0.5;

/// Metade do corpo do jogador que bate nas paredes.
pub const PLAYER_HALF: Vec2 = vec2(5.0, 4.0);

/// O que o jogador está fazendo. `t` conta os passos já feitos da ação.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Free,
    Dodge { t: u32, dir: Vec2 },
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
    /// Verdadeiro se o jogador andou no último passo.
    pub walking: bool,
    stamina_wait: u32,
}

impl Player {
    pub fn new(pos: Vec2, class: ClassId, max_hp: f32) -> Self {
        Player {
            pos,
            facing: Dir8::Down,
            hp: max_hp,
            max_hp,
            stamina: 100.0,
            max_stamina: 100.0,
            action: Action::Free,
            class,
            walking: false,
            stamina_wait: 0,
        }
    }

    pub fn invulnerable(&self) -> bool {
        matches!(self.action, Action::Dodge { t, .. } if t <= ticks(DODGE_SAFE_S))
    }

    pub(crate) fn step(&mut self, input: &Input, map: &Map) {
        self.recover_stamina();
        let stick = if input.mv.length() > 1.0 {
            input.mv.normalized()
        } else {
            input.mv
        };
        self.walking = false;

        if self.action == Action::Free && input.dodge && self.spend(DODGE_COST) {
            let dir = if stick == Vec2::ZERO {
                self.facing.vec()
            } else {
                stick.normalized()
            };
            self.facing = Dir8::from_vec(dir).unwrap_or(self.facing);
            self.action = Action::Dodge { t: 0, dir };
        }

        match &mut self.action {
            Action::Free => {
                if let Some(dir) = Dir8::from_vec(stick) {
                    self.facing = dir;
                    self.walking = true;
                    self.pos = map.slide(self.pos, PLAYER_HALF, stick * (WALK_SPEED / TICK_RATE));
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
        }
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
