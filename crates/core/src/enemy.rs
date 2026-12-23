use crate::combat::{PostureHit, Push};
use crate::data::{EnemyDef, EnemyKind, SwordId, TrickDef};
use crate::map::Map;
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;
use crate::soul::MAX_ROSES;
use crate::trick::{AGAIN_S, LANDING, LEAP_RANGE, TRICK_EVERY};

pub type EntityId = u32;

const STUN_S: f32 = 1.5;
/// O mínimo que o alvo de um golpe final fica parado, em passos.
const HELD: u32 = 20;
const POSTURE_WAIT_S: f32 = 3.0;
/// Quem persegue desiste além destas medidas, em vezes a distância em que percebe o jogador.
const LOSES_SIGHT: f32 = 1.5;
const LEASH: f32 = 3.5;
/// Se não chegar em casa nesse tempo, reaparece lá.
const RETURN_S: f32 = 6.0;
/// Distância em que os lobos rodeiam o jogador.
const CIRCLE: f32 = 60.0;
/// Pontos da Agulha: quantos cabem e quanto duram.
pub const MAX_STITCHES: u8 = 6;
const STITCH_S: f32 = 6.0;
/// Pulsos de sangue de cada rosa, e de quantos em quantos passos.
const PULSES_PER_ROSE: u32 = 4;
const PULSE_EVERY: u32 = 20;
/// Quanto tempo as raízes prendem.
const ROOT_S: f32 = 2.0;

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
    /// Ataques já começados e se o atual é o especial.
    attacks: u32,
    pub(crate) special: bool,
    /// Onde o salto cai, e quantos passos ele passa no ar.
    pub mark: Vec2,
    air: u32,
    pub(crate) push: Push,
    /// As espadas que já o acertaram, para dividirem a experiência.
    pub(crate) hit_by: Vec<SwordId>,
    /// Se o ataque atual já foi recebido ou defendido.
    pub(crate) landed: bool,
    /// Passos que faltam para a postura voltar.
    posture_wait: u32,
    /// Pontos que a Agulha deixou, e em quantos passos eles caem.
    pub stitches: u8,
    pub stitch_left: u32,
    pub(crate) bleed: Option<Bleed>,
    /// Passos preso pelas raízes da Roseira.
    pub rooted: u32,
}

/// O sangramento das rosas.
#[derive(Clone, Debug)]
pub(crate) struct Bleed {
    pub left: u32,
    pub damage: i32,
    pub sword: SwordId,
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
            attacks: 0,
            special: false,
            mark: pos,
            air: 0,
            push: Push::default(),
            hit_by: Vec::new(),
            landed: false,
            posture_wait: 0,
            stitches: 0,
            stitch_left: 0,
            bleed: None,
            rooted: 0,
        }
    }

    /// Se está avisando ou dando um golpe.
    pub fn attacking(&self) -> bool {
        matches!(
            self.state,
            EnemyState::Windup { .. } | EnemyState::Strike { .. }
        )
    }

    /// Se está avisando ou dando o ataque especial.
    pub fn tricking(&self) -> bool {
        self.special && self.attacking()
    }

    /// Altura no meio de um salto, de 0 a 1. No chão, `None`.
    pub fn height(&self) -> Option<f32> {
        let EnemyState::Strike { left } = self.state else {
            return None;
        };
        let leaps = matches!(self.kind, EnemyKind::Slime | EnemyKind::Bragar);
        (self.special && leaps && left > LANDING)
            .then(|| (self.flown() * std::f32::consts::PI).sin())
    }

    /// Quanto do salto já passou, de 0 a 1.
    pub fn flown(&self) -> f32 {
        match self.state {
            EnemyState::Strike { left } => {
                1.0 - left.saturating_sub(LANDING) as f32 / self.air.max(1) as f32
            }
            _ => 0.0,
        }
    }

    /// Quem está no ar não é atingido.
    pub fn airborne(&self) -> bool {
        self.height().is_some()
    }

    /// Salta para onde o jogador está agora. Devolve a duração do golpe, com a queda.
    pub(crate) fn take_off(&mut self, target: Option<Vec2>, seconds: f32) -> u32 {
        let way = target.map_or(Vec2::ZERO, |t| t - self.pos);
        self.mark = self.pos + way.normalized() * way.length().min(LEAP_RANGE);
        self.air = ticks(seconds);
        self.air + LANDING
    }

    /// Um passo do salto, com `left` passos até o fim do golpe.
    pub(crate) fn fly(&mut self, def: &EnemyDef, map: &Map, left: u32) {
        if left > LANDING {
            let step = (self.mark - self.pos) * (1.0 / (left - LANDING) as f32);
            self.shift(def, map, step);
        }
    }

    /// Continua atordoado até um golpe final chegar.
    pub(crate) fn hold(&mut self) {
        if let EnemyState::Stunned { left } = &mut self.state {
            *left = (*left).max(HELD);
        }
    }

    /// Volta a si depois de um golpe final.
    pub(crate) fn stand_up(&mut self, def: &EnemyDef) {
        self.posture = def.posture;
        self.state = EnemyState::Recover {
            left: ticks(def.rest_s),
        };
    }

    /// O especial, se for a vez dele.
    fn next_trick(&self, def: &EnemyDef) -> Option<TrickDef> {
        def.trick
            .filter(|_| self.attacks % TRICK_EVERY == TRICK_EVERY - 1)
    }

    /// O especial em andamento.
    fn trick(&self, def: &EnemyDef) -> Option<TrickDef> {
        def.trick.filter(|_| self.special)
    }

    /// Começa o corte e devolve quantos passos ele dura.
    fn open(&mut self, def: &EnemyDef, target: Option<Vec2>) -> u32 {
        match self.trick(def) {
            Some(trick) if self.kind == EnemyKind::Slime => self.take_off(target, trick.strike_s),
            Some(trick) => ticks(trick.strike_s),
            None => ticks(def.lunge_s),
        }
    }

    /// Anda no corte e diz se ele alcança quem está a `gap` pixels, já no lugar novo.
    fn cut(
        &mut self,
        def: &EnemyDef,
        (target, margin): (Option<Vec2>, f32),
        map: &Map,
        left: u32,
    ) -> bool {
        let trick = self.trick(def);
        match (trick, self.kind) {
            (Some(_), EnemyKind::Slime) => self.fly(def, map, left),
            (Some(_), EnemyKind::Skeleton | EnemyKind::Duelist) => {}
            _ => self.advance(def, map, def.lunge / ticks(def.lunge_s) as f32),
        }
        let gap = target.map_or(f32::INFINITY, |t| (t - self.pos).length()) - margin;
        match (trick, self.kind) {
            (Some(trick), EnemyKind::Slime) => left <= LANDING && gap < trick.reach,
            (Some(trick), EnemyKind::Skeleton) => gap < trick.reach,
            // O crescente dele voa sozinho.
            (Some(_), EnemyKind::Duelist) => false,
            _ => gap < def.size + PLAYER_RADIUS,
        }
    }

    /// Reage a um golpe, mesmo que ainda não tenha visto o jogador.
    pub(crate) fn alert(&mut self) {
        if matches!(self.state, EnemyState::Idle | EnemyState::Return { .. }) {
            self.state = EnemyState::Chase;
        }
    }

    pub fn bleeding(&self) -> bool {
        self.bleed.is_some()
    }

    /// Deixa mais um ponto da Agulha.
    pub(crate) fn stitch(&mut self) {
        self.stitches = (self.stitches + 1).min(MAX_STITCHES);
        self.stitch_left = ticks(STITCH_S);
    }

    /// Sangra por mais `roses` rosas, com `damage` em cada pulso.
    pub(crate) fn cut_open(&mut self, roses: u8, damage: i32, sword: SwordId) {
        let more = u32::from(roses) * PULSES_PER_ROSE * PULSE_EVERY;
        let left = self.bleed.as_ref().map_or(0, |b| b.left) + more;
        let most = u32::from(MAX_ROSES) * PULSES_PER_ROSE * PULSE_EVERY;
        self.bleed = Some(Bleed {
            left: left.min(most),
            damage,
            sword,
        });
    }

    /// Prende quem atacou a Roseira. Bragar é forte demais e só descansa.
    pub(crate) fn root(&mut self, def: &EnemyDef) {
        self.stagger(def);
        if self.kind != EnemyKind::Bragar && !self.stunned() {
            self.rooted = ticks(ROOT_S);
            self.state = EnemyState::Recover { left: self.rooted };
        }
    }

    /// Passa o tempo do que as espadas deixaram nele. Devolve o pulso de sangue deste passo.
    pub(crate) fn wear(&mut self) -> Option<(i32, SwordId)> {
        self.rooted = self.rooted.saturating_sub(1);
        self.stitch_left = self.stitch_left.saturating_sub(1);
        if self.stitch_left == 0 {
            self.stitches = 0;
        }
        let bleed = self.bleed.as_mut()?;
        bleed.left -= 1;
        let pulse = bleed
            .left
            .is_multiple_of(PULSE_EVERY)
            .then_some((bleed.damage, bleed.sword));
        if bleed.left == 0 {
            self.bleed = None;
        }
        pulse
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
        if self.rooted == 0 {
            self.shift(def, map, pushed);
        }
        self.recover_posture(def);
    }

    pub(crate) fn shift(&mut self, def: &EnemyDef, map: &Map, delta: Vec2) {
        self.pos = map.slide(self.pos, vec2(def.size - 1.0, def.size - 2.0), delta);
    }

    /// Anda `pixels` para onde olha.
    pub(crate) fn advance(&mut self, def: &EnemyDef, map: &Map, pixels: f32) {
        self.shift(def, map, self.dir * pixels);
    }

    /// Avança um passo. `target` é o jogador, se estiver vivo, e a folga em volta dele que ainda
    /// conta como encostar. Sem `may_attack`, espera a vez.
    /// Devolve `true` quando um ataque ainda não recebido está encostando nele.
    pub(crate) fn step(
        &mut self,
        def: &EnemyDef,
        (target, margin): (Option<Vec2>, f32),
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
                    self.stitches = 0;
                    self.bleed = None;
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
                            left: self.open(def, target),
                        }
                    }
                    _ => EnemyState::Windup { left: left - 1 },
                };
            }
            EnemyState::Strike { left } => {
                touching = self.cut(def, (target, margin), map, left) && !self.landed;
                self.state = if left > 1 {
                    EnemyState::Strike { left: left - 1 }
                } else if self.strikes_left > 1 && target.is_some() {
                    self.strikes_left -= 1;
                    let again = if self.special { AGAIN_S } else { def.windup_s };
                    EnemyState::Windup { left: ticks(again) }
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
        let trick = self.next_trick(def);
        if ready && distance <= trick.map_or(def.range, |t| t.range) {
            self.attack(def, trick);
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

    fn attack(&mut self, def: &EnemyDef, trick: Option<TrickDef>) {
        self.attacks += 1;
        self.special = trick.is_some();
        self.strikes_left = match (trick, self.kind) {
            (None, _) => def.strikes,
            (Some(_), EnemyKind::Wolf) => 2,
            (Some(_), _) => 1,
        };
        self.state = EnemyState::Windup {
            left: ticks(trick.map_or(def.windup_s, |t| t.windup_s)),
        };
    }

    /// Começa o ataque especial agora, para mostrá-lo sem esperar a vez.
    pub fn show_trick(&mut self, def: &EnemyDef) {
        self.attack(def, def.trick);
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
