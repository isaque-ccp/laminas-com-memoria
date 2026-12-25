//! Os dois frascos. O de vida é redondo e o de mana é facetado, para se distinguirem sem a cor; o
//! nível do líquido diz quantos usos restam.

use crate::ink::{INK, Part, Ramp, Sheet, paint::*};

/// Vidro vazio: escuro, para o líquido saltar.
const GLASS: Ramp = Ramp([0x1b1430, 0x2c2a4c, 0x3d3c66, 0x56588a, 0xaab4dc]);
const LIFE: [u32; 4] = [0x8a1533, 0xd92f48, 0xff6a62, 0xffd2c4];
const MANA: [u32; 4] = [0x1f3f9c, 0x3d7ae6, 0x72bcff, 0xd6f2ff];
/// A linha em que começa o líquido com um, dois e três usos.
const LEVELS: [i32; 3] = [22, 18, 13];

fn flask(mana: bool, uses: usize) -> Sheet {
    let mut s = Sheet::new(32, 32);
    let mut glass = Part::of(&s);
    glass.limb((16.0, 8.0), 3.2, (16.0, 13.0), 3.2, GLASS);
    if mana {
        glass.poly_by(
            &[(13.0, 11.0), (19.0, 11.0), (26.0, 23.0), (22.0, 29.0), (10.0, 29.0), (6.0, 23.0)],
            GLASS,
            |u, _| if u < 0.3 { 3 } else if u > 0.72 { 1 } else { 2 },
        );
    } else {
        glass.ball((16.0, 20.5), (9.2, 9.0), GLASS);
    }
    s.lay(&glass);

    // O líquido fica um ponto para dentro do vidro.
    if uses > 0 {
        let [dark, mid, light, shine] = if mana { MANA } else { LIFE };
        let top = LEVELS[uses - 1];
        let inside = |x: i32, y: i32| {
            (-1..=1).all(|d| glass.sheet.full(x + d, y) && glass.sheet.full(x, y + d))
        };
        for y in top..32 {
            let row: Vec<i32> = (0..32).filter(|&x| inside(x, y)).collect();
            let (Some(&left), Some(&right)) = (row.first(), row.last()) else {
                continue;
            };
            for &x in &row {
                let across = (x - left) as f32 / (right - left).max(1) as f32;
                let tone = if y == top {
                    shine
                } else if across < 0.3 {
                    light
                } else if across > 0.72 || y > 25 {
                    dark
                } else {
                    mid
                };
                s.dot(x, y, tone);
            }
        }
    }

    let mut neck = Part::of(&s);
    neck.limb((12.6, 11.0), 1.5, (19.4, 11.0), 1.5, if mana { STEEL } else { GOLD });
    s.lay(&neck);
    let mut cork = Part::of(&s);
    cork.limb((14.4, 4.8), 2.4, (17.6, 4.8), 2.4, if mana { PURPLE } else { LEATHER });
    s.lay(&cork);
    // O reflexo do vidro, que aparece cheio ou vazio.
    for (x, y) in [(10, 18), (10, 19), (10, 20), (11, 17), (11, 22)] {
        s.dot(x, y, 0xffffff);
    }
    s.outlined(INK)
}

/// Quadros de 32×32: o de vida com 0 a 3 usos e depois o de mana com 0 a 3.
pub fn flasks() -> Sheet {
    let frames: Vec<Sheet> = [false, true]
        .into_iter()
        .flat_map(|mana| (0..=3).map(move |uses| flask(mana, uses)))
        .collect();
    Sheet::grid(&frames, frames.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_use_fills_the_flask_a_little_more_and_the_two_shapes_differ() {
        let sheet = flasks();
        assert_eq!((sheet.w, sheet.h), (32 * 8, 32));
        let count = |frame: i32, want: u32| {
            let hex = crate::ink::hex(want);
            (0..32 * 32)
                .filter(|i| sheet.get(frame * 32 + i % 32, i / 32) == hex)
                .count()
        };
        for (first, colors) in [(0, LIFE), (4, MANA)] {
            let filled: Vec<usize> = (0..=3)
                .map(|uses| colors.iter().map(|&c| count(first + uses, c)).sum())
                .collect();
            assert_eq!(filled[0], 0);
            assert!(filled.windows(2).all(|w| w[1] > w[0] + 20), "{filled:?}");
        }
        let shape = |frame: i32| -> Vec<bool> {
            (0..32 * 32).map(|i| sheet.full(frame * 32 + i % 32, i / 32)).collect()
        };
        assert_ne!(shape(3), shape(7));
    }
}
