//! A tela de ascendências: escolha das duas da classe (logo depois do bônus do primeiro chefe ou
//! pelo miolo da árvore) e distribuição dos pontos nos quatro ramos, além de trocar por fragmentos.

use laminas_core::ascent::{Ascent, BRANCHES, CHANGE_PRICE, DEPTH};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::audio::Sfx;
use crate::camera::{VIEW_H, VIEW_W};
use crate::emblem;
use crate::font::Font;
use crate::hud::{BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PANEL, PANEL_CHOSEN, PAPER, SKY};
use crate::menus::waves;
use crate::screens::{MenuAction, Screen};
use crate::sprites::Sprites;

const HINT_PICK: &str = "← → ascendência  ↑ ↓ notável  E escolher  Esc adiar";
const HINT_MANAGE: &str = "↑ ↓ ramo  E pegar  X trocar (100 frag)  Esc voltar";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Stay,
    Close,
    Saved(Sfx),
    Refused,
}

#[derive(Clone, Debug)]
pub struct AscentBook {
    /// Qual das duas ascendências está destacada na escolha (0 ou 1).
    pub side: usize,
    /// Qual dos quatro ramos está selecionado (0..4).
    pub branch: usize,
    /// Confirmação de troca de ascendência: `Some(0)` Voltar, `Some(1)` Trocar.
    pub confirm_change: Option<usize>,
    /// Para onde Esc volta (Árvore ou Jogo, quando abriu depois do chefe).
    pub return_to: Screen,
    pub note: String,
}

impl Default for AscentBook {
    fn default() -> Self {
        AscentBook {
            side: 0,
            branch: 0,
            confirm_change: None,
            return_to: Screen::Tree,
            note: String::new(),
        }
    }
}

impl AscentBook {
    pub fn open(&mut self, return_to: Screen) {
        self.side = 0;
        self.branch = 0;
        self.confirm_change = None;
        self.return_to = return_to;
        self.note.clear();
    }

    pub fn act(&mut self, world: &mut World, action: MenuAction) -> Reply {
        use MenuAction::*;
        if let Some(choice) = self.confirm_change {
            return self.act_confirm(world, choice, action);
        }
        let p = &world.player;
        if p.ascent.is_none() {
            match action {
                Left | Right => {
                    self.side = 1 - self.side;
                    self.note.clear();
                    Reply::Stay
                }
                Up => {
                    self.branch = (self.branch + BRANCHES - 1) % BRANCHES;
                    self.note.clear();
                    Reply::Stay
                }
                Down => {
                    self.branch = (self.branch + 1) % BRANCHES;
                    self.note.clear();
                    Reply::Stay
                }
                Confirm => {
                    let chosen = Ascent::of(p.class)[self.side];
                    if world.choose_ascent(chosen) {
                        let name = &world.data.ascent(chosen).name;
                        self.note = format!("{name} escolhida!");
                        self.branch = 0;
                        Reply::Saved(Sfx::LevelUp)
                    } else {
                        self.note = "Vença um chefe para escolher".into();
                        Reply::Refused
                    }
                }
                Back | Pause | Inventory | Map => Reply::Close,
                _ => Reply::Stay,
            }
        } else {
            match action {
                Up | Left => {
                    self.branch = (self.branch + BRANCHES - 1) % BRANCHES;
                    self.note.clear();
                    Reply::Stay
                }
                Down | Right => {
                    self.branch = (self.branch + 1) % BRANCHES;
                    self.note.clear();
                    Reply::Stay
                }
                Confirm => {
                    let depth = world.player.branch_depth(self.branch);
                    if depth >= DEPTH {
                        self.note = "Ramo já completo".into();
                        Reply::Refused
                    } else if world.player.ascent_points == 0 {
                        self.note = "Sem pontos de ascendência".into();
                        Reply::Refused
                    } else if world.take_deed(self.branch) {
                        let kind = if depth == 0 { "Pequena pega!" } else { "Notável pega!" };
                        self.note = kind.into();
                        Reply::Saved(Sfx::LevelUp)
                    } else {
                        Reply::Refused
                    }
                }
                Erase => {
                    self.confirm_change = Some(0);
                    self.note.clear();
                    Reply::Stay
                }
                Back | Pause | Inventory | Map => Reply::Close,
                _ => Reply::Stay,
            }
        }
    }

    fn act_confirm(&mut self, world: &mut World, choice: usize, action: MenuAction) -> Reply {
        use MenuAction::*;
        match action {
            Left | Right | Up | Down => {
                self.confirm_change = Some(1 - choice);
                Reply::Stay
            }
            Back => {
                self.confirm_change = None;
                Reply::Stay
            }
            Pause => {
                self.confirm_change = None;
                Reply::Close
            }
            Confirm => {
                self.confirm_change = None;
                if choice == 0 {
                    return Reply::Stay;
                }
                if world.change_ascent() {
                    self.side = 0;
                    self.branch = 0;
                    self.note = "Ascendência devolvida!".into();
                    Reply::Saved(Sfx::Shatter)
                } else {
                    self.note = format!("Precisa de {CHANGE_PRICE} fragmentos");
                    Reply::Refused
                }
            }
            _ => Reply::Stay,
        }
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    waves();
    if let Some(mine) = world.player.ascent {
        draw_manage(app, font, sprites, world, mine);
    } else {
        draw_pick(app, font, sprites, world);
    }
    if let Some(choice) = app.ascent.confirm_change {
        draw_change_confirm(font, sprites, world, choice);
    }
}

fn draw_pick(app: &App, font: &Font, sprites: &Sprites, world: &World) {
    let p = &world.player;
    let class_col = emblem::color(p.class);
    let pair = Ascent::of(p.class);
    let title = if p.ascent_points > 0 {
        "Escolha sua ascendência"
    } else {
        "Ascendências da classe"
    };
    font.draw(title, 6.0, 1.0, GOLD);
    let pts = format!("Pontos: {}", p.ascent_points);
    font.draw(
        &pts,
        314.0 - font.width(&pts) as f32,
        1.0,
        if p.ascent_points > 0 { GOLD } else { FADED },
    );

    // Dois cartões lado a lado com as 4 notáveis de cada ascendência.
    for (i, ascent) in pair.into_iter().enumerate() {
        let def = app.data.ascent(ascent);
        let active = i == app.ascent.side;
        let r = Rect::new(5.0 + i as f32 * 156.0, 14.0, 154.0, 90.0);
        sprites.frame(if active { PANEL_CHOSEN } else { PANEL }, r, WHITE);
        emblem::draw(p.class, r.x + 6.0, r.y + 6.0, if active { GOLD } else { class_col });
        font.draw(&def.name, r.x + 17.0, r.y + 4.0, if active { GOLD } else { PAPER });
        font.draw(&def.text, r.x + 6.0, r.y + 15.0, if active { SKY } else { FADED });
        draw_rectangle(r.x + 5.0, r.y + 27.0, r.w - 10.0, 1.0, Color { a: 0.45, ..EMPTY });
        for (b, branch) in def.branches.iter().enumerate() {
            let y = r.y + 30.0 + b as f32 * 14.0;
            let focused = active && b == app.ascent.branch;
            if focused {
                draw_rectangle(r.x + 4.0, y + 1.0, r.w - 8.0, 12.0, Color { a: 0.55, ..EMPTY });
            }
            let prefix = if focused { "→ " } else { "  " };
            let label = format!("{prefix}{}", branch.name);
            let col = if focused {
                GOLD
            } else if active {
                PAPER
            } else {
                FADED
            };
            font.draw(&label, r.x + 7.0, y, col);
        }
    }

    // Painel de detalhe da notável sob o cursor.
    let def = app.data.ascent(pair[app.ascent.side]);
    let branch = &def.branches[app.ascent.branch];
    let det = Rect::new(5.0, 106.0, 310.0, 58.0);
    sprites.frame(PANEL, det, WHITE);
    font.draw(&branch.name, det.x + 7.0, det.y + 4.0, GOLD);
    let small = app
        .data
        .tree
        .says(branch.stat, 2.0 * app.data.tree.small(branch.stat));
    let small_txt = format!("Pequena: {small}");
    font.draw(
        &small_txt,
        det.right() - 7.0 - font.width(&small_txt) as f32,
        det.y + 4.0,
        SKY,
    );
    draw_rectangle(det.x + 6.0, det.y + 16.0, det.w - 12.0, 1.0, Color { a: 0.45, ..EMPTY });
    let mut y = det.y + 19.0;
    for raw in branch.text.lines() {
        for line in font.wrap(raw, 296) {
            font.draw(&line, det.x + 7.0, y, PAPER);
            y += 10.5;
        }
    }

    let hy = VIEW_H - 13.0;
    if !app.ascent.note.is_empty() {
        font.centered(&app.ascent.note, VIEW_W * 0.5, hy, ORANGE);
    } else {
        font.centered(HINT_PICK, VIEW_W * 0.5, hy, FADED);
    }
}

fn draw_manage(app: &App, font: &Font, sprites: &Sprites, world: &World, mine: Ascent) {
    let p = &world.player;
    let def = app.data.ascent(mine);
    let class_col = emblem::color(p.class);

    emblem::draw(p.class, 6.0, 3.0, class_col);
    font.draw(&def.name, 16.0, 1.0, GOLD);
    font.draw(&def.text, 16.0 + font.width(&def.name) as f32 + 8.0, 1.0, FADED);
    let right = format!("Pts: {}  Frag: {}", p.ascent_points, p.workshop.fragments);
    font.draw(
        &right,
        314.0 - font.width(&right) as f32,
        1.0,
        if p.ascent_points > 0 { GOLD } else { PAPER },
    );

    // Quatro trilhos de ramos: [Pequena] —— [Notável].
    let list = Rect::new(5.0, 14.0, 310.0, 90.0);
    sprites.frame(PANEL, list, WHITE);
    for (b, branch) in def.branches.iter().enumerate() {
        let depth = p.branch_depth(b);
        let focused = b == app.ascent.branch;
        let y = list.y + 6.0 + b as f32 * 20.5;
        if focused {
            draw_rectangle(list.x + 4.0, y, list.w - 8.0, 18.0, Color { a: 0.55, ..EMPTY });
            draw_rectangle_lines(list.x + 4.0, y, list.w - 8.0, 18.0, 1.0, GOLD);
        }
        let cy = y + 9.0;
        let x_small = list.x + 18.0;
        let x_deed = list.x + 46.0;
        // Ligação entre a pequena e a notável.
        let link_col = if depth == 2 {
            GOLD
        } else if depth == 1 {
            SKY
        } else {
            Color::new(0.32, 0.32, 0.48, 1.0)
        };
        draw_line(x_small, cy, x_deed, cy, if depth == 2 { 2.0 } else { 1.2 }, link_col);

        // Casa pequena.
        draw_circle(x_small, cy, 4.2, if depth >= 1 { class_col } else { DARK });
        draw_circle_lines(x_small, cy, 4.4, 1.1, if depth >= 1 { GOLD } else { FADED });

        // Notável.
        draw_circle(x_deed, cy, 6.2, if depth == 2 { GOLD } else { DARK });
        draw_circle_lines(
            x_deed,
            cy,
            6.5,
            1.3,
            if depth == 2 { PAPER } else if depth == 1 { SKY } else { FADED },
        );

        let name_col = if depth == 2 {
            GOLD
        } else if focused {
            PAPER
        } else {
            FADED
        };
        font.draw(&branch.name, list.x + 60.0, y + 3.0, name_col);

        let status = match depth {
            2 => ("Completa", BREATH),
            1 => ("Notável: 1 pt", SKY),
            _ => ("2 pts (peq + not)", FADED),
        };
        font.draw(
            status.0,
            list.right() - 8.0 - font.width(status.0) as f32,
            y + 3.0,
            status.1,
        );
    }

    // Painel de detalhe do ramo escolhido.
    let branch = &def.branches[app.ascent.branch];
    let depth = p.branch_depth(app.ascent.branch);
    let det = Rect::new(5.0, 106.0, 310.0, 58.0);
    sprites.frame(PANEL, det, WHITE);
    let small = app
        .data
        .tree
        .says(branch.stat, 2.0 * app.data.tree.small(branch.stat));
    let small_state = if depth >= 1 { "pega" } else { "1 pt" };
    font.draw(
        &format!("Pequena ({small_state}): {small}"),
        det.x + 7.0,
        det.y + 4.0,
        if depth >= 1 { BREATH } else { SKY },
    );
    draw_rectangle(det.x + 6.0, det.y + 16.0, det.w - 12.0, 1.0, Color { a: 0.45, ..EMPTY });
    let mut y = det.y + 19.0;
    for raw in branch.text.lines() {
        for line in font.wrap(raw, 296) {
            font.draw(&line, det.x + 7.0, y, if depth == 2 { GOLD } else { PAPER });
            y += 10.5;
        }
    }

    let hy = VIEW_H - 13.0;
    if !app.ascent.note.is_empty() {
        font.centered(&app.ascent.note, VIEW_W * 0.5, hy, ORANGE);
    } else {
        font.centered(HINT_MANAGE, VIEW_W * 0.5, hy, FADED);
    }
}

fn draw_change_confirm(font: &Font, sprites: &Sprites, world: &World, choice: usize) {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.60, ..DARK });
    let r = Rect::new(48.0, 48.0, 224.0, 76.0);
    sprites.frame(PANEL_CHOSEN, r, WHITE);
    font.centered("Trocar de ascendência?", VIEW_W * 0.5, r.y + 8.0, GOLD);
    let ok = world.player.workshop.fragments >= CHANGE_PRICE;
    let sub = if ok {
        format!("Devolve os pontos por {CHANGE_PRICE} fragmentos")
    } else {
        format!("Precisa de {CHANGE_PRICE} fragmentos")
    };
    font.centered(&sub, VIEW_W * 0.5, r.y + 22.0, if ok { PAPER } else { LIFE });
    let items = ["Voltar", "Trocar"];
    for (i, label) in items.iter().enumerate() {
        let bx = r.x + 30.0 + i as f32 * 94.0;
        let by = r.y + 46.0;
        let br = Rect::new(bx, by, 70.0, 18.0);
        sprites.frame(if i == choice { PANEL_CHOSEN } else { PANEL }, br, WHITE);
        font.centered(label, bx + 35.0, by + 3.0, if i == choice { GOLD } else { PAPER });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascent_hints_and_texts_fit_inside_320x180() {
        let font = crate::font::for_tests();
        assert!(font.width(HINT_PICK) <= 316, "HINT_PICK: {}", font.width(HINT_PICK));
        assert!(font.width(HINT_MANAGE) <= 316, "HINT_MANAGE: {}", font.width(HINT_MANAGE));
        for c in HINT_PICK.chars().chain(HINT_MANAGE.chars()) {
            assert!(font.has(c), "falta '{c}' na fonte (ascents)");
        }
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        for ascent in Ascent::ALL {
            let def = data.ascent(ascent);
            assert!(font.width(&def.name) <= 130, "{}", def.name);
            assert!(font.width(&def.text) <= 142, "{}", def.text);
            for branch in &def.branches {
                assert!(font.width(&branch.name) <= 132, "{}", branch.name);
                let lines: Vec<String> = branch
                    .text
                    .lines()
                    .flat_map(|l| font.wrap(l, 296))
                    .collect();
                assert!(lines.len() <= 3, "{}: {lines:?}", branch.name);
            }
        }
    }

    #[test]
    fn boon_opens_ascent_choice_which_can_be_postponed_chosen_and_changed() {
        use laminas_core::data::EnemyKind;
        let dir = std::env::temp_dir().join(format!("laminas-ascents-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = crate::root();
        let (data, lands, texts) = (
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
        );
        let mut app = App::new(data, lands, texts, dir.clone());
        for _ in 0..5 {
            app.act(MenuAction::Confirm);
        }
        assert_eq!(app.screen, Screen::Playing);
        {
            let w = &mut app.session.as_mut().unwrap().world;
            w.flags.bragar = true;
            w.player.ascent_points = 2;
            w.player.workshop.fragments = CHANGE_PRICE;
        }
        // Depois do bônus do primeiro chefe, abre a escolha de ascendência automaticamente.
        app.go(Screen::Boon(EnemyKind::Bragar));
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::Ascent);
        // Pode adiar com Esc, voltando ao jogo.
        app.act(MenuAction::Back);
        assert_eq!(app.screen, Screen::Playing);
        assert_eq!(app.session.as_ref().unwrap().world.player.ascent, None);

        // Abre pela aba Árvore com M, escolhe a segunda ascendência e pega o primeiro ramo.
        app.go(Screen::Tree);
        app.act(MenuAction::Map);
        assert_eq!(app.screen, Screen::Ascent);
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        assert_eq!(
            app.session.as_ref().unwrap().world.player.ascent,
            Some(Ascent::Wanderer)
        );
        app.act(MenuAction::Confirm); // pequena
        app.act(MenuAction::Confirm); // notável
        assert_eq!(app.session.as_ref().unwrap().world.player.branch_depth(0), 2);
        assert_eq!(app.session.as_ref().unwrap().world.player.ascent_points, 0);

        // Trocar pede confirmação e devolve os pontos por 100 fragmentos.
        app.act(MenuAction::Erase);
        assert_eq!(app.ascent.confirm_change, Some(0));
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        assert_eq!(app.session.as_ref().unwrap().world.player.ascent, None);
        assert_eq!(app.session.as_ref().unwrap().world.player.ascent_points, 2);
        assert_eq!(app.session.as_ref().unwrap().world.player.workshop.fragments, 0);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
