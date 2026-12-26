//! A escolha da classe: a fila dos sete rostos e, embaixo, quem está escolhido.

use laminas_core::data::ClassId;
use laminas_core::skill::SkillId;
use macroquad::prelude::*;

use crate::app::App;
use crate::art;
use crate::camera::VIEW_W;
use crate::emblem;
use crate::font::Font;
use crate::hud::{DARK, EMPTY, GOLD, LIFE, PANEL, PAPER, SLOT, skill_icon};
use crate::menus::{hint, waves};
use crate::sprites::{Look, Sheet, Sprites};

const TITLE: &str = "Escolha a sua classe";
const HINT: &str = "← → escolher   Enter confirmar   Esc voltar";
/// Cada rosto, com o espaço até o próximo, e o primeiro.
const FACE: (f32, f32) = (40.0, 32.0);
const FACE_STEP: f32 = 42.0;
const FACE_AT: (f32, f32) = (14.0, 15.0);
/// O quadro do retrato grande, que mostra metade da largura dele em dobro.
const BIG: Rect = Rect {
    x: 6.0,
    y: 55.0,
    w: 128.0,
    h: 106.0,
};
/// A coluna da direita.
const TEXT_X: f32 = 139.0;
const TEXT_W: u32 = 176;
const RULE_Y: f32 = 117.0;
/// O canto do boneco, ao lado do nome e das skills.
const WALKER: (f32, f32) = (266.0, 66.0);
const SKILLS_Y: f32 = 78.0;
const SKILL_STEP: f32 = 18.0;
/// Quanto fica apagado quem não está escolhido.
const SHADE: Color = Color::new(0.46, 0.42, 0.62, 1.0);

/// Um pedaço do retrato da classe, em pixels da folha.
fn portrait(class: ClassId, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let left = art::portrait_column(class) as f32 * 192.0;
    Rect::new(left + x, y, w, h)
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    waves();
    font.centered(TITLE, VIEW_W / 2.0, 1.0, GOLD);
    let at = app.cursor.min(ClassId::ALL.len() - 1);
    let class = ClassId::ALL[at];
    faces(app, sprites, at);
    big_portrait(app, font, sprites, class);
    sheet(app, font, sprites, class);
    hint(font, HINT);
}

fn faces(app: &App, sprites: &Sprites, chosen: usize) {
    for (i, class) in ClassId::ALL.into_iter().enumerate() {
        let here = i == chosen;
        // Quem está escolhido sobe um pouco.
        let lift = if here { 1.0 } else { 0.0 };
        let r = Rect::new(
            FACE_AT.0 + i as f32 * FACE_STEP,
            FACE_AT.1 - lift,
            FACE.0,
            FACE.1,
        );
        let rim = if here { GOLD } else { DARK };
        let out = if here { 2.0 } else { 1.0 };
        draw_rectangle(
            r.x + 1.0,
            r.y + 2.0,
            r.w,
            r.h + 2.0,
            Color { a: 0.45, ..DARK },
        );
        draw_rectangle(r.x - out, r.y - out, r.w + 2.0 * out, r.h + 2.0 * out, rim);
        let tint = if here { WHITE } else { SHADE };
        // As folhas têm cantos vazios, que não podem mostrar a cor da moldura.
        draw_rectangle(r.x, r.y, r.w, r.h, DARK);
        // Um pixel da folha para cada pixel da tela.
        sprites.piece(
            Sheet::Portraits,
            portrait(class, 56.0, 24.0, 80.0, 64.0),
            r,
            tint,
        );
        let mut mark = emblem::color(class);
        if !here {
            mark.a = 0.45;
        }
        draw_rectangle(r.x - out, r.bottom() + out, r.w + 2.0 * out, 2.0, mark);
    }
    // A ponta que liga o rosto ao que está embaixo.
    let x = FACE_AT.0 + chosen as f32 * FACE_STEP + FACE.0 / 2.0;
    let y = FACE_AT.1 + FACE.1 + 4.0;
    let sway = if (app.clock / 24).is_multiple_of(2) {
        0.0
    } else {
        1.0
    };
    draw_triangle(
        vec2(x - 4.0, y + sway),
        vec2(x + 4.0, y + sway),
        vec2(x, y + 3.5 + sway),
        GOLD,
    );
}

fn big_portrait(app: &App, font: &Font, sprites: &Sprites, class: ClassId) {
    draw_rectangle(
        BIG.x + 2.0,
        BIG.y + 3.0,
        BIG.w,
        BIG.h,
        Color { a: 0.45, ..DARK },
    );
    let rim = emblem::color(class);
    draw_rectangle(BIG.x - 2.0, BIG.y - 2.0, BIG.w + 4.0, BIG.h + 4.0, DARK);
    draw_rectangle(BIG.x - 1.0, BIG.y - 1.0, BIG.w + 2.0, BIG.h + 2.0, rim);
    draw_rectangle(BIG.x, BIG.y, BIG.w, BIG.h, DARK);
    sprites.piece(
        Sheet::Portraits,
        portrait(class, 32.0, 0.0, BIG.w, BIG.h),
        BIG,
        WHITE,
    );
    // O símbolo da classe no canto, sobre uma placa.
    draw_rectangle(BIG.x, BIG.y, 13.0, 13.0, Color { a: 0.8, ..DARK });
    emblem::draw(class, BIG.x + 3.0, BIG.y + 3.0, rim);
    // Onde a classe começa na árvore de passivas.
    let gate = app.data.tree.node(app.data.tree.gate_of(class));
    let start_col = crate::treebook::style_color(gate.style);
    let tag = format!("Árvore: {}", crate::treebook::style_name(gate.style));
    draw_rectangle(BIG.x, BIG.bottom() - 13.0, BIG.w, 12.0, Color { a: 0.82, ..DARK });
    font.centered(&tag, BIG.x + BIG.w * 0.5, BIG.bottom() - 14.0, start_col);
    // Um brilho que respira na borda de baixo.
    let glow = 0.5 + (app.clock as f32 / 30.0).sin() * 0.3;
    draw_rectangle(
        BIG.x,
        BIG.bottom() - 1.0,
        BIG.w,
        1.0,
        Color { a: glow, ..rim },
    );
}

/// O boneco andando em dobro, que vai virando para mostrar o corpo todo.
fn walker(app: &App, sprites: &Sprites, class: ClassId) {
    let step = 4 + app.clock / 7 % 6;
    let (view, flip_x) =
        [(0, false), (1, false), (2, false), (1, true)][(app.clock / 100 % 4) as usize];
    let (x, y) = WALKER;
    draw_ellipse(x + 16.0, y + 45.0, 20.0, 5.0, 0.0, Color { a: 0.5, ..DARK });
    draw_ellipse_lines(
        x + 16.0,
        y + 45.0,
        20.0,
        5.0,
        0.0,
        1.0,
        emblem::color(class),
    );
    // O quadro cresce a partir do centro.
    let look = Look {
        flip_x,
        scale: 2.0,
        ..Look::default()
    };
    let row = art::player_row(class) * 3 + view;
    sprites.draw(Sheet::Player, row * 16 + step, (x, y), look);
}

fn sheet(app: &App, font: &Font, sprites: &Sprites, class: ClassId) {
    let def = app.data.class(class);
    let text = app.texts.class(class);
    let color = emblem::color(class);
    font.big(
        &def.name,
        TEXT_X + font.width(&def.name) as f32 * 0.75,
        52.0,
        1.5,
        GOLD,
    );
    let life = format!("Vida {}", def.base_hp);
    font.draw(&life, TEXT_X, 66.0, LIFE);
    // A barra compara as sete: cheia é a mais resistente.
    let most = ClassId::ALL.map(|c| app.data.class(c).base_hp);
    let part = def.base_hp / most.into_iter().fold(1.0, f32::max);
    let bar = Rect::new(TEXT_X + 46.0, 70.0, 70.0, 4.0);
    draw_rectangle(bar.x, bar.y, bar.w, bar.h, DARK);
    draw_rectangle(bar.x + 1.0, bar.y + 1.0, bar.w - 2.0, 2.0, EMPTY);
    draw_rectangle(bar.x + 1.0, bar.y + 1.0, (bar.w - 2.0) * part, 2.0, LIFE);

    sprites.frame(PANEL, Rect::new(TEXT_X - 3.0, RULE_Y, 178.0, 46.0), WHITE);
    emblem::draw(class, TEXT_X + 2.0, RULE_Y + 5.0, color);
    font.draw(&text.rule, TEXT_X + 12.0, RULE_Y + 3.0, color);
    for (i, line) in font.wrap(&text.text, TEXT_W - 6).iter().enumerate() {
        font.draw(line, TEXT_X + 2.0, RULE_Y + 13.0 + i as f32 * 10.0, PAPER);
    }

    for (i, skill) in SkillId::of_class(class).into_iter().enumerate() {
        let y = SKILLS_Y + i as f32 * SKILL_STEP;
        sprites.frame(SLOT, Rect::new(TEXT_X - 2.0, y, 18.0, 18.0), WHITE);
        skill_icon(sprites, skill, (TEXT_X + 7.0, y + 9.0), 1.0, WHITE);
        font.draw(&app.data.skill(skill).name, TEXT_X + 21.0, y + 3.0, PAPER);
    }
    walker(app, sprites, class);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_fits_on_the_choice_screen() {
        let font = crate::font::for_tests();
        let root = crate::root();
        let (data, texts) = (
            crate::load_data(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
        );
        assert!(font.width(TITLE) <= 316 && font.width(HINT) <= 316);
        assert!(FACE_AT.0 + 6.0 * FACE_STEP + FACE.0 <= VIEW_W - FACE_AT.0 + 2.0);
        for class in ClassId::ALL {
            let def = data.class(class);
            let gate = data.tree.node(data.tree.gate_of(class));
            let tag = format!("Árvore: {}", crate::treebook::style_name(gate.style));
            assert!(font.width(&tag) <= BIG.w as u32 - 4, "{tag}");
            assert!(font.width(&def.name) * 3 / 2 <= TEXT_W, "{}", def.name);
            let text = texts.class(class);
            assert!(12 + font.width(&text.rule) <= TEXT_W, "{}", text.rule);
            let lines = font.wrap(&text.text, TEXT_W - 6);
            assert!(lines.len() <= 3, "{class:?}: {lines:?}");
            for c in text.rule.chars().chain(text.text.chars()) {
                assert!(font.has(c), "falta '{c}' na fonte");
            }
            for skill in SkillId::of_class(class) {
                let name = &data.skill(skill).name;
                let end = TEXT_X + 21.0 + font.width(name) as f32;
                assert!(end < WALKER.0, "{name} passa por baixo do boneco");
            }
        }
    }
}
