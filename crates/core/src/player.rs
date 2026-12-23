use crate::combat::{PostureHit, Push, Shape};
use crate::data::{ClassId, GameData, SwordDef, SwordId, SwordKind};
use crate::enemy::EntityId;
use crate::input::Input;
use crate::map::Map;
use crate::math::{Dir8, TICK_RATE, Vec2, ticks, vec2};
use crate::progress::{MAX_IMPACTS, MAX_STREAK, SwordProgress};
use crate::technique::TechniqueId;
use crate::world::Event;

const WALK_SPEED: f32 = 80.0;
const DODGE_DISTANCE: f32 = 56.0;
const DODGE_S: f32 = 0.35;
const DODGE_SAFE_S: f32 = 0.2;
const DODGE_COST: f32 = 20.0;
const HEAVY_COST: f32 = 25.0;
const BLOCK_COST: f32 = 15.0;
const STAMINA_PER_S: f32 = 35.0;
const STAMINA_WAIT_S: f32 = 0.5;
/// O pesado dura mais que o leve da mesma espada.
const HEAVY_TIME: f32 = 1.6;
/// Quanto o jogador avança durante a preparação de um golpe, para acompanhar o empurrão no alvo.
const ATTACK_ADVANCE: f32 = 4.5;
/// Quanto o golpe pesado da rapieira atravessa.
const RAPIER_CHARGE: f32 = 56.0;
/// Depois de aparar ou contra-atacar no vazio, a guarda baixa por um instante.
const GUARD_REST_S: f32 = 0.2;
const TRANSITION_S: f32 = 0.4;
/// Tempo para trocar de espada depois de um acerto e soltar o golpe de transição.
const TRANSITION_WINDOW_S: f32 = 0.35;
const TRANSITION_WAIT_S: f32 = 1.5;
/// Até onde a transição da rapieira busca um alvo, e a que distância para dele.
const LUNGE_SEEK: f32 = 96.0;
const LUNGE_STOP: f32 = 16.0;
const HITS_PER_CHARGE: u8 = 6;
const MAX_CHARGES: u8 = 3;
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
    Guard {
        t: u32,
    },
    /// A Roseira: todo golpe recebido vira contra-ataque.
    Thorns {
        t: u32,
    },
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

/// O golpe que está saindo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Posição no combo, de 1 a 3.
    Light(u8),
    Heavy,
    /// Resposta da katana a um golpe defendido.
    Counter,
    /// Golpe da espada que entra em uma troca.
    Transition,
    Technique(TechniqueId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttackState {
    pub mv: Move,
    pub kind: SwordKind,
    pub crit: bool,
    pub t: u32,
    pub total: u32,
    /// Quem este golpe já acertou.
    pub hit: Vec<EntityId>,
    /// Bônus dos impactos do Cavaleiro gastos neste golpe.
    pub(crate) impact_bonus: f32,
    /// Quanto o jogador anda na preparação e no corte.
    advance: [Vec2; 2],
    queued: Option<Queued>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Queued {
    Light,
    Heavy,
}

impl AttackState {
    fn new(mv: Move, sword: &SwordDef, dir: Vec2) -> Self {
        let total = match mv {
            Move::Light(_) | Move::Counter => ticks(sword.light_s),
            Move::Heavy => ticks(sword.light_s * HEAVY_TIME),
            Move::Transition => ticks(TRANSITION_S),
            Move::Technique(id) => id.total(),
        };
        let advance = match (mv, sword.kind) {
            (Move::Heavy, SwordKind::Rapier) => [Vec2::ZERO, dir * RAPIER_CHARGE],
            (Move::Technique(id), _) => [Vec2::ZERO, dir * id.dash()],
            _ => [dir * ATTACK_ADVANCE, Vec2::ZERO],
        };
        AttackState {
            mv,
            kind: sword.kind,
            crit: mv == Move::Transition && sword.kind == SwordKind::Katana,
            t: 0,
            total,
            hit: Vec::new(),
            impact_bonus: 1.0,
            advance,
            queued: None,
        }
    }

    /// Um espinho da Roseira.
    pub(crate) fn thorn(sword: &SwordDef) -> Self {
        AttackState::new(Move::Technique(TechniqueId::Roseira), sword, Vec2::ZERO)
    }

    pub fn heavy(&self) -> bool {
        self.mv == Move::Heavy
    }

    /// Passos feitos quando a preparação e o corte terminam: 30% e 60% do golpe.
    fn marks(&self) -> (u32, u32) {
        if let Move::Technique(id) = self.mv {
            return id.marks();
        }
        (
            (self.total as f32 * 0.3) as u32,
            (self.total as f32 * 0.6) as u32,
        )
    }

    /// 30% de preparação, 30% cortando e 40% de recuperação.
    pub fn phase(&self) -> Phase {
        let (windup, active) = self.marks();
        if self.t <= windup {
            Phase::Windup
        } else if self.t <= active {
            Phase::Active
        } else {
            Phase::Recovery
        }
    }

    /// Andamento do corte: negativo na preparação, de 0 a 1 enquanto corta e acima de 1 depois.
    pub fn cut(&self) -> f32 {
        let (windup, active) = self.marks();
        (self.t as f32 - windup as f32) / (active - windup).max(1) as f32
    }

    /// Quanto o jogador anda neste passo do golpe.
    fn movement(&self) -> Vec2 {
        let (windup, active) = self.marks();
        match self.phase() {
            Phase::Windup => self.advance[0] * (1.0 / windup.max(1) as f32),
            Phase::Active => self.advance[1] * (1.0 / (active - windup).max(1) as f32),
            Phase::Recovery => Vec2::ZERO,
        }
    }

    /// Multiplicador de dano do golpe.
    pub(crate) fn power(&self) -> f32 {
        match self.mv {
            Move::Light(3) | Move::Counter => 1.5,
            Move::Light(_) => 1.0,
            Move::Heavy => 1.8,
            Move::Transition => 1.2,
            Move::Technique(id) => id.power(),
        }
    }

    /// Quanto o golpe empurra, em pixels.
    pub(crate) fn push(&self) -> f32 {
        match self.mv {
            Move::Heavy => 14.0,
            Move::Technique(id) => id.push(),
            _ => 4.0,
        }
    }

    /// Verdadeiro no primeiro passo do corte.
    pub(crate) fn just_opened(&self) -> bool {
        self.t == self.marks().0 + 1
    }

    pub(crate) fn posture(&self, sword: &SwordDef) -> PostureHit {
        match self.mv {
            Move::Heavy | Move::Counter => PostureHit::Points(sword.posture * 2.0),
            Move::Technique(id) => id.posture(sword),
            Move::Transition if self.kind == SwordKind::Greatsword => PostureHit::Break,
            _ => PostureHit::Points(sword.posture),
        }
    }

    /// O que o golpe alcança, ou `None` se ele não corta de perto.
    pub(crate) fn shape(&self, sword: &SwordDef) -> Option<Shape> {
        let reach = sword.reach;
        Some(match (self.mv, self.kind) {
            (Move::Technique(id), _) => return id.shape(),
            (Move::Counter, _) => Shape::Arc {
                reach: reach + 8.0,
                cos: 0.2,
            },
            (_, SwordKind::Katana) => Shape::Arc { reach, cos: 0.5 },
            (Move::Heavy, SwordKind::Greatsword) => Shape::Arc {
                reach: reach + 4.0,
                cos: 0.7,
            },
            (_, SwordKind::Greatsword) => Shape::Arc { reach, cos: 0.2 },
            (Move::Heavy, SwordKind::Rapier) => Shape::Thrust { reach: 20.0 },
            (_, SwordKind::Rapier) => Shape::Thrust { reach },
        })
    }
}

/// O que a defesa fez com um golpe recebido de frente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuardResult {
    None,
    Blocked { taken: f32 },
    Parried,
    Countered,
}

/// Aplica a defesa da espada a um golpe de `incoming` de dano.
pub fn resolve_guard(player: &mut Player, sword: &SwordDef, incoming: f32) -> GuardResult {
    let Action::Guard { t } = player.action else {
        return GuardResult::None;
    };
    let in_time = t <= ticks(sword.guard_s);
    match sword.kind {
        SwordKind::Greatsword if player.spend(BLOCK_COST) => GuardResult::Blocked {
            taken: incoming * (1.0 - sword.block),
        },
        SwordKind::Rapier if in_time => GuardResult::Parried,
        SwordKind::Katana if in_time => GuardResult::Countered,
        _ => GuardResult::None,
    }
}

/// Botões seguráveis que desceram neste passo.
#[derive(Clone, Copy)]
struct Pressed {
    heavy: bool,
    guard: bool,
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
    /// As duas espadas em uso e qual está na mão.
    pub equipped: [Option<SwordId>; 2],
    pub active: usize,
    /// Cargas de técnica prontas e acertos na próxima.
    pub charges: u8,
    pub charge_hits: u8,
    pub level: u32,
    pub xp: u32,
    /// Pontos para gastar.
    pub points: u32,
    pub strength: u32,
    pub vigor: u32,
    pub endurance: u32,
    /// Acertos seguidos do Ronin.
    pub streak: u8,
    /// Impactos guardados pelo Cavaleiro.
    pub impacts: u8,
    pub owned: Vec<SwordId>,
    /// Técnica fixada, se não for a da espada na mão.
    pub pinned: Option<TechniqueId>,
    pub(crate) memories: [SwordProgress; SwordId::ALL.len()],
    /// Passos desde o último acerto.
    pub since_hit: u32,
    /// Verdadeiro se o jogador andou no último passo.
    pub walking: bool,
    stamina_wait: u32,
    /// Passos de proteção que faltam depois de levar dano.
    safe: u32,
    push: Push,
    heavy_was_down: bool,
    guard_was_down: bool,
    transition_wait: u32,
}

impl Player {
    pub fn new(pos: Vec2, class: ClassId, max_hp: f32, sword: Option<SwordId>) -> Self {
        Player {
            pos,
            facing: Dir8::Down,
            hp: max_hp,
            max_hp,
            stamina: 100.0,
            max_stamina: 100.0,
            action: Action::Free,
            class,
            equipped: [sword, None],
            active: 0,
            charges: 0,
            charge_hits: 0,
            level: 1,
            xp: 0,
            points: 0,
            strength: 0,
            vigor: 0,
            endurance: 0,
            streak: 0,
            impacts: 0,
            owned: sword.into_iter().collect(),
            pinned: None,
            memories: Default::default(),
            since_hit: u32::MAX,
            walking: false,
            stamina_wait: 0,
            safe: 0,
            push: Push::default(),
            heavy_was_down: false,
            guard_was_down: false,
            transition_wait: 0,
        }
    }

    /// A espada na mão.
    pub fn sword(&self) -> Option<SwordId> {
        self.equipped[self.active]
    }

    /// Põe uma espada em um espaço, cancelando o que estiver fazendo. Se ela já está no outro
    /// espaço, as duas trocam de lugar. Devolve `false` se o jogador não a tem.
    pub fn equip(&mut self, slot: usize, id: SwordId) -> bool {
        if !self.owned.contains(&id) {
            return false;
        }
        let other = 1 - slot;
        if self.equipped[other] == Some(id) {
            self.equipped.swap(0, 1);
        } else {
            self.equipped[slot] = Some(id);
        }
        if self.equipped[self.active].is_none() {
            self.active = 1 - self.active;
        }
        if self.alive() {
            self.action = Action::Free;
        }
        true
    }

    /// Guarda uma espada nova e a equipa se houver espaço.
    pub(crate) fn receive_sword(&mut self, id: SwordId) {
        self.owned.push(id);
        if let Some(slot) = [self.active, 1 - self.active]
            .into_iter()
            .find(|&slot| self.equipped[slot].is_none())
        {
            self.equipped[slot] = Some(id);
        }
    }

    /// Descansa em uma fogueira.
    pub(crate) fn rest(&mut self) {
        self.hp = self.max_hp;
        self.stamina = self.max_stamina;
        self.streak = 0;
    }

    /// Acorda ao lado de uma fogueira, depois de cair.
    pub(crate) fn revive(&mut self, at: Vec2) {
        self.rest();
        self.pos = at;
        self.facing = Dir8::Down;
        self.action = Action::Free;
        self.push = Push::default();
        self.impacts = 0;
        self.safe = 0;
    }

    pub fn alive(&self) -> bool {
        self.action != Action::Dead
    }

    pub fn invulnerable(&self) -> bool {
        let dodging = matches!(self.action, Action::Dodge { t, .. } if t <= ticks(DODGE_SAFE_S));
        let shielded = matches!(&self.action, Action::Attack(a)
            if a.phase() != Phase::Recovery
                && matches!(a.mv, Move::Technique(id) if id.protects()));
        dodging || shielded || self.recently_hurt() || !self.alive()
    }

    /// Protegido por ter acabado de levar dano.
    pub fn recently_hurt(&self) -> bool {
        self.safe > 0
    }

    /// Avança um passo. `nearest` é o inimigo mais próximo.
    pub(crate) fn step(
        &mut self,
        input: &Input,
        data: &GameData,
        map: &Map,
        nearest: Option<Vec2>,
        events: &mut Vec<Event>,
    ) {
        let pressed = Pressed {
            heavy: input.heavy && !self.heavy_was_down,
            guard: input.guard && !self.guard_was_down,
        };
        self.heavy_was_down = input.heavy;
        self.guard_was_down = input.guard;
        self.walking = false;
        if !self.alive() {
            return;
        }
        self.recover_stamina();
        self.safe = self.safe.saturating_sub(1);
        self.since_hit = self.since_hit.saturating_add(1);
        self.transition_wait = self.transition_wait.saturating_sub(1);
        let pushed = self.push.advance();
        self.pos = map.slide(self.pos, PLAYER_HALF, pushed);

        let stick = if input.mv.length() > 1.0 {
            input.mv.normalized()
        } else {
            input.mv
        };
        if input.swap {
            self.swap(data, nearest, events);
        }
        let sword = self.sword().map(|id| data.sword(id));
        self.start_action(input, pressed, stick, sword, events);
        self.advance_action(input, pressed, stick, sword, map);
    }

    /// Troca de espada. Logo depois de um acerto, a que entra já sai golpeando.
    fn swap(&mut self, data: &GameData, nearest: Option<Vec2>, events: &mut Vec<Event>) {
        let other = 1 - self.active;
        let Some(incoming) = self.equipped[other] else {
            return;
        };
        let busy = match &self.action {
            Action::Attack(a) => a.phase() == Phase::Windup,
            Action::Charge { .. } | Action::Thorns { .. } | Action::Hurt { .. } | Action::Dead => {
                true
            }
            Action::Free | Action::Guard { .. } | Action::Dodge { .. } => false,
        };
        if busy {
            return;
        }
        self.active = other;
        if matches!(self.action, Action::Dodge { .. }) {
            return;
        }
        self.action = Action::Free;
        if self.transition_wait > 0 || self.since_hit > ticks(TRANSITION_WINDOW_S) {
            return;
        }
        let sword = data.sword(incoming);
        let to_target = nearest
            .map(|n| n - self.pos)
            .filter(|d| d.length() <= LUNGE_SEEK);
        let mut attack = AttackState::new(Move::Transition, sword, self.facing.vec());
        if let (SwordKind::Rapier, Some(to)) = (sword.kind, to_target) {
            self.face(to);
            attack.advance[0] = to.normalized() * (to.length() - LUNGE_STOP).max(0.0);
        }
        self.transition_wait = ticks(TRANSITION_WAIT_S);
        self.action = Action::Attack(attack);
        events.push(Event::Transition { kind: sword.kind });
    }

    /// Começa uma ação nova, se a atual permitir.
    fn start_action(
        &mut self,
        input: &Input,
        pressed: Pressed,
        stick: Vec2,
        sword: Option<&SwordDef>,
        events: &mut Vec<Event>,
    ) {
        let free = matches!(self.action, Action::Free);
        let recovering = matches!(&self.action, Action::Attack(a) if a.phase() == Phase::Recovery);
        let guarding = matches!(self.action, Action::Guard { .. });

        if input.dodge && (free || recovering || guarding) && self.spend(DODGE_COST) {
            self.face(stick);
            let dir = if stick == Vec2::ZERO {
                self.facing.vec()
            } else {
                stick.normalized()
            };
            self.action = Action::Dodge { t: 0, dir };
            events.push(Event::Dodged);
            return;
        }
        let Some(sword) = sword else { return };
        // O bloqueio do montante vale enquanto segurado; as outras defesas, a cada toque.
        let holds = sword.kind == SwordKind::Greatsword;
        if (free || recovering) && input.technique && self.charges > 0 {
            self.start_technique(stick, sword, events);
        } else if free && pressed.heavy {
            self.start_heavy(stick, sword);
        } else if free && input.light {
            self.start_light(stick, sword, 1);
        } else if (free || recovering) && (pressed.guard || (holds && input.guard)) {
            self.face(stick);
            self.action = Action::Guard { t: 0 };
        }
    }

    fn start_light(&mut self, stick: Vec2, sword: &SwordDef, combo: u8) {
        self.face(stick);
        let attack = AttackState::new(Move::Light(combo), sword, self.facing.vec());
        self.action = Action::Attack(attack);
    }

    fn start_technique(&mut self, stick: Vec2, sword: &SwordDef, events: &mut Vec<Event>) {
        let Some(id) = self.current_technique() else {
            return;
        };
        self.charges -= 1;
        self.face(stick);
        self.action = if id == TechniqueId::Roseira {
            Action::Thorns { t: 0 }
        } else {
            Action::Attack(AttackState::new(
                Move::Technique(id),
                sword,
                self.facing.vec(),
            ))
        };
        events.push(Event::Technique(id));
    }

    /// Cria um golpe pesado, que gasta os impactos do Cavaleiro mesmo se errar.
    fn heavy_attack(&mut self, sword: &SwordDef) -> AttackState {
        let mut attack = AttackState::new(Move::Heavy, sword, self.facing.vec());
        attack.impact_bonus = self.class_mult(true);
        self.impacts = 0;
        attack
    }

    fn start_heavy(&mut self, stick: Vec2, sword: &SwordDef) {
        if !self.spend(HEAVY_COST) {
            return;
        }
        self.face(stick);
        self.action = if sword.kind == SwordKind::Katana {
            Action::Charge { t: 0 }
        } else {
            Action::Attack(self.heavy_attack(sword))
        };
    }

    fn advance_action(
        &mut self,
        input: &Input,
        pressed: Pressed,
        stick: Vec2,
        sword: Option<&SwordDef>,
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
                } else if let Some(sword) = sword {
                    let crit = on_glint(*t);
                    let mut attack = self.heavy_attack(sword);
                    attack.crit = crit;
                    attack.t = 1;
                    self.action = Action::Attack(attack);
                }
            }
            Action::Attack(attack) => {
                attack.t += 1;
                if matches!(attack.mv, Move::Technique(id) if id.repeats(attack.t)) {
                    attack.hit.clear();
                }
                self.pos = map.slide(self.pos, PLAYER_HALF, attack.movement());
                if attack.phase() != Phase::Windup {
                    if pressed.heavy {
                        attack.queued = Some(Queued::Heavy);
                    } else if input.light {
                        attack.queued = Some(Queued::Light);
                    }
                }
                if attack.t >= attack.total {
                    let (queued, mv) = (attack.queued, attack.mv);
                    self.action = Action::Free;
                    let combo = if let Move::Light(n) = mv {
                        n % 3 + 1
                    } else {
                        1
                    };
                    match (queued, sword) {
                        (Some(Queued::Light), Some(sword)) => self.start_light(stick, sword, combo),
                        (Some(Queued::Heavy), Some(sword)) => self.start_heavy(stick, sword),
                        _ => {}
                    }
                }
            }
            Action::Guard { t } => {
                *t += 1;
                let over = match sword {
                    Some(s) if s.kind == SwordKind::Greatsword => !input.guard,
                    Some(s) => *t > ticks(s.guard_s) + ticks(GUARD_REST_S),
                    None => true,
                };
                if over {
                    self.action = Action::Free;
                }
            }
            Action::Thorns { t } => {
                *t += 1;
                if *t >= TechniqueId::Roseira.total() {
                    self.action = Action::Free;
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

    /// Conta um acerto. Os de técnica não enchem cargas, para uma não pagar a outra.
    pub(crate) fn landed_hit(&mut self, technique: bool) {
        self.since_hit = 0;
        if self.class == ClassId::Ronin {
            self.streak = (self.streak + 1).min(MAX_STREAK);
        }
        if self.charges < MAX_CHARGES && !technique {
            self.charge_hits += 1;
            if self.charge_hits == HITS_PER_CHARGE {
                self.charge_hits = 0;
                self.charges += 1;
            }
        }
    }

    /// Começa o contra-ataque da katana contra quem já foi atingido por ele.
    pub(crate) fn counter(&mut self, sword: &SwordDef, dir: Vec2, target: EntityId) -> AttackState {
        self.face(dir);
        let mut attack = AttackState::new(Move::Counter, sword, Vec2::ZERO);
        attack.t = attack.marks().0;
        attack.hit.push(target);
        self.action = Action::Attack(attack.clone());
        attack
    }

    /// Conta uma defesa bem-sucedida.
    pub(crate) fn defended(&mut self) {
        if self.class == ClassId::Knight {
            self.impacts = (self.impacts + 1).min(MAX_IMPACTS);
        }
    }

    /// Volta a ficar livre, por exemplo depois de aparar.
    pub(crate) fn release(&mut self) {
        self.action = Action::Free;
    }

    /// Perde vida sem ser interrompido, atrás do bloqueio.
    pub(crate) fn chip(&mut self, amount: f32, dir: Vec2, events: &mut Vec<Event>) {
        self.push = Push::new(dir, HURT_PUSH / 2.0);
        self.lose_hp(amount, events);
    }

    fn lose_hp(&mut self, amount: f32, events: &mut Vec<Event>) {
        self.hp = (self.hp - amount).max(0.0);
        self.streak = 0;
        if self.hp == 0.0 {
            self.action = Action::Dead;
            events.push(Event::Died);
        }
    }

    /// Recebe um golpe vindo da direção `dir`. Quem chama confere a invencibilidade.
    pub(crate) fn hurt(&mut self, amount: f32, dir: Vec2, events: &mut Vec<Event>) {
        self.push = Push::new(dir, HURT_PUSH);
        self.safe = ticks(HURT_SAFE_S);
        self.action = Action::Hurt { t: 0 };
        events.push(Event::PlayerHurt {
            amount: amount.round() as i32,
        });
        self.lose_hp(amount, events);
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
