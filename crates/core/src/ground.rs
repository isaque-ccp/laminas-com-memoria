//! A coleta: o que está no chão, o que E alcança e as peças que ficam salvas.

use crate::input::Input;
use crate::lands::Place;
use crate::loot::{Drop, ORB_STEPS, Prize};
use crate::map::Marker;
use crate::math::Vec2;
use crate::player::Action;
use crate::workshop::Item;
use crate::world::{Event, INTERACT_REACH, World};

/// Passos até o jogador poder pegar o que acabou de cair.
const POP: u32 = 22;
/// A idade de uma peça que volta do jogo salvo: já caiu há muito tempo.
const SETTLED: u32 = 1000;
const PULL_REACH: f32 = 42.0;
const PULL_SPEED: f32 = 2.6;
const PICK_REACH: f32 = 9.0;
/// Passos segurando E para reciclar uma peça.
pub const RECYCLE_HOLD: u32 = 30;

/// O que E usa agora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Marker(Marker),
    Drop(u32),
}

/// Um toque em uma peça que ainda não soltou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picking {
    pub drop: u32,
    pub held: u32,
}

impl World {
    pub fn let_fall(&mut self, prize: Prize, pos: Vec2) {
        self.leave(prize, pos, false);
    }

    /// `kept` marca a peça que vai para o jogo salvo, porque quem a deixou não volta logo.
    pub(crate) fn leave(&mut self, prize: Prize, pos: Vec2, kept: bool) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.drops.push(Drop {
            id,
            pos,
            prize,
            age: 0,
            kept,
        });
    }

    /// Devolve ao chão de um lugar uma peça do jogo salvo.
    pub(crate) fn lay_back(&mut self, place: Place, pos: Vec2, prize: Prize) {
        let id = self.next_drop;
        self.next_drop += 1;
        let drop = Drop {
            id,
            pos,
            prize,
            age: SETTLED,
            kept: true,
        };
        if place == self.place {
            self.drops.push(drop);
        } else if let Some(land) = self.lands.0.get_mut(place as usize) {
            land.drops.push(drop);
        }
    }

    /// As peças que o jogo salvo guarda, de todos os lugares.
    pub(crate) fn kept_drops(&self) -> impl Iterator<Item = (Place, &Drop)> {
        Place::ALL.into_iter().flat_map(|place| {
            let drops = if place == self.place {
                Some(&self.drops)
            } else {
                self.lands.get(place).map(|land| &land.drops)
            };
            let kept = drops.into_iter().flatten().filter(|drop| drop.kept);
            kept.map(move |drop| (place, drop))
        })
    }

    /// Se dá para tocar nesta peça agora.
    fn reaches(&self, drop: &Drop) -> bool {
        let near = (drop.pos - self.player.pos).length() <= INTERACT_REACH;
        drop.prize != Prize::Orb && drop.age > POP && near
    }

    /// A coisa mais próxima que E alcança. No empate, a peça.
    pub fn focus(&self) -> Option<Focus> {
        let from = self.player.pos;
        let pieces = self.drops.iter().filter(|drop| self.reaches(drop));
        let piece = pieces
            .map(|drop| (drop.id, (drop.pos - from).length()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let marker = self.nearest_marker();
        match piece {
            Some((id, near)) if marker.is_none_or(|(_, far)| near <= far) => Some(Focus::Drop(id)),
            _ => marker.map(|(marker, _)| Focus::Marker(marker)),
        }
    }

    /// Uma arma que o jogador nunca teve não pode ser reciclada do chão.
    pub fn can_scrap(&self, drop: &Drop) -> bool {
        match &drop.prize {
            Prize::Orb => false,
            Prize::Charm(_) => true,
            Prize::Blade(gear) => match gear.item {
                Item::Weapon(id) => self.player.owned.contains(&id),
                Item::Amulet(_) => true,
                Item::Wear(..) => false,
            },
        }
    }

    /// O que o botão E faz neste passo.
    pub(crate) fn use_hands(&mut self, input: &Input, events: &mut Vec<Event>) {
        if let Some(picking) = self.picking {
            self.keep_picking(picking, input, events);
            return;
        }
        // Só um toque novo começa: chegar já segurando não pega nem recicla.
        if !input.interact || self.player.action != Action::Free {
            return;
        }
        match self.focus() {
            Some(Focus::Drop(drop)) if input.interact_held => {
                self.picking = Some(Picking { drop, held: 1 });
            }
            // O toque que já soltou no mesmo passo pega na hora.
            Some(Focus::Drop(drop)) => self.pick_up(drop, events),
            Some(Focus::Marker(marker)) => self.interact(Some(marker), events),
            None => self.interact(None, events),
        }
    }

    fn keep_picking(&mut self, picking: Picking, input: &Input, events: &mut Vec<Event>) {
        self.picking = None;
        let piece = self.drops.iter().find(|drop| drop.id == picking.drop);
        let Some(piece) = piece.filter(|drop| self.reaches(drop)) else {
            return;
        };
        if self.player.action != Action::Free || !self.player.alive() {
            return;
        }
        if !input.interact_held {
            self.pick_up(picking.drop, events);
            return;
        }
        let held = (picking.held + 1).min(RECYCLE_HOLD);
        if held == RECYCLE_HOLD && self.can_scrap(piece) {
            self.scrap(picking.drop, events);
        } else {
            self.picking = Some(Picking { held, ..picking });
        }
    }

    fn take_drop(&mut self, id: u32) -> Option<Drop> {
        let at = self.drops.iter().position(|drop| drop.id == id)?;
        Some(self.drops.remove(at))
    }

    fn pick_up(&mut self, id: u32, events: &mut Vec<Event>) {
        match self.take_drop(id).map(|drop| drop.prize) {
            Some(Prize::Charm(charm)) => self.collect(charm, events),
            Some(Prize::Blade(gear)) => self.collect_gear(gear, events),
            Some(Prize::Orb) | None => {}
        }
    }

    fn scrap(&mut self, id: u32, events: &mut Vec<Event>) {
        let Some(drop) = self.take_drop(id) else {
            return;
        };
        let Some((_, rarity)) = drop.prize.equipment() else {
            return;
        };
        let fragments = rarity.value();
        let purse = &mut self.player.workshop.fragments;
        *purse = purse.saturating_add(fragments);
        events.push(Event::Scrapped {
            fragments,
            pos: drop.pos,
        });
    }

    /// Passa o tempo no chão. Só as gotas de vida vão sozinhas até o jogador.
    pub(crate) fn gather(&mut self, events: &mut Vec<Event>) {
        let (at, alive) = (self.player.pos, self.player.alive());
        let hurt = self.player.hp < self.player.max_hp;
        let mut orbs = 0;
        self.drops.retain_mut(|drop| {
            drop.age += 1;
            if drop.age == 1
                && let Some((item, rarity)) = drop.prize.equipment()
            {
                events.push(Event::Dropped {
                    item,
                    rarity,
                    pos: drop.pos,
                    kept: drop.kept,
                });
            }
            if drop.prize != Prize::Orb {
                return true;
            }
            // Com a vida cheia, a gota fica no chão para depois.
            if alive && drop.age > POP && hurt {
                let way = at - drop.pos;
                if way.length() <= PICK_REACH {
                    orbs += 1;
                    return false;
                }
                if way.length() <= PULL_REACH {
                    drop.pos += way.normalized() * PULL_SPEED;
                }
            }
            drop.age < ORB_STEPS
        });
        for _ in 0..orbs {
            let amount = self.player.max_hp * self.data.loot.orb_heal;
            self.player.heal(amount, events);
        }
    }
}
