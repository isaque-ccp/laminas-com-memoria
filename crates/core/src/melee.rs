//! Como as Duas Irmãs, o Caminho Longo e as Mãos Vazias lutam: os dois cortes das adagas, a adaga
//! atirada, o ritmo do bastão, o calor e o soco carregado dos punhos, a troca e o golpe final de cada
//! uma. Segue a família da arma, e não a espada.

use crate::branch::Branch;
use crate::combat::{Push, Shape};
use crate::data::{SwordDef, SwordKind};
use crate::enemy::{EntityId, Touch};
use crate::field::{DAGGER_RADIUS, Wave, WaveKind};
use crate::math::{Vec2, ticks};
use crate::player::{Action, AttackState, FOCUS_POWER, Move, Phase, Player};
use crate::soul::{Gift, MAX_HEAT, MAX_PACE};
use crate::strike::{Blow, brand, land, strike};
use crate::world::{Event, World};

/// Cada corte das adagas, contra o golpe de uma lâmina só. Um pouco mais que a metade, porque as
/// adagas não têm nada que as acelere e o dano de cada corte é arredondado.
const CUT_SHARE: f32 = 0.6;
/// O pesado com a outra adaga fora, e a atirada na ida e na volta.
const LONE_HEAVY: f32 = 0.9;
const THROW_POWER: f32 = 1.8;
const BACK_POWER: f32 = 1.2;
const THROW_RANGE: f32 = 110.0;
const THROW_SPEED: f32 = 6.0;
/// O salto das adagas: até onde procura o alvo, quanto passa dele e quanto anda sem nenhum.
const VAULT_SEEK: f32 = 48.0;
const VAULT_PAST: f32 = 20.0;
const VAULT_AHEAD: f32 = 36.0;
/// Quanto cada passo do bastão encurta o leve e o pesado.
const PACE_HASTE: f32 = 0.06;
/// O pesado do bastão derruba postura.
const POLE_POSTURE: f32 = 3.0;
/// O soco carregado: tempo para encher, força e empurrão vazio e cheio.
const PUNCH_FULL_S: f32 = 0.6;
const PUNCH_WEAK: f32 = 1.2;
const PUNCH_FULL: f32 = 2.8;
const PUNCH_PUSH: [f32; 2] = [16.0, 44.0];
/// Raio do golpe em que a vara pousa, para a tela.
const LANDING_RADIUS: f32 = 34.0;
/// Quanto os golpes finais do bastão e dos punhos jogam longe, e até onde o bastão alcança.
pub const ROAD_RADIUS: f32 = 44.0;
const ROAD_PUSH: f32 = 30.0;
const PALM_PUSH: f32 = 48.0;

/// Quanto o soco carregado junta depois de `held` passos.
fn punch_power(held: u32) -> f32 {
    let full = (held as f32 / ticks(PUNCH_FULL_S) as f32).min(1.0);
    PUNCH_WEAK + (PUNCH_FULL - PUNCH_WEAK) * full
}

/// Quantos passos o soco leva para encher.
pub(crate) fn punch_full() -> u32 {
    ticks(PUNCH_FULL_S)
}

/// A força de um golpe dos punhos empurra tanto quanto bate.
pub(crate) fn punch_push(gift: Gift) -> f32 {
    let Gift::Draw(power) = gift else {
        return PUNCH_PUSH[0];
    };
    let full = (power - PUNCH_WEAK) / (PUNCH_FULL - PUNCH_WEAK);
    PUNCH_PUSH[0] + (PUNCH_PUSH[1] - PUNCH_PUSH[0]) * full
}

impl AttackState {
    /// Para a tela: quanto o soco carregado juntou, de 0 a 1.
    pub fn punch_strength(&self) -> Option<f32> {
        match (self.mv, self.kind, self.gift) {
            (Move::Heavy, SwordKind::Fists, Gift::Draw(power)) => {
                Some(((power - PUNCH_WEAK) / (PUNCH_FULL - PUNCH_WEAK)).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }

    /// Se o golpe sai em cortes das duas lâminas.
    fn paired(&self) -> bool {
        self.kind == SwordKind::Daggers && matches!(self.mv, Move::Light(_) | Move::Transition)
    }

    /// Se é um corte a mais do mesmo golpe: não conta de novo para a mana nem os efeitos.
    pub(crate) fn again(&self) -> bool {
        self.paired() && self.landed
    }

    /// Se neste passo sai mais um corte.
    pub(crate) fn cuts_again(&self) -> bool {
        if !self.paired() || self.phase() != Phase::Active {
            return false;
        }
        let (windup, active) = self.marks();
        let gap = ((active - windup) / u32::from(self.cuts)).max(1);
        let since = self.t - windup - 1;
        since > 0 && since.is_multiple_of(gap) && since / gap < u32::from(self.cuts)
    }

    /// O que a família faz na força de cada acerto.
    pub(crate) fn share(&self) -> f32 {
        match (self.mv, self.kind) {
            _ if self.paired() => CUT_SHARE,
            (Move::Heavy, SwordKind::Daggers) if !self.throws => LONE_HEAVY / Gift::None.power(),
            _ => 1.0,
        }
    }

    /// O empurrão, quando a família muda o de sempre.
    pub(crate) fn family_push(&self) -> Option<f32> {
        Some(match (self.mv, self.kind) {
            (Move::Light(_), SwordKind::Daggers | SwordKind::Fists) => 2.0,
            (Move::Heavy, SwordKind::Fists) => punch_push(self.gift),
            (Move::Transition, SwordKind::Pole) => 18.0,
            (Move::Transition, SwordKind::Fists) => 30.0,
            _ => return None,
        })
    }

    /// A postura, quando a família muda a de sempre.
    pub(crate) fn family_posture(&self, sword: &SwordDef) -> Option<f32> {
        (self.mv == Move::Heavy && self.kind == SwordKind::Pole)
            .then_some(sword.posture * POLE_POSTURE)
    }

    /// O alcance das famílias de perto.
    pub(crate) fn family_shape(&self, reach: f32) -> Option<Shape> {
        let arc = |reach, cos| Some(Shape::Arc { reach, cos });
        match (self.mv, self.kind) {
            (Move::Transition, SwordKind::Pole) => arc(reach, -1.1),
            (Move::Transition, SwordKind::Daggers | SwordKind::Fists) => arc(reach + 2.0, 0.3),
            (Move::Heavy, SwordKind::Daggers) => arc(reach + 2.0, 0.5),
            (Move::Heavy, SwordKind::Pole) => arc(reach + 4.0, 0.7),
            (_, SwordKind::Daggers | SwordKind::Fists) => arc(reach, 0.5),
            (_, SwordKind::Pole) => arc(reach, 0.0),
            _ => None,
        }
    }
}

impl Player {
    /// Se uma das adagas está no ar.
    pub fn dagger_out(&self) -> bool {
        self.soul.thrown
    }

    /// Se a esquiva afiou o próximo leve das adagas.
    pub fn honed(&self) -> bool {
        self.soul.honed
    }

    /// O ritmo do bastão, até `MAX_PACE`.
    pub fn pace(&self) -> u8 {
        self.soul.pace
    }

    /// O calor dos punhos, até `MAX_HEAT`.
    pub fn heat(&self) -> u8 {
        self.soul.heat
    }

    /// Uma esquiva afia as adagas.
    pub(crate) fn hone(&mut self, sword: Option<&SwordDef>) {
        if sword.is_some_and(|s| s.kind == SwordKind::Daggers) {
            self.soul.honed = true;
        }
    }

    /// O que a família decide quando um golpe começa.
    pub(crate) fn ready_melee(&mut self, attack: &mut AttackState) {
        match (attack.kind, attack.mv) {
            (SwordKind::Daggers, Move::Light(_)) => {
                let blades = if self.soul.thrown { 1 } else { 2 };
                let sharp = if std::mem::take(&mut self.soul.honed) { 2 } else { 1 };
                attack.cuts = blades * sharp;
            }
            (SwordKind::Daggers, Move::Transition) => attack.cuts = 2,
            (SwordKind::Daggers, Move::Heavy) if !self.soul.thrown => {
                attack.throws = true;
                attack.advance = [Vec2::ZERO; 2];
            }
            (SwordKind::Pole, Move::Light(_) | Move::Heavy | Move::Branch(_)) => {
                let heavy = !matches!(attack.mv, Move::Light(_));
                match self.soul.last_heavy.replace(heavy) {
                    Some(last) if last != heavy => {
                        self.soul.pace = (self.soul.pace + 1).min(MAX_PACE);
                    }
                    Some(_) => self.soul.pace = self.soul.pace.saturating_sub(1),
                    None => {}
                }
                let quick = 1.0 - PACE_HASTE * f32::from(self.soul.pace);
                attack.total = (attack.total as f32 * quick).round() as u32;
            }
            _ => {}
        }
    }

    /// O salto das adagas cai atrás de quem estiver à frente.
    pub(crate) fn aim_branch(&mut self, attack: &mut AttackState, nearest: Option<Vec2>) {
        if attack.mv != Move::Branch(Branch::Vault) {
            return;
        }
        let dir = self.facing.vec();
        let ahead = nearest
            .map(|at| at - self.pos)
            .filter(|to| to.length() <= VAULT_SEEK && to.dot(dir) > 0.0);
        attack.advance = match ahead {
            Some(to) => {
                attack.turns = nearest;
                [Vec2::ZERO, to.normalized() * (to.length() + VAULT_PAST)]
            }
            None => [Vec2::ZERO, dir * VAULT_AHEAD],
        };
    }

    /// O que o soco carregado junta.
    pub(crate) fn wound_up(&self, attack: &mut AttackState, held: u32) {
        if attack.kind == SwordKind::Fists {
            attack.gift = Gift::Draw(punch_power(held));
        }
    }
}

impl World {
    /// Os cortes seguintes das adagas levam o mesmo fio de esquiva perfeita que o primeiro gastou.
    pub(crate) fn keep_edge(&self, attack: &AttackState, blow: Blow) -> Blow {
        let mut blow = blow;
        if attack.sharp && attack.paired() {
            blow.damage.mv *= FOCUS_POWER;
        }
        blow
    }

    /// O que o golpe de uma destas armas solta no primeiro passo do corte.
    pub(crate) fn melee_unleash(&mut self, mv: Move, blow: &Blow, events: &mut Vec<Event>) {
        let pos = self.player.pos;
        match (mv, &self.player.action) {
            (Move::Heavy, Action::Attack(a)) if a.throws => {
                self.player.soul.thrown = true;
                let mut blow = blow.clone();
                blow.damage.mv *= THROW_POWER / Gift::None.power();
                // Sem empurrar, para o alvo continuar no caminho da volta.
                blow.push = 0.0;
                let wave = Wave::new(pos, WaveKind::Dagger, THROW_RANGE, blow);
                self.waves.push(wave);
                events.push(Event::Thrown { pos });
            }
            (Move::Branch(Branch::PoleVault), _) => events.push(Event::Landed {
                pos,
                radius: LANDING_RADIUS,
            }),
            _ => {}
        }
    }

    /// A adaga no ar. Ela corta um só na ida e um só na volta.
    pub(crate) fn daggers_fly(&mut self, events: &mut Vec<Event>) {
        if !self.player.alive() {
            self.player.soul.thrown = false;
        }
        let mut waves = std::mem::take(&mut self.waves);
        waves.retain_mut(|wave| {
            if wave.kind != WaveKind::Dagger {
                return true;
            }
            let held = self.player.soul.thrown && self.fly_dagger(wave, events);
            if !held && std::mem::take(&mut self.player.soul.thrown) {
                events.push(Event::Caught {
                    pos: self.player.pos,
                });
            }
            held
        });
        self.waves = waves;
    }

    /// Um passo da adaga. Devolve `false` quando ela chega à mão.
    fn fly_dagger(&mut self, wave: &mut Wave, events: &mut Vec<Event>) -> bool {
        let hand = self.player.pos;
        if wave.returning {
            if (hand - wave.pos).length() <= THROW_SPEED * 1.5 {
                return false;
            }
            wave.dir = (hand - wave.pos).normalized();
            wave.blow.dir = wave.dir;
            // No passo da volta ela corta de onde está, antes de sair do lugar.
            if std::mem::take(&mut wave.rest) == 0 {
                wave.pos += wave.dir * THROW_SPEED;
            }
        } else {
            let next = wave.pos + wave.dir * THROW_SPEED;
            wave.left -= THROW_SPEED;
            if self.map.stops_shots(next) {
                wave.left = 0.0;
            } else {
                wave.pos = next;
            }
        }
        let (at, dir) = (wave.pos, wave.dir);
        let around = Shape::Arc {
            reach: DAGGER_RADIUS,
            cos: -1.1,
        };
        self.cut_lotus(at, around, dir, events);
        // Na volta, depois do corte dela, nada mais.
        let spent = wave.returning && !wave.hit.is_empty();
        let touched = self.enemies.iter().enumerate().find_map(|(n, enemy)| {
            if spent || enemy.hp <= 0.0 || enemy.airborne() || !self.map.clear(at, enemy.pos) {
                return None;
            }
            let size = self.data.foe(enemy).size;
            let reaches = |p: Vec2, size: f32| (p - at).length() <= DAGGER_RADIUS + size;
            enemy.touched(size, at, reaches).map(|touch| (n, touch))
        });
        let landed = touched.is_some_and(|hit| self.dagger_hit(wave, hit, events));
        if !wave.returning && (touched.is_some() || wave.left <= 0.0) {
            wave.returning = true;
            // Barrada por um escudo, ela só volta: não corta por trás dele.
            if landed {
                wave.hit.clear();
            }
            wave.blow.damage.mv *= BACK_POWER / THROW_POWER;
            wave.left = 1.0;
            wave.rest = 1;
            // O arremesso já contou para a mana.
            wave.bites = u8::from(landed);
        }
        true
    }

    /// Devolve se ela feriu.
    fn dagger_hit(
        &mut self,
        wave: &mut Wave,
        (n, touch): (usize, Touch),
        events: &mut Vec<Event>,
    ) -> bool {
        let sword = self.data.sword(wave.blow.sword);
        let light_s = sword.light_s;
        let realm = self.player.realm_of(wave.blow.sword);
        let blow = wave.blow.sharpened(&self.player).braced(&self.player);
        let enemy = &mut self.enemies[n];
        wave.hit.push(enemy.id);
        let def = self.data.foe(enemy);
        let Some(amount) = land(&mut self.player, enemy, def, (touch, &blow), events) else {
            return false;
        };
        brand((realm, blow.sword), enemy, &blow, light_s);
        let venom = self.player.bonus.venom;
        if venom && !enemy.bleeding() {
            let pulse = blow.offshoot(crate::finish::BLEED_POWER * 0.8, 0.0, 0.0, blow.dir);
            enemy.poison(pulse.amount(), blow.sword);
        }
        let hit = (enemy.id, amount);
        if realm == Some(crate::lands::Realm::Blood) {
            let life = self.player.soul.sip() * self.player.max_hp;
            self.player.heal(life, events);
        }
        self.player.relic.take_bastion(blow.stamp);
        let counted = wave.bites > 0;
        self.player
            .landed_hit((!counted).then_some((blow.sword, light_s)), events);
        self.pull_thread(&[hit], blow.sword, events);
        true
    }

    /// O golpe final das armas do viajante de perto, além do efeito do reino.
    pub(crate) fn melee_finish(
        &mut self,
        (id, pos): (EntityId, Vec2),
        blow: &Blow,
        events: &mut Vec<Event>,
    ) {
        match self.data.sword(blow.sword).kind {
            SwordKind::Daggers => {
                // As duas se reencontram, e as duas saem afiadas.
                if std::mem::take(&mut self.player.soul.thrown) {
                    self.waves.retain(|w| w.kind != WaveKind::Dagger);
                    events.push(Event::Caught {
                        pos: self.player.pos,
                    });
                }
                self.player.soul.honed = true;
            }
            SwordKind::Pole => {
                self.player.soul.pace = MAX_PACE;
                let from = self.player.pos;
                for enemy in self.enemies.iter_mut().filter(|e| e.id != id) {
                    let def = self.data.foe(enemy);
                    if (enemy.pos - pos).length() > ROAD_RADIUS + def.size || enemy.airborne() {
                        continue;
                    }
                    let away = (enemy.pos - from).normalized();
                    let shove = blow.offshoot(0.5, 0.0, ROAD_PUSH, away);
                    strike(enemy, def, &shove, events);
                }
            }
            SwordKind::Fists => {
                self.player.soul.warm(MAX_HEAT);
                let from = self.player.pos;
                if let Some(target) = self.enemies.iter_mut().find(|e| e.id == id) {
                    target.push = Push::new((pos - from).normalized(), PALM_PUSH);
                }
            }
            _ => {}
        }
    }
}
