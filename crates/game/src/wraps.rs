//! As faixas das Mãos Vazias: um punho pequeno em cada mão do personagem. Elas seguem as mãos do
//! desenho do corpo em cada quadro, e nos golpes um punho de cada vez sai para a frente.

use std::f32::consts::TAU;

use laminas_core::branch::Branch;
use laminas_core::data::SwordId;
use laminas_core::lands::Realm;
use laminas_core::player::{Action, AttackState, Move, Phase, Player};
use laminas_core::skill::SkillId;
use macroquad::prelude::*;

use crate::sprites::DENSITY;

/// A mão da frente e a outra em cada vista: soltas, no preparo, no golpe e na defesa. Em pixels do
/// desenho, como em `figure::poses`, no gerador.
const LEAD: [[(f32, f32); 4]; 3] = crate::render::HANDS;
const REST: [(f32, f32); 3] = [(43.0, 45.0), (36.0, 45.0), (21.0, 45.0)];
/// O quadro enrolado da esquiva e o de quem apanha.
const CURLED: u32 = 14;
const PAIN: u32 = 15;
/// Quanto um soco sai além da mão, em pixels do desenho.
const JAB: f32 = 9.0;

const INK: Color = Color::new(0.10, 0.07, 0.16, 1.0);

/// Punho solto, com os dedos para baixo. `#` contorno, `w` e `g` faixa, `r` a tira, `s` e `d` dedos.
const HANGING: [&str; 8] = [
    ".#####.",
    "#wwwwg#",
    "#wwwgg#",
    "#rrrrr#",
    "#ssssd#",
    "#sdsdd#",
    "#sdsdd#",
    ".#####.",
];
/// Punho fechado para a direita.
const CLOSED: [&str; 7] = [
    ".########.",
    "#wwwrssss#",
    "#wwwrsddd#",
    "#wwgrssss#",
    "#wggrsddd#",
    "#gggrsssd#",
    ".########.",
];

/// As duas mãos do corpo neste quadro, em pixels do desenho. `None` quando elas não aparecem.
pub fn hands(view: u32, col: u32) -> Option<[(f32, f32); 2]> {
    let v = view as usize;
    let side = view == 1;
    let (lead, rest) = (LEAD[v][0], REST[v]);
    let held = |pose: usize| {
        let (x, y) = LEAD[v][pose];
        [(x, y), (x + if side { -2.0 } else { 2.0 }, y + 2.0)]
    };
    Some(match col {
        0..=3 => {
            let down = if col < 2 { 0.0 } else { 1.0 };
            [(lead.0, lead.1 + down), (rest.0, rest.1 + down)]
        }
        4..=9 => {
            let (s, c) = ((col - 4) as f32 * TAU / 6.0).sin_cos();
            let down = if s.abs() > 0.5 { -1.0 } else { 0.0 };
            let swing = if side { -c * 6.0 } else { 0.0 };
            let raise = if side { -c.abs() * 1.5 } else { c * 1.5 };
            [
                (lead.0 + swing * 0.35, lead.1 + down + raise * 0.6),
                (rest.0 - swing, rest.1 + down - raise),
            ]
        }
        10 => held(1),
        11 | 12 => held(2),
        13 => held(3),
        PAIN => [(21.0, 42.0), (43.0, 41.0)],
        CURLED.. => return None,
    })
}

/// Qual mão está socando agora, e quanto dela saiu, de 0 a 1.
fn punch(attack: &AttackState) -> Option<(usize, f32)> {
    let turn = match attack.mv {
        Move::Skill(SkillId::CemPunhos) => attack.fist_step().0,
        Move::Skill(_) => return None,
        Move::Light(n) => u32::from(n) + 1,
        Move::Branch(Branch::Flurry) => {
            attack.strikes().iter().rposition(|&start| start <= attack.t)? as u32
        }
        // Na joelhada as mãos ficam onde o corpo as leva.
        Move::Branch(Branch::Knee) => return None,
        _ => 0,
    };
    let out = match attack.phase() {
        Phase::Windup => return None,
        Phase::Active => 1.0,
        Phase::Recovery => (1.6 - 0.6 * attack.cut()).clamp(0.0, 1.0),
    };
    Some((turn as usize % 2, out))
}

struct Tones {
    wrap: [Color; 2],
    band: Color,
    fist: [Color; 2],
}

fn tones(realm: Option<Realm>) -> Tones {
    let c = |r, g, b| Color::new(r, g, b, 1.0);
    match realm {
        None => Tones {
            wrap: [c(0.95, 0.93, 0.95), c(0.72, 0.69, 0.80)],
            band: c(0.90, 0.30, 0.29),
            fist: [c(0.98, 0.84, 0.70), c(0.79, 0.58, 0.47)],
        },
        Some(Realm::Forge) => Tones {
            wrap: [c(0.45, 0.45, 0.53), c(0.29, 0.28, 0.37)],
            band: c(1.0, 0.56, 0.16),
            fist: [c(0.67, 0.67, 0.74), c(0.42, 0.41, 0.50)],
        },
        Some(Realm::Blood) => Tones {
            wrap: [c(0.72, 0.15, 0.26), c(0.47, 0.09, 0.20)],
            band: c(0.96, 0.78, 0.42),
            fist: [c(0.93, 0.33, 0.42), c(0.68, 0.16, 0.28)],
        },
        Some(Realm::Venom) => Tones {
            wrap: [c(0.45, 0.29, 0.62), c(0.29, 0.18, 0.43)],
            band: c(0.80, 0.95, 0.42),
            fist: [c(0.50, 0.82, 0.36), c(0.29, 0.55, 0.28)],
        },
    }
}

/// Um desenho pequeno com o meio em `at`, em pixels do desenho, sem girar para não borrar.
fn stamp(rows: &[&str], at: Vec2, flip: (bool, bool), t: &Tones) {
    let (w, h) = (rows[0].len(), rows.len());
    let corner = (at * DENSITY - vec2(w as f32, h as f32) / 2.0).round();
    for (y, row) in rows.iter().enumerate() {
        for (x, dot) in row.bytes().enumerate() {
            let color = match dot {
                b'#' => INK,
                b'w' => t.wrap[0],
                b'g' => t.wrap[1],
                b'r' => t.band,
                b's' => t.fist[0],
                b'd' => t.fist[1],
                _ => continue,
            };
            let x = if flip.0 { w - 1 - x } else { x };
            let y = if flip.1 { h - 1 - y } else { y };
            let p = (corner + vec2(x as f32, y as f32)) / DENSITY;
            draw_rectangle(p.x, p.y, 1.0 / DENSITY, 1.0 / DENSITY, color);
        }
    }
}

/// O antebraço enfaixado, da mão do corpo até o punho que saiu.
fn sleeve(from: Vec2, to: Vec2, t: &Tones) {
    draw_line(from.x, from.y, to.x, to.y, 3.6, INK);
    draw_line(from.x, from.y, to.x, to.y, 2.6, t.wrap[1]);
    draw_line(from.x, from.y - 0.5, to.x, to.y - 0.5, 1.2, t.wrap[0]);
}

/// Se esta mão fica atrás do corpo.
fn behind(view: u32, col: u32, hand: usize) -> bool {
    match view {
        1 => hand == 1,
        2 => (10..=13).contains(&col),
        _ => false,
    }
}

/// Desenha as mãos que ficam atrás do corpo (`back`) ou as da frente. `corner` é onde começa o
/// quadro do corpo no mundo.
pub fn draw(player: &Player, (view, col, flip): (u32, u32, bool), corner: Vec2, back: bool) {
    if player.sword() != Some(SwordId::MaosVazias) {
        return;
    }
    let Some(spots) = hands(view, col) else { return };
    let tones = tones(player.realm_of(SwordId::MaosVazias));
    let place = |(x, y): (f32, f32)| {
        corner + vec2(if flip { 64.0 - x } else { x }, y) / DENSITY
    };
    let jab = match &player.action {
        Action::Attack(attack) => punch(attack),
        _ => None,
    };
    let way = player.facing.vec();
    let way = vec2(way.x, way.y);
    // Segurando o soco cheio, as mãos tremem.
    let shake = match (&player.action, player.draw()) {
        (Action::Charge { t, .. }, Some(part)) if part >= 1.0 => (t / 2 % 2) as f32 / DENSITY,
        _ => 0.0,
    };
    // A outra mão primeiro, para a da frente ficar por cima.
    for hand in [1, 0] {
        // A mão que soca passa para a frente do corpo, menos de costas.
        let out = jab.filter(|(which, _)| *which == hand).map(|(_, out)| out);
        let hidden = behind(view, col, hand) && !(view == 1 && out.is_some());
        if hidden != back {
            continue;
        }
        let at = place(spots[hand]) + vec2(shake, 0.0);
        let Some(out) = out else {
            // Com a guarda erguida ou no preparo, o punho já está fechado para a frente.
            if view == 1 && (10..=13).contains(&col) {
                stamp(&CLOSED, at, (flip, false), &tones);
            } else {
                stamp(&HANGING, at, (hand == 1, false), &tones);
            }
            continue;
        };
        if view == 2 {
            // Para cima, o braço sobe ao lado da cabeça.
            let side = if hand == 0 { 13.0 } else { -13.0 };
            let from = place((32.0 + side, 38.0));
            let to = from - vec2(0.0, 13.0 * out / DENSITY);
            sleeve(from, to, &tones);
            stamp(&HANGING, to, (hand == 1, true), &tones);
        } else {
            let to = at + way * (JAB * out / DENSITY);
            sleeve(at, to, &tones);
            if view == 1 {
                stamp(&CLOSED, to, (flip, false), &tones);
            } else {
                stamp(&HANGING, to, (hand == 1, false), &tones);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As faixas têm de cair em cima do corpo, em todo quadro de toda classe.
    #[test]
    fn every_wrap_sits_on_the_body() {
        let path = crate::root().join("assets/sprites/player.png");
        let sheet = Image::from_file_with_format(&std::fs::read(path).unwrap(), None).unwrap();
        for row in 0..21 {
            for col in 0..16 {
                let Some(spots) = hands(row % 3, col) else { continue };
                for (x, y) in spots {
                    let solid = (-3..=3)
                        .flat_map(|dy| (-3..=3).map(move |dx| (dx, dy)))
                        .filter(|(dx, dy)| {
                            let px = (col * 64) as i32 + x.round() as i32 + dx;
                            let py = (row * 64) as i32 + y.round() as i32 + dy;
                            sheet.get_pixel(px as u32, py as u32).a > 0.5
                        })
                        .count();
                    assert!(solid >= 10, "linha {row}, quadro {col}: {solid}");
                }
            }
        }
    }

    #[test]
    fn the_drawings_are_regular() {
        for rows in [&HANGING[..], &CLOSED[..]] {
            assert!(rows.iter().all(|r| r.len() == rows[0].len()));
        }
    }
}
