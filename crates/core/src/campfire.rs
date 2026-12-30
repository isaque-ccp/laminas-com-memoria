//! As fogueiras como checkpoints: acendem quando o jogador chega perto, dizem onde ele acorda e
//! levam umas às outras. A da vila leva a todas; as outras, só às do mesmo mundo e à da vila.

use crate::lands::Place;
use crate::map::{Marker, TILE};
use crate::math::vec2;
use crate::world::{Event, World};

/// Quantas fogueiras o jogo pode ter.
pub const FIRES: u8 = 26;
/// Chegar a esta distância acende a fogueira.
const WARMTH: f32 = 3.5 * TILE;

impl World {
    /// Se o jogador já esteve nesta fogueira.
    pub fn fire_lit(&self, n: u8) -> bool {
        self.fires.contains(&n)
    }

    pub(crate) fn light(&mut self, n: u8) -> bool {
        let new = !self.fire_lit(n);
        if new {
            self.fires.push(n);
            self.fires.sort_unstable();
        }
        new
    }

    /// As fogueiras de um jogo salvo. Um de antes não tem a lista: valem as que já apareceram na tela.
    pub(crate) fn recall_fires(&mut self, saved: Option<Vec<u8>>) {
        for n in 0..FIRES {
            let Some(place) = self.fire_place(n) else { continue };
            let lit = match &saved {
                Some(list) => list.contains(&n),
                None => self.fire_seen(place, n),
            };
            if lit || n == self.last_campfire {
                self.light(n);
            }
        }
    }

    fn fire_seen(&self, place: Place, n: u8) -> bool {
        let map = if place == self.place { Some(&self.map) } else { self.lands.map(place) };
        let at = map.and_then(|map| map.first(Marker::Campfire(n)));
        at.zip(self.seen_of(place)).is_some_and(|(at, seen)| seen.at(at))
    }

    /// Acende a fogueira por perto, e é nela que o jogador acorda se cair.
    pub(crate) fn warm_up(&mut self, events: &mut Vec<Event>) {
        let from = self.player.pos;
        let near = self.map.markers().iter().find_map(|(marker, at)| match marker {
            Marker::Campfire(n) if (*at - from).length() < WARMTH => Some((*n, *at)),
            _ => None,
        });
        let Some((n, at)) = near else { return };
        // Uma fogueira do outro lado de um muro não conta.
        if !self.fire_lit(n) && !self.map.reachable(from, at) {
            return;
        }
        self.last_campfire = n;
        if self.light(n) {
            events.push(Event::FireLit(n));
        }
    }

    /// Em que mundo fica esta fogueira.
    pub fn fire_world(&self, n: u8) -> Option<Place> {
        self.fire_place(n).map(Place::world)
    }

    /// Nas áreas só a fogueira da entrada recebe viajantes.
    fn destination(&self, n: u8) -> Option<Place> {
        let place = self.fire_place(n)?;
        place.fires().is_none_or(|[entry, _]| entry == n).then_some(place)
    }

    /// Para que fogueiras acesas dá para viajar daqui, mundo por mundo, com a do castelo por último: da
    /// vila, para todas; das outras, para a vila e as do mesmo mundo. Vazio longe de uma fogueira ou no meio de uma provação.
    pub fn fire_trips(&self) -> Vec<u8> {
        let Some(Marker::Campfire(here)) = self.nearby() else {
            return Vec::new();
        };
        if self.arena_locked || self.trial.is_some() || !self.player.alive() {
            return Vec::new();
        }
        let world = self.place.world();
        let mut trips: Vec<(Place, u8)> = self
            .fires
            .iter()
            .filter(|&&n| n != here)
            .filter_map(|&n| Some((self.destination(n)?, n)))
            .filter(|(place, _)| {
                [*place, world].contains(&Place::Village) || place.world() == world
            })
            .collect();
        trips.sort_by_key(|(place, n)| {
            let world = Place::WORLDS.iter().position(|p| *p == place.world()).map_or(0, |i| i + 1);
            (world, place.castle(), place.area_level(), *n)
        });
        trips.into_iter().map(|(_, n)| n).collect()
    }

    /// Viaja para outra fogueira, se `fire_trips` a oferece. Todos voltam aos seus lugares.
    pub fn ride(&mut self, to: u8) -> Vec<Event> {
        let mut events = Vec::new();
        if !self.fire_trips().contains(&to) {
            return events;
        }
        self.leave_place(&mut events);
        self.doorstep = None;
        self.last_campfire = to;
        let at = self.wake();
        self.player.arrive(at, vec2(0.0, 1.0));
        self.seen.look(at);
        events.push(Event::Rode(to));
        events
    }

    /// Quantos destinos deste mundo ainda estão apagados.
    pub fn dark_fires(&self) -> usize {
        let world = self.place.world();
        (0..FIRES)
            .filter(|&n| !self.fire_lit(n))
            .filter(|&n| self.destination(n).is_some_and(|place| place.world() == world))
            .count()
    }
}
