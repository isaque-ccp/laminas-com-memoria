use std::path::Path;

use macroquad::prelude::*;

use crate::sprites::{DENSITY, snap};

/// Quadro de cada letra na folha, que tem dois pixels para cada pixel do jogo.
const CELL_W: u32 = 16;
const CELL_H: u32 = 24;
const PER_ROW: u32 = 16;
const SPACE: u32 = 3;
pub const LINE: f32 = 11.0;
const BUILT_IN: &[u8] = include_bytes!("../../../assets/sprites/font.png");
const BUILT_IN_ORDER: &str = include_str!("../../../assets/sprites/font.txt");

/// Letras em pixels, com largura própria para cada uma.
pub struct Font {
    texture: Option<Texture2D>,
    /// Caractere, posição na folha e largura.
    glyphs: Vec<(char, u32, u32)>,
}

impl Font {
    /// Lê `font.png` e `font.txt`. A largura de cada letra vem do próprio desenho. Se um dos
    /// arquivos tiver problema, usa a fonte que veio com o programa e devolve um aviso.
    pub fn load(dir: &Path) -> (Self, Option<String>) {
        let (order, image, warning) = Font::read(dir);
        let texture = Texture2D::from_image(&image);
        texture.set_filter(FilterMode::Nearest);
        let font = Font {
            texture: Some(texture),
            glyphs: measure(&order, &image),
        };
        (font, warning)
    }

    fn read(dir: &Path) -> (String, Image, Option<String>) {
        let files = || {
            let order = std::fs::read_to_string(dir.join("font.txt"))
                .map_err(|e| format!("font.txt: {e}"))?;
            let bytes =
                std::fs::read(dir.join("font.png")).map_err(|e| format!("font.png: {e}"))?;
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
                .map_err(|_| "font.png: não é um PNG válido".to_string())?;
            Ok::<_, String>((order, image))
        };
        match files() {
            Ok((order, image)) => (order, image, None),
            Err(problem) => {
                let image = Image::from_file_with_format(BUILT_IN, Some(ImageFormat::Png))
                    .expect("a fonte embutida é um PNG");
                (BUILT_IN_ORDER.into(), image, Some(problem))
            }
        }
    }

    fn glyph(&self, c: char) -> Option<(u32, u32)> {
        let found = self.glyphs.iter().find(|(g, ..)| *g == c);
        found.map(|(_, at, width)| (*at, *width))
    }

    #[cfg(test)]
    pub fn has(&self, c: char) -> bool {
        c == ' ' || self.glyph(c).is_some_and(|(_, width)| width > 0)
    }

    /// Largura do texto em pixels, sem o espaço depois da última letra.
    pub fn width(&self, text: &str) -> u32 {
        let each = |c| self.glyph(c).map_or(SPACE, |(_, width)| width) + 1;
        text.chars().map(each).sum::<u32>().saturating_sub(1)
    }

    /// Quebra o texto em linhas que cabem em `max` pixels. Palavras enormes são cortadas.
    pub fn wrap(&self, text: &str, max: u32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let line = lines.last_mut().expect("sempre há uma linha");
            let longer = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if self.width(&longer) <= max {
                *line = longer;
                continue;
            }
            if !line.is_empty() {
                lines.push(String::new());
            }
            for c in word.chars() {
                let line = lines.last_mut().expect("sempre há uma linha");
                line.push(c);
                if self.width(line) > max && line.chars().count() > 1 {
                    line.pop();
                    lines.push(c.to_string());
                }
            }
        }
        lines
    }

    /// Escreve uma linha com sombra.
    pub fn draw(&self, text: &str, x: f32, y: f32, color: Color) {
        let shadow = Color::new(0.06, 0.04, 0.09, 0.9 * color.a);
        self.stamp(text, x + 1.0, y + 1.0, 1.0, shadow);
        self.stamp(text, x, y, 1.0, color);
    }

    /// Título centralizado e ampliado, com contorno e sombra.
    pub fn big(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        let left = (x - self.width(text) as f32 * scale / 2.0).round();
        let ink = Color::new(0.10, 0.06, 0.18, color.a);
        for (dx, dy) in [
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (0.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
        ] {
            self.stamp(text, left + dx * 1.5, y + dy * 1.5, scale, ink);
        }
        self.stamp(text, left, y, scale, color);
    }

    pub fn centered(&self, text: &str, x: f32, y: f32, color: Color) {
        self.draw(text, (x - self.width(text) as f32 / 2.0).round(), y, color);
    }

    /// Escreve um parágrafo e devolve a altura da linha seguinte.
    pub fn paragraph(&self, text: &str, x: f32, y: f32, max: u32, color: Color) -> f32 {
        let lines = self.wrap(text, max);
        for (i, line) in lines.iter().enumerate() {
            self.draw(line, x, y + i as f32 * LINE, color);
        }
        y + lines.len() as f32 * LINE
    }

    fn stamp(&self, text: &str, x: f32, y: f32, scale: f32, color: Color) {
        let Some(texture) = &self.texture else { return };
        let mut left = snap(x);
        for c in text.chars() {
            let Some((at, width)) = self.glyph(c) else {
                left += (SPACE + 1) as f32 * scale;
                continue;
            };
            let source = Rect::new(
                (at % PER_ROW * CELL_W) as f32,
                (at / PER_ROW * CELL_H) as f32,
                width as f32 * DENSITY,
                CELL_H as f32,
            );
            let params = DrawTextureParams {
                source: Some(source),
                dest_size: Some(vec2(width as f32, CELL_H as f32 / DENSITY) * scale),
                ..Default::default()
            };
            draw_texture_ex(texture, left, snap(y), color, params);
            left += (width + 1) as f32 * scale;
        }
    }
}

/// A largura de cada letra vai até a última coluna pintada.
fn measure(order: &str, image: &Image) -> Vec<(char, u32, u32)> {
    let painted = |x: u32, y: u32| {
        x < u32::from(image.width) && y < u32::from(image.height) && image.get_pixel(x, y).a > 0.0
    };
    order
        .chars()
        .filter(|c| !c.is_whitespace())
        .zip(0..)
        .map(|(c, at)| {
            let (left, top) = (at % PER_ROW * CELL_W, at / PER_ROW * CELL_H);
            let column = |x: &u32| (0..CELL_H).any(|y| painted(left + x, top + y));
            let width = (0..CELL_W).rev().find(column).map_or(0, |x| x / 2 + 1);
            (c, at, width)
        })
        .collect()
}

/// A fonte de verdade, sem tela, para testes.
#[cfg(test)]
pub fn for_tests() -> Font {
    let (order, image, warning) = Font::read(&crate::root().join("assets/sprites"));
    assert_eq!(warning, None);
    Font {
        texture: None,
        glyphs: measure(&order, &image),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &str) -> String {
        std::fs::read_to_string(crate::root().join(path)).unwrap()
    }

    #[test]
    fn the_font_has_every_character_the_game_writes() {
        let font = for_tests();
        let accents = "áàâãéêíóôõúçÁÉÍÓÚÇ0123456789%+/".to_string();
        let files = ["texts.ron", "swords.ron", "classes.ron", "enemies.ron"];
        let texts = files.map(|f| read(&format!("data/{f}"))).concat();
        // Só o que está entre aspas aparece na tela.
        let quoted = texts
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .flat_map(|line| line.split('"').skip(1).step_by(2).map(str::to_owned));
        for c in quoted.chain([accents]).collect::<String>().chars() {
            assert!(c == '\\' || font.has(c), "falta '{c}'");
        }
        // E tudo que o programa escreve entre aspas nas telas.
        for file in ["menus.rs", "outfit.rs", "hud.rs", "screens.rs", "app.rs", "session.rs", "skillbook.rs"] {
            let code = read(&format!("crates/game/src/{file}"));
            let code = code.split("#[cfg(test)]").next().unwrap();
            for text in code.split('"').skip(1).step_by(2) {
                for c in text.chars().filter(|c| !c.is_ascii()) {
                    assert!(font.has(c), "{file}: falta '{c}' em \"{text}\"");
                }
            }
        }
    }

    #[test]
    fn wrapped_lines_never_pass_the_width_and_lose_nothing() {
        let font = for_tests();
        let text = "Dizem que uma lâmina nunca esquece quem a empunhou. Paralelepípedos!";
        for width in [20, 45, 90, 300] {
            let lines = font.wrap(text, width);
            for line in &lines {
                assert!(font.width(line) <= width, "{width}: \"{line}\"");
            }
            let squeeze = |s: String| s.replace(' ', "");
            assert_eq!(squeeze(lines.concat()), squeeze(text.into()));
        }
        assert_eq!(font.wrap("", 50), [""]);
    }

    #[test]
    fn a_broken_font_file_falls_back_with_a_warning() {
        let dir = std::env::temp_dir().join(format!("fonte-teste-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("font.txt"), "AB").unwrap();
        std::fs::write(dir.join("font.png"), b"nada a ver").unwrap();
        let (order, image, warning) = Font::read(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(warning.unwrap().contains("font.png"));
        let glyphs = measure(&order, &image);
        assert!(glyphs.iter().any(|(c, _, width)| *c == 'ã' && *width > 0));
    }

    #[test]
    fn letters_have_their_own_width() {
        let font = for_tests();
        assert!(font.width("i") < font.width("m"));
        assert_eq!(font.width("ii"), 2 * font.width("i") + 1);
    }
}
