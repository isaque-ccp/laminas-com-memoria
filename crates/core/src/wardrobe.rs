//! Armaduras e anéis de todos os temas.

use crate::gear::{Family, Slot};
use crate::math::Rng;
use crate::workshop::Item;

pub(crate) fn draw_wear(rng: &mut Rng) -> Item {
    let slots = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring];
    Item::Wear(slots[rng.below(slots.len())], Family::draw(rng))
}
