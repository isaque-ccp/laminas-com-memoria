use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, EnemyKind, SwordId, SwordKind};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity, WORN};
use laminas_core::progress::{MAX_SWORD_LEVEL, sword_xp_for_next, xp_for_next};
use laminas_core::technique::TechniqueId;
use laminas_core::workshop::{Item, Upgrade};
use macroquad::prelude::*;

use crate::app::{App, shelf};
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::{Font, LINE};
use crate::forge;
use crate::hud::{
    BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PANEL, PANEL_CHOSEN, PAPER, SKY, SLOT,
    SLOT_CHOSEN, bar, blade_rarity, charm_icon, rarity_color, rarity_name, sword_icon,
};
use crate::moves;
use crate::scenery::scatter;
use crate::screens::{
    CONFIRM_ITEMS, CONTINUE, DOOR_ITEMS, PAUSE_ITEMS, RACK, SHAKE, Screen, VOLUME, shelf_of,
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
        Screen::ClassSelect => classes(app, font, sprites),
        Screen::Starter => starters(app, font, sprites),
        Screen::Backpack | Screen::ConfirmPieces => backpack(app,font,sprites),
        Screen::Inventory => inventory(app, font, sprites),
        Screen::Charms => charms(app, font, sprites),
        Screen::Workshop | Screen::Recycle => workshop(app, font, sprites),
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
    }
}

fn panel(sprites: &Sprites, x: f32, y: f32, w: f32, h: f32) {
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
        let source = Rect::new(save.class as u32 as f32 * 192.0 + 5.0, 2.0, 182.0, 100.0);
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
        if app.saves[app.cursor].is_some() {
            "Enter jogar   X apagar   Esc voltar"
        } else {
            "Enter começar   Esc voltar"
        },
    );
}

fn classes(app: &App, font: &Font, sprites: &Sprites) {
    waves();
    font.centered("Escolha o seu espadachim", MIDDLE, 1.0, GOLD);
    cards(sprites, app.cursor, 15.0, 152.0, |i, x| {
        let id = ClassId::ALL[i];
        let def = app.data.class(id);
        let chosen = i == app.cursor;
        // Quem não está escolhido fica na sombra.
        let tint = if chosen {
            WHITE
        } else {
            Color::new(0.56, 0.52, 0.72, 1.0)
        };
        let source = Rect::new(i as f32 * 192.0 + 5.0, 2.0, 182.0, 100.0);
        draw_rectangle(x + 3.0, 18.0, 92.0, 51.0, DARK);
        sprites.piece(
            Sheet::Portraits,
            source,
            Rect::new(x + 3.5, 18.0, 91.0, 50.0),
            tint,
        );
        // O boneco do jogo anda na frente do retrato.
        let step = if chosen {
            4 + app.clock / 6 % 6
        } else {
            app.clock / 16 % 4
        };
        let corner = (x + 72.0, 44.0);
        sprites.draw(
            Sheet::Player,
            i as u32 * 48 + step,
            corner,
            Look {
                tint,
                ..Look::default()
            },
        );
        font.centered(&def.name, x + 49.0, 70.0, if chosen { GOLD } else { PAPER });
        font.centered(&format!("Vida {}", def.base_hp), x + 49.0, 81.0, LIFE);
        font.paragraph(app.texts.class(id), x + 7.0, 94.0, 86, FADED);
    });
    hint(font, "← → escolher   Enter confirmar   Esc voltar");
}

fn starters(app: &App, font: &Font, sprites: &Sprites) {
    waves();
    font.paragraph(&app.texts.smith_offer, 10.0, 3.0, 300, GOLD);
    cards(sprites, app.cursor, 29.0, 135.0, |i, x| {
        let id = SwordId::STARTERS[i];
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
        sword_icon(sprites, id as u32, x + 49.0, 49.0, 1.0);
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
    panel(sprites, 90.0, top, 140.0, 86.0);
    font.centered("Pausa", MIDDLE, top + 6.0, FADED);
    let volume = format!("{VOLUME}  ← {} →", app.settings.volume);
    let shake = format!(
        "{SHAKE}: {}",
        if app.settings.shake { "sim" } else { "não" }
    );
    let labels = PAUSE_ITEMS.map(|item| match item {
        VOLUME => volume.as_str(),
        SHAKE => shake.as_str(),
        other => other,
    });
    options(font, &labels, app.cursor, top + 26.0);
}

/// Os golpes da espada na mão, para lembrar no meio da luta.
fn moves_of(app: &App, font: &Font, sprites: &Sprites, id: SwordId) {
    const X: f32 = 52.0;
    let def = app.data.sword(id);
    let [one, two] = moves::branches(def.kind);
    panel(sprites, X - 12.0, 98.0, 240.0, 76.0);
    font.draw(&def.name, X, 104.0, aura::color_of(id));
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
        player.hp.ceil(),
        player.max_hp
    );
    let status = if font.width(&status) > 182 {
        format!(
            "Nv {}  {xp}  Vida {}/{}",
            player.level,
            player.hp.ceil(),
            player.max_hp
        )
    } else {
        status
    };
    font.draw(&status, 312.0 - font.width(&status) as f32, 1.0, FADED);

    for (i, id) in RACK.into_iter().enumerate() {
        let (row, col) = shelf_of(i);
        let at = Rect::new(
            8.0 + col as f32 * 22.4,
            17.0 + row as f32 * 21.2,
            20.4,
            19.4,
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
        sword_icon(sprites, id as u32, middle.x, middle.y, 0.55);
        draw_rectangle(at.x + 2.0, at.bottom() - 5.0, 4.0, 3.0, DARK);
        let gem = rarity_color(player.rarity(id));
        draw_rectangle(at.x + 2.5, at.bottom() - 4.5, 3.0, 2.0, gem);
        if let Some(hand) = hand {
            font.draw(&(hand + 1).to_string(), at.x + 2.0, at.y - 1.0, GOLD);
        }
    }

    let points = if player.points == 1 {
        "1 ponto livre".to_string()
    } else {
        format!("{} pontos livres", player.points)
    };
    font.draw(
        &points,
        8.0,
        102.0,
        if player.points > 0 { GOLD } else { FADED },
    );
    let stats = [
        ("Força", player.strength),
        ("Vigor", player.vigor),
        ("Fôlego", player.endurance),
    ];
    for (i, (name, value)) in stats.into_iter().enumerate() {
        let y = 116.0 + i as f32 * 12.0;
        let chosen = app.cursor == RACK.len() + i;
        if chosen {
            draw_rectangle(5.0, y, 114.0, 12.0, EMPTY);
        }
        font.draw(name, 20.0, y - 1.0, row_color(chosen, true));
        font.draw(&value.to_string(), 110.0, y - 1.0, PAPER);
    }

    match app.cursor {
        i if i < RACK.len() => details(app, font, sprites, RACK[i]),
        i => {
            let text = [
                "Força: cada ponto aumenta o dano em 4%.",
                "Vigor: cada ponto dá mais 8 de vida.",
                "Fôlego: cada ponto dá mais 6 de fôlego para esquivar e dar golpes pesados.",
            ][i - RACK.len()];
            font.paragraph(text, 132.0, 20.0, 180, PAPER);
            hint(font, "Enter gastar um ponto   Tab amuletos   Esc fechar");
        }
    }
}

fn row_color(chosen: bool, available: bool) -> Color {
    match (chosen, available) {
        (true, true) => GOLD,
        (false, true) => PAPER,
        _ => FADED,
    }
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
        hint(font, "Tab amuletos   Esc fechar");
        return;
    }
    let (def, text) = (app.data.sword(id), app.texts.sword(id));
    let memory = player.memory(id);
    let rarity = player.rarity(id);
    counts(font, &player.stock(Item::Weapon(id)), 12.0, 151.0, 15.0);
    let grade = format!(
        "{} +{}%",
        blade_rarity(rarity),
        ((player.edge(id) - 1.0) * 100.0).round()
    );
    font.draw(&grade, 40.0, 1.0, rarity_color(rarity));
    let in_first = player.equipped[0] == Some(id);
    let keys = weapon_hint(in_first, player.mastered(id), app.status_view);
    if app.status_view && let Some(gear) = player.gear_of(id) {
        let note = copies_note(player.stock(Item::Weapon(id)).iter().sum());
        let lines = [note.as_str()];
        let card = Card {
            gear,
            against: None,
            new: false,
            footer: &lines,
            progress: None,
        };
        sheet(&card, &app.data, font, STATUS);
        hint(font, &keys);
        return;
    }
    sprites.frame(SLOT_CHOSEN, Rect::new(282.0, 16.0, 32.0, 32.0), WHITE);
    sword_icon(sprites, id as u32, 298.0, 32.0, 0.95);
    font.draw(&def.name, X, 16.0, rarity_color(rarity));
    let kind = kind_name(def.kind);
    font.draw(kind, X + font.width(&def.name) as f32 + 6.0, 16.0, SKY);
    font.draw(&text.owner, X, 27.0, FADED);
    let progress =
        sword_xp_for_next(memory.level).map_or(1.0, |cost| memory.xp as f32 / cost as f32);
    bar(
        X,
        41.0,
        90.0,
        4.0,
        progress,
        if player.mastered(id) { GOLD } else { SKY },
    );
    let level = format!("{}/{MAX_SWORD_LEVEL}", memory.level);
    font.draw(&level, X + 95.0, 37.0, PAPER);

    let technique = TechniqueId::of(id);
    font.draw(&text.technique, X, 49.0, BREATH);
    let state = match (player.pinned == Some(technique), player.mastered(id)) {
        (true, _) => "fixada",
        (_, true) => "aprendida",
        _ => "",
    };
    font.draw(
        state,
        X + font.width(&text.technique) as f32 + 8.0,
        49.0,
        GOLD,
    );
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
const STATUS: Rect = Rect {
    x: 128.0,
    y: 17.0,
    w: 187.0,
    h: 146.0,
};

/// Os comandos da arma escolhida. Quem já está na primeira mão vai para a segunda.
fn weapon_hint(in_first: bool, mastered: bool, status: bool) -> String {
    let hand = if in_first { "E mão 2" } else { "E mão 1" };
    let pin = if mastered { "M fixar   " } else { "" };
    let view = if status { "F memória" } else { "F status" };
    format!("{hand}   {pin}X cópias   {view}   Tab amuletos")
}

fn copies_note(copies: u32) -> String {
    let plural = if copies == 1 { "cópia" } else { "cópias" };
    format!("{copies} {plural}  /  X abre a mochila")
}

/// Onde procurar uma arma que ainda não veio.
fn unknown(app: &App, id: SwordId) -> String {
    let boss = |realm| app.data.enemy(BOSSES[realm as usize]).name.clone();
    match id.realm() {
        Some(realm) if id.exclusive() => format!(
            "A arma de {}. Cai às vezes quando o chefe perde, e com certeza na quinta vitória.",
            boss(realm)
        ),
        Some(realm) => format!(
            "Uma arma do reino de {}. Qualquer inimigo de lá pode deixá-la cair, e os guardas do castelo mais ainda.",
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
fn realm_color(realm: Realm) -> Color {
    match realm {
        Realm::Forge => ORANGE,
        Realm::Blood => aura::CRIMSON,
        Realm::Venom => aura::VENOM,
    }
}

/// Onde começa cada reino na estante de amuletos.
const SHELF: f32 = 17.0;
const SHELF_H: f32 = 43.0;
/// Largura dos textos do amuleto.
const CHARM_W: u32 = 162;

/// A segunda página do inventário: a estante, com um reino por linha, e o amuleto escolhido.
fn charms(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    let bag = &player.bag;
    waves();
    sprites.frame(PANEL, Rect::new(1.0, 14.0, 138.0, 152.0), WHITE);
    sprites.frame(PANEL, Rect::new(140.0, 14.0, 179.0, 152.0), WHITE);
    font.draw("Amuletos", 8.0, 1.0, GOLD);
    let used = bag.worn().iter().flatten().count();
    let status = format!(
        "Fortuna {}    {} frag.    Em uso {used}/{WORN}",
        session.world.fortune(),
        player.workshop.fragments
    );
    font.draw(&status, 312.0 - font.width(&status) as f32, 1.0, FADED);

    for (row, realm) in Realm::ALL.into_iter().enumerate() {
        let y = SHELF + row as f32 * SHELF_H;
        let have = bag.set(realm);
        let color = if have >= 2 { realm_color(realm) } else { FADED };
        font.draw(&app.texts.set(realm).name, 8.0, y - 2.0, color);
        for n in 0..WORN {
            // Uma conta acesa para cada amuleto deste reino em uso.
            let x = 113.0 + n as f32 * 8.0;
            draw_circle(x, y + 5.0, 3.0, DARK);
            let tint = if n < have { realm_color(realm) } else { EMPTY };
            draw_circle(x, y + 5.0, 2.2, tint);
        }
        for (n, kind) in CharmKind::of(realm).enumerate() {
            let at = Rect::new(9.0 + n as f32 * 42.0, y + 12.0, 38.0, 28.0);
            let chosen = app.cursor == row * WORN + n;
            if chosen {
                draw_rectangle(at.x - 1.5, at.y - 1.5, at.w + 3.0, at.h + 3.0, GOLD);
            }
            let slot = if bag.wears(kind) { SLOT_CHOSEN } else { SLOT };
            sprites.frame(slot, at, WHITE);
            let middle = at.center();
            match bag.best(kind) {
                Some(best) => {
                    charm_icon(sprites, kind, (middle.x, middle.y), 1.0, WHITE);
                    let gem = rarity_color(best);
                    draw_rectangle(at.x + 3.0, at.bottom() - 6.0, 4.0, 3.0, DARK);
                    draw_rectangle(at.x + 3.5, at.bottom() - 5.5, 3.0, 2.0, gem);
                }
                None => font.centered("?", middle.x, middle.y - 6.0, FADED),
            }
        }
    }
    font.draw(
        "Bônus",
        8.0,
        149.0,
        if player.boons.is_empty() { FADED } else { GOLD },
    );
    for (n, boon) in player.boons.iter().enumerate() {
        boon_icon(sprites, *boon, (52.0 + n as f32 * 18.0, 156.0), 0.9);
    }

    const X: f32 = 149.0;
    let kind = shelf(app.cursor);
    let set = app.texts.set(kind.realm());
    let have = bag.set(kind.realm());
    draw_line(X, 128.0, X + 160.0, 128.0, 1.0, EMPTY);
    font.draw(&set.name, X, 129.0, realm_color(kind.realm()));
    for (n, (need, text)) in [(2, &set.two), (3, &set.three)].into_iter().enumerate() {
        let color = if have >= need { PAPER } else { FADED };
        let line = format!("{need}: {text}");
        font.draw(&line, X, 140.0 + n as f32 * 11.0, color);
    }
    let (def, text) = (app.data.loot.charm(kind), app.texts.charm(kind));
    let Some(best) = bag.best(kind) else {
        let text = format!(
            "Um amuleto que você ainda não encontrou. Costuma vir de: {}.",
            text.from
        );
        font.paragraph(&text, X, 20.0, CHARM_W, FADED);
        hint(font, "Setas escolher   M forja   Esc fechar");
        return;
    };
    charm_icon(sprites, kind, (298.0, 33.0), 2.0, WHITE);
    font.draw(&def.name, X, 16.0, GOLD);
    let state = if bag.wears(kind) {
        "em uso"
    } else {
        "guardado"
    };
    font.draw(state, X, 27.0, if bag.wears(kind) { BREATH } else { FADED });
    font.draw(rarity_name(best), X + 63.0, 27.0, rarity_color(best));
    font.draw(
        &power_text(kind, def.powers[best as usize]),
        X,
        41.0,
        rarity_color(best),
    );
    counts(font, &player.stock(Item::Amulet(kind)), X + 9.0, 57.0, 23.0);
    if kind == CharmKind::Luck {
        font.draw(
            &format!("+{} de Fortuna", best.coin_bonus()),
            X,
            68.0,
            BREATH,
        );
    }
    let y = font.paragraph(&text.text, X, 79.0, CHARM_W, PAPER);
    font.paragraph(&format!("De: {}", text.from), X, y, CHARM_W, FADED);
    let wear = match (bag.wears(kind), used < WORN) {
        (true, _) => "Enter tirar   ",
        (false, true) => "Enter usar   ",
        _ => "Tire um para usar este   ",
    };
    hint(font, &format!("{wear}M forja   Esc sair"));
}

fn boon_icon(sprites: &Sprites, boon: Boon, (x, y): (f32, f32), scale: f32) {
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
        let (need, mine) = (app.data.enemy(boss).level, session.world.player.level);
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

fn item_name(app: &App, item: Item) -> &str {
    match item {
        Item::Wear(..) => "Equipamento",
        Item::Weapon(id) => &app.data.sword(id).name,
        Item::Amulet(k) => &app.data.loot.charm(k).name,
    }
}


fn item_icon(sprites: &Sprites, item: Item, x: f32, y: f32) {
    match item {
        Item::Wear(..) => {}
        Item::Weapon(id) => sword_icon(sprites, id as u32, x, y, 0.77),
        Item::Amulet(k) => charm_icon(sprites, k, (x, y), 1.36, WHITE),
    }
}

fn backpack(app:&App,font:&Font,sprites:&Sprites) {
    use laminas_core::gear::Gear;
    use laminas_core::workshop::Piece;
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
        match item{
            Item::Wear(..)=>{}
            Item::Weapon(id)=>sword_icon(sprites,id as u32,x+11.0,y+11.0,0.64),
            Item::Amulet(k)=>charm_icon(sprites,k,(x+11.5,y+11.5),1.08,WHITE),
        }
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
    if let Some(piece)=chosen && let Some((item,rarity))=look(p,piece) {
        let gear=match piece {
            Piece::Gear(id)=>p.gear_by(id).cloned(),
            Piece::Charm{..}=>Some(Gear::plain(0,item,rarity)),
        };
        if let Some(gear)=gear {
            // A própria peça em uso não tem com o que se comparar.
            let against=rival(p,&gear).filter(|r|r.sword().is_none()||r.id!=gear.id);
            let foot=status(p,&bag.marked,piece);
            let lines=[foot.as_str()];
            let card=Card{gear:&gear,against:against.as_ref(),new:false,footer:&lines,progress:None};
            sheet(&card,&app.data,font,SHEET);
        }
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
            item_icon(sprites,item,87.0,top+10.0);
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
        font.draw("M  Armas    Tab  Amuletos",184.0,148.0,PAPER);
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
        Some(Upgrade::Gear(id)) if let Some(gear) = p.gear_by(id) => {
            if let Some((r, cost)) = next {
                upgrade = format!("{} por {cost}", blade_rarity(r));
            }
            copy = format!("Comum por {}", laminas_core::player::Player::COPY_COST);
            let foot = forge::footer(p, gear, app.work_item, items.len());
            let lines = [foot.as_str()];
            let card = Card {
                gear,
                against: None,
                new: false,
                footer: &lines,
                progress: None,
            };
            sheet(&card, &app.data, font, forge::SHEET);
        }
        Some(Upgrade::Charm(kind)) => {
            let item = Item::Amulet(kind);
            let r = p.bag.best(kind).unwrap_or(Rarity::Common);
            if let Some((r, cost)) = next {
                upgrade = format!("{} por {cost}", rarity_name(r));
            }
            panel(sprites, 4.0, 17.0, 149.0, 126.0);
            let col = rarity_color(r);
            font.centered(&format!("←  {}  →", item_name(app, item)), 78.0, 23.0, col);
            sprites.frame(SLOT_CHOSEN, Rect::new(13.0, 39.0, 32.0, 32.0), WHITE);
            item_icon(sprites, item, 29.0, 55.0);
            font.draw(rarity_name(r), 51.0, 40.0, col);
            let locked = p.workshop.favorites.contains(&item);
            font.draw(
                if locked { "Favorito" } else { "X  Proteger" },
                51.0,
                55.0,
                if locked { GOLD } else { PAPER },
            );
            counts(font, &p.stock(item), 19.0, 76.0, 20.0);
            let power = power_text(kind, app.data.loot.charm(kind).powers[r as usize]);
            font.centered(&power, 78.0, 100.0, BREATH);
            let place = format!("Item {} de {}", app.work_item + 1, items.len());
            font.centered(&place, 78.0, 118.0, FADED);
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
        ),
        ("Fortuna permanente", fortune),
        ("Melhorar peça", upgrade),
        ("Criar cópia", copy),
        ("Conselho do ferreiro", String::new()),
    ];
    for (i, (title, value)) in rows.iter().enumerate() {
        let y = 23.0 + i as f32 * 25.0;
        let chosen = i == app.cursor;
        if chosen {
            draw_rectangle(
                162.0,
                y - 1.0,
                148.0,
                if i == 4 { 13.0 } else { 24.0 },
                EMPTY,
            );
            font.draw("→", 165.0, y, GOLD);
        }
        font.draw(title, 177.0, y, if chosen { GOLD } else { PAPER });
        font.draw(value, 177.0, y + 11.0, if chosen { SKY } else { FADED });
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
        for kind in CharmKind::ALL {
            for (n, take) in extra.iter_mut().zip(p.surplus(kind)) {
                *n = n.saturating_add(take);
            }
        }
        counts(font, &extra, 57.0, 66.0, 34.0);
        font.centered(
            "Protegidas e armas épicas ou melhores ficam.",
            MIDDLE,
            85.0,
            PAPER,
        );
        font.centered("Não dá para desfazer.", MIDDLE, 98.0, ORANGE);
        options(font, &["Voltar", "Reciclar"], app.cursor, 117.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spoils::{Tone, layout, row_width};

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
            assert!(lines(&text.style, 86) <= 6, "{id:?} na mesa do ferreiro");
            // Na pausa, o golpe final divide a linha com a explicação.
            let finisher = font.width(moves::finisher(id)) + font.width("em quem quebrou");
            assert!(50 + finisher <= 216, "{id:?} na pausa");
        }
    }
    #[test]
    fn every_label_of_the_weapons_screen_fits() {
        use laminas_core::gear::{Affix, AffixKind, Effect, Gear, MAX_AFFIX_VALUE};
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        for (second, pin, status) in [(false, true, false), (true, true, true)] {
            let text = weapon_hint(second, pin, status);
            assert!(font.width(&text) <= 316, "{text}");
        }
        let note = copies_note(9999);
        let max = (STATUS.w - 8.0) as u32;
        assert!(font.width(&note) <= max, "{note}");
        for id in SwordId::ALL {
            for &effect in Effect::of(Item::Weapon(id)) {
                let mut gear = Gear::plain(1, Item::Weapon(id), Rarity::Celestial);
                let affix = |&kind| Affix {
                    kind,
                    tier: 5,
                    value: MAX_AFFIX_VALUE,
                };
                gear.affixes = AffixKind::SWORD[..4].iter().map(affix).collect();
                gear.effect = Some(effect);
                let lines = [note.as_str()];
                let card = Card {
                    gear: &gear,
                    against: None,
                    new: false,
                    footer: &lines,
                    progress: None,
                };
                let (rows, height) = layout(&card, &data, &font, STATUS);
                assert!(height <= STATUS.h, "{effect:?}: {height}");
                // Os status e o efeito aparecem inteiros.
                assert!(rows.iter().any(|r| r.tone == Tone::Detail), "{effect:?}");
                for row in &rows {
                    assert!(row_width(&font, row) <= max, "{}", row.text);
                }
            }
        }
    }

    #[test]
    fn what_each_charm_does_fits_on_the_screen() {
        let font = crate::font::for_tests();
        let root = crate::root();
        let (data, texts) = (
            crate::load_data(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
        );
        for kind in CharmKind::ALL {
            let (def, text) = (data.loot.charm(kind), texts.charm(kind));
            assert!(font.width(&def.name) <= 134, "{}", def.name);
            for power in def.powers {
                let power = power_text(kind, power);
                assert!(font.width(&power) <= 144, "{power}");
            }
            let lines = font.wrap(&text.text, CHARM_W).len();
            let from = font.wrap(&format!("De: {}", text.from), CHARM_W).len();
            assert!(lines + from <= 4, "{kind:?}: {lines} + {from} linhas");
        }
        for realm in Realm::ALL {
            let set = texts.set(realm);
            assert!(font.width(&set.name) <= 100, "{}", set.name);
            for line in [&set.two, &set.three] {
                assert!(font.width(&format!("3: {line}")) <= CHARM_W, "{line}");
            }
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
}
