use std::path::Path;

use macroquad::prelude::*;

/// Pixels de desenho em cada pixel do mundo. As regras usam blocos de 16; a arte tem o dobro.
pub const DENSITY: f32 = 2.0;

/// As folhas de desenhos, na ordem de `Sheet::FILES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Player,
    People,
    Slime,
    Wolf,
    Skeleton,
    Duelist,
    Bragar,
    Swords,
    Ground,
    Water,
    Walls,
    House,
    Trees,
    Decor,
    Props,
    Torii,
    Fx,
    Hit,
    Slash,
    Thrust,
    Quake,
    Digits,
    Light,
    Haze,
    Ui,
    Souls,
    Works,
    Title,
    Portraits,
}

impl Sheet {
    /// Arquivo, largura e altura de cada quadro, em pixels do desenho.
    const FILES: [(&str, u16, u16); 29] = [
        ("player.png", 64, 64),
        ("people.png", 64, 64),
        ("slime.png", 64, 64),
        ("wolf.png", 64, 64),
        ("skeleton.png", 96, 64),
        ("duelist.png", 96, 64),
        ("bragar.png", 192, 192),
        ("swords.png", 80, 32),
        ("ground.png", 128, 128),
        ("water.png", 128, 128),
        ("walls.png", 32, 64),
        ("house.png", 48, 128),
        ("trees.png", 96, 128),
        ("decor.png", 32, 32),
        ("props.png", 64, 64),
        ("torii.png", 240, 176),
        ("fx.png", 32, 32),
        ("hit.png", 96, 96),
        ("slash.png", 96, 96),
        ("thrust.png", 96, 96),
        ("quake.png", 256, 256),
        ("digits.png", 32, 32),
        ("light.png", 128, 128),
        ("haze.png", 256, 256),
        ("ui.png", 48, 48),
        ("souls.png", 32, 32),
        ("works.png", 64, 64),
        ("title.png", 640, 360),
        ("portraits.png", 192, 112),
    ];

    fn cell(self) -> (u16, u16) {
        let (_, w, h) = Sheet::FILES[self as usize];
        (w, h)
    }

    /// O tamanho do quadro no mundo.
    pub fn size(self) -> Vec2 {
        let (w, h) = self.cell();
        vec2(f32::from(w), f32::from(h)) / DENSITY
    }

    /// As folhas de quem pode piscar em branco ao ser atingido.
    fn flashes(at: usize) -> bool {
        at <= Sheet::Bragar as usize
    }
}

/// Lê as folhas da pasta. Uma folha com problema vira magenta e gera um aviso.
pub fn load_images(dir: &Path) -> (Vec<Image>, Vec<String>) {
    let mut warnings = Vec::new();
    let images = Sheet::FILES
        .iter()
        .map(|&(file, w, h)| {
            read_sheet(&dir.join(file), w, h).unwrap_or_else(|problem| {
                warnings.push(format!("{file}: {problem}"));
                Image::gen_image_color(w, h, MAGENTA)
            })
        })
        .collect();
    (images, warnings)
}

fn read_sheet(path: &Path, w: u16, h: u16) -> Result<Image, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("não consegui abrir ({e})"))?;
    let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png))
        .map_err(|_| "não é um PNG válido".to_string())?;
    if image.width == 0 || image.height == 0 || image.width % w != 0 || image.height % h != 0 {
        return Err(format!(
            "tem {}×{} pixels, mas precisa ser feita de quadros de {w}×{h}",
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
    /// Em radianos, em volta do centro do quadro ou de `pivot`.
    pub turn: f32,
    /// Ponto do mundo em volta do qual o quadro gira.
    pub pivot: Option<Vec2>,
    /// Silhueta toda branca, para o clarão dos acertos.
    pub white: bool,
    pub tint: Color,
    /// Ampliação em volta do centro, para efeitos.
    pub scale: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            flip_x: false,
            flip_y: false,
            turn: 0.0,
            pivot: None,
            white: false,
            tint: WHITE,
            scale: 1.0,
        }
    }
}

/// As folhas prontas para desenhar.
pub struct Sprites {
    normal: Vec<Texture2D>,
    /// Silhuetas brancas das primeiras folhas, as dos personagens.
    white: Vec<Texture2D>,
}

impl Sprites {
    pub fn load(images: &[Image]) -> Self {
        let upload = |image: &Image| {
            let texture = Texture2D::from_image(image);
            texture.set_filter(FilterMode::Nearest);
            texture
        };
        let normal: Vec<_> = images.iter().map(upload).collect();
        // Luz e névoa são ampliadas e precisam continuar macias.
        for soft in [Sheet::Light, Sheet::Haze] {
            normal[soft as usize].set_filter(FilterMode::Linear);
        }
        let white = images
            .iter()
            .enumerate()
            .filter(|(at, _)| Sheet::flashes(*at))
            .map(|(_, image)| {
                let mut image = image.clone();
                for pixel in image.get_image_data_mut() {
                    *pixel = [255, 255, 255, pixel[3]];
                }
                upload(&image)
            })
            .collect();
        Sprites { normal, white }
    }

    /// Desenha o quadro `frame`, contado por linhas, com o canto em (`x`, `y`) do mundo.
    pub fn draw(&self, sheet: Sheet, frame: u32, (x, y): (f32, f32), look: Look) {
        let texture = match self.white.get(sheet as usize) {
            Some(white) if look.white => white,
            _ => &self.normal[sheet as usize],
        };
        let (w, h) = sheet.cell();
        let (w, h) = (f32::from(w), f32::from(h));
        let across = (texture.width() / w) as u32;
        // Uma folha substituta tem um quadro só.
        let frame = frame % (across * (texture.height() / h) as u32).max(1);
        let corner = vec2((frame % across) as f32 * w, (frame / across) as f32 * h);
        let size = sheet.size();
        let params = DrawTextureParams {
            dest_size: Some(size * look.scale),
            source: Some(Rect::new(corner.x, corner.y, w, h)),
            rotation: look.turn,
            flip_x: look.flip_x,
            flip_y: look.flip_y,
            pivot: look.pivot,
        };
        let at = vec2(x, y) - size * (look.scale - 1.0) / 2.0;
        draw_texture_ex(texture, snap(at.x), snap(at.y), look.tint, params);
    }

    /// Desenha um pedaço da folha, medido em pixels do desenho, em um retângulo da tela.
    pub fn piece(&self, sheet: Sheet, source: Rect, to: Rect, tint: Color) {
        let params = DrawTextureParams {
            dest_size: Some(to.size()),
            source: Some(source),
            ..Default::default()
        };
        draw_texture_ex(&self.normal[sheet as usize], to.x, to.y, tint, params);
    }

    /// Estica o miolo de uma moldura sem deformar os cantos.
    pub fn frame(&self, style: u32, to: Rect, tint: Color) {
        let side = f32::from(Sheet::Ui.cell().0);
        let corner = 8.0_f32.min(to.w / 2.0).min(to.h / 2.0);
        let cut = corner * DENSITY;
        let left = style as f32 * side;
        let columns = [
            (left, cut, to.x, corner),
            (
                left + cut,
                side - 2.0 * cut,
                to.x + corner,
                to.w - 2.0 * corner,
            ),
            (left + side - cut, cut, to.right() - corner, corner),
        ];
        let rows = [
            (0.0, cut, to.y, corner),
            (cut, side - 2.0 * cut, to.y + corner, to.h - 2.0 * corner),
            (side - cut, cut, to.bottom() - corner, corner),
        ];
        for (sx, sw, x, w) in columns {
            for (sy, sh, y, h) in rows {
                if w > 0.0 && h > 0.0 {
                    let source = Rect::new(sx, sy, sw, sh);
                    self.piece(Sheet::Ui, source, Rect::new(x, y, w, h), tint);
                }
            }
        }
    }
}

/// Encosta na grade de pixels da tela, para os desenhos não tremerem.
pub fn snap(v: f32) -> f32 {
    (v * DENSITY).round() / DENSITY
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
            Image::gen_image_color(w, 64, WHITE).export_png(dir.join(name).to_str().unwrap());
        };
        save("slime.png", 128);
        save("wolf.png", 70);
        fs::write(dir.join("fx.png"), b"nada a ver").unwrap();

        let (images, warnings) = load_images(&dir);
        let corner = |sheet: Sheet| images[sheet as usize].get_pixel(0, 0);
        assert_eq!(corner(Sheet::Slime), WHITE);
        for (sheet, file) in [
            (Sheet::Wolf, "wolf.png"),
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

    #[test]
    fn every_sheet_of_the_game_loads() {
        let (images, warnings) = load_images(&crate::root().join("assets/sprites"));
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(images.len(), Sheet::Portraits as usize + 1);
    }
}
