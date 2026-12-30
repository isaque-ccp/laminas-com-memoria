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
    Leech,
    Acolyte,
    Guard,
    Scaled,
    Warden,
    Bellows,
    Matron,
    HighAcolyte,
    Apothecary,
    Captain,
    Gardener,
    Viper,
    Toad,
    Akane,
    /// Bragar e Akane caindo.
    BragarFall,
    AkaneFall,
    /// Os inimigos das dez áreas: javali, arqueiro de ossos, lanterna e o Galhada.
    Boar,
    BoneArcher,
    Lantern,
    Stag,
    /// A cabeça da serpente, em 16 direções.
    Murasaki,
    Swords,
    Ground,
    Water,
    Walls,
    House,
    Trees,
    Decor,
    Props,
    Torii,
    Garden,
    Blood,
    GardenTrees,
    Portal,
    /// Os portais entre os mundos: arco, redemoinho e lacre de cada um.
    Gates,
    /// Musgo, lama e piso de escamas do reino de Murasaki.
    Swamp,
    Venom,
    SwampTrees,
    /// Miudezas do chão do pântano.
    Mire,
    /// O arco de costelas e o espinheiro.
    Bones,
    /// Muros do Ninho de Escamas.
    Scales,
    Toxic,
    /// A frente do Ninho de Escamas.
    Lair,
    /// Placas de ferro da Fortaleza e mármore do Palácio.
    Halls,
    Lava,
    /// Muros da Fortaleza e do Palácio. O último quadro é a grade dos guardas.
    Keep,
    Court,
    /// As frentes dos dois.
    Fortress,
    Palace,
    /// A lótus, o buraco, a poça verde e a Presa viva.
    Serpent,
    /// Poças, espinhos e lanças de sangue.
    Hemo,
    /// O fogo da forja e o veneno dos frascos.
    Bursts,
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
    /// Amuletos e a gota de vida.
    Loot,
    /// Armadura e anéis: capacete, luva, cinto, bota e anel.
    Wear,
    /// Os bônus dos chefes.
    Boons,
    /// Os ícones das skills e dos modificadores.
    Skills,
    /// Os sinais do mapa.
    Pins,
    Title,
    Portraits,
    Logo,
    /// Os frascos de vida e de mana, com o nível pelos usos.
    Flasks,
    /// Os orbes da Forja, na ordem de `OrbKind::ALL`.
    Orbs,
    /// Projéteis e efeitos das armas e skills novas.
    Shots,
    /// As raízes do Galhada: rachadura, broto, erguidas e murchas.
    Roots,
    /// A flecha do Arqueiro de Ossos, apontando para a direita.
    BoneArrow,
}

impl Sheet {
    /// Arquivo, largura e altura de cada quadro, em pixels do desenho.
    const FILES: [(&str, u16, u16); 83] = [
        ("player.png", 64, 64),
        ("people.png", 64, 64),
        ("slime.png", 64, 64),
        ("wolf.png", 64, 64),
        ("skeleton.png", 96, 64),
        ("duelist.png", 96, 64),
        ("bragar.png", 192, 192),
        ("leech.png", 64, 64),
        ("acolyte.png", 64, 64),
        ("guard.png", 128, 112),
        ("scaled.png", 128, 112),
        ("warden.png", 128, 112),
        ("bellows.png", 128, 112),
        ("matron.png", 128, 112),
        ("high_acolyte.png", 128, 112),
        ("apothecary.png", 128, 112),
        ("captain.png", 128, 112),
        ("gardener.png", 128, 112),
        ("viper.png", 64, 64),
        ("toad.png", 64, 64),
        ("akane.png", 128, 96),
        ("bragar_fall.png", 192, 192),
        ("akane_fall.png", 128, 96),
        ("boar.png", 64, 64),
        ("bone_archer.png", 96, 64),
        ("lantern.png", 64, 64),
        ("stag.png", 128, 112),
        ("murasaki.png", 112, 112),
        ("swords.png", 80, 32),
        ("ground.png", 128, 128),
        ("water.png", 128, 128),
        ("walls.png", 32, 64),
        ("house.png", 48, 128),
        ("trees.png", 96, 128),
        ("decor.png", 32, 32),
        ("props.png", 64, 64),
        ("torii.png", 240, 176),
        ("garden.png", 128, 128),
        ("blood.png", 128, 128),
        ("garden_trees.png", 96, 128),
        ("portal.png", 240, 176),
        ("gates.png", 240, 176),
        ("swamp.png", 128, 128),
        ("venom.png", 128, 128),
        ("swamp_trees.png", 96, 128),
        ("mire.png", 32, 32),
        ("bones.png", 240, 176),
        ("scales.png", 32, 64),
        ("toxic.png", 64, 64),
        ("lair.png", 384, 288),
        ("halls.png", 128, 128),
        ("lava.png", 128, 128),
        ("keep.png", 32, 64),
        ("court.png", 32, 64),
        ("fortress.png", 448, 320),
        ("palace.png", 448, 320),
        ("serpent.png", 64, 64),
        ("hemo.png", 64, 64),
        ("bursts.png", 64, 64),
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
        ("loot.png", 32, 32),
        ("wear.png", 32, 32),
        ("boons.png", 32, 32),
        ("skills.png", 32, 32),
        ("pins.png", 16, 16),
        ("title.png", 640, 360),
        ("portraits.png", 192, 112),
        ("logo.png", 480, 124),
        ("flasks.png", 32, 32),
        ("orbs.png", 32, 32),
        ("shots.png", 64, 64),
        ("roots.png", 64, 64),
        ("bone_arrow.png", 32, 32),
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

    /// As folhas com silhueta branca: quem pode piscar ao ser atingido, e as peças, que ganham
    /// contorno.
    fn flashes(at: usize) -> bool {
        at <= Sheet::Murasaki as usize || at == Sheet::Loot as usize || at == Sheet::Wear as usize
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
    /// Pixels do mundo escondidos na parte de baixo, para quem afunda no chão.
    pub sunk: f32,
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
            sunk: 0.0,
        }
    }
}

/// As folhas prontas para desenhar.
pub struct Sprites {
    normal: Vec<Texture2D>,
    /// Silhuetas brancas das folhas que as usam, na mesma posição de `normal`.
    white: Vec<Option<Texture2D>>,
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
            .map(|(at, image)| {
                Sheet::flashes(at).then(|| {
                    let mut image = image.clone();
                    for pixel in image.get_image_data_mut() {
                        *pixel = [255, 255, 255, pixel[3]];
                    }
                    upload(&image)
                })
            })
            .collect();
        Sprites { normal, white }
    }

    /// Desenha o quadro `frame`, contado por linhas, com o canto em (`x`, `y`) do mundo.
    pub fn draw(&self, sheet: Sheet, frame: u32, (x, y): (f32, f32), look: Look) {
        let texture = match self.white.get(sheet as usize).and_then(Option::as_ref) {
            Some(white) if look.white => white,
            _ => &self.normal[sheet as usize],
        };
        let (w, h) = sheet.cell();
        let (w, h) = (f32::from(w), f32::from(h));
        let across = (texture.width() / w) as u32;
        // Uma folha substituta tem um quadro só.
        let frame = frame % (across * (texture.height() / h) as u32).max(1);
        let corner = vec2((frame % across) as f32 * w, (frame / across) as f32 * h);
        let size = sheet.size() - vec2(0.0, look.sunk);
        let params = DrawTextureParams {
            dest_size: Some(size * look.scale),
            source: Some(Rect::new(corner.x, corner.y, w, h - look.sunk * DENSITY)),
            rotation: look.turn,
            flip_x: look.flip_x,
            flip_y: look.flip_y,
            pivot: look.pivot,
        };
        let at = vec2(x, y) - size * (look.scale - 1.0) / 2.0;
        draw_texture_ex(texture, snap(at.x), snap(at.y), look.tint, params);
    }

    /// Cobre `to` com uma folha que se repete, sem emenda com os pedaços vizinhos. `to` não pode
    /// passar de um quadro para o outro.
    pub fn tile(&self, sheet: Sheet, frame: u32, to: Rect, tint: Color) {
        let side = sheet.size();
        let across = (self.normal[sheet as usize].width() / DENSITY / side.x) as u32;
        let frame = vec2(
            (frame % across.max(1)) as f32,
            (frame / across.max(1)) as f32,
        ) * side;
        let inside = vec2(to.x.rem_euclid(side.x), to.y.rem_euclid(side.y));
        let from = (frame + inside) * DENSITY;
        let source = Rect::new(from.x, from.y, to.w * DENSITY, to.h * DENSITY);
        self.piece(sheet, source, to, tint);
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
        assert_eq!(images.len(), Sheet::BoneArrow as usize + 1);
    }

    #[test]
    fn skills_sheet_has_twenty_eight_icons() {
        let (images, warnings) = load_images(&crate::root().join("assets/sprites"));
        assert!(warnings.is_empty(), "{warnings:?}");
        let skills = &images[Sheet::Skills as usize];
        assert_eq!((skills.width, skills.height), (32 * 28, 32));
    }

    #[test]
    fn extended_and_new_sheets_have_expected_sizes() {
        let (images, warnings) = load_images(&crate::root().join("assets/sprites"));
        assert!(warnings.is_empty(), "{warnings:?}");
        let size = |sheet: Sheet| (images[sheet as usize].width, images[sheet as usize].height);
        assert_eq!(size(Sheet::Swords), (80, 32 * 37));
        assert_eq!(size(Sheet::Souls), (32 * 31, 32));
        assert_eq!(size(Sheet::Shots), (64 * 25, 64));
    }
}
