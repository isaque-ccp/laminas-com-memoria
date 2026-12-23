use serde::{Deserialize, Serialize};

use crate::boss::Boss;
use crate::combat::{DamageInput, PostureHit, Push, damage};
use crate::data::{ClassId, EnemyDef, EnemyKind, GameData, SwordDef, SwordId, SwordKind};
use crate::enemy::{Enemy, EnemyState, EntityId};
use crate::input::Input;
use crate::map::{Map, Marker, TILE};
use crate::math::{Rng, Vec2, ticks, vec2};
use crate::player::{
    Action, AttackState, GuardResult, Move, PLAYER_HALF, Phase, Player, resolve_guard,
};
use crate::technique::{TechniqueId, WAVE_RADIUS, WAVE_RANGE, WAVE_SPEED};

const MAX_ATTACKERS: usize = 2;
/// Nível que a pedra das ruínas exige.
pub const STONE_LEVEL: u32 = 5;
/// Distância para falar, abrir e descansar.
const INTERACT_REACH: f32 = 24.0;
const RESPAWN_S: f32 = 2.0;

/// O que aconteceu em um passo, para a tela e o som reagirem.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Dodged,
    /// Um golpe do jogador começou a cortar.
    Swung(Move),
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
    /// Acordou na última fogueira.
    Respawned,
    Rested,
    SwordFound(SwordId),
    /// Baú fechado, porque o ferreiro ainda não deu a primeira espada.
    ChestClosed,
    StoneRefused,
    /// 0 é o ferreiro; 1 e 2, os moradores.
    Talk(u8),
    /// Um inimigo defendeu um golpe leve.
    EnemyBlocked {
        pos: Vec2,
    },
    ArenaLocked,
    BossPhase(u8),
    Quake {
        pos: Vec2,
    },
    BossDefeated,
}

/// O que só acontece uma vez por partida.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flags {
    pub chests: [bool; 2],
    pub stone: bool,
    pub duelist: bool,
    pub bragar: bool,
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
    pub flags: Flags,
    pub last_campfire: u8,
    /// Passos jogados e mortes, para a tela final.
    pub steps: u64,
    pub deaths: u32,
    pub arena_locked: bool,
    /// Existe durante a luta contra Bragar.
    pub boss: Option<Boss>,
    rng: Rng,
    /// Passos desde que o jogador caiu.
    fallen: u32,
    next_id: EntityId,
}

/// Um golpe do jogador prestes a ser aplicado em um inimigo.
#[derive(Clone, Debug)]
struct Blow {
    sword: SwordId,
    damage: DamageInput,
    posture: PostureHit,
    heavy: bool,
    light: bool,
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
    pub fn arena(data: GameData, class: ClassId, sword: SwordId, seed: u64) -> Self {
        let map = Map::room(20, 11);
        let player = Player::new(map.center(), class, data.class(class).base_hp, Some(sword));
        World::with(data, map, player, seed)
    }

    /// Uma partida nova, ainda sem espada.
    pub fn new_game(data: GameData, map: Map, class: ClassId, seed: u64) -> Self {
        let start = map.first(Marker::Start).unwrap_or(map.center());
        let player = Player::new(start, class, data.class(class).base_hp, None);
        let mut world = World::with(data, map, player, seed);
        world.populate();
        world
    }

    fn with(data: GameData, map: Map, player: Player, seed: u64) -> Self {
        World {
            data,
            map,
            player,
            enemies: Vec::new(),
            waves: Vec::new(),
            flags: Flags::default(),
            last_campfire: 0,
            steps: 0,
            deaths: 0,
            arena_locked: false,
            boss: None,
            rng: Rng::new(seed),
            fallen: 0,
            next_id: 0,
        }
    }

    /// Põe todos os inimigos em seus lugares, menos os que só aparecem uma vez e já caíram.
    pub(crate) fn populate(&mut self) {
        self.enemies.clear();
        self.waves.clear();
        for (marker, at) in self.map.markers().to_vec() {
            match marker {
                Marker::Spawn(EnemyKind::Duelist) if self.flags.duelist => {}
                Marker::Arena if self.flags.bragar => {}
                Marker::Spawn(kind) => {
                    self.spawn(kind, at);
                }
                Marker::Arena => {
                    self.spawn(EnemyKind::Bragar, at);
                }
                _ => {}
            }
        }
    }

    /// Onde o jogador acorda: logo abaixo da última fogueira.
    pub(crate) fn bed(&self) -> Vec2 {
        self.map
            .first(Marker::Campfire(self.last_campfire))
            .map_or(self.player.pos, |fire| fire + vec2(0.0, TILE))
    }

    /// Recebe do ferreiro uma das espadas iniciais. Só vale uma vez.
    pub fn choose_starter(&mut self, id: SwordId) -> bool {
        let allowed = self.player.owned.is_empty() && SwordId::STARTERS.contains(&id);
        if allowed {
            self.player.receive_sword(id);
        }
        allowed
    }

    /// O que dá para usar perto do jogador.
    pub fn nearby(&self) -> Option<Marker> {
        let from = self.player.pos;
        self.map
            .markers()
            .iter()
            .filter(|(marker, at)| {
                let usable = match marker {
                    Marker::Smith | Marker::Villager(_) | Marker::Campfire(_) => true,
                    Marker::Chest(n) => !self.flags.chests[usize::from(*n)],
                    Marker::Stone => !self.flags.stone,
                    Marker::Start | Marker::Arena | Marker::Spawn(_) => false,
                };
                usable && (*at - from).length() <= INTERACT_REACH
            })
            .min_by(|a, b| (a.1 - from).length().total_cmp(&(b.1 - from).length()))
            .map(|(marker, _)| *marker)
    }

    fn interact(&mut self, events: &mut Vec<Event>) {
        match self.nearby() {
            Some(Marker::Smith) => events.push(Event::Talk(0)),
            Some(Marker::Villager(n)) => events.push(Event::Talk(n + 1)),
            Some(Marker::Campfire(n)) => {
                self.last_campfire = n;
                self.player.rest();
                self.populate();
                events.push(Event::Rested);
            }
            Some(Marker::Chest(n)) => {
                // A primeira espada é sempre a do ferreiro; os baús guardam as outras duas.
                let Some(&starter) = self.player.owned.first() else {
                    events.push(Event::ChestClosed);
                    return;
                };
                let mut others = SwordId::STARTERS.into_iter().filter(|id| *id != starter);
                if let Some(id) = others.nth(usize::from(n)) {
                    self.flags.chests[usize::from(n)] = true;
                    self.find_sword(id, events);
                }
            }
            Some(Marker::Stone) if self.player.level < STONE_LEVEL => {
                events.push(Event::StoneRefused);
            }
            Some(Marker::Stone) => {
                self.flags.stone = true;
                self.find_sword(SwordId::EspinhoDaRainha, events);
            }
            _ => {}
        }
    }

    fn find_sword(&mut self, id: SwordId, events: &mut Vec<Event>) {
        self.player.receive_sword(id);
        events.push(Event::SwordFound(id));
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
        self.steps += 1;
        if !self.player.alive() {
            self.fallen += 1;
            if self.fallen > ticks(RESPAWN_S) {
                self.respawn(&mut events);
                return events;
            }
        }
        let from = self.player.pos;
        let nearest = self
            .enemies
            .iter()
            .map(|e| e.pos)
            .min_by(|a, b| (*a - from).length().total_cmp(&(*b - from).length()));
        self.player
            .step(input, &self.data, &self.map, nearest, &mut events);
        if let Action::Attack(attack) = &self.player.action
            && attack.just_opened()
        {
            events.push(Event::Swung(attack.mv));
        }
        if input.interact && self.player.action == Action::Free {
            self.interact(&mut events);
        }
        self.guard_arena(&mut events);
        self.player_hits(&mut events);
        self.waves_fly(&mut events);
        self.enemies_act(&mut events);
        self.spread_out();
        self.reward(&mut events);
        self.enemies.retain(|e| e.hp > 0.0);
        if events.contains(&Event::Died) {
            self.deaths += 1;
            self.fallen = 0;
        }
        events
    }

    fn respawn(&mut self, events: &mut Vec<Event>) {
        self.set_lock(false);
        self.populate();
        let bed = self.bed();
        self.player.revive(bed);
        events.push(Event::Respawned);
    }

    fn set_lock(&mut self, locked: bool) {
        self.arena_locked = locked;
        self.map.locked = locked;
        if !locked {
            self.boss = None;
        }
    }

    /// Fecha a arena quando o corpo todo do jogador está dentro dela.
    fn guard_arena(&mut self, events: &mut Vec<Event>) {
        if self.arena_locked || !self.player.alive() {
            return;
        }
        let corner = |x: f32, y: f32| {
            let at = self.player.pos + vec2(PLAYER_HALF.x * x, PLAYER_HALF.y * y);
            self.map.in_arena(at)
        };
        let inside =
            corner(-1.0, -1.0) && corner(1.0, -1.0) && corner(-1.0, 1.0) && corner(1.0, 1.0);
        if !inside {
            return;
        }
        let Some(body) = self
            .enemies
            .iter_mut()
            .find(|e| e.kind == EnemyKind::Bragar)
        else {
            return;
        };
        let boss = Boss::new(body);
        self.set_lock(true);
        self.boss = Some(boss);
        events.push(Event::ArenaLocked);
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
                let landed = strike(enemy, def, &blow, events);
                reached.push((enemy.id, landed));
            }
        }
        for (id, landed) in reached {
            if landed {
                self.player.landed_hit(blow.technique);
            }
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
        let mut found = Vec::new();
        for enemy in self.enemies.iter().filter(|e| e.hp <= 0.0) {
            match enemy.kind {
                EnemyKind::Duelist if !self.flags.duelist => {
                    self.flags.duelist = true;
                    found.push(SwordId::LuaPartida);
                }
                EnemyKind::Bragar if !self.flags.bragar => {
                    self.flags.bragar = true;
                    found.push(SwordId::Juramento);
                }
                _ => {}
            }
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
        for id in found {
            self.find_sword(id, events);
            if id == SwordId::Juramento {
                self.set_lock(false);
                events.push(Event::BossDefeated);
            }
        }
    }

    fn enemies_act(&mut self, events: &mut Vec<Event>) {
        let target = self.player.alive().then_some(self.player.pos);
        let busy = |e: &&Enemy| e.attacking();
        let mut attackers = self.enemies.iter().filter(busy).count();
        let mut pouncing = self
            .enemies
            .iter()
            .filter(busy)
            .filter(|e| self.data.enemy(e.kind).circles)
            .count();
        for enemy in &mut self.enemies {
            if enemy.hp <= 0.0 {
                continue;
            }
            let def = self.data.enemy(enemy.kind);
            let touching =
                if enemy.kind == EnemyKind::Bragar && self.map.first(Marker::Arena).is_some() {
                    // Fora da luta, ele só espera.
                    let Some(boss) = &mut self.boss else { continue };
                    let tuning = (def, &self.data.boss);
                    let did = boss.step(enemy, tuning, target, &self.map, &mut self.rng);
                    if did.new_phase {
                        events.push(Event::BossPhase(boss.phase));
                    }
                    if did.quake {
                        events.push(Event::Quake { pos: enemy.pos });
                    }
                    did.touching
                } else {
                    let before = enemy.attacking();
                    let may_attack = attackers < MAX_ATTACKERS && !(def.circles && pouncing > 0);
                    let touching = enemy.step(def, target, &self.map, may_attack);
                    match (before, enemy.attacking()) {
                        (false, true) => {
                            attackers += 1;
                            pouncing += usize::from(def.circles);
                        }
                        (true, false) => {
                            attackers -= 1;
                            pouncing -= usize::from(def.circles);
                        }
                        _ => {}
                    }
                    touching
                };
            if touching && !self.player.invulnerable() {
                enemy.landed = true;
                receive(&mut self.player, enemy, def, &self.data, events);
            }
        }
    }

    /// Afasta aos poucos inimigos que estão um em cima do outro.
    fn spread_out(&mut self) {
        const NUDGE: f32 = 0.5;
        let awake: Vec<usize> = (0..self.enemies.len())
            .filter(|&i| self.enemies[i].state != EnemyState::Idle)
            .collect();
        for (n, &a) in awake.iter().enumerate() {
            for &b in &awake[..n] {
                let (da, db) = (
                    self.data.enemy(self.enemies[a].kind),
                    self.data.enemy(self.enemies[b].kind),
                );
                let gap = self.enemies[a].pos - self.enemies[b].pos;
                if gap.length() >= (da.size + db.size) * 0.9 {
                    continue;
                }
                let way = if gap == Vec2::ZERO {
                    vec2(1.0, 0.0)
                } else {
                    gap.normalized()
                };
                self.enemies[a].shift(da, &self.map, way * NUDGE);
                self.enemies[b].shift(db, &self.map, way * -NUDGE);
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
        light: matches!(attack.mv, Move::Light(_)),
        technique: matches!(attack.mv, Move::Technique(_)),
        push: attack.push(),
        dir,
    }
}

/// Aplica um golpe do jogador em um inimigo. Devolve `false` se ele defendeu.
fn strike(enemy: &mut Enemy, def: &EnemyDef, blow: &Blow, events: &mut Vec<Event>) -> bool {
    enemy.alert();
    if blow.light && enemy.guarding && enemy.dir.dot(blow.dir) <= 0.0 {
        events.push(Event::EnemyBlocked { pos: enemy.pos });
        return false;
    }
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
    true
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
