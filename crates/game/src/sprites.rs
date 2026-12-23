use std::path::Path;

use macroquad::prelude::*;

const CELL: u16 = 16;

/// As folhas de desenhos, na ordem de `Sheet::FILES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Player,
    Slime,
    Swords,
    Tiles,
    Fx,
    Slash,
    Digits,
    Wolf,
    Skeleton,
    Duelist,
    Bragar,
    People,
    Terrain,
    Trees,
    Props,
    Quake,
    Thrust,
}

impl Sheet {
    const FILES: [&str; 17] = [
        "player.png",
        "slime.png",
        "swords.png",
        "tiles.png",
        "fx.png",
        "slash.png",
        "digits.png",
        "wolf.png",
        "skeleton.png",
        "duelist.png",
        "bragar.png",
        "people.png",
        "terrain.png",
        "trees.png",
        "props.png",
        "quake.png",
        "thrust.png",
    ];
}

/// Lê as folhas da pasta. Uma folha com problema vira magenta e gera um aviso.
pub fn load_images(dir: &Path) -> (Vec<Image>, Vec<String>) {
    let mut warnings = Vec::new();
    let images = Sheet::FILES
        .iter()
        .map(|file| {
            read_sheet(&dir.join(file)).unwrap_or_else(|problem| {
                warnings.push(format!("{file}: {problem}"));
                Image::gen_image_color(CELL, CELL, MAGENTA)
            })
        })
        .collect();
    (images, warnings)
}

fn read_sheet(path: &Path) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("não consegui abrir ({e})"))?;
    let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
        .map_err(|_| "não é um PNG válido".to_string())?;
    if image.width % CELL != 0 || image.height % CELL != 0 {
        return Err(format!(
            "tem {}×{} pixels, mas as medidas precisam ser múltiplas de {CELL}",
            image.width, image.height
        ));
    }
    Ok(image)
}

/// Como desenhar um quadro de uma folha.
#[derive(Clone, Copy)]
pub struct Look {
    pub flip_x: bool,
    pub flip_y: bool,
    /// Em radianos, em volta do centro do quadro.
    pub turn: f32,
    /// Silhueta toda branca, para o clarão dos acertos.
    pub white: bool,
    pub tint: Color,
    /// Ampliação em volta do centro, para efeitos e armas grandes.
    pub scale: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            flip_x: false,
            flip_y: false,
            turn: 0.0,
            white: false,
            tint: WHITE,
            scale: 1.0,
        }
    }
}

/// As folhas prontas para desenhar.
pub struct Sprites {
    normal: Vec<Texture2D>,
    white: Vec<Texture2D>,
}

impl Sprites {
    pub fn load(dir: &Path) -> (Self, Vec<String>) {
        let (images, warnings) = load_images(dir);
        let upload = |image: &Image| {
            let texture = Texture2D::from_image(image);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        let normal = images.iter().map(upload).collect();
        let white = images
            .iter()
            .map(|image| {
                let mut image = image.clone();
                for pixel in image.get_image_data_mut() {
                    *pixel = [255, 255, 255, pixel[3]];
                }
                upload(&image)
            })
            .collect();
        (Sprites { normal, white }, warnings)
    }

    /// Desenha o quadro (`col`, `row`), de lado `size`, com o canto em (`x`, `y`).
    pub fn draw(
        &self,
        sheet: Sheet,
        size: f32,
        (col, row): (u32, u32),
        (x, y): (f32, f32),
        look: Look,
    ) {
        let set = if look.white {
            &self.white
        } else {
            &self.normal
        };
        let texture = &set[sheet as usize];
        // Uma folha substituta tem um quadro só.
        let whole = texture.width() < size || texture.height() < size;
        let source = if whole {
            Rect::new(0.0, 0.0, texture.width(), texture.height())
        } else {
            Rect::new(col as f32 * size, row as f32 * size, size, size)
        };
        let params = DrawTextureParams {
            dest_size: Some(vec2(size, size) * look.scale),
            source: Some(source),
            rotation: look.turn,
            flip_x: look.flip_x,
            flip_y: look.flip_y,
            pivot: None,
        };
        let grow = size * (look.scale - 1.0) / 2.0;
        draw_texture_ex(
            texture,
            (x - grow).round(),
            (y - grow).round(),
            look.tint,
            params,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use macroquad::prelude::{Image, MAGENTA, WHITE};

    use super::*;

    #[test]
    fn missing_or_misshapen_sheets_become_magenta_with_a_warning() {
        let dir = std::env::temp_dir().join(format!("sprites-teste-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let save = |name: &str, w: u16| {
            Image::gen_image_color(w, 16, WHITE).export_png(dir.join(name).to_str().unwrap());
        };
        save("slime.png", 64);
        save("tiles.png", 70);
        fs::write(dir.join("fx.png"), b"nada a ver").unwrap();

        let (images, warnings) = load_images(&dir);
        let corner = |sheet: Sheet| images[sheet as usize].get_pixel(0, 0);
        assert_eq!(corner(Sheet::Slime), WHITE);
        for (sheet, file) in [
            (Sheet::Tiles, "tiles.png"),
            (Sheet::Fx, "fx.png"),
            (Sheet::Player, "player.png"),
        ] {
            assert_eq!(corner(sheet), MAGENTA, "{file}");
            assert!(
                warnings.iter().any(|w| w.contains(file)),
                "{file} sem aviso: {warnings:?}"
            );
        }
        assert!(!warnings.iter().any(|w| w.contains("slime.png")));
        fs::remove_dir_all(&dir).unwrap();
    }
}
