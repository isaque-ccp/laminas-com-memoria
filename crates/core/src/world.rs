use crate::combat::{DamageInput, Push, arc_reaches, damage};
use crate::data::{ClassId, EnemyKind, GameData, SwordId};
use crate::enemy::{Enemy, EntityId};
use crate::input::Input;
use crate::map::Map;
use crate::math::Vec2;
use crate::player::{Action, Phase, Player};

const LIGHT_PUSH: f32 = 4.0;
const HEAVY_PUSH: f32 = 14.0;

/// O que aconteceu em um passo, para a tela e o som reagirem.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Dodged,
    Hit {
        id: EntityId,
        pos: Vec2,
        amount: i32,
        heavy: bool,
        crit: bool,
    },
    EnemyDefeated {
        pos: Vec2,
        kind: EnemyKind,
    },
    PlayerHurt {
        amount: i32,
    },
    Died,
}

/// Todo o estado de uma partida.
#[derive(Clone, Debug)]
pub struct World {
    pub data: GameData,
    pub map: Map,
    pub player: Player,
    pub enemies: Vec<Enemy>,
    next_id: EntityId,
}

impl World {
    /// Sala de treino de 20×11 blocos, do tamanho da tela.
    pub fn arena(data: GameData, class: ClassId, sword: SwordId, _seed: u64) -> Self {
        let map = Map::room(20, 11);
        let player = Player::new(map.center(), class, data.class(class).base_hp, sword);
        World {
            data,
            map,
            player,
            enemies: Vec::new(),
            next_id: 0,
        }
    }

    pub fn spawn(&mut self, kind: EnemyKind, pos: Vec2) -> EntityId {
        let id = self.next_id;
        self.next_id += 1;
        self.enemies
            .push(Enemy::new(id, self.data.enemy(kind), pos));
        id
    }

    /// Avança 1/60 de segundo.
    pub fn step(&mut self, input: &Input) -> Vec<Event> {
        let mut events = Vec::new();
        let sword = self.data.sword(self.player.sword);
        self.player.step(input, sword, &self.map, &mut events);
        self.player_hits(&mut events);
        self.enemies_act(&mut events);
        events
    }

    fn player_hits(&mut self, events: &mut Vec<Event>) {
        let sword = self.data.sword(self.player.sword);
        let (from, dir) = (self.player.pos, self.player.facing.vec());
        let Action::Attack(attack) = &mut self.player.action else {
            return;
        };
        if attack.phase() != Phase::Active {
            return;
        }
        for enemy in &mut self.enemies {
            let size = self.data.enemy(enemy.kind).size;
            if attack.hit.contains(&enemy.id)
                || !arc_reaches(from, dir, sword.reach, enemy.pos, size)
            {
                continue;
            }
            attack.hit.push(enemy.id);
            let amount = damage(&DamageInput {
                base: sword.base,
                mv: attack.mv(),
                level: 1,
                strength: 0,
                sword_level: 1,
                class_mult: 1.0,
                posture_broken: false,
                crit: attack.crit,
            });
            enemy.hp -= amount as f32;
            enemy.push = Push::new(dir, if attack.heavy { HEAVY_PUSH } else { LIGHT_PUSH });
            events.push(Event::Hit {
                id: enemy.id,
                pos: enemy.pos,
                amount,
                heavy: attack.heavy,
                crit: attack.crit,
            });
            if enemy.hp <= 0.0 {
                events.push(Event::EnemyDefeated {
                    pos: enemy.pos,
                    kind: enemy.kind,
                });
            }
        }
        self.enemies.retain(|e| e.hp > 0.0);
    }

    fn enemies_act(&mut self, events: &mut Vec<Event>) {
        for enemy in &mut self.enemies {
            let def = self.data.enemy(enemy.kind);
            let target = self.player.alive().then_some(self.player.pos);
            let touching = enemy.step(def, target, &self.map);
            if touching && !self.player.invulnerable() {
                self.player.hurt(def.damage, enemy.dir, events);
            }
        }
    }
}
