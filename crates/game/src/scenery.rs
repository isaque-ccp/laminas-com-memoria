//! O que enfeita o mundo sem mudar as regras: árvores, casas, lanternas e o clima de cada região.
//! Tudo é decidido a partir do mapa, então editar um arquivo de mapa redesenha o cenário.

use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE, Tile, tile_of};
#[cfg(test)]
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
    /// O Jardim Carmesim.
    Garden,
    /// O Pântano de Murasaki.
    Swamp,
    /// O Ninho de Escamas, por dentro.
    Nest,
    /// A Fortaleza da Forja, por dentro.
    Forge,
    /// O Palácio Carmesim, por dentro.
    Palace,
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
            Region::Garden => [0.84, 0.76, 0.90],
            Region::Swamp => [0.66, 0.72, 0.84],
            Region::Nest => [0.58, 0.54, 0.78],
            Region::Forge => [0.66, 0.50, 0.52],
            Region::Palace => [0.70, 0.56, 0.72],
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
            Region::Garden => [0.96, 0.92, 0.94],
            Region::Swamp | Region::Nest | Region::Forge | Region::Palace => [1.0, 1.0, 1.0],
        }
    }

    /// Se é o lado de dentro de um castelo.
    pub fn hall(self) -> bool {
        matches!(self, Region::Nest | Region::Forge | Region::Palace)
    }

    /// Os muros do lugar.
    fn walls(self) -> Sheet {
        match self {
            Region::Swamp | Region::Nest => Sheet::Scales,
            Region::Forge | Region::Arena => Sheet::Keep,
            Region::Palace | Region::Garden => Sheet::Court,
            _ => Sheet::Walls,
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
pub const ROSE: Color = Color::new(1.0, 0.46, 0.52, 1.0);
pub const TOXIC: Color = Color::new(0.50, 1.0, 0.42, 1.0);

pub struct Scenery {
    w: i32,
    h: i32,
    region: Vec<Region>,
    ambient: Vec<[f32; 3]>,
    /// Cor do chão, com a sombra das matas fechadas.
    soil: Vec<[f32; 3]>,
    /// Pétalas (1), folhas (2) ou folhas de sangue (3) caídas em cada bloco.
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
/// Daqui em diante as árvores ficam na folha do Jardim.
const CRIMSON: u32 = 7;
const NAKED: u32 = 8;
/// E daqui em diante, na do pântano.
const VIOLET: u32 = 9;
const TWISTED: u32 = 10;

const DOOR: u32 = 5;
const LANTERN_GRAVE: u32 = 14;
const FENCE: u32 = 15;
const FENCE_SIDE: u32 = 16;
const LANTERN_POST: u32 = 17;
pub const BRAZIER: u32 = 18;
const RAIL: u32 = 19;
/// Os toriis do Jardim são brancos e ficam na folha do portal.
const WHITE_TORII: u32 = 2;
/// O arco de costelas, da folha `bones.png`.
const RIBS: u32 = 3;
/// Quadros da folha `toxic.png`: a lanterna de cogumelos e a tigela dos pilares.
const SHROOMS: u32 = 0;
pub const BOWL: u32 = 1;
pub const SIGN: u32 = 20;
/// Com as velas acesas; o seguinte é o de quem já rezou.
pub const SHRINE: u32 = 21;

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
                    let lantern = match place {
                        Region::Ruins if pick.is_multiple_of(3) => Some((34.0, FIRE)),
                        Region::Garden => Some((52.0, ROSE)),
                        _ => None,
                    };
                    if let (true, Some((radius, color))) = (alone, lantern) {
                        scenery.prop(LANTERN_GRAVE, middle, top + 13.0);
                        scenery.lamp(middle, top - 4.0, radius, color);
                        continue;
                    }
                    // Por dentro da pedra não há nada para ver.
                    let buried = |x: i32, y: i32| {
                        let inside = |v: i32, most: i32| (0..most).contains(&v);
                        !(inside(x, w) && inside(y, h)) || is(x, y, Tile::Wall)
                    };
                    let around = (-1..=2).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)));
                    let deep = |(dx, dy)| buried(x + dx, y + dy);
                    if place.hall() && around.into_iter().all(deep) {
                        continue;
                    }
                    let every = if place.hall() { 9 } else { 5 };
                    let banner = (place.hall() || place == Region::Arena)
                        && x % every == 2
                        && is(x, y + 1, Tile::Floor);
                    let frame = match () {
                        () if is(x, y + 1, Tile::Wall) => 4 + pick % 2,
                        () if banner => 3,
                        () => pick % 3,
                    };
                    scenery.stand(Thing {
                        sheet: place.walls(),
                        frame,
                        corner: (left, top - TILE),
                        base: top + TILE,
                        flip: false,
                        hides: None,
                    });
                    if alone && place == Region::Nest {
                        scenery.stand(Thing {
                            sheet: Sheet::Toxic,
                            frame: BOWL,
                            corner: (middle - 16.0, top - 28.0),
                            base: top + TILE + 0.1,
                            flip: false,
                            hides: None,
                        });
                        scenery.lamp(middle, top - 14.0, 86.0, TOXIC);
                    }
                    if alone && matches!(place, Region::Arena | Region::Forge | Region::Palace) {
                        // Fica em cima do pilar, então passa na frente dele.
                        scenery.stand(Thing {
                            sheet: Sheet::Props,
                            frame: BRAZIER,
                            corner: (middle - 16.0, top - 28.0),
                            base: top + TILE + 0.1,
                            flip: false,
                            hides: None,
                        });
                        let color = if place == Region::Palace { ROSE } else { FIRE };
                        scenery.lamp(middle, top - 16.0, 82.0, color);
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
                // O trono de Murasaki só tem a grade: um arco esconderia o corpo dela.
                Tile::Gate if !is(x - 1, y, Tile::Gate) && place != Region::Nest => {
                    let row = if place == Region::Palace {
                        WHITE_TORII
                    } else {
                        1
                    };
                    scenery.torii(map, x, y, Tile::Gate, row, top + TILE + 1.0);
                }
                Tile::Water => scenery.lotus(map, x, y, pick),
                Tile::Grass => scenery.undergrowth(map, x, y, place, pick),
                Tile::Lantern if matches!(place, Region::Swamp | Region::Nest) => {
                    scenery.stand(Thing {
                        sheet: Sheet::Toxic,
                        frame: SHROOMS,
                        corner: (middle - 16.0, top + 13.0 - 29.0),
                        base: top + 13.0,
                        flip: pick.is_multiple_of(2),
                        hides: None,
                    });
                    scenery.lamp(middle, top - 2.0, 62.0, TOXIC);
                }
                Tile::Lantern => {
                    // Papel na mata, pedra nas ruínas e no Jardim.
                    let (frame, up, radius, color) = match place {
                        Region::Garden | Region::Palace => (LANTERN_GRAVE, 4.0, 58.0, ROSE),
                        Region::Ruins | Region::Arena | Region::Forge => {
                            (LANTERN_GRAVE, 4.0, 58.0, FIRE)
                        }
                        _ => (LANTERN_POST, 5.0, 52.0, FIRE),
                    };
                    scenery.prop(frame, middle, top + 13.0);
                    scenery.lamp(middle, top - up, radius, color);
                }
                Tile::Torii if !is(x - 1, y, Tile::Torii) => {
                    let row = match place {
                        Region::Garden | Region::Palace => WHITE_TORII,
                        Region::Swamp => RIBS,
                        _ => 1,
                    };
                    scenery.torii(map, x, y, Tile::Torii, row, top + 13.0);
                }
                Tile::Path
                | Tile::Torii
                | Tile::Shallow
                | Tile::Post
                | Tile::Floor
                | Tile::Roof
                | Tile::Gate
                | Tile::Seal(_)
                | Tile::Veil(_) => {}
            }
        }
        for &(marker, p) in map.markers() {
            match marker {
                Marker::Chest(_) => scenery.lamp(p.x, p.y, 26.0, FIRE),
                Marker::Stone => scenery.lamp(p.x, p.y - 8.0, 60.0, PALE),
                Marker::Den(_) => scenery.lamp(p.x, p.y, 34.0, FIRE),
                _ => {}
            }
        }

        // O arco de cada portal para outro mundo.
        for to in Place::ALL.into_iter().filter(|to| !to.castle()) {
            let Some((middle, base)) = gate(map, to) else {
                continue;
            };
            scenery.stand(Thing {
                sheet: Sheet::Gates,
                frame: to as u32 * 6,
                corner: (middle - 60.0, base - 84.0),
                base,
                flip: false,
                hides: Some(Rect::new(middle - 50.0, base - 86.0, 100.0, 52.0)),
            });
            scenery.lamp(middle, base - 24.0, 74.0, portal_light(to));
        }

        // Em cima da porta de cada castelo fica a frente dele.
        for (castle, sheet, color) in [
            (Place::Nest, Sheet::Lair, TOXIC),
            (Place::Forge, Sheet::Fortress, FIRE),
            (Place::Palace, Sheet::Palace, ROSE),
        ] {
            let doors = map.find(Marker::Exit(castle));
            let (Some(first), Some(last)) = (doors.first(), doors.last()) else {
                continue;
            };
            let (middle, base) = ((first.x + last.x) / 2.0, first.y + TILE / 2.0);
            let size = sheet.size();
            scenery.stand(Thing {
                sheet,
                frame: 0,
                corner: (middle - size.x / 2.0, base - size.y),
                base,
                flip: false,
                hides: None,
            });
            // Os olhos da serpente, as janelas da forja ou as lanternas do palácio.
            let (side, up, radius) = match castle {
                Place::Nest => (17.0, 90.0, 34.0),
                Place::Forge => (31.0, 98.0, 40.0),
                _ => (46.0, 30.0, 44.0),
            };
            for side in [-side, side] {
                scenery.lamp(middle + side, base - up, radius, color);
            }
            scenery.lamp(middle, base - 6.0, 70.0, color);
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
        self.lay_from(Sheet::Decor, frame, x, y, flip);
    }

    fn lay_from(&mut self, sheet: Sheet, frame: u32, x: f32, y: f32, flip: bool) {
        let row = ((y / TILE) as usize).min(self.flat.len() - 1);
        self.flat[row].push(Thing {
            sheet,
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
        let (sheet, row) = match kind {
            VIOLET.. => (Sheet::SwampTrees, kind - VIOLET),
            CRIMSON.. => (Sheet::GardenTrees, kind - CRIMSON),
            _ => (Sheet::Trees, kind),
        };
        self.stand(Thing {
            sheet,
            frame: row * 2 + (pick >> 2) % 2,
            corner: (cx - 24.0, base - 60.0),
            base,
            flip: (pick >> 3).is_multiple_of(2),
            hides: Some(Rect::new(cx - 17.0, base - tall, 34.0, tall - 6.0)),
        });
        let drop = match kind {
            SAKURA => 1,
            MAPLE => 2,
            CRIMSON => 3,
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
        let (sheet, frame) = match row {
            WHITE_TORII => (Sheet::Portal, 0),
            RIBS.. => (Sheet::Bones, row - RIBS),
            row => (Sheet::Torii, row),
        };
        self.stand(Thing {
            sheet,
            frame,
            corner: (middle - 60.0, base - 84.0),
            base,
            flip: false,
            hides: Some(Rect::new(middle - 50.0, base - 86.0, 100.0, 52.0)),
        });
    }

    fn lotus(&mut self, map: &Map, x: i32, y: i32, pick: u32) {
        if map.place() == Place::Swamp || map.place().castle() {
            return;
        }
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
            Region::Garden if bed > 0.55 => &[6, 6, 10, 6],
            Region::Garden => &[10, 13, 10, 6],
            // Quadros da folha `mire.png`.
            Region::Swamp if bed > 0.55 => &[0, 1, 2, 0],
            Region::Swamp => &[2, 3, 3, 4, 2, 5],
            Region::Nest | Region::Forge | Region::Palace => return,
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
        let sheet = match place {
            Region::Swamp => Sheet::Mire,
            _ => Sheet::Decor,
        };
        self.lay_from(
            sheet,
            frame,
            corner.0,
            corner.1.max(0.0),
            (pick >> 22).is_multiple_of(2),
        );
    }
}

/// O meio do vão e o pé do portal que leva a este mundo, se houver um neste mapa.
pub fn gate(map: &Map, to: Place) -> Option<(f32, f32)> {
    let doors = map.find(Marker::Exit(to));
    let (first, last) = (doors.first()?, doors.last()?);
    // De um castelo se sai por uma porta comum.
    let leads = !to.castle() && !map.place().castle();
    leads.then_some(((first.x + last.x) / 2.0, first.y + TILE / 2.0 + 1.0))
}

/// A cor da luz de cada portal.
pub fn portal_light(to: Place) -> Color {
    match to {
        Place::Edge => Color::new(0.62, 1.0, 0.48, 1.0),
        Place::Outskirts => PALE,
        Place::Crimson => ROSE,
        Place::Swamp => Color::new(0.76, 0.50, 1.0, 1.0),
        _ => Color::new(1.0, 0.84, 0.46, 1.0),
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
        Region::Arena | Region::Forge => [PINE, DRY][(own % 2) as usize],
        Region::Garden if own.is_multiple_of(5) => NAKED,
        Region::Garden | Region::Palace => CRIMSON,
        Region::Swamp | Region::Nest if own.is_multiple_of(3) => TWISTED,
        Region::Swamp | Region::Nest => VIOLET,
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

/// Até onde vai um castelo acima da porta, e o pátio da Fortaleza abaixo dela, em blocos.
const GATE_UP: i32 = 10;
const GATE_DOWN: i32 = 9;

/// Descobre a região de cada bloco. Cada mundo tem uma só, menos as Ruínas: lá há também o
/// cemitério e o pátio da Fortaleza, onde o ar traz brasas.
fn regions(map: &Map) -> Vec<Region> {
    let (w, h) = (map.w as i32, map.h as i32);
    let whole = match map.place() {
        Place::Village => Region::Village,
        Place::Crimson => Region::Garden,
        Place::Swamp => Region::Swamp,
        Place::Nest => Region::Nest,
        Place::Forge => Region::Forge,
        Place::Palace => Region::Palace,
        Place::Edge | Place::Thicket | Place::Howling | Place::Grove | Place::Heart => Region::Forest,
        Place::Outskirts | Place::Road => Region::Ruins,
        Place::Graveyard => Region::Cemetery,
        Place::Foundry => Region::Forge,
    };
    let cells = || (0..w * h).map(|i| (i % w, i / w));
    if whole != Region::Ruins {
        return vec![whole; map.w * map.h];
    }
    let is_grave = |&(x, y): &(i32, i32)| map.tile(x, y) == Tile::Grave;
    let graves: Vec<(i32, i32)> = cells().filter(is_grave).collect();
    let doors = map.find(Marker::Exit(Place::Forge));
    let door = doors.get(doors.len() / 2).map(|p| tile_of(*p));
    let yard = |x: i32, y: i32| {
        door.is_some_and(|(dx, dy)| {
            (x - dx).abs() <= 11 && (-GATE_UP..=GATE_DOWN).contains(&(y - dy))
        })
    };
    let buried = |x: i32, y: i32| {
        let near = |(gx, gy): &(i32, i32)| (x - gx).abs().max((y - gy).abs()) <= 6;
        graves.iter().any(near)
    };
    cells()
        .map(|(x, y)| match () {
            () if yard(x, y) => Region::Arena,
            () if buried(x, y) => Region::Cemetery,
            () => whole,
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

    fn land(place: Place) -> (Map, Scenery) {
        let lands = crate::load_lands(&crate::root()).unwrap();
        let map = match lands.map(place) {
            Some(map) => map.clone(),
            None => laminas_core::areas::Pieces::parse(include_str!("../../../data/pieces.txt"))
                .unwrap().draw(place, 1),
        };
        let scenery = Scenery::new(&map);
        (map, scenery)
    }

    #[test]
    fn each_place_has_its_own_mood() {
        for (place, region) in [
            (Place::Village, Region::Village),
            (Place::Edge, Region::Forest),
            (Place::Crimson, Region::Garden),
            (Place::Swamp, Region::Swamp),
        ] {
            let (_, scenery) = land(place);
            assert!(scenery.region.iter().all(|r| *r == region), "{place:?}");
        }
        let mood = |place, marker| {
            let (map, scenery) = land(place);
            let p = map.first(marker).unwrap();
            scenery.region(p.x, p.y)
        };
        assert_eq!(mood(Place::Road, Marker::Exit(Place::Forge)), Region::Arena);
        assert_eq!(mood(Place::Outskirts, Marker::Stone), Region::Ruins);
        let duelist = Marker::Spawn(laminas_core::data::EnemyKind::Duelist);
        assert_eq!(mood(Place::Graveyard, duelist), Region::Cemetery);
    }

    #[test]
    fn every_portal_has_an_arch_over_the_whole_door() {
        let village = Place::WORLDS.map(|to| (Place::Village, to));
        let back = Place::WORLDS.map(|from| (from, Place::Village));
        for (from, to) in village.into_iter().chain(back) {
            let (map, scenery) = land(from);
            let (x, base) = gate(&map, to).unwrap();
            assert_eq!(map.find(Marker::Exit(to)).len(), 3, "{from:?} {to:?}");
            let all = scenery.standing.iter().flatten();
            let mut arches = all.filter(|t| matches!(t.sheet, Sheet::Gates));
            let same = |t: &&Thing| t.frame == to as u32 * 6;
            let arch = arches.find(same).unwrap();
            assert_eq!((arch.corner.0 + 60.0, arch.base), (x, base));
        }
        assert_eq!(gate(&land(Place::Forge).0, Place::Road), None);
    }

    #[test]
    fn every_castle_has_its_own_walls_and_front() {
        let lands = crate::load_lands(&crate::root()).unwrap();
        let mut walls = Vec::new();
        for (castle, outside, front) in [
            (Place::Forge, Place::Road, Sheet::Fortress),
            (Place::Palace, Place::Crimson, Sheet::Palace),
            (Place::Nest, Place::Swamp, Sheet::Lair),
        ] {
            let (_, yard) = land(outside);
            let fronts = yard.standing.iter().flatten();
            assert_eq!(fronts.filter(|t| t.sheet == front).count(), 1, "{castle:?}");
            let inside = Scenery::new(lands.map(castle).unwrap());
            let sheet = inside.region[0].walls();
            assert!(inside.standing.iter().flatten().any(|t| t.sheet == sheet));
            walls.push(sheet);
        }
        assert_ne!(walls[0], walls[1]);
        assert_ne!(walls[1], walls[2]);
    }

    #[test]
    fn tall_scenery_only_stands_where_nobody_can_walk() {
        for place in [Place::Village, Place::Edge, Place::Outskirts, Place::Crimson] {
            let (map, scenery) = land(place);
            for thing in scenery.standing.iter().flatten() {
                if matches!(
                    thing.sheet,
                    Sheet::Trees | Sheet::GardenTrees | Sheet::Props
                ) && thing.frame != RAIL
                {
                    let size = thing.sheet.size();
                    let foot = Pos {
                        x: thing.corner.0 + size.x / 2.0,
                        y: thing.base - 1.0,
                    };
                    assert!(map.solid_at(foot), "{place:?} {:?} {foot:?}", thing.sheet);
                }
            }
        }
    }
}
