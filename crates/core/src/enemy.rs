mod beasts;

pub use beasts::{CRASH_S, KICKED, StagMove};

use crate::ailment::{Pulse, lasting, rest_pulse};
use crate::blood::Burst;
use crate::combat::{PostureHit, Push};
use crate::data::{CHAMPION_SIZE, EnemyDef, EnemyKind, SMALL_SIZE, SwordId, TrickDef};
use crate::map::Map;
use crate::modifier::ModId;
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;
use crate::soul::MAX_ROSES;
use crate::trick::{AGAIN_S, FAN, LANDING, LEAP_RANGE, Shot, TRICK_EVERY};

pub type EntityId = u32;

const STUN_S: f32 = 1.5;
/// O mínimo que o alvo de um golpe final fica parado, em passos.
const HELD: u32 = 20;
const POSTURE_WAIT_S: f32 = 3.0;
/// Quem persegue desiste além destas medidas, em vezes a distância em que percebe o jogador.
pub(crate) const LOSES_SIGHT: f32 = 1.5;
const LEASH: f32 = 3.5;
/// Chamado de novo pelo bando, quem volta para casa só dá meia-volta a menos disto dela. Mais longe,
/// ficaria indo e vindo no limite da perseguição.
const TURN_BACK: f32 = 1.5;
/// Se não chegar em casa nesse tempo, reaparece lá.
const RETURN_S: f32 = 6.0;
/// Distância em que os lobos rodeiam o jogador.
const CIRCLE: f32 = 60.0;
/// A Sanguessuga bebe com a vida abaixo desta parte, e recupera esta outra.
const THIRSTY: f32 = 0.75;
pub(crate) const DRINK_HEAL: f32 = 0.25;
/// Pontos da Agulha: quantos cabem e quanto duram.
pub const MAX_STITCHES: u8 = 6;
const STITCH_S: f32 = 6.0;
/// Pulsos de sangue de cada rosa, e de quantos em quantos passos.
const PULSES_PER_ROSE: u32 = 4;
const PULSE_EVERY: u32 = 20;
/// O fogo do Fole corre em linha: distância, espera e atraso entre um círculo e outro.
const FIRE_GAP: f32 = 21.0;
const FIRE_WAIT: u32 = 16;
const FIRE_EVERY: u32 = 7;
pub(crate) const FIRES: u32 = 7;
/// Espera e tamanho dos outros círculos.
const BURST_WAIT: u32 = 50;
const BURST_RADIUS: f32 = 17.0;
/// Quanto tempo as raízes prendem.
const ROOT_S: f32 = 2.0;
/// Onde brotam as raízes de Galhada: uma embaixo do jogador e outras em volta, logo depois.
const ROOTS: u32 = 4;
const ROOTS_FAR: f32 = 44.0;
const ROOTS_LATE: u32 = 26;

/// O Sapo de Esporos estoura de novo depois de cair: espera, tamanho e parte do dano.
const LAST_WAIT: u32 = 54;
const LAST_RADIUS: f32 = 22.0;
const LAST_POWER: f32 = 0.6;

/// Doses de veneno da Presa: quantas cabem, quanto duram e de quantos em quantos passos doem.
pub const MAX_DOSES: u8 = 5;
/// O fogo da Forja: quanto dura e de quanto em quanto fere.
pub const BURN_S: f32 = 2.5;
const BURN_EVERY: u32 = 30;
const DOSE_S: f32 = 5.0;
const DOSE_EVERY: u32 = 30;
/// Distância entre os anéis do corpo de uma serpente, e o tamanho do trecho que brilha.
pub const COIL_GAP: f32 = 13.0;
const WEAK_SIZE: f32 = 13.0;

/// Onde um golpe pegou. Sem anel, foi na cabeça ou no corpo todo.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touch {
    pub at: Vec2,
    pub coil: Option<usize>,
}

/// O raio de um anel: grosso no meio e fino na ponta do rabo.
pub fn coil_size(n: usize, count: usize) -> f32 {
    let left = (count - n) as f32 / count as f32;
    let neck = 7.0 + (n as f32 * 0.6).min(2.5);
    neck.min(2.5 + left * 17.0)
}

/// O corpo enrolado em volta da cabeça, de quem ainda dorme.
fn coiled(head: Vec2, count: usize) -> Vec<Vec2> {
    let (mut turn, mut far) = (std::f32::consts::FRAC_PI_2, 13.0);
    let ring = |_| {
        let at = head + vec2(turn.cos(), turn.sin() * 0.8) * far;
        turn += COIL_GAP * 0.9 / far;
        far += 1.35;
        at
    };
    (0..count).map(ring).collect()
}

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
    /// O nível da área, quando ela substitui o nível natural.
    pub(crate) level: Option<u32>,
    pub(crate) rematch: Option<u32>,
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
    /// Dentro de uma poça ou da água rasa, onde nada a alcança.
    pub submerged: bool,
    /// Onde o salto cai ou a poça que bebe, e quantos passos ele passa no ar.
    pub mark: Vec2,
    air: u32,
    pub(crate) push: Push,
    /// As espadas que já o acertaram, para dividirem a experiência.
    pub(crate) hit_by: Vec<SwordId>,
    /// Só um golpe direto gasta o Primeiro Corte. Pulsos também entram em hit_by.
    pub(crate) was_struck: bool,
    pub(crate) fell_to_deed: bool,
    /// Se o ataque atual já foi recebido ou defendido.
    pub(crate) landed: bool,
    /// Passos que faltam para a postura voltar.
    posture_wait: u32,
    /// A postura quebrou neste passo, e a Ruína ainda não respondeu.
    pub(crate) broke: bool,
    /// Pontos que a Agulha deixou, e em quantos passos eles caem.
    pub stitches: u8,
    pub stitch_left: u32,
    pub(crate) bleed: Option<Bleed>,
    /// Passos preso pelas raízes da Roseira.
    pub rooted: u32,
    pub(crate) ice: u32,
    /// Se o que pinga é veneno, e não sangue.
    pub(crate) poisoned: bool,
    /// Chamado por outro inimigo. Não deixa nada ao cair.
    pub(crate) brood: bool,
    /// O covil de que é campeão.
    pub den: Option<u8>,
    /// O bando de que faz parte.
    pub horde: Option<Member>,
    /// Os anéis do corpo que segue a cabeça, do pescoço à ponta do rabo. Só Murasaki tem.
    pub coils: Vec<Vec2>,
    /// O anel que brilha no cerco, e os golpes que ele já levou.
    pub weak: Option<usize>,
    pub loosened: u8,
    /// Doses de veneno da Presa, o dano de cada uma por pulso e quanto falta para passarem.
    pub doses: u8,
    dose: i32,
    dose_left: u32,
    /// De que arma é o veneno.
    dosed_by: SwordId,
    /// A sobra da Duração nas doses, e se vieram de uma chance.
    dose_rest: u32,
    dose_chance: bool,
    /// Passos em chamas, o dano de cada pulso e a arma que o acendeu.
    pub burning: u32,
    burn: (i32, SwordId),
    burn_rest: u32,
    burn_chance: bool,
    pub(crate) marks: crate::modifier::Marks,
    /// Os ataques que já sortearam as chances de efeito nele.
    pub(crate) rolled: Vec<u64>,
    /// A investida e o que veio depois dela: se bateu ou parou. E o coice e o salto para trás.
    pub(crate) charging: beasts::Moves,
}

/// O lugar de um inimigo em um bando.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    /// O ponto do mapa de onde o bando vem.
    pub spot: u8,
    pub leader: bool,
}

/// Um círculo que um golpe marca no chão.
pub(crate) struct Mark {
    pub kind: Burst,
    pub pos: Vec2,
    pub radius: f32,
    pub wait: u32,
    pub power: f32,
}

/// A queimadura restante de um inimigo, para Coração em Chamas passar adiante.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BurnState {
    pub left: u32,
    pub damage: i32,
    pub sword: SwordId,
    pub rest: u32,
    pub chance: bool,
}

/// O sangramento das rosas.
#[derive(Clone, Debug)]
pub(crate) struct Bleed {
    pub left: u32,
    pub damage: i32,
    pub sword: SwordId,
    /// A sobra da Duração, que sai no último pulso.
    rest: u32,
}

impl Enemy {
    /// Vira o campeão de um covil.
    pub(crate) fn crown(&mut self, def: &EnemyDef, den: u8) {
        self.hp = def.hp;
        self.posture = def.posture;
        self.den = Some(den);
    }

    /// Chefes, guardas, guardiões, campeões e líderes: nada os arrasta nem prende.
    pub fn elite(&self) -> bool {
        self.kind.elite() || self.crowned()
    }

    /// Um dos fracos de um bando.
    pub fn small(&self) -> bool {
        self.horde.is_some_and(|member| !member.leader)
    }

    /// O maior de um bando.
    pub fn leads(&self) -> bool {
        self.horde.is_some_and(|member| member.leader)
    }

    /// Campeão de um covil ou líder de um bando.
    pub fn crowned(&self) -> bool {
        self.den.is_some() || self.leads()
    }

    /// Quanto o corpo e o desenho dele são maiores que os de um comum.
    pub fn scale(&self) -> f32 {
        // Galhada já é desenhado do tamanho dele.
        match (self.crowned() && self.kind != EnemyKind::Stag, self.small()) {
            (true, _) => CHAMPION_SIZE,
            (_, true) => SMALL_SIZE,
            _ => 1.0,
        }
    }

    pub(crate) fn new(id: EntityId, def: &EnemyDef, pos: Vec2, level: Option<u32>) -> Self {
        Enemy {
            id,
            kind: def.kind,
            level,
            rematch: None,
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
            submerged: false,
            mark: pos,
            air: 0,
            push: Push::default(),
            hit_by: Vec::new(),
            was_struck: false,
            fell_to_deed: false,
            landed: false,
            posture_wait: 0,
            broke: false,
            stitches: 0,
            stitch_left: 0,
            bleed: None,
            rooted: 0,
            ice: 0,
            poisoned: false,
            brood: false,
            den: None,
            horde: None,
            coils: coiled(pos, def.coils),
            weak: None,
            loosened: 0,
            doses: 0,
            dose: 0,
            dose_left: 0,
            dosed_by: SwordId::Presa,
            burning: 0,
            burn: (0, SwordId::Juramento),
            burn_rest: 0,
            burn_chance: false,
            dose_rest: 0,
            dose_chance: false,
            marks: Default::default(),
            rolled: Vec::new(),
            charging: Default::default(),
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

    /// Quem está no ar ou dentro de uma poça não é atingido.
    pub fn airborne(&self) -> bool {
        self.submerged || self.height().is_some()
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
        // A Sanguessuga só bebe quando há poça, em `drink`.
        def.trick.filter(|_| {
            self.attacks % TRICK_EVERY == TRICK_EVERY - 1 && self.kind != EnemyKind::Leech
        })
    }

    /// Se está ferida e livre para beber.
    pub(crate) fn thirsty(&self, def: &EnemyDef) -> bool {
        self.kind == EnemyKind::Leech
            && self.state == EnemyState::Chase
            && self.hp <= def.hp * THIRSTY
    }

    /// Começa a beber a poça em `pool`.
    pub(crate) fn drink(&mut self, def: &EnemyDef, pool: Vec2) {
        self.attack(def, def.trick);
        self.mark = pool;
    }

    /// Recupera vida e devolve quanto.
    pub(crate) fn heal(&mut self, def: &EnemyDef, amount: f32) -> i32 {
        let before = self.hp;
        self.hp = (self.hp + amount).min(def.hp);
        (self.hp - before).round() as i32
    }

    /// O que sai voando no começo deste golpe.
    pub(crate) fn volley(&self, def: &EnemyDef) -> Vec<Shot> {
        match (self.kind, self.special) {
            (EnemyKind::Duelist, true) => vec![Shot::new(self.id, self.pos, self.dir, def.damage)],
            (EnemyKind::BoneArcher, _) => {
                vec![Shot::arrow(self.id, self.pos, self.dir, def.damage)]
            }
            (EnemyKind::Acolyte, _) | (EnemyKind::HighAcolyte, false) => {
                let wide = self.special || self.kind == EnemyKind::HighAcolyte;
                let fan: &[f32] = if wide { &[-FAN, 0.0, FAN] } else { &[0.0] };
                let lance = |turn: &f32| Shot::lance(self.id, self.pos, self.dir.turned(*turn), def.damage);
                fan.iter().map(lance).collect()
            }
            _ => Vec::new(),
        }
    }

    /// Os círculos que este golpe marca no chão quando sai.
    pub(crate) fn marks(&self, target: Option<Vec2>) -> Vec<Mark> {
        let at = target.unwrap_or(self.pos);
        let side = vec2(-self.dir.y, self.dir.x);
        let mark = |kind, pos, wait| Mark {
            kind,
            pos,
            radius: BURST_RADIUS,
            wait,
            power: 0.9,
        };
        let ring = |kind, count: u32, far: f32| {
            (0..count).map(move |n| {
                let turn = n as f32 / count as f32 * std::f32::consts::TAU;
                mark(kind, at + vec2(turn.cos(), turn.sin()) * far, BURST_WAIT)
            })
        };
        match (self.kind, self.special) {
            (EnemyKind::Bellows, true) => fire_line(self.pos, self.dir).collect(),
            (EnemyKind::HighAcolyte, true) => ring(Burst::Blood, 4, 38.0)
                .chain([mark(Burst::Blood, at, BURST_WAIT)])
                .collect(),
            (EnemyKind::Apothecary, false) => vec![mark(Burst::Venom, at, BURST_WAIT)],
            (EnemyKind::Apothecary, true) => [0.0, -40.0, 40.0]
                .map(|far| mark(Burst::Venom, at + side * far, BURST_WAIT))
                .into(),
            // Uma raiz embaixo dele e, logo depois, o cerco.
            (EnemyKind::Stag, true) => ring(Burst::Root, ROOTS, ROOTS_FAR)
                .map(|root| Mark { wait: BURST_WAIT + ROOTS_LATE, ..root })
                .chain([mark(Burst::Root, at, BURST_WAIT)])
                .collect(),
            // Um cerco de espinhos, que se fecha no meio logo depois.
            (EnemyKind::Gardener, true) => ring(Burst::Blood, 6, 42.0)
                .chain([mark(Burst::Blood, at, BURST_WAIT + 26)])
                .collect(),
            _ => Vec::new(),
        }
    }

    /// O que deixa armado no chão ao cair.
    pub(crate) fn last_mark(&self) -> Option<Mark> {
        (self.kind == EnemyKind::Toad && !self.small()).then_some(Mark {
            kind: Burst::Venom,
            pos: self.pos,
            radius: LAST_RADIUS,
            wait: LAST_WAIT,
            power: LAST_POWER,
        })
    }

    /// A Víbora parada na água rasa fica escondida, e dá o bote em quem chega perto. Devolve se
    /// ela continua à espera.
    fn lurk(&mut self, def: &EnemyDef, distance: f32, map: &Map, may_attack: bool) -> bool {
        if self.kind != EnemyKind::Viper {
            return false;
        }
        self.submerged = self.state == EnemyState::Idle && map.shallow_at(self.pos);
        if self.submerged && distance <= def.range && may_attack {
            self.submerged = false;
            self.attack(def, None);
        }
        self.submerged
    }

    /// O especial em andamento.
    fn trick(&self, def: &EnemyDef) -> Option<TrickDef> {
        def.trick.filter(|_| self.special)
    }

    /// Começa o corte e devolve quantos passos ele dura.
    fn open(&mut self, def: &EnemyDef, target: Option<Vec2>) -> u32 {
        if let Some(kick) = self.kick(def) {
            return ticks(kick.strike_s);
        }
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
        if let Some(kick) = self.kick(def) {
            return self.kicks(kick, target, margin, map);
        }
        if self.charges() {
            self.charge(def, map);
            return target.is_some_and(|t| (t - self.pos).length() - margin < def.size + PLAYER_RADIUS);
        }
        let trick = self.trick(def);
        match (trick, self.kind) {
            (Some(_), EnemyKind::Slime) => self.fly(def, map, left),
            (
                Some(_),
                EnemyKind::Skeleton
                | EnemyKind::Duelist
                | EnemyKind::Leech
                | EnemyKind::Warden
                | EnemyKind::Bellows
                | EnemyKind::Matron
                | EnemyKind::Gardener
                | EnemyKind::Toad
                | EnemyKind::Stag,
            ) => {}
            (_, kind) if kind.casts() => {}
            (Some(trick), kind) if kind.thrusts() => {
                self.advance(def, map, trick.reach / ticks(trick.strike_s) as f32);
            }
            _ => self.advance(def, map, def.lunge / ticks(def.lunge_s) as f32),
        }
        let gap = target.map_or(f32::INFINITY, |t| (t - self.pos).length()) - margin;
        match (trick, self.kind) {
            (Some(trick), EnemyKind::Slime) => left <= LANDING && gap < trick.reach,
            (Some(trick), EnemyKind::Skeleton | EnemyKind::Warden | EnemyKind::Toad) => {
                gap < trick.reach
            }
            // O que eles lançam voa sozinho, e beber não fere.
            (
                Some(_),
                EnemyKind::Duelist
                | EnemyKind::Leech
                | EnemyKind::Bellows
                | EnemyKind::Matron
                | EnemyKind::Gardener
                | EnemyKind::Stag,
            ) => false,
            (_, kind) if kind.casts() => false,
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

    /// Sangra por mais `roses` rosas, com o dano do pulso em cada uma.
    pub(crate) fn cut_open(&mut self, roses: u8, pulse: Pulse) {
        self.poisoned = false;
        let drip = |roses: u8| u32::from(roses) * PULSES_PER_ROSE * PULSE_EVERY;
        let (held, held_rest) = self.bleed.as_ref().map_or((0, 0), |b| {
            (b.left.saturating_sub(b.rest), b.rest)
        });
        let (more, more_rest) = lasting(drip(roses), pulse.linger, PULSE_EVERY);
        let rest = held_rest + more_rest;
        let whole = held + more + rest / PULSE_EVERY * PULSE_EVERY;
        let mut bleed = (whole, rest % PULSE_EVERY);
        let most = lasting(drip(MAX_ROSES), pulse.linger, PULSE_EVERY);
        if bleed.0 + bleed.1 > most.0 + most.1 {
            bleed = most;
        }
        self.bleed = Some(Bleed {
            left: bleed.0 + bleed.1,
            damage: pulse.damage,
            sword: pulse.sword,
            rest: bleed.1,
        });
    }

    /// Pinga veneno por um tempo curto.
    pub(crate) fn poison(&mut self, pulse: Pulse) {
        self.cut_open(1, pulse);
        self.poisoned = true;
    }

    /// Prende quem atacou a Roseira. Um chefe é forte demais e só descansa.
    pub(crate) fn root(&mut self, def: &EnemyDef) {
        self.stagger(def);
        if !self.elite() && !self.stunned() {
            self.rooted = ticks(ROOT_S);
            self.state = EnemyState::Recover { left: self.rooted };
        }
    }

    pub(crate) fn has_effects(&self) -> bool {
        self.rooted > 0 || self.stitch_left > 0 || self.stitches > 0 || self.bleed.is_some()
            || self.dose_left > 0 || self.doses > 0 || self.burning > 0 || self.marks.wounded()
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
        let (left, rest) = (bleed.left, bleed.rest);
        let full = left >= rest && (left - rest).is_multiple_of(PULSE_EVERY);
        let pulse = if full {
            Some(bleed.damage)
        } else {
            (left == 0).then(|| rest_pulse(bleed.damage, rest, PULSE_EVERY))
        };
        let sword = bleed.sword;
        if left == 0 {
            self.bleed = None;
        }
        pulse.map(|damage| (damage, sword))
    }

    /// Junta doses de veneno até `limit`, com o dano do pulso em cada uma.
    pub(crate) fn dose(&mut self, count: u8, pulse: Pulse, limit: u8) {
        let damage = pulse.damage.max(1);
        if self.doses > 0 && pulse.yields_to(self.dose, self.dose_chance) {
            return;
        }
        // Como no fogo, o pulso não recomeça a cada golpe.
        let ahead = self.dose_left.checked_sub(self.dose_rest).filter(|_| self.doses > 0);
        let phase = ahead.map_or(0, |left| left % DOSE_EVERY);
        let same = self.doses > 0 && damage == self.dose;
        self.dose_chance = pulse.chance || same && self.dose_chance;
        self.doses = (self.doses + count).min(limit);
        self.dose = damage;
        self.dosed_by = pulse.sword;
        let (whole, rest) = lasting(ticks(DOSE_S), pulse.linger, DOSE_EVERY);
        (self.dose_left, self.dose_rest) = (whole + rest + phase, rest);
    }

    /// Tira todas as doses de uma vez e diz quantas eram.
    pub(crate) fn drain_doses(&mut self) -> u8 {
        std::mem::take(&mut self.doses)
    }

    pub(crate) fn dose_damage(&self) -> i32 {
        if self.doses > 0 { self.dose } else { 0 }
    }

    /// Retrato das doses de veneno para passar adiante (Contágio).
    pub(crate) fn dose_pack(&self) -> Option<(u8, i32, u32, u32, SwordId, bool)> {
        (self.doses > 0 && self.dose_left > 0).then_some((
            self.doses,
            self.dose,
            self.dose_left,
            self.dose_rest,
            self.dosed_by,
            self.dose_chance,
        ))
    }

    /// Recebe doses de outro inimigo sem enfraquecer um veneno mais forte já presente.
    pub(crate) fn receive_doses(
        &mut self,
        (count, damage, left, rest, sword, chance): (u8, i32, u32, u32, SwordId, bool),
        limit: u8,
    ) {
        self.doses = (self.doses + count).min(limit);
        if self.dose_left == 0 || damage >= self.dose {
            self.dose = damage;
            self.dosed_by = sword;
            self.dose_chance = chance;
        }
        if left > self.dose_left {
            self.dose_left = left;
            self.dose_rest = rest;
        }
    }

    /// Pega fogo, ou recomeça a queimar.
    pub(crate) fn ignite(&mut self, pulse: Pulse) {
        let damage = pulse.damage.max(1);
        if self.burning > 0 && pulse.yields_to(self.burn.0, self.burn_chance) {
            return;
        }
        let same = self.burning > 0 && damage == self.burn.0;
        self.burn_chance = pulse.chance || same && self.burn_chance;
        // O pulso não recomeça a cada golpe, senão quem bate rápido nunca o veria.
        let ahead = self.burning.checked_sub(self.burn_rest);
        let phase = ahead.map_or(0, |left| left % BURN_EVERY);
        let (whole, rest) = lasting(ticks(BURN_S), pulse.linger, BURN_EVERY);
        (self.burning, self.burn_rest) = (whole + rest + phase, rest);
        self.burn = (damage, pulse.sword);
    }

    /// A queimadura ainda ativa, se houver.
    pub(crate) fn burn_state(&self) -> Option<BurnState> {
        (self.burning > 0 && self.burn.0 > 0).then_some(BurnState {
            left: self.burning,
            damage: self.burn.0,
            sword: self.burn.1,
            rest: self.burn_rest,
            chance: self.burn_chance,
        })
    }

    /// Recebe uma queimadura espalhada com o tempo e a força restantes, sem enfraquecer um fogo mais forte.
    pub(crate) fn catch_burn(&mut self, burn: BurnState) {
        if burn.left == 0 || burn.damage <= 0 {
            return;
        }
        if self.burning > 0
            && (self.burn.0 > burn.damage
                || (self.burn.0 == burn.damage && self.burning >= burn.left))
        {
            return;
        }
        self.burning = burn.left;
        self.burn = (burn.damage, burn.sword);
        self.burn_rest = burn.rest.min(burn.left);
        self.burn_chance = burn.chance;
    }

    /// Se um modificador de efeito ainda age neste inimigo.
    pub fn suffers(&self, effect: ModId) -> bool {
        self.marks.suffers(effect)
    }

    /// O tempo do fogo. Devolve o pulso deste passo.
    pub(crate) fn smoulder(&mut self) -> Option<(i32, SwordId)> {
        if self.burning == 0 {
            return None;
        }
        self.burning -= 1;
        let (left, rest) = (self.burning, self.burn_rest);
        if left >= rest && (left - rest).is_multiple_of(BURN_EVERY) {
            return Some(self.burn);
        }
        let (damage, sword) = self.burn;
        (left == 0).then(|| (rest_pulse(damage, rest, BURN_EVERY), sword))
    }

    /// O tempo do veneno. Devolve o pulso deste passo.
    pub(crate) fn simmer(&mut self) -> Option<(i32, SwordId)> {
        let ran_out = self.dose_left == 1;
        self.dose_left = self.dose_left.saturating_sub(1);
        let (left, rest) = (self.dose_left, self.dose_rest);
        let all = self.dose * i32::from(self.doses);
        let pulse = if self.doses == 0 {
            None
        } else if left > rest && (left - rest).is_multiple_of(DOSE_EVERY) {
            Some(all)
        } else {
            (ran_out && rest > 0).then(|| rest_pulse(all, rest, DOSE_EVERY))
        };
        if left == 0 {
            self.doses = 0;
        }
        pulse.map(|damage| (damage, self.dosed_by))
    }

    /// Onde um golpe o alcança: no trecho que brilha, na cabeça ou no anel mais próximo de `from`.
    pub(crate) fn touched(
        &self,
        size: f32,
        from: Vec2,
        reaches: impl Fn(Vec2, f32) -> bool,
    ) -> Option<Touch> {
        let ring = |n: usize| Touch {
            at: self.coils[n],
            coil: Some(n),
        };
        if let Some(n) = self.weak.filter(|n| reaches(self.coils[*n], WEAK_SIZE)) {
            return Some(ring(n));
        }
        if reaches(self.pos, size) {
            return Some(Touch {
                at: self.pos,
                coil: None,
            });
        }
        let count = self.coils.len();
        let hit = (0..count).filter(|n| reaches(self.coils[*n], coil_size(*n, count)));
        let far = |n: &usize| (self.coils[*n] - from).length();
        hit.min_by(|a, b| far(a).total_cmp(&far(b))).map(ring)
    }

    pub fn ice_left(&self) -> u32 {
        self.ice
    }

    pub fn frozen(&self) -> bool {
        self.ice > 0
    }

    pub(crate) fn freeze(&mut self) {
        if !self.elite() && !self.frozen() {
            self.ice = ticks(1.5);
            self.push = Push::default();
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
            PostureHit::Break if self.elite() => def.posture * 0.4,
            PostureHit::Break => self.posture,
        };
        self.posture_wait = ticks(POSTURE_WAIT_S);
        if self.posture > 0.0 {
            return false;
        }
        self.posture = 0.0;
        self.broke = true;
        self.charging.crashed = false;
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
        if self.rooted == 0 && (pushed != Vec2::ZERO || self.horde.is_none()) {
            self.shift(def, map, pushed);
        }
        self.recover_posture(def);
    }

    pub(crate) fn shift(&mut self, def: &EnemyDef, map: &Map, delta: Vec2) {
        if self.frozen() {
            return;
        }
        let half = vec2(def.size - 1.0, def.size - 2.0);
        self.pos = match self.kind {
            EnemyKind::Lantern => map.drift(self.pos, half, delta),
            _ => map.slide(self.pos, half, delta),
        };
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
        called: bool,
    ) -> bool {
        self.settle(def, map);
        let to_target = target.map(|t| t - self.pos);
        let distance = to_target.map_or(f32::INFINITY, Vec2::length);
        if self.state == EnemyState::Idle && !called && distance > def.sight
            && self.kind != EnemyKind::Viper
        {
            self.guarding = false;
            return false;
        }
        let aim = to_target.map(Vec2::normalized).filter(|d| *d != Vec2::ZERO);
        if self.lurk(def, distance, map, may_attack) {
            return false;
        }

        if self.state == EnemyState::Idle
            && (called || distance <= def.sight && target.is_some_and(|t| map.clear(self.pos, t)))
        {
            self.state = EnemyState::Chase;
        }
        self.mind_back(def, target);
        let mut touching = false;
        match self.state {
            EnemyState::Idle => {}
            EnemyState::Chase => {
                self.dir = aim.unwrap_or(self.dir);
                let from_home = (self.pos - self.home).length();
                if (!called && distance > def.sight * LOSES_SIGHT) || from_home > def.sight * LEASH {
                    self.state = EnemyState::Return {
                        left: ticks(RETURN_S),
                    };
                } else {
                    self.chase(def, target, map, may_attack);
                }
            }
            EnemyState::Return { left } => {
                let home = self.home - self.pos;
                if called && home.length() <= def.sight * TURN_BACK {
                    self.state = EnemyState::Chase;
                } else if left == 0 || home.length() < 2.0 {
                    self.pos = self.home;
                    self.hp = def.hp;
                    self.posture = def.posture;
                    self.hit_by.clear();
                    self.was_struck = false;
                    self.stitches = 0;
                    self.bleed = None;
                    self.marks = Default::default();
                    self.state = EnemyState::Idle;
                } else {
                    self.dir = home.normalized();
                    self.advance(def, map, def.speed * 1.4 / TICK_RATE);
                    self.state = EnemyState::Return { left: left - 1 };
                }
            }
            EnemyState::Windup { left } => {
                // Mira até o fim do aviso; depois o ataque sai em linha reta. A investida e o coice
                // travam logo, e o arqueiro, pouco antes do tiro.
                if !self.aim_locked(def, left) {
                    self.dir = aim.unwrap_or(self.dir);
                }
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
                self.state = if let Some(end) = self.end_of_run(def) {
                    end
                } else if left > 1 {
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
                    self.wait = if def.circles || def.keeps > 0.0 {
                        30 + self.id * 37 % 50
                    } else if def.blaze.is_some() {
                        // Entre um fogo e outro, a Lanterna chega mais perto.
                        beasts::HOVER_WAIT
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
        let braced = def.shielded && matches!(self.state, EnemyState::Windup { .. });
        self.guarding = def.blocks_light && (self.state == EnemyState::Chase || braced);
        touching
    }

    /// Aproxima-se, rodeia ou começa um ataque.
    fn chase(&mut self, def: &EnemyDef, target: Option<Vec2>, map: &Map, may_attack: bool) {
        let distance = target.map_or(f32::INFINITY, |t| (t - self.pos).length());
        self.wait = self.wait.saturating_sub(1);
        if self.hops(def, target, map) {
            return;
        }
        let ready = may_attack && self.wait == 0 && target.is_some_and(|t| map.clear(self.pos, t));
        let trick = self.next_trick(def);
        if ready && distance <= trick.map_or(def.range, |t| t.range) {
            self.attack(def, trick);
            return;
        }
        let speed = def.speed / TICK_RATE;
        let ring = match def.circles {
            true => CIRCLE,
            false if def.blaze.is_some() => beasts::HOVER,
            false if def.keeps > 0.0 => def.keeps,
            false => def.range,
        };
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
        self.charging.start();
        self.strikes_left = match (trick, self.kind) {
            (None, _) => def.strikes,
            (Some(_), EnemyKind::Wolf | EnemyKind::Captain) => 2,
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

    pub(crate) fn recover_posture(&mut self, def: &EnemyDef) {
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

/// Uma linha de fogo que corre pelo chão a partir de `from`.
pub(crate) fn fire_line(from: Vec2, dir: Vec2) -> impl Iterator<Item = Mark> {
    (1..=FIRES).map(move |n| Mark {
        kind: Burst::Fire,
        pos: from + dir * (n as f32 * FIRE_GAP),
        radius: 13.0,
        wait: FIRE_WAIT + n * FIRE_EVERY,
        power: 0.8,
    })
}
