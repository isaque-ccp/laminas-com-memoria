//! As hordas: em cada mundo, quatro bandos de inimigos fracos, fora da trilha, que voltam sozinhos.

use crate::data::EnemyKind::{self, *};
use crate::blades::{pick_blade, rarity_of};
use crate::enemy::{EnemyState, LOSES_SIGHT, Member};
use crate::gear::Family;
use crate::lands::Place;
use crate::loot::{CharmKind, Prize, Rarity};
use crate::map::{Marker, TILE, Tile, tile_of};
use crate::math::{Vec2, ticks, vec2};
use crate::orb::OrbKind;
use crate::wardrobe::draw_wear;
use crate::workshop::Item;
use crate::world::{Event, World};

pub const HORDE_S: f32 = 90.0;
pub const SPREAD: f32 = 90.0;
pub(crate) const SMALL_LOOT: f32 = 0.30;

/// Quem anda no bando `n` deste mundo. O líder, quando há um, é do primeiro tipo.
pub fn band(place: Place, n: u8) -> &'static [(EnemyKind, usize)] {
    match (place, n) {
        (Place::Forest, 0) => &[(Slime, 12)],
        (Place::Forest, 1) => &[(Slime, 8), (Wolf, 4)],
        (Place::Forest, 2) => &[(Wolf, 9)],
        (Place::Forest, 3) => &[(Skeleton, 4), (Wolf, 6)],
        (Place::Ruins, 0) => &[(Skeleton, 7), (Wolf, 3)],
        (Place::Ruins, 1) => &[(Skeleton, 8), (Wolf, 5)],
        (Place::Ruins, 2) => &[(Guard, 5), (Wolf, 4)],
        (Place::Ruins, 3) => &[(Guard, 5), (Skeleton, 4), (Wolf, 4)],
        (Place::Crimson, 0) => &[(Leech, 10)],
        (Place::Crimson, 1) => &[(Leech, 14)],
        (Place::Crimson, 2) => &[(Leech, 9), (Acolyte, 3)],
        (Place::Crimson, 3) => &[(Acolyte, 4), (Leech, 9)],
        (Place::Swamp, 0) => &[(Toad, 9)],
        (Place::Swamp, 1) => &[(Viper, 10)],
        (Place::Swamp, 2) => &[(Viper, 7), (Toad, 6)],
        (Place::Swamp, 3) => &[(Scaled, 8), (Viper, 3)],
        _ => &[],
    }
}

impl World {
    pub fn call_horde(&mut self, n: u8, leader: Option<bool>) {
        let Some(at) = self.map.first(Marker::Horde(n)) else { return };
        let kinds = band(self.place, n);
        let Some(&(first, _)) = kinds.first() else { return };
        self.enemies.retain(|e| e.horde.is_none_or(|m| m.spot != n));
        self.horde_wait[n as usize] = Some(0);
        let leader = leader.unwrap_or_else(|| self.horde_luck.below(4) == 0);
        let radius = (SPREAD / TILE) as i32;
        let mut spots = Vec::new();
        for y in -radius..=radius {
            for x in -radius..=radius {
                let offset = vec2(x as f32, y as f32) * TILE;
                if offset.length() <= SPREAD {
                    spots.push(at + offset);
                }
            }
        }
        let small = kinds.iter()
            .flat_map(|&(kind, count)| std::iter::repeat_n((kind, false), count));
        let members = leader.then_some((first, true)).into_iter().chain(small);
        let ground = self.map.flood(at);
        let trail = self.trail_near(at);
        for i in (1..spots.len()).rev() {
            spots.swap(i, self.horde_luck.below(i + 1));
        }
        let mut taken = Vec::new();
        for (kind, leader) in members {
            let def = if leader { self.data.leader(kind) } else { self.data.small(kind) };
            let (hp, posture) = (def.hp, def.posture);
            let fits = |&p: &Vec2| {
                self.fits_on(&ground, p, def.size, true)
                    // Nem atrás de uma parede, nem onde já veria quem só passa pela trilha.
                    && self.map.passable(at, p)
                    && !trail.iter().any(|&t| (t - p).length() <= def.sight && self.map.clear(p, t))
                    && taken.iter().all(|&(other, size)| (p - other).length() >= def.size + size)
            };
            let Some(i) = spots.iter().position(fits) else { continue };
            let pos = spots.swap_remove(i);
            taken.push((pos, def.size));
            self.spawn(kind, pos);
            let enemy = self.enemies.last_mut().unwrap();
            enemy.horde = Some(Member { spot: n, leader });
            enemy.hp = hp;
            enemy.posture = posture;
        }
    }

    /// Os blocos da trilha, e a pedra da provação, que alguém de um bando em `at` poderia ver.
    fn trail_near(&self, at: Vec2) -> Vec<Vec2> {
        const REACH: i32 = 16;
        let (cx, cy) = tile_of(at);
        let blocks = (cy - REACH..=cy + REACH).flat_map(|y| (cx - REACH..=cx + REACH).map(move |x| (x, y)));
        blocks
            .filter(|&(x, y)| self.map.tile(x, y) == Tile::Path)
            .map(|(x, y)| vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE)
            .chain(self.map.first(Marker::Stone))
            .collect()
    }

    /// Que bandos têm alguém de olho no jogador.
    pub(crate) fn alerted_bands(&self) -> [bool; Marker::HORDES] {
        let mut alerted = [false; Marker::HORDES];
        if self.player.alive() {
            for enemy in &self.enemies {
                let Some(member) = enemy.horde else { continue };
                let seen = &mut alerted[member.spot as usize];
                if *seen || enemy.hp <= 0.0 || enemy.frozen() {
                    continue;
                }
                let sight = self.data.foe(enemy).sight;
                let gap = (enemy.pos - self.player.pos).length();
                let hunting = !matches!(enemy.state, EnemyState::Idle | EnemyState::Return { .. });
                // Quem já persegue mantém o bando atrás dele, mesmo depois que o da frente cai.
                *seen = hunting && gap <= sight * LOSES_SIGHT
                    || gap <= sight && self.map.clear(enemy.pos, self.player.pos);
            }
        }
        alerted
    }

    pub(crate) fn watch_hordes(&mut self) {
        if !self.player.alive() || self.trial.is_some() || self.arena_locked {
            return;
        }
        // Os que caíram neste passo ainda estão na lista. O primeiro passo de espera é o próximo.
        let mut present = [false; Marker::HORDES];
        for member in self.enemies.iter().filter_map(|e| e.horde) {
            present[member.spot as usize] = true;
        }
        for (i, here) in present.into_iter().enumerate() {
            let Some(wait) = &mut self.horde_wait[i] else { continue };
            if here { continue }
            *wait = (*wait + 1).min(ticks(HORDE_S));
            if *wait == ticks(HORDE_S) && let Some(at) = self.map.first(Marker::Horde(i as u8)) {
                // Nas bordas, a câmera pode mostrar uma tela inteira para um lado só.
                let gap = self.player.pos - at;
                if gap.x.abs() > 320.0 + SPREAD || gap.y.abs() > 180.0 + SPREAD {
                    self.call_horde(i as u8, None);
                }
            }
        }
    }

    pub(crate) fn leader_prizes(&mut self, at: Vec2, events: &mut Vec<Event>) {
        let realm = self.place.realm();
        let rarity = rarity_of(0.40, 0.05, &mut self.luck).max(Rarity::Rare);
        let rarity = self.lucky_grade(rarity, self.fortune(), events);
        let gear = match self.luck.below(100) {
            0..35 => {
                let weapons = self.droppable();
                let id = pick_blade(&self.data, self.player.class, &weapons, &mut self.luck)
                    .expect("as armas do viajante caem em todo lugar");
                self.roll_fallen(id, rarity)
            }
            35..80 => {
                let item = draw_wear(realm, &mut self.luck);
                self.roll_gear(item, rarity)
            }
            _ => {
                let charms: Vec<_> = match realm {
                    Some(r) => CharmKind::of(r).collect(),
                    None => CharmKind::ALL.to_vec(),
                };
                let kind = charms[self.luck.below(charms.len())];
                self.roll_gear(Item::Amulet(kind), rarity)
            }
        };
        self.let_fall(Prize::Gear(gear), at);
        self.let_fall(Prize::Orb, at + vec2(0.0, 5.0));
        let orb = OrbKind::simple(&mut self.orb_luck);
        self.let_fall(Prize::Craft(orb), at + vec2(-9.0, 0.0));
        if self.orb_luck.below(2) == 0 {
            let essence = OrbKind::Essence(Family::of(realm));
            self.let_fall(Prize::Craft(essence), at + vec2(9.0, 6.0));
        }
    }
}
