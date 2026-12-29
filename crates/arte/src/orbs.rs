//! Os treze orbes, na ordem em que o jogo os lista. Cada um tem forma e cor próprias, e as quatro
//! essências dividem o mesmo cristal. O desenho cabe em 20×20 no meio do quadro, para entrar numa
//! linha de lista sem encostar na de cima.

use std::f32::consts::TAU;

use crate::ink::{INK, Part, Point, Ramp, Sheet, paint::*};

/// Uma estrela de `points` pontas, para o selo e o olho maldito.
fn star(points: usize, outer: f32, inner: f32) -> Vec<Point> {
    (0..points * 2)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            let a = i as f32 / (points * 2) as f32 * TAU - TAU / 4.0;
            (16.0 + a.cos() * r, 16.0 + a.sin() * r)
        })
        .collect()
}

/// Bola dourada com três pontos de dado.
fn chance(s: &mut Sheet) {
    let mut ball = Part::of(s);
    ball.ball((16.0, 16.0), (9.0, 9.0), GOLD);
    for (x, y) in [(11, 11), (15, 15), (19, 19)] {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            ball.px(x + dx, y + dy, GOLD, 0);
        }
    }
    s.lay(&ball);
}

/// Cruz verde: mais um.
fn growth(s: &mut Sheet) {
    let mut plus = Part::of(s);
    plus.lit(
        &[
            (13.0, 7.0), (19.0, 7.0), (19.0, 13.0), (25.0, 13.0), (25.0, 19.0), (19.0, 19.0),
            (19.0, 25.0), (13.0, 25.0), (13.0, 19.0), (7.0, 19.0), (7.0, 13.0), (13.0, 13.0),
        ],
        LEAF,
    );
    s.lay(&plus);
}

/// Régua azul em diagonal, com as marcas.
fn measure(s: &mut Sheet) {
    let mut ruler = Part::of(s);
    ruler.lit(&[(7.0, 19.0), (19.0, 7.0), (25.0, 13.0), (13.0, 25.0)], BLUE);
    for (i, long) in [true, false, true, false].into_iter().enumerate() {
        let (x, y) = (11.0 + i as f32 * 3.0, 16.0 - i as f32 * 3.0);
        let reach = if long { 3.5 } else { 2.0 };
        ruler.line((x, y), (x + reach, y + reach), CLOTH, 3);
    }
    s.lay(&ruler);
}

/// Anel roxo, vazio no meio.
fn void(s: &mut Sheet) {
    let mut ring = Part::of(s);
    ring.ball((16.0, 16.0), (9.0, 9.0), PURPLE);
    s.lay(&ring);
    for y in 0..32 {
        for x in 0..32 {
            let d = (x as f32 + 0.5 - 16.0).hypot(y as f32 + 0.5 - 16.0);
            if d < 4.0 {
                s.pixels[y * 32 + x] = [0; 4];
            }
        }
    }
}

/// Um fantasma: cabeça redonda, barra em ondas.
fn ether(s: &mut Sheet) {
    let mut ghost = Part::of(s);
    ghost.ball((16.0, 14.0), (8.0, 7.5), WISP);
    ghost.poly(&[(8.0, 14.0), (24.0, 14.0), (24.0, 22.0), (8.0, 22.0)], WISP, 2);
    for x in [8.0, 13.5, 19.0] {
        ghost.poly(&[(x, 22.0), (x + 5.0, 22.0), (x + 2.5, 25.0)], WISP, 2);
    }
    for x in [12, 18] {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
            ghost.px(x + dx, 13 + dy, NIGHT, 0);
        }
    }
    s.lay(&ghost);
}

/// Bigorna com uma brasa em cima.
fn temper(s: &mut Sheet) {
    let mut anvil = Part::of(s);
    anvil.lit(&[(7.0, 14.0), (25.0, 14.0), (25.0, 18.0), (12.0, 18.0)], STEEL);
    anvil.lit(&[(14.0, 18.0), (20.0, 18.0), (19.0, 21.0), (15.0, 21.0)], IRON);
    anvil.lit(&[(11.0, 21.0), (23.0, 21.0), (24.0, 25.0), (10.0, 25.0)], STEEL);
    s.lay(&anvil);
    let mut spark = Part::of(s);
    spark.lit(&[(17.0, 6.0), (19.0, 9.0), (22.0, 10.0), (19.0, 12.0), (17.0, 13.0), (15.0, 10.0)], EMBER);
    s.lay(&spark);
}

/// Cera vermelha de borda irregular, com o sinete no meio.
fn seal(s: &mut Sheet) {
    let mut wax = Part::of(s);
    wax.poly_by(&star(9, 9.0, 7.5), RED, |u, v| match u + v {
        t if t < 0.7 => 3,
        t if t > 1.35 => 1,
        _ => 2,
    });
    wax.disc((16.0, 16.0), (5.0, 5.0), RED, 1);
    wax.line((13.0, 16.0), (19.0, 16.0), RED, 4);
    wax.line((16.0, 13.0), (16.0, 19.0), RED, 4);
    s.lay(&wax);
}

/// Chama rosa de alma, pontuda em cima.
fn soul(s: &mut Sheet) {
    let mut flame = Part::of(s);
    flame.ball((16.0, 18.5), (7.0, 6.5), PINK);
    flame.poly(&[(9.5, 18.0), (12.0, 11.0), (19.0, 7.5), (18.0, 11.0), (22.5, 17.0)], PINK, 2);
    flame.disc((15.5, 20.0), (3.0, 3.5), PINK, 4);
    s.lay(&flame);
}

/// Olho rubro com espinhos.
fn curse(s: &mut Sheet) {
    let mut thorns = Part::of(s);
    thorns.poly(&star(8, 9.0, 4.5), BLOOD, 1);
    s.lay(&thorns);
    let mut eye = Part::of(s);
    eye.ball((16.0, 16.0), (6.5, 5.5), BLOOD);
    eye.disc((16.0, 16.0), (4.0, 3.0), GOLDEN, 3);
    eye.poly(&[(15.0, 13.0), (17.0, 13.0), (17.0, 19.0), (15.0, 19.0)], NIGHT, 0);
    s.lay(&eye);
}

/// O cristal das essências, com o sinal da família em claro.
fn essence(s: &mut Sheet, color: Ramp, mark: &[(i32, i32)]) {
    let mut gem = Part::of(s);
    gem.poly_by(
        &[(16.0, 7.0), (24.0, 11.0), (24.0, 21.0), (16.0, 25.0), (8.0, 21.0), (8.0, 11.0)],
        color,
        |u, _| if u < 0.3 { 3 } else if u > 0.7 { 1 } else { 2 },
    );
    for &(x, y) in mark {
        // Cada ponto do sinal vale 2×2.
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            gem.px(x * 2 + 11 + dx, y * 2 + 11 + dy, CLOTH, 3);
        }
    }
    s.lay(&gem);
}

/// Uma seta para a frente.
const WIND: &[(i32, i32)] =
    &[(0, 0), (1, 0), (1, 1), (2, 1), (2, 2), (3, 2), (1, 3), (2, 3), (0, 4), (1, 4)];
/// Três labaredas.
const FIRE: &[(i32, i32)] = &[
    (2, 0), (0, 1), (2, 1), (4, 1), (0, 2), (2, 2), (4, 2), (0, 3), (1, 3), (2, 3), (3, 3), (4, 3),
    (1, 4), (2, 4), (3, 4),
];
/// Uma gota.
const DROP: &[(i32, i32)] = &[
    (2, 0), (2, 1), (1, 2), (2, 2), (3, 2), (0, 3), (1, 3), (2, 3), (3, 3), (4, 3), (1, 4), (2, 4),
    (3, 4),
];
/// Três bolhas.
const BUBBLES: &[(i32, i32)] = &[(3, 0), (4, 0), (3, 1), (4, 1), (0, 2), (1, 2), (0, 3), (1, 3), (3, 4)];

/// Quadros de 32×32 na ordem de `OrbKind::ALL`.
pub fn orbs() -> Sheet {
    let draws: [fn(&mut Sheet); 13] = [
        chance,
        growth,
        measure,
        void,
        ether,
        temper,
        seal,
        soul,
        curse,
        |s| essence(s, STRAW, WIND),
        |s| essence(s, EMBER, FIRE),
        |s| essence(s, BLOOD, DROP),
        |s| essence(s, JADE, BUBBLES),
    ];
    let frames: Vec<Sheet> = draws
        .into_iter()
        .map(|draw| {
            let mut s = Sheet::new(32, 32);
            draw(&mut s);
            s.outlined(INK)
        })
        .collect();
    Sheet::grid(&frames, frames.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_one_icon_for_each_orb_and_no_two_look_alike() {
        let sheet = orbs();
        assert_eq!((sheet.w, sheet.h), (32 * 13, 32));
        let frame = |n: i32| -> Vec<[u8; 4]> {
            (0..32 * 32).map(|i| sheet.get(n * 32 + i % 32, i / 32)).collect()
        };
        for a in 0..13 {
            let one = frame(a);
            // Cabe no meio do quadro: 20×20.
            for (i, pixel) in one.iter().enumerate() {
                let (x, y) = (i % 32, i / 32);
                assert!(pixel[3] == 0 || (6..26).contains(&x) && (6..26).contains(&y), "{a} em {x},{y}");
            }
            assert!(one.iter().filter(|p| p[3] > 0).count() > 100, "{a} quase vazio");
            for b in a + 1..13 {
                let differ = frame(b).iter().zip(&one).filter(|(x, y)| x != y).count();
                assert!(differ > 80, "{a} e {b}: {differ}");
            }
        }
    }
}
