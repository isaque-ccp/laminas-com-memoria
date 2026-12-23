use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, EnemyKind, GameData, SwordDef, SwordId, SwordKind};
use crate::enemy::{Enemy, EntityId};
use crate::input::Input;
use crate::map::Map;
use crate::math::Vec2;
use crate::player::{Action, AttackState, GuardResult, Move, Phase, Player, resolve_guard};
use crate::technique::{TechniqueId, WAVE_RADIUS, WAVE_RANGE, WAVE_SPEED};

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
    Technique(TechniqueId),
    LevelUp(u32),
    SwordLevel {
        id: SwordId,
        level: u32,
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
    /// Cortes do Crescente em pleno voo.
    pub waves: Vec<Wave>,
    next_id: EntityId,
}

/// Um golpe do jogador prestes a ser aplicado em um inimigo.
#[derive(Clone, Debug)]
struct Blow {
    sword: SwordId,
    damage: DamageInput,
    posture: PostureHit,
    heavy: bool,
    technique: bool,
    push: f32,
    dir: Vec2,
}

/// Um corte que voa em linha reta.
#[derive(Clone, Debug)]
pub struct Wave {
    pub pos: Vec2,
    pub dir: Vec2,
    /// Pixels que ainda faltam voar.
    left: f32,
    hit: Vec<EntityId>,
    blow: Blow,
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
            waves: Vec::new(),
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
        self.waves_fly(&mut events);
        self.enemies_act(&mut events);
        self.reward(&mut events);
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
        let blow = blow_of(attack, &self.player, sword, dir);
        let Some(shape) = attack.shape(sword) else {
            if attack.just_opened() {
                self.waves.push(Wave {
                    pos: from,
                    dir,
                    left: WAVE_RANGE,
                    hit: Vec::new(),
                    blow,
                });
            }
            return;
        };
        let mut reached = Vec::new();
        for enemy in &mut self.enemies {
            let def = self.data.enemy(enemy.kind);
            if !attack.hit.contains(&enemy.id) && shape.reaches(from, dir, enemy.pos, def.size) {
                strike(enemy, def, &blow, events);
                reached.push(enemy.id);
            }
        }
        for id in reached {
            self.player.landed_hit(blow.technique);
            if let Action::Attack(attack) = &mut self.player.action {
                attack.hit.push(id);
            }
        }
    }

    fn waves_fly(&mut self, events: &mut Vec<Event>) {
        for wave in &mut self.waves {
            wave.pos += wave.dir * WAVE_SPEED;
            wave.left -= WAVE_SPEED;
            if self.map.solid_at(wave.pos) {
                wave.left = 0.0;
                continue;
            }
            for enemy in &mut self.enemies {
                let def = self.data.enemy(enemy.kind);
                let near = (enemy.pos - wave.pos).length() <= WAVE_RADIUS + def.size;
                if near && !wave.hit.contains(&enemy.id) {
                    wave.hit.push(enemy.id);
                    strike(enemy, def, &wave.blow, events);
                    self.player.landed_hit(true);
                }
            }
        }
        self.waves.retain(|w| w.left > 0.0);
    }

    /// Dá a experiência dos inimigos caídos ao jogador e a cada espada que os acertou.
    fn reward(&mut self, events: &mut Vec<Event>) {
        for enemy in self.enemies.iter().filter(|e| e.hp <= 0.0) {
            let xp = self.data.enemy(enemy.kind).xp;
            if self.player.gain_xp(xp) > 0 {
                events.push(Event::LevelUp(self.player.level));
            }
            for &id in &enemy.hit_by {
                if self.player.gain_sword_xp(id, xp) > 0 {
                    events.push(Event::SwordLevel {
                        id,
                        level: self.player.memory(id).level,
                    });
                }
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

fn blow_of(attack: &AttackState, player: &Player, sword: &SwordDef, dir: Vec2) -> Blow {
    let class_mult = match player.class {
        ClassId::Knight => attack.impact_bonus,
        ClassId::Ronin | ClassId::Berserker => player.class_mult(false),
    };
    Blow {
        sword: sword.id,
        damage: DamageInput {
            base: sword.base,
            mv: attack.power(),
            level: player.level,
            strength: player.strength,
            sword_level: player.memory(sword.id).level,
            class_mult,
            posture_broken: false,
            crit: attack.crit,
        },
        posture: attack.posture(sword),
        heavy: attack.heavy(),
        technique: matches!(attack.mv, Move::Technique(_)),
        push: attack.push(),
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
    enemy.push = Push::new(blow.dir, blow.push);
    if !enemy.hit_by.contains(&blow.sword) {
        enemy.hit_by.push(blow.sword);
    }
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
    if let (Action::Thorns { .. }, Some(id)) = (&player.action, player.sword()) {
        let sword = data.sword(id);
        let thorn = AttackState::thorn(sword);
        enemy.stagger(def);
        strike(enemy, def, &blow_of(&thorn, player, sword, toward), events);
        player.landed_hit(true);
        return;
    }
    let facing_it = player.facing.vec().dot(toward) >= 0.0;
    let sword = player
        .sword()
        .map(|id| data.sword(id))
        .filter(|_| facing_it);
    let guard = sword.map_or(GuardResult::None, |s| resolve_guard(player, s, def.damage));
    match (guard, sword) {
        (GuardResult::Blocked { taken }, _) => {
            events.push(Event::Blocked);
            player.defended();
            player.chip(taken, enemy.dir, events);
        }
        (GuardResult::Parried, _) => {
            events.push(Event::Parried);
            player.defended();
            player.release();
            enemy.stagger(def);
            if enemy.shake(def, PostureHit::Fraction(0.5)) {
                events.push(Event::PostureBroken { pos: enemy.pos });
            }
        }
        (GuardResult::Countered, Some(sword)) => {
            player.defended();
            let attack = player.counter(sword, toward, enemy.id);
            enemy.stagger(def);
            strike(enemy, def, &blow_of(&attack, player, sword, toward), events);
            player.landed_hit(false);
        }
        _ => player.hurt(def.damage, enemy.dir, events),
    }
}
