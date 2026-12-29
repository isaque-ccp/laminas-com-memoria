//! Os covis: em cada mundo, três esconderijos com um campeão que guarda um baú. Descansar traz os
//! dois de volta.

use crate::blades::{themed_blade, rarity_of};
use crate::data::EnemyKind;
use crate::enemy::Enemy;
use crate::gear::Family;
use crate::lands::Place;
use crate::loot::{CharmKind, Prize};
use crate::map::Marker;
use crate::math::{Vec2, vec2};
use crate::orb::OrbKind;
use crate::wardrobe::draw_wear;
use crate::workshop::Item;
use crate::world::{Event, World};

/// As chances de cada peça de um baú de covil: rara ou épica, e lendária ou melhor.
const RARE: f32 = 0.40;
const LEGENDARY: f32 = 0.05;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Den {
    /// O campeão está de pé, e o baú, trancado.
    #[default]
    Guarded,
    Open,
    Looted,
}

impl World {
    /// Devolve cada campeão ao covil dele e tranca os baús.
    pub(crate) fn fill_dens(&mut self) {
        self.dens = Default::default();
        for (marker, at) in self.map.markers().to_vec() {
            if let Marker::Champion(kind) = marker
                && let Some(den) = self.map.den_near(at)
            {
                self.spawn_champion(kind, at, den);
            }
        }
    }

    pub fn spawn_champion(&mut self, kind: EnemyKind, pos: Vec2, den: u8) {
        let id = self.spawn(kind, pos);
        if let Some(foe) = self.enemies.iter_mut().find(|e| e.id == id) {
            foe.crown(self.data.champion(kind), den);
        }
    }

    pub fn den(&self, n: u8) -> Den {
        self.dens[usize::from(n)]
    }

    /// Destranca o baú que este campeão guardava.
    pub(crate) fn unlock_den(&mut self, champion: &Enemy, events: &mut Vec<Event>) {
        let Some(n) = champion.den else { return };
        self.dens[usize::from(n)] = Den::Open;
        self.den_levels[usize::from(n)] = self.data.foe(champion).level;
        self.let_fall(Prize::Orb, champion.pos + vec2(0.0, 5.0));
        events.push(Event::DenOpened);
    }

    pub(crate) fn open_den(&mut self, n: u8, events: &mut Vec<Event>) {
        match self.den(n) {
            Den::Guarded => events.push(Event::DenClosed),
            Den::Looted => {}
            Den::Open => {
                self.dens[usize::from(n)] = Den::Looted;
                match self.place {
                    Place::Forest => self.flags.embers[0] = true,
                    Place::Crimson => self.flags.embers[1] = true,
                    Place::Swamp => self.flags.embers[2] = true,
                    _ => {}
                }
                if let Some(at) = self.map.first(Marker::Den(n)) {
                    self.den_prizes(at, self.den_levels[usize::from(n)], events);
                }
                events.push(Event::DenLooted);
            }
        }
    }

    /// Uma arma, um amuleto e uma peça de vestir, todos do nível do campeão.
    fn den_prizes(&mut self, at: Vec2, level: u32, events: &mut Vec<Event>) {
        let fortune = self.fortune();
        {
            let (id, origin) = themed_blade(&self.data, &self.player, self.flags.chests, &mut self.luck);
            let rarity = rarity_of(RARE, LEGENDARY, &mut self.luck);
            let rarity = self.lucky_grade(rarity, fortune, events);
            let gear = self.roll_at(Item::Weapon(id), rarity, origin, level);
            self.let_fall(Prize::Gear(gear), at + vec2(-9.0, 15.0));
        }
        let kind = CharmKind::draw(&mut self.luck);
        let rarity = rarity_of(RARE, LEGENDARY, &mut self.luck);
        let rarity = self.lucky_grade(rarity, fortune, events);
        let gear = self.roll_at(Item::Amulet(kind), rarity, None, level);
        self.let_fall(Prize::Gear(gear), at + vec2(9.0, 15.0));

        let item = draw_wear(&mut self.luck);
        let rarity = rarity_of(RARE, LEGENDARY, &mut self.luck);
        let rarity = self.lucky_grade(rarity, fortune, events);
        let gear = self.roll_at(item, rarity, None, level);
        self.let_fall(Prize::Gear(gear), at + vec2(0.0, 22.0));
        for x in [-12.0, 12.0] {
            let orb = OrbKind::simple(&mut self.orb_luck);
            self.let_fall(Prize::Craft(orb), at + vec2(x, 5.0));
        }
        let essence = OrbKind::Essence(Family::draw(&mut self.orb_luck));
        self.let_fall(Prize::Craft(essence), at + vec2(0.0, 10.0));
    }
}
