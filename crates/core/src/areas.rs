//! As áreas até Bragar: o nível de cada uma, por onde se passa e o sorteio do mapa.

use crate::data::EnemyKind;
use crate::lands::Place;
use crate::map::{Map, Marker, Tile, TILE};
use crate::math::{Rng, Vec2, vec2};
use crate::map::tile_of;
use std::collections::BTreeMap;

impl Place {
    /// As áreas de mapa sorteado, em ordem de nível. A décima é a Fortaleza, que é sempre igual.
    pub const AREAS: [Place; 9] = [
        Place::Edge,
        Place::Thicket,
        Place::Howling,
        Place::Grove,
        Place::Heart,
        Place::Outskirts,
        Place::Graveyard,
        Place::Road,
        Place::Foundry,
    ];

    /// O nível de quem vive nesta área, de 1 a 9. Não acompanha o jogador.
    pub fn area_level(self) -> Option<u32> {
        Place::AREAS.iter().position(|area| *area == self).map(|n| n as u32 + 1)
    }

    /// Se dá para chegar a Bragar sem passar por aqui.
    pub fn optional(self) -> bool {
        matches!(self, Place::Howling | Place::Graveyard | Place::Foundry)
    }

    /// As portas de uma área. A primeira é a de entrada, do lado da vila; as outras seguem adiante.
    pub fn doors(self) -> &'static [Place] {
        match self {
            Place::Edge => &[Place::Village, Place::Thicket],
            Place::Thicket => &[Place::Edge, Place::Howling, Place::Grove],
            Place::Howling => &[Place::Thicket],
            Place::Grove => &[Place::Thicket, Place::Heart],
            // A porta para as Ruínas de Fora só se abre quando o mini chefe cai.
            Place::Heart => &[Place::Grove, Place::Outskirts],
            // O portal da vila e a porta do Coração da Floresta ficam perto um do outro.
            Place::Outskirts => &[Place::Village, Place::Heart, Place::Graveyard, Place::Road],
            Place::Graveyard => &[Place::Outskirts],
            Place::Road => &[Place::Outskirts, Place::Foundry, Place::Forge],
            Place::Foundry => &[Place::Road],
            _ => &[],
        }
    }

    /// As fogueiras de uma área: a da entrada, para onde se viaja, e a do meio. As da entrada da Beira
    /// da Mata, da Campina, das Ruínas de Fora e da Estrada têm o número das antigas daqueles lugares.
    pub fn fires(self) -> Option<[u8; 2]> {
        Some(match self {
            Place::Edge => [1, 12],
            Place::Thicket => [13, 14],
            Place::Howling => [4, 15],
            Place::Grove => [16, 17],
            Place::Heart => [18, 19],
            Place::Outskirts => [2, 20],
            Place::Graveyard => [21, 22],
            Place::Road => [10, 23],
            Place::Foundry => [24, 25],
            _ => return None,
        })
    }

    /// A placa perto da entrada de uma área.
    pub fn sign(self) -> Option<u8> {
        let n = self.area_level()? as usize - 1;
        Some([0, 1, 2, 3, 4, 5, 8, 12, 13][n])
    }

    /// Tudo que o mapa de uma área precisa ter, com caminho desde a entrada.
    pub fn must(self) -> Vec<Marker> {
        let mut must: Vec<_> = self.doors().iter().map(|to| Marker::Exit(*to)).collect();
        must.extend(self.fires().into_iter().flatten().map(Marker::Campfire));
        must.extend(self.sign().map(Marker::Sign));
        let own: &[Marker] = match self {
            Place::Edge => &[Marker::Den(0), Marker::Champion(EnemyKind::Slime)],
            Place::Thicket => &[Marker::Chest(0)],
            Place::Howling => &[Marker::Chest(1), Marker::Den(0), Marker::Champion(EnemyKind::Wolf)],
            Place::Grove => &[Marker::Shrine(0)],
            Place::Heart => &[Marker::Den(0), Marker::Champion(EnemyKind::Stag)],
            Place::Outskirts => &[
                Marker::Stone,
                Marker::Shrine(1),
                Marker::Den(0),
                Marker::Champion(EnemyKind::Skeleton),
            ],
            Place::Graveyard => &[
                Marker::Spawn(EnemyKind::Duelist),
                Marker::Den(0),
                Marker::Champion(EnemyKind::Duelist),
            ],
            Place::Foundry => &[Marker::Den(0), Marker::Champion(EnemyKind::Guard)],
            _ => &[],
        };
        must.extend(own);
        must
    }
}

/// Os lugares importantes usam a mesma legenda dos mapas fixos.
#[derive(Clone, Debug)]
pub struct Pieces(BTreeMap<String, Vec<Map>>);

/// O tamanho de toda área sorteada, em blocos.
pub(crate) const W: usize = 213;
pub(crate) const H: usize = 81;
type Point = (i32, i32);

fn index((x, y): Point) -> usize {
    y as usize * W + x as usize
}

fn center((x, y): Point) -> Vec2 {
    vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE
}

impl Pieces {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut pieces = BTreeMap::<String, Vec<Map>>::new();
        let mut rows = String::new();
        let mut name = "";
        for line in text.lines().chain(["@"]) {
            if let Some(title) = line.strip_prefix('@') {
                if !name.is_empty() {
                    let piece = Map::parse(&rows).map_err(|e| format!("{name}: {e}"))?;
                    let height = match name {
                        "entrada" | "passagem" => 7,
                        "altar" | "ferreiro" | "slime" | "pedra" | "ossario" => 14,
                        _ => 25,
                    };
                    if piece.w > 23 || piece.h > height {
                        return Err(format!("{name}: não cabe no mapa"));
                    }
                    if piece.markers().iter().any(|(m, _)| matches!(m, Marker::Campfire(2..))) {
                        return Err(format!("{name}: use A ou B para a fogueira"));
                    }
                    pieces.entry(name.into()).or_default().push(piece);
                    rows.clear();
                }
                name = title.trim();
            } else if !line.starts_with("//") && !line.is_empty() {
                if name.is_empty() {
                    return Err("falta o nome do pedaço".into());
                }
                rows.push_str(line);
                rows.push('\n');
            }
        }
        for key in ["portal", "dupla", "entrada", "passagem", "fogo", "ferreiro", "altar",
                    "pedra", "slime", "matilha", "duelista", "sentinela", "capitao", "ossario",
                    "fortaleza"] {
            if !pieces.contains_key(key) {
                return Err(format!("falta o pedaço {key}"));
            }
        }
        Ok(Self(pieces))
    }

    /// Primeiro abrimos as trilhas e clareiras. Só depois entram os desenhos, para que
    /// nem a mata nem uma curva do caminho possam apagar uma porta ou fechar um covil.
    pub fn draw(&self, place: Place, seed: u64) -> Map {
        let seed = seed.max(1);
        let mut area = Area {
            pieces: self, place, rng: Rng::new(seed ^ ((place.area_level().unwrap() as u64) << 48)),
            tiles: vec![Tile::Grass; W * H], markers: Vec::new(),
        };
        area.landscape();
        let route = area.routes();
        area.populate(&route);
        if area.rng.below(2) == 0 {
            area.mirror();
        }
        let mut map = Map::build(W, H, area.tiles, area.markers);
        map.place = place;
        map.seed = seed;
        map
    }
}

struct Area<'a> {
    pieces: &'a Pieces,
    place: Place,
    rng: Rng,
    tiles: Vec<Tile>,
    markers: Vec<(Marker, Vec2)>,
}

impl Area<'_> {
    fn roll(&mut self, low: i32, high: i32) -> i32 {
        low + self.rng.below((high - low + 1) as usize) as i32
    }

    fn ground(&self) -> Tile {
        if self.place == Place::Foundry { Tile::Floor } else { Tile::Grass }
    }

    fn trail(&self) -> Tile {
        if matches!(self.place, Place::Outskirts | Place::Graveyard | Place::Road) { Tile::Floor } else { Tile::Path }
    }

    fn border(&self) -> Tile {
        if self.place == Place::Foundry { Tile::Wall } else { Tile::Tree }
    }

    fn patch(&mut self, (x, y): Point, rx: i32, ry: i32, tile: Tile) {
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                if dx * dx * ry * ry + dy * dy * rx * rx <= rx * rx * ry * ry
                    && (3..W as i32 - 3).contains(&(x + dx)) && (3..H as i32 - 3).contains(&(y + dy))
                {
                    self.tiles[index((x + dx, y + dy))] = tile;
                }
            }
        }
    }

    fn landscape(&mut self) {
        use Place::*;
        let ground = self.ground();
        let border = self.border();
        self.tiles.fill(border);
        let mut margin = 5;
        for x in 3..W as i32 - 3 {
            margin = (margin + self.roll(-1, 1)).clamp(3, 8);
            let bottom = H as i32 - self.roll(3, 6);
            for y in margin..bottom {
                self.tiles[index((x, y))] = ground;
            }
        }
        let trees = match self.place {
            Howling => 38, Edge => 100, Thicket => 310, Heart => 275,
            Foundry => 0, Grove => 145, _ => 110,
        };
        for _ in 0..trees {
            let at = (self.roll(3, 209), self.roll(3, 77));
            let (rx, ry) = (self.roll(2, 6), self.roll(2, 5));
            self.patch(at, rx, ry, Tile::Tree);
        }
        let pools = match self.place {
            Grove => 29, Foundry => 25, Howling => 5, _ => 10,
        };
        for _ in 0..pools {
            let at = (self.roll(4, 208), self.roll(4, 76));
            let (rx, ry) = (self.roll(3, 9), self.roll(2, 5));
            self.patch(at, rx, ry, Tile::Water);
            self.patch((at.0 + 3, at.1 + 2), rx / 2, ry, Tile::Water);
        }
        if self.place == Foundry {
            // Paredes duplas separam os salões. As aberturas laterais dão a volta pela lava.
            for base in (25..200).step_by(29) {
                let x = base + self.roll(-4, 4);
                for y in 3..78 {
                    if !(17..=21).contains(&y) && !(59..=63).contains(&y) {
                        self.tiles[index((x, y))] = Tile::Wall;
                        self.tiles[index((x + 1, y))] = Tile::Wall;
                    }
                }
            }
        }
        // Ruínas com brechas, fileiras de túmulos ou salões separados por paredes grossas.
        let sites = match self.place {
            Outskirts => 27, Road => 14, Graveyard => 28, Foundry => 26, _ => 0,
        };
        for _ in 0..sites {
            let (x, y) = (self.roll(4, 191), self.roll(5, 64));
            let (w, h) = (self.roll(9, 17), self.roll(6, 12));
            let cemetery = self.place == Graveyard;
            for dy in 0..=h {
                for dx in 0..=w {
                    let edge = dx == 0 || dx == w || dy == 0 || dy == h;
                    let gate = (dx - w / 2).abs() <= 1 || (dy - h / 2).abs() <= 1;
                    let tile = if edge && !gate && (self.place == Foundry || self.roll(0, 4) > 0) {
                        if cemetery { Tile::Fence } else { Tile::Wall }
                    } else if cemetery {
                        if !edge && dx % 3 == 2 && dy % 3 == 2 { Tile::Grave } else { Tile::Grass }
                    } else { Tile::Floor };
                    self.tiles[index((x + dx, y + dy))] = tile;
                }
            }
        }
    }

    /// Troca a esquerda pela direita, para a saída não ficar sempre do mesmo lado.
    fn mirror(&mut self) {
        for row in self.tiles.chunks_mut(W) {
            row.reverse();
        }
        for (_, at) in &mut self.markers {
            at.x = W as f32 * TILE - at.x;
        }
        // Cada porta é uma fileira, que continua escrita da esquerda para a direita.
        for row in self.markers.chunk_by_mut(|a, b| a.0 == b.0 && matches!(a.0, Marker::Exit(_))) {
            row.reverse();
        }
    }

    /// Dá curvas aos trechos longos da trilha. A Estrada já tem curvas próprias e o bosque tem fileiras de torii.
    fn wander(&mut self, line: Vec<Point>) -> Vec<Point> {
        if matches!(self.place, Place::Road | Place::Grove) {
            return line;
        }
        let mut path = vec![line[0]];
        for pair in line.windows(2) {
            let ((x, y), (tx, ty)) = (pair[0], pair[1]);
            let pieces = (tx - x).abs().max((ty - y).abs()) / 9;
            for n in 1..pieces {
                let (px, py) = (x + (tx - x) * n / pieces, y + (ty - y) * n / pieces);
                let side = self.roll(-3, 3);
                path.push(if (tx - x).abs() > (ty - y).abs() { (px, py + side) } else { (px + side, py) });
            }
            path.push((tx, ty));
        }
        path
    }

    // A linha central muda de direção nos pontos sorteados. Abrimos primeiro as
    // margens de todas as rotas para preservar o piso nos cruzamentos.
    fn stroke(&mut self, from: Point, to: Point, tile: Tile, radius: i32) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = dx.abs().max(dy.abs()).max(1);
        for n in 0..=steps {
            let at = (from.0 + dx * n / steps, from.1 + dy * n / steps);
            for y in at.1 - radius..=at.1 + radius {
                let start = index((at.0 - radius, y));
                self.tiles[start..=start + 2 * radius as usize].fill(tile);
            }
        }
    }

    fn routes(&mut self) -> Vec<Point> {
        use Place::*;
        let doors = self.place.doors();
        let entry = match self.place { Edge => "portal", Outskirts => "dupla", _ => "entrada" };
        let end = match self.place {
            Heart => "capitao", Road => "fortaleza", Foundry => "sentinela",
            Howling => "matilha", Graveyard => "duelista", _ => "passagem",
        };
        let stops = match self.place {
            Edge => vec![("slime", None)],
            Thicket => vec![("ferreiro", None), ("passagem", Some(Howling))],
            Howling => vec![("ferreiro", None)],
            Grove => vec![("altar", None)],
            Outskirts => vec![
                ("pedra", None),
                ("altar", None),
                ("passagem", Some(Graveyard)),
                ("ossario", None),
            ],
            Road => vec![("passagem", Some(Foundry))],
            _ => vec![],
        };
        let start = self.roll(12, 19);
        let finish = self.roll(190, 197);
        let camp = self.roll(100, 111);
        let entry_top = if entry != "entrada" { 6 } else if self.place == Road || self.rng.below(2) == 0 { 3 } else { 71 };
        let end_top = if end == "passagem" && self.rng.below(2) == 0 { 71 } else { 3 };
        let back = if self.place == Outskirts { Heart } else { doors[0] };
        let mut pieces = vec![
            (entry, start, entry_top, back),
            ("fogo", camp, 37, doors[0]),
            (end, finish, end_top, *doors.last().unwrap()),
        ];
        let mut main = vec![(start, if entry_top > 40 { 71 } else { 11 }), (start, 40)];
        let mut branches = Vec::new();
        let mut bands = Vec::new();
        let mut slots = [0, 1, 2, 3];
        for i in 0..3 {
            slots.swap(i, i + self.rng.below(4 - i));
        }
        let count = if self.place == Foundry { 4 } else { 3 };
        for (i, base) in [45, 81, 130, 163].into_iter().enumerate() {
            let x = if self.place == Road { base } else { base + self.roll(-3, 3) };
            let y = if self.place != Road { self.roll(34, 46) }
                else if i % 2 == 0 { self.roll(57, 61) } else { self.roll(19, 23) };
            if self.place == Road {
                main.extend([(x - 11, y), (x + 11, y)]);
            } else {
                main.push((x, y));
            }
            if i == 1 { main.push((camp, 40)); }
            let north = if self.place == Road { y < 40 } else { self.rng.below(2) == 0 };
            if slots[i] < stops.len() {
                let (name, dest) = stops[slots[i]];
                let top = match (dest, north) {
                    (Some(_), true) => 3,
                    (Some(_), false) => 71,
                    (None, true) => self.roll(7, 14),
                    (None, false) => self.roll(56, 64),
                };
                let target = (x + self.roll(-5, 5), if top > 40 { top } else { top + 6 });
                pieces.push((name, target.0, top, dest.unwrap_or(doors[0])));
                let bend = (target.0, (target.1 + y) / 2);
                branches.push([(x, y), bend, target]);
            }
            if slots[i] < count {
                let at = (base + self.roll(-1, 1), if north { self.roll(66, 69) } else { self.roll(11, 14) });
                bands.push(((x, y), at));
            }
        }
        let end_y = if end_top > 40 { 71 } else if self.place == Heart { 26 } else { 9 };
        main.extend([(finish, 40), (finish, end_y)]);
        // A trilha cruza o centro de cada desenho pela boca, sem cortar a quina.
        let corners = main.clone();
        let main = self.wander(main);
        for &(from, at) in &bands {
            let bend = (from.0 + if self.place == Road { self.roll(-7, 7) } else { self.roll(-9, 9) }, (from.1 + at.1) / 2);
            self.stroke(from, bend, self.ground(), 2);
            self.stroke(bend, at, self.ground(), 2);
            self.patch(at, 9, 8, self.ground());
        }
        for path in std::iter::once(main.as_slice()).chain(branches.iter().map(|p| p.as_slice())) {
            for pair in path.windows(2) {
                let width = if self.place == Thicket { 2 } else { self.roll(3, 5) };
                self.stroke(pair[0], pair[1], self.ground(), width);
            }
        }
        for pair in main.windows(2) {
            self.stroke(pair[0], pair[1], self.trail(), if self.place == Road { 3 } else { 1 });
        }
        for path in branches {
            for pair in path.windows(2) {
                self.stroke(pair[0], pair[1], self.trail(), 1);
            }
        }
        if self.place == Road {
            // Mesmo pela grama é preciso contornar os muros. Cada um termina
            // antes da curva, deixando livres os sete blocos da estrada.
            for (x, south) in [(55, true), (71, false), (140, true), (153, false)] {
                for y in 3..78 {
                    if (south && y < 49) || (!south && y > 31) {
                        self.tiles[index((x, y))] = Tile::Wall;
                    }
                }
            }
        }
        // Pares de lanternas marcam as curvas. No bosque, os torii atravessam a trilha.
        for &(x, y) in &corners[1..corners.len() - 1] {
            let offset = if self.place == Road { 4 } else { 3 };
            for dy in [-offset, offset] {
                if self.tiles[index((x, y + dy))] != self.trail() {
                    self.tiles[index((x, y + dy))] = Tile::Lantern;
                }
            }
        }
        if self.place == Grove {
            for (x, y) in [(start, 22), (start, 57), (finish, 22), (finish, 57)] {
                if self.tiles[index((x, y))] != Tile::Path { continue; }
                for dx in -2..=2 {
                    self.tiles[index((x + dx, y))] = if dx == -2 || dx == 2 { Tile::Post } else { Tile::Torii };
                }
            }
        }
        for (name, x, top, dest) in pieces {
            self.stamp(name, x, top, dest);
        }
        if self.place == Outskirts {
            // A origem usada pelo mapa é a primeira porta, mesmo com duas na mesma praça.
            self.markers.sort_by_key(|(m, _)| *m != Marker::Exit(Village));
        }
        for (n, (_, at)) in bands.into_iter().enumerate() {
            self.markers.push((Marker::Horde(n as u8), center(at)));
        }
        main
    }

    fn stamp(&mut self, name: &str, x: i32, top: i32, dest: Place) {
        let choices = &self.pieces.0[name];
        let piece = &choices[self.rng.below(choices.len())];
        let left = x - piece.w as i32 / 2;
        // Na margem sul, a boca da passagem aponta para o norte.
        let row = |y| if top > 40 { top + piece.h as i32 - 1 - y } else { top + y };
        for y in 0..piece.h as i32 {
            for x in 0..piece.w as i32 {
                let tile = match piece.tile(x, y) {
                    Tile::Path => self.trail(),
                    Tile::Grass => self.ground(),
                    Tile::Tree => self.border(),
                    tile => tile,
                };
                let i = index((left + x, row(y)));
                if tile != Tile::Grass || self.tiles[i] != self.trail() {
                    self.tiles[i] = tile;
                }
            }
        }
        for &(marker, pos) in piece.markers() {
            let (px, py) = tile_of(pos);
            let at = center((left + px, row(py)));
            let marker = match marker {
                Marker::Exit(Place::Edge) => {
                    if name == "capitao" { self.tiles[index(tile_of(at))] = Tile::Veil(dest); }
                    Marker::Exit(dest)
                }
                Marker::Campfire(n) => Marker::Campfire(self.place.fires().unwrap()[n as usize]),
                Marker::Sign(_) => Marker::Sign(self.place.sign().unwrap()),
                Marker::Chest(_) => Marker::Chest(u8::from(self.place == Place::Howling)),
                Marker::Shrine(_) => Marker::Shrine(u8::from(self.place == Place::Outskirts)),
                marker => marker,
            };
            self.markers.push((marker, at));
        }
    }

    fn populate(&mut self, route: &[Point]) {
        use EnemyKind::*;
        use Place::*;
        // Quantos de cada em cada leva: os novos são poucos e não tomam o lugar dos de sempre.
        let kinds: &[(EnemyKind, usize)] = match self.place {
            Edge => &[(Slime, 11), (Boar, 1)],
            Thicket => &[(Slime, 4), (Wolf, 4), (Boar, 1)],
            Howling => &[(Wolf, 1)],
            Grove => &[(Wolf, 4), (Slime, 4), (Boar, 2)],
            Heart => &[(Wolf, 4), (Skeleton, 4), (Boar, 2)],
            Outskirts | Graveyard => &[(Skeleton, 6), (BoneArcher, 2)],
            Road => &[(Guard, 6), (Skeleton, 6), (BoneArcher, 1), (Lantern, 2)],
            Foundry => &[(Guard, 5), (Lantern, 1)],
            _ => unreachable!(),
        };
        let mut bag = Vec::new();
        // A borda sólida deixa visitar os quatro vizinhos sem testar os limites.
        let mut blocked: Vec<_> = self.tiles.iter().map(|t| t.solid()).collect();
        let mut safe = Vec::new();
        for &(marker, pos) in &self.markers {
            blocked[index(tile_of(pos))] = marker.solid();
            let radius = match marker {
                Marker::Exit(_) | Marker::Campfire(_) => 14,
                Marker::Horde(_) | Marker::Champion(_) => 9,
                _ => 3,
            };
            safe.push((pos, (radius as f32 * TILE).powi(2)));
        }
        let mut seen = vec![false; W * H];
        let start = index(tile_of(self.markers[0].1));
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(i) = stack.pop() {
            for j in [i - 1, i + 1, i - W, i + W] {
                if !seen[j] && !blocked[j] {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        let border = self.border();
        for i in 0..W * H {
            if !seen[i] && !blocked[i] { self.tiles[i] = border; }
        }
        let forest = self.place.area_level().unwrap() < 6;
        let mut spawn = |area: &mut Self, at: Point| {
            if !(3..210).contains(&at.0) || !(3..78).contains(&at.1) || !seen[index(at)] {
                return false;
            }
            let pos = center(at);
            if safe.iter().any(|&(p, r)| (pos - p).dot(pos - p) < r) { return false; }
            // Tira de um saco, para nenhum dos poucos faltar em um mapa.
            if bag.is_empty() {
                let each = kinds.iter().flat_map(|&(kind, n)| std::iter::repeat_n(kind, n));
                bag.extend(each);
            }
            let kind = bag.swap_remove(area.rng.below(bag.len()));
            area.markers.push((Marker::Spawn(kind), pos));
            safe.push((pos, (2.0 * TILE).powi(2)));
            true
        };
        // Quem só segue a trilha encontra pequenos grupos, como na floresta antiga.
        let spacing = match self.place {
            Howling => 40, Graveyard | Foundry => 98, Road => 36, Outskirts => 25, _ => 19,
        };
        let mut near = vec![false; W * H];
        let mut distance = 16;
        for line in route.windows(2) {
            let ((x, y), (tx, ty)) = (line[0], line[1]);
            let length = (tx - x).abs().max((ty - y).abs());
            for n in 0..length {
                let (cx, cy) = (x + (tx - x) * n / length, y + (ty - y) * n / length);
                for row in (cy - 11).max(0)..=(cy + 11).min(H as i32 - 1) {
                    near[index(((cx - 11).max(0), row))..=index(((cx + 11).min(W as i32 - 1), row))].fill(true);
                }
            }
            while distance < length {
                let cx = x + (tx - x) * distance / length;
                let cy = y + (ty - y) * distance / length;
                for _ in 0..4 {
                    let at = (cx + self.roll(-2, 2), cy + self.roll(-2, 2));
                    if spawn(self, at) { break; }
                }
                distance += spacing;
            }
            distance -= length;
        }
        // Outros ficam nas margens e nos desvios.
        let step = if forest { 17 } else { 21 };
        for y in (4..76).step_by(step) {
            for x in (4..208).step_by(step) {
                for _ in 0..6 {
                    let at = (x + self.roll(1, step as i32 - 2), y + self.roll(1, step as i32 - 2));
                    if (3..210).contains(&at.0) && (3..78).contains(&at.1)
                        && !near[index(at)] && spawn(self, at) { break; }
                }
            }
        }
    }
}
