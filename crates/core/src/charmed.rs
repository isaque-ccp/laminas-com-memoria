//! Os efeitos do anel e do amuleto, e o que eles guardam durante a luta. Só vale o que está vestido,
//! e nenhum conta como golpe, defesa, esquiva perfeita ou crítico: por isso um não aciona outro.

use crate::gear::{Effect, GearId, Slot};
use crate::loot::Prize;
use crate::math::{Vec2, ticks};
use crate::player::Player;
use crate::world::{Event, World};

/// A espera entre uma vez e outra, e o tempo que a Casca Grossa fica armada.
const WAIT_S: f32 = 3.0;
/// Partes da vida máxima que a Gota Rubra e o Passo Vivo curam.
const RED_DROP: f32 = 0.02;
const LIVE_STEP: f32 = 0.03;
/// O fôlego que o Fôlego de Aço devolve.
const STEEL_BREATH: f32 = 20.0;
/// Quanto a Troca Afiada multiplica o golpe de troca, e o que a Casca Grossa deixa passar.
const SHARP_SWAP: f32 = 1.5;
const THICK_HIDE: f32 = 0.7;

/// As esperas são de cada efeito, e não de cada peça: trocar de peça não as zera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CharmedState {
    red_drop: u32,
    steel_breath: u32,
    live_step: u32,
    /// Passos que a Casca Grossa ainda fica armada, e no amuleto de quem.
    hide: u32,
    hide_of: Option<GearId>,
    /// A Segunda Chance já salvou desde o último descanso.
    pub(crate) spent: bool,
}

impl Player {
    /// Se a peça deste espaço liga o efeito, próprio ou da maldição.
    fn charmed_by(&self, slot: Slot, effect: Effect) -> bool {
        let gear = self.worn(slot);
        gear.is_some_and(|g| g.effects().any(|e| e == effect))
    }

    pub(crate) fn wear_charms(&mut self) {
        let state = &mut self.charmed;
        for left in [
            &mut state.red_drop,
            &mut state.steel_breath,
            &mut state.live_step,
            &mut state.hide,
        ] {
            *left = left.saturating_sub(1);
        }
    }

    /// Tirar ou trocar o amuleto encerra o que ele armou.
    pub(crate) fn charms_follow(&mut self) {
        if self.charmed.hide_of != self.worn[Slot::Amulet as usize] {
            self.charmed.hide = 0;
        }
    }

    /// Quanto a Troca Afiada multiplica o golpe de troca que começa agora.
    pub(crate) fn swap_power(&self) -> f32 {
        if self.charmed_by(Slot::Ring, Effect::SharpSwap) {
            SHARP_SWAP
        } else {
            1.0
        }
    }

    /// O Fôlego de Aço devolve na hora da defesa, para já valer em outro golpe do mesmo passo.
    pub(crate) fn steel_breath(&mut self, events: &mut Vec<Event>) {
        let effect = Effect::SteelBreath;
        if !self.charmed_by(Slot::Ring, effect) || self.charmed.steel_breath > 0 {
            return;
        }
        self.charmed.steel_breath = ticks(WAIT_S);
        self.stamina = (self.stamina + STEEL_BREATH).min(self.max_stamina);
        events.push(Event::Relic {
            effect,
            pos: self.pos,
        });
    }

    /// O que a Casca Grossa deixa passar de um golpe que tira `amount`. O golpe amaciado a gasta;
    /// qualquer outro que tire vida a arma.
    pub(crate) fn thick_hide(&mut self, amount: f32, events: &mut Vec<Event>) -> f32 {
        let effect = Effect::ThickHide;
        if !self.charmed_by(Slot::Amulet, effect) || amount <= 0.0 {
            return amount;
        }
        if self.charmed.hide > 0 {
            self.charmed.hide = 0;
            events.push(Event::Relic {
                effect,
                pos: self.pos,
            });
            return amount * THICK_HIDE;
        }
        // Um passo a mais, porque a conta desce antes do golpe: vale até os três segundos completos.
        self.charmed.hide = ticks(WAIT_S) + 1;
        self.charmed.hide_of = self.worn[Slot::Amulet as usize];
        amount
    }

    /// Segura um golpe que derrubaria, uma vez por descanso. Devolve se segurou.
    pub(crate) fn second_chance(&mut self, events: &mut Vec<Event>) -> bool {
        let effect = Effect::SecondChance;
        if !self.charmed_by(Slot::Amulet, effect) || self.charmed.spent {
            return false;
        }
        self.charmed.spent = true;
        events.push(Event::Relic {
            effect,
            pos: self.pos,
        });
        true
    }
}

impl World {
    /// O anel, o amuleto e o conjunto do Sangue respondem ao que aconteceu neste passo. Vem antes
    /// dos efeitos das espadas, que consomem a marca da postura quebrada.
    pub(crate) fn charms_react(&mut self, events: &mut Vec<Event>) {
        if self.player.bonus.feast {
            self.feast_on_broken_bosses();
        }
        if !self.player.alive() {
            return;
        }
        let pos = self.player.pos;
        let crit = |e: &Event| matches!(e, Event::Hit { crit: true, .. });
        let dodged = |e: &Event| matches!(e, Event::PerfectDodge { .. });
        let effect = Effect::RedDrop;
        if self.player.charmed_by(Slot::Ring, effect)
            && self.player.charmed.red_drop == 0
            && events.iter().any(crit)
        {
            self.player.charmed.red_drop = ticks(WAIT_S);
            events.push(Event::Relic { effect, pos });
            self.player.heal(self.player.max_hp * RED_DROP, events);
        }
        let effect = Effect::LiveStep;
        if self.player.charmed_by(Slot::Amulet, effect)
            && self.player.charmed.live_step == 0
            && events.iter().any(dodged)
        {
            self.player.charmed.live_step = ticks(WAIT_S);
            events.push(Event::Relic { effect, pos });
            self.player.heal(self.player.max_hp * LIVE_STEP, events);
        }
    }

    /// Chefes não deixam gotas ao apanhar: com o conjunto do Sangue, quebrar a postura solta uma.
    fn feast_on_broken_bosses(&mut self) {
        let from = self.player.pos;
        let broken = self.enemies.iter().filter(|e| e.broke && e.kind.boss());
        // Do lado do jogador, para não cair dentro de uma parede.
        let spots: Vec<Vec2> = broken
            .map(|e| e.pos + (from - e.pos).normalized() * (self.data.foe(e).size + 4.0))
            .collect();
        for at in spots {
            self.let_fall(Prize::Orb, at);
        }
    }
}
