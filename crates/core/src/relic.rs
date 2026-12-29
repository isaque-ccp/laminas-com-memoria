//! Os efeitos das míticas e celestiais durante a luta. Só vale o da arma na mão.

use crate::data::GameData;
use crate::enemy::{Enemy, EntityId};
use crate::gear::{Effect, GearId};
use crate::math::{Vec2, ticks};
use crate::player::{AttackState, Player};
use crate::strike::{blow_of, wound};
use crate::world::{Echo, Event, World};

/// Até onde o Corte Fantasma alcança, e a parte de um golpe leve que ele leva.
pub const CUT_REACH: f32 = 34.0;
const CUT_POWER: f32 = 0.8;
/// Até onde a Ruína alcança, a partir de quem teve a postura quebrada.
pub const RUIN_REACH: f32 = 40.0;
/// De quantos em quantos ataques leves o Eco responde, e com quanto do dano.
const ECHO_EVERY: u8 = 5;
const ECHO_SHARE: f32 = 0.5;
/// Quanto duram a Colheita e o Bastião.
const BOOST_S: f32 = 4.0;
const HARVEST_POWER: f32 = 1.10;
const THREAD_POWER: f32 = 1.10;
const BASTION_POWER: f32 = 1.40;
/// Parte da vida abaixo da qual o Último Fio acorda.
const LOW_LIFE: f32 = 0.30;

/// O que os efeitos guardam durante a luta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelicState {
    /// Ataques leves que já acertaram, para o Eco.
    pub lights: u8,
    /// Passos que restam da Colheita e do Bastião.
    pub harvest: u32,
    pub bastion: u32,
    /// O ataque que ficou com o Bastião. Ele vale em todos os alvos desse ataque, e só nele.
    taken_by: Option<u32>,
    /// Número do último ataque começado.
    stamp: u32,
    /// Se a vida já estava por um fio no passo anterior.
    low: bool,
    /// O Bastião acabou de ser concedido e a tela ainda não soube.
    braced: bool,
}

impl RelicState {
    /// Quanto o Bastião multiplica um acerto deste ataque agora. Só se sabe na hora do acerto: um
    /// corte que voa não segura o bônus que outro ataque pode usar antes.
    pub(crate) fn bastion_power(&self, stamp: Option<u32>) -> f32 {
        let boosted = stamp.is_some() && (self.bastion > 0 || self.taken_by == stamp);
        if boosted { BASTION_POWER } else { 1.0 }
    }

    /// Este ataque acertou alguém, e o Bastião fica com ele.
    pub(crate) fn take_bastion(&mut self, stamp: Option<u32>) {
        if self.bastion > 0 && stamp.is_some() && self.taken_by != stamp {
            (self.bastion, self.taken_by) = (0, stamp);
        }
    }
}

impl Player {
    /// Os efeitos da arma na mão: o dela e o que a maldição acrescentou.
    pub fn relics(&self) -> impl Iterator<Item = Effect> + use<> {
        let gear = self.sword().and_then(|sword| self.gear_of(sword));
        let both = gear.map(|g| [g.effect, g.extra]);
        both.into_iter().flatten().flatten()
    }

    pub fn has_relic(&self, effect: Effect) -> bool {
        self.relics().any(|e| e == effect)
    }

    /// Se este efeito está fortalecendo os golpes agora.
    fn lit(&self, effect: Effect) -> bool {
        match effect {
            Effect::Harvest => self.relic.harvest > 0,
            Effect::LastThread => self.low_life(),
            Effect::Bastion => self.relic.bastion > 0,
            _ => false,
        }
    }

    /// O efeito que está fortalecendo os golpes agora, para a tela mostrar.
    pub fn relic_lit(&self) -> Option<Effect> {
        self.relics().find(|&e| self.lit(e))
    }

    pub(crate) fn low_life(&self) -> bool {
        self.alive() && self.pool() < self.max_pool() * LOW_LIFE
    }

    /// Quanto a Colheita ou o Último Fio multiplicam um golpe feito agora.
    pub(crate) fn relic_power(&self) -> f32 {
        let lit = self.relics().filter(|&e| self.lit(e));
        lit.map(|effect| match effect {
            Effect::Harvest => HARVEST_POWER,
            Effect::LastThread => THREAD_POWER,
            _ => 1.0,
        })
        .product()
    }

    /// O número de um ataque que começa agora.
    pub(crate) fn next_stamp(&mut self) -> Option<u32> {
        self.relic.stamp = self.relic.stamp.wrapping_add(1);
        Some(self.relic.stamp)
    }

    /// Uma defesa deu certo.
    pub(crate) fn brace(&mut self) {
        if self.has_relic(Effect::Bastion) {
            self.relic.bastion = ticks(BOOST_S);
            self.relic.braced = true;
        }
    }

    pub(crate) fn wear_relic(&mut self) {
        self.relic.harvest = self.relic.harvest.saturating_sub(1);
        self.relic.bastion = self.relic.bastion.saturating_sub(1);
    }

    pub(crate) fn end_relic(&mut self) {
        self.relic = RelicState {
            stamp: self.relic.stamp,
            ..RelicState::default()
        };
    }

    /// A peça na mão, para saber se ela mudou.
    pub(crate) fn held_gear(&self) -> Option<GearId> {
        Some(self.gear_of(self.sword()?)?.id)
    }

    /// Encerra tudo se a peça na mão já não é a de `before`.
    pub(crate) fn relic_follows(&mut self, before: Option<GearId>) {
        if self.held_gear() != before {
            self.end_relic();
        }
    }

    /// O dano de um golpe leve da arma na mão, sem crítico e sem o fio da esquiva.
    pub(crate) fn light_hit(&self, data: &GameData) -> Option<i32> {
        let sword = data.sword(self.sword()?);
        let attack = AttackState::light(sword);
        Some(blow_of(&attack, self, sword, Vec2::ZERO).amount())
    }
}

impl World {
    /// Fere com um efeito. Não empurra, não abala a postura e não conta como golpe. Devolve onde
    /// estava quem levou, se alguém levou.
    fn relic_wound(&mut self, id: EntityId, amount: i32, events: &mut Vec<Event>) -> Option<Vec2> {
        let sword = self.player.sword()?;
        let open = |e: &&mut Enemy| e.id == id && e.hp > 0.0 && !e.airborne();
        let enemy = self.enemies.iter_mut().find(open)?;
        wound(enemy, (amount, sword), Echo::Relic, events);
        Some(enemy.pos)
    }

    /// Quem está a até `reach` de `from`, menos `but`.
    fn around_of(&self, from: Vec2, reach: f32, but: Option<EntityId>) -> Vec<EntityId> {
        let near = self
            .enemies
            .iter()
            .filter(|e| Some(e.id) != but && (e.pos - from).length() <= reach);
        near.map(|e| e.id).collect()
    }

    /// Os efeitos respondem ao que aconteceu neste passo. Vem depois de todo o resto do dano e
    /// antes das recompensas: quem cai por um efeito conta como queda, mas não aciona a Colheita.
    pub(crate) fn relics_react(&mut self, events: &mut Vec<Event>) {
        let broken: Vec<(EntityId, Vec2)> = self
            .enemies
            .iter_mut()
            .filter_map(|e| std::mem::take(&mut e.broke).then_some((e.id, e.pos)))
            .collect();
        let echoes = std::mem::take(&mut self.echoes);
        let braced = std::mem::take(&mut self.player.relic.braced);
        let low = self.player.low_life();
        let was_low = std::mem::replace(&mut self.player.relic.low, low);
        if !self.player.alive() {
            return;
        }
        let pos = self.player.pos;
        for effect in self.player.relics() {
            let told = Event::Relic { effect, pos };
            match effect {
                Effect::Harvest => {
                    let fell = |e: &Event| matches!(e, Event::EnemyDefeated { .. });
                    if events.iter().any(fell) {
                        self.player.relic.harvest = ticks(BOOST_S);
                        events.push(told);
                    }
                }
                Effect::Bastion if braced => events.push(told),
                Effect::LastThread if low && !was_low => events.push(told),
                Effect::GhostCut => {
                    let dodged = |e: &Event| matches!(e, Event::PerfectDodge { .. });
                    if !events.iter().any(dodged) {
                        continue;
                    }
                    let Some(light) = self.player.light_hit(&self.data) else {
                        continue;
                    };
                    events.push(told);
                    let amount = (light as f32 * CUT_POWER).round() as i32;
                    for id in self.around_of(pos, CUT_REACH, None) {
                        self.relic_wound(id, amount, events);
                    }
                }
                Effect::Echo => {
                    for &(id, dealt) in &echoes {
                        let amount = (dealt as f32 * ECHO_SHARE).round().max(1.0) as i32;
                        if let Some(pos) = self.relic_wound(id, amount, events) {
                            events.push(Event::Relic { effect, pos });
                        }
                    }
                }
                Effect::Ruin => {
                    let Some(amount) = self.player.light_hit(&self.data) else {
                        continue;
                    };
                    for &(broken, at) in &broken {
                        events.push(Event::Relic { effect, pos: at });
                        for id in self.around_of(at, RUIN_REACH, Some(broken)) {
                            self.relic_wound(id, amount, events);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Conta um ataque leve que acertou alguém. Devolve se é o que o Eco repete.
    pub(crate) fn count_light(&mut self) -> bool {
        if !self.player.has_relic(Effect::Echo) {
            return false;
        }
        self.player.relic.lights = (self.player.relic.lights + 1) % ECHO_EVERY;
        self.player.relic.lights == 0
    }
}
