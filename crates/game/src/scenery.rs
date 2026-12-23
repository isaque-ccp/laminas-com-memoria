//! O que enfeita o mundo sem mudar as regras: árvores, casas, lanternas e o clima de cada região.
//! Tudo é decidido a partir do mapa, então editar `map.txt` redesenha o cenário.

use laminas_core::map::{Map, Marker, TILE, Tile};
use laminas_core::math::Vec2 as Pos;
use macroquad::prelude::{Color, Rect};

use crate::sprites::Sheet;

/// O clima de um lugar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Village,
    Forest,
    Cemetery,
    Ruins,
    Arena,
}

impl Region {
    /// A luz do ambiente, multiplicada pela imagem.
    fn ambient(self) -> [f32; 3] {
        match self {
            Region::Village => [1.0, 0.95, 0.90],
            Region::Forest => [0.90, 0.97, 0.94],
            Region::Cemetery => [0.58, 0.58, 0.88],
            Region::Ruins => [0.78, 0.77, 0.95],
            Region::Arena => [0.76, 0.58, 0.70],
        }
    }

    /// A cor que a região dá ao chão.
    fn soil(self) -> [f32; 3] {
        match self {
            Region::Village => [1.03, 1.02, 0.94],
            Region::Forest => [0.92, 1.0, 0.94],
            Region::Cemetery => [0.80, 0.86, 0.98],
            Region::Ruins => [0.90, 0.96, 1.0],
            Region::Arena => [1.0, 0.86, 0.88],
        }
    }
}

/// Um desenho parado no mundo.
#[derive(Clone, Copy)]
pub struct Thing {
    pub sheet: Sheet,
    pub frame: u32,
    pub corner: (f32, f32),
    /// Altura do pé, que decide quem passa na frente.
    pub base: f32,
    pub flip: bool,
    /// O que ele tapa. Fica transparente quando alguém passa atrás.
    pub hides: Option<Rect>,
}

/// Uma luz do cenário.
#[derive(Clone, Copy)]
pub struct Lamp {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub color: Color,
}

pub const FIRE: Color = Color::new(1.0, 0.62, 0.30, 1.0);
pub const PALE: Color = Color::new(0.55, 0.80, 1.0, 1.0);

pub struct Scenery {
    w: i32,
    h: i32,
    region: Vec<Region>,
    ambient: Vec<[f32; 3]>,
    /// Cor do chão, com a sombra das matas fechadas.
    soil: Vec<[f32; 3]>,
    /// Pétalas (1) ou folhas (2) caídas em cada bloco.
    fallen: Vec<u8>,
    /// Desenhos de pé e rentes ao chão, separados pela linha de blocos do pé.
    standing: Vec<Vec<Thing>>,
    flat: Vec<Vec<Thing>>,
    pub lamps: Vec<Lamp>,
}

const SAKURA: u32 = 0;
const MAPLE: u32 = 1;
const GREEN: u32 = 2;
const CEDAR: u32 = 3;
const PINE: u32 = 4;
const BAMBOO: u32 = 5;
const DRY: u32 = 6;

const DOOR: u32 = 5;
const LANTERN_GRAVE: u32 = 14;
const FENCE: u32 = 15;
const FENCE_SIDE: u32 = 16;
const LANTERN_POST: u32 = 17;
pub const BRAZIER: u32 = 18;
const RAIL: u32 = 19;

impl Scenery {
    pub fn new(map: &Map) -> Self {
        let (w, h) = (map.w as i32, map.h as i32);
        let cells = || (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)));
        let region: Vec<Region> = regions(map);
        let at = |x: i32, y: i32| region[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
        let is = |x: i32, y: i32, tile: Tile| map.tile(x, y) == tile;

        let mut scenery = Scenery {
            w,
            h,
            ambient: Vec::new(),
            soil: Vec::new(),
            fallen: vec![0; (w * h) as usize],
            standing: (0..=h).map(|_| Vec::new()).collect(),
            flat: (0..=h).map(|_| Vec::new()).collect(),
            lamps: Vec::new(),
            region: Vec::new(),
        };
        for (x, y) in cells() {
            let pick = scatter(x, y);
            let (left, top) = (x as f32 * TILE, y as f32 * TILE);
            let middle = left + TILE / 2.0;
            let place = at(x, y);
            match map.tile(x, y) {
                Tile::Tree => {
                    let kind = species(place, x, y);
                    scenery.tree(x, y, kind, pick);
                }
                Tile::Wall => {
                    let sides = [(0, -1), (0, 1), (-1, 0), (1, 0)];
                    let alone = sides.iter().all(|(dx, dy)| !is(x + dx, y + dy, Tile::Wall));
                    if alone && place == Region::Ruins && pick.is_multiple_of(3) {
                        scenery.prop(LANTERN_GRAVE, middle, top + 13.0);
                        scenery.lamp(middle, top - 4.0, 34.0, FIRE);
                        continue;
                    }
                    let banner = place == Region::Arena && x % 5 == 2 && is(x, y + 1, Tile::Floor);
                    let frame = match () {
                        () if is(x, y + 1, Tile::Wall) => 4 + pick % 2,
                        () if banner => 3,
                        () => pick % 3,
                    };
                    scenery.stand(Thing {
                        sheet: Sheet::Walls,
                        frame,
                        corner: (left, top - TILE),
                        base: top + TILE,
                        flip: false,
                        hides: None,
                    });
                    if alone && place == Region::Arena {
                        // Fica em cima do pilar, então passa na frente dele.
                        scenery.stand(Thing {
                            sheet: Sheet::Props,
                            frame: BRAZIER,
                            corner: (middle - 16.0, top - 28.0),
                            base: top + TILE + 0.1,
                            flip: false,
                            hides: None,
                        });
                        scenery.lamp(middle, top - 16.0, 82.0, FIRE);
                    }
                }
                Tile::House | Tile::Door => scenery.house_piece(map, x, y),
                Tile::Grave => {
                    if pick.is_multiple_of(5) {
                        scenery.prop(LANTERN_GRAVE, middle, top + 13.0);
                        scenery.lamp(middle, top - 4.0, 46.0, FIRE);
                    } else {
                        scenery.prop(11 + pick % 3, middle, top + 13.0);
                    }
                }
                Tile::Fence => {
                    let across = is(x - 1, y, Tile::Fence) || is(x + 1, y, Tile::Fence);
                    let along = if across { x } else { y };
                    let frame = if across { FENCE } else { FENCE_SIDE };
                    scenery.prop(frame, middle, top + 13.0);
                    // Lanternas de papel de tempos em tempos, só na cerca da vila.
                    if place == Region::Village && along % 7 == 3 {
                        scenery.prop(LANTERN_POST, middle, top + 13.5);
                        scenery.lamp(middle + 3.0, top - 5.0, 40.0, FIRE);
                    }
                }
                Tile::Bridge => {
                    for (side, edge) in [(-1, left + 1.5), (1, left + TILE - 1.5)] {
                        if !is(x + side, y, Tile::Bridge) {
                            scenery.prop(RAIL, edge, top + TILE - 1.0);
                        }
                    }
                    let first = !is(x - 1, y, Tile::Bridge);
                    let ends = !is(x, y - 1, Tile::Bridge) || !is(x, y + 1, Tile::Bridge);
                    if first && ends {
                        let base = top
                            + if is(x, y - 1, Tile::Bridge) {
                                15.0
                            } else {
                                8.0
                            };
                        scenery.torii(map, x, y, Tile::Bridge, 0, base);
                    }
                }
                Tile::Gate if !is(x - 1, y, Tile::Gate) => {
                    scenery.torii(map, x, y, Tile::Gate, 1, top + TILE + 1.0);
                }
                Tile::Water => scenery.lotus(map, x, y, pick),
                Tile::Grass => scenery.undergrowth(map, x, y, place, pick),
                Tile::Path | Tile::Floor | Tile::Roof | Tile::Gate => {}
            }
        }
        for &(marker, p) in map.markers() {
            match marker {
                Marker::Chest(_) => scenery.lamp(p.x, p.y, 26.0, FIRE),
                Marker::Stone => scenery.lamp(p.x, p.y - 8.0, 60.0, PALE),
                _ => {}
            }
        }

        let gloom = |x: i32, y: i32| {
            let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)));
            let trees = near
                .filter(|(dx, dy)| is(x + dx, y + dy, Tile::Tree))
                .count();
            1.0 - trees as f32 * 0.035
        };
        let soil = cells().map(|(x, y)| at(x, y).soil().map(|c| c * gloom(x, y)));
        scenery.soil = blur(&soil.collect::<Vec<_>>(), w, h, 2);
        let ambient = cells().map(|(x, y)| at(x, y).ambient().map(|c| c * gloom(x, y)));
        scenery.ambient = blur(&ambient.collect::<Vec<_>>(), w, h, 4);
        scenery.region = region;
        scenery
    }

    fn index(&self, x: i32, y: i32) -> usize {
        (y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize
    }

    pub fn region(&self, x: f32, y: f32) -> Region {
        self.region[self.index((x / TILE) as i32, (y / TILE) as i32)]
    }

    /// A luz ambiente em um ponto do mundo, sem saltos entre regiões.
    pub fn ambient(&self, x: f32, y: f32) -> [f32; 3] {
        self.between(&self.ambient, x, y)
    }

    pub fn soil(&self, x: f32, y: f32) -> [f32; 3] {
        self.between(&self.soil, x, y)
    }

    pub fn fallen(&self, x: i32, y: i32) -> u8 {
        self.fallen[self.index(x, y)]
    }

    fn between(&self, grid: &[[f32; 3]], x: f32, y: f32) -> [f32; 3] {
        let (fx, fy) = (x / TILE - 0.5, y / TILE - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let get = |dx: i32, dy: i32| grid[self.index(x0 as i32 + dx, y0 as i32 + dy)];
        let corners = [get(0, 0), get(1, 0), get(0, 1), get(1, 1)];
        std::array::from_fn(|i| {
            let top = corners[0][i] + (corners[1][i] - corners[0][i]) * tx;
            let low = corners[2][i] + (corners[3][i] - corners[2][i]) * tx;
            top + (low - top) * ty
        })
    }

    /// Os desenhos de pé que podem aparecer nesta vista.
    pub fn standing(&self, view: Rect) -> impl Iterator<Item = &Thing> {
        near(&self.standing, view, 6)
    }

    pub fn flat(&self, view: Rect) -> impl Iterator<Item = &Thing> {
        near(&self.flat, view, 1)
    }

    fn stand(&mut self, thing: Thing) {
        let row = ((thing.base / TILE) as usize).min(self.standing.len() - 1);
        self.standing[row].push(thing);
    }

    /// Um objeto com o pé no meio de (`x`, `y`).
    fn prop(&mut self, frame: u32, x: f32, y: f32) {
        self.stand(Thing {
            sheet: Sheet::Props,
            frame,
            corner: (x - 16.0, y - 28.0),
            base: y,
            flip: false,
            hides: None,
        });
    }

    fn lay(&mut self, frame: u32, x: f32, y: f32, flip: bool) {
        let row = ((y / TILE) as usize).min(self.flat.len() - 1);
        self.flat[row].push(Thing {
            sheet: Sheet::Decor,
            frame,
            corner: (x, y),
            base: y,
            flip,
            hides: None,
        });
    }

    fn lamp(&mut self, x: f32, y: f32, radius: f32, color: Color) {
        self.lamps.push(Lamp {
            x,
            y,
            radius,
            color,
        });
    }

    fn tree(&mut self, x: i32, y: i32, kind: u32, pick: u32) {
        let foot = |v: i32| v as f32 * TILE + TILE / 2.0;
        // Um pequeno desvio quebra as fileiras.
        let (cx, base) = (
            foot(x) + (pick >> 4) as f32 % 5.0 - 2.0,
            foot(y) + 4.0 + (pick >> 8) as f32 % 4.0,
        );
        let tall = if kind == BAMBOO || kind == CEDAR {
            56.0
        } else {
            48.0
        };
        self.stand(Thing {
            sheet: Sheet::Trees,
            frame: kind * 2 + (pick >> 2) % 2,
            corner: (cx - 24.0, base - 60.0),
            base,
            flip: (pick >> 3).is_multiple_of(2),
            hides: Some(Rect::new(cx - 17.0, base - tall, 34.0, tall - 6.0)),
        });
        let drop = match kind {
            SAKURA => 1,
            MAPLE => 2,
            _ => return,
        };
        for dy in -1..=2 {
            for dx in -2..=2 {
                let at = self.index(x + dx, y + dy);
                self.fallen[at] = drop;
            }
        }
    }

    /// Um bloco da parede da casa e, na ponta esquerda, o telhado inteiro.
    fn house_piece(&mut self, map: &Map, x: i32, y: i32) {
        let part = |x: i32| matches!(map.tile(x, y), Tile::House | Tile::Door);
        let (left, base) = (x as f32 * TILE, (y + 1) as f32 * TILE);
        let door = map.tile(x, y) == Tile::Door;
        let frame = match () {
            () if door => DOOR,
            () if !part(x - 1) || !part(x + 1) => 4,
            () => [3, 6, 4][(scatter(x, y) % 3) as usize],
        };
        // O telhado fica um pouco acima, para a parede aparecer.
        let piece = |frame, corner: f32, nudge: f32| Thing {
            sheet: Sheet::House,
            frame,
            corner: (corner, base - if nudge > 0.0 { 71.0 } else { 64.0 }),
            base: base + nudge,
            flip: false,
            hides: None,
        };
        self.stand(piece(frame, left, 0.0));
        if door {
            self.lamp(left + 14.0, base - 9.0, 46.0, FIRE);
        } else if frame == 4 {
            self.lamp(left + 8.0, base - 7.0, 24.0, FIRE);
        }
        if part(x - 1) {
            return;
        }
        let end = (x..).find(|x| !part(*x)).unwrap_or(x + 1) - 1;
        self.stand(piece(0, left - 8.0, 0.01));
        for middle in x + 1..end {
            self.stand(piece(1, middle as f32 * TILE, 0.01));
        }
        self.stand(piece(2, end as f32 * TILE, 0.01));
    }

    fn torii(&mut self, map: &Map, x: i32, y: i32, tile: Tile, row: u32, base: f32) {
        let wide = (x..).take_while(|x| map.tile(*x, y) == tile).count();
        let middle = (x as f32 + wide as f32 / 2.0) * TILE;
        self.stand(Thing {
            sheet: Sheet::Torii,
            frame: row,
            corner: (middle - 60.0, base - 84.0),
            base,
            flip: false,
            hides: Some(Rect::new(middle - 50.0, base - 86.0, 100.0, 52.0)),
        });
    }

    fn lotus(&mut self, map: &Map, x: i32, y: i32, pick: u32) {
        let open = (-1..=1).all(|dx| map.tile(x + dx, y) == Tile::Water)
            && map.tile(x, y - 1) == Tile::Water;
        let shore = (-2..=2).any(|d| {
            !matches!(map.tile(x + d, y), Tile::Water | Tile::Bridge)
                || !matches!(map.tile(x, y + d), Tile::Water | Tile::Bridge)
        });
        if open && shore && pick % 7 < 2 {
            let shift = (pick >> 6) as f32 % 6.0;
            self.lay(
                11,
                x as f32 * TILE + shift,
                y as f32 * TILE,
                pick.is_multiple_of(2),
            );
        }
    }

    /// Capim, flores e pedrinhas que combinam com o lugar.
    fn undergrowth(&mut self, map: &Map, x: i32, y: i32, place: Region, pick: u32) {
        let taken = map.markers().iter().any(|(m, p)| {
            !matches!(m, Marker::Spawn(_)) && (p.x / TILE) as i32 == x && (p.y / TILE) as i32 == y
        });
        if taken {
            return;
        }
        let shade = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
            .filter(|(dx, dy)| map.tile(x + dx, y + dy) == Tile::Tree)
            .count();
        // As flores crescem em canteiros naturais, não uma por uma.
        let bed = smooth(x as f32 / 5.0, y as f32 / 5.0, 31);
        let roll = pick % 100;
        let options: &[u32] = match place {
            Region::Village if bed > 0.62 => &[3, 4, 4, 5, 9, 0],
            Region::Village => &[0, 0, 3, 0],
            Region::Forest if shade > 1 => &[14, 14, 7, 8, 0, 14],
            Region::Forest if bed > 0.66 => &[3, 5, 4, 0, 0, 9],
            Region::Forest => &[0, 0, 0, 8, 14, 0, 15],
            Region::Cemetery if bed > 0.45 => &[6, 6, 6, 10],
            Region::Cemetery => &[10, 10, 6, 12],
            Region::Ruins => &[10, 0, 13, 13, 8, 0],
            Region::Arena => &[10, 13, 10],
        };
        let chance = if bed > 0.62 || shade > 1 { 52 } else { 26 };
        if roll >= chance {
            return;
        }
        let frame = options[(pick >> 9) as usize % options.len()];
        let (dx, dy) = ((pick >> 14) % 7, (pick >> 18) % 7);
        let corner = (
            x as f32 * TILE + dx as f32 - 3.0,
            y as f32 * TILE + dy as f32 - 5.0,
        );
        self.lay(
            frame,
            corner.0,
            corner.1.max(0.0),
            (pick >> 22).is_multiple_of(2),
        );
    }
}

fn near(rows: &[Vec<Thing>], view: Rect, extra: usize) -> impl Iterator<Item = &Thing> {
    let last = rows.len() - 1;
    let from = ((view.y / TILE).max(0.0) as usize).min(last);
    let to = ((view.bottom() / TILE).max(0.0) as usize + extra).min(last);
    rows[from..=to]
        .iter()
        .flatten()
        .filter(move |t| t.corner.0 < view.right() && t.corner.0 + t.sheet.size().x > view.x)
}

/// Que árvore nasce em cada lugar. As matas mudam aos poucos, em grupos da mesma espécie.
fn species(place: Region, x: i32, y: i32) -> u32 {
    let grove = smooth(x as f32 / 9.0, y as f32 / 9.0, 11);
    let own = scatter(x, y) >> 5;
    match place {
        Region::Village if own % 5 < 4 => SAKURA,
        Region::Village => GREEN,
        Region::Cemetery => [DRY, DRY, CEDAR][(own % 3) as usize],
        Region::Arena => [PINE, DRY][(own % 2) as usize],
        Region::Ruins if grove > 0.55 => MAPLE,
        Region::Ruins => [PINE, PINE, CEDAR][(own % 3) as usize],
        Region::Forest => {
            let mix = grove + (own % 100) as f32 / 700.0;
            match mix {
                m if m < 0.30 => BAMBOO,
                m if m < 0.46 => CEDAR,
                m if m < 0.60 => GREEN,
                m if m < 0.74 => MAPLE,
                m if m < 0.86 => GREEN,
                _ => SAKURA,
            }
        }
    }
}

/// Descobre a região de cada bloco pelo que existe em volta.
fn regions(map: &Map) -> Vec<Region> {
    let (w, h) = (map.w as i32, map.h as i32);
    let close = |x: i32, y: i32, spots: &[(i32, i32)], far: i32| {
        spots
            .iter()
            .any(|(sx, sy)| (x - sx).abs().max((y - sy).abs()) <= far)
    };
    let tiles = |wanted: fn(Tile) -> bool| {
        let all = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        all.filter(|&(x, y)| wanted(map.tile(x, y)))
            .collect::<Vec<_>>()
    };
    let homes = {
        let mut homes = tiles(|t| matches!(t, Tile::House | Tile::Door));
        for (marker, p) in map.markers() {
            if matches!(marker, Marker::Smith | Marker::Start | Marker::Villager(_)) {
                homes.push(((p.x / TILE) as i32, (p.y / TILE) as i32));
            }
        }
        homes
    };
    let graves = tiles(|t| t == Tile::Grave);
    // Quantos blocos de pedra há em volta, contados uma vez por soma acumulada.
    let stone = |x: i32, y: i32| u32::from(matches!(map.tile(x, y), Tile::Floor | Tile::Wall));
    let mut sums = vec![0_u32; ((w + 1) * (h + 1)) as usize];
    let at = |x: i32, y: i32| (y.clamp(0, h) * (w + 1) + x.clamp(0, w)) as usize;
    for y in 0..h {
        for x in 0..w {
            sums[at(x + 1, y + 1)] =
                stone(x, y) + sums[at(x, y + 1)] + sums[at(x + 1, y)] - sums[at(x, y)];
        }
    }
    let arena = |x: i32, y: i32| {
        (-2..=2).any(|dy| {
            (-2..=2).any(|dx| {
                let point = |v: i32| (v as f32 + 0.5) * TILE;
                map.in_arena(Pos {
                    x: point(x + dx),
                    y: point(y + dy),
                })
            })
        })
    };
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let stones = sums[at(x + 5, y + 5)] + sums[at(x - 4, y - 4)]
                - sums[at(x + 5, y - 4)]
                - sums[at(x - 4, y + 5)];
            match () {
                () if arena(x, y) => Region::Arena,
                () if close(x, y, &homes, 11) => Region::Village,
                () if close(x, y, &graves, 6) => Region::Cemetery,
                () if stones >= 9 => Region::Ruins,
                () => Region::Forest,
            }
        })
        .collect()
}

/// Média das cores em volta, para as regiões se misturarem.
fn blur(grid: &[[f32; 3]], w: i32, h: i32, far: i32) -> Vec<[f32; 3]> {
    let pass = |grid: &[[f32; 3]], dx: i32, dy: i32| -> Vec<[f32; 3]> {
        (0..w * h)
            .map(|i| {
                let mut sum = [0.0; 3];
                for k in -far..=far {
                    let x = (i % w + dx * k).clamp(0, w - 1);
                    let y = (i / w + dy * k).clamp(0, h - 1);
                    for (total, c) in sum.iter_mut().zip(grid[(y * w + x) as usize]) {
                        *total += c;
                    }
                }
                sum.map(|c| c / (2 * far + 1) as f32)
            })
            .collect()
    };
    pass(&pass(grid, 1, 0), 0, 1)
}

/// Número fixo por bloco, para espalhar coisas sem formar desenho.
pub fn scatter(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^ (n >> 13)
}

/// Ondulação suave entre 0 e 1.
pub fn smooth(x: f32, y: f32, seed: i32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, ty) = (ease(x - x0), ease(y - y0));
    let get = |dx: i32, dy: i32| {
        let n = scatter(x0 as i32 + dx + seed * 977, y0 as i32 + dy - seed * 331);
        (n >> 8 & 0xffff) as f32 / 65535.0
    };
    let top = get(0, 0) + (get(1, 0) - get(0, 0)) * tx;
    let low = get(0, 1) + (get(1, 1) - get(0, 1)) * tx;
    top + (low - top) * ty
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> (Map, Scenery) {
        let map = crate::load_map(&crate::root()).unwrap();
        let scenery = Scenery::new(&map);
        (map, scenery)
    }

    #[test]
    fn each_place_has_its_own_mood() {
        let (map, scenery) = world();
        let mood = |marker| {
            let p = map.first(marker).unwrap();
            scenery.region(p.x, p.y)
        };
        assert_eq!(mood(Marker::Start), Region::Village);
        assert_eq!(mood(Marker::Smith), Region::Village);
        assert_eq!(mood(Marker::Arena), Region::Arena);
        assert_eq!(mood(Marker::Stone), Region::Ruins);
        let duelist = Marker::Spawn(laminas_core::data::EnemyKind::Duelist);
        assert_eq!(mood(duelist), Region::Cemetery);
        assert_eq!(scenery.region(110.0 * TILE, 75.0 * TILE), Region::Forest);
    }

    #[test]
    fn tall_scenery_only_stands_where_nobody_can_walk() {
        let (map, scenery) = world();
        for thing in scenery.standing.iter().flatten() {
            if matches!(thing.sheet, Sheet::Trees | Sheet::Props) && thing.frame != RAIL {
                let size = thing.sheet.size();
                let foot = Pos {
                    x: thing.corner.0 + size.x / 2.0,
                    y: thing.base - 1.0,
                };
                assert!(map.solid_at(foot), "{:?} {foot:?}", thing.sheet);
            }
        }
    }
}
