use std::collections::VecDeque;

use crate::data::EnemyKind;
use crate::lands::{Place, Realm};
use crate::math::{Vec2, vec2};

/// Lado de um bloco, em pixels.
pub const TILE: f32 = 16.0;

/// As grades: uma para cada guarda de castelo.
pub const SEALS: usize = EnemyKind::VASSALS.len();

/// O chão ou o obstáculo de um bloco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Grass,
    Path,
    /// Caminho que passa por baixo de um torii.
    Torii,
    Floor,
    Bridge,
    /// Água rasa e verde do pântano: dá para pisar, mas enche o medidor de veneno.
    Shallow,
    /// Portão de uma arena, sólido só durante a luta.
    Gate,
    /// O portal da vila para este mundo, sólido até cair o chefe que o fecha.
    Veil(Place),
    /// Grade de ferro, sólida até cair o guarda de mesmo número.
    Seal(u8),
    Tree,
    Water,
    Wall,
    Roof,
    House,
    Door,
    Grave,
    Fence,
    /// Lanterna à beira do caminho.
    Lantern,
    /// Um dos pés de um torii.
    Post,
}

impl Tile {
    pub(crate) fn solid(self) -> bool {
        !matches!(
            self,
            Tile::Grass
                | Tile::Path
                | Tile::Torii
                | Tile::Floor
                | Tile::Bridge
                | Tile::Shallow
                | Tile::Gate
                | Tile::Veil(_)
                | Tile::Seal(_)
        )
    }

    /// Se esconde quem está atrás.
    fn opaque(self) -> bool {
        matches!(
            self,
            Tile::Tree | Tile::Wall | Tile::Roof | Tile::House | Tile::Door
        )
    }
}

/// Um lugar especial do mapa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Start,
    Smith,
    Villager(u8),
    Campfire(u8),
    Chest(u8),
    Stone,
    /// Placa que diz para onde vai cada caminho.
    Sign(u8),
    /// Santuário no fim de um desvio. A primeira prece dá um ponto de atributo.
    Shrine(u8),
    Arena,
    /// A clareira onde Akane espera.
    Clearing,
    /// Onde Murasaki dorme enrolada.
    Throne,
    /// Uma flor de lótus, que cortada limpa o veneno.
    Lotus,
    /// O baú de um covil, trancado até o campeão que o guarda cair.
    Den(u8),
    /// Porta para outro lugar. Basta pisar nela.
    Exit(Place),
    Spawn(EnemyKind),
    /// Onde nasce o campeão de um covil. Ele guarda o baú mais próximo.
    Champion(EnemyKind),
    /// O centro de um bando que volta sozinho.
    Horde(u8),
}

impl Marker {
    /// Pessoas e objetos ocupam o bloco; portas e lugares de nascer, não.
    pub(crate) fn solid(self) -> bool {
        !matches!(
            self,
            Marker::Start
                | Marker::Arena
                | Marker::Clearing
                | Marker::Throne
                | Marker::Lotus
                | Marker::Exit(_)
                | Marker::Spawn(_)
                | Marker::Champion(_)
                | Marker::Horde(_)
        )
    }

    /// Quantas placas e quantos santuários o mapa pode ter.
    pub const SIGNS: usize = 14;
    pub const SHRINES: usize = 3;
    /// Quantos covis cada mundo pode ter.
    pub const DENS: usize = 3;
    /// Quantos bandos cada mundo tem.
    pub const HORDES: usize = 4;

    /// Os lugares sem os quais uma partida não pode ser completada.
    pub const REQUIRED: [(Place, Marker); 9] = [
        (Place::Village, Marker::Start),
        (Place::Village, Marker::Smith),
        (Place::Village, Marker::Villager(0)),
        (Place::Village, Marker::Villager(1)),
        (Place::Village, Marker::Campfire(0)),
        (Place::Village, Marker::Exit(Place::Edge)),
        (Place::Village, Marker::Exit(Place::Outskirts)),
        (Place::Crimson, Marker::Campfire(3)),
        (Place::Swamp, Marker::Campfire(6)),
    ];

    /// Onde cada chefe espera.
    pub const ARENAS: [(Marker, EnemyKind); 3] = [
        (Marker::Arena, EnemyKind::Bragar),
        (Marker::Clearing, EnemyKind::Akane),
        (Marker::Throne, EnemyKind::Murasaki),
    ];

    /// O chefe que espera neste lugar.
    pub fn boss(self) -> Option<EnemyKind> {
        let mut arenas = Marker::ARENAS.into_iter();
        arenas.find(|(m, _)| *m == self).map(|(_, kind)| kind)
    }
}

enum Cell {
    Tile(Tile),
    Marker(Marker),
    /// Uma porta que começa fechada.
    Veil(Place),
}

fn cell(c: char) -> Option<Cell> {
    use Marker::*;
    Some(match c {
        '.' => Cell::Tile(Tile::Grass),
        ':' => Cell::Tile(Tile::Path),
        '_' => Cell::Tile(Tile::Floor),
        '=' => Cell::Tile(Tile::Bridge),
        '+' => Cell::Tile(Tile::Gate),
        'Q' => Cell::Veil(Place::Outskirts),
        '*' => Cell::Veil(Place::Crimson),
        '&' => Cell::Veil(Place::Swamp),
        '(' => Cell::Tile(Tile::Seal(0)),
        ')' => Cell::Tile(Tile::Seal(1)),
        '[' => Cell::Tile(Tile::Seal(2)),
        ']' => Cell::Tile(Tile::Seal(3)),
        '{' => Cell::Tile(Tile::Seal(4)),
        '}' => Cell::Tile(Tile::Seal(5)),
        'T' => Cell::Tile(Tile::Tree),
        '~' => Cell::Tile(Tile::Water),
        ',' => Cell::Tile(Tile::Shallow),
        '#' => Cell::Tile(Tile::Wall),
        'H' => Cell::Tile(Tile::Roof),
        'h' => Cell::Tile(Tile::House),
        'd' => Cell::Tile(Tile::Door),
        'x' => Cell::Tile(Tile::Grave),
        'f' => Cell::Tile(Tile::Fence),
        '^' => Cell::Tile(Tile::Torii),
        'I' => Cell::Tile(Tile::Post),
        'i' => Cell::Tile(Tile::Lantern),
        '@' => Cell::Marker(Start),
        'S' => Cell::Marker(Smith),
        '1' => Cell::Marker(Villager(0)),
        '2' => Cell::Marker(Villager(1)),
        'A' => Cell::Marker(Campfire(0)),
        'B' => Cell::Marker(Campfire(1)),
        'C' => Cell::Marker(Campfire(2)),
        'G' => Cell::Marker(Campfire(3)),
        'J' => Cell::Marker(Campfire(4)),
        'V' => Cell::Marker(Campfire(5)),
        'X' => Cell::Marker(Campfire(6)),
        'Y' => Cell::Marker(Campfire(7)),
        'E' => Cell::Marker(Campfire(8)),
        'F' => Cell::Marker(Campfire(9)),
        'ä' => Cell::Marker(Campfire(10)),
        'ö' => Cell::Marker(Campfire(11)),
        'a' => Cell::Marker(Chest(0)),
        'b' => Cell::Marker(Chest(1)),
        'P' => Cell::Marker(Stone),
        '3'..='9' => Cell::Marker(Sign(c as u8 - b'3')),
        '0' => Cell::Marker(Sign(7)),
        'u' => Cell::Marker(Sign(8)),
        'v' => Cell::Marker(Sign(9)),
        'j' => Cell::Marker(Sign(10)),
        'k' => Cell::Marker(Sign(11)),
        'm' => Cell::Marker(Shrine(0)),
        'n' => Cell::Marker(Shrine(1)),
        'o' => Cell::Marker(Shrine(2)),
        'O' => Cell::Marker(Arena),
        'K' => Cell::Marker(Clearing),
        '$' => Cell::Marker(Throne),
        '%' => Cell::Marker(Lotus),
        'à' => Cell::Marker(Den(0)),
        'è' => Cell::Marker(Den(1)),
        'ò' => Cell::Marker(Den(2)),
        'W' => Cell::Marker(Exit(Place::Village)),
        '!' => Cell::Marker(Exit(Place::Edge)),
        '?' => Cell::Marker(Exit(Place::Outskirts)),
        ';' => Cell::Marker(Exit(Place::Crimson)),
        'y' => Cell::Marker(Exit(Place::Swamp)),
        'z' => Cell::Marker(Exit(Place::Nest)),
        'N' => Cell::Marker(Exit(Place::Road)),
        'p' => Cell::Marker(Exit(Place::Forge)),
        'q' => Cell::Marker(Exit(Place::Palace)),
        'g' => Cell::Marker(Spawn(EnemyKind::Guard)),
        'r' => Cell::Marker(Spawn(EnemyKind::Scaled)),
        'L' => Cell::Marker(Spawn(EnemyKind::Warden)),
        'M' => Cell::Marker(Spawn(EnemyKind::Bellows)),
        'R' => Cell::Marker(Spawn(EnemyKind::Matron)),
        'U' => Cell::Marker(Spawn(EnemyKind::HighAcolyte)),
        'Z' => Cell::Marker(Spawn(EnemyKind::Apothecary)),
        't' => Cell::Marker(Spawn(EnemyKind::Captain)),
        'D' => Cell::Marker(Spawn(EnemyKind::Duelist)),
        's' => Cell::Marker(Spawn(EnemyKind::Slime)),
        'w' => Cell::Marker(Spawn(EnemyKind::Wolf)),
        'e' => Cell::Marker(Spawn(EnemyKind::Skeleton)),
        '<' => Cell::Marker(Spawn(EnemyKind::Viper)),
        '>' => Cell::Marker(Spawn(EnemyKind::Toad)),
        'l' => Cell::Marker(Spawn(EnemyKind::Leech)),
        'c' => Cell::Marker(Spawn(EnemyKind::Acolyte)),
        'á' => Cell::Marker(Horde(0)),
        'é' => Cell::Marker(Horde(1)),
        'í' => Cell::Marker(Horde(2)),
        'ó' => Cell::Marker(Horde(3)),
        'ŝ' => Cell::Marker(Champion(EnemyKind::Slime)),
        'ŵ' => Cell::Marker(Champion(EnemyKind::Wolf)),
        'ê' => Cell::Marker(Champion(EnemyKind::Skeleton)),
        'ĥ' => Cell::Marker(Champion(EnemyKind::Stag)),
        'ĝ' => Cell::Marker(Champion(EnemyKind::Guard)),
        'ď' => Cell::Marker(Champion(EnemyKind::Duelist)),
        'ľ' => Cell::Marker(Champion(EnemyKind::Leech)),
        'ĉ' => Cell::Marker(Champion(EnemyKind::Acolyte)),
        'ĵ' => Cell::Marker(Champion(EnemyKind::Gardener)),
        'ŷ' => Cell::Marker(Champion(EnemyKind::Viper)),
        'ť' => Cell::Marker(Champion(EnemyKind::Toad)),
        'ŕ' => Cell::Marker(Champion(EnemyKind::Scaled)),
        _ => return None,
    })
}

/// Os blocos do mundo e os lugares especiais.
#[derive(Clone, Debug)]
pub struct Map {
    pub w: usize,
    pub h: usize,
    tiles: Vec<Tile>,
    solid: Vec<bool>,
    markers: Vec<(Marker, Vec2)>,
    /// De qual chefe é a arena de cada bloco.
    arena: Vec<Option<EnemyKind>>,
    /// Os cantos de cada arena, em pixels.
    rooms: Vec<(EnemyKind, (Vec2, Vec2))>,
    /// Se os portões das arenas estão fechados.
    pub(crate) locked: bool,
    /// Quais portais fechados da vila já se abriram, na ordem de `Place::WORLDS`.
    pub(crate) unveiled: [bool; Place::WORLDS.len()],
    /// Quais grades já caíram.
    pub(crate) broken: [bool; SEALS],
    pub(crate) place: Place,
    /// De que sorteio saiu este mapa. Zero nos que são sempre iguais.
    pub(crate) seed: u64,
}

/// Os blocos por onde passa a linha entre dois pontos.
fn line(from: Vec2, to: Vec2) -> impl Iterator<Item = (i32, i32)> {
    let gap = to - from;
    let pieces = (gap.length() / (TILE / 2.0)).ceil().max(1.0);
    (0..=pieces as u32).map(move |n| tile_of(from + gap * (n as f32 / pieces)))
}

impl Map {
    /// Sala vazia cercada por um bloco de parede.
    pub fn room(w: usize, h: usize) -> Self {
        let tiles = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                if edge { Tile::Wall } else { Tile::Grass }
            })
            .collect();
        Map::build(w, h, tiles, Vec::new())
    }

    /// Lê o mapa em texto. O erro diz a linha e a coluna do problema.
    pub fn parse(text: &str) -> Result<Self, String> {
        let (mut tiles, mut markers, mut w, mut h) = (Vec::new(), Vec::new(), 0, 0);
        for (i, line) in text.lines().enumerate() {
            if line.starts_with("//") || line.is_empty() {
                continue;
            }
            let mut ground = Tile::Grass;
            let start = tiles.len();
            for (x, c) in line.chars().enumerate() {
                let found = cell(c).ok_or_else(|| {
                    format!("linha {}, coluna {}: não conheço '{c}'", i + 1, x + 1)
                })?;
                match found {
                    Cell::Tile(tile) => {
                        ground = if tile.solid() { Tile::Grass } else { tile };
                        tiles.push(tile);
                    }
                    Cell::Marker(marker) => {
                        let at = vec2(x as f32 + 0.5, h as f32 + 0.5) * TILE;
                        markers.push((marker, at));
                        tiles.push(ground);
                    }
                    Cell::Veil(to) => {
                        let at = vec2(x as f32 + 0.5, h as f32 + 0.5) * TILE;
                        markers.push((Marker::Exit(to), at));
                        tiles.push(Tile::Veil(to));
                    }
                }
            }
            let width = tiles.len() - start;
            if w == 0 {
                w = width;
            } else if w != width {
                return Err(format!("linha {}: tem {width} blocos, não {w}", i + 1));
            }
            h += 1;
        }
        if h == 0 {
            return Err("o mapa está vazio".into());
        }
        Ok(Map::build(w, h, tiles, markers))
    }

    pub(crate) fn build(w: usize, h: usize, tiles: Vec<Tile>, markers: Vec<(Marker, Vec2)>) -> Self {
        let mut solid: Vec<bool> = tiles.iter().map(|t| t.solid()).collect();
        for (marker, at) in &markers {
            if marker.solid() {
                solid[(at.y / TILE) as usize * w + (at.x / TILE) as usize] = true;
            }
        }
        let mut map = Map {
            w,
            h,
            tiles,
            solid,
            markers,
            arena: vec![None; w * h],
            rooms: Vec::new(),
            locked: false,
            unveiled: [false; Place::WORLDS.len()],
            broken: [false; SEALS],
            place: Place::Village,
            seed: 0,
        };
        map.locked = true;
        for (marker, kind) in Marker::ARENAS {
            let Some(center) = map.first(marker) else {
                continue;
            };
            let seen = map.flood(center);
            for (_, mine) in seen.iter().zip(&mut map.arena).filter(|(s, _)| **s) {
                *mine = Some(kind);
            }
            let inside = (0..w * h).filter(|i| seen[*i]).map(|i| (i % w, i / w));
            let (mut from, mut to) = ((w, h), (0, 0));
            for (x, y) in inside {
                from = (from.0.min(x), from.1.min(y));
                to = (to.0.max(x + 1), to.1.max(y + 1));
            }
            let corner = |(x, y): (usize, usize)| vec2(x as f32, y as f32) * TILE;
            map.rooms.push((kind, (corner(from), corner(to))));
        }
        map.locked = false;
        map
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h;
        inside.then(|| y as usize * self.w + x as usize)
    }

    /// Fora do mapa tudo é sólido.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.index(x, y).is_none_or(|i| {
            self.solid[i]
                || match self.tiles[i] {
                    Tile::Gate => self.locked,
                    Tile::Veil(to) => !self.portal_open(to),
                    Tile::Seal(n) => !self.broken[usize::from(n)],
                    _ => false,
                }
        })
    }

    /// Se o bloco sob um ponto do mundo é sólido.
    pub fn solid_at(&self, p: Vec2) -> bool {
        let (x, y) = tile_of(p);
        self.solid(x, y)
    }

    /// O bloco nesta posição. Fora do mapa há só floresta.
    pub fn tile(&self, x: i32, y: i32) -> Tile {
        self.index(x, y).map_or(Tile::Tree, |i| self.tiles[i])
    }

    /// Se uma flecha ou um orbe para neste ponto. Por cima da água funda eles passam.
    pub(crate) fn stops_shots(&self, p: Vec2) -> bool {
        let (x, y) = tile_of(p);
        self.solid(x, y) && self.tile(x, y) != Tile::Water
    }

    /// Se há água rasa e verde neste ponto.
    pub fn shallow_at(&self, p: Vec2) -> bool {
        let (x, y) = tile_of(p);
        self.tile(x, y) == Tile::Shallow
    }

    pub fn locked(&self) -> bool {
        self.locked
    }

    /// Se o portal da vila para este mundo está aberto. Os que nenhum chefe fecha estão sempre.
    pub fn portal_open(&self, to: Place) -> bool {
        let mut worlds = Place::WORLDS.iter().zip(self.unveiled);
        to.warden().is_none() || worlds.any(|(world, open)| *world == to && open)
    }

    /// Se esta porta ainda espera a queda de um chefe.
    pub fn veiled(&self, at: Vec2) -> bool {
        let (x, y) = tile_of(at);
        matches!(self.tile(x, y), Tile::Veil(to) if !self.portal_open(to))
    }

    /// Abre tudo que a história abre aos poucos.
    pub fn open_all(&mut self) {
        self.unveiled = [true; Place::WORLDS.len()];
        self.broken = [true; SEALS];
    }

    /// Se a grade deste número já caiu.
    pub fn seal_open(&self, n: u8) -> bool {
        self.broken[usize::from(n)]
    }

    pub fn place(&self) -> Place {
        self.place
    }

    /// De que sorteio saiu este mapa: muda sempre que uma área é sorteada de novo.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Por onde se entra: o começo da partida ou a primeira porta.
    pub(crate) fn origin(&self) -> Vec2 {
        let exit = |(m, at): &(Marker, Vec2)| matches!(m, Marker::Exit(_)).then_some(*at);
        self.first(Marker::Start)
            .or_else(|| self.markers.iter().find_map(exit))
            .unwrap_or(self.center())
    }

    /// Para onde leva a porta neste ponto.
    pub(crate) fn exit_at(&self, p: Vec2) -> Option<Place> {
        let here = tile_of(p);
        self.markers.iter().find_map(|(m, at)| match m {
            Marker::Exit(to) if tile_of(*at) == here => Some(*to),
            _ => None,
        })
    }

    pub fn markers(&self) -> &[(Marker, Vec2)] {
        &self.markers
    }

    /// O centro de cada bloco com este marcador.
    pub fn find(&self, marker: Marker) -> Vec<Vec2> {
        let same = |(m, at): &(Marker, Vec2)| (*m == marker).then_some(*at);
        self.markers.iter().filter_map(same).collect()
    }

    pub fn first(&self, marker: Marker) -> Option<Vec2> {
        self.find(marker).first().copied()
    }

    pub fn center(&self) -> Vec2 {
        vec2(self.w as f32 * TILE / 2.0, self.h as f32 * TILE / 2.0)
    }

    pub fn in_arena(&self, p: Vec2) -> bool {
        self.arena_of(p).is_some()
    }

    /// De qual chefe é a arena que contém este ponto.
    pub fn arena_of(&self, p: Vec2) -> Option<EnemyKind> {
        let (x, y) = tile_of(p);
        self.index(x, y).and_then(|i| self.arena[i])
    }

    /// Os cantos da arena deste chefe, o de cima à esquerda e o de baixo à direita.
    pub fn room_of(&self, boss: EnemyKind) -> Option<(Vec2, Vec2)> {
        let mut rooms = self.rooms.iter();
        rooms.find(|(kind, _)| *kind == boss).map(|(_, room)| *room)
    }

    /// Se o sangue de quem cai fica no chão deste lugar.
    pub fn bloody(&self) -> bool {
        self.place.realm() == Some(Realm::Blood)
    }

    /// O covil mais próximo deste ponto, se ele estiver dentro ou à porta de um.
    pub fn den_near(&self, p: Vec2) -> Option<u8> {
        const REACH: f32 = 11.0 * TILE;
        let dens = self.markers.iter().filter_map(|(m, at)| match m {
            Marker::Den(n) => Some((*n, (*at - p).length())),
            _ => None,
        });
        let near = dens.filter(|(_, far)| *far < REACH);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, _)| n)
    }

    /// Se dá para andar de um ponto ao outro. Um destino sólido vale se der para encostar nele.
    pub fn reachable(&self, from: Vec2, to: Vec2) -> bool {
        let seen = self.flood(from);
        let (x, y) = tile_of(to);
        let near = |(dx, dy)| self.index(x + dx, y + dy).is_some_and(|i| seen[i]);
        near((0, 0)) || (self.solid(x, y) && STEPS.into_iter().any(near))
    }

    /// Todos os blocos livres ligados a este.
    pub(crate) fn flood(&self, from: Vec2) -> Vec<bool> {
        let mut seen = vec![false; self.w * self.h];
        let mut queue = VecDeque::from([tile_of(from)]);
        while let Some((x, y)) = queue.pop_front() {
            let Some(i) = self.index(x, y) else { continue };
            if seen[i] || self.solid(x, y) {
                continue;
            }
            seen[i] = true;
            queue.extend(STEPS.map(|(dx, dy)| (x + dx, y + dy)));
        }
        seen
    }

    /// Se nada tampa a visão entre dois pontos.
    pub fn clear(&self, from: Vec2, to: Vec2) -> bool {
        line(from, to).all(|(x, y)| !self.tile(x, y).opaque())
    }

    /// Se nada barra quem vai em linha reta de um ponto ao outro, nem grade, nem água funda.
    pub(crate) fn passable(&self, from: Vec2, to: Vec2) -> bool {
        line(from, to).all(|(x, y)| !self.solid(x, y))
    }

    pub(crate) fn blocked(&self, pos: Vec2, half: Vec2) -> bool {
        self.covers(pos, half, |x, y| self.solid(x, y))
    }

    /// Se um corpo neste ponto encosta em árvore, muro, lápide ou outra coisa que não seja água.
    pub(crate) fn walled(&self, pos: Vec2, half: Vec2) -> bool {
        self.covers(pos, half, |x, y| self.barrier(x, y))
    }

    /// Se nada além de água fica no caminho reto entre os dois pontos.
    pub(crate) fn open_line(&self, from: Vec2, to: Vec2) -> bool {
        line(from, to).all(|(x, y)| !self.barrier(x, y))
    }

    fn barrier(&self, x: i32, y: i32) -> bool {
        self.solid(x, y) && self.tile(x, y) != Tile::Water
    }

    fn covers(&self, pos: Vec2, half: Vec2, hit: impl Fn(i32, i32) -> bool) -> bool {
        // Encostar na borda de um bloco não é entrar nele.
        const EDGE: f32 = 0.001;
        let first = |v: f32| ((v + EDGE) / TILE).floor() as i32;
        let last = |v: f32| ((v - EDGE) / TILE).floor() as i32;
        (first(pos.y - half.y)..=last(pos.y + half.y))
            .any(|y| (first(pos.x - half.x)..=last(pos.x + half.x)).any(|x| hit(x, y)))
    }

    /// Move um corpo de meia-medida `half`, um eixo por vez, encostando nas paredes.
    pub fn slide(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        self.slide_past(pos, half, delta, |p| self.blocked(p, half))
    }

    /// O mesmo para quem flutua: passa por cima da água e da lava.
    pub(crate) fn drift(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        self.slide_past(pos, half, delta, |p| self.walled(p, half))
    }

    fn slide_past(&self, pos: Vec2, half: Vec2, delta: Vec2, stops: impl Fn(Vec2) -> bool) -> Vec2 {
        // Avanços longos vão aos poucos, para não pular por cima de uma parede.
        let pieces = (delta.length() / (TILE / 2.0)).ceil().max(1.0);
        let piece = delta * (1.0 / pieces);
        (0..pieces as u32).fold(pos, |p, _| slide_piece(p, half, piece, &stops))
    }
}

fn slide_piece(pos: Vec2, half: Vec2, delta: Vec2, stops: &impl Fn(Vec2) -> bool) -> Vec2 {
    let mut p = pos;
    p.x += delta.x;
    if stops(p) {
        p.x = snap(pos.x, half.x, delta.x);
    }
    p.y += delta.y;
    if stops(p) {
        p.y = snap(pos.y, half.y, delta.y);
    }
    p
}

const STEPS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// O bloco que contém um ponto do mundo.
pub fn tile_of(p: Vec2) -> (i32, i32) {
    ((p.x / TILE).floor() as i32, (p.y / TILE).floor() as i32)
}

/// Encosta o corpo na borda do bloco em que ele já está. Vale para passos menores que um bloco.
fn snap(from: f32, half: f32, delta: f32) -> f32 {
    if delta > 0.0 {
        ((from + half - 0.001) / TILE).floor() * TILE + TILE - half
    } else {
        ((from - half + 0.001) / TILE).floor() * TILE + half
    }
}
