use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind};
use laminas_core::map::Marker;
use laminas_core::player::Player;
use laminas_core::progress::xp_for_next;
use macroquad::prelude::*;

use crate::camera::{VIEW_H, VIEW_W};
use crate::font::Font;
use crate::session::Session;
use crate::sprites::{Look, Sheet, Sprites};
use crate::texts::Texts;

pub const DARK: Color = Color::new(0.10, 0.08, 0.14, 1.0);
pub const EMPTY: Color = Color::new(0.24, 0.24, 0.34, 1.0);
pub const LIFE: Color = Color::new(0.85, 0.26, 0.31, 1.0);
pub const BREATH: Color = Color::new(0.66, 0.88, 0.54, 1.0);
pub const GOLD: Color = Color::new(0.98, 0.87, 0.42, 1.0);
pub const ORANGE: Color = Color::new(0.94, 0.60, 0.24, 1.0);
pub const SKY: Color = Color::new(0.56, 0.82, 0.91, 1.0);
pub const PAPER: Color = Color::new(0.97, 0.95, 0.89, 1.0);
pub const FADED: Color = Color::new(0.62, 0.63, 0.72, 1.0);

/// Barra com contorno de um pixel.
pub fn bar(x: f32, y: f32, w: f32, h: f32, filled: f32, color: Color) {
    draw_rectangle(x, y, w, h, DARK);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, h - 2.0, EMPTY);
    let inner = ((w - 2.0) * filled.clamp(0.0, 1.0)).ceil();
    draw_rectangle(x + 1.0, y + 1.0, inner, h - 2.0, color);
}

/// O que o jogador pode fazer ali perto.
fn prompt(marker: Marker) -> &'static str {
    match marker {
        Marker::Smith => "E  Falar com o ferreiro",
        Marker::Villager(_) => "E  Conversar",
        Marker::Campfire(_) => "E  Descansar",
        Marker::Chest(_) => "E  Abrir o baú",
        Marker::Stone => "E  Puxar a espada",
        Marker::Start | Marker::Arena | Marker::Spawn(_) => "",
    }
}

pub fn draw(session: &Session, font: &Font, sprites: &Sprites, texts: &Texts) {
    let player = &session.world.player;
    vitals(player, font);
    swords(player, font, sprites, texts);
    boss(session, font);

    for (i, (text, age)) in session.toasts.iter().enumerate() {
        let alpha = ((170 - age) as f32 / 30.0).min(1.0);
        let color = Color { a: alpha, ..GOLD };
        tag(font, text, 32.0 + i as f32 * 15.0, color);
    }
    if !player.alive() {
        draw_rectangle(0.0, 70.0, VIEW_W, 40.0, Color { a: 0.75, ..DARK });
        font.centered("Você caiu", VIEW_W / 2.0, 77.0, LIFE);
        font.centered(
            "A fogueira guarda o seu progresso",
            VIEW_W / 2.0,
            91.0,
            PAPER,
        );
    } else if let Some(marker) = session.world.nearby() {
        tag(font, prompt(marker), 130.0, PAPER);
    }
}

/// Texto centralizado sobre uma faixa escura, para ser lido em qualquer chão.
fn tag(font: &Font, text: &str, y: f32, color: Color) {
    let w = font.width(text) as f32 + 12.0;
    let back = Color {
        a: 0.72 * color.a,
        ..DARK
    };
    draw_rectangle((VIEW_W / 2.0 - w / 2.0).round(), y, w, 13.0, back);
    font.centered(text, VIEW_W / 2.0, y - 1.0, color);
}

/// Faixa escura atrás dos textos dos cantos.
fn shade(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color { a: 0.6, ..DARK });
}

fn vitals(player: &Player, font: &Font) {
    let life = (40.0 + player.max_hp * 0.45).min(130.0);
    bar(6.0, 4.0, life, 7.0, player.hp / player.max_hp, LIFE);
    let breath = (player.max_stamina * 0.6).min(120.0);
    bar(
        6.0,
        12.0,
        breath,
        5.0,
        player.stamina / player.max_stamina,
        BREATH,
    );
    let xp = xp_for_next(player.level).map_or(1.0, |cost| player.xp as f32 / cost as f32);
    bar(6.0, 18.0, 40.0, 3.0, xp, SKY);

    let level = format!("Nv {}", player.level);
    shade(4.0, 22.0, font.width(&level) as f32 + 5.0, 11.0);
    font.draw(&level, 6.0, 20.0, PAPER);
    if player.points > 0 {
        let text = if player.points == 1 {
            "Tab: 1 ponto".to_string()
        } else {
            format!("Tab: {} pontos", player.points)
        };
        let x = 12.0 + font.width(&level) as f32;
        shade(x - 3.0, 22.0, font.width(&text) as f32 + 6.0, 11.0);
        font.draw(&text, x, 20.0, GOLD);
    }

    // O bônus da classe, ao lado da vida.
    let x = 6.0 + life + 5.0;
    if player.class == ClassId::Knight {
        for i in 0..3 {
            let color = if i < player.impacts { GOLD } else { EMPTY };
            draw_rectangle(x + f32::from(i) * 7.0, 5.0, 5.0, 5.0, DARK);
            draw_rectangle(x + f32::from(i) * 7.0 + 1.0, 6.0, 3.0, 3.0, color);
        }
    }
    let bonus = ((player.class_mult(true) - 1.0) * 100.0).round() as i32;
    if bonus > 0 {
        let x = if player.class == ClassId::Knight {
            x + 24.0
        } else {
            x
        };
        font.draw(&format!("+{bonus}%"), x, 1.0, ORANGE);
    }
}

fn swords(player: &Player, font: &Font, sprites: &Sprites, texts: &Texts) {
    let top = VIEW_H - 25.0;
    for (i, slot) in player.equipped.iter().enumerate() {
        let x = 6.0 + i as f32 * 23.0;
        let border = if i == player.active { GOLD } else { DARK };
        draw_rectangle(x, top, 20.0, 20.0, border);
        draw_rectangle(x + 1.0, top + 1.0, 18.0, 18.0, EMPTY);
        if let Some(id) = slot {
            let look = Look {
                turn: -std::f32::consts::FRAC_PI_4,
                ..Look::default()
            };
            sprites.draw(
                Sheet::Swords,
                16.0,
                (0, *id as u32),
                (x + 2.0, top + 2.0),
                look,
            );
        }
    }
    let Some(technique) = player.current_technique() else {
        return;
    };
    let x = 56.0;
    for i in 0..3_u8 {
        let left = x + f32::from(i) * 11.0;
        draw_rectangle(left, top + 1.0, 9.0, 5.0, DARK);
        draw_rectangle(left + 1.0, top + 2.0, 7.0, 3.0, EMPTY);
        let part = match i.cmp(&player.charges) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => f32::from(player.charge_hits) / 6.0,
            std::cmp::Ordering::Greater => 0.0,
        };
        draw_rectangle(left + 1.0, top + 2.0, (7.0 * part).floor(), 3.0, SKY);
    }
    let name = &texts.sword(technique.sword()).technique;
    let color = if player.charges > 0 { PAPER } else { FADED };
    shade(x - 2.0, top + 9.0, font.width(name) as f32 + 5.0, 11.0);
    font.draw(name, x, top + 8.0, color);
}

fn boss(session: &Session, font: &Font) {
    let Some(boss) = &session.world.boss else {
        return;
    };
    let mut enemies = session.world.enemies.iter();
    let Some(body) = enemies.find(|e| e.kind == EnemyKind::Bragar) else {
        return;
    };
    let def = session.world.data.enemy(body.kind);
    let (x, w) = (VIEW_W - 146.0, 140.0);
    shade(x - 1.0, 1.0, w + 2.0, 12.0);
    font.draw(&def.name, x, 1.0, PAPER);
    if boss.move_ == BossMove::Rest && !body.stunned() {
        let text = "aberto";
        font.draw(text, x + w - font.width(text) as f32, 1.0, BREATH);
    }
    bar(x, 13.0, w, 7.0, body.hp / def.hp, LIFE);
    bar(x, 21.0, w, 4.0, body.posture / def.posture, GOLD);
}
