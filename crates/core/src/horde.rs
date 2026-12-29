//! As hordas: em cada mundo, quatro bandos de inimigos fracos, fora da trilha, que voltam sozinhos.

use crate::data::EnemyKind::{self, *};
use crate::lands::Place;

/// Quem anda no bando `n` deste mundo. O líder, quando há um, é do primeiro tipo.
pub fn band(place: Place, n: u8) -> &'static [(EnemyKind, usize)] {
    match (place, n) {
        (Place::Forest, 0) => &[(Slime, 12)],
        (Place::Forest, 1) => &[(Slime, 8), (Wolf, 4)],
        (Place::Forest, 2) => &[(Wolf, 9)],
        (Place::Forest, 3) => &[(Skeleton, 4), (Wolf, 6)],
        (Place::Ruins, 0) => &[(Skeleton, 10)],
        (Place::Ruins, 1) => &[(Skeleton, 8), (Wolf, 5)],
        (Place::Ruins, 2) => &[(Guard, 9)],
        (Place::Ruins, 3) => &[(Guard, 5), (Skeleton, 8)],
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
