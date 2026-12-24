//! Mãos do Monge, usadas pela arma, pelos ícones e pelos efeitos: punho enfaixado e palma aberta.

use crate::ink::{Part, Ramp, Sheet};

/// Cores de um punho enfaixado. Os dedos ficam de fora das faixas, senão vira luva.
#[derive(Clone, Copy)]
pub struct Wraps {
    pub cloth: Ramp,
    pub strap: Ramp,
    pub cuff: Ramp,
    pub skin: Ramp,
}

/// Punho cerrado socando para a direita. `s` 1.0 dá uns 19×12 pontos, com o centro em (`cx`, `cy`).
pub fn fist(out: &mut Sheet, cx: f32, cy: f32, s: f32, c: Wraps) {
    let at = |x: f32, y: f32| (cx + x * s, cy + y * s);

    let mut wrist = Part::of(out);
    wrist.poly(
        &[
            at(-11.0, -3.0),
            at(-4.0, -3.8),
            at(-4.0, 3.8),
            at(-11.0, 3.0),
        ],
        c.cloth,
        2,
    );
    wrist.inside();
    wrist.line(at(-9.8, -3.0), at(-8.2, 3.0), c.strap, 2);
    wrist.line(at(-11.0, -3.0), at(-4.0, -3.8), c.cloth, 3);
    out.lay(&wrist);

    let mut palm = Part::of(out);
    palm.lit(
        &[
            at(-5.0, -5.5),
            at(1.5, -6.0),
            at(3.5, -4.5),
            at(3.5, 5.0),
            at(-5.0, 5.0),
        ],
        c.cloth,
    );
    palm.inside();
    palm.line(at(-4.0, -4.5), at(2.5, 3.0), c.strap, 2);
    palm.line(at(-4.0, 3.0), at(2.5, -4.5), c.strap, 2);
    out.lay(&palm);

    // Quatro dedos dobrados, um sobre o outro, com as pontas arredondadas.
    let mut fingers = Part::of(out);
    fingers.lit(
        &[at(2.0, -5.5), at(6.4, -5.2), at(6.4, 5.2), at(2.0, 5.5)],
        c.skin,
    );
    for y in [-4.1, -1.4, 1.4, 4.1] {
        fingers.ball(at(6.6, y), (1.7 * s, 1.4 * s), c.skin);
    }
    fingers.inside();
    for y in [-2.8, 0.0, 2.8] {
        fingers.line(at(3.2, y), at(8.4, y), c.skin, 0);
    }
    out.lay(&fingers);

    let mut thumb = Part::of(out);
    thumb.limb(at(-2.5, 4.0), 1.7 * s, at(3.5, 3.8), 1.4 * s, c.skin);
    out.lay(&thumb);

    let mut cuff = Part::of(out);
    cuff.poly(
        &[at(-6.2, -4.2), at(-4.2, -4.2), at(-4.2, 4.4), at(-6.2, 4.4)],
        c.cuff,
        3,
    );
    out.lay(&cuff);
}

/// Palma aberta de frente, dedos para cima e polegar à direita. `s` 1.0 dá uns 17×20 pontos,
/// com o centro da palma em (`cx`, `cy`).
pub fn palm(out: &mut Sheet, cx: f32, cy: f32, s: f32, skin: Ramp, wrap: Ramp) {
    let at = |x: f32, y: f32| (cx + x * s, cy + y * s);

    for (x, top) in [(-4.6, -9.0), (-1.4, -11.0), (1.8, -10.6), (5.0, -8.4)] {
        let mut finger = Part::of(out);
        finger.limb(at(x, -1.0), 1.6 * s, at(x, top), 1.4 * s, skin);
        out.lay(&finger);
    }
    let mut thumb = Part::of(out);
    thumb.limb(at(3.5, 3.5), 2.2 * s, at(9.4, -1.6), 1.5 * s, skin);
    out.lay(&thumb);

    let mut heel = Part::of(out);
    heel.lit(
        &[
            at(-6.2, -2.5),
            at(6.4, -2.5),
            at(5.8, 4.0),
            at(3.5, 6.5),
            at(-3.8, 6.5),
            at(-6.2, 4.0),
        ],
        skin,
    );
    out.lay(&heel);

    let mut band = Part::of(out);
    band.lit(
        &[at(-4.0, 5.0), at(3.8, 5.0), at(3.8, 9.6), at(-4.0, 9.6)],
        wrap,
    );
    band.inside();
    band.line(at(-4.0, 6.0), at(3.8, 8.6), wrap, 1);
    out.lay(&band);
}
