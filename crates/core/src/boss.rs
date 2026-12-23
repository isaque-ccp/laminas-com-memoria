use std::f32::consts::TAU;

use crate::akane;
use crate::blood::{Blood, Burst, roomy};
use crate::data::{EnemyDef, EnemyKind, GameData};
use crate::enemy::{Enemy, EnemyState, fire_line};
use crate::map::Map;
use crate::math::{Rng, TICK_RATE, Vec2, ticks, vec2};
use crate::player::PLAYER_RADIUS;
use crate::trick::{LANDING, Shot};
use crate::world::Event;

/// Os golpes dos chefes: os do Mestre Bragar, os de Akane, das lanças em diante, e os de Murasaki, do
/// bote em diante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossMove {
    TripleSlash,
    Guard,
    Charge,
    Tremor,
    /// Salta sobre o jogador e cai com um tremor.
    Leap,
    /// Bate no chão e o fogo corre para fora em três anéis, cada um com uma falha.
    Embers,
    /// Três lanças de sangue, uma depois da outra.
    Lances,
    /// Marca círculos de onde sobem espinhos, que deixam poças.
    Thorns,
    /// Some em uma poça e sai de outra, cortando em volta.
    Dive,
    /// Recupera vida com as poças.
    Drink,
    /// Três cortes de perto com a lâmina de sangue.
    Blade,
    /// Três levas de espinhos, cada uma embaixo de onde o jogador está.
    Rain,
    /// Lua de sangue: três rodas de lanças para todos os lados.
    Moon,
    /// O bote, em linha reta. Depois dele a cabeça fica presa um instante.
    Bite,
    /// Globos de veneno que viram poças.
    Spit,
    /// Um sopro de veneno que varre a frente dela, de um lado para o outro.
    Breath,
    /// A ponta do corpo varre meia volta.
    Tail,
    /// Corre em volta do jogador, fecha o anel e aperta.
    Coil,
    /// Entra no chão e sai embaixo do jogador.
    Burrow,
    /// Larga a pele antiga na sala.
    Shed,
    Rest,
}

/// Uma sequência de golpes. Todas terminam em uma pausa.
pub(crate) type Plan = &'static [BossMove];

const PHASE_ONE: [Plan; 4] = [
    &[BossMove::TripleSlash],
    &[BossMove::Guard, BossMove::TripleSlash],
    &[BossMove::Charge],
    &[BossMove::Embers],
];
const PHASE_TWO: [Plan; 7] = [
    &[BossMove::Charge, BossMove::Charge],
    &[BossMove::Embers, BossMove::Charge],
    &[BossMove::TripleSlash, BossMove::Tremor],
    &[BossMove::Guard, BossMove::Tremor],
    &[BossMove::Charge, BossMove::Tremor],
    &[BossMove::Leap, BossMove::TripleSlash],
    &[BossMove::Embers, BossMove::Leap],
];
/// Se não alcançar o jogador nesse tempo, golpeia assim mesmo.
const APPROACH_S: f32 = 2.5;
const TREMOR_S: f32 = 0.13;
/// As brasas: tamanho de cada marca, a falha em cada anel, a espera do primeiro e dos seguintes, e a
/// parte do dano de Bragar.
const EMBER_SIZE: f32 = 14.0;
const EMBER_GAP: f32 = 25.0;
const EMBER_WAIT: u32 = 46;
const EMBER_EVERY: u32 = 20;
const EMBER_POWER: f32 = 0.8;
const OPENING_S: f32 = 1.0;

/// O que o chefe da luta está fazendo. O corpo dele é um inimigo comum da partida.
#[derive(Clone, Debug)]
pub struct Boss {
    pub kind: EnemyKind,
    pub phase: u8,
    pub move_: BossMove,
    /// Passos desde o começo do golpe atual.
    pub t: u32,
    /// O que falta da sequência e o último sorteio, para não repetir.
    pub(crate) plan: Plan,
    pub(crate) last: usize,
    /// Quantas partes do golpe atual já passaram: cortes, lanças ou o mergulho.
    pub part: usize,
    /// Quantas vezes Akane já bebeu nesta luta.
    pub drinks: u32,
    /// Murasaki: para onde a rabada aponta, o ângulo em que ela corre no cerco e a distância com que
    /// ele começou.
    pub aim: Vec2,
    pub(crate) angle: f32,
    pub(crate) far: f32,
    /// A pele que ela largou, um anel em cada ponto, e se ainda falta largá-la.
    pub skin: Vec<Vec2>,
    pub(crate) sheds: bool,
}

/// O que um chefe pode mexer além do próprio corpo.
pub(crate) struct Stage<'a> {
    pub map: &'a Map,
    pub blood: &'a mut Blood,
    pub shots: &'a mut Vec<Shot>,
    pub rng: &'a mut Rng,
    pub events: &'a mut Vec<Event>,
}

/// O que um passo do chefe causou.
#[derive(Default)]
pub(crate) struct BossStep {
    /// Um golpe ainda não recebido está alcançando o jogador.
    pub touching: bool,
    pub quake: bool,
    pub new_phase: bool,
    /// O cerco apertou.
    pub crushed: bool,
}

/// O golpe que o Fole ensina sozinho: o tremor da segunda fase de Bragar solta quatro linhas de
/// fogo, em cruz, com uma delas no rumo do jogador.
fn spread_fire(body: &Enemy, damage: f32, aim: Vec2, stage: &mut Stage) {
    let side = vec2(-aim.y, aim.x);
    for dir in [aim, side, aim * -1.0, side * -1.0] {
        for mark in fire_line(body.pos, dir) {
            // As linhas nascem fora do tremor, que já fere quem está perto.
            if roomy(stage.map, mark.pos) {
                let spot = (mark.pos, mark.radius);
                let harm = damage * mark.power * 0.7;
                stage.blood.mark(mark.kind, spot, mark.wait, harm);
            }
        }
    }
}

/// Os três anéis de brasas: a distância de cada um, quantas marcas e quando sobem. A falha de cada
/// anel fica perto do rumo do jogador, mas nunca no mesmo lugar.
fn ring_fire(body: &Enemy, damage: f32, aim: Vec2, stage: &mut Stage) {
    for (n, (far, count)) in [(40.0, 8), (76.0, 15), (112.0, 22)].into_iter().enumerate() {
        let gap = aim.turned((stage.rng.below(120) as f32 - 60.0).to_radians());
        for part in 0..count {
            let out = aim.turned(part as f32 / count as f32 * TAU);
            let pos = body.pos + out * far;
            if (pos - (body.pos + gap * far)).length() < EMBER_GAP || !roomy(stage.map, pos) {
                continue;
            }
            let wait = EMBER_WAIT + n as u32 * EMBER_EVERY;
            stage
                .blood
                .mark(Burst::Fire, (pos, EMBER_SIZE), wait, damage * EMBER_POWER);
        }
    }
}

/// Três cortes de perto: aviso de cada um, duração, avanço e alcance além do corpo.
struct Cuts {
    windups: [f32; 3],
    seconds: f32,
    lunge: f32,
    reach: f32,
}

impl Boss {
    /// Começa a luta com uma pequena pausa.
    pub(crate) fn new(body: &mut Enemy) -> Self {
        body.state = EnemyState::Recover {
            left: ticks(OPENING_S),
        };
        Boss {
            kind: body.kind,
            phase: 1,
            move_: BossMove::Rest,
            t: 0,
            plan: &[],
            last: usize::MAX,
            part: 0,
            drinks: 0,
            aim: Vec2::ZERO,
            angle: 0.0,
            far: 0.0,
            skin: Vec::new(),
            sheds: false,
        }
    }

    pub(crate) fn step(
        &mut self,
        body: &mut Enemy,
        data: &GameData,
        (target, margin): (Option<Vec2>, f32),
        mut stage: Stage,
    ) -> BossStep {
        if self.kind == EnemyKind::Murasaki {
            return self.slither(body, data, (target, margin), stage);
        }
        let def = data.enemy(self.kind);
        let mut out = BossStep::default();
        self.t += 1;
        body.settle(def, stage.map);
        let half = match self.kind {
            EnemyKind::Akane => data.akane.phase_two_at,
            _ => data.boss.phase_two_at,
        };
        if self.phase == 1 && body.hp <= def.hp * half {
            self.phase = 2;
            self.last = usize::MAX;
            out.new_phase = true;
        } else if self.phase == 2
            && self.kind == EnemyKind::Akane
            && body.hp <= def.hp * data.akane.phase_three_at
        {
            self.phase = 3;
            self.last = usize::MAX;
            out.new_phase = true;
        }
        let to_target = target.map_or(Vec2::ZERO, |t| t - body.pos);
        let aim = if to_target == Vec2::ZERO {
            body.dir
        } else {
            to_target.normalized()
        };

        match body.state {
            EnemyState::Stunned { left: 0 } => {
                body.posture = def.posture;
                self.begin(BossMove::Rest, body, data);
            }
            EnemyState::Stunned { left } => {
                self.plan = &[];
                body.state = EnemyState::Stunned { left: left - 1 };
            }
            // Um aparo interrompeu a sequência.
            EnemyState::Recover { .. } if self.move_ != BossMove::Rest => {
                self.interrupt(body, data);
            }
            EnemyState::Recover { left: 0 | 1 } => {
                let plans = self.plans();
                let mut pick = stage.rng.below(plans.len());
                if pick == self.last {
                    pick = (pick + 1) % plans.len();
                }
                self.last = pick;
                self.plan = plans[pick];
                self.next(body, data, stage.blood);
            }
            EnemyState::Recover { left } => body.state = EnemyState::Recover { left: left - 1 },
            EnemyState::Windup { left } => {
                body.dir = aim;
                if self.lost_the_blood(body, data, stage.blood) {
                    self.interrupt(body, data);
                } else if left > 1 {
                    body.state = EnemyState::Windup { left: left - 1 };
                } else {
                    body.landed = false;
                    out.quake = self.move_ == BossMove::Tremor;
                    if out.quake && self.phase > 1 {
                        spread_fire(body, def.damage, aim, &mut stage);
                    }
                    if self.move_ == BossMove::Embers {
                        ring_fire(body, def.damage, aim, &mut stage);
                        let (pos, radius) = (body.pos, EMBER_GAP);
                        stage.events.push(Event::Landed { pos, radius });
                    }
                    if !self.dive_in(body, data, target, &mut stage) {
                        body.state = EnemyState::Strike {
                            left: if self.move_ == BossMove::Leap {
                                body.take_off(target, data.boss.leap_s)
                            } else {
                                self.strike_steps(data)
                            },
                        };
                        self.cast(body, data, target, &mut stage);
                    }
                }
            }
            EnemyState::Strike { left } => {
                let steps = self.strike_steps(data) as f32;
                match (self.move_, self.cuts(data)) {
                    (BossMove::Leap, _) => body.fly(def, stage.map, left),
                    (BossMove::Charge, _) => {
                        body.advance(def, stage.map, data.boss.charge_lunge / steps);
                    }
                    (_, Some(cuts)) => body.advance(def, stage.map, cuts.lunge / steps),
                    _ => {}
                }
                let gap = target.map_or(f32::INFINITY, |t| (t - body.pos).length()) - margin;
                out.touching =
                    !body.landed && self.reaches(def, data, left, gap, aim.dot(body.dir) > 0.3);
                if left > 1 {
                    body.state = EnemyState::Strike { left: left - 1 };
                } else if self.windup(data).is_some() && self.part < 2 {
                    self.part += 1;
                    body.state = self.windup(data).unwrap_or(body.state);
                } else {
                    self.next(body, data, stage.blood);
                }
            }
            EnemyState::Idle | EnemyState::Chase | EnemyState::Return { .. } => {
                body.dir = aim;
                self.approach(body, def, data, to_target, &mut stage);
            }
        }
        // A armadura de Bragar e o véu de sangue de Akane seguram golpes leves, menos nas pausas,
        // nos golpes e enquanto ela bebe.
        body.guarding = self.move_ != BossMove::Drink
            && matches!(body.state, EnemyState::Chase | EnemyState::Windup { .. });
        out
    }

    fn plans(&self) -> &'static [Plan] {
        match (self.kind, self.phase) {
            (EnemyKind::Akane, 1) => &akane::PHASE_ONE,
            (EnemyKind::Akane, 2) => &akane::PHASE_TWO,
            (EnemyKind::Akane, _) => &akane::PHASE_THREE,
            (_, 1) => &PHASE_ONE,
            _ => &PHASE_TWO,
        }
    }

    /// Antes do aviso: chega perto, defende-se ou toma distância.
    fn approach(
        &mut self,
        body: &mut Enemy,
        def: &EnemyDef,
        data: &GameData,
        to_target: Vec2,
        stage: &mut Stage,
    ) {
        let walk = def.speed / TICK_RATE;
        match self.move_ {
            BossMove::Guard => {
                if self.t >= ticks(data.boss.guard_s) {
                    self.next(body, data, stage.blood);
                }
            }
            BossMove::Lances
            | BossMove::Thorns
            | BossMove::Rain
            | BossMove::Moon
            | BossMove::Dive => {
                self.prepare(body, def, data, to_target, stage);
            }
            _ if to_target.length() <= def.range || self.t >= ticks(APPROACH_S) => {
                if let Some(windup) = self.windup(data) {
                    body.state = windup;
                } else {
                    self.next(body, data, stage.blood);
                }
            }
            _ => body.advance(def, stage.map, walk),
        }
    }

    /// Se o golpe em andamento alcança quem está a `gap` pixels.
    fn reaches(&self, def: &EnemyDef, data: &GameData, left: u32, gap: f32, ahead: bool) -> bool {
        let close = def.size + PLAYER_RADIUS;
        if let Some(cuts) = self.cuts(data) {
            return gap < close || (gap < close + cuts.reach && ahead);
        }
        match self.move_ {
            BossMove::Tremor => gap < data.boss.tremor_radius,
            BossMove::Leap => left <= LANDING && gap < data.boss.leap_radius,
            BossMove::Dive => gap < data.akane.dive_radius,
            BossMove::Lances
            | BossMove::Thorns
            | BossMove::Rain
            | BossMove::Moon
            | BossMove::Embers
            | BossMove::Drink => false,
            _ => gap < close + 2.0,
        }
    }

    /// Passa ao próximo golpe da sequência, ou descansa.
    pub(crate) fn next(&mut self, body: &mut Enemy, data: &GameData, blood: &Blood) {
        let next = match self.plan.split_first() {
            Some((next, rest)) => {
                self.plan = rest;
                self.possible(*next, body, data, blood)
            }
            None => BossMove::Rest,
        };
        self.begin(next, body, data);
    }

    /// Larga a sequência e descansa.
    pub(crate) fn interrupt(&mut self, body: &mut Enemy, data: &GameData) {
        self.plan = &[];
        self.begin(BossMove::Rest, body, data);
    }

    /// Começa um golpe agora.
    pub fn begin(&mut self, next: BossMove, body: &mut Enemy, data: &GameData) {
        self.move_ = next;
        self.t = 0;
        self.part = 0;
        body.submerged = false;
        body.weak = None;
        body.loosened = 0;
        body.special = next == BossMove::Leap;
        let windup = |seconds: f32| EnemyState::Windup {
            left: ticks(seconds),
        };
        body.state = match next {
            BossMove::TripleSlash
            | BossMove::Guard
            | BossMove::Blade
            | BossMove::Lances
            | BossMove::Thorns
            | BossMove::Rain
            | BossMove::Moon
            | BossMove::Dive
            | BossMove::Bite
            | BossMove::Spit
            | BossMove::Breath
            | BossMove::Tail
            | BossMove::Coil
            | BossMove::Burrow
            | BossMove::Shed => EnemyState::Chase,
            BossMove::Charge => windup(data.boss.charge_windup_s),
            BossMove::Tremor => windup(data.boss.tremor_windup_s),
            BossMove::Leap => windup(data.boss.leap_windup_s),
            BossMove::Embers => windup(data.boss.ember_windup_s),
            BossMove::Drink => {
                self.drinks += 1;
                windup(data.akane.drink_s)
            }
            BossMove::Rest => {
                let phase = usize::from(self.phase) - 1;
                let rest = match self.kind {
                    EnemyKind::Akane => data.akane.rest_s[phase],
                    EnemyKind::Murasaki => data.murasaki.rest_s[phase],
                    _ => data.boss.rest_s[phase],
                };
                EnemyState::Recover { left: ticks(rest) }
            }
        };
    }

    fn cuts(&self, data: &GameData) -> Option<Cuts> {
        let (bragar, akane) = (&data.boss, &data.akane);
        match self.move_ {
            BossMove::TripleSlash | BossMove::Guard => Some(Cuts {
                windups: bragar.slash_windups,
                seconds: bragar.slash_s,
                lunge: bragar.slash_lunge,
                reach: bragar.slash_reach,
            }),
            BossMove::Blade => Some(Cuts {
                windups: akane.blade_windups,
                seconds: akane.blade_s,
                lunge: akane.blade_lunge,
                reach: akane.blade_reach,
            }),
            _ => None,
        }
    }

    /// O aviso da parte atual de um golpe de três partes.
    pub(crate) fn windup(&self, data: &GameData) -> Option<EnemyState> {
        let windups = match self.move_ {
            BossMove::Lances => data.akane.lance_windups,
            BossMove::Rain => data.akane.rain_windups,
            BossMove::Moon => data.akane.moon_windups,
            _ => self.cuts(data)?.windups,
        };
        Some(EnemyState::Windup {
            left: ticks(windups[self.part]),
        })
    }

    fn strike_steps(&self, data: &GameData) -> u32 {
        ticks(match self.move_ {
            BossMove::Charge => data.boss.charge_s,
            BossMove::Tremor | BossMove::Embers => TREMOR_S,
            BossMove::Lances
            | BossMove::Thorns
            | BossMove::Rain
            | BossMove::Moon
            | BossMove::Drink => data.akane.lance_s,
            BossMove::Dive => data.akane.dive_s,
            _ => self.cuts(data).map_or(data.boss.slash_s, |c| c.seconds),
        })
    }
}
