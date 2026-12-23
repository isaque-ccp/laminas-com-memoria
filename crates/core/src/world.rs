use serde::{Deserialize, Serialize};

use crate::boss::Boss;
use crate::branch::Branch;
use crate::data::{ClassId, EnemyKind, GameData, SwordId, SwordKind};
use crate::enemy::{Enemy, EnemyState, EntityId};
use crate::field::{Rampart, Thread, Wave};
use crate::finish::BLEED_POWER;
use crate::input::Input;
use crate::map::{Map, Marker, TILE};
use crate::math::{Rng, Vec2, ticks, vec2};
use crate::player::{Action, Move, PLAYER_HALF, Phase, Player};
use crate::strike::{blow_of, receive, strike, wound};
use crate::technique::TechniqueId;
use crate::trick::Shot;

const MAX_ATTACKERS: usize = 2;
/// Nível que a pedra das ruínas exige.
pub const STONE_LEVEL: u32 = 5;
/// Distância para falar, abrir e descansar.
const INTERACT_REACH: f32 = 24.0;
const RESPAWN_S: f32 = 2.0;

/// Danos que não vêm direto da lâmina.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echo {
    /// As rosas da Espinho da Rainha.
    Blood,
    /// O fio dos Mil Pontos.
    Thread,
}

/// O que aconteceu em um passo, para a tela e o som reagirem.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Dodged,
    /// Escapou de um golpe no último instante.
    PerfectDodge {
        pos: Vec2,
    },
    /// Um golpe final acertou.
    Finished {
        pos: Vec2,
        sword: SwordId,
    },
    /// Um inimigo soltou o ataque especial.
    Trick {
        pos: Vec2,
        kind: EnemyKind,
    },
    /// Um salto caiu no chão.
    Landed {
        pos: Vec2,
        radius: f32,
    },
    /// O crescente do duelista voltou para ele, ou se desfez em uma parede.
    Returned {
        pos: Vec2,
    },
    ShotBroken {
        pos: Vec2,
    },
    /// Um golpe do jogador começou a cortar.
    Swung(Move),
    Hit {
        id: EntityId,
        pos: Vec2,
        amount: i32,
        heavy: bool,
        crit: bool,
    },
    Echo {
        id: EntityId,
        pos: Vec2,
        amount: i32,
        echo: Echo,
    },
    /// O medidor da espada na mão acabou de encher.
    SoulReady(SwordId),
    /// A carga da Quebra-Muro chegou a este nível.
    Charged(u8),
    /// Um golpe que não interrompeu a Quebra-Muro.
    Endured {
        amount: i32,
    },
    /// Os pontos da Agulha estouraram.
    Burst {
        pos: Vec2,
        stitches: u8,
    },
    Rooted {
        pos: Vec2,
    },
    RampartRaised {
        pos: Vec2,
    },
    RampartBroken {
        pos: Vec2,
    },
    /// A Investida esmagou alguém contra a parede.
    Smashed {
        pos: Vec2,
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
    /// Crescentes e estilhaços em pleno voo.
    pub waves: Vec<Wave>,
    /// Os crescentes do duelista.
    pub shots: Vec<Shot>,
    /// Passos de tempo lento que faltam.
    pub slow: u32,
    /// O muro do Tremor e o fio dos Mil Pontos. Só existe um de cada.
    pub rampart: Option<Rampart>,
    pub thread: Option<Thread>,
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
            shots: Vec::new(),
            slow: 0,
            rampart: None,
            thread: None,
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
        self.shots.clear();
        self.slow = 0;
        self.rampart = None;
        self.thread = None;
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
        let sword = self.player.sword();
        let filled = sword.map_or(0.0, |id| self.player.soul.filled(id));
        let around = self.around();
        self.player
            .step(input, &self.data, &self.map, around, &mut events);
        self.hold_target();
        self.drag(&mut events);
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
        if !self.slowed() {
            self.enemies_act(&mut events);
            self.shots_fly(&mut events);
        }
        self.hold_rampart(&mut events);
        self.spread_out();
        self.bleed(&mut events);
        self.reward(&mut events);
        self.enemies.retain(|e| e.hp > 0.0);
        self.wear_thread();
        let after = self.player.sword();
        if sword == after
            && filled < 1.0
            && after.is_some_and(|id| self.player.soul.filled(id) >= 1.0)
        {
            events.extend(after.map(Event::SoulReady));
        }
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
        let Action::Attack(attack) = self.player.action.clone() else {
            return;
        };
        let Some(sword) = self.player.sword().map(|id| self.data.sword(id).clone()) else {
            return;
        };
        if attack.phase() != Phase::Active {
            return;
        }
        let (from, dir) = (self.player.pos, self.player.facing.vec());
        let blow = blow_of(&attack, &self.player, &sword, dir);
        if attack.just_opened() {
            self.unleash(attack.mv, &blow, events);
        }
        let blow = blow.sharpened(&self.player);
        let Some(shape) = attack.shape(&sword) else {
            return;
        };
        let roses = match sword.id {
            SwordId::EspinhoDaRainha if attack.mv != Move::Finisher => self.player.soul.roses,
            _ => 0,
        };
        let (mut reached, mut landed) = (Vec::new(), Vec::new());
        for enemy in &mut self.enemies {
            let def = self.data.enemy(enemy.kind);
            let aimed = match attack.target {
                Some(id) => id == enemy.id,
                None => shape.reaches(from, dir, enemy.pos, def.size),
            };
            if !aimed || enemy.airborne() || attack.hit.contains(&enemy.id) {
                continue;
            }
            reached.push(enemy.id);
            let Some(amount) = strike(enemy, def, &blow, events) else {
                continue;
            };
            landed.push((enemy.id, amount));
            if roses > 0 {
                let pulse = blow.offshoot(BLEED_POWER, 0.0, 0.0, dir).amount();
                enemy.cut_open(roses, pulse, sword.id);
            }
            if sword.id == SwordId::Agulha && (blow.light || blow.technique) {
                enemy.stitch();
            }
            if attack.mv == Move::Branch(Branch::Shoulder) && enemy.kind != EnemyKind::Bragar {
                enemy.stagger(def);
            }
        }
        if let Some(&(first, _)) = landed.first() {
            if roses > 0 {
                self.player.soul.roses = 0;
            }
            if attack.mv == Move::Technique(TechniqueId::MilPontos) {
                self.sew(first);
            }
            if attack.mv == Move::Finisher {
                self.finish(first, &blow, events);
            }
        }
        for n in 0..landed.len() {
            self.player.landed_hit(blow.technique);
            self.player
                .remember(sword.id, attack.mv, n == 0 && attack.hit.is_empty());
        }
        self.pull_thread(&landed, sword.id, events);
        self.break_rampart(&attack, shape, &blow, events);
        if let Action::Attack(attack) = &mut self.player.action {
            attack.hit.extend(reached);
        }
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
        let target = (
            self.player.alive().then_some(self.player.pos),
            self.margin(),
        );
        let mut escaped = false;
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
            let warned = matches!(enemy.state, EnemyState::Windup { .. });
            let flying = enemy.airborne();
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
            if warned && enemy.special && matches!(enemy.state, EnemyState::Strike { .. }) {
                let (pos, kind) = (enemy.pos, enemy.kind);
                events.push(Event::Trick { pos, kind });
                if kind == EnemyKind::Duelist {
                    self.shots.push(Shot::new(pos, enemy.dir, def.damage));
                }
            }
            if flying && !enemy.airborne() {
                events.push(Event::Landed {
                    pos: enemy.pos,
                    radius: def.trick.map_or(self.data.boss.leap_radius, |t| t.reach),
                });
            }
            if touching && self.player.fresh_dodge() {
                enemy.landed = true;
                escaped = true;
            } else if touching && !self.player.invulnerable() {
                enemy.landed = true;
                receive(&mut self.player, enemy, def, &self.data, events);
            }
        }
        if escaped {
            self.dodged(events);
        }
    }

    fn bleed(&mut self, events: &mut Vec<Event>) {
        for enemy in &mut self.enemies {
            if let Some(pulse) = enemy.wear() {
                wound(enemy, pulse, Echo::Blood, events);
            }
        }
    }

    /// Afasta aos poucos inimigos que estão um em cima do outro.
    fn spread_out(&mut self) {
        const NUDGE: f32 = 0.5;
        let awake: Vec<usize> = (0..self.enemies.len())
            .filter(|&i| self.enemies[i].state != EnemyState::Idle && !self.enemies[i].airborne())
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
