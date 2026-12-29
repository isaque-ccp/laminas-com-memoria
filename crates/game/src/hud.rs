use laminas_core::modifier::ModId;
use laminas_core::skill::SkillId;
use laminas_core::boss::BossMove;
use laminas_core::data::EnemyKind;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::enemy::{BURN_S, Enemy, EnemyState, MAX_STITCHES};
use laminas_core::tree::Pillar;
use laminas_core::gear::{Effect, Family, Gear, Slot};
use laminas_core::ground::Focus;
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::workshop::Item;
use laminas_core::map::Marker;
use laminas_core::math::ticks;
use laminas_core::player::{Action, Player};
use laminas_core::progress::xp_for_next;
use laminas_core::soul::{FULL_MOON, MAX_DROPS, MAX_ROSES, MAX_WIND, charge_level};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::art;
use crate::aura;
use crate::gauges::{self, BARS};
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::Font;
use crate::melee_fx;
use crate::session::Session;
use crate::sprites::{Look, Sheet, Sprites};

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
/// O número de mana embaixo de cada skill.
const COST: Color = Color::new(0.56, 0.78, 1.0, 1.0);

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
        // Só um portal fechado pede o botão: os abertos levam quem entra.
        Marker::Exit(_) => "E  Tocar o portal",
        Marker::Den(_) => "E  Abrir o baú do covil",
        Marker::Sign(_) => "E  Ler a placa",
        Marker::Shrine(_) => "E  Rezar",
        Marker::Clearing => "E  Chamar Akane de novo",
        Marker::Throne => "E  Chamar Murasaki de novo",
        Marker::Arena => "E  Chamar Bragar de novo",
        Marker::Lotus
        | Marker::Start
        | Marker::Spawn(_)
        | Marker::Champion(_)
        | Marker::Horde(_) => "",
    }
}

pub fn rarity_name(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Common => "comum",
        Rarity::Uncommon => "incomum",
        Rarity::Rare => "raro",
        Rarity::Epic => "épico",
        Rarity::Mythic => "mítico",
        Rarity::Celestial => "celestial",
        Rarity::Legendary => "lendário",
    }
}

/// O grau de uma peça, concordando com o nome dela: capuz épico, luvas épicas.
pub fn grade_name(item: Item, rarity: Rarity) -> &'static str {
    use CharmKind::{Heart, Thirst};
    use Family::{Blood, Forge, Venom};
    // Masculino, feminino e os dois plurais.
    let form = match item {
        Item::Weapon(_) => 1,
        Item::Amulet(Heart | Thirst) => 0,
        Item::Amulet(_) => 1,
        Item::Wear(Slot::Glove, _) => 3,
        Item::Wear(Slot::Boot, Blood) => 2,
        Item::Wear(Slot::Boot, _) => 3,
        Item::Wear(Slot::Belt, Forge | Venom) => 0,
        Item::Wear(Slot::Belt, _) => 1,
        Item::Wear(..) => 0,
    };
    let forms = match rarity {
        Rarity::Common => ["comum", "comum", "comuns", "comuns"],
        Rarity::Uncommon => ["incomum", "incomum", "incomuns", "incomuns"],
        Rarity::Rare => ["raro", "rara", "raros", "raras"],
        Rarity::Epic => ["épico", "épica", "épicos", "épicas"],
        Rarity::Legendary => ["lendário", "lendária", "lendários", "lendárias"],
        Rarity::Mythic => ["mítico", "mítica", "míticos", "míticas"],
        Rarity::Celestial => ["celestial", "celestial", "celestiais", "celestiais"],
    };
    forms[form]
}

/// O mesmo, contando que a peça etérea tem outro nome, sempre no singular: luva épica.
pub fn full_grade(item: Item, rarity: Rarity, ethereal: bool) -> &'static str {
    match item {
        Item::Wear(Slot::Helm | Slot::Belt, _) if ethereal => rarity_name(rarity),
        Item::Wear(..) if ethereal => blade_rarity(rarity),
        _ => grade_name(item, rarity),
    }
}

/// O mesmo, para uma arma.
pub fn blade_rarity(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Common => "comum",
        Rarity::Uncommon => "incomum",
        Rarity::Rare => "rara",
        Rarity::Epic => "épica",
        Rarity::Mythic => "mítica",
        Rarity::Celestial => "celestial",
        Rarity::Legendary => "lendária",
    }
}

pub fn rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Common => PAPER,
        Rarity::Uncommon => Color::new(0.44, 0.94, 0.54, 1.0),
        Rarity::Rare => Color::new(0.37, 0.71, 1.0, 1.0),
        Rarity::Epic => Color::new(0.81, 0.55, 1.0, 1.0),
        Rarity::Legendary => ORANGE,
        Rarity::Mythic => Color::new(1.0, 0.32, 0.4, 1.0),
        Rarity::Celestial => GOLD,
    }
}

/// Onde começam os espaços de skill, e o que vem depois deles.
const SKILLS_X: f32 = 101.0;
const AFTER_SKILLS: f32 = SKILLS_X + 61.0;

/// A linha do nível e dos pontos para gastar, embaixo das barras.
const STATUS_ROW: Rect = Rect { x: 0.0, y: 23.0, w: VIEW_W, h: 11.0 };
/// Onde começa o primeiro aviso: abaixo dessa linha, para um não cobrir o outro.
const TOAST_Y: f32 = 36.0;

/// Nível em que cada espaço de skill abre.
pub const SLOT_LEVELS: [u32; 3] = [1, 6, 14];
const SKILL_KEYS: [&str; 3] = ["L", "U", "O"];

/// O ícone de uma skill, com o centro em `at`. Com `scale` 1 ele tem 16 pixels.
pub fn skill_icon(sprites: &Sprites, id: SkillId, at: (f32, f32), scale: f32, tint: Color) {
    build_icon(sprites, art::skill_frame(id), at, scale, tint);
}

/// O ícone de um modificador. Na folha, eles vêm depois das skills.
#[allow(dead_code)]
pub fn mod_icon(sprites: &Sprites, id: ModId, at: (f32, f32), scale: f32, tint: Color) {
    build_icon(sprites, art::mod_frame(id), at, scale, tint);
}

fn build_icon(sprites: &Sprites, frame: u32, (x, y): (f32, f32), scale: f32, tint: Color) {
    let look = Look {
        tint,
        scale,
        ..Look::default()
    };
    sprites.draw(Sheet::Skills, frame, (x - 8.0, y - 8.0), look);
}

/// Um amuleto centrado em (`x`, `y`).
pub fn charm_icon(sprites: &Sprites, kind: CharmKind, (x, y): (f32, f32), scale: f32, tint: Color) {
    let look = Look {
        scale,
        tint,
        ..Look::default()
    };
    sprites.draw(Sheet::Loot, kind as u32, (x - 8.0, y - 8.0), look);
}

/// O quadro de uma peça de armadura ou anel.
pub fn wear_frame(slot: Slot, family: Family) -> u32 {
    slot as u32 * 4 + family as u32
}

/// O ícone de qualquer peça no mesmo tamanho aparente. Em `scale` 1, cabe em uns 20 pixels. `origin`
/// é o reino em que a peça nasceu.
pub fn item_icon(
    sprites: &Sprites,
    (item, origin): (Item, Option<Realm>),
    (x, y): (f32, f32),
    scale: f32,
) {
    match item {
        Item::Weapon(id) => sword_icon(sprites, art::sword_frame(id, origin), x, y, 0.62 * scale),
        Item::Amulet(kind) => charm_icon(sprites, kind, (x, y), 1.2 * scale, WHITE),
        Item::Wear(slot, family) => {
            let look = Look {
                scale: 1.2 * scale,
                ..Look::default()
            };
            let frame = wear_frame(slot, family);
            sprites.draw(Sheet::Wear, frame, (x - 8.0, y - 8.0), look);
        }
    }
}

/// O ícone de uma peça que se tem, com o brilho de quem troca vida por escudo.
pub fn gear_icon(sprites: &Sprites, gear: &Gear, at: (f32, f32), scale: f32, clock: u32) {
    if gear.trades_life() {
        gauges::ether_glow(sprites, gear.item, at, scale, clock);
    }
    item_icon(sprites, (gear.item, gear.origin), at, scale);
}

pub fn draw(session: &Session, font: &Font, sprites: &Sprites) {
    let player = &session.world.player;
    vitals(session, font, sprites);
    venom(player, session.clock, font);
    swords(session, font, sprites);
    soul(&session.world, session.clock, sprites);
    boss(session, font);
    // Antes dos avisos, que passam por cima dela por um instante.
    let sheet = crate::spoils::focused(session, font);

    for (i, (text, age)) in session.toasts.iter().enumerate() {
        let alpha = ((170 - age) as f32 / 30.0).min(1.0);
        let color = Color { a: alpha, ..GOLD };
        // Os avisos ficam no espaço que sobra ao lado da ficha.
        let room = sheet.map_or((0.0, VIEW_W), |area| {
            if area.x > VIEW_W / 2.0 {
                (0.0, area.x)
            } else {
                (area.right(), VIEW_W)
            }
        });
        let data = &session.world.data;
        let y = TOAST_Y + i as f32 * 16.0;
        let x = strip(font, sprites, text, room, y, color.a);
        crate::naming::draw(font, data, text, x, y - 1.0, color);
    }
    // Os cartões ficam do mesmo lado da ficha e repetiriam o que ela diz.
    if sheet.is_none() {
        crate::spoils::cards(session,sprites,font);
    }
    if session.celestial > 0 {
        tag(font, sprites, "Relíquia celestial!", 115.0, GOLD);
    }
    if !player.alive() {
        draw_rectangle(0.0, 70.0, VIEW_W, 40.0, Color { a: 0.75, ..DARK });
        font.centered("Você caiu", VIEW_W / 2.0, 77.0, LIFE);
        let bed = if session.world.boss_ahead().is_some() {
            "Você acorda na porta do chefe"
        } else {
            "A fogueira guarda o seu progresso"
        };
        font.centered(bed, VIEW_W / 2.0, 91.0, PAPER);
    } else if sheet.is_some() {
        // A ficha toma o lugar dos avisos do botão.
    } else if let Some(Focus::Marker(marker)) = session.world.focus() {
        tag(font, sprites, prompt(marker), 132.0, PAPER);
    } else if session.world.seal_ahead().is_some() {
        tag(font, sprites, "E  Tocar a grade", 132.0, PAPER);
    } else if session.world.finishable().is_some() {
        tag(font, sprites, "K  Golpe final", 132.0, GOLD);
    }
}

/// Texto centralizado sobre uma faixa, para ser lido em qualquer chão.
fn tag(font: &Font, sprites: &Sprites, text: &str, y: f32, color: Color) {
    tag_in(font, sprites, text, (0.0, VIEW_W), y, color);
}

/// Uma faixa no meio do espaço entre `from` e `to`, sem sair da tela.
fn tag_in(
    font: &Font,
    sprites: &Sprites,
    text: &str,
    room: (f32, f32),
    y: f32,
    color: Color,
) {
    let x = strip(font, sprites, text, room, y, color.a);
    font.draw(text, x, y - 1.0, color);
}

/// A faixa de um texto. Devolve onde ele começa.
fn strip(
    font: &Font,
    sprites: &Sprites,
    text: &str,
    (from, to): (f32, f32),
    y: f32,
    alpha: f32,
) -> f32 {
    let w = font.width(text) as f32 + 18.0;
    let back = Color {
        a: 0.92 * alpha,
        ..WHITE
    };
    let left = ((from + to - w) / 2.0).min(VIEW_W - w - 1.0).max(1.0).round();
    sprites.frame(STRIP, Rect::new(left, y - 1.0, w, 15.0), back);
    (left + w / 2.0 - font.width(text) as f32 / 2.0).round()
}

/// Faixa escura atrás dos textos dos cantos.
fn shade(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color { a: 0.6, ..DARK });
}

fn vitals(session: &Session, font: &Font, sprites: &Sprites) {
    let (world, clock) = (&session.world, session.clock);
    let player = &world.player;
    // O retrato é o próprio boneco, da cintura para cima.
    sprites.frame(SLOT_CHOSEN, Rect::new(3.0, 3.0, 28.0, 28.0), WHITE);
    let frame = (clock / 15 % 4) as f32;
    let source = Rect::new(
        frame * 64.0 + 10.0,
        art::player_row(player.class) as f32 * 192.0 + 4.0,
        44.0,
        44.0,
    );
    let hurt = matches!(player.action, Action::Hurt { .. });
    let tint = if hurt { LIFE } else { WHITE };
    sprites.piece(Sheet::Player, source, Rect::new(6.0, 6.0, 22.0, 22.0), tint);

    let no_mana = session.skill_hint.as_ref().is_some_and(|(_, text, age)| {
        (text == crate::session::NO_MANA || text == crate::session::NO_LIFE) && *age < 24
    });
    gauges::bars(player, &session.pulses, clock, no_mana);
    // A experiência fica embaixo do retrato, para as três barras terem a coluna.
    let xp = xp_for_next(player.level).map_or(1.0, |cost| player.xp as f32 / cost as f32);
    bar(3.0, 31.5, 28.0, 3.0, xp, SKY);

    // Na linha de baixo: nível, bônus da classe e pontos para gastar.
    let mut x = BARS + 2.0;
    let mut write = |text: &str, color: Color| {
        let w = font.width(text) as f32;
        shade(x - 2.0, STATUS_ROW.y, w + 5.0, STATUS_ROW.h);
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
        1 => write("1 ponto: Tab, Árvore", GOLD),
        n => write(&format!("{n} pontos: Tab, Árvore"), GOLD),
    }
    if player.ascent.is_none() && player.ascent_points > 0 {
        write("Ascendência: Tab", ORANGE);
    }
    if player.class == ClassId::Knight {
        for i in 0..3 {
            let tint = if i < player.impacts { GOLD } else { FADED };
            let to = Rect::new(x + f32::from(i) * 9.0, 24.0, 9.0, 9.0);
            let source = Rect::new(GEM_EMPTY as f32 * 48.0, 0.0, 18.0, 18.0);
            sprites.piece(Sheet::Ui, source, to, tint);
        }
    }
    crate::rulemark::draw(world, clock, sprites, x);
}

/// O medidor de veneno, que só aparece com veneno no corpo.
fn venom(player: &Player, clock: u32, font: &Font) {
    if player.venom <= 0.0 || !player.alive() {
        return;
    }
    let (text, color) = if player.sick {
        let beat = (clock / 10).is_multiple_of(2);
        ("Envenenado", if beat { PAPER } else { aura::VENOM })
    } else {
        ("Veneno", aura::VENOM)
    };
    // Em cima do que a espada guarda, longe dos avisos do alto da tela.
    let y = VIEW_H - 64.0;
    shade(3.0, y, 62.0, 17.0);
    font.draw(text, 5.0, y - 2.0, color);
    bar(4.0, y + 11.0, 60.0, 5.0, player.venom, aura::VENOM);
}

fn swords(session: &Session, font: &Font, sprites: &Sprites) {
    let player = &session.world.player;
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
            let frame = art::sword_frame(*id, player.realm_of(*id));
            sword_icon(sprites, frame, x + 13.0, top + 13.0, 0.75);
        }
    }
    gauges::flasks(session, font, sprites, top);
    // Os três espaços de skill depois dos frascos, sem subir além da faixa de baixo.
    let open = player.open_slots();
    for i in 0..3 {
        let sx = SKILLS_X + i as f32 * 20.0;
        let box_rect = Rect::new(sx, top, 18.0, 18.0);
        let rejected = session
            .skill_hint
            .as_ref()
            .is_some_and(|(s, _, age)| *s == i && *age < 16);
        // Embaixo de cada espaço: a tecla à esquerda e, à direita, o que a skill gasta.
        let key_box = |alpha: f32, key: Color, cost: Option<(&str, Color)>| {
            draw_rectangle(sx, top + 18.0, 18.0, 9.5, Color { a: alpha, ..DARK });
            match cost {
                None => font.centered(SKILL_KEYS[i], sx + 9.0, top + 16.0, key),
                Some((cost, color)) => {
                    font.draw(SKILL_KEYS[i], sx + 1.0, top + 16.0, key);
                    let right = sx + 17.0 - font.width(cost) as f32;
                    font.draw(cost, right, top + 16.0, color);
                }
            }
        };
        if i >= open {
            draw_rectangle(sx + 1.0, top + 1.0, 16.0, 16.0, Color { a: 0.78, ..DARK });
            let frame_tint = if rejected {
                Color { a: 0.90, ..ORANGE }
            } else {
                Color::new(0.78, 0.80, 0.90, 0.55)
            };
            sprites.frame(SLOT, box_rect, frame_tint);
            let level = format!("N{}", SLOT_LEVELS[i]);
            let level_color = Color::new(0.76, 0.78, 0.88, 1.0);
            font.centered(&level, sx + 9.0, top + 3.0, level_color);
            key_box(0.55, Color { a: 0.70, ..FADED }, None);
        } else if let Some(skill) = player.loadout.slots[i] {
            let ready = player.can_cast(i, &session.world.data);
            let frame_style = if i == 0 && ready { SLOT_CHOSEN } else { SLOT };
            let frame_tint = if rejected {
                ORANGE
            } else if ready {
                WHITE
            } else {
                Color::new(0.70, 0.70, 0.80, 0.65)
            };
            sprites.frame(frame_style, box_rect, frame_tint);
            let icon_tint = if ready {
                WHITE
            } else {
                Color::new(0.42, 0.42, 0.52, 0.75)
            };
            skill_icon(sprites, skill, (sx + 9.0, top + 9.0), 1.0, icon_tint);
            let key_color = if ready {
                if i == 0 { GOLD } else { PAPER }
            } else {
                FADED
            };
            let cost = player.mana_cost(i, &session.world.data).unwrap_or_default();
            // Zero é o Ki cheio ou Quarta Palavra pagando; Magia de Sangue mostra o custo em vida.
            let (cost, cost_color) = if cost == 0.0 {
                (if player.rule_ready() { "Ki" } else { "0" }.to_string(), GOLD)
            } else {
                let color = if !ready {
                    ORANGE
                } else if player.pillar(Pillar::BloodMagic) {
                    LIFE
                } else {
                    COST
                };
                (format!("{}", cost.round()), color)
            };
            key_box(0.82, key_color, Some((&cost, cost_color)));
        } else {
            draw_rectangle(sx + 1.0, top + 1.0, 16.0, 16.0, Color { a: 0.42, ..DARK });
            let frame_tint = if rejected {
                Color { a: 0.90, ..ORANGE }
            } else {
                Color::new(1.0, 1.0, 1.0, 0.40)
            };
            sprites.frame(SLOT, box_rect, frame_tint);
            let faded = Color { a: 0.82, ..FADED };
            key_box(0.55, faded, Some(("--", faded)));
        }
    }
    relic_mark(player, top);
    if let Some((_, text, age)) = &session.skill_hint {
        let left = crate::session::SKILL_HINT_LIFE.saturating_sub(*age);
        let alpha = (left as f32 / 20.0).min(1.0);
        let hx = AFTER_SKILLS;
        let w = font.width(text) as f32 + 6.0;
        draw_rectangle(hx - 2.0, top + 15.0, w, 11.0, Color { a: 0.76 * alpha, ..DARK });
        font.draw(text, hx + 1.0, top + 13.5, Color { a: alpha, ..PAPER });
    }
}

/// Um ponto colorido enquanto a Colheita, o Último Fio ou o Bastião fortalecem os golpes. Fica
/// depois dos espaços de skill.
fn relic_mark(player: &Player, top: f32) {
    let color = match player.relic_lit() {
        Some(Effect::Harvest) => BREATH,
        Some(Effect::LastThread) => LIFE,
        Some(Effect::Bastion) => GOLD,
        _ => return,
    };
    shade(AFTER_SKILLS, top + 2.0, 8.0, 8.0);
    draw_rectangle(AFTER_SKILLS + 1.5, top + 3.5, 5.0, 5.0, color);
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
    // Antes dos reinos: uma peça nascida neles continua mostrando o que a arma guarda.
    if let Some((count, most, full)) = melee_fx::kept(player, sword) {
        row(count, most, full);
        return;
    }
    match sword {
        SwordId::FimDeTarde => row(soul.string, laminas_core::soul::MAX_STRING, 23),
        SwordId::VelaDeOsso => row(soul.candles, laminas_core::soul::MAX_CANDLES, 25),
        SwordId::VentoRaso => row(soul.wind, MAX_WIND, aura::WIND),
        SwordId::EspinhoDaRainha => row(soul.roses, MAX_ROSES, aura::ROSE),
        SwordId::UltimaGota => row(soul.drops, MAX_DROPS, aura::BLOOD),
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
        id if player.realm_of(id) == Some(Realm::Venom) => {
            let near = |p| laminas_core::math::Vec2::length(p - player.pos) < 160.0;
            let foes = world.enemies.iter().filter(|e| near(e.pos));
            let most = foes.map(|e| e.doses).max().unwrap_or(0);
            row(most, player.max_doses(), aura::FANG);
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
        id if player.realm_of(id) == Some(Realm::Blood) => {
            row(u8::from(soul.thirsty()), 1, aura::BLOOD);
        }
        id if player.realm_of(id) == Some(Realm::Forge) => {
            // As da Forja mostram quanto fogo resta em quem está queimando por perto.
            let near = |p| laminas_core::math::Vec2::length(p - player.pos) < 160.0;
            let foes = world.enemies.iter().filter(|e| near(e.pos));
            let most = foes.map(|e| e.burning).max().unwrap_or(0);
            let part = most as f32 / ticks(BURN_S) as f32;
            shade(3.0, y - 7.0, 58.0, 14.0);
            let alpha = if most > 0 { 1.0 } else { 0.4 };
            aura::icon(sprites, aura::OATH, 11.0, y, 0.7, 0.0, alpha);
            bar(19.0, y - 2.5, 40.0, 5.0, part.min(1.0), ORANGE);
        }
        // As do viajante sem reino ainda não guardam nada.
        _ => {}
    }
}

/// Uma espada na diagonal, com o centro em (`x`, `y`).
pub fn sword_icon(sprites: &Sprites, id: u32, x: f32, y: f32, scale: f32) {
    // O desenho começa na ponta do cabo; o meio da espada fica um pouco à frente do quadro.
    let turn = -std::f32::consts::FRAC_PI_4;
    let look = Look {
        turn,
        scale,
        ..Look::default()
    };
    let lead = art::sword_lead(id) * scale;
    let (x, y) = (x + turn.cos() * lead, y + turn.sin() * lead);
    sprites.draw(Sheet::Swords, id, (x - 20.0, y - 8.0), look);
}

/// O nome e as barras de um guarda de castelo ou campeão de covil que já viu o jogador.
fn vassal(session: &Session, font: &Font) {
    let world = &session.world;
    let awake = |e: &&Enemy| {
        let still = matches!(e.state, EnemyState::Idle | EnemyState::Return { .. });
        (e.kind.vassal().is_some() || e.den.is_some()) && !still
    };
    // O mais próximo, e só enquanto a luta está por perto.
    let far = |e: &Enemy| (e.pos - world.player.pos).length();
    let near = world
        .enemies
        .iter()
        .filter(awake)
        .filter(|e| far(e) < VIEW_W);
    let Some(body) = near.min_by(|a, b| far(a).total_cmp(&far(b))) else {
        return;
    };
    let def = world.data.foe(body);
    let (x, w) = (VIEW_W - 116.0, 110.0);
    shade(x - 1.0, 1.0, w + 2.0, 12.0);
    font.draw(&def.name, x, 1.0, PAPER);
    bar(x, 13.0, w, 6.0, body.hp / def.hp, LIFE);
    bar(x, 20.0, w, 4.0, body.posture / def.posture, GOLD);
}

fn boss(session: &Session, font: &Font) {
    let Some(boss) = &session.world.boss else {
        vassal(session, font);
        return;
    };
    let mut enemies = session.world.enemies.iter();
    let Some(body) = enemies.find(|e| e.kind == boss.kind) else {
        return;
    };
    let def = session.world.data.enemy(body.kind);
    let (x, w) = (VIEW_W - 146.0, 140.0);
    shade(x - 1.0, 1.0, w + 2.0, 12.0);
    font.draw(&def.name, x, 1.0, PAPER);
    let stuck =
        body.kind == EnemyKind::Murasaki && matches!(body.state, EnemyState::Recover { .. });
    if (boss.move_ == BossMove::Rest || stuck) && !body.stunned() {
        let text = "aberto";
        font.draw(text, x + w - font.width(text) as f32, 1.0, BREATH);
    }
    bar(x, 13.0, w, 7.0, body.hp / def.hp, LIFE);
    // Marcas de onde começa cada fase que ainda falta.
    let data = &session.world.data;
    let marks: &[f32] = match body.kind {
        EnemyKind::Akane => &[data.akane.phase_two_at, data.akane.phase_three_at],
        EnemyKind::Murasaki => &[data.murasaki.phase_two_at, data.murasaki.phase_three_at],
        _ => &[data.boss.phase_two_at],
    };
    for mark in marks.iter().filter(|m| **m * def.hp < body.hp) {
        draw_rectangle((x + w * mark).round(), 14.0, 1.0, 5.0, DARK);
    }
    bar(x, 21.0, w, 4.0, body.posture / def.posture, GOLD);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_notices_start_below_the_points_box() {
        // O aviso de pontos fica na linha do nível, e a faixa dos avisos começa um pixel acima de si.
        assert!(TOAST_Y - 1.0 >= STATUS_ROW.bottom() + 1.0);
    }
}
