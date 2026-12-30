//! O chão do mundo, pintado aos pedaços perto da câmera: texturas contínuas com bordas orgânicas.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE, Tile};
use macroquad::prelude::*;

use crate::scenery::{Region, Scenery, fortress_backdrop, passage_spans, scatter, smooth};
use crate::sprites::{DENSITY, Sheet};

/// Blocos por lado de cada pedaço pintado.
const CHUNK: i32 = 16;
/// Pixels de desenho por bloco.
const PX: i32 = (TILE * DENSITY) as i32;
const SIDE: i32 = CHUNK * PX;
/// Margem em volta do pedaço, para as bordas enxergarem os vizinhos.
const EDGE: i32 = 40;
const WIDE: i32 = SIDE + 2 * EDGE;

/// As pedras dos caminhos: topo, meio e pé.
const SAND: [[f32; 3]; 3] = [
    [238.0, 226.0, 206.0],
    [204.0, 188.0, 176.0],
    [112.0, 80.0, 80.0],
];
const SLATE: [[f32; 3]; 3] = [
    [214.0, 218.0, 232.0],
    [164.0, 168.0, 192.0],
    [84.0, 78.0, 104.0],
];
const PEARL: [[f32; 3]; 3] = [
    [236.0, 220.0, 232.0],
    [202.0, 182.0, 206.0],
    [92.0, 52.0, 84.0],
];

const LILAC: [[f32; 3]; 3] = [
    [186.0, 172.0, 214.0],
    [138.0, 122.0, 172.0],
    [58.0, 40.0, 84.0],
];

/// O tapete de cada castelo: fundo, barra, desenho e contorno do desenho.
struct Rug([[f32; 3]; 5]);

const SNAKE: Rug = Rug([
    [48.0, 22.0, 70.0],
    [104.0, 196.0, 84.0],
    [84.0, 34.0, 112.0],
    [152.0, 84.0, 190.0],
    [104.0, 44.0, 136.0],
]);
const EMBERS: Rug = Rug([
    [44.0, 18.0, 24.0],
    [240.0, 150.0, 58.0],
    [104.0, 34.0, 34.0],
    [216.0, 92.0, 48.0],
    [138.0, 44.0, 40.0],
]);
const VELVET: Rug = Rug([
    [58.0, 8.0, 34.0],
    [232.0, 196.0, 112.0],
    [112.0, 16.0, 44.0],
    [214.0, 72.0, 88.0],
    [150.0, 26.0, 54.0],
]);

/// Barra nas beiras e losangos no meio, como o dorso de uma cobra.
fn carpet(Rug(tones): &Rug, edge: Option<i32>, x: i32, y: i32) -> [f32; 3] {
    let (u, v) = ((x + 16).rem_euclid(32) - 16, y.rem_euclid(24) - 12);
    let rhomb = u.abs() * 3 + v.abs() * 4;
    match edge {
        Some(1 | 2) => tones[0],
        Some(4 | 5) => tones[1],
        Some(_) => tones[2],
        None if (36..44).contains(&rhomb) => tones[3],
        None if rhomb < 12 => tones[1],
        None => tones[4],
    }
}

/// Espuma, beira, raso e a sombra da margem.
type Shore = [[u8; 3]; 4];
const CLEAR: Shore = [
    [226, 250, 255],
    [150, 230, 240],
    [120, 220, 232],
    [18, 26, 92],
];
const BLOODY: Shore = [[236, 120, 124], [206, 62, 80], [176, 44, 66], [44, 4, 28]];
const MOLTEN: Shore = [
    [255, 243, 168],
    [255, 170, 62],
    [246, 112, 50],
    [64, 12, 20],
];
const TOXIC: Shore = [[232, 255, 176], [156, 240, 90], [96, 206, 80], [14, 30, 52]];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Soil {
    Grass,
    Earth,
    Slabs,
    Planks,
    Water,
    /// A água rasa do pântano, com o fundo à vista.
    Shallow,
}

/// As folhas de textura do chão. Ficam na memória porque o chão é pintado durante o jogo.
pub struct Cloths {
    ground: Image,
    /// Musgo e terra do Jardim Carmesim.
    garden: Image,
    /// Musgo, lama e escamas do reino de Murasaki.
    swamp: Image,
    /// Ferro da Fortaleza e mármore do Palácio.
    halls: Image,
}

impl Cloths {
    pub fn new(images: &[Image]) -> Self {
        let of = |sheet: Sheet| images[sheet as usize].clone();
        Cloths {
            ground: of(Sheet::Ground),
            garden: of(Sheet::Garden),
            swamp: of(Sheet::Swamp),
            halls: of(Sheet::Halls),
        }
    }
}

/// A coluna e a linha de um pedaço.
type Spot = (i32, i32);

/// Um pedaço pintado: onde fica e os pixels.
type Painted = (Spot, Vec<u8>);

/// Pedaços pintados ao mesmo tempo, sem tirar a vez do resto do jogo.
const BRUSHES: usize = 3;
/// Quantos pedaços além da tela são pintados antes de aparecer, e quantos continuam guardados.
/// A folga entre os dois evita repintar quem anda para lá e para cá.
const AHEAD: i32 = 1;
const KEPT: i32 = 2;

/// O chão de um lugar. Só o que está perto da câmera fica pintado, para o tamanho do mapa não pesar.
pub struct Ground {
    painter: Arc<Painter>,
    /// Um pedaço sem textura já foi pedido e ainda está sendo pintado.
    chunks: RefCell<HashMap<Spot, Option<Texture2D>>>,
    done: (Sender<Painted>, Receiver<Painted>),
}

impl Ground {
    pub fn new(map: &Map, scenery: &Arc<Scenery>, cloths: &Arc<Cloths>) -> Self {
        Ground {
            painter: Arc::new(Painter::new(map, scenery, cloths)),
            chunks: RefCell::default(),
            done: channel(),
        }
    }

    /// Pinta em paralelo os pedaços visíveis nesta vista, sem usar OpenGL (para medir CPU).
    #[cfg(test)]
    pub(crate) fn paint_cpu(&self, view: Rect) -> usize {
        let spots = near(&self.painter.map, view, 0);
        let painter = &self.painter;
        let painted: Vec<Vec<u8>> = std::thread::scope(|scope| {
            let jobs: Vec<_> = spots
                .iter()
                .map(|&(x, y)| scope.spawn(move || painter.chunk(x, y)))
                .collect();
            jobs.into_iter()
                .map(|job| job.join().expect("a pintura do chão não falha"))
                .collect()
        });
        painted.iter().map(Vec::len).sum()
    }

    /// Solta as texturas de um lugar que ficou para trás.
    pub fn forget(&self) {
        self.chunks.borrow_mut().clear();
    }

    pub fn draw(&self, view: Rect, veiled: bool) {
        self.paint(view, veiled);
        let size = CHUNK as f32 * TILE;
        let chunks = self.chunks.borrow();
        for spot in near(&self.painter.map, view, 0) {
            if let Some(Some(chunk)) = chunks.get(&spot) {
                let params = DrawTextureParams {
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                };
                let at = (spot.0 as f32 * size, spot.1 as f32 * size);
                draw_texture_ex(chunk, at.0, at.1, WHITE, params);
            }
        }
    }

    /// Guarda o que ficou pronto, pinta na hora o que já aparece e pede o que vem a seguir.
    /// Atrás do véu escuro da porta, reparte os pedaços entre quadros para nunca travar.
    fn paint(&self, view: Rect, veiled: bool) {
        let painter = &self.painter;
        let mut chunks = self.chunks.borrow_mut();
        for (spot, bytes) in self.done.1.try_iter() {
            // Quem já apareceu foi pintado na hora, e quem ficou longe não faz mais falta.
            if let Some(slot @ None) = chunks.get_mut(&spot) {
                *slot = Some(texture(&bytes));
            }
        }
        let missing = |chunks: &HashMap<Spot, Option<Texture2D>>, margin| -> Vec<Spot> {
            let near = near(&painter.map, view, margin).into_iter();
            near.filter(|spot| !matches!(chunks.get(spot), Some(Some(_))))
                .collect()
        };
        if veiled {
            let queued: Vec<Spot> = missing(&chunks, 0)
                .into_iter()
                .filter(|spot| !chunks.contains_key(spot))
                .collect();
            for spot in queued {
                chunks.insert(spot, None);
                let (painter, done) = (painter.clone(), self.done.0.clone());
                std::thread::spawn(move || {
                    let _ = done.send((spot, painter.chunk(spot.0, spot.1)));
                });
            }
        } else {
            // Só acontece ao chegar a um lugar já sem véu: quem anda encontra o pedaço pintado.
            let now = missing(&chunks, 0);
            let painted: Vec<Vec<u8>> = std::thread::scope(|scope| {
                let jobs: Vec<_> = now
                    .iter()
                    .map(|&(x, y)| scope.spawn(move || painter.chunk(x, y)))
                    .collect();
                jobs.into_iter()
                    .map(|job| job.join().expect("a pintura do chão não falha"))
                    .collect()
            });
            for (spot, bytes) in now.into_iter().zip(painted) {
                chunks.insert(spot, Some(texture(&bytes)));
            }
        }
        let kept = near(&painter.map, view, KEPT);
        chunks.retain(|spot, _| kept.contains(spot));
        let busy = chunks.values().filter(|chunk| chunk.is_none()).count();
        let next = missing(&chunks, AHEAD)
            .into_iter()
            .filter(|spot| !chunks.contains_key(spot));
        for spot in next.take(BRUSHES.saturating_sub(busy)).collect::<Vec<_>>() {
            chunks.insert(spot, None);
            let (painter, done) = (painter.clone(), self.done.0.clone());
            std::thread::spawn(move || {
                // O jogo pode ter fechado enquanto este pedaço era pintado.
                let _ = done.send((spot, painter.chunk(spot.0, spot.1)));
            });
        }
    }
}

/// Os pedaços do mapa que a tela mostra, com `margin` a mais para cada lado.
fn near(map: &Map, view: Rect, margin: i32) -> Vec<Spot> {
    let size = CHUNK as f32 * TILE;
    let span = |from: f32, to: f32, blocks: usize| {
        let last = blocks.div_ceil(CHUNK as usize) as i32 - 1;
        let at = |v: f32| (v / size).floor() as i32;
        (at(from) - margin).max(0)..=(at(to) + margin).min(last)
    };
    let across = span(view.x, view.right(), map.w);
    span(view.y, view.bottom(), map.h)
        .flat_map(|y| across.clone().map(move |x| (x, y)))
        .collect()
}

fn texture(bytes: &[u8]) -> Texture2D {
    let texture = Texture2D::from_rgba8(SIDE as u16, SIDE as u16, bytes);
    texture.set_filter(FilterMode::Nearest);
    texture
}

struct Painter {
    map: Map,
    scenery: Arc<Scenery>,
    cloths: Arc<Cloths>,
    /// Centro da arena, em pixels de desenho.
    arena: Option<(f32, f32)>,
    passages: Vec<(i32, i32, i32, Place)>,
    forge_back: Option<(i32, i32, i32)>,
}

impl Painter {
    fn new(map: &Map, scenery: &Arc<Scenery>, cloths: &Arc<Cloths>) -> Self {
        Painter {
            map: map.clone(),
            scenery: scenery.clone(),
            cloths: cloths.clone(),
            arena: map
                .first(Marker::Arena)
                .map(|p| (p.x * DENSITY, p.y * DENSITY)),
            passages: passage_spans(map),
            forge_back: fortress_backdrop(map),
        }
    }

    fn base_soil(&self, tx: i32, ty: i32) -> Soil {
        if let Some((x0, x1, dy)) = self.forge_back
            && (x0..=x1).contains(&tx)
            && ty < dy
        {
            return Soil::Slabs;
        }
        let h = self.map.h as i32;
        for &(x0, x1, dy, to) in &self.passages {
            let in_mouth = if dy < h / 2 {
                (x0..=x1).contains(&tx) && (0..=dy).contains(&ty)
            } else {
                (x0..=x1).contains(&tx) && (dy..h).contains(&ty)
            };
            if in_mouth {
                let stone = self.map.place().area_level().is_some_and(|n| n >= 6)
                    && to.area_level().is_none_or(|n| n >= 6);
                return if stone { Soil::Slabs } else { Soil::Earth };
            }
        }
        match self.map.tile(tx, ty) {
            Tile::Grass | Tile::Tree | Tile::Grave | Tile::Fence | Tile::Lantern => Soil::Grass,
            Tile::Path | Tile::Torii | Tile::Post | Tile::House | Tile::Roof | Tile::Door => {
                Soil::Earth
            }
            Tile::Veil(_) if self.map.place() == Place::Heart => Soil::Earth,
            Tile::Floor | Tile::Wall | Tile::Gate | Tile::Seal(_) | Tile::Veil(_) => Soil::Slabs,
            Tile::Bridge => Soil::Planks,
            Tile::Water => Soil::Water,
            Tile::Shallow => Soil::Shallow,
        }
    }

    /// O material de um pixel. As bordas entre grama, terra, pedra e água ondulam.
    fn soil(&self, x: i32, y: i32) -> Soil {
        let (tx, ty) = (x.div_euclid(PX), y.div_euclid(PX));
        let here_tile = self.map.tile(tx, ty);
        let base = self.base_soil(tx, ty);
        if matches!(here_tile, Tile::Bridge | Tile::Wall | Tile::Gate | Tile::Veil(_)) {
            return base;
        }
        // No castelo tudo é reto, menos o veneno.
        if self.map.place().castle() {
            return match base {
                Soil::Grass => Soil::Earth,
                other => other,
            };
        }
        let (fx, fy) = (x as f32, y as f32);
        let wave = |seed| {
            (smooth(fx / 23.0, fy / 23.0, seed) - 0.5) * 26.0
                + (smooth(fx / 7.0, fy / 7.0, seed + 1) - 0.5) * 7.0
        };
        let (wx, wy) = (x + wave(1) as i32, y + wave(3) as i32);
        match self.base_soil(wx.div_euclid(PX), wy.div_euclid(PX)) {
            // A ponte e o muro têm lados retos.
            Soil::Planks => base,
            other => other,
        }
    }

    fn in_garden(&self, x: i32, y: i32) -> bool {
        let (x, y) = (x as f32 / DENSITY, y as f32 / DENSITY);
        self.scenery.region(x, y) == Region::Garden
    }

    fn in_swamp(&self) -> bool {
        matches!(self.map.place(), Place::Swamp | Place::Nest)
    }

    fn sample(&self, soil: Soil, x: i32, y: i32) -> [f32; 3] {
        let place = self.map.place();
        let texture = match soil {
            Soil::Slabs if matches!(place, Place::Forge | Place::Foundry | Place::Palace) => {
                &self.cloths.halls
            }
            Soil::Grass | Soil::Earth | Soil::Slabs | Soil::Shallow if self.in_swamp() => {
                &self.cloths.swamp
            }
            Soil::Grass | Soil::Earth if self.in_garden(x, y) => &self.cloths.garden,
            _ => &self.cloths.ground,
        };
        let column = match soil {
            Soil::Slabs if matches!(place, Place::Forge | Place::Foundry) => 0,
            Soil::Slabs if place == Place::Palace => 1,
            Soil::Grass => 0,
            Soil::Earth | Soil::Shallow => 1,
            Soil::Slabs => 2,
            Soil::Planks | Soil::Water => 3,
        };
        let side = 128;
        let (tx, ty) = (x.rem_euclid(side) + column * side, y.rem_euclid(side));
        let (w, h) = (i32::from(texture.width), i32::from(texture.height));
        // Uma folha substituta, menor, se repete.
        let at = ((ty % h * w + tx % w) * 4) as usize;
        std::array::from_fn(|i| f32::from(texture.bytes[at + i]))
    }

    fn chunk(&self, cx: i32, cy: i32) -> Vec<u8> {
        let (left, top) = (cx * SIDE, cy * SIDE);
        // Se os 3×3 blocos em volta têm o mesmo material, a borda ondulada não muda nada.
        let (tx0, ty0) = ((left - EDGE).div_euclid(PX) - 1, (top - EDGE).div_euclid(PX) - 1);
        let (tw, th) = ((WIDE / PX + 5) as usize, (WIDE / PX + 5) as usize);
        let mut base_grid = Vec::with_capacity(tw * th);
        for gy in 0..th as i32 {
            for gx in 0..tw as i32 {
                base_grid.push(self.base_soil(tx0 + gx, ty0 + gy));
            }
        }
        let mut uniform = vec![None; tw * th];
        if !self.map.place().castle() {
            for gy in 1..th - 1 {
                for gx in 1..tw - 1 {
                    let center = base_grid[gy * tw + gx];
                    let same = (-1..=1).all(|dy| {
                        (-1..=1).all(|dx| {
                            base_grid[(gy as i32 + dy) as usize * tw + (gx as i32 + dx) as usize]
                                == center
                        })
                    });
                    if same {
                        uniform[gy * tw + gx] = Some(center);
                    }
                }
            }
        }
        let mut soils = Vec::with_capacity((WIDE * WIDE) as usize);
        for y in 0..WIDE {
            let wy = top + y - EDGE;
            let gy = (wy.div_euclid(PX) - ty0) as usize;
            for x in 0..WIDE {
                let wx = left + x - EDGE;
                let gx = (wx.div_euclid(PX) - tx0) as usize;
                let s = match uniform[gy * tw + gx] {
                    Some(same) => same,
                    None => self.soil(wx, wy),
                };
                soils.push(s);
            }
        }
        let soil = |x: i32, y: i32| soils[((y + EDGE) * WIDE + x + EDGE) as usize];
        // Máscara por bloco do pedaço: sombras de muros (bits 9..11) e árvores nos 3×3 vizinhos (bits 0..8).
        let block = |x: i32, y: i32| {
            matches!(
                self.map.tile(x, y),
                Tile::Wall | Tile::House | Tile::Door | Tile::Roof
            )
        };
        let mut masks = [0u16; (CHUNK * CHUNK) as usize];
        let mut patches = [0.0f32; ((CHUNK * 2 + 1) * (CHUNK * 2 + 1)) as usize];
        let mut tints = [[0.0f32; 3]; ((CHUNK * 2 + 1) * (CHUNK * 2 + 1)) as usize];
        let pw = (CHUNK * 2 + 1) as usize;
        for gy in 0..=CHUNK * 2 {
            for gx in 0..=CHUNK * 2 {
                let wx = left + gx * (PX / 2);
                let wy = top + gy * (PX / 2);
                let idx = gy as usize * pw + gx as usize;
                patches[idx] = smooth(wx as f32 / 90.0, wy as f32 / 90.0, 40);
                tints[idx] = self.scenery.soil(wx as f32 / DENSITY, wy as f32 / DENSITY);
            }
        }
        for ty in 0..CHUNK {
            for tx in 0..CHUNK {
                let (mtx, mty) = (cx * CHUNK + tx, cy * CHUNK + ty);
                let mut m = 0u16;
                if !block(mtx, mty) {
                    if block(mtx, mty - 1) {
                        m |= 1 << 9;
                    }
                    if block(mtx - 1, mty) {
                        m |= 1 << 10;
                    }
                }
                let forge_tree = self
                    .forge_back
                    .is_some_and(|(x0, x1, dy)| (x0 - 1..=x1 + 1).contains(&mtx) && mty <= dy);
                if !forge_tree {
                    for oy in -1..=1 {
                        for ox in -1..=1 {
                            if self.map.tile(mtx + ox, mty + oy) == Tile::Tree {
                                m |= 1 << ((oy + 1) * 3 + (ox + 1));
                            }
                        }
                    }
                }
                masks[(ty * CHUNK + tx) as usize] = m;
            }
        }
        let mut out = vec![0_u8; (SIDE * SIDE * 4) as usize];
        for y in 0..SIDE {
            let ty = y / PX;
            let gy = (y / (PX / 2)) as usize;
            let fy = (y % (PX / 2)) as f32 / (PX / 2) as f32;
            for x in 0..SIDE {
                let mask = masks[(ty * CHUNK + x / PX) as usize];
                let gx = (x / (PX / 2)) as usize;
                let fx = (x % (PX / 2)) as f32 / (PX / 2) as f32;
                let idx0 = gy * pw + gx;
                let idx1 = (gy + 1) * pw + gx;
                let patch = (patches[idx0] + (patches[idx0 + 1] - patches[idx0]) * fx) * (1.0 - fy)
                    + (patches[idx1] + (patches[idx1 + 1] - patches[idx1]) * fx) * fy;
                let tint = std::array::from_fn(|i| {
                    let top = tints[idx0][i] + (tints[idx0 + 1][i] - tints[idx0][i]) * fx;
                    let low = tints[idx1][i] + (tints[idx1 + 1][i] - tints[idx1][i]) * fx;
                    top + (low - top) * fy
                });
                let color = self.pixel(&soil, x, y, left + x, top + y, mask, patch, tint);
                let at = ((y * SIDE + x) * 4) as usize;
                out[at..at + 4].copy_from_slice(&color);
            }
        }
        for ty in 0..CHUNK {
            for tx in 0..CHUNK {
                self.litter(
                    &mut out,
                    &soil,
                    (tx, ty),
                    (cx * CHUNK + tx, cy * CHUNK + ty),
                );
            }
        }
        out
    }

    /// A cor de um pixel: (`x`, `y`) no pedaço e (`wx`, `wy`) no mundo.
    #[allow(clippy::too_many_arguments)]
    fn pixel(
        &self,
        soil: &impl Fn(i32, i32) -> Soil,
        x: i32,
        y: i32,
        wx: i32,
        wy: i32,
        mask: u16,
        patch: f32,
        tint: [f32; 3],
    ) -> [u8; 4] {
        let here = soil(x, y);
        let water = |dx: i32, dy: i32| soil(x + dx, y + dy) == Soil::Water;
        if self.map.place().castle() {
            let (dark, rug) = match self.map.place() {
                Place::Forge => ([22, 14, 24, 255], &EMBERS),
                Place::Palace => ([30, 8, 28, 255], &VELVET),
                _ => ([20, 13, 36, 255], &SNAKE),
            };
            let tile = self.map.tile(wx.div_euclid(PX), wy.div_euclid(PX));
            if tile == Tile::Wall {
                // Por dentro da pedra só há escuro.
                return dark;
            }
            if here == Soil::Earth {
                let edge = (1..=7).find(|d| {
                    let ways = [(*d, 0), (-d, 0), (0, *d), (0, -d)];
                    let off = |(dx, dy): (i32, i32)| soil(x + dx, y + dy) != Soil::Earth;
                    ways.into_iter().any(off)
                });
                return self.finish(carpet(rug, edge, wx, wy), 1.0, wx, wy, mask, tint);
            }
        }
        if here == Soil::Water {
            let tones = match self.map.place() {
                Place::Forge | Place::Foundry => MOLTEN,
                Place::Village => CLEAR,
                place if place.area_level().is_some() => CLEAR,
                Place::Crimson | Place::Palace => BLOODY,
                _ => TOXIC,
            };
            return shore(&water, wx, wy, tones);
        }
        if here == Soil::Shallow {
            return self.puddle(soil, (x, y), (wx, wy), mask, tint);
        }
        let land = here != Soil::Planks;
        // Barranco: a terra aparece onde o chão termina na água.
        if land && water(0, 9) && let Some(deep) = (1..=9).find(|d| water(0, *d)) {
            // Terra roxa no Jardim e no pântano.
            let garden = matches!(self.map.place(), Place::Crimson | Place::Swamp);
            let c = match deep {
                9 if garden => [96.0, 78.0, 108.0],
                1 => [74.0, 52.0, 74.0],
                9 => [58.0, 84.0, 66.0],
                _ => {
                    let rough = scatter(wx / 3, wy / 2) % 5;
                    [[142.0, 96.0, 82.0], [120.0, 80.0, 78.0]][usize::from(rough < 2 || deep < 4)]
                }
            };
            return self.finish(c, 1.0, wx, wy, mask, tint);
        }
        // Tufos de capim caem por cima da terra e da pedra.
        let blade = (scatter(wx.div_euclid(2), wy.div_euclid(24)) % 7) as i32;
        let hangs = matches!(here, Soil::Earth | Soil::Slabs) && soil(x, y - blade) == Soil::Grass;
        let shown = if hangs { Soil::Grass } else { here };
        let mut c = self.sample(shown, wx, wy);
        let mut light = 1.0;
        let grass = |dy: i32| soil(x, y + dy) == Soil::Grass;
        match shown {
            Soil::Grass if hangs && !grass(1 - blade) => light = 0.74,
            Soil::Grass if land && (water(2, 0) || water(-2, 0) || water(0, -2)) => light = 0.66,
            Soil::Grass if !hangs && !grass(-2) => light = 1.12,
            Soil::Grass => {}
            _ if (1..=4).any(|d| grass(-blade - d)) => light = 0.70,
            _ if soil(x + 2, y) == Soil::Grass || soil(x - 2, y) == Soil::Grass => light = 0.70,
            _ if grass(2) => light = 0.78,
            _ => {}
        }
        // Manchas largas quebram a repetição da textura.
        light *= match shown {
            Soil::Grass => 0.92 + (patch * 4.0).floor() * 0.045,
            _ => 0.95 + (patch * 3.0).floor() * 0.03,
        };
        if shown == Soil::Earth {
            light *= self.paving(soil, &mut c, (x, y), (wx, wy));
        }
        if shown == Soil::Slabs
            && let Some(center) = self.arena
        {
            crest(&mut c, wx as f32 - center.0, wy as f32 - center.1);
        }
        self.finish(c, light, wx, wy, mask, tint)
    }

    /// Água rasa: o fundo aparece por baixo do verde animado, com espuma na beira.
    fn puddle(
        &self,
        soil: &impl Fn(i32, i32) -> Soil,
        (x, y): (i32, i32),
        (wx, wy): (i32, i32),
        mask: u16,
        tint: [f32; 3],
    ) -> [u8; 4] {
        let near = |d: i32, found: fn(Soil) -> bool| {
            let ways = [(d, 0), (-d, 0), (0, d), (0, -d)];
            ways.into_iter().any(|(dx, dy)| found(soil(x + dx, y + dy)))
        };
        let dry = |s: Soil| !matches!(s, Soil::Shallow | Soil::Water);
        let wavy = (smooth(wx as f32 / 6.0, wy as f32 / 6.0, 50) * 4.0) as i32;
        let [foam, edge, _, dark] = TOXIC;
        let tone = |[r, g, b]: [u8; 3], a: u8| [r, g, b, a];
        if (1..=1 + wavy / 2).any(|d| near(d, dry)) {
            return tone(foam, 235);
        }
        if (1..=4 + wavy).any(|d| near(d, dry)) {
            return tone(edge, 165);
        }
        // O degrau para a água funda, onde não se pisa.
        if (1..=4).any(|d| near(d, |s| s == Soil::Water)) {
            return tone(dark, 150);
        }
        let bed = self.sample(Soil::Shallow, wx, wy);
        let [r, g, b, _] =
            self.finish([bed[0] * 0.62, bed[1] * 0.95, bed[2] * 0.70], 1.0, wx, wy, mask, tint);
        [r, g, b, 150]
    }

    /// As pedras do caminho: pequenas na beira, para marcar o contorno, e grandes no meio, para
    /// guiar os passos. Pinta a pedra em `c` e devolve a luz do ponto.
    fn paving(
        &self,
        soil: &impl Fn(i32, i32) -> Soil,
        c: &mut [f32; 3],
        (x, y): (i32, i32),
        (wx, wy): (i32, i32),
    ) -> f32 {
        let place = self
            .scenery
            .region(wx as f32 / DENSITY, wy as f32 / DENSITY);
        // Quantas pedras em cada cem lugares, a luz da terra e as cores: topo, meio e pé.
        let (rim, steps, lift, tones) = match place {
            Region::Village => (55, 0, 1.0, SAND),
            Region::Edge
            | Region::Thicket
            | Region::Meadow
            | Region::Grove
            | Region::Heart
            | Region::Cemetery => (72, 46, 1.14, SAND),
            Region::Ruins | Region::Arena | Region::Foundry => (72, 60, 1.10, SLATE),
            Region::Garden => (88, 80, 1.0, PEARL),
            Region::Swamp => (76, 58, 1.0, LILAC),
            // O tapete do castelo não tem pedras.
            Region::Nest | Region::Forge | Region::Palace => return 1.0,
        };
        let earth = |x: i32, y: i32| soil(x, y) == Soil::Earth;
        let mut light = lift;
        let mut lay =
            |side: i32, seed: i32, (rx, ry): (f32, f32), fits: &dyn Fn(i32, i32) -> bool| {
                for oy in -1..=1 {
                    for ox in -1..=1 {
                        let cell = (wx.div_euclid(side) + ox, wy.div_euclid(side) + oy);
                        let n = scatter(cell.0 + seed * 613, cell.1 - seed * 389);
                        let loose = side / 2;
                        // O meio da pedra, contado a partir deste ponto.
                        let shift = |n: u32| (n % loose as u32) as i32 - loose / 2;
                        let dx = cell.0 * side + side / 2 + shift(n >> 7) - wx;
                        let dy = cell.1 * side + side / 2 + shift(n >> 13) - wy;
                        let size = 0.82 + (n >> 19 & 7) as f32 * 0.05;
                        let (u, v) = (-dx as f32 / (rx * size), -dy as f32 / (ry * size));
                        let low = (-dy as f32 - 2.0) / (ry * size);
                        let d2 = u * u + v * v;
                        let low2 = u * u + low * low;
                        if d2.min(low2) > 1.0 || !fits(x + dx, y + dy) {
                            continue;
                        }
                        if d2 > 1.0 {
                            // A espessura e a sombra embaixo da pedra.
                            *c = tones[2];
                        } else {
                            let rim_d2 = u * u + (v + 0.35) * (v + 0.35);
                            *c = tones[usize::from(v > -0.45 && rim_d2 > 0.62 * 0.62)];
                        }
                        light = 1.0;
                    }
                }
            };
        let around = |x: i32, y: i32, far: i32| {
            [(far, 0), (-far, 0), (0, far), (0, -far)].map(|(dx, dy)| earth(x + dx, y + dy))
        };
        lay(11, 1, (4.6, 3.6), &|sx, sy| {
            let chosen = (scatter(sx + wx - x, sy + wy - y) % 100) < rim;
            chosen && earth(sx, sy) && around(sx, sy, 8).contains(&false)
        });
        lay(24, 2, (9.0, 6.6), &|sx, sy| {
            let chosen = (scatter(sx + wx - x, sy + wy - y) % 100) < steps;
            chosen && earth(sx, sy) && !around(sx, sy, 14).contains(&false)
        });
        light
    }

    /// Aplica a sombra do que está de pé em volta e a cor da região.
    fn finish(&self, c: [f32; 3], light: f32, wx: i32, wy: i32, mask: u16, tint: [f32; 3]) -> [u8; 4] {
        let (dx, dy) = (wx.rem_euclid(PX), wy.rem_euclid(PX));
        let mut light = light;
        if mask & (1 << 9) != 0 {
            light *= [0.50, 0.62, 0.76, 0.90][(dy / 5).min(3) as usize];
        }
        // O sol vem da esquerda, então a sombra cai para a direita.
        if mask & (1 << 10) != 0 && dx < 12 {
            light *= if dx < 7 { 0.62 } else { 0.78 };
        }
        let mut shade: f32 = 1.0;
        let mut trees = mask & 0x1ff;
        while trees != 0 {
            let bit = trees.trailing_zeros() as i32;
            trees &= trees - 1;
            let (ox, oy) = (bit % 3 - 1, bit / 3 - 1);
            let u = (dx - PX / 2 - ox * PX - 5) as f32 * (1.0 / 28.0);
            let v = (dy - 25 - oy * PX) as f32 * (1.0 / 15.0);
            let far2 = u * u + v * v;
            if far2 < 0.49 {
                shade = 0.62;
                break;
            } else if far2 < 1.0 {
                shade = 0.78;
            }
        }
        // As sombras puxam para o azul, como em desenho animado.
        let cold = 1.0 - light.min(1.0) * shade;
        let channel = |i: usize| {
            let v = c[i] * light * shade * tint[i];
            (v + [2.0, 6.0, 34.0][i] * cold).clamp(0.0, 255.0) as u8
        };
        [channel(0), channel(1), channel(2), 255]
    }

    /// Pétalas, folhas e pedrinhas soltas. Cada uma cabe inteira no próprio bloco.
    fn litter(
        &self,
        out: &mut [u8],
        soil: &impl Fn(i32, i32) -> Soil,
        (tx, ty): (i32, i32),
        (wx, wy): (i32, i32),
    ) {
        let mut mark = |x: i32, y: i32, c: [u8; 3]| {
            if !matches!(soil(x, y), Soil::Water | Soil::Shallow) {
                let at = ((y * SIDE + x) * 4) as usize;
                out[at..at + 3].copy_from_slice(&c);
            }
        };
        let fallen = self.scenery.fallen(wx, wy);
        let many = if fallen > 0 { 9 } else { 0 };
        for i in 0..many {
            let n = scatter(wx * 31 + i, wy * 17 - i);
            let (x, y) = (tx * PX + (n % 29) as i32, ty * PX + (n >> 8) as i32 % 30);
            let colors = match (fallen, n >> 16 & 3) {
                (1, 0) => [[255, 214, 226], [236, 150, 184]],
                (1, _) => [[250, 184, 208], [214, 120, 164]],
                (3, 0) => [[226, 74, 85], [150, 28, 62]],
                (3, _) => [[185, 35, 64], [122, 21, 52]],
                (_, 0) => [[255, 178, 84], [214, 92, 46]],
                (_, _) => [[232, 104, 56], [168, 52, 52]],
            };
            mark(x, y, colors[0]);
            mark(x + 1, y, colors[0]);
            mark(x + 1, y + 1, colors[1]);
            if n >> 20 & 1 == 0 {
                mark(x + 2, y, colors[1]);
            }
        }
        let n = scatter(wx * 7 + 3, wy * 13 + 5);
        if self.map.tile(wx, wy) == Tile::Path && n % 100 < 24 {
            let (x, y) = (
                tx * PX + 4 + (n >> 8) as i32 % 20,
                ty * PX + 4 + (n >> 14) as i32 % 20,
            );
            for (dx, dy, c) in [
                (1, 0, [214, 206, 222]),
                (2, 0, [214, 206, 222]),
                (0, 1, [176, 166, 190]),
                (1, 1, [196, 188, 208]),
                (2, 1, [160, 148, 176]),
                (3, 1, [128, 112, 146]),
                (0, 2, [96, 70, 92]),
                (1, 2, [96, 70, 92]),
                (2, 2, [96, 70, 92]),
                (3, 2, [96, 70, 92]),
            ] {
                mark(x + dx, y + dy, c);
            }
        }
    }
}

/// Espuma e água rasa. O resto fica transparente, sobre a água animada.
fn shore(water: &impl Fn(i32, i32) -> bool, wx: i32, wy: i32, tones: Shore) -> [u8; 4] {
    let [foam, edge, shallow, dark] = tones;
    let tone = |[r, g, b]: [u8; 3], a: u8| [r, g, b, a];
    let wavy = (smooth(wx as f32 / 6.0, wy as f32 / 6.0, 50) * 4.0) as i32;
    if let Some(d) = (1..=20).find(|d| !water(0, -d)) {
        // Sob o barranco do norte: uma linha de espuma e a sombra da margem.
        return match d - wavy {
            i32::MIN..=1 => tone(foam, 235),
            2 | 3 if tones == CLEAR => [140, 214, 236, 150],
            2 | 3 => tone(edge, 150),
            4..=9 => tone(dark, 110),
            _ => tone(dark, 55),
        };
    }
    let near = |d: i32| !water(d, 0) || !water(-d, 0) || !water(0, d);
    if near(1 + wavy / 2) {
        tone(foam, 220)
    } else if near(5 + wavy) {
        tone(edge, 120)
    } else if near(13 + wavy) {
        tone(shallow, 60)
    } else {
        [0, 0, 0, 0]
    }
}

/// O brasão da arena: uma flor de cinco pétalas dentro de dois anéis.
fn crest(c: &mut [f32; 3], x: f32, y: f32) {
    let far = x.hypot(y);
    if far > 200.0 {
        return;
    }
    let turn = y.atan2(x) + std::f32::consts::FRAC_PI_2;
    let petal = 46.0 + 76.0 * (turn * 2.5).cos().abs().powf(0.7);
    let ring = (184.0..=192.0).contains(&far) || (170.0..=173.0).contains(&far);
    let outline = (petal - 7.0..=petal).contains(&far);
    let heart = (18.0..=23.0).contains(&far);
    if ring || outline || heart {
        // Tinta gasta: some em alguns pontos.
        if smooth(x / 5.0, y / 5.0, 60) > 0.24 {
            let red = [186.0, 44.0, 66.0];
            for (c, r) in c.iter_mut().zip(red) {
                *c = *c * 0.38 + r * 0.62;
            }
        }
    } else if far < petal {
        for (c, r) in c.iter_mut().zip([1.0, 0.84, 0.88]) {
            *c *= r;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: f32 = CHUNK as f32 * TILE;

    #[test]
    fn only_what_is_near_the_camera_is_painted() {
        let map = Map::room(160, 96);
        let view = |x: f32, y: f32| Rect::new(x, y, 320.0, 180.0);
        // No meio, a tela cobre dois pedaços de largura e um de altura.
        assert_eq!(near(&map, view(SIZE * 4.0, SIZE * 2.0), 0), [(4, 2), (5, 2)]);
        // A folga cresce um pedaço para cada lado.
        assert_eq!(near(&map, view(SIZE * 4.0, SIZE * 2.0), 1).len(), 4 * 3);
        // Nada é pedido fora do mapa, nem com a câmera tremendo na beira.
        let corners = [view(-3.0, -3.0), view(160.0 * TILE - 317.0, 96.0 * TILE - 177.0)];
        for spot in corners.iter().flat_map(|corner| near(&map, *corner, KEPT)) {
            assert!((0..10).contains(&spot.0) && (0..6).contains(&spot.1), "{spot:?}");
        }
        assert!(near(&map, corners[0], 0).contains(&(0, 0)));
        assert!(near(&map, corners[1], 0).contains(&(9, 5)));
    }

    #[test]
    fn a_bigger_map_does_not_keep_more_ground() {
        let most = |w, h| {
            let map = Map::room(w, h);
            let steps = (0..w as i32).step_by(3).flat_map(|x| {
                (0..h as i32).step_by(3).map(move |y| (x as f32 * TILE, y as f32 * TILE))
            });
            let kept = steps.map(|(x, y)| near(&map, Rect::new(x, y, 320.0, 180.0), KEPT).len());
            kept.max().unwrap()
        };
        assert_eq!(most(160, 160), most(320, 320));
    }
}
