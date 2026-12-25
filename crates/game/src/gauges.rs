//! Os medidores da luta (vida com o escudo, fôlego, mana e os frascos) e o que o escudo, o gole e
//! as peças etéreas mostram no mundo e nos ícones.

use std::f32::consts::{FRAC_PI_4, TAU};

use laminas_core::flask::{DRINK_STEPS, FLASK_QUARTERS, FLASK_USES, FlaskKind};
use laminas_core::gear::{Effect, Gear, Slot};
use laminas_core::player::{Action, Player};
use laminas_core::workshop::Item;
use laminas_core::world::Event;
use macroquad::prelude::*;

use crate::aura;
use crate::font::Font;
use crate::hud::{
    self, BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PAPER, SLOT, SLOT_CHOSEN, bar,
};
use crate::session::Session;
use crate::sprites::{Look, Sheet, Sprites};

pub const MANA: Color = Color::new(0.32, 0.52, 0.92, 1.0);
/// O azul claro do escudo e de tudo que é etéreo.
pub const WARD: Color = Color::new(0.62, 0.90, 1.0, 1.0);
/// O fundo da parte do escudo na barra: vazio, ainda se vê que ele existe.
const WARD_EMPTY: Color = Color::new(0.13, 0.22, 0.42, 1.0);
/// Onde começam as barras, ao lado do retrato.
pub const BARS: f32 = 33.0;
/// Onde começam os frascos, depois dos espaços das espadas, e a distância entre os dois.
const FLASKS_X: f32 = 60.0;
const FLASK_STEP: f32 = 20.0;

fn with(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

fn liquid(kind: FlaskKind) -> Color {
    match kind {
        FlaskKind::Life => Color::new(1.0, 0.42, 0.40, 1.0),
        FlaskKind::Mana => Color::new(0.46, 0.72, 1.0, 1.0),
    }
}

/// O quadro de um frasco em `flasks.png`.
fn flask_frame(kind: FlaskKind, uses: u8) -> u32 {
    kind.index() as u32 * (u32::from(FLASK_USES) + 1) + u32::from(uses.min(FLASK_USES))
}

/// Um efeito do escudo em volta do jogador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WardFx {
    Broke,
    Rising,
    Full,
}

impl WardFx {
    pub fn life(self) -> u32 {
        match self {
            WardFx::Broke => 26,
            WardFx::Rising => 28,
            WardFx::Full => 20,
        }
    }
}

/// Em que passo cada coisa aconteceu pela última vez, para a HUD piscar.
#[derive(Default)]
pub struct Pulses {
    broke: Option<u32>,
    full: Option<u32>,
    refused: [Option<u32>; 2],
    filled: [Option<u32>; 2],
}

impl Pulses {
    pub fn hear(&mut self, event: &Event, clock: u32) {
        match *event {
            Event::WardBroken => self.broke = Some(clock),
            Event::WardFull => self.full = Some(clock),
            Event::FlaskRefused(kind) => self.refused[kind.index()] = Some(clock),
            Event::FlaskFilled(kind) => self.filled[kind.index()] = Some(clock),
            _ => {}
        }
    }
}

/// Quanto resta de um piscar de `span` passos, de 1 a 0.
fn since(stamp: Option<u32>, clock: u32, span: u32) -> Option<f32> {
    let age = clock.checked_sub(stamp?)?;
    (age < span).then(|| 1.0 - age as f32 / span as f32)
}

/// O comprimento de uma barra cresce com o que cabe nela, até um limite.
fn length(most: f32) -> f32 {
    (40.0 + most * 0.45).min(130.0)
}

/// As partes da barra de vida, por dentro do contorno: a da vida e, depois dela, a do escudo. A
/// divisão é a da vida e do escudo máximos, e nenhuma das duas some de tão pequena.
pub fn split(max_hp: f32, max_ward: f32) -> (f32, f32) {
    let total = max_hp + max_ward;
    let inside = length(total) - 2.0;
    if max_ward <= 0.0 {
        return (inside, 0.0);
    }
    let life = (inside * max_hp / total).round().clamp(3.0, inside - 3.0);
    (life, inside - life)
}

/// Um brilho que corre pela parte cheia de uma barra enquanto ela enche.
fn shimmer(x: f32, y: f32, w: f32, h: f32, clock: u32) {
    if w < 3.0 {
        return;
    }
    let at = x + (clock % 36) as f32 / 36.0 * (w - 2.0);
    draw_rectangle(at, y, 2.0, h, with(WHITE, 0.55));
}

/// Vida com o escudo, fôlego e mana, no alto à esquerda.
pub fn bars(player: &Player, pulses: &Pulses, clock: u32, no_mana: bool) {
    let (life, ward) = split(player.max_hp, player.max_ward);
    let part = player.hp / player.max_hp.max(1.0);
    // Com pouco de vida e escudo somados, a vida pulsa.
    let low = player.pool() / player.max_pool().max(1.0) < 0.3;
    let color = if low && (clock / 12).is_multiple_of(2) { ORANGE } else { LIFE };
    let (y, h) = (3.0, 8.0);
    bar(BARS, y, life + 2.0, h, part, color);
    if player.sipping(FlaskKind::Life).is_some() && part < 1.0 {
        shimmer(BARS + 1.0, y + 1.0, life * part, h - 2.0, clock);
    }
    if player.soul.owed > 0.0 {
        // A vida que os próximos golpes leves devolvem. Pisca antes de se perder.
        let drying = player.soul.drops_left() < 60 && (clock / 5).is_multiple_of(2);
        let from = life * part;
        let wide = (life * player.soul.owed / player.max_hp).min(life - from);
        let pink = with(aura::PINK, if drying { 0.35 } else { 1.0 });
        draw_rectangle(BARS + 1.0 + from, y + 1.0, wide, h - 2.0, pink);
    }
    if ward > 0.0 {
        shield_bar(player, pulses, clock, BARS + life + 1.0, y, ward);
    }

    let breath = (player.max_stamina * 0.6).min(120.0);
    let stamina = player.stamina / player.max_stamina;
    bar(BARS, 11.5, breath, 5.0, stamina, BREATH);

    let wide = length(player.max_mana);
    let mana = player.mana / player.max_mana.max(1.0);
    bar(BARS, 17.0, wide, 5.0, mana, MANA);
    if player.sipping(FlaskKind::Mana).is_some() && mana < 1.0 {
        shimmer(BARS + 1.0, 18.0, (wide - 2.0) * mana, 3.0, clock);
    }
    // Uma skill que não saiu por falta de mana acende o contorno dela.
    if no_mana && (clock / 4).is_multiple_of(2) {
        draw_rectangle_lines(BARS, 17.0, wide, 5.0, 2.0, ORANGE);
    }
}

/// A parte do escudo, que continua a barra de vida. `x` é a divisa entre as duas.
fn shield_bar(player: &Player, pulses: &Pulses, clock: u32, x: f32, y: f32, ward: f32) {
    let full = (player.ward / player.max_ward).clamp(0.0, 1.0);
    let inner = ward * full;
    bar(x, y, ward + 2.0, 8.0, full, WARD);
    draw_rectangle(x + 1.0 + inner, y + 1.0, ward - inner, 6.0, WARD_EMPTY);
    // A divisa fica marcada mesmo com as duas cheias.
    draw_rectangle(x, y, 1.0, 8.0, DARK);
    // Um filete claro por cima diz que isto é escudo, cheio ou vazio.
    draw_rectangle(x + 1.0, y - 0.5, ward, 1.0, with(WARD, 0.85));
    let rising = player.ward < player.max_ward && player.ward_waits() == 0;
    if rising {
        shimmer(x + 1.0, y + 1.0, inner, 6.0, clock);
        draw_rectangle(x + 0.5 + inner, y, 1.0, 8.0, WHITE);
    }
    if let Some(left) = since(pulses.broke, clock, 36) {
        // Quebrou: a parte inteira pisca entre o branco e o vazio, para não se ler como cheia.
        if (clock / 4).is_multiple_of(2) {
            draw_rectangle(x + 1.0, y + 1.0, ward, 6.0, with(WHITE, left));
        }
        draw_rectangle_lines(x, y - 1.0, ward + 2.0, 10.0, 2.0, with(WHITE, left));
    }
    if let Some(left) = since(pulses.full, clock, 18) {
        draw_rectangle(x + 1.0, y + 1.0, ward, 6.0, with(WHITE, left * 0.8));
    }
}

/// Os dois frascos, entre as espadas e as skills: o desenho com o nível, um ponto por uso, os
/// quartos até o próximo e a tecla.
pub fn flasks(session: &Session, font: &Font, sprites: &Sprites, top: f32) {
    let player = &session.world.player;
    let (pulses, clock) = (&session.pulses, session.clock);
    for (i, kind) in FlaskKind::ALL.into_iter().enumerate() {
        let x = FLASKS_X + i as f32 * FLASK_STEP;
        let flask = player.flasks[i];
        let color = liquid(kind);
        let drinking = match player.action {
            Action::Drink { t, kind: now } if now == kind => Some(t),
            _ => None,
        };
        let refused = since(pulses.refused[i], clock, 18);
        let style = if drinking.is_some() { SLOT_CHOSEN } else { SLOT };
        let tint = if refused.is_some() {
            ORANGE
        } else if flask.uses == 0 {
            Color::new(0.70, 0.70, 0.80, 0.65)
        } else {
            WHITE
        };
        sprites.frame(style, Rect::new(x, top, 18.0, 18.0), tint);
        if let Some(t) = drinking {
            let done = (t as f32 / DRINK_STEPS as f32).min(1.0);
            draw_rectangle(x + 1.0, top + 17.0 - 16.0 * done, 16.0, 16.0 * done, with(color, 0.4));
        }
        let look = Look::default();
        sprites.draw(Sheet::Flasks, flask_frame(kind, flask.uses), (x - 1.0, top - 0.5), look);
        // Um ponto por uso, enchendo de baixo para cima.
        for n in 0..FLASK_USES {
            let py = top + 10.0 - f32::from(n) * 4.0;
            draw_rectangle(x + 13.0, py, 4.0, 4.0, DARK);
            let fill = if n < flask.uses { color } else { EMPTY };
            draw_rectangle(x + 13.5, py + 0.5, 3.0, 3.0, fill);
            if n < flask.uses {
                draw_rectangle(x + 13.5, py + 0.5, 1.0, 1.0, PAPER);
            }
        }
        // Os quartos até o próximo uso. Cheio, não há o que mostrar.
        if flask.uses < FLASK_USES {
            draw_rectangle(x + 1.0, top + 14.5, 16.0, 3.0, DARK);
            for q in 0..FLASK_QUARTERS {
                let fill = if q < flask.quarters { GOLD } else { EMPTY };
                draw_rectangle(x + 1.5 + f32::from(q) * 3.83, top + 15.0, 3.33, 2.0, fill);
            }
        }
        if let Some(left) = player.sipping(kind) {
            draw_rectangle_lines(x, top, 18.0, 18.0, 2.0, with(color, (left * 4.0).min(1.0)));
        }
        if let Some(left) = since(pulses.filled[i], clock, 30) {
            draw_rectangle(x + 1.0, top + 1.0, 16.0, 16.0, with(WHITE, left * left * 0.8));
            draw_rectangle_lines(x - 1.0, top - 1.0, 20.0, 20.0, 2.0, with(GOLD, left));
        }
        draw_rectangle(x + 4.0, top + 18.0, 10.0, 9.5, with(DARK, 0.72));
        let key = if flask.uses > 0 { PAPER } else { FADED };
        font.centered(["1", "2"][i], x + 9.0, top + 16.0, key);
    }
}

/// O frasco na mão, subindo até a boca e virando durante o gole. `hand` é a mão do desenho.
pub fn drinking(player: &Player, hand: Vec2, sprites: &Sprites) {
    let Action::Drink { t, kind } = player.action else {
        return;
    };
    let way = player.facing.vec();
    let side = if way.x < -0.1 { -1.0 } else { 1.0 };
    let out = if way.x.abs() > 0.5 { 6.0 } else { 3.5 };
    let mouth = vec2(player.pos.x + side * out, player.pos.y - 7.0);
    let raised = (t as f32 / 9.0).min(1.0);
    let raised = raised * raised * (3.0 - 2.0 * raised);
    let at = hand + (mouth - hand) * raised;
    let look = Look {
        turn: -side * raised * 1.9,
        scale: 0.72,
        ..Look::default()
    };
    let uses = player.flasks[kind.index()].uses;
    sprites.draw(Sheet::Flasks, flask_frame(kind, uses), (at.x - 8.0, at.y - 8.0), look);
    // Gotas que escapam enquanto o líquido desce.
    if raised >= 1.0 {
        for i in 0..3 {
            let fall = ((t + i * 5) % 15) as f32 / 15.0;
            let x = mouth.x - side * (1.0 + i as f32);
            draw_rectangle(x, mouth.y + fall * 9.0, 1.0, 1.5, with(liquid(kind), 1.0 - fall));
        }
    }
}

/// Nos dois segundos depois do gole, faíscas da cor do frasco sobem pelo corpo.
pub fn sip_glow(player: &Player, clock: u32) {
    let at = vec2(player.pos.x, player.pos.y);
    for (n, kind) in FlaskKind::ALL.into_iter().enumerate() {
        let Some(left) = player.sipping(kind) else {
            continue;
        };
        let color = liquid(kind);
        let fade = (left * 3.0).min(1.0);
        let ring = 8.0 + n as f32 * 2.5;
        draw_ellipse_lines(at.x, at.y + 2.0, ring, ring * 0.4, 0.0, 1.0, with(color, 0.7 * fade));
        for i in 0..5 {
            let p = (clock as f32 / 42.0 + i as f32 * 0.2 + n as f32 * 0.1).fract();
            let x = at.x + ((i * 5 + n * 3) as f32 * 1.9).sin() * 9.0;
            let y = at.y - p * 20.0;
            let c = with(color, fade * (1.0 - p * p));
            // Uma cruz pequena: brilho, e não poeira.
            draw_rectangle(x - 1.5, y, 3.5, 0.5, c);
            draw_rectangle(x, y - 1.5, 0.5, 3.5, c);
            draw_rectangle(x - 0.5, y - 0.5, 1.5, 1.5, c);
        }
    }
}

/// Um contorno azul no desenho do jogador enquanto o escudo segura. Vem antes do desenho.
pub fn ward_rim(player: &Player, sprites: &Sprites, frame: u32, at: (f32, f32), look: Look, clock: u32) {
    if !player.alive() || player.ward <= 0.0 {
        return;
    }
    let part = (player.ward / player.max_ward.max(1.0)).clamp(0.0, 1.0);
    let pulse = 0.08 * (clock as f32 / 14.0).sin();
    let strong = (0.5 + 0.35 * part + pulse) * look.tint.a;
    for (reach, a) in [(1.0, strong * 0.3), (0.5, strong)] {
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            let rim = Look {
                white: true,
                tint: with(WARD, a),
                ..look
            };
            sprites.draw(Sheet::Player, frame, (at.0 + dx * reach, at.1 + dy * reach), rim);
        }
    }
}

/// O escudo quebrando, começando a voltar ou cheio de novo, em volta do jogador.
pub fn ward_effect(kind: WardFx, age: u32, player: &Player) {
    let at = vec2(player.pos.x, player.pos.y - 8.0);
    let p = age as f32 / kind.life() as f32;
    let around = |angle: f32, far: f32| at + Vec2::from_angle(angle) * far;
    match kind {
        WardFx::Broke => {
            if age < 5 {
                draw_circle(at.x, at.y, 13.0, with(WHITE, 0.55));
            }
            draw_circle_lines(at.x, at.y, 10.0 + 16.0 * p, 2.0, with(WARD, 1.0 - p));
            // Os cacos voam para fora, girando.
            for i in 0..9 {
                let angle = i as f32 * TAU / 9.0 + 0.2;
                let tip = around(angle, 9.0 + 22.0 * p.sqrt());
                let turn = angle + p * 5.0;
                let corner = |a: f32, r: f32| tip + Vec2::from_angle(turn + a) * r;
                let long = if i % 2 == 0 { 4.5 } else { 3.0 };
                let color = if i % 3 == 0 { WHITE } else { WARD };
                draw_triangle(
                    corner(0.0, long),
                    corner(2.3, 2.0),
                    corner(-2.3, 2.0),
                    with(color, 1.0 - p * p),
                );
            }
        }
        WardFx::Rising => {
            let a = (p * std::f32::consts::PI).sin();
            draw_circle_lines(at.x, at.y, 21.0 - 10.0 * p, 1.0, with(WARD, a));
            for i in 0..6 {
                let angle = i as f32 * TAU / 6.0 + p * 1.5;
                let (from, to) = (around(angle, 24.0 - 14.0 * p), around(angle, 19.0 - 12.0 * p));
                draw_line(from.x, from.y, to.x, to.y, 1.2, with(WARD, a));
            }
        }
        WardFx::Full => {
            draw_circle_lines(at.x, at.y, 11.0 + 6.0 * p, 1.5, with(WARD, 1.0 - p));
            for i in 0..4 {
                let spot = around(i as f32 * TAU / 4.0 + FRAC_PI_4, 11.0 + 5.0 * p);
                let c = with(WHITE, 1.0 - p);
                draw_rectangle(spot.x - 2.0, spot.y - 0.5, 4.0, 1.0, c);
                draw_rectangle(spot.x - 0.5, spot.y - 2.0, 1.0, 4.0, c);
            }
        }
    }
}

/// O brilho azul no ícone de quem troca vida por escudo. Vem antes do ícone, com o mesmo centro e a
/// mesma escala de `hud::item_icon`.
pub fn ether_glow(sprites: &Sprites, item: Item, (x, y): (f32, f32), scale: f32, clock: u32) {
    let (sheet, frame) = match item {
        Item::Wear(slot, family) => (Sheet::Wear, hud::wear_frame(slot, family)),
        Item::Amulet(kind) => (Sheet::Loot, kind as u32),
        Item::Weapon(_) => return,
    };
    let pulse = 0.5 + 0.5 * (clock as f32 / 18.0).sin();
    draw_circle(x, y, (8.5 + pulse) * scale, with(WARD, 0.16 + 0.1 * pulse));
    let look = Look {
        white: true,
        tint: WARD,
        scale: 1.2 * scale,
        ..Look::default()
    };
    for n in 0..8 {
        let way = Vec2::from_angle(n as f32 * FRAC_PI_4) * 0.9 * scale;
        sprites.draw(sheet, frame, (x - 8.0 + way.x, y - 8.0 + way.y), look);
    }
    let (sx, sy) = (x + 7.0 * scale, y - 7.0 * scale);
    let arm = (1.0 + 1.5 * pulse) * scale;
    draw_rectangle(sx - arm, sy - 0.5, arm * 2.0, 1.0, PAPER);
    draw_rectangle(sx - 0.5, sy - arm, 1.0, arm * 2.0, PAPER);
}

/// A vida que sai e o escudo que entra ao vestir uma peça, para este personagem.
fn traded(player: &Player, gear: &Gear) -> (f32, f32) {
    let whole = player.life_whole();
    let is_body = |g: &&Gear| g.effect == Some(Effect::EtherealBody);
    if is_body(&gear) {
        // O Corpo Etéreo leva o que as peças deixaram.
        let pieces: f32 = Slot::ALL
            .into_iter()
            .filter(|&slot| slot != Slot::Amulet)
            .filter_map(|slot| player.worn(slot)?.ward_trade(whole))
            .map(|(out, _)| out)
            .sum();
        return gear.ward_trade(whole - pieces).unwrap_or_default();
    }
    let (out, ward) = gear.ward_trade(whole).unwrap_or_default();
    match player.worn(Slot::Amulet).filter(is_body) {
        // Com o Corpo Etéreo a vida já é toda escudo: a peça só muda o quanto ele rende.
        Some(body) if gear.item.slot() != Some(Slot::Amulet) => {
            (0.0, ward - body.ward_trade(out).map_or(0.0, |(_, shield)| shield))
        }
        _ => (out, ward),
    }
}

/// O que a ficha diz da troca: a desta peça e a da que se compara.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trade {
    pub new: (f32, f32),
    pub old: Option<(f32, f32)>,
}

impl Trade {
    /// `None` quando nenhuma das duas troca vida por escudo.
    pub fn of(player: &Player, gear: &Gear, against: Option<&Gear>) -> Option<Trade> {
        let trades = gear.trades_life() || against.is_some_and(Gear::trades_life);
        trades.then(|| Trade {
            new: traded(player, gear),
            old: against.map(|old| traded(player, old)),
        })
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::gear::Family;
    use laminas_core::loot::{CharmKind, Rarity};
    use laminas_core::world::World;

    use super::*;

    fn world() -> World {
        let data = crate::load_data(&crate::root()).unwrap();
        World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1)
    }

    fn ethereal(world: &mut World, slot: Slot, rarity: Rarity) -> Gear {
        let mut gear = world.roll_gear(Item::Wear(slot, Family::Forge), rarity);
        gear.ethereal = true;
        gear.affixes.clear();
        gear
    }

    #[test]
    fn the_life_bar_grows_a_part_for_the_shield_only_when_there_is_one() {
        assert_eq!(split(100.0, 0.0), (length(100.0) - 2.0, 0.0));
        let (life, ward) = split(160.0, 305.0);
        assert_eq!(life + ward, length(465.0) - 2.0);
        assert!(ward > life * 1.7 && ward < life * 2.1, "{life} {ward}");
        // Com o Corpo Etéreo, a vida de 1 ainda aparece; um escudo mínimo também.
        assert!(split(1.0, 700.0).0 >= 3.0);
        assert!(split(700.0, 1.0).1 >= 3.0);
    }

    #[test]
    fn each_flask_and_each_use_has_its_frame() {
        let mut frames: Vec<u32> = FlaskKind::ALL
            .into_iter()
            .flat_map(|kind| (0..=FLASK_USES).map(move |uses| flask_frame(kind, uses)))
            .collect();
        frames.sort_unstable();
        assert_eq!(frames, (0..8).collect::<Vec<_>>());
    }

    #[test]
    fn a_pulse_fades_and_ends() {
        let mut pulses = Pulses::default();
        pulses.hear(&Event::FlaskRefused(FlaskKind::Mana), 100);
        assert_eq!(since(pulses.refused[1], 100, 10), Some(1.0));
        assert_eq!(since(pulses.refused[1], 105, 10), Some(0.5));
        assert_eq!(since(pulses.refused[1], 110, 10), None);
        assert_eq!(since(pulses.refused[0], 100, 10), None);
    }

    #[test]
    fn the_sheet_says_what_leaves_and_what_enters_for_this_character() {
        let mut w = world();
        let epic = ethereal(&mut w, Slot::Helm, Rarity::Epic);
        let plain = {
            let mut g = epic.clone();
            g.ethereal = false;
            g
        };
        let whole = w.player.life_whole();
        assert_eq!(Trade::of(&w.player, &plain, None), None);
        let alone = Trade::of(&w.player, &epic, None).unwrap();
        assert_eq!(alone.new, (whole * 0.15, whole * 0.15 * 1.27));
        assert_eq!(alone.old, None);
        // Uma peça comum contra a etérea vestida: a vida volta e o escudo sai.
        let back = Trade::of(&w.player, &plain, Some(&epic)).unwrap();
        assert_eq!((back.new, back.old), ((0.0, 0.0), Some(alone.new)));
    }

    #[test]
    fn the_ethereal_body_takes_what_the_pieces_left() {
        let mut w = world();
        let helm = ethereal(&mut w, Slot::Helm, Rarity::Common);
        let mut body = w.roll_gear(Item::Amulet(CharmKind::Fang), Rarity::Mythic);
        body.effect = Some(Effect::EtherealBody);
        body.affixes.clear();
        w.collect_gear(helm.clone(), &mut Vec::new());
        assert!(w.wear(helm.id));
        let whole = w.player.life_whole();
        let trade = Trade::of(&w.player, &body, None).unwrap();
        assert_eq!(trade.new, (whole * 0.85 - 1.0, whole * 0.85 * 1.30));
        // Vestido o corpo, a ficha de uma peça conta só a diferença no escudo, que pode cair.
        w.collect_gear(body.clone(), &mut Vec::new());
        assert!(w.wear(body.id));
        let glove = ethereal(&mut w, Slot::Glove, Rarity::Common);
        let after = Trade::of(&w.player, &glove, None).unwrap();
        assert_eq!(after.new.0, 0.0);
        let before = w.player.max_ward;
        w.collect_gear(glove.clone(), &mut Vec::new());
        assert!(w.wear(glove.id));
        let real = w.player.max_ward - before;
        assert!((after.new.1 - real).abs() < 0.01, "{} {real}", after.new.1);
        assert!(real < 0.0);
    }
}
