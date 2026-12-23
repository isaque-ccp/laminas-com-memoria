use laminas_core::data::{ClassId, SwordId, SwordKind};
use laminas_core::progress::{MAX_SWORD_LEVEL, sword_xp_for_next, xp_for_next};
use laminas_core::technique::TechniqueId;
use macroquad::prelude::*;

use crate::app::App;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::{Font, LINE};
use crate::hud::{BREATH, DARK, EMPTY, FADED, GOLD, LIFE, PAPER, SKY, bar};
use crate::screens::{CONFIRM_ITEMS, PAUSE_ITEMS, SHAKE, Screen, VOLUME, title_items};
use crate::sprites::{Look, Sheet, Sprites};

const MIDDLE: f32 = VIEW_W / 2.0;

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    match &app.screen {
        Screen::Playing | Screen::Quit => {}
        Screen::Title => title(app, font, sprites),
        Screen::ConfirmNewGame => {
            backdrop(sprites, app.clock);
            panel(50.0, 48.0, 220.0, 84.0);
            font.centered("Já existe um jogo salvo", MIDDLE, 56.0, GOLD);
            font.centered("Começar outro apaga o progresso atual", MIDDLE, 70.0, PAPER);
            options(font, &CONFIRM_ITEMS, app.cursor, 94.0);
        }
        Screen::ClassSelect => classes(app, font, sprites),
        Screen::Starter => starters(app, font, sprites),
        Screen::Inventory => inventory(app, font, sprites),
        Screen::Paused => paused(app, font),
        Screen::Dialog(text) => {
            panel(12.0, 116.0, 296.0, 56.0);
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
        Screen::Victory => victory(app, font),
    }
}

fn panel(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, FADED);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, h - 2.0, DARK);
}

/// Uma lista centralizada, com a escolha atual em destaque.
fn options(font: &Font, items: &[&str], cursor: usize, y: f32) {
    for (i, item) in items.iter().enumerate() {
        let y = y + i as f32 * 13.0;
        if i == cursor {
            font.centered(item, MIDDLE, y, GOLD);
            let half = font.width(item) as f32 / 2.0;
            font.draw("→", MIDDLE - half - 12.0, y, GOLD);
        } else {
            font.centered(item, MIDDLE, y, PAPER);
        }
    }
}

/// Uma noite na floresta atrás do título.
fn backdrop(sprites: &Sprites, clock: u32) {
    clear_background(DARK);
    for (i, (x, y)) in [
        (24.0, 30.0),
        (70.0, 14.0),
        (118.0, 24.0),
        (196.0, 10.0),
        (244.0, 28.0),
        (290.0, 16.0),
        (150.0, 40.0),
        (312.0, 50.0),
    ]
    .into_iter()
    .enumerate()
    {
        if !(clock / 40 + i as u32).is_multiple_of(5) {
            draw_rectangle(x, y, 1.0, 1.0, FADED);
        }
    }
    let tint = Color::new(0.45, 0.42, 0.62, 1.0);
    for i in 0..18 {
        let look = Look {
            tint,
            ..Look::default()
        };
        let row = i % 2;
        let x = i as f32 * 19.0 - 14.0;
        let y = VIEW_H - 40.0 + (row * 10) as f32;
        sprites.draw(Sheet::Trees, 32.0, (i as u32 * 7 % 3, 0), (x, y), look);
    }
}

fn title(app: &App, font: &Font, sprites: &Sprites) {
    backdrop(sprites, app.clock);
    font.big("Lâminas", MIDDLE, 18.0, 3.0, PAPER);
    font.big("com Memória", MIDDLE, 50.0, 2.0, GOLD);
    // Três espadas ao lado do título, balançando de leve.
    for (i, (id, x)) in [(3, 36.0), (0, 60.0), (4, 244.0), (5, 268.0)]
        .into_iter()
        .enumerate()
    {
        let sway = ((app.clock as f32 / 50.0) + i as f32).sin() * 2.0;
        let look = Look {
            turn: -std::f32::consts::FRAC_PI_2,
            scale: 2.0,
            ..Look::default()
        };
        sprites.draw(Sheet::Swords, 16.0, (0, id), (x, 40.0 + sway), look);
    }
    options(font, title_items(app.has_save), app.cursor, 88.0);
    if let Some(notice) = &app.notice {
        let lines = font.wrap(notice, 290);
        let top = VIEW_H - 6.0 - lines.len() as f32 * LINE;
        panel(8.0, top - 4.0, 304.0, lines.len() as f32 * LINE + 7.0);
        font.paragraph(notice, 15.0, top - 1.0, 290, LIFE);
    }
}

/// Três cartões lado a lado. `inside` desenha o conteúdo de cada um.
fn cards(cursor: usize, y: f32, h: f32, mut inside: impl FnMut(usize, f32)) {
    for i in 0..3 {
        let x = 8.0 + i as f32 * 103.0;
        let border = if i == cursor { GOLD } else { EMPTY };
        draw_rectangle(x, y, 98.0, h, border);
        draw_rectangle(x + 1.0, y + 1.0, 96.0, h - 2.0, DARK);
        inside(i, x);
    }
}

fn classes(app: &App, font: &Font, sprites: &Sprites) {
    clear_background(DARK);
    font.centered("Escolha o seu espadachim", MIDDLE, 4.0, GOLD);
    cards(app.cursor, 20.0, 144.0, |i, x| {
        let id = ClassId::ALL[i];
        let def = app.data.class(id);
        let look = Look {
            scale: 2.0,
            ..Look::default()
        };
        let walk = if i == app.cursor {
            1 + app.clock / 9 % 4
        } else {
            0
        };
        sprites.draw(
            Sheet::Player,
            16.0,
            (walk, i as u32 * 3),
            (x + 41.0, 33.0),
            look,
        );
        font.centered(&def.name, x + 49.0, 60.0, PAPER);
        font.centered(&format!("Vida {}", def.base_hp), x + 49.0, 72.0, LIFE);
        font.paragraph(app.texts.class(id), x + 6.0, 86.0, 87, FADED);
    });
    hint(font, "← → escolher   Enter confirmar   Esc voltar");
}

fn starters(app: &App, font: &Font, sprites: &Sprites) {
    font.paragraph(&app.texts.smith_offer, 10.0, 3.0, 300, GOLD);
    cards(app.cursor, 29.0, 135.0, |i, x| {
        let id = SwordId::STARTERS[i];
        let look = Look {
            turn: -std::f32::consts::FRAC_PI_4,
            scale: 2.0,
            ..Look::default()
        };
        sprites.draw(Sheet::Swords, 16.0, (0, id as u32), (x + 41.0, 41.0), look);
        let def = app.data.sword(id);
        font.centered(&def.name, x + 49.0, 66.0, PAPER);
        font.centered(kind_name(def.kind), x + 49.0, 77.0, SKY);
        font.paragraph(&app.texts.sword(id).style, x + 6.0, 90.0, 87, FADED);
    });
    hint(font, "← → escolher   Enter levar   Esc pensar melhor");
}

fn kind_name(kind: SwordKind) -> &'static str {
    match kind {
        SwordKind::Katana => "Katana",
        SwordKind::Greatsword => "Montante",
        SwordKind::Rapier => "Rapieira",
    }
}

fn hint(font: &Font, text: &str) {
    font.centered(text, MIDDLE, VIEW_H - 14.0, FADED);
}

fn paused(app: &App, font: &Font) {
    panel(90.0, 44.0, 140.0, 92.0);
    font.centered("Pausa", MIDDLE, 50.0, FADED);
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
    options(font, &labels, app.cursor, 70.0);
}

fn inventory(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    clear_background(DARK);
    font.draw("Espadas", 8.0, 3.0, GOLD);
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
    font.draw(&status, 312.0 - font.width(&status) as f32, 3.0, FADED);

    for (i, id) in SwordId::ALL.into_iter().enumerate() {
        let y = 18.0 + i as f32 * 13.0;
        let owned = player.owned.contains(&id);
        let color = row_color(app.cursor == i, owned);
        if app.cursor == i {
            draw_rectangle(4.0, y, 116.0, 12.0, EMPTY);
        }
        let name = if owned {
            &app.data.sword(id).name
        } else {
            "???"
        };
        font.draw(name, 20.0, y - 1.0, color);
        if let Some(slot) = player.equipped.iter().position(|s| *s == Some(id)) {
            font.draw(&(slot + 1).to_string(), 9.0, y - 1.0, GOLD);
        }
        if owned {
            let text = player.memory(id).level.to_string();
            font.draw(
                &text,
                110.0,
                y - 1.0,
                if player.mastered(id) { GOLD } else { FADED },
            );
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
        99.0,
        if player.points > 0 { GOLD } else { FADED },
    );
    let stats = [
        ("Força", player.strength),
        ("Vigor", player.vigor),
        ("Fôlego", player.endurance),
    ];
    for (i, (name, value)) in stats.into_iter().enumerate() {
        let y = 113.0 + i as f32 * 13.0;
        let chosen = app.cursor == 6 + i;
        if chosen {
            draw_rectangle(4.0, y, 116.0, 12.0, EMPTY);
        }
        font.draw(name, 20.0, y - 1.0, row_color(chosen, true));
        font.draw(&value.to_string(), 110.0, y - 1.0, PAPER);
    }

    draw_rectangle(124.0, 17.0, 1.0, 146.0, EMPTY);
    match app.cursor {
        i @ 0..=5 => details(app, font, sprites, SwordId::ALL[i]),
        i => {
            let text = [
                "Força: cada ponto aumenta o dano em 4%.",
                "Vigor: cada ponto dá mais 8 de vida.",
                "Fôlego: cada ponto dá mais 6 de fôlego para esquivar e dar golpes pesados.",
            ][i - 6];
            font.paragraph(text, 132.0, 20.0, 180, PAPER);
            hint(font, "Enter gastar um ponto   Tab fechar");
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

/// O lado direito do inventário: uma espada e a memória dela.
fn details(app: &App, font: &Font, sprites: &Sprites, id: SwordId) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    const X: f32 = 132.0;
    const W: u32 = 182;
    if !player.owned.contains(&id) {
        font.paragraph(
            "Uma espada que você ainda não encontrou. Os moradores da vila talvez saibam de algo.",
            X,
            20.0,
            W,
            FADED,
        );
        hint(font, "Tab fechar");
        return;
    }
    let (def, text) = (app.data.sword(id), app.texts.sword(id));
    let memory = player.memory(id);
    let look = Look {
        turn: -std::f32::consts::FRAC_PI_4,
        ..Look::default()
    };
    sprites.draw(Sheet::Swords, 16.0, (0, id as u32), (296.0, 18.0), look);
    font.draw(&def.name, X, 16.0, GOLD);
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
    let y = font.paragraph(&text.memory, X, y + 4.0, W, PAPER);
    if player.mastered(id) {
        font.paragraph(&text.secret, X, y + 3.0, W, GOLD);
        hint(font, "← mão 1   → mão 2   Enter fixar técnica   Tab fechar");
    } else {
        font.paragraph("Domine a espada para ouvir o resto.", X, y + 3.0, W, FADED);
        hint(font, "← mão 1   → mão 2   Tab fechar");
    }
}

fn victory(app: &App, font: &Font) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    panel(30.0, 22.0, 260.0, 136.0);
    font.big("Vitória", MIDDLE, 28.0, 2.0, GOLD);
    font.paragraph(&app.texts.victory, 42.0, 58.0, 236, PAPER);
    let seconds = world.steps / 60;
    let time = format!("Tempo {}:{:02}", seconds / 60, seconds % 60);
    let deaths = format!("Mortes {}", world.deaths);
    let found = format!("Espadas {}/6", world.player.owned.len());
    for (i, line) in [time, deaths, found].iter().enumerate() {
        font.centered(line, MIDDLE, 98.0 + i as f32 * 12.0, SKY);
    }
    font.centered("Enter continuar explorando", MIDDLE, 142.0, FADED);
}
