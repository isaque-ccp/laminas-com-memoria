//! Armaduras e anéis do lugar onde a peça caiu.

use crate::gear::{Family, Slot};
use crate::lands::Realm;
use crate::math::Rng;
use crate::workshop::Item;

pub(crate) fn draw_wear(realm: Option<Realm>, rng: &mut Rng) -> Item {
    let slots = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring];
    Item::Wear(slots[rng.below(slots.len())], Family::of(realm))
}
