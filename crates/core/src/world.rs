use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, EnemyKind, GameData, SwordDef, SwordId, SwordKind};
use crate::enemy::{Enemy, EntityId};
use crate::input::Input;
use crate::map::Map;
use crate::math::Vec2;
use crate::player::{Action, AttackState, GuardResult, Phase, Player, resolve_guard};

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
    PostureBroken {
        pos: Vec2,
    },
    EnemyDefeated {
        pos: Vec2,
        kind: EnemyKind,
    },
    /// O bloqueio do montante segurou um golpe.
    Blocked,
    Parried,
    Transition {
        kind: SwordKind,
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

/// Um golpe do jogador prestes a ser aplicado em um inimigo.
struct Blow {
    damage: DamageInput,
    posture: PostureHit,
    heavy: bool,
    dir: Vec2,
}

impl World {
    /// Sala de treino de 20×11 blocos, do tamanho da tela.
    pub fn arena(data: GameData, class: ClassId, sword: SwordId, _seed: u64) -> Self {
        let map = Map::room(20, 11);
        let player = Player::new(map.center(), class, data.class(class).base_hp, Some(sword));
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
        let from = self.player.pos;
        let nearest = self
            .enemies
            .iter()
            .map(|e| e.pos)
            .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
        self.player
            .step(input, &self.data, &self.map, nearest, &mut events);
        self.player_hits(&mut events);
        self.enemies_act(&mut events);
        self.enemies.retain(|e| e.hp > 0.0);
        events
    }

    fn player_hits(&mut self, events: &mut Vec<Event>) {
        let Action::Attack(attack) = &self.player.action else {
            return;
        };
        let Some(sword) = self.player.sword().map(|id| self.data.sword(id)) else {
            return;
        };
        if attack.phase() != Phase::Active {
            return;
        }
        let (from, dir) = (self.player.pos, self.player.facing.vec());
        let shape = attack.shape(sword);
        let blow = blow_of(attack, sword, dir);
        let mut reached = Vec::new();
        for enemy in &mut self.enemies {
            let def = self.data.enemy(enemy.kind);
            if !attack.hit.contains(&enemy.id) && shape.reaches(from, dir, enemy.pos, def.size) {
                strike(enemy, def, &blow, events);
                reached.push(enemy.id);
            }
        }
        for id in reached {
            self.player.landed_hit();
            if let Action::Attack(attack) = &mut self.player.action {
                attack.hit.push(id);
            }
        }
    }

    fn enemies_act(&mut self, events: &mut Vec<Event>) {
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 {
                continue;
            }
            let def = self.data.enemy(enemy.kind);
            let target = self.player.alive().then_some(self.player.pos);
            let touching = enemy.step(def, target, &self.map);
            if touching && !self.player.invulnerable() {
                enemy.landed = true;
                receive(&mut self.player, enemy, def, &self.data, events);
            }
        }
    }
}

fn blow_of(attack: &AttackState, sword: &SwordDef, dir: Vec2) -> Blow {
    Blow {
        damage: DamageInput {
            base: sword.base,
            mv: attack.power(),
            level: 1,
            strength: 0,
            sword_level: 1,
            class_mult: 1.0,
            posture_broken: false,
            crit: attack.crit,
        },
        posture: attack.posture(sword),
        heavy: attack.heavy(),
        dir,
    }
}

/// Aplica um golpe do jogador em um inimigo.
fn strike(enemy: &mut Enemy, def: &EnemyDef, blow: &Blow, events: &mut Vec<Event>) {
    let amount = damage(&DamageInput {
        posture_broken: enemy.stunned(),
        ..blow.damage
    });
    enemy.hp -= amount as f32;
    enemy.push = Push::new(blow.dir, if blow.heavy { HEAVY_PUSH } else { LIGHT_PUSH });
    let (id, pos) = (enemy.id, enemy.pos);
    events.push(Event::Hit {
        id,
        pos,
        amount,
        heavy: blow.heavy,
        crit: blow.damage.crit,
    });
    if enemy.shake(def, blow.posture) {
        events.push(Event::PostureBroken { pos });
    }
    if enemy.hp <= 0.0 {
        events.push(Event::EnemyDefeated {
            pos,
            kind: enemy.kind,
        });
    }
}

/// O jogador recebe o golpe de um inimigo, com a defesa que tiver.
fn receive(
    player: &mut Player,
    enemy: &mut Enemy,
    def: &EnemyDef,
    data: &GameData,
    events: &mut Vec<Event>,
) {
    let toward = (enemy.pos - player.pos).normalized();
    let facing_it = player.facing.vec().dot(toward) >= 0.0;
    let sword = player
        .sword()
        .map(|id| data.sword(id))
        .filter(|_| facing_it);
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, def.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            events.push(Event::Blocked);
            player.chip(taken, enemy.dir, events);
        }
        (GuardResult::Parried, _) => {
            events.push(Event::Parried);
            player.release();
            enemy.stagger(def);
            if enemy.shake(def, PostureHit::Fraction(0.5)) {
                events.push(Event::PostureBroken { pos: enemy.pos });
            }
        }
        (GuardResult::Countered, Some(sword)) => {
            let attack = player.counter(sword, toward, enemy.id);
            enemy.stagger(def);
            strike(enemy, def, &blow_of(&attack, sword, toward), events);
            player.landed_hit();
        }
        _ => player.hurt(def.damage, enemy.dir, events),
    }
}
