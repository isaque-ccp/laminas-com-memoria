use laminas_core::data::{ClassId, SwordId, SwordKind};
use laminas_core::progress::{MAX_SWORD_LEVEL, sword_xp_for_next, xp_for_next};
use laminas_core::technique::TechniqueId;
use macroquad::prelude::*;

use crate::app::App;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::{Font, LINE};
use crate::hud::{
    BREATH, DARK, EMPTY, FADED, GOLD, LIFE, PANEL, PANEL_CHOSEN, PAPER, SKY, SLOT_CHOSEN, bar,
    sword_icon,
};
use crate::moves;
use crate::scenery::scatter;
use crate::screens::{CONFIRM_ITEMS, PAUSE_ITEMS, SHAKE, Screen, VOLUME, title_items};
use crate::sprites::{Look, Sheet, Sprites};

const MIDDLE: f32 = VIEW_W / 2.0;

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    match &app.screen {
        Screen::Playing | Screen::Quit => {}
        Screen::Title => title(app, font, sprites),
        Screen::ConfirmNewGame => {
            backdrop(sprites, app.clock);
            panel(sprites, 50.0, 48.0, 220.0, 84.0);
            font.centered("Já existe um jogo salvo", MIDDLE, 56.0, GOLD);
            font.centered("Começar outro apaga o progresso atual", MIDDLE, 70.0, PAPER);
            options(font, &CONFIRM_ITEMS, app.cursor, 94.0);
        }
        Screen::ClassSelect => classes(app, font, sprites),
        Screen::Starter => starters(app, font, sprites),
        Screen::Inventory => inventory(app, font, sprites),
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
fn waves() {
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
    font.big("Lâminas", MIDDLE, 14.0, 3.0, PAPER);
    font.big("com Memória", MIDDLE, 47.0, 2.0, GOLD);
    options(font, title_items(app.has_save), app.cursor, 88.0);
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
    }
}

fn hint(font: &Font, text: &str) {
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
    font.draw("Espadas", 8.0, 1.0, GOLD);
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
    font.draw(&status, 312.0 - font.width(&status) as f32, 1.0, FADED);

    for (i, id) in SwordId::ALL.into_iter().enumerate() {
        let y = 18.0 + i as f32 * 13.0;
        let owned = player.owned.contains(&id);
        let color = row_color(app.cursor == i, owned);
        if app.cursor == i {
            draw_rectangle(5.0, y, 114.0, 12.0, EMPTY);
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
            draw_rectangle(5.0, y, 114.0, 12.0, EMPTY);
        }
        font.draw(name, 20.0, y - 1.0, row_color(chosen, true));
        font.draw(&value.to_string(), 110.0, y - 1.0, PAPER);
    }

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

/// Largura dos textos da espada no inventário.
const MEMORY_W: u32 = 182;

/// O lado direito do inventário: uma espada e a memória dela.
fn details(app: &App, font: &Font, sprites: &Sprites, id: SwordId) {
    let Some(session) = &app.session else { return };
    let player = &session.world.player;
    const X: f32 = 132.0;
    const W: u32 = MEMORY_W;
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
    sprites.frame(SLOT_CHOSEN, Rect::new(281.0, 18.0, 34.0, 34.0), WHITE);
    sword_icon(sprites, id as u32, 298.0, 35.0, 1.0);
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
    let y = font.paragraph(&text.soul, X, y + 1.0, W, aura::color_of(id));
    let y = font.paragraph(&text.memory, X, y + 2.0, W, PAPER);
    if player.mastered(id) {
        font.paragraph(&text.secret, X, y + 1.0, W, GOLD);
        hint(font, "← mão 1   → mão 2   Enter fixar técnica   Tab fechar");
    } else {
        font.paragraph("Domine a espada para ouvir o resto.", X, y + 3.0, W, FADED);
        hint(font, "← mão 1   → mão 2   Tab fechar");
    }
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
    let found = format!("Espadas {}/6", world.player.owned.len());
    for (i, line) in [time, deaths, found].iter().enumerate() {
        font.centered(line, MIDDLE, 98.0 + i as f32 * 12.0, SKY);
    }
    font.centered("Enter continuar explorando", MIDDLE, 142.0, FADED);
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(lines(&text.style, 86) <= 6, "{id:?} na mesa do ferreiro");
            // Na pausa, o golpe final divide a linha com a explicação.
            let finisher = font.width(moves::finisher(id)) + font.width("em quem quebrou");
            assert!(50 + finisher <= 216, "{id:?} na pausa");
        }
    }
}
