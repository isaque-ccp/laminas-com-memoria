use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::MAX_STITCHES;
use laminas_core::map::Marker;
use laminas_core::player::{Action, Player};
use laminas_core::progress::xp_for_next;
use laminas_core::soul::{FULL_MOON, MAX_ROSES, MAX_WIND, charge_level};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::aura;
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

/// Molduras da folha `ui.png`.
pub const PANEL: u32 = 0;
pub const PANEL_CHOSEN: u32 = 1;
pub const SLOT: u32 = 2;
pub const SLOT_CHOSEN: u32 = 3;
pub const STRIP: u32 = 4;
const GEM_EMPTY: u32 = 5;
const GEM_FULL: u32 = 6;

/// Barra com contorno, brilho em cima e sombra embaixo.
pub fn bar(x: f32, y: f32, w: f32, h: f32, filled: f32, color: Color) {
    draw_rectangle(x, y, w, h, DARK);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, h - 2.0, EMPTY);
    let inner = ((w - 2.0) * filled.clamp(0.0, 1.0) * 2.0).ceil() / 2.0;
    let mixed = |to: Color, t: f32| {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Color::new(
            mix(color.r, to.r),
            mix(color.g, to.g),
            mix(color.b, to.b),
            color.a,
        )
    };
    let tall = h - 2.0;
    draw_rectangle(x + 1.0, y + 1.0, inner, tall, color);
    let low = Color::new(0.30, 0.05, 0.36, 1.0);
    draw_rectangle(
        x + 1.0,
        y + 1.0 + tall * 0.6,
        inner,
        tall * 0.4,
        mixed(low, 0.30),
    );
    draw_rectangle(x + 1.0, y + 1.0, inner, 0.5, mixed(WHITE, 0.65));
    if inner > 1.0 && filled < 1.0 {
        // A ponta da barra acende.
        draw_rectangle(x + 0.5 + inner, y + 1.0, 0.5, tall, WHITE);
    }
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
    vitals(player, session.clock, font, sprites);
    swords(player, font, sprites, texts);
    soul(&session.world, session.clock, sprites);
    boss(session, font);

    for (i, (text, age)) in session.toasts.iter().enumerate() {
        let alpha = ((170 - age) as f32 / 30.0).min(1.0);
        let color = Color { a: alpha, ..GOLD };
        tag(font, sprites, text, 32.0 + i as f32 * 16.0, color);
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
        tag(font, sprites, prompt(marker), 132.0, PAPER);
    } else if session.world.finishable().is_some() {
        tag(font, sprites, "K  Golpe final", 132.0, GOLD);
    }
}

/// Texto centralizado sobre uma faixa, para ser lido em qualquer chão.
fn tag(font: &Font, sprites: &Sprites, text: &str, y: f32, color: Color) {
    let w = font.width(text) as f32 + 18.0;
    let back = Color {
        a: 0.92 * color.a,
        ..WHITE
    };
    let left = (VIEW_W / 2.0 - w / 2.0).round();
    sprites.frame(STRIP, Rect::new(left, y - 1.0, w, 15.0), back);
    font.centered(text, VIEW_W / 2.0, y - 1.0, color);
}

/// Faixa escura atrás dos textos dos cantos.
fn shade(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color { a: 0.6, ..DARK });
}

/// Onde começam as barras, ao lado do retrato.
const BARS: f32 = 33.0;

fn vitals(player: &Player, clock: u32, font: &Font, sprites: &Sprites) {
    // O retrato é o próprio boneco, da cintura para cima.
    sprites.frame(SLOT_CHOSEN, Rect::new(3.0, 3.0, 28.0, 28.0), WHITE);
    let frame = (clock / 15 % 4) as f32;
    let source = Rect::new(
        frame * 64.0 + 10.0,
        player.class as u32 as f32 * 192.0 + 4.0,
        44.0,
        44.0,
    );
    let hurt = matches!(player.action, Action::Hurt { .. });
    let tint = if hurt { LIFE } else { WHITE };
    sprites.piece(Sheet::Player, source, Rect::new(6.0, 6.0, 22.0, 22.0), tint);

    let life = (40.0 + player.max_hp * 0.45).min(130.0);
    let part = player.hp / player.max_hp;
    // Com pouca vida, a barra pulsa.
    let alarm = part < 0.3 && (clock / 12).is_multiple_of(2);
    let color = if alarm { ORANGE } else { LIFE };
    bar(BARS, 4.0, life, 8.0, part, color);
    let breath = (player.max_stamina * 0.6).min(120.0);
    bar(
        BARS,
        13.0,
        breath,
        5.0,
        player.stamina / player.max_stamina,
        BREATH,
    );
    let xp = xp_for_next(player.level).map_or(1.0, |cost| player.xp as f32 / cost as f32);
    bar(BARS, 19.0, 40.0, 3.0, xp, SKY);

    // Na linha de baixo: nível, bônus da classe e pontos para gastar.
    let mut x = BARS + 2.0;
    let mut write = |text: &str, color: Color| {
        let w = font.width(text) as f32;
        shade(x - 2.0, 23.0, w + 5.0, 11.0);
        font.draw(text, x, 21.0, color);
        x += w + 7.0;
    };
    write(&format!("Nv {}", player.level), PAPER);
    let bonus = ((player.class_mult(true) - 1.0) * 100.0).round() as i32;
    if bonus > 0 {
        write(&format!("+{bonus}%"), ORANGE);
    }
    match player.points {
        0 => {}
        1 => write("Tab: 1 ponto", GOLD),
        n => write(&format!("Tab: {n} pontos"), GOLD),
    }
    if player.class == ClassId::Knight {
        for i in 0..3 {
            let tint = if i < player.impacts { GOLD } else { FADED };
            let to = Rect::new(x + f32::from(i) * 9.0, 24.0, 9.0, 9.0);
            let source = Rect::new(GEM_EMPTY as f32 * 48.0, 0.0, 18.0, 18.0);
            sprites.piece(Sheet::Ui, source, to, tint);
        }
    }
}

fn swords(player: &Player, font: &Font, sprites: &Sprites, texts: &Texts) {
    let top = VIEW_H - 29.0;
    for (i, slot) in player.equipped.iter().enumerate() {
        let x = 4.0 + i as f32 * 27.0;
        let style = if i == player.active {
            SLOT_CHOSEN
        } else {
            SLOT
        };
        sprites.frame(style, Rect::new(x, top, 26.0, 26.0), WHITE);
        if let Some(id) = slot {
            sword_icon(sprites, *id as u32, x + 13.0, top + 13.0, 0.75);
        }
    }
    let Some(technique) = player.current_technique() else {
        return;
    };
    let x = 62.0;
    for i in 0..3_u8 {
        let left = x + f32::from(i) * 11.0;
        let part = match i.cmp(&player.charges) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Equal => f32::from(player.charge_hits) / 6.0,
            std::cmp::Ordering::Greater => 0.0,
        };
        // A joia enche de baixo para cima.
        let gem = |style: u32, part: f32| {
            let hidden = ((1.0 - part) * 18.0).round();
            let source = Rect::new(style as f32 * 48.0, hidden, 18.0, 18.0 - hidden);
            let to = Rect::new(left, top + 1.0 + hidden / 2.0, 9.0, 9.0 - hidden / 2.0);
            sprites.piece(Sheet::Ui, source, to, WHITE);
        };
        gem(GEM_EMPTY, 1.0);
        if part > 0.0 {
            gem(GEM_FULL, part);
        }
    }
    let name = &texts.sword(technique.sword()).technique;
    let color = if player.charges > 0 { PAPER } else { FADED };
    shade(x - 2.0, top + 13.0, font.width(name) as f32 + 5.0, 11.0);
    font.draw(name, x, top + 12.0, color);
}

/// O que a espada na mão guarda, acima dos espaços das espadas.
fn soul(world: &World, clock: u32, sprites: &Sprites) {
    let player = &world.player;
    let Some(sword) = player.sword() else { return };
    let y = VIEW_H - 38.0;
    // Cheio, o medidor pulsa.
    let beat = |full: bool| {
        if full {
            1.0 + (clock as f32 / 8.0).sin() * 0.10
        } else {
            1.0
        }
    };
    let row = |count: u8, most: u8, full: u32| {
        shade(3.0, y - 7.0, f32::from(most) * 12.0 + 3.0, 14.0);
        for i in 0..most {
            let frame = full + u32::from(i >= count);
            let x = 10.5 + f32::from(i) * 12.0;
            // A agulha ocupa só um canto do quadro.
            let (dx, dy, size) = if full == aura::NEEDLE {
                (-2.6, 2.2, 1.25)
            } else {
                (0.0, 0.0, 0.8)
            };
            let size = size * beat(count == most);
            aura::icon(sprites, frame, x + dx, y + dy, size, 0.0, 1.0);
        }
    };
    let soul = &player.soul;
    match sword {
        SwordId::VentoRaso => row(soul.wind, MAX_WIND, aura::WIND),
        SwordId::EspinhoDaRainha => row(soul.roses, MAX_ROSES, aura::ROSE),
        SwordId::QuebraMuro => {
            let level = match player.action {
                Action::Charge { t, .. } => charge_level(t),
                Action::Attack(ref a) => match a.gift {
                    laminas_core::soul::Gift::Charge(level) => level,
                    _ => 0,
                },
                _ => 0,
            };
            row(level, 3, aura::BLOCK);
        }
        SwordId::Agulha => {
            // Os pontos estão no inimigo: mostra o mais costurado por perto.
            let near = |p| laminas_core::math::Vec2::length(p - player.pos) < 140.0;
            let foes = world.enemies.iter().filter(|e| near(e.pos));
            let most = foes.map(|e| e.stitches).max().unwrap_or(0);
            row(most, MAX_STITCHES, aura::NEEDLE);
        }
        SwordId::LuaPartida => {
            shade(3.0, y - 7.0, 17.0, 14.0);
            let full = soul.moon == FULL_MOON;
            let frame = aura::MOON + u32::from(soul.moon);
            aura::icon(sprites, frame, 11.5, y, 0.95 * beat(full), 0.0, 1.0);
        }
        SwordId::Juramento => {
            shade(3.0, y - 7.0, 58.0, 14.0);
            let part = soul.filled(sword);
            let alpha = if part > 0.0 { 1.0 } else { 0.4 };
            aura::icon(
                sprites,
                aura::OATH,
                11.0,
                y,
                0.8 * beat(part >= 1.0),
                0.0,
                alpha,
            );
            bar(19.0, y - 2.5, 40.0, 5.0, part, ORANGE);
        }
    }
}

/// Uma espada na diagonal, com o centro em (`x`, `y`).
pub fn sword_icon(sprites: &Sprites, id: u32, x: f32, y: f32, scale: f32) {
    // O desenho começa na ponta do cabo; o meio da espada fica um pouco à frente do quadro.
    let look = Look {
        turn: -std::f32::consts::FRAC_PI_4,
        scale,
        ..Look::default()
    };
    sprites.draw(Sheet::Swords, id, (x - 20.0, y - 8.0), look);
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
