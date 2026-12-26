//! Como o arco e o cajado lutam: a mira, os disparos, a puxada e a carga, a explosão, o orbe parado
//! e a defesa de cada um.

use crate::ailment::{Feed, Theme};
use crate::branch::{Branch, NOVA_RADIUS};
use crate::combat::Shape;
use crate::data::{SwordDef, SwordId, SwordKind};
use crate::enemy::{EntityId, Touch};
use crate::field::{ARROW_RADIUS, ORB_RADIUS, ORB_SPEED, Wave, WaveKind};
use crate::finish::BLEED_POWER;
use crate::lands::Realm;
use crate::map::Map;
use crate::math::{TICK_RATE, Vec2, ticks, vec2};
use crate::player::{
    Action, AttackState, BLOCK_COST, GLINT_FROM_S, GLINT_TO_S, Move, PLAYER_HALF, PLAYER_RADIUS,
    Player, on_glint,
};
use crate::soul::{Gift, MAX_CANDLES, MAX_STRING};
use crate::strike::{Blow, blow_of, brand, land};
use crate::world::{Event, World};

/// Até onde voam a flecha do arco, mais rápida que a das skills, e o orbe do cajado.
const BOW_RANGE: f32 = 130.0;
const BOW_SPEED: f32 = 7.0;
const STAFF_RANGE: f32 = 150.0;
const BIG_ORB_RADIUS: f32 = 9.0;
/// Até onde a explosão do orbe grande alcança.
pub const BLAST_RADIUS: f32 = 30.0;

/// O quanto a mira se ajeita para o inimigo, porque o teclado só aponta em oito direções.
const AIM_HELP: f32 = 12.0 * std::f32::consts::PI / 180.0;
/// Quanto o orbe vira por passo, até onde enxerga e quão à frente o inimigo precisa estar.
const ORB_TURN: f32 = 0.022;
const ORB_SIGHT: f32 = 110.0;
const ORB_AHEAD_COS: f32 = 0.5;
/// Quanto as flechas do leque se abrem, em radianos.
const FAN_SPREAD: f32 = 0.22;

/// O passo de quem puxa o arco, em parte do passo normal.
const DRAW_STRIDE: f32 = 0.45;
/// A flecha solta sem puxar nada. No brilho ela vale o pesado inteiro.
const DRAW_WEAK: f32 = 0.6;
const DRAW_FULL: f32 = 1.8;
/// Quanto o cajado leva para encher a carga, e a força do orbe vazio e do cheio.
const STAFF_FULL_S: f32 = 0.6;
const STAFF_WEAK: f32 = 1.0;
pub(crate) const STAFF_FULL: f32 = 4.0;

/// O orbe parado: quanto dura, onde gira e de quanto em quanto fere o mesmo inimigo.
const ORBIT_S: f32 = 2.0;
const ORBIT_AHEAD: f32 = 36.0;
const ORBIT_RADIUS: f32 = 12.0;
const ORBIT_TURN: f32 = 0.15;
const ORBIT_REHIT_S: f32 = 0.5;

/// A pancada com o arco: em que passo sai, o que custa e o que faz. O fôlego e o dano baixo são para
/// ela não virar um muro que mantém todos longe.
const SHOVE_AT: u32 = 5;
const SHOVE_COST: f32 = 20.0;
const SHOVE_POWER: f32 = 0.5;
const SHOVE_MORE_REACH: f32 = 4.0;
const SHOVE_PUSH: f32 = 22.0;
const SHOVE_PUSH_ELITE: f32 = 8.0;
/// Fôlego que a barreira do cajado gasta por segundo.
const BARRIER_DRAIN: f32 = 35.0;

/// Como um disparo de arma voa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flight {
    /// Para no primeiro alvo.
    Straight,
    /// Atravessa quem não defende.
    Pierce,
    /// O orbe grande, que explode no primeiro alvo ou no fim do caminho.
    Blast,
    /// O orbe parado, que gira em volta de um ponto.
    Orbit { center: Vec2, angle: f32 },
}

/// O que um disparo de arma guarda além de um corte que voa.
#[derive(Clone, Debug)]
pub(crate) struct Shaft {
    flight: Flight,
    realm: Option<Realm>,
    /// Se o ataque dele já rendeu a mana, a corda ou a vela.
    counted: bool,
    /// Se é o orbe que gastou as velas, e não acende outra.
    spent: bool,
    /// Se o conjunto do Veneno envenena com ele.
    venomous: bool,
    /// Ainda não saiu do lugar: alcança quem encosta no jogador.
    fresh: bool,
    /// Quem outra flecha do mesmo leque já acertou.
    taken: Vec<EntityId>,
    /// Quem o orbe parado acertou há pouco, e os passos até poder de novo.
    resting: Vec<(EntityId, u32)>,
}

/// Um acerto de um disparo, para o jogador receber depois de todos voarem.
struct Struck {
    hit: (EntityId, i32),
    sword: SwordId,
    /// No primeiro acerto do ataque: o tempo do leve da arma e se ele gastou as velas.
    first: Option<(Feed, bool)>,
}

/// O que os disparos renderam neste passo.
#[derive(Default)]
struct Yield {
    struck: Vec<Struck>,
    life: f32,
}

impl Wave {
    /// Como este disparo voa. Os cortes e os disparos de skill não têm.
    pub fn flight(&self) -> Option<Flight> {
        self.shaft.as_ref().map(|s| s.flight)
    }

    /// A cor acompanha o disparo mesmo depois de trocar de arma.
    pub fn shot_realm(&self) -> Option<Realm> {
        self.shaft.as_ref()?.realm
    }

    pub fn strong_arrow(&self) -> bool {
        self.kind == WaveKind::Arrow && (self.blow.heavy || self.flight() != Some(Flight::Straight))
    }

    /// O raio de uma flecha ou de um orbe.
    pub fn radius(&self) -> f32 {
        match (self.flight(), self.kind) {
            (Some(Flight::Blast), WaveKind::Orb) => BIG_ORB_RADIUS,
            (_, WaveKind::Orb) => ORB_RADIUS,
            (_, WaveKind::Kunai) => crate::field::KUNAI_RADIUS,
            _ => ARROW_RADIUS,
        }
    }
}

impl AttackState {
    /// Se o golpe sai como disparo, e não como corte.
    pub fn shoots(&self) -> bool {
        self.kind.shoots()
            && matches!(
                self.mv,
                Move::Light(_)
                    | Move::Heavy
                    | Move::Transition
                    | Move::Branch(Branch::Fan | Branch::Orbit)
            )
    }
}

impl Player {
    /// Quantos passos puxando até o brilho do arco. A corda tensa o adianta.
    fn glint_from(&self) -> u32 {
        let quick = self.soul.haste(SwordId::FimDeTarde) * self.tempo(SwordId::FimDeTarde);
        ticks(GLINT_FROM_S * quick)
    }

    fn bow_glints(&self, held: u32) -> bool {
        let from = self.glint_from();
        (from..=from + ticks(GLINT_TO_S - GLINT_FROM_S)).contains(&held)
    }

    /// Se soltar a carga agora causa crítico.
    pub fn glinting(&self) -> bool {
        let Action::Charge { t, .. } = self.action else {
            return false;
        };
        match self.sword() {
            Some(SwordId::FimDeTarde) => self.bow_glints(t),
            Some(SwordId::QuebraMuro | SwordId::VelaDeOsso | SwordId::MaosVazias) | None => false,
            Some(_) => on_glint(t),
        }
    }

    /// Quanto o arco já foi puxado, até o brilho, ou quanto o cajado já carregou, de 0 a 1.
    pub fn draw(&self) -> Option<f32> {
        let Action::Charge { t, .. } = self.action else {
            return None;
        };
        let full = match self.sword()? {
            SwordId::FimDeTarde => self.glint_from(),
            SwordId::VelaDeOsso => ticks(STAFF_FULL_S),
            SwordId::MaosVazias => crate::melee::punch_full(),
            _ => return None,
        };
        Some((t as f32 / full as f32).min(1.0))
    }

    /// Se a barreira do cajado está de pé.
    pub fn barrier(&self) -> bool {
        matches!(self.action, Action::Guard { .. })
            && self.sword() == Some(SwordId::VelaDeOsso)
    }

    /// Com pouco fôlego, a barreira ainda segura um golpe, e gasta o que sobrou.
    pub(crate) fn last_breath(&mut self) -> bool {
        self.barrier() && std::mem::take(&mut self.stamina) > 0.0
    }

    pub(crate) fn candles_full(&self) -> bool {
        self.sword() == Some(SwordId::VelaDeOsso) && self.soul.candles == MAX_CANDLES
    }

    /// Se a defesa pode subir agora. A do arco é uma pancada, paga na hora.
    pub(crate) fn raise_guard(&mut self, sword: &SwordDef) -> bool {
        if !self.can_guard() && sword.kind != SwordKind::Bow {
            return false;
        }
        match sword.kind {
            SwordKind::Bow => self.spend(SHOVE_COST),
            SwordKind::Staff => self.stamina >= BLOCK_COST,
            _ => true,
        }
    }

    /// Um passo com a barreira de pé. Sem fôlego ou sem defesa, ela cai.
    pub(crate) fn hold_barrier(&mut self, sword: Option<&SwordDef>) {
        if sword.is_some_and(|s| s.kind == SwordKind::Staff)
            && (!self.can_guard() || !self.spend(BARRIER_DRAIN / TICK_RATE))
        {
            self.action = Action::Free;
        }
    }

    /// Um passo puxando o arco ou carregando o cajado, com `held` passos já feitos.
    pub(crate) fn drawing(
        &mut self,
        held: u32,
        kind: SwordKind,
        stick: Vec2,
        map: &Map,
        events: &mut Vec<Event>,
    ) {
        match kind {
            SwordKind::Bow => {
                if stick != Vec2::ZERO {
                    self.walking = true;
                    let step = stick * (self.walk_speed(None) * DRAW_STRIDE / TICK_RATE);
                    self.pos = map.slide(self.pos, PLAYER_HALF, step);
                }
                if held == self.glint_from() {
                    events.push(Event::Glint);
                }
            }
            SwordKind::Staff if held == ticks(STAFF_FULL_S) => events.push(Event::Charged(3)),
            SwordKind::Fists if held == crate::melee::punch_full() => {
                events.push(Event::Charged(3));
            }
            _ => {}
        }
    }

    /// O que o arco e o cajado põem no pesado, depois de `held` passos puxando.
    pub(crate) fn drawn(&mut self, attack: &mut AttackState, held: u32) {
        let lerp = |weak: f32, full: f32, to: u32| {
            weak + (full - weak) * (held as f32 / to as f32).min(1.0)
        };
        match attack.kind {
            SwordKind::Bow if self.bow_glints(held) => {
                (attack.gift, attack.crit) = (Gift::Glint, true);
            }
            SwordKind::Bow => {
                attack.gift = Gift::Draw(lerp(DRAW_WEAK, DRAW_FULL, self.glint_from()));
            }
            SwordKind::Staff if self.candles_full() => {
                self.soul.candles = 0;
                attack.gift = Gift::Candles;
            }
            SwordKind::Staff => {
                let power = lerp(STAFF_WEAK, STAFF_FULL, ticks(STAFF_FULL_S));
                attack.gift = Gift::Draw(power);
            }
            _ => {}
        }
    }
}

/// O ângulo de `from` até `to`, no sentido de `Vec2::turned`.
fn angle_between(from: Vec2, to: Vec2) -> f32 {
    (from.x * to.y - from.y * to.x).atan2(from.dot(to))
}

impl World {
    /// Para onde o golpe sai. Um disparo vai para onde o jogador aponta, com uma ajuda pequena.
    pub(crate) fn heading(&self, attack: &AttackState) -> Vec2 {
        if !attack.shoots() {
            return self.player.facing.vec();
        }
        let range = match attack.kind {
            SwordKind::Staff => STAFF_RANGE,
            _ => BOW_RANGE,
        };
        let (from, aim) = (self.player.pos, attack.aim);
        let reachable = self.enemies.iter().filter_map(|e| {
            let size = self.data.foe(e).size;
            let to = e.pos - from;
            let far = to.length();
            let out = e.hp <= 0.0 || e.airborne() || far <= size || far > range + size;
            if out || !self.map.clear(from, e.pos) {
                return None;
            }
            let angle = angle_between(aim, to);
            (angle.abs() - (size / far).asin() <= AIM_HELP).then_some((far, angle))
        });
        match reachable.min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((_, angle)) => aim.turned(angle.clamp(-AIM_HELP, AIM_HELP)),
            None => aim,
        }
    }

    /// Solta o que um golpe do arco ou do cajado dispara.
    pub(crate) fn loose(&mut self, mv: Move, blow: &Blow, events: &mut Vec<Event>) {
        let Action::Attack(attack) = &self.player.action else {
            return;
        };
        let bow = attack.kind == SwordKind::Bow;
        let (gift, venom) = (attack.gift, blow.ail.venom_set);
        let pos = self.player.pos;
        let flight = match mv {
            // O chute é um golpe de perto.
            Move::Branch(Branch::Kick) => return,
            // A onda em volta também, e a tela precisa saber dela.
            Move::Branch(Branch::Nova) => {
                events.push(Event::Blast {
                    pos,
                    radius: NOVA_RADIUS,
                });
                return;
            }
            Move::Branch(Branch::Orbit) => {
                // Só um por vez.
                self.waves
                    .retain(|w| !matches!(w.flight(), Some(Flight::Orbit { .. })));
                let center = self.map.slide(pos, PLAYER_HALF, blow.dir * ORBIT_AHEAD);
                let angle = blow.dir.y.atan2(blow.dir.x);
                Flight::Orbit { center, angle }
            }
            Move::Heavy if gift == Gift::Glint => Flight::Pierce,
            Move::Transition if bow => Flight::Pierce,
            Move::Heavy | Move::Transition if !bow => Flight::Blast,
            _ => Flight::Straight,
        };
        let (kind, range) = match flight {
            Flight::Orbit { .. } => (WaveKind::Orb, ticks(ORBIT_S) as f32),
            _ if bow => (WaveKind::Arrow, BOW_RANGE),
            _ => (WaveKind::Orb, STAFF_RANGE),
        };
        let angles: &[f32] = if mv == Move::Branch(Branch::Fan) {
            &[-FAN_SPREAD, 0.0, FAN_SPREAD]
        } else {
            &[0.0]
        };
        let shaft = Shaft {
            flight,
            realm: blow.ail.realm,
            counted: false,
            spent: gift == Gift::Candles,
            venomous: blow.heavy && venom,
            fresh: true,
            taken: Vec::new(),
            resting: Vec::new(),
        };
        for &angle in angles {
            let mut shot = blow.clone();
            shot.dir = shot.dir.turned(angle);
            let mut wave = Wave::new(pos, kind, range, shot);
            wave.shaft = Some(shaft.clone());
            self.waves.push(wave);
        }
    }

    /// Os disparos do arco e do cajado. Os das skills voam com os cortes.
    pub(crate) fn shafts_fly(&mut self, events: &mut Vec<Event>) {
        let mut waves = std::mem::take(&mut self.waves);
        let mut won = Yield::default();
        for n in 0..waves.len() {
            if waves[n].shaft.is_none() || waves[n].left <= 0.0 {
                continue;
            }
            self.fly_shaft(&mut waves[n], &mut won, events);
            // As flechas de um leque contam juntas: uma vez na mana e na corda, e um acerto por alvo.
            let stamp = waves[n].blow.stamp;
            let struck = waves[n].hit.clone();
            let counted = waves[n].shaft.as_ref().is_some_and(|s| s.counted);
            for other in waves.iter_mut().filter(|w| w.blow.stamp == stamp) {
                if let Some(shaft) = &mut other.shaft {
                    shaft.counted |= counted;
                    shaft.taken.extend(struck.iter().copied());
                }
            }
        }
        // Erra o ataque de que não sobrou nada voando sem ter acertado.
        let missed = waves.iter().any(|w| {
            let gone = w.left <= 0.0 && w.blow.sword == SwordId::FimDeTarde;
            let empty = w.shaft.as_ref().is_some_and(|s| !s.counted);
            let flying = || {
                let mut same = waves.iter().filter(|o| o.blow.stamp == w.blow.stamp);
                same.any(|o| o.left > 0.0)
            };
            gone && empty && !flying()
        });
        waves.retain(|w| w.left > 0.0);
        self.waves = waves;
        self.player.heal(won.life, events);
        for Struck { hit, sword, first } in won.struck {
            self.player
                .landed_hit(first.map(|(feed, _)| feed), events);
            if let Some((_, spent)) = first {
                let soul = &mut self.player.soul;
                match sword {
                    SwordId::FimDeTarde => soul.string = (soul.string + 1).min(MAX_STRING),
                    SwordId::VelaDeOsso if !spent => {
                        soul.candles = (soul.candles + 1).min(MAX_CANDLES);
                    }
                    _ => {}
                }
            }
            self.pull_thread(&[hit], sword, events);
        }
        if missed {
            self.player.soul.string = 0;
        }
    }

    fn fly_shaft(&mut self, wave: &mut Wave, won: &mut Yield, events: &mut Vec<Event>) {
        let Some(shaft) = &mut wave.shaft else { return };
        let flight = shaft.flight;
        let fresh = std::mem::take(&mut shaft.fresh);
        if let Flight::Orbit { center, angle } = flight {
            self.circle(wave, center, angle + ORBIT_TURN, won, events);
            return;
        }
        if fresh {
            self.contact(wave, self.player.pos, true, won, events);
        }
        if wave.left > 0.0 {
            let speed = match wave.kind {
                WaveKind::Orb => ORB_SPEED,
                _ => BOW_SPEED,
            };
            if wave.kind == WaveKind::Orb && flight == Flight::Straight {
                self.seek(wave);
            }
            let from = wave.pos;
            let next = from + wave.dir * speed;
            wave.left -= speed;
            if self.map.stops_shots(next) {
                wave.left = 0.0;
                if flight != Flight::Blast {
                    events.push(Event::ShotBroken { pos: from });
                }
            } else {
                wave.pos = next;
                self.contact(wave, from, false, won, events);
            }
        }
        if wave.left <= 0.0 && flight == Flight::Blast {
            self.blast(wave, won, events);
        }
    }

    /// Vira um pouco o orbe para o inimigo mais próximo à frente.
    fn seek(&self, wave: &mut Wave) {
        let ahead = self.enemies.iter().filter_map(|e| {
            let to = e.pos - wave.pos;
            let seen = e.hp > 0.0
                && !e.airborne()
                && !wave.hit.contains(&e.id)
                && to.length() <= ORB_SIGHT
                && to.normalized().dot(wave.dir) >= ORB_AHEAD_COS
                && self.map.clear(wave.pos, e.pos);
            seen.then_some(to)
        });
        if let Some(to) = ahead.min_by(|a, b| a.length().total_cmp(&b.length())) {
            let turn = angle_between(wave.dir, to).clamp(-ORB_TURN, ORB_TURN);
            wave.dir = wave.dir.turned(turn);
            wave.blow.dir = wave.dir;
        }
    }

    /// O que o disparo encosta onde está, na ordem do caminho. `from` é de onde ele veio, e na saída
    /// também alcança quem encosta no jogador.
    fn contact(
        &mut self,
        wave: &mut Wave,
        from: Vec2,
        leaving: bool,
        won: &mut Yield,
        events: &mut Vec<Event>,
    ) {
        let Some(shaft) = &wave.shaft else { return };
        let (flight, taken) = (shaft.flight, shaft.taken.clone());
        let (at, here, radius) = (wave.pos, self.player.pos, wave.radius());
        // Flechas e orbes cortam a lótus por onde passam.
        let around = Shape::Arc {
            reach: radius,
            cos: -1.1,
        };
        self.cut_lotus(at, around, wave.dir, events);
        let mut touched: Vec<(bool, f32, usize, Touch)> = Vec::new();
        for (n, enemy) in self.enemies.iter().enumerate() {
            if enemy.hp <= 0.0 || wave.hit.contains(&enemy.id) {
                continue;
            }
            let size = self.data.foe(enemy).size;
            let touch = enemy.touched(size, from, |p, size| {
                (p - at).length() <= radius + size
                    || leaving && (p - here).length() <= size + PLAYER_RADIUS
            });
            if let Some(touch) = touch {
                let way = touch.at - from;
                touched.push((way.dot(wave.dir) < 0.0, way.length(), n, touch));
            }
        }
        touched.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (.., n, touch) in touched {
            let enemy = &self.enemies[n];
            let id = enemy.id;
            // Um chefe que não pode ser ferido segura o disparo. Os outros no ar ficam por cima dele.
            let held = enemy.airborne() && enemy.kind.boss();
            if enemy.airborne() && !held {
                continue;
            }
            if held || taken.contains(&id) || flight == Flight::Blast {
                wave.left = 0.0;
                if held && flight != Flight::Blast {
                    events.push(Event::ShotBroken { pos: wave.pos });
                }
                return;
            }
            wave.hit.push(id);
            let blow = wave.blow.clone();
            let landed = self.shaft_hit(wave, &blow, (n, touch), won, events);
            if !landed || flight != Flight::Pierce {
                wave.left = 0.0;
                return;
            }
        }
    }

    /// Um disparo encosta em um inimigo. Devolve `false` se ele defendeu.
    fn shaft_hit(
        &mut self,
        wave: &mut Wave,
        blow: &Blow,
        (n, touch): (usize, Touch),
        won: &mut Yield,
        events: &mut Vec<Event>,
    ) -> bool {
        let Some(shaft) = &mut wave.shaft else {
            return false;
        };
        let mut blow = blow.sharpened(&self.player).braced(&self.player);
        blow.shot = true;
        let enemy = &mut self.enemies[n];
        let def = self.data.foe(enemy);
        let Some(amount) = land(&mut self.player, enemy, def, (touch, &blow), events) else {
            return false;
        };
        brand(enemy, &blow);
        if shaft.venomous && !enemy.bleeding() && !blow.pillars.forbids_ailment(Theme::Venom) {
            enemy.poison(blow.pulse(BLEED_POWER * 0.8, Theme::Venom));
        }
        let hit = (enemy.id, amount);
        if shaft.realm == Some(Realm::Blood) {
            won.life += self.player.soul.sip() * self.player.max_hp;
        }
        self.player.relic.take_bastion(blow.stamp);
        let first = !std::mem::replace(&mut shaft.counted, true);
        won.struck.push(Struck {
            hit,
            sword: blow.sword,
            first: first.then_some((blow.feed(), shaft.spent)),
        });
        // O Eco conta um disparo leve como conta um corte.
        if first && blow.light && self.count_light() {
            self.echoes.push(hit);
        }
        true
    }

    /// Um passo do orbe parado. Ele não se gasta: fere quem fica no caminho, de tempos em tempos.
    fn circle(
        &mut self,
        wave: &mut Wave,
        center: Vec2,
        angle: f32,
        won: &mut Yield,
        events: &mut Vec<Event>,
    ) {
        let out = vec2(angle.cos(), angle.sin());
        wave.pos = center + out * ORBIT_RADIUS;
        wave.dir = vec2(-out.y, out.x);
        wave.left -= 1.0;
        let radius = wave.radius();
        let Some(shaft) = &mut wave.shaft else { return };
        shaft.flight = Flight::Orbit { center, angle };
        for (_, left) in &mut shaft.resting {
            *left -= 1;
        }
        shaft.resting.retain(|(_, left)| *left > 0);
        let resting = shaft.resting.clone();
        let at = wave.pos;
        if self.map.stops_shots(at) {
            return;
        }
        let around = Shape::Arc {
            reach: radius,
            cos: -1.1,
        };
        self.cut_lotus(at, around, wave.dir, events);
        for n in 0..self.enemies.len() {
            let enemy = &self.enemies[n];
            let id = enemy.id;
            let free = enemy.hp > 0.0 && !enemy.airborne();
            if !free || resting.iter().any(|(old, _)| *old == id) {
                continue;
            }
            let size = self.data.foe(enemy).size;
            let touch = enemy.touched(size, at, |p, size| (p - at).length() <= radius + size);
            let Some(touch) = touch else { continue };
            let mut blow = wave.blow.clone();
            let toward = (touch.at - at).normalized();
            blow.dir = if toward == Vec2::ZERO {
                wave.dir
            } else {
                toward
            };
            if let Some(shaft) = &mut wave.shaft {
                shaft.resting.push((id, ticks(ORBIT_REHIT_S)));
            }
            self.shaft_hit(wave, &blow, (n, touch), won, events);
        }
    }

    /// O orbe grande explode onde parou, sem atravessar paredes.
    fn blast(&mut self, wave: &mut Wave, won: &mut Yield, events: &mut Vec<Event>) {
        let center = wave.pos;
        events.push(Event::Blast {
            pos: center,
            radius: BLAST_RADIUS,
        });
        let around = Shape::Arc {
            reach: BLAST_RADIUS,
            cos: -1.1,
        };
        self.cut_lotus(center, around, wave.dir, events);
        self.wash_pools(center, around, wave.dir, events);
        for n in 0..self.enemies.len() {
            let enemy = &self.enemies[n];
            if enemy.hp <= 0.0 || enemy.airborne() {
                continue;
            }
            let size = self.data.foe(enemy).size;
            let touch = enemy.touched(size, center, |p, size| {
                (p - center).length() <= BLAST_RADIUS + size && self.map.clear(center, p)
            });
            let Some(touch) = touch else { continue };
            let mut blow = wave.blow.clone();
            let toward = (touch.at - center).normalized();
            if toward != Vec2::ZERO {
                blow.dir = toward;
            }
            self.shaft_hit(wave, &blow, (n, touch), won, events);
        }
    }

    /// A defesa do arco: bate com ele em quem está perto, à frente, e empurra.
    pub(crate) fn bow_shove(&mut self, events: &mut Vec<Event>) {
        let Action::Guard { t: SHOVE_AT } = self.player.action else {
            return;
        };
        let Some(id) = self.player.sword() else {
            return;
        };
        let sword = self.data.sword(id);
        if sword.kind != SwordKind::Bow {
            return;
        }
        let (from, dir) = (self.player.pos, self.player.facing.vec());
        let attack = AttackState::light(sword);
        let shape = Shape::Arc {
            reach: sword.reach + SHOVE_MORE_REACH,
            cos: 0.3,
        };
        events.push(Event::Shoved { pos: from });
        let mut landed = Vec::new();
        let seed = self.player.chance_seed(&attack);
        for enemy in &mut self.enemies {
            let def = self.data.foe(enemy);
            let touch = enemy.touched(def.size, from, |at, size| {
                shape.reaches(from, dir, at, size)
            });
            let Some(touch) = touch.filter(|_| !enemy.airborne()) else {
                continue;
            };
            let toward = (enemy.pos - from).normalized();
            let push = if enemy.elite() {
                SHOVE_PUSH_ELITE
            } else {
                SHOVE_PUSH
            };
            let mut blow = blow_of(&attack, &self.player, sword, dir).offshoot(
                SHOVE_POWER,
                sword.posture,
                push,
                if toward == Vec2::ZERO { dir } else { toward },
            );
            blow.ail.seed = seed;
            // Um escudo erguido a segura, como a um golpe leve.
            (blow.skill, blow.light, blow.stamp) = (false, true, None);
            if let Some(amount) = land(&mut self.player, enemy, def, (touch, &blow), events) {
                landed.push((enemy.id, amount));
            }
        }
        if !landed.is_empty() {
            self.player.landed_hit(None, events);
        }
        self.pull_thread(&landed, id, events);
    }

    /// As flechas e os orbes no ar somem junto com quem os soltou.
    pub(crate) fn drop_shafts(&mut self) {
        self.waves.retain(|w| w.shaft.is_none());
    }
}
