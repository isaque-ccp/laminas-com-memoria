use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId, SwordKind};
use laminas_core::lands::Realm;
use laminas_core::loadout::LESSON_COST;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::player::Player;
use laminas_core::progress::{MAX_SWORD_LEVEL, sword_xp_for_next, xp_for_next};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use macroquad::prelude::*;

use crate::app::App;
use crate::art;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::{Font, LINE};
use crate::forge;
use crate::gauges::{self, Trade};
use crate::hud::{
    BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PANEL, PANEL_CHOSEN, PAPER, SKY, SLOT,
    SLOT_CHOSEN, bar, blade_rarity, full_grade, item_icon, rarity_color, skill_icon, sword_icon,
};
use crate::moves;
use crate::naming::{self, piece_name};
use crate::scenery::scatter;
use crate::session::{fire_area, fire_trip_name, place_name};
use crate::screens::{
    CONFIRM_ITEMS, CONTINUE, DOOR_ITEMS, FULLSCREEN, PAUSE_ITEMS, RACK, SHAKE, Screen, VOLUME, shelf_of,
    title_items,
};
use crate::spoils::{Card, rival, sheet};
use crate::sprites::{Look, Sheet, Sprites};

const MIDDLE: f32 = VIEW_W / 2.0;

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    match &app.screen {
        // O mapa é desenhado por `atlas.rs`.
        Screen::Playing | Screen::Map | Screen::Quit => {}
        Screen::Title => title(app, font, sprites),
        Screen::Saves => saves(app, font, sprites),
        Screen::ConfirmErase => {
            backdrop(sprites, app.clock);
            panel(sprites, 50.0, 48.0, 220.0, 84.0);
            let question = format!("Apagar o save {}?", app.slot + 1);
            font.centered(&question, MIDDLE, 56.0, GOLD);
            font.centered("Os outros saves não mudam", MIDDLE, 70.0, PAPER);
            options(font, &CONFIRM_ITEMS, app.cursor, 94.0);
        }
        Screen::ClassSelect => crate::classpick::draw(app, font, sprites),
        Screen::Starter => starters(app, font, sprites),
        Screen::Backpack | Screen::ConfirmPieces => backpack(app,font,sprites),
        Screen::Inventory => inventory(app, font, sprites),
        Screen::Outfit => crate::outfit::draw(app, font, sprites),
        Screen::Skills | Screen::FirstSkill | Screen::FirstMod | Screen::NewMod => {
            crate::skillbook::draw(app, font, sprites)
        }
        Screen::Tree => crate::treebook::draw(app, font, sprites),
        Screen::Ascent => crate::ascents::draw(app, font, sprites),
        Screen::Status => crate::statbook::draw(app, font, sprites),
        Screen::Workshop | Screen::Recycle => workshop(app, font, sprites),
        Screen::Craft => crate::craft::draw(app, font, sprites),
        Screen::Chest(t, start) => {
            crate::chest::draw(app, font, sprites, t, app.clock.wrapping_sub(*start))
        }
        Screen::Paused => paused(app, font, sprites),
        Screen::Dialog(text) => {
            panel(sprites, 12.0, 114.0, 296.0, 60.0);
            font.paragraph(text, 22.0, 121.0, 276, PAPER);
            font.draw(
                "E",
                296.0,
                158.0,
                if (app.clock / 30).is_multiple_of(2) {
                    GOLD
                } else {
                    FADED
                },
            );
        }
        Screen::Victory => victory(app, font, sprites),
        Screen::Boon(boss) => boons(app, font, sprites, *boss),
        Screen::Door(boss) => door(app, font, sprites, *boss),
        Screen::Fire(trips) => fire(app, font, sprites, trips),
    }
}

pub(crate) fn panel(sprites: &Sprites, x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x + 2.0, y + 3.0, w, h, Color { a: 0.45, ..DARK });
    sprites.frame(PANEL, Rect::new(x, y, w, h), WHITE);
}

/// Uma lista centralizada, com a escolha atual em destaque.
fn options(font: &Font, items: &[&str], cursor: usize, y: f32) {
    for (i, item) in items.iter().enumerate() {
        let y = y + i as f32 * 13.0;
        if i == cursor {
            let half = font.width(item) as f32 / 2.0;
            brush(MIDDLE, y + 6.0, half + 20.0);
            font.centered(item, MIDDLE, y, GOLD);
            font.draw("→", MIDDLE - half - 12.0, y, GOLD);
        } else {
            font.centered(item, MIDDLE, y, PAPER);
        }
    }
}

/// Pincelada vermelha atrás da escolha atual.
fn brush(x: f32, y: f32, half: f32) {
    let red = Color::new(0.72, 0.13, 0.27, 0.86);
    for (dy, short) in [
        (-5.0, 9.0),
        (-3.0, 3.0),
        (-1.0, 0.0),
        (1.0, 2.0),
        (3.0, 5.0),
    ] {
        let shift = (dy * 1.7_f32).sin() * 3.0;
        draw_rectangle(
            x - half + short + shift,
            y + dy,
            (half - short) * 2.0,
            2.0,
            red,
        );
    }
}

/// O pôr do sol atrás do título, com pétalas ao vento.
fn backdrop(sprites: &Sprites, clock: u32) {
    let whole = Rect::new(0.0, 0.0, 640.0, 360.0);
    sprites.piece(
        Sheet::Title,
        whole,
        Rect::new(0.0, 0.0, VIEW_W, VIEW_H),
        WHITE,
    );
    // As três classes olham o vale, na beira do penhasco.
    for (class, x, y) in [(2, 1.0, 126.0), (0, 23.0, 127.0), (1, 45.0, 131.0)] {
        let frame = (class * 3 + 1) * 16 + (clock / 16 + class) % 4;
        let look = Look {
            tint: Color::new(0.74, 0.60, 0.80, 1.0),
            ..Look::default()
        };
        sprites.draw(Sheet::Player, frame, (x, y), look);
    }
    let t = clock as f32;
    for i in 0..34 {
        let n = scatter(i, 5);
        let speed = 0.25 + (n & 7) as f32 * 0.05;
        let phase = (n >> 8) as f32 % 50.0;
        let x = ((n % 401) as f32 - t * speed * 1.5).rem_euclid(VIEW_W + 30.0) - 15.0;
        let y = ((n >> 12) as f32 % 211.0 + t * speed).rem_euclid(VIEW_H + 20.0) - 10.0;
        let look = Look {
            turn: t / 24.0 + phase,
            scale: if i % 4 == 0 { 2.0 } else { 1.0 },
            ..Look::default()
        };
        let sway = (t / 30.0 + phase).sin() * 5.0;
        sprites.draw(
            Sheet::Fx,
            11 + i as u32 % 3,
            (x - 8.0, y + sway - 8.0),
            look,
        );
    }
}

/// O fundo escuro dos menus, com um desenho de ondas.
pub fn waves() {
    clear_background(Color::new(0.09, 0.07, 0.18, 1.0));
    let line = Color::new(0.16, 0.13, 0.30, 1.0);
    for row in 0..11 {
        for col in 0..=11 {
            let x = col as f32 * 30.0 - if row % 2 == 0 { 0.0 } else { 15.0 };
            let y = row as f32 * 18.0 + 12.0;
            for r in [14.0, 10.0, 6.0] {
                draw_circle_lines(x, y, r, 0.5, line);
            }
        }
    }
}

fn title(app: &App, font: &Font, sprites: &Sprites) {
    backdrop(sprites, app.clock);
    let logo = Sheet::Logo.size();
    let corner = (MIDDLE - logo.x / 2.0, 14.0);
    sprites.draw(Sheet::Logo, 0, corner, Look::default());
    let go_on = format!("{CONTINUE} save {}", app.slot + 1);
    let items: Vec<&str> = title_items(app.has_save())
        .iter()
        .map(|item| if *item == CONTINUE { &go_on } else { *item })
        .collect();
    options(font, &items, app.cursor, 88.0);
    if let Some(notice) = &app.notice {
        let lines = font.wrap(notice, 290);
        let top = VIEW_H - 6.0 - lines.len() as f32 * LINE;
        panel(
            sprites,
            8.0,
            top - 4.0,
            304.0,
            lines.len() as f32 * LINE + 7.0,
        );
        font.paragraph(notice, 15.0, top - 1.0, 290, LIFE);
    }
}

/// Três cartões lado a lado. `inside` desenha o conteúdo de cada um.
fn cards(sprites: &Sprites, cursor: usize, y: f32, h: f32, mut inside: impl FnMut(usize, f32)) {
    for i in 0..3 {
        let x = 8.0 + i as f32 * 103.0;
        let style = if i == cursor { PANEL_CHOSEN } else { PANEL };
        draw_rectangle(x + 2.0, y + 3.0, 98.0, h, Color { a: 0.45, ..DARK });
        sprites.frame(style, Rect::new(x, y, 98.0, h), WHITE);
        inside(i, x);
    }
}

/// Os três saves. Todos guardam uma partida no mesmo mundo.
fn saves(app: &App, font: &Font, sprites: &Sprites) {
    waves();
    font.centered("Escolha um save", MIDDLE, 1.0, GOLD);
    cards(sprites, app.cursor, 15.0, 152.0, |i, x| {
        let chosen = i == app.cursor;
        let middle = x + 49.0;
        draw_rectangle(x + 3.0, 18.0, 92.0, 51.0, DARK);
        let title = format!("Save {}", i + 1);
        font.centered(&title, middle, 70.0, if chosen { GOLD } else { PAPER });
        if app.locked[i].is_some() {
            font.big("!", middle, 32.0, 2.0, LIFE);
            font.centered("Outra versão", middle, 92.0, FADED);
            font.centered("Não abre", middle, 105.0, FADED);
            return;
        }
        let Some(save) = &app.saves[i] else {
            font.big("+", middle, 32.0, 2.0, if chosen { GOLD } else { FADED });
            font.centered("Vazio", middle, 92.0, FADED);
            if chosen {
                font.centered("Novo jogo", middle, 116.0, BREATH);
            }
            return;
        };
        let tint = if chosen {
            WHITE
        } else {
            Color::new(0.56, 0.52, 0.72, 1.0)
        };
        let column = art::portrait_column(save.class) as f32;
        let source = Rect::new(column * 192.0 + 5.0, 2.0, 182.0, 100.0);
        let to = Rect::new(x + 3.5, 18.0, 91.0, 50.0);
        sprites.piece(Sheet::Portraits, source, to, tint);
        let who = format!("{}  Nv {}", app.data.class(save.class).name, save.level);
        font.centered(&who, middle, 82.0, PAPER);
        let minutes = save.steps / 3600;
        let rows = [
            ("Tempo", format!("{}:{:02}", minutes / 60, minutes % 60)),
            ("Armas", format!("{}/{}", save.swords, SwordId::ALL.len())),
            ("Chefes", save.bosses.to_string()),
            ("Mapa", format!("{}%", (save.seen * 100.0).floor())),
        ];
        for (n, (label, value)) in rows.iter().enumerate() {
            let y = 99.0 + n as f32 * 13.0;
            font.draw(label, x + 9.0, y, FADED);
            font.draw(value, x + 89.0 - font.width(value) as f32, y, SKY);
        }
    });
    hint(
        font,
        if app.locked[app.cursor].is_some() {
            "X apagar   Esc voltar"
        } else if app.saves[app.cursor].is_some() {
            "Enter jogar   X apagar   Esc voltar"
        } else {
            "Enter começar   Esc voltar"
        },
    );
}

fn starters(app: &App, font: &Font, sprites: &Sprites) {
    waves();
    font.paragraph(&app.texts.smith_offer, 10.0, 3.0, 300, GOLD);
    cards(sprites, app.cursor, 29.0, 135.0, |i, x| {
        let class = app.session.as_ref().map(|s| s.world.player.class);
        let id = class.unwrap_or(ClassId::Ronin).starters()[i];
        if i == app.cursor {
            // Raios girando devagar atrás da espada escolhida.
            for k in 0..8 {
                let turn = app.clock as f32 / 90.0 + k as f32 * std::f32::consts::FRAC_PI_4;
                let (a, b) = (Vec2::from_angle(turn - 0.16), Vec2::from_angle(turn + 0.16));
                let center = vec2(x + 49.0, 49.0);
                let glow = Color { a: 0.20, ..GOLD };
                draw_triangle(center, center + a * 17.0, center + b * 17.0, glow);
            }
        }
        sword_icon(sprites, art::sword_frame(id, None), x + 49.0, 49.0, 1.0);
        let def = app.data.sword(id);
        font.centered(&def.name, x + 49.0, 67.0, PAPER);
        font.centered(kind_name(def.kind), x + 49.0, 78.0, SKY);
        font.paragraph(&app.texts.sword(id).style, x + 7.0, 91.0, 86, FADED);
    });
    hint(font, "← → escolher   Enter levar   Esc pensar melhor");
}

fn kind_name(kind: SwordKind) -> &'static str {
    match kind {
        SwordKind::Katana => "Katana",
        SwordKind::Greatsword => "Montante",
        SwordKind::Rapier => "Rapieira",
        SwordKind::Lance => "Lança",
        SwordKind::Daggers => "Adagas",
        SwordKind::Bow => "Arco",
        SwordKind::Staff => "Cajado",
        SwordKind::Pole => "Bastão",
        SwordKind::Fists => "Punhos",
    }
}

pub fn hint(font: &Font, text: &str) {
    font.centered(text, MIDDLE, VIEW_H - 14.0, FADED);
}

/// Escurece o jogo atrás de uma janela.
fn veil() {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.5, ..DARK });
}

fn paused(app: &App, font: &Font, sprites: &Sprites) {
    veil();
    // Sem espada não há golpes para lembrar, e a janela fica no meio.
    let sword = app.session.as_ref().and_then(|s| s.world.player.sword());
    let top = if sword.is_some() { 6.0 } else { 44.0 };
    if let Some(id) = sword {
        moves_of(app, font, sprites, id);
    }
    panel(sprites, 90.0, top, 140.0, 90.0);
    font.centered("Pausa", MIDDLE, top + 6.0, FADED);
    let volume = format!("{VOLUME}  ← {} →", app.settings.volume);
    let choice = |name: &str, on: bool| format!("{name}: {}", if on { "sim" } else { "não" });
    let shake = choice(SHAKE, app.settings.shake);
    let fullscreen = choice(FULLSCREEN, app.settings.fullscreen);
    let labels = PAUSE_ITEMS.map(|item| match item {
        VOLUME => volume.as_str(),
        SHAKE => shake.as_str(),
        FULLSCREEN => fullscreen.as_str(),
        other => other,
    });
    options(font, &labels, app.cursor, top + 21.0);
}

/// Os golpes da espada na mão, para lembrar no meio da luta.
fn moves_of(app: &App, font: &Font, sprites: &Sprites, id: SwordId) {
    const X: f32 = 52.0;
    let def = app.data.sword(id);
    let [one, two] = moves::branches(def.kind);
    panel(sprites, X - 12.0, 98.0, 240.0, 76.0);
    let origin = app.session.as_ref().and_then(|s| s.world.player.realm_of(id));
    let name = piece_name(Item::Weapon(id), origin, &app.data);
    naming::draw(font, &app.data, &name, X, 104.0, aura::color_of(id));
    let rows = [
        ("J K", one),
        ("J J K", two),
        ("K", moves::finisher(id)),
        ("Espaço", "No instante do golpe: tempo lento"),
    ];
    for (i, (keys, what)) in rows.into_iter().enumerate() {
        let y = 118.0 + i as f32 * 12.0;
        font.draw(keys, X, y, GOLD);
        font.draw(what, X + 44.0, y, PAPER);
        if keys == "K" {
            let after = X + 50.0 + font.width(what) as f32;
            font.draw("em quem quebrou", after, y, FADED);
        }
    }
}

fn inventory(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    waves();
    sprites.frame(PANEL, Rect::new(1.0, 14.0, 122.0, 152.0), WHITE);
    sprites.frame(PANEL, Rect::new(124.0, 14.0, 195.0, 152.0), WHITE);
    font.draw("Armas", 8.0, 1.0, GOLD);
    let xp = xp_for_next(player.level).map_or("máximo".to_string(), |cost| {
        format!("{}/{cost}", player.xp)
    });
    let status = format!(
        "{}  Nv {}  {xp}  Vida {}/{}",
        app.data.class(player.class).name,
        player.level,
        player.hp.ceil().min(player.max_hp.round()),
        player.max_hp.round()
    );
    let status = if font.width(&status) > 182 {
        format!(
            "Nv {}  {xp}  Vida {}/{}",
            player.level,
            player.hp.ceil().min(player.max_hp.round()),
            player.max_hp.round()
        )
    } else {
        status
    };
    font.draw(&status, 312.0 - font.width(&status) as f32, 1.0, FADED);

    for (i, id) in RACK.into_iter().enumerate() {
        let (row, col) = shelf_of(i);
        let at = Rect::new(
            8.0 + col as f32 * 22.4,
            17.0 + row as f32 * 26.0,
            20.4,
            22.0,
        );
        if col == 0 {
            // A cor do reino, na ponta da fila.
            let color = id.realm().map_or(FADED, realm_color);
            draw_rectangle(4.5, at.y + 1.0, 2.0, at.h - 2.0, color);
        }
        if app.cursor == i {
            draw_rectangle(at.x - 1.0, at.y - 1.0, at.w + 2.0, at.h + 2.0, GOLD);
        }
        let hand = player.equipped.iter().position(|s| *s == Some(id));
        let slot = if hand.is_some() { SLOT_CHOSEN } else { SLOT };
        sprites.frame(slot, at, WHITE);
        let middle = at.center();
        if !player.owned.contains(&id) {
            font.centered("?", middle.x, middle.y - 6.0, FADED);
            continue;
        }
        let frame = art::sword_frame(id, player.realm_of(id));
        sword_icon(sprites, frame, middle.x, middle.y, 0.55);
        draw_rectangle(at.x + 2.0, at.bottom() - 5.0, 4.0, 3.0, DARK);
        let gem = rarity_color(player.rarity(id));
        draw_rectangle(at.x + 2.5, at.bottom() - 4.5, 3.0, 2.0, gem);
        // As do viajante mostram no canto o reino da peça em uso.
        if let Some(realm) = id.traveler().then(|| player.realm_of(id)).flatten() {
            draw_rectangle(at.right() - 6.0, at.y + 2.0, 4.0, 4.0, DARK);
            draw_rectangle(at.right() - 5.0, at.y + 3.0, 2.0, 2.0, realm_color(realm));
        }
        if let Some(hand) = hand {
            font.draw(&(hand + 1).to_string(), at.x + 2.0, at.y - 1.0, GOLD);
        }
    }

    details(app, font, sprites, RACK[app.cursor.min(RACK.len() - 1)]);
}

/// Largura dos textos da espada no inventário.
const MEMORY_W: u32 = 182;
/// O chefe de cada reino, na ordem de `Realm`.
const BOSSES: [EnemyKind; 3] = [EnemyKind::Bragar, EnemyKind::Akane, EnemyKind::Murasaki];

/// O lado direito do inventário: uma espada e a memória dela.
fn details(app: &App, font: &Font, sprites: &Sprites, id: SwordId) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    const X: f32 = 132.0;
    const W: u32 = MEMORY_W;
    if !player.owned.contains(&id) {
        font.paragraph(&unknown(app, id), X, 20.0, W, FADED);
        hint(font, "Tab equipamento   Esc fechar");
        return;
    }
    let (def, text) = (app.data.sword(id), app.texts.sword(id));
    let name = piece_name(Item::Weapon(id), player.realm_of(id), &app.data);
    let memory = player.memory(id);
    let rarity = player.rarity(id);
    counts(font, &player.stock(Item::Weapon(id)), 12.0, 151.0, 15.0);
    let grade = match player.gear_of(id) {
        Some(gear) => format!("{}  Nv {}", blade_rarity(rarity), gear.level),
        None => blade_rarity(rarity).to_string(),
    };
    font.draw(&grade, 40.0, 1.0, rarity_color(rarity));
    let in_first = player.equipped[0] == Some(id);
    let keys = weapon_hint(in_first, app.status_view);
    if app.status_view && let Some(gear) = player.gear_of(id) {
        let note = copies_note(player.stock(Item::Weapon(id)).iter().sum());
        let lines = [note.as_str()];
        let card = Card {
            gear,
            against: None,
            set: None,
            trade: None,
            worn: player.bonus.sheet,
            new: false,
            footer: &lines,
            progress: None,
            page: app.page,
        };
        sheet(&card, &app.data, font, STATUS);
        hint(font, &keys);
        return;
    }
    sprites.frame(SLOT_CHOSEN, Rect::new(282.0, 16.0, 32.0, 32.0), WHITE);
    let frame = art::sword_frame(id, player.realm_of(id));
    sword_icon(sprites, frame, 298.0, 32.0, 0.95);
    naming::draw(font, &app.data, &name, X, 16.0, rarity_color(rarity));
    font.draw(&text.owner, X, 27.0, FADED);
    // Com o reino no nome, o tipo passa para a linha de baixo, longe do ícone.
    let kind = kind_name(def.kind);
    let after_name = X + font.width(&name) as f32 + 6.0;
    if after_name + font.width(kind) as f32 <= 278.0 {
        font.draw(kind, after_name, 16.0, SKY);
    } else {
        font.draw(kind, X + font.width(&text.owner) as f32 + 6.0, 27.0, SKY);
    }
    let progress =
        sword_xp_for_next(memory.level).map_or(1.0, |cost| memory.xp as f32 / cost as f32);
    bar(
        X,
        41.0,
        72.0,
        4.0,
        progress,
        if player.mastered(id) { GOLD } else { SKY },
    );
    let mastery = weapon_mastery(player, id);
    font.draw(&mastery, X + 76.0, 37.0, PAPER);

    let (teaches, state) = weapon_lesson(player, &app.data, id);
    font.draw(&teaches, X, 49.0, BREATH);
    let state_color = if player.mastered(id) || player.knows(SkillId::taught_by(id)) {
        GOLD
    } else {
        SKY
    };
    font.draw(&state, X + font.width(&teaches) as f32 + 6.0, 49.0, state_color);
    let y = font.paragraph(&text.effect, X, 60.0, W, FADED);
    let y = font.paragraph(&text.soul, X, y + 1.0, W, aura::color_of(id));
    let y = font.paragraph(&text.memory, X, y + 2.0, W, PAPER);
    if player.mastered(id) {
        font.paragraph(&text.secret, X, y + 1.0, W, GOLD);
    } else {
        font.paragraph("Domine a arma para ouvir o resto.", X, y + 3.0, W, FADED);
    }
    hint(font, &keys);
}

/// Onde a ficha da peça em uso aparece, no lugar da memória.
pub(crate) const STATUS: Rect = Rect {
    x: 128.0,
    y: 17.0,
    w: 187.0,
    h: 146.0,
};

/// Texto do domínio da espada (nível atual e progresso de XP).
pub(crate) fn weapon_mastery(player: &Player, id: SwordId) -> String {
    let memory = player.memory(id);
    match sword_xp_for_next(memory.level) {
        Some(cost) => format!("{}/{MAX_SWORD_LEVEL} ({}/{cost})", memory.level, memory.xp),
        None => format!("Dominada {}/{MAX_SWORD_LEVEL}", memory.level),
    }
}

/// Qual skill a espada ensina e quanto falta para dominá-la.
pub(crate) fn weapon_lesson(player: &Player, data: &GameData, id: SwordId) -> (String, String) {
    let skill = SkillId::taught_by(id);
    let teaches = format!("Ensina {}", data.skill(skill).name);
    let status = if player.mastered(id) {
        "aprendida".into()
    } else if player.knows(skill) {
        "já aprendida".into()
    } else {
        match MAX_SWORD_LEVEL - player.memory(id).level {
            1 => "falta 1 nível".into(),
            left => format!("faltam {left} níveis"),
        }
    };
    (teaches, status)
}

/// Os comandos da arma escolhida. Quem já está na primeira mão vai para a segunda.
fn weapon_hint(in_first: bool, status: bool) -> String {
    let hand = if in_first { "E mão 2" } else { "E mão 1" };
    let view = if status { "F memória" } else { "F ficha" };
    format!("{hand}   X cópias   {view}   Tab equipamento")
}

fn copies_note(copies: u32) -> String {
    let plural = if copies == 1 { "cópia" } else { "cópias" };
    format!("{copies} {plural}  /  X abre a mochila")
}

/// Onde procurar uma arma que ainda não veio.
fn unknown(app: &App, id: SwordId) -> String {
    let boss = |realm| app.data.enemy(BOSSES[realm as usize]).name.clone();
    if id.traveler() {
        return "Uma arma de viajante. Cai em qualquer lugar, em qualquer tema, no nível de quem a deixou.".into();
    }
    // Quem começa com outra arma não recebe do ferreiro todas as três.
    let class = app.session.as_ref().map(|s| s.world.player.class);
    let not_offered = class.is_some_and(|c| !c.starters().contains(&id));
    if SwordId::STARTERS.contains(&id) && not_offered {
        return "O ferreiro não ofereceu esta à sua classe. Depois de abrir os dois baús dele, ela passa a cair dos inimigos.".into();
    }
    match id.realm() {
        Some(realm) if id.exclusive() => format!(
            "A arma de {}. Cai às vezes quando o chefe perde, e com certeza na quinta vitória.",
            boss(realm)
        ),
        Some(realm) => format!(
            "Uma arma com o tema de {}. Cai em qualquer lugar, de qualquer inimigo, no nível de quem a deixou.",
            boss(realm)
        ),
        None => {
            "Uma espada que você ainda não encontrou. Os moradores da vila talvez saibam de algo."
                .into()
        }
    }
}

/// O que um amuleto faz, com o número dele.
pub(crate) fn power_text(kind: CharmKind, power: f32) -> String {
    let percent = (power * 100.0).round();
    match kind {
        CharmKind::Fang => format!("+{percent}% de dano"),
        CharmKind::Shell => format!("-{percent}% de dano recebido"),
        CharmKind::Heart => format!("+{power} de vida"),
        CharmKind::Wind => format!("+{power} de fôlego"),
        CharmKind::Thirst => format!("+{power} de vida por queda"),
        CharmKind::Luck => format!("+{percent}% de chance de prêmio"),
        CharmKind::Ember => format!("+{percent}% de dano na postura"),
        CharmKind::Tear => format!("+{percent}% em toda cura"),
        CharmKind::Scale => format!("-{percent}% no custo da esquiva"),
    }
}

/// A cor de cada reino.
pub(crate) fn realm_color(realm: Realm) -> Color {
    match realm {
        Realm::Forge => ORANGE,
        Realm::Blood => aura::CRIMSON,
        Realm::Venom => aura::VENOM,
    }
}

pub(crate) fn boon_icon(sprites: &Sprites, boon: Boon, (x, y): (f32, f32), scale: f32) {
    let look = Look {
        scale,
        ..Look::default()
    };
    sprites.draw(Sheet::Boons, boon as u32, (x - 8.0, y - 8.0), look);
}

/// Os três presentes de um chefe vencido.
fn boons(app: &App, font: &Font, sprites: &Sprites, boss: EnemyKind) {
    waves();
    let title = format!("{} deixou três presentes", app.data.enemy(boss).name);
    font.centered(&title, MIDDLE, 3.0, GOLD);
    font.centered("Você só pode levar um", MIDDLE, 15.0, PAPER);
    cards(sprites, app.cursor, 32.0, 128.0, |i, x| {
        let boon = Boon::offered(boss)[i];
        let text = app.texts.boon(boon);
        let chosen = i == app.cursor;
        let middle = x + 49.0;
        if chosen {
            let glow = 0.16 + (app.clock as f32 / 20.0).sin() * 0.05;
            draw_circle(middle, 57.0, 20.0, Color { a: glow, ..GOLD });
        }
        boon_icon(sprites, boon, (middle, 57.0), 2.0);
        font.centered(&text.name, middle, 80.0, if chosen { GOLD } else { PAPER });
        let y = font.paragraph(&text.effect, x + 7.0, 94.0, 86, BREATH);
        font.paragraph(&text.text, x + 7.0, y + 3.0, 86, FADED);
    });
    hint(font, "← → escolher   Enter levar");
}

/// De pé na porta do chefe depois de cair, ou ao voltar para o jogo.
fn door(app: &App, font: &Font, sprites: &Sprites, boss: EnemyKind) {
    veil();
    panel(sprites, 50.0, 44.0, 220.0, 96.0);
    font.centered("A porta do trono", MIDDLE, 51.0, FADED);
    font.centered(&app.data.enemy(boss).name, MIDDLE, 65.0, GOLD);
    if let Some(session) = &app.session {
        let need = session.world.fight_level(boss);
        let mine = session.world.player.level;
        let color = if mine >= need { BREATH } else { ORANGE };
        let text = format!("Nível recomendado {need}. Você está no {mine}");
        font.centered(&text, MIDDLE, 78.0, color);
    }
    options(font, &DOOR_ITEMS, app.cursor, 94.0);
    let text = [
        "Você está de vida cheia",
        "O que você venceu continua vencido",
    ][app.cursor.min(1)];
    font.centered(text, MIDDLE, 122.0, FADED);
}

/// As linhas da fogueira: ficar e os destinos.
fn fire_items(trips: &[u8]) -> Vec<String> {
    [STAY.to_string()]
        .into_iter()
        .chain(trips.iter().map(|&n| fire_trip_name(n)))
        .collect()
}

/// O que ainda falta acender neste mundo.
fn dark_note(dark: usize) -> String {
    match dark {
        0 => "Todas as fogueiras daqui estão acesas".into(),
        1 => "Falta achar 1 fogueira neste mundo".into(),
        n => format!("Faltam {n} fogueiras neste mundo"),
    }
}

/// Quantas linhas da fogueira cabem de uma vez.
const FIRE_ROWS: usize = 7;

/// A primeira linha à mostra, para a escolhida ficar no meio quando a lista não cabe.
fn first_row(cursor: usize, len: usize) -> usize {
    cursor.saturating_sub(FIRE_ROWS / 2).min(len.saturating_sub(FIRE_ROWS))
}

fn fire(app: &App, font: &Font, sprites: &Sprites, trips: &[u8]) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    let items = fire_items(trips);
    let refs: Vec<&str> = items.iter().map(String::as_str).collect();
    let rows = refs.len().min(FIRE_ROWS);
    let tall = 62.0 + rows as f32 * 13.0;
    let top = ((180.0 - tall) / 2.0).round();
    veil();
    panel(sprites, 44.0, top, 232.0, tall);
    font.centered("Fogueira", MIDDLE, top + 7.0, FADED);
    font.centered(&fire_trip_name(world.last_campfire), MIDDLE, top + 20.0, GOLD);
    let first = first_row(app.cursor, refs.len());
    let y = top + 38.0;
    options(font, &refs[first..first + rows], app.cursor - first, y);
    // Há mais linhas para cima ou para baixo.
    if first > 0 {
        font.draw("↑", 262.0, y, GOLD);
    }
    if first + rows < refs.len() {
        font.draw("↓", 262.0, y + (rows - 1) as f32 * 13.0, GOLD);
    }
    let home = world.place == Place::Village;
    let note = match app.cursor.checked_sub(1).and_then(|i| trips.get(i)) {
        None if home => "Aqui aparecem as que você já acendeu".into(),
        None => dark_note(world.dark_fires()),
        Some(0) => "De lá dá para ir a qualquer fogueira acesa".into(),
        Some(&n) if fire_area(n).is_some_and(Place::optional) => "Área opcional".into(),
        Some(&n)
            if home && matches!(world.fire_world(n), Some(Place::Crimson | Place::Swamp)) =>
        {
            world.fire_world(n).map_or("", place_name).to_string()
        }
        Some(_) => "Viajar até lá".into(),
    };
    font.centered(&note, MIDDLE, top + tall - 17.0, FADED);
}

const STAY: &str = "Continuar aqui";

fn victory(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    veil();
    panel(sprites, 30.0, 18.0, 260.0, 144.0);
    font.big("Vitória", MIDDLE, 28.0, 2.0, GOLD);
    font.paragraph(&app.texts.victory, 42.0, 58.0, 236, PAPER);
    let seconds = world.steps / 60;
    let time = format!("Tempo {}:{:02}", seconds / 60, seconds % 60);
    let deaths = format!("Mortes {}", world.deaths);
    let found = format!("Armas {}/{}", world.player.owned.len(), SwordId::ALL.len());
    for (i, line) in [time, deaths, found].iter().enumerate() {
        font.centered(line, MIDDLE, 98.0 + i as f32 * 12.0, SKY);
    }
    font.centered("Enter continuar explorando", MIDDLE, 142.0, FADED);
}

fn counts(font: &Font, stock: &[u32; 7], x: f32, y: f32, step: f32) {
    for (r, n) in Rarity::ALL.into_iter().zip(stock) {
        let x = x + step * r as usize as f32;
        let count = if *n > 99 && step < 20.0 {
            "99+".into()
        } else {
            n.to_string()
        };
        font.centered(&count, x, y, if *n == 0 { FADED } else { rarity_color(r) });
        draw_rectangle(x - step * 0.35, y + 11.0, step * 0.7, 1.0, rarity_color(r));
    }
}

fn backpack(app:&App,font:&Font,sprites:&Sprites) {
    use crate::backpack::{PAGE,COLS,FILTERS,SHEET,HINT,MENU_HINT,choices,look,status};
    let Some(s)=&app.session else{return};
    let p=&s.world.player;
    let bag=&app.backpack;
    let list=bag.list(p);
    let page=bag.index/PAGE;
    let pages=list.len.div_ceil(PAGE).max(1);
    let result=p.preview_pieces(&bag.marked).unwrap_or_default();
    waves();
    font.draw("Mochila",7.0,2.0,GOLD);
    let filter=match bag.from {
        Some(id) if bag.filter>=FILTERS.len()=>app.data.sword(id).name.as_str(),
        _=>FILTERS[bag.filter.min(FILTERS.len()-1)],
    };
    font.draw(&format!("F  {filter}  ({})",list.len),64.0,2.0,PAPER);
    let wallet=format!("{} fragmentos",p.workshop.fragments);
    font.draw(&wallet,313.0-font.width(&wallet) as f32,2.0,SKY);
    panel(sprites,3.0,17.0,169.0,127.0);
    for j in 0..PAGE {
        let at=page*PAGE+j;
        let x=11.0+(j%COLS) as f32*26.0;
        let y=24.0+(j/COLS) as f32*26.0;
        let rect=Rect::new(x,y,23.0,23.0);
        sprites.frame(SLOT,rect,Color{a:0.52,..WHITE});
        let Some(piece)=list.get(at) else {continue};
        let Some((item,rarity))=look(p,piece) else {continue};
        let c=rarity_color(rarity);
        let marked=bag.marked.contains(&piece);
        let tint=if marked {BREATH}else{c};
        draw_rectangle(x,y,23.0,23.0,Color{a:if marked {0.27}else{0.11},..tint});
        draw_rectangle_lines(x+0.5,y+0.5,22.0,22.0,1.3,Color{a:0.8,..tint});
        draw_rectangle(x+4.0,y+21.0,15.0,1.5,c);
        let origin=p.gear_by(piece).and_then(|g|g.origin);
        if p.gear_by(piece).is_some_and(|g|g.trades_life()) {
            gauges::ether_glow(sprites,item,(x+11.0,y+11.0),0.95,app.clock);
        }
        item_icon(sprites,(item,origin),(x+11.0,y+11.0),0.95);
        if p.protected(piece) {
            let lock=if p.favorite(piece){GOLD}else{PAPER};
            draw_rectangle(x+1.0,y+1.0,7.0,8.0,DARK);
            draw_rectangle_lines(x+2.8,y+2.0,3.4,4.0,1.4,lock);
            draw_rectangle(x+2.0,y+4.5,5.0,3.5,lock);
            draw_rectangle(x+4.0,y+5.5,1.0,1.5,DARK);
        }
        if marked {
            draw_rectangle(x+14.0,y,9.0,9.0,DARK);
            draw_line(x+15.0,y+4.0,x+18.0,y+7.0,1.7,BREATH);
            draw_line(x+17.5,y+7.0,x+22.0,y+1.5,1.7,BREATH);
        }
        if at==bag.index {
            draw_rectangle_lines(x-1.2,y-1.2,25.4,25.4,2.4,GOLD);
            for dx in [-1.0,21.0] {for dy in [-1.0,21.0] {draw_rectangle(x+dx,y+dy,3.0,3.0,PAPER);}}
        }
    }
    font.centered(&format!("Q  ←    {} / {}    →  R",page+1,pages),87.0,126.0,FADED);
    let chosen=list.get(bag.index);
    if let Some(piece)=chosen && let Some(gear)=p.gear_by(piece) {
        let against=rival(p,gear).filter(|r|r.id!=gear.id);
        let foot=status(p,&bag.marked,piece);
        let lines=[foot.as_str()];
        let trade=Trade::of(p,&app.data.loot,gear,against.as_ref());
        let card=Card{gear,against:against.as_ref(),set:crate::spoils::set_count(p,gear),trade,worn: p.bonus.sheet,new:false,footer:&lines,progress:None,page:app.page};
        sheet(&card,&app.data,font,SHEET);
    }else{
        panel(sprites,175.0,17.0,142.0,127.0);
        font.centered("Sem peças",246.0,70.0,PAPER);
        font.centered("F  Trocar filtro",246.0,87.0,FADED);
    }
    if let Some(open)=&bag.actions {
        let all=choices(p,&bag.marked,open.piece);
        let height=all.len() as f32*13.0+22.0;
        let top=81.0-height/2.0;
        draw_rectangle(3.0,17.0,169.0,127.0,Color{a:0.55,..DARK});
        panel(sprites,32.0,top,111.0,height);
        if let Some((item,rarity))=look(p,open.piece) {
            let origin=p.gear_by(open.piece).and_then(|g|g.origin);
            if p.gear_by(open.piece).is_some_and(|g|g.trades_life()) {
                gauges::ether_glow(sprites,item,(87.0,top+10.0),1.13,app.clock);
            }
            item_icon(sprites,(item,origin),(87.0,top+10.0),1.13);
            draw_rectangle(72.0,top+18.0,30.0,1.0,rarity_color(rarity));
        }
        for (i,choice) in all.iter().enumerate() {
            let y=top+19.0+i as f32*13.0;
            let here=i==open.cursor;
            if here {
                draw_rectangle(38.0,y,99.0,12.0,EMPTY);
                font.draw("→",42.0,y,GOLD);
            }
            let color=match (choice.blocked,here) {
                (Some(_),_)=>Color{a:0.55,..FADED},
                (None,true)=>GOLD,
                (None,false)=>PAPER,
            };
            font.draw(choice.label,56.0,y,color);
        }
    }
    if bag.note.is_empty(){
        font.draw(&format!("{} marcadas   →   +{} frag.",result.copies,result.fragments),7.0,148.0,if result.copies>0 {BREATH}else{FADED});
        font.draw("M  Armas    Tab  Equipar",184.0,148.0,PAPER);
    }else{font.centered(&bag.note,MIDDLE,148.0,SKY);}
    hint(font,if bag.actions.is_some() {MENU_HINT}else{HINT});
    if app.screen==Screen::ConfirmPieces {
        draw_rectangle(0.0,0.0,VIEW_W,VIEW_H,Color{a:0.8,..DARK});
        panel(sprites,30.0,24.0,260.0,132.0);
        font.centered("Reciclar a seleção?",MIDDLE,33.0,GOLD);
        font.centered(&format!("{} peças   →   {} fragmentos",result.copies,result.fragments),MIDDLE,49.0,SKY);
        let mut totals=[0;7];
        for &piece in &bag.marked{
            if let Some((_,rarity))=look(p,piece) {totals[rarity as usize]+=1;}
        }
        counts(font,&totals,57.0,68.0,34.0);
        font.centered("Inclui as marcações de todos os filtros.",MIDDLE,86.0,PAPER);
        font.centered("Não dá para desfazer.",MIDDLE,100.0,ORANGE);
        options(font,&["Voltar","Reciclar"],app.cursor,118.0);
    }
}

fn workshop(app: &App, font: &Font, sprites: &Sprites) {
    let Some(s) = &app.session else { return };
    let w = &s.world;
    let p = &w.player;
    if let Some(lesson_cursor) = app.work_lesson {
        workshop_lessons(app, font, sprites, lesson_cursor);
        return;
    }
    let items = forge::pieces(p);
    let selected = items.get(app.work_item).copied();
    let preview = p.salvage_preview();
    let f = w.fortune();
    waves();
    font.draw("Forja das Memórias", 9.0, 2.0, GOLD);
    let wallet = format!("{} fragmentos", p.workshop.fragments);
    font.draw(&wallet, 310.0 - font.width(&wallet) as f32, 2.0, SKY);
    panel(sprites, 156.0, 17.0, 160.0, 126.0);
    let mut upgrade = String::from(if selected.is_some() {
        "Grau máximo"
    } else {
        "Sem equipamentos"
    });
    let mut copy = String::from("Escolha uma arma");
    let next = selected.and_then(|t| p.upgrade_price(t));
    match selected {
        Some(id) if let Some(gear) = p.gear_by(id) => {
            if gear.cursed {
                upgrade = "Amaldiçoada".into();
            } else if let Some((r, cost)) = next {
                let grade = full_grade(gear.item, r, gear.ethereal);
                upgrade = format!("{grade} por {cost}");
            }
            if gear.sword().is_some() {
                copy = format!("Comum por {}", laminas_core::player::Player::COPY_COST);
            } else {
                copy = "Só para espadas".into();
            }
            let foot = forge::footer(p, gear, app.work_item, items.len());
            let lines = [foot.as_str()];
            let card = Card {
                gear,
                against: None,
                set: crate::spoils::set_count(p, gear),
                trade: Trade::of(p, &app.data.loot, gear, None),
                worn: p.bonus.sheet,
                new: false,
                footer: &lines,
                progress: None,
                page: app.page,
            };
            sheet(&card, &app.data, font, forge::SHEET);
        }
        _ => {
            panel(sprites, 4.0, 17.0, 149.0, 126.0);
            font.centered("Fale com o ferreiro", 78.0, 51.0, PAPER);
        }
    }
    let fortune = w
        .fortune_cost()
        .map_or("Máximo".into(), |n| format!("+25 por {n}"));
    let rows = [
        (
            "Reciclar sobras",
            format!("{} peças  →  +{}", preview.copies, preview.fragments),
            true,
        ),
        ("Fortuna permanente", fortune, true),
        ("Melhorar peça", upgrade, true),
        ("Criar cópia", copy, true),
        ("Aprender skill", forge::lesson_subtitle(w), w.flags.bragar),
        ("Criar", forge::orb_line(p), selected.is_some()),
        ("Conselho do ferreiro", String::new(), true),
    ];
    for (i, (title, value, open)) in rows.iter().enumerate() {
        let y = 19.5 + i as f32 * 18.0;
        let chosen = i == app.cursor;
        if chosen {
            draw_rectangle(
                162.0,
                y + 0.5,
                148.0,
                if i == forge::ROWS - 1 { 12.5 } else { 17.5 },
                EMPTY,
            );
            font.draw("→", 165.0, y, if *open { GOLD } else { FADED });
        }
        let title_color = match (chosen, *open) {
            (true, true) => GOLD,
            (false, true) => PAPER,
            _ => FADED,
        };
        let value_color = match (chosen, *open) {
            (true, true) => SKY,
            _ => FADED,
        };
        font.draw(title, 177.0, y, title_color);
        if !value.is_empty() {
            font.draw(value, 177.0, y + 9.0, value_color);
        }
    }
    let note = if !app.work_note.is_empty() {
        app.work_note.clone()
    } else {
        forge::note(app.cursor, f)
    };
    font.centered(&note, MIDDLE, 146.0, SKY);
    hint(font, forge::HINT);
    if app.screen == Screen::Recycle {
        draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.8, ..DARK });
        panel(sprites, 28.0, 26.0, 264.0, 128.0);
        font.centered(
            &format!("Reciclar {} peças?", preview.copies),
            MIDDLE,
            34.0,
            GOLD,
        );
        font.centered(
            &format!("Você recebe {} fragmentos", preview.fragments),
            MIDDLE,
            49.0,
            SKY,
        );
        let mut extra = [0u32; 7];
        for piece in p.leftovers() {
            if let Some((_, rarity)) = crate::backpack::look(p, piece) {
                extra[rarity as usize] += 1;
            }
        }
        counts(font, &extra, 57.0, 66.0, 34.0);
        font.centered(
            "Protegidas e peças épicas ou melhores ficam.",
            MIDDLE,
            85.0,
            PAPER,
        );
        font.centered("Não dá para desfazer.", MIDDLE, 98.0, ORANGE);
        options(font, &["Voltar", "Reciclar"], app.cursor, 117.0);
    }
}

/// A lista de skills de outras classes ensinadas na Forja.
fn workshop_lessons(app: &App, font: &Font, sprites: &Sprites, cursor: usize) {
    let Some(s) = &app.session else { return };
    let p = &s.world.player;
    let offered = forge::lessons(p.class);
    waves();
    font.draw("Forja: Aprender skill", 9.0, 2.0, GOLD);
    let wallet = format!("{} fragmentos", p.workshop.fragments);
    font.draw(&wallet, 310.0 - font.width(&wallet) as f32, 2.0, SKY);
    panel(sprites, 4.0, 17.0, 149.0, 126.0);
    panel(sprites, 156.0, 17.0, 160.0, 126.0);

    // Quatro por vez, em volta do cursor.
    let from = cursor / 4 * 4;
    for (i, &skill) in offered.iter().skip(from).take(4).enumerate() {
        let y = 24.0 + i as f32 * 28.0;
        let chosen = from + i == cursor;
        let known = p.knows(skill);
        if chosen {
            draw_rectangle(9.0, y - 1.0, 139.0, 25.0, EMPTY);
        }
        let icon_tint = if known {
            Color::new(0.70, 0.85, 0.72, 0.85)
        } else {
            WHITE
        };
        sprites.frame(
            if chosen { SLOT_CHOSEN } else { SLOT },
            Rect::new(12.0, y + 2.0, 20.0, 20.0),
            WHITE,
        );
        skill_icon(sprites, skill, (22.0, y + 12.0), 1.0, icon_tint);
        let def = app.data.skill(skill);
        let name_color = match (chosen, known) {
            (true, false) => GOLD,
            (false, false) => PAPER,
            (true, true) => BREATH,
            (false, true) => FADED,
        };
        font.draw(&def.name, 37.0, y + 1.0, name_color);
        let (sub, sub_color) = if known {
            ("Aprendida".to_string(), BREATH)
        } else if p.workshop.fragments >= LESSON_COST {
            (format!("{LESSON_COST} fragmentos"), SKY)
        } else {
            (format!("{LESSON_COST} fragmentos"), LIFE)
        };
        font.draw(&sub, 37.0, y + 11.5, sub_color);
    }

    if let Some(&skill) = offered.get(cursor) {
        let def = app.data.skill(skill);
        let known = p.knows(skill);
        sprites.frame(SLOT_CHOSEN, Rect::new(164.0, 24.0, 24.0, 24.0), WHITE);
        skill_icon(sprites, skill, (176.0, 36.0), 1.0, WHITE);
        font.draw(&def.name, 193.0, 24.0, GOLD);
        if let Some(class) = skill.class() {
            font.draw(&app.data.class(class).name, 193.0, 35.0, SKY);
        }
        let tags = forge::tag_line(&def.tags);
        font.draw(&tags, 164.0, 52.0, FADED);
        font.paragraph(&def.text, 164.0, 66.0, 146, PAPER);
        let (price, color) = if known {
            ("Já aprendida".into(), BREATH)
        } else if p.workshop.fragments >= LESSON_COST {
            (format!("Custo: {LESSON_COST} fragmentos"), GOLD)
        } else {
            (
                format!("Faltam {} fragmentos", LESSON_COST - p.workshop.fragments),
                LIFE,
            )
        };
        font.draw(&price, 164.0, 126.0, color);
    }

    // Só quatro aparecem por vez: a conta diz que há mais.
    let place = format!("{} de {}", cursor + 1, offered.len());
    font.centered(&place, 78.0, 133.0, FADED);

    let note = if !app.work_note.is_empty() {
        app.work_note.as_str()
    } else {
        "Skills aprendidas ficam disponíveis na aba Skills."
    };
    font.centered(note, MIDDLE, 146.0, SKY);
    hint(font, forge::LESSON_HINT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spoils::{Tone, layout, row_width};

    #[test]
    fn every_fire_has_a_name_that_fits() {
        use laminas_core::map::Marker;
        let font = crate::font::for_tests();
        let lands = crate::load_lands(&crate::root()).unwrap();
        let mut fires: Vec<_> = Place::AREAS.into_iter().flat_map(|p| p.fires().unwrap()).collect();
        for map in Place::ALL.into_iter().filter_map(|place| lands.map(place)) {
            fires.extend(map.markers().iter().filter_map(|(m, _)| match m {
                Marker::Campfire(n) => Some(*n),
                _ => None,
            }));
        }
        assert_eq!(fires.len(), usize::from(laminas_core::campfire::FIRES));
        let names: Vec<_> = fires.iter().map(|&n| crate::session::fire_name(n)).collect();
        for (i, name) in names.iter().enumerate() {
            assert!(font.width(name) <= 160, "{name}");
            assert!(*name != "Fogueira" && !names[..i].contains(name), "{name}");
        }
        for &n in &fires {
            let trip = fire_trip_name(n);
            // Cabe entre a seta da esquerda e os indicadores de rolagem em x = 262.
            assert!(font.width(&trip) <= 176, "{trip}: {}", font.width(&trip));
        }
        for text in [dark_note(0), dark_note(1), dark_note(2)] {
            assert!(font.width(&text) <= 220, "{text}");
        }
        assert!(font.width("De lá dá para ir a qualquer fogueira acesa") <= 220);
    }

    #[test]
    fn the_fire_list_always_shows_the_chosen_line() {
        use laminas_core::world::World;
        let root = crate::root();
        let mut world = World::new_game(
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            ClassId::Ronin,
            1,
        );
        // Acende todas as fogueiras (9 áreas + castelos + Carmesim + Pântano + vila).
        for place in Place::AREAS
            .into_iter()
            .chain([Place::Forge, Place::Crimson, Place::Palace, Place::Swamp, Place::Nest])
        {
            world.travel(place, &mut Vec::new());
            let fires: Vec<u8> = world
                .map
                .markers()
                .iter()
                .filter_map(|(m, _)| match m {
                    laminas_core::map::Marker::Campfire(n) => Some(*n),
                    _ => None,
                })
                .collect();
            for n in fires {
                let fire = world.map.first(laminas_core::map::Marker::Campfire(n)).unwrap();
                let open = [
                    laminas_core::math::vec2(0.0, laminas_core::map::TILE),
                    laminas_core::math::vec2(0.0, -laminas_core::map::TILE),
                    laminas_core::math::vec2(laminas_core::map::TILE, 0.0),
                    laminas_core::math::vec2(-laminas_core::map::TILE, 0.0),
                ]
                .into_iter()
                .map(|d| fire + d)
                .find(|p| !world.map.solid_at(*p))
                .unwrap();
                world.player.pos = open;
                world.step(&laminas_core::input::Input {
                    interact: true,
                    ..Default::default()
                });
            }
        }
        world.travel(Place::Village, &mut Vec::new());
        let fire0 = world.map.first(laminas_core::map::Marker::Campfire(0)).unwrap();
        world.player.pos = fire0 + laminas_core::math::vec2(0.0, laminas_core::map::TILE);
        world.step(&Default::default());
        let trips = world.fire_trips();
        // 9 áreas + 3 castelos + 2 Carmesim + 2 Pântano = 16 destinos, áreas em ordem de nível.
        assert_eq!(trips.len(), 16, "{trips:?}");
        let area_levels: Vec<u32> = trips
            .iter()
            .filter_map(|&n| fire_area(n)?.area_level())
            .collect();
        assert_eq!(area_levels, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        let items = fire_items(&trips);
        assert_eq!(items[1], "Beira da Mata – nível 1");
        assert_eq!(items[9], "Fundição Velha – nível 9");
        let rows = items.len().min(FIRE_ROWS);
        let tall = 62.0 + rows as f32 * 13.0;
        let top = ((180.0 - tall) / 2.0).round();
        assert!(top >= 0.0 && top + tall <= 180.0, "{top} + {tall}");

        for len in 1..=items.len() {
            for cursor in 0..len {
                let first = first_row(cursor, len);
                assert!((first..first + FIRE_ROWS).contains(&cursor));
                assert!(first + len.min(FIRE_ROWS) <= len);
            }
        }
        let font = crate::font::for_tests();
        assert!(font.has('↑') && font.has('↓'));
    }

    #[test]
    fn the_story_of_every_sword_fits_on_the_screen() {
        let font = crate::font::for_tests();
        let texts = crate::load_texts(&crate::root()).unwrap();
        for id in SwordId::ALL {
            let text = texts.sword(id);
            let lines = |t: &str, w: u32| font.wrap(t, w).len();
            assert_eq!(lines(&text.soul, MEMORY_W), 1, "{id:?}: {}", text.soul);
            let all = [&text.effect, &text.memory, &text.secret];
            let total: usize = all.iter().map(|t| lines(t, MEMORY_W)).sum();
            assert!(total <= 8, "{id:?} tem {total} linhas");
            assert!(font.width(&text.owner) <= 146, "{}", text.owner);
            // O tipo da arma cabe ao lado do dono quando o nome não deixa lugar.
            let data = crate::load_data(&crate::root()).unwrap();
            let kind = kind_name(data.sword(id).kind);
            assert!(font.width(&text.owner) + 6 + font.width(kind) <= MEMORY_W, "{id:?}");
            assert!(lines(&text.style, 86) <= 6, "{id:?} na mesa do ferreiro");
            // Na pausa, o golpe final divide a linha com a explicação.
            let finisher = font.width(moves::finisher(id)) + font.width("em quem quebrou");
            assert!(50 + finisher <= 216, "{id:?} na pausa");
        }
    }
    #[test]
    fn saves_and_weapon_pages_hold_the_new_names() {
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        for class in ClassId::ALL {
            let who = format!("{}  Nv 40", data.class(class).name);
            assert!(font.width(&who) <= 94, "{who}");
        }
        for id in SwordId::ALL.into_iter().filter(|id| id.traveler()) {
            for realm in Realm::ALL {
                let name = piece_name(Item::Weapon(id), Some(realm), &data);
                // Na memória, antes do ícone; e na pausa.
                assert!(font.width(&name) <= 146, "{name}");
            }
        }
    }

    #[test]
    fn every_label_of_the_weapons_screen_fits() {
        use laminas_core::gear::{Effect, Gear, Spot};
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        for (second, status) in [(false, false), (true, true)] {
            let text = weapon_hint(second, status);
            assert!(font.width(&text) <= 316, "{text}");
        }
        for rarity in Rarity::ALL {
            let top = format!("{}  Nv 99", blade_rarity(rarity));
            assert!(40 + font.width(&top) + 6 <= 312 - 182, "{top}");
        }
        let note = copies_note(9999);
        let max = (STATUS.w - 8.0) as u32;
        assert!(font.width(&note) <= max, "{note}");
        for id in SwordId::ALL {
            let origins: &[Option<Realm>] = if id.traveler() {
                &[None, Some(Realm::Forge), Some(Realm::Blood), Some(Realm::Venom)]
            } else {
                &[None]
            };
            for &origin in origins {
                for rarity in Rarity::ALL {
                    let effects: Vec<Option<Effect>> = if rarity >= Rarity::Mythic {
                        Effect::of(Item::Weapon(id)).iter().copied().map(Some).collect()
                    } else {
                        vec![None]
                    };
                    for effect in effects {
                        let mut gear = Gear::plain(1, Item::Weapon(id), rarity);
                        gear.level = 28;
                        gear.origin = origin;
                        gear.affixes = crate::spoils::tests::widest(&data, Spot::Weapon).0;
                        gear.effect = effect;
                        let lines = [note.as_str()];
                        let card = Card {
                            gear: &gear,
                            against: None,
                            set: None,
                            trade: None,
                            worn: Default::default(),
                            new: false,
                            footer: &lines,
                            progress: None,
                            page: 0,
                        };
                        let (rows, height) = layout(&card, &data, &font, STATUS);
                        assert!(height <= STATUS.h, "{id:?} {rarity:?} {effect:?}: {height}");
                        assert!(rows.iter().any(|r| r.text.contains("Nv 28")), "{rows:?}");
                        if effect.is_some() {
                            // Os status e o efeito aparecem inteiros.
                            assert!(rows.iter().any(|r| r.tone == Tone::Detail), "{effect:?}");
                        }
                        for row in &rows {
                            assert!(row_width(&font, row) <= max, "{}", row.text);
                        }
                    }
                }
            }
        }
        let app = {
            let root = crate::root();
            let (data, lands) = (crate::load_data(&root).unwrap(), crate::load_lands(&root).unwrap());
            let dir = std::env::temp_dir().join(format!("laminas-dicas-{}", std::process::id()));
            App::new(data, lands, crate::load_texts(&root).unwrap(), dir)
        };
        for id in SwordId::ALL {
            let hint = unknown(&app, id);
            assert!(font.wrap(&hint, MEMORY_W).len() <= 8, "{id:?}: {hint}");
            assert!(!hint.contains("força do reino"), "{hint}");
            assert!(!hint.contains("inimigo de lá"), "{hint}");
        }
    }

    #[test]
    fn what_each_boss_gives_fits_on_its_card() {
        let font = crate::font::for_tests();
        let root = crate::root();
        let (data, texts) = (
            crate::load_data(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
        );
        for boon in Boon::ALL {
            let text = texts.boon(boon);
            assert!(font.width(&text.name) <= 92, "{}", text.name);
            let lines = [&text.effect, &text.text].map(|t| font.wrap(t, 86).len());
            assert!(lines.iter().sum::<usize>() <= 5, "{boon:?}: {lines:?}");
        }
        // Os guardas cabem na barra do alto e no aviso da grade, que é um diálogo de cinco linhas.
        for kind in EnemyKind::VASSALS {
            let name = &data.enemy(kind).name;
            assert!(font.width(name) <= 110, "{name}");
            let text = texts.seal_closed.replace("GUARDA", name);
            assert!(font.wrap(&text, 276).len() <= 4, "{name}");
        }
        for lines in texts.signs.iter().chain(texts.villagers.iter().flatten()) {
            assert!(font.wrap(lines, 276).len() <= 4, "{lines}");
        }
    }

    #[test]
    fn the_weapon_page_says_what_it_teaches() {
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        let mut world = laminas_core::world::World::arena(
            data.clone(),
            ClassId::Ronin,
            SwordId::VentoRaso,
            1,
        );
        for id in SwordId::ALL {
            let skill = SkillId::taught_by(id);
            let skill_name = &data.skill(skill).name;
            let (teaches, status) = weapon_lesson(&world.player, &data, id);
            assert!(teaches.contains(skill_name), "{id:?}: {teaches}");
            assert!(
                status.contains("faltam 4 níveis"),
                "{id:?}: {status}"
            );
            assert!(
                font.width(&teaches) + 6 + font.width(&status) <= MEMORY_W,
                "{teaches} / {status}"
            );
            let mastery = weapon_mastery(&world.player, id);
            assert!(mastery.contains("1/5"), "{id:?}: {mastery}");
            assert!(font.width(&mastery) <= 74, "{mastery}");
        }
        // Perto de dominar (nível 4) mostra falta 1 nível e o progresso de XP.
        world.player.gain_sword_xp(SwordId::Agulha, 60 + 120 + 200 + 150);
        let (teaches, status) = weapon_lesson(&world.player, &data, SwordId::Agulha);
        assert!(teaches.contains("Mil Pontos"), "{teaches}");
        assert!(status.contains("falta 1 nível"), "{status}");
        let mastery = weapon_mastery(&world.player, SwordId::Agulha);
        assert!(mastery.contains("4/5") && mastery.contains("150/300"), "{mastery}");

        // Dominada mostra aprendida e 5/5.
        world.player.gain_sword_xp(SwordId::Juramento, 10_000);
        let (teaches, status) = weapon_lesson(&world.player, &data, SwordId::Juramento);
        assert!(teaches.contains("Investida"), "{teaches}");
        assert_eq!(status, "aprendida");
        assert!(weapon_mastery(&world.player, SwordId::Juramento).contains("5/5"));

        // Outra espada do mesmo reino ainda mostra o domínio próprio, mas avisa que a skill já foi aprendida.
        let (teaches, status) = weapon_lesson(&world.player, &data, SwordId::FioDaForja);
        assert!(teaches.contains("Investida"), "{teaches}");
        assert_eq!(status, "já aprendida");
        assert!(weapon_mastery(&world.player, SwordId::FioDaForja).contains("1/5"));
    }
}
