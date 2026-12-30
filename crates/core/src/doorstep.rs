//! O checkpoint na porta de cada chefe: quem cai na luta acorda ali, e escolhe se tenta de novo ou
//! se sai do castelo.

use crate::data::EnemyKind;
use crate::lands::Place;
use crate::map::{Map, Marker, TILE, Tile};
use crate::math::{Vec2, vec2};
use crate::world::{Event, World};

/// Chegar a esta distância da porta já marca o checkpoint.
const REACH: f32 = 4.0 * TILE;

impl Map {
    /// O lado de fora do portão da arena, a dois passos dele.
    pub fn doorstep(&self) -> Option<Vec2> {
        let tiles = (0..self.h as i32).flat_map(|y| (0..self.w as i32).map(move |x| (x, y)));
        let gate: Vec<_> = tiles
            .filter(|(x, y)| self.tile(*x, *y) == Tile::Gate)
            .collect();
        let (x, y) = *gate.get(gate.len() / 2)?;
        let gate = vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE;
        let ways = [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)];
        ways.into_iter()
            .map(|(x, y)| gate + vec2(x, y) * (TILE * 2.0))
            .find(|at| !self.solid_at(*at) && !self.in_arena(*at))
    }
}

impl World {
    /// Marca o checkpoint quando o jogador chega à porta de um chefe que ainda não venceu.
    pub(crate) fn reach_doorstep(&mut self, events: &mut Vec<Event>) {
        let waits = |e: &crate::enemy::Enemy| Place::of_boss(e.kind) == Some(self.place);
        if self.doorstep == Some(self.place) || !self.enemies.iter().any(waits) {
            return;
        }
        let near = |door: Vec2| (door - self.player.pos).length() < REACH;
        let open = |door: Vec2| self.map.reachable(self.player.pos, door);
        if self.map.doorstep().is_some_and(|at| near(at) && open(at)) {
            self.doorstep = Some(self.place);
            events.push(Event::Checkpoint);
        }
    }

    /// O chefe que espera atrás da porta onde o jogador acordou.
    pub fn boss_ahead(&self) -> Option<EnemyKind> {
        let here = self.doorstep.filter(|place| *place == self.place)?;
        let mut bosses = Marker::ARENAS.into_iter().map(|(_, boss)| boss);
        bosses.find(|boss| Place::of_boss(*boss) == Some(here))
    }

    /// Desiste do chefe por enquanto: volta para fora do castelo, e a fogueira mais próxima dele
    /// passa a ser a do descanso. Os guardas vencidos continuam vencidos.
    pub fn leave_castle(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        self.doorstep = None;
        let to = self.place.outside();
        if self.map.first(Marker::Exit(to)).is_some() {
            self.travel(to, &mut events);
            let from = self.player.pos;
            let fires = self.map.markers().iter().filter_map(|(m, at)| match m {
                // Sem contar as que ficam atrás de um portão fechado.
                Marker::Campfire(n) if self.map.reachable(from, *at + vec2(0.0, TILE)) => {
                    Some((*n, (*at - from).length()))
                }
                _ => None,
            });
            if let Some((n, _)) = fires.min_by(|a, b| a.1.total_cmp(&b.1)) {
                self.last_campfire = n;
                self.light(n);
            }
        }
        events
    }
}
