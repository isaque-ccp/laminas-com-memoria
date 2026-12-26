//! As ascendências do Ronin, do Cavaleiro e do Berserker.

use crate::ascent::{DEPTH, Deed::{self, *}};
use crate::data::{GameData, SwordId};
use crate::enemy::{Enemy, EntityId};
use crate::gear::AffixKind;
use crate::loot::Bonus;
use crate::math::{Vec2, ticks};
use crate::player::{Action, Move, Player};
use crate::progress::{MAX_IMPACTS, MAX_STREAK};
use crate::stats::{Sheet, Source};
use crate::strike::{Blow, wound};
use crate::tree::Pillar;
use crate::world::{Echo, Event, World};

#[derive(Clone, Debug, Default)]
pub(crate) struct DeedsA {
    swap: u32,
    stone: u32,
    pub spent: bool,
    // Só depois de percorrer os alvos podemos ferir os vizinhos sem mudar o golpe em curso.
    quakes: Vec<Quake>,
    thorns: Vec<(EntityId, SwordId, i32)>,
}

#[derive(Clone, Debug)]
struct Quake {
    at: Vec2,
    target: EntityId,
    sword: SwordId,
    amount: i32,
}

/// O que ainda depende do alvo quando o golpe já saiu da mão.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeedHit {
    first_cut: bool,
    bone_breaker: bool,
    earthquake: bool,
    pub transition: bool,
}

impl Deed {
    pub(crate) fn add_stats_a(self, depth: u8, sheet: &mut Sheet) {
        if depth == DEPTH && self == Feast {
            sheet.add(AffixKind::Thirst, 0.06);
        }
    }
}

impl Bonus {
    pub(crate) fn deed_hit(&self, mv: Move) -> DeedHit {
        DeedHit {
            first_cut: self.deed(FirstCut) && !self.pillar(Pillar::SureBlow),
            bone_breaker: self.deed(BoneBreaker),
            earthquake: self.deed(Earthquake),
            transition: mv == Move::Transition,
        }
    }

    pub(crate) fn counter_power(&self, mv: Move) -> f32 {
        if mv == Move::Counter && self.deed(Riposte) { 1.4 } else { 1.0 }
    }

    pub(crate) fn giant(&self) -> f32 {
        if self.deed(Giant) { 1.1 } else { 1.0 }
    }

    pub(crate) fn giant_stat(&self, amount: f32) -> f32 {
        if self.deed(Giant) { (1.0 + amount) * self.giant() - 1.0 } else { amount }
    }

    pub(crate) fn fury_threshold(&self) -> f32 {
        if self.deed(RedFury) { 0.5 } else { 0.8 }
    }
}

impl Blow {
    pub(crate) fn aim_deeds_a(&mut self, enemy: &Enemy) {
        if self.deeds_a.first_cut && !enemy.was_struck {
            self.damage.crit = true;
        }
        if self.deeds_a.bone_breaker && enemy.stunned() {
            self.damage.class_mult *= 1.25;
        }
    }
}

impl Player {
    pub(crate) fn streak_limit(&self) -> u8 {
        if self.deed(EndlessBlade) { 15 } else { MAX_STREAK }
    }

    fn impact_limit(&self) -> u8 {
        if self.deed(HeldWeight) { 5 } else { MAX_IMPACTS }
    }

    pub(crate) fn gain_impact(&mut self) {
        self.impacts = (self.impacts + 1).min(self.impact_limit());
    }

    pub(crate) fn deeds_a_changed(&mut self) {
        self.streak = self.streak.min(self.streak_limit());
        self.impacts = self.impacts.min(self.impact_limit());
        if !self.deed(LiveSwap) {
            self.deeds_a.swap = 0;
        }
        if !self.deed(LivingStone) {
            self.deeds_a.stone = 0;
        }
    }

    pub(crate) fn tick_deeds_a(&mut self) {
        self.deeds_a.swap = self.deeds_a.swap.saturating_sub(1);
        self.deeds_a.stone = self.deeds_a.stone.saturating_sub(1);
    }

    pub(crate) fn swap_deeds_a(&mut self) {
        if self.deed(LiveSwap) {
            self.deeds_a.swap = ticks(4.0);
        }
    }

    /// Devolver a notável pode cortar a sequência ou mudar o limite da fúria no meio do golpe.
    pub(crate) fn saved_class_power(&self) -> Option<f32> {
        (self.deed(EndlessBlade) || self.deed(RedFury)).then(|| self.class_mult(false))
    }

    pub(crate) fn deed_power(&self) -> f32 {
        if self.deed(Calm) && self.streak == self.streak_limit() {
            1.1
        } else if self.deeds_a.swap > 0
            || self.deed(Judgment) && self.max_ward > 0.0 && self.ward == self.max_ward
        {
            1.2
        } else {
            1.0
        }
    }

    pub(crate) fn lose_streak(&mut self) {
        self.streak = if self.deed(FirmStep) { self.streak / 2 } else { 0 };
    }

    pub(crate) fn riposte(&mut self) {
        if self.deed(Riposte) {
            self.stamina = (self.stamina + 15.0).min(self.max_stamina);
        }
    }

    pub(crate) fn passing_cut(&mut self, transition: bool) {
        if transition && self.deed(PassingCut) {
            self.gain_mana(12.0);
        }
    }

    /// Para comparar a arma guardada como se estivesse na mão, a outra passa a ser a guardada.
    pub(crate) fn two_memories(
        &self,
        sword: Option<SwordId>,
        mut add: impl FnMut(Source, AffixKind, f32),
    ) {
        if !self.deed(TwoMemories) {
            return;
        }
        let other = 1 - self.active;
        let slot = if sword == self.equipped[other] { self.active } else { other };
        let Some(id) = self.equipped[slot].filter(|&id| Some(id) != sword) else { return };
        if let Some(gear) = self.gear_of(id) {
            for a in &gear.affixes {
                add(Source::Affix(gear.id), a.kind, a.amount() * 0.5);
            }
        }
    }

    pub(crate) fn block_cost(&self) -> f32 {
        crate::player::BLOCK_COST * if self.deed(ShutDoor) { 0.5 } else { 1.0 }
    }

    pub(crate) fn on_block(&mut self, attacker: EntityId, data: &GameData) {
        if self.deed(SteelThorns)
            && let Some(sword) = self.sword()
            && let Some(light) = self.light_hit(data)
        {
            self.deeds_a.thorns.push((attacker, sword, (light as f32 * 0.6).round() as i32));
        }
    }

    pub(crate) fn on_parry(&mut self) {
        if self.deed(LivingStone) {
            self.deeds_a.stone = ticks(3.0) + 1;
        }
        self.returning_light();
    }

    pub(crate) fn stone_guard(&self, amount: f32) -> f32 {
        if self.deeds_a.stone > 0 { amount * 0.75 } else { amount }
    }

    pub(crate) fn returning_light(&mut self) {
        if self.deed(ReturningLight) && self.alive() {
            self.ward = (self.ward + self.max_ward * 0.08).min(self.max_ward);
        }
    }

    pub(crate) fn ward_delay(&self) -> u32 {
        let wait = ticks(crate::ward::WARD_WAIT_S);
        if self.deed(Vigil) { wait / 2 } else { wait }
    }

    pub(crate) fn mantle(&self, life: f32) -> f32 {
        if self.deed(Mantle) { life * 0.1 } else { 0.0 }
    }

    pub(crate) fn heal_on_kill(&mut self, enemy: &Enemy, events: &mut Vec<Event>) {
        if !enemy.fell_to_deed {
            let share = self.stat(AffixKind::Thirst) * self.max_hp;
            self.heal(self.bonus.thirst + share, events);
        }
    }

    pub(crate) fn open_wound(&self, life: f32) -> f32 {
        if self.deed(OpenWound) && self.hp < self.max_hp * 0.5 { life * 2.0 } else { life }
    }

    pub(crate) fn not_today(&mut self, events: &mut Vec<Event>) -> bool {
        if !self.deed(NotToday) || self.deeds_a.spent {
            return false;
        }
        self.deeds_a.spent = true;
        self.safe = ticks(2.0);
        events.push(Event::NotToday { pos: self.pos });
        true
    }

    pub(crate) fn unshakable(&self) -> bool {
        match &self.action {
            Action::Charge { .. } => self.deed(Unshakable),
            Action::Attack(a) if a.heavy() => a.outfit.as_ref().is_some_and(|o| o.bonus.deed(Unshakable)),
            _ => false,
        }
    }

    pub(crate) fn landed_deeds_a(&mut self, blow: &Blow, enemy: &mut Enemy, at: Vec2, damage: i32) {
        enemy.was_struck = true;
        if blow.heavy && blow.deeds_a.earthquake {
            self.deeds_a.quakes.push(Quake {
                at,
                target: enemy.id,
                sword: blow.sword,
                amount: (damage as f32 * 0.4).round().max(1.0) as i32,
            });
        }
    }
}

/// A queda ainda dá experiência, saque e cargas de frasco, mas não cura.
fn secondary_hit(enemy: &mut Enemy, amount: i32, sword: SwordId, events: &mut Vec<Event>) {
    if enemy.hp > 0.0 && !enemy.airborne() {
        wound(enemy, (amount, sword), Echo::Relic, events);
        enemy.fell_to_deed = enemy.hp <= 0.0;
    }
}

impl World {
    pub(crate) fn quakes(&mut self, events: &mut Vec<Event>) {
        const RADIUS: f32 = 40.0;
        for quake in self.player.deeds_a.quakes.drain(..) {
            events.push(Event::Blast { pos: quake.at, radius: RADIUS });
            for enemy in &mut self.enemies {
                if enemy.id != quake.target
                    && (enemy.pos - quake.at).length() <= RADIUS
                    && self.map.clear(quake.at, enemy.pos)
                {
                    secondary_hit(enemy, quake.amount, quake.sword, events);
                }
            }
        }
    }

    pub(crate) fn steel_thorns(&mut self, events: &mut Vec<Event>) {
        for (id, sword, amount) in self.player.deeds_a.thorns.drain(..) {
            if let Some(enemy) = self.enemies.iter_mut().find(|e| e.id == id)
                && self.map.clear(self.player.pos, enemy.pos)
            {
                secondary_hit(enemy, amount, sword, events);
            }
        }
    }
}
