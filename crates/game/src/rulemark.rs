//! A marca de cada regra de classe na HUD.
//!
//! Cada classe tem uma função pequena que lê a regra, para a tela não saber como ela é calculada.

use laminas_core::data::ClassId;
use laminas_core::math::{Vec2, ticks};
use laminas_core::player::Player;
use laminas_core::rules::{MAX_KI, OPENING_S, RESONANCE_S};
use laminas_core::skill::SkillId;
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::hud::{DARK, EMPTY, FADED, GOLD, ORANGE, PAPER, SKY, skill_icon};
use crate::sprites::Sprites;

/// O cosseno da metade do cone em que um inimigo está "à frente".
const AHEAD: f32 = 0.7;
/// Mais longe que isto o alvo já saiu da tela.
const SIGHT: f32 = 220.0;

/// Assassino: quanto resta do golpe preparado, de 0 a 1.
pub fn opening(player: &Player) -> Option<f32> {
    let left = player.opening_left();
    (left > 0).then(|| (left as f32 / ticks(OPENING_S) as f32).min(1.0))
}

/// Arqueiro: quanto do bônus vale contra o inimigo mais perto à frente, de 0 a 1.
pub fn hawk(world: &World) -> Option<f32> {
    let player = &world.player;
    let way = player.facing.vec();
    let ahead = |gap: Vec2| gap.normalized().x * way.x + gap.normalized().y * way.y > AHEAD;
    let near = world
        .enemies
        .iter()
        .filter(|e| e.hp > 0.0 && !e.airborne() && world.map.clear(player.pos, e.pos))
        .map(|e| e.pos - player.pos)
        .filter(|&gap| ahead(gap) && gap.length() < SIGHT)
        .map(Vec2::length)
        .min_by(f32::total_cmp)?;
    // Quanto do bônus vale a esta distância, contra o maior possível.
    let most = player.hawk_eye(f32::MAX) - 1.0;
    Some((player.hawk_eye(near) - 1.0) / most)
}

/// Mago: a última skill usada e quanto resta do tempo dela, de 0 a 1.
pub fn resonance(player: &Player) -> Option<(SkillId, f32)> {
    let (skill, left) = player.rule.last_skill.filter(|&(_, left)| left > 0)?;
    Some((skill, (left as f32 / ticks(RESONANCE_S) as f32).min(1.0)))
}

/// Monge: quantas das contas de Ki estão acesas.
pub fn ki(player: &Player) -> u8 {
    player.ki()
}

/// Desenha a marca da classe a partir de `x`, na linha do nível.
pub fn draw(world: &World, clock: u32, sprites: &Sprites, x: f32) {
    let player = &world.player;
    let pulse = (clock as f32 / 8.0).sin() * 0.5 + 0.5;
    let shade = |w: f32| draw_rectangle(x - 2.0, 23.0, w, 11.0, Color { a: 0.6, ..DARK });
    // Uma barrinha do tempo que resta, embaixo da marca.
    let time = |x: f32, w: f32, part: f32, color: Color| {
        draw_rectangle(x, 34.5, w, 2.5, DARK);
        draw_rectangle(x + 0.5, 35.0, (w - 1.0) * part, 1.5, color);
    };
    match player.class {
        ClassId::Assassin => {
            shade(15.0);
            let left = opening(player);
            let color = left.map_or(EMPTY, |_| mix(ORANGE, PAPER, pulse));
            // Uma adaga de ponta para cima.
            blade(x + 5.0, 24.0, color);
            if let Some(part) = left {
                time(x - 2.0, 15.0, part, ORANGE);
            }
        }
        ClassId::Archer => {
            shade(17.0);
            let lit = hawk(world).unwrap_or(0.0);
            let full = lit >= 1.0;
            let iris = if full {
                mix(GOLD, PAPER, pulse)
            } else {
                mix(EMPTY, GOLD, lit)
            };
            let rim = if lit > 0.0 { PAPER } else { FADED };
            eye(x + 6.5, 28.5, rim, iris);
            if lit > 0.0 {
                time(x - 2.0, 17.0, lit, GOLD);
            }
        }
        ClassId::Mage => {
            shade(14.0);
            match resonance(player) {
                Some((skill, part)) => {
                    skill_icon(sprites, skill, (x + 5.0, 28.5), 0.625, WHITE);
                    time(x - 2.0, 14.0, part, SKY);
                }
                None => draw_circle_lines(x + 5.0, 28.5, 3.5, 1.0, FADED),
            }
        }
        ClassId::Monk => {
            let have = ki(player);
            shade(f32::from(MAX_KI) * 7.0 + 3.0);
            for i in 0..MAX_KI {
                let c = vec2(x + 2.5 + f32::from(i) * 7.0, 28.5);
                if have == MAX_KI {
                    let glow = Color {
                        a: 0.25 + 0.3 * pulse,
                        ..GOLD
                    };
                    draw_circle(c.x, c.y, 4.5, glow);
                }
                draw_circle(c.x, c.y, 3.0, DARK);
                let fill = if i >= have {
                    EMPTY
                } else if have == MAX_KI {
                    mix(GOLD, PAPER, pulse * 0.6)
                } else {
                    ORANGE
                };
                draw_circle(c.x, c.y, 2.2, fill);
                if i < have {
                    draw_rectangle(c.x - 1.0, c.y - 1.5, 1.0, 1.0, PAPER);
                }
            }
        }
        ClassId::Ronin | ClassId::Knight | ClassId::Berserker => {}
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let part = |a: f32, b: f32| a + (b - a) * t;
    Color::new(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b), 1.0)
}

fn blade(x: f32, y: f32, color: Color) {
    draw_rectangle(x, y, 1.0, 1.0, color);
    draw_rectangle(x - 1.0, y + 1.0, 3.0, 5.0, color);
    draw_rectangle(x - 2.5, y + 6.0, 6.0, 1.0, color);
    draw_rectangle(x, y + 7.0, 1.0, 2.0, color);
}

fn eye(x: f32, y: f32, rim: Color, iris: Color) {
    let rows: [(f32, f32); 7] = [
        (-3.0, 2.0),
        (-2.0, 4.0),
        (-1.0, 5.5),
        (0.0, 6.0),
        (1.0, 5.5),
        (2.0, 4.0),
        (3.0, 2.0),
    ];
    for (dy, half) in rows {
        draw_rectangle(x - half, y + dy - 0.5, half * 2.0, 1.0, rim);
    }
    draw_circle(x, y, 2.8, DARK);
    draw_circle(x, y, 2.0, iris);
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::math::{Dir8, vec2};
    use laminas_core::world::World;

    use super::*;

    fn arena(class: ClassId) -> World {
        let data = crate::load_data(&crate::root()).unwrap();
        World::arena(data, class, SwordId::VentoRaso, 1)
    }

    #[test]
    fn the_hawk_eye_grows_with_the_distance_ahead() {
        let mut w = arena(ClassId::Archer);
        w.enemies.clear();
        w.player.facing = Dir8::Right;
        assert_eq!(hawk(&w), None, "sem inimigo não há o que medir");
        // Perto da borda, para o alvo mais distante caber na sala.
        w.player.pos.x = 90.0;
        let at = |w: &mut World, gap| {
            w.enemies.clear();
            w.spawn(laminas_core::data::EnemyKind::Skeleton, w.player.pos + gap);
            hawk(w)
        };
        assert_eq!(at(&mut w, vec2(30.0, 0.0)), Some(0.0));
        assert_eq!(at(&mut w, vec2(80.0, 0.0)), Some(0.5));
        assert_eq!(at(&mut w, vec2(200.0, 0.0)), Some(1.0));
        assert_eq!(at(&mut w, vec2(-80.0, 0.0)), None, "atrás não conta");
    }

    #[test]
    fn the_hawk_eye_ignores_who_cannot_be_seen() {
        let mut w = arena(ClassId::Archer);
        w.enemies.clear();
        w.player.facing = Dir8::Right;
        let at = w.player.pos + vec2(100.0, 0.0);
        w.spawn(laminas_core::data::EnemyKind::Viper, at);
        w.enemies[0].submerged = true;
        assert_eq!(hawk(&w), None);
        w.enemies[0].submerged = false;
        assert!(hawk(&w).is_some());
    }

    #[test]
    fn each_window_empties_with_its_time() {
        let mut w = arena(ClassId::Assassin);
        assert_eq!(opening(&w.player), None);
        w.player.rule.opening = 90;
        assert_eq!(opening(&w.player), Some(0.5));
        assert_eq!(resonance(&w.player), None);
        w.player.rule.last_skill = Some((SkillId::BolaDeFogo, 600));
        assert_eq!(resonance(&w.player), Some((SkillId::BolaDeFogo, 0.5)));
        w.player.rule.last_skill = Some((SkillId::BolaDeFogo, 0));
        assert_eq!(resonance(&w.player), None);
    }
}
