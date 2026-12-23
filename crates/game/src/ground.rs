//! O chão do mundo, pintado uma vez na abertura: texturas contínuas com bordas orgânicas.

use laminas_core::map::{Map, Marker, TILE, Tile};
use macroquad::prelude::*;

use crate::scenery::{Scenery, scatter, smooth};
use crate::sprites::{DENSITY, Sheet};

/// Blocos por lado de cada pedaço pintado.
const CHUNK: i32 = 16;
/// Pixels de desenho por bloco.
const PX: i32 = (TILE * DENSITY) as i32;
const SIDE: i32 = CHUNK * PX;
/// Margem em volta do pedaço, para as bordas enxergarem os vizinhos.
const EDGE: i32 = 32;
const WIDE: i32 = SIDE + 2 * EDGE;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Soil {
    Grass,
    Earth,
    Slabs,
    Planks,
    Water,
}

pub struct Ground {
    chunks: Vec<Texture2D>,
    across: i32,
}

impl Ground {
    pub fn new(map: &Map, scenery: &Scenery, images: &[Image]) -> Self {
        let across = map.w.div_ceil(CHUNK as usize) as i32;
        let total = across * map.h.div_ceil(CHUNK as usize) as i32;
        let painter = Painter {
            map,
            scenery,
            texture: &images[Sheet::Ground as usize],
            arena: map
                .first(Marker::Arena)
                .map(|p| (p.x * DENSITY, p.y * DENSITY)),
        };
        let workers = std::thread::available_parallelism().map_or(4, usize::from) as i32;
        let mut parts: Vec<(i32, Vec<u8>)> = std::thread::scope(|scope| {
            let painter = &painter;
            let jobs: Vec<_> = (0..workers)
                .map(|w| {
                    scope.spawn(move || {
                        (w..total)
                            .step_by(workers as usize)
                            .map(|n| (n, painter.chunk(n % across, n / across)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|job| job.join().expect("a pintura do chão não falha"))
                .collect()
        });
        parts.sort_by_key(|(n, _)| *n);
        let chunks = parts
            .into_iter()
            .map(|(_, bytes)| {
                let texture = Texture2D::from_rgba8(SIDE as u16, SIDE as u16, &bytes);
                texture.set_filter(FilterMode::Nearest);
                texture
            })
            .collect();
        Ground { chunks, across }
    }

    pub fn draw(&self, view: Rect) {
        let size = CHUNK as f32 * TILE;
        let params = || DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            ..Default::default()
        };
        let first = (view.x / size).floor() as i32..=(view.right() / size).floor() as i32;
        for y in (view.y / size).floor() as i32..=(view.bottom() / size).floor() as i32 {
            for x in first
                .clone()
                .filter(|x| (0..self.across).contains(x) && y >= 0)
            {
                if let Some(chunk) = self.chunks.get((y * self.across + x) as usize) {
                    let at = (x as f32 * size, y as f32 * size);
                    draw_texture_ex(chunk, at.0, at.1, WHITE, params());
                }
            }
        }
    }
}

struct Painter<'a> {
    map: &'a Map,
    scenery: &'a Scenery,
    texture: &'a Image,
    /// Centro da arena, em pixels de desenho.
    arena: Option<(f32, f32)>,
}

impl Painter<'_> {
    /// O material de um pixel. As bordas entre grama, terra, pedra e água ondulam.
    fn soil(&self, x: i32, y: i32) -> Soil {
        let tile = |x: i32, y: i32| self.map.tile(x.div_euclid(PX), y.div_euclid(PX));
        let of = |tile| match tile {
            Tile::Grass | Tile::Tree | Tile::Grave | Tile::Fence => Soil::Grass,
            Tile::Path | Tile::House | Tile::Roof | Tile::Door => Soil::Earth,
            Tile::Floor | Tile::Wall | Tile::Gate => Soil::Slabs,
            Tile::Bridge => Soil::Planks,
            Tile::Water => Soil::Water,
        };
        let here = tile(x, y);
        if matches!(here, Tile::Bridge | Tile::Wall | Tile::Gate) {
            return of(here);
        }
        let (fx, fy) = (x as f32, y as f32);
        let wave = |seed| {
            (smooth(fx / 23.0, fy / 23.0, seed) - 0.5) * 26.0
                + (smooth(fx / 7.0, fy / 7.0, seed + 1) - 0.5) * 7.0
        };
        match of(tile(x + wave(1) as i32, y + wave(3) as i32)) {
            // A ponte e o muro têm lados retos.
            Soil::Planks => of(here),
            other => other,
        }
    }

    fn sample(&self, soil: Soil, x: i32, y: i32) -> [f32; 3] {
        let column = match soil {
            Soil::Grass => 0,
            Soil::Earth => 1,
            Soil::Slabs => 2,
            Soil::Planks | Soil::Water => 3,
        };
        let side = 128;
        let (tx, ty) = (x.rem_euclid(side) + column * side, y.rem_euclid(side));
        let (w, h) = (
            i32::from(self.texture.width),
            i32::from(self.texture.height),
        );
        // Uma folha substituta, menor, se repete.
        let at = ((ty % h * w + tx % w) * 4) as usize;
        std::array::from_fn(|i| f32::from(self.texture.bytes[at + i]))
    }

    fn chunk(&self, cx: i32, cy: i32) -> Vec<u8> {
        let (left, top) = (cx * SIDE, cy * SIDE);
        let mut soils = Vec::with_capacity((WIDE * WIDE) as usize);
        for y in 0..WIDE {
            for x in 0..WIDE {
                soils.push(self.soil(left + x - EDGE, top + y - EDGE));
            }
        }
        let soil = |x: i32, y: i32| soils[((y + EDGE) * WIDE + x + EDGE) as usize];
        let mut out = vec![0_u8; (SIDE * SIDE * 4) as usize];
        for y in 0..SIDE {
            for x in 0..SIDE {
                let color = self.pixel(&soil, x, y, left + x, top + y);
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
    fn pixel(&self, soil: &impl Fn(i32, i32) -> Soil, x: i32, y: i32, wx: i32, wy: i32) -> [u8; 4] {
        let here = soil(x, y);
        let water = |dx: i32, dy: i32| soil(x + dx, y + dy) == Soil::Water;
        if here == Soil::Water {
            return shore(&water, wx, wy);
        }
        let land = here != Soil::Planks;
        // Barranco: a terra aparece onde o chão termina na água.
        if land && let Some(deep) = (1..=9).find(|d| water(0, *d)) {
            let c = match deep {
                1 => [74.0, 52.0, 74.0],
                9 => [58.0, 84.0, 66.0],
                _ => {
                    let rough = scatter(wx / 3, wy / 2) % 5;
                    [[142.0, 96.0, 82.0], [120.0, 80.0, 78.0]][usize::from(rough < 2 || deep < 4)]
                }
            };
            return self.finish(c, 1.0, wx, wy);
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
            _ if soil(x + 2, y) == Soil::Grass || soil(x - 2, y) == Soil::Grass => light = 0.84,
            _ => {}
        }
        // Manchas largas quebram a repetição da textura.
        let patch = smooth(wx as f32 / 90.0, wy as f32 / 90.0, 40);
        light *= match shown {
            Soil::Grass => 0.92 + (patch * 4.0).floor() * 0.045,
            _ => 0.95 + (patch * 3.0).floor() * 0.03,
        };
        if shown == Soil::Slabs
            && let Some(center) = self.arena
        {
            crest(&mut c, wx as f32 - center.0, wy as f32 - center.1);
        }
        self.finish(c, light, wx, wy)
    }

    /// Aplica a sombra do que está de pé em volta e a cor da região.
    fn finish(&self, c: [f32; 3], light: f32, wx: i32, wy: i32) -> [u8; 4] {
        let (tx, ty) = (wx.div_euclid(PX), wy.div_euclid(PX));
        let (dx, dy) = (wx.rem_euclid(PX), wy.rem_euclid(PX));
        let block = |x: i32, y: i32| {
            matches!(
                self.map.tile(x, y),
                Tile::Wall | Tile::House | Tile::Door | Tile::Roof
            )
        };
        let mut light = light;
        if !block(tx, ty) {
            if block(tx, ty - 1) {
                light *= [0.50, 0.62, 0.76, 0.90][(dy / 5).min(3) as usize];
            }
            // O sol vem da esquerda, então a sombra cai para a direita.
            if block(tx - 1, ty) && dx < 12 {
                light *= if dx < 7 { 0.62 } else { 0.78 };
            }
        }
        let mut shade: f32 = 1.0;
        for oy in -1..=1 {
            for ox in -1..=1 {
                if self.map.tile(tx + ox, ty + oy) == Tile::Tree {
                    let far = ((dx - PX / 2 - ox * PX - 5) as f32 / 28.0)
                        .hypot((dy - 25 - oy * PX) as f32 / 15.0);
                    shade = shade.min(if far < 0.7 {
                        0.62
                    } else if far < 1.0 {
                        0.78
                    } else {
                        1.0
                    });
                }
            }
        }
        let tint = self.scenery.soil(wx as f32 / DENSITY, wy as f32 / DENSITY);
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
            if soil(x, y) != Soil::Water {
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
fn shore(water: &impl Fn(i32, i32) -> bool, wx: i32, wy: i32) -> [u8; 4] {
    let wavy = (smooth(wx as f32 / 6.0, wy as f32 / 6.0, 50) * 4.0) as i32;
    if let Some(d) = (1..=20).find(|d| !water(0, -d)) {
        // Sob o barranco do norte: uma linha de espuma e a sombra da margem.
        return match d - wavy {
            i32::MIN..=1 => [226, 250, 255, 235],
            2 | 3 => [140, 214, 236, 150],
            4..=9 => [18, 26, 92, 110],
            _ => [18, 26, 92, 55],
        };
    }
    let near = |d: i32| !water(d, 0) || !water(-d, 0) || !water(0, d);
    if near(1 + wavy / 2) {
        [226, 250, 255, 220]
    } else if near(5 + wavy) {
        [150, 230, 240, 120]
    } else if near(13 + wavy) {
        [120, 220, 232, 60]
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
