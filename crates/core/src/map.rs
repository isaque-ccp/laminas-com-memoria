use std::collections::VecDeque;

use crate::data::EnemyKind;
use crate::math::{Vec2, vec2};

/// Lado de um bloco, em pixels.
pub const TILE: f32 = 16.0;

/// O chão ou o obstáculo de um bloco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Grass,
    Path,
    Floor,
    Bridge,
    /// Portão da arena, sólido só durante a luta.
    Gate,
    Tree,
    Water,
    Wall,
    Roof,
    House,
    Door,
    Grave,
    Fence,
}

impl Tile {
    fn solid(self) -> bool {
        !matches!(
            self,
            Tile::Grass | Tile::Path | Tile::Floor | Tile::Bridge | Tile::Gate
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
    Arena,
    Spawn(EnemyKind),
}

impl Marker {
    /// Pessoas e objetos ocupam o bloco; lugares de nascer, não.
    fn solid(self) -> bool {
        !matches!(self, Marker::Start | Marker::Arena | Marker::Spawn(_))
    }

    /// Os lugares sem os quais uma partida não pode ser completada.
    pub const REQUIRED: [Marker; 11] = [
        Marker::Start,
        Marker::Smith,
        Marker::Villager(0),
        Marker::Villager(1),
        Marker::Campfire(0),
        Marker::Campfire(1),
        Marker::Campfire(2),
        Marker::Chest(0),
        Marker::Chest(1),
        Marker::Stone,
        Marker::Arena,
    ];
}

enum Cell {
    Tile(Tile),
    Marker(Marker),
}

fn cell(c: char) -> Option<Cell> {
    use Marker::*;
    Some(match c {
        '.' => Cell::Tile(Tile::Grass),
        ':' => Cell::Tile(Tile::Path),
        '_' => Cell::Tile(Tile::Floor),
        '=' => Cell::Tile(Tile::Bridge),
        '+' => Cell::Tile(Tile::Gate),
        'T' => Cell::Tile(Tile::Tree),
        '~' => Cell::Tile(Tile::Water),
        '#' => Cell::Tile(Tile::Wall),
        'H' => Cell::Tile(Tile::Roof),
        'h' => Cell::Tile(Tile::House),
        'd' => Cell::Tile(Tile::Door),
        'x' => Cell::Tile(Tile::Grave),
        'f' => Cell::Tile(Tile::Fence),
        '@' => Cell::Marker(Start),
        'S' => Cell::Marker(Smith),
        '1' => Cell::Marker(Villager(0)),
        '2' => Cell::Marker(Villager(1)),
        'A' => Cell::Marker(Campfire(0)),
        'B' => Cell::Marker(Campfire(1)),
        'C' => Cell::Marker(Campfire(2)),
        'a' => Cell::Marker(Chest(0)),
        'b' => Cell::Marker(Chest(1)),
        'P' => Cell::Marker(Stone),
        'O' => Cell::Marker(Arena),
        'D' => Cell::Marker(Spawn(EnemyKind::Duelist)),
        's' => Cell::Marker(Spawn(EnemyKind::Slime)),
        'w' => Cell::Marker(Spawn(EnemyKind::Wolf)),
        'e' => Cell::Marker(Spawn(EnemyKind::Skeleton)),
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
    arena: Vec<bool>,
    /// Se o portão da arena está fechado.
    pub(crate) locked: bool,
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

    fn build(w: usize, h: usize, tiles: Vec<Tile>, markers: Vec<(Marker, Vec2)>) -> Self {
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
            arena: vec![false; w * h],
            locked: false,
        };
        if let Some(center) = map.first(Marker::Arena) {
            map.locked = true;
            map.arena = map.flood(center);
            map.locked = false;
        }
        map
    }

    /// Os lugares obrigatórios que faltam ou que não podem ser alcançados a pé.
    pub fn problems(&self) -> Vec<String> {
        let Some(start) = self.first(Marker::Start) else {
            return vec!["falta o começo (@)".into()];
        };
        Marker::REQUIRED
            .into_iter()
            .filter_map(|m| match self.first(m) {
                None => Some(format!("falta {m:?}")),
                Some(at) => {
                    (!self.reachable(start, at)).then(|| format!("não há caminho até {m:?}"))
                }
            })
            .collect()
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h;
        inside.then(|| y as usize * self.w + x as usize)
    }

    /// Fora do mapa tudo é sólido.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.index(x, y)
            .is_none_or(|i| self.solid[i] || (self.locked && self.tiles[i] == Tile::Gate))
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

    pub fn locked(&self) -> bool {
        self.locked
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
        let (x, y) = tile_of(p);
        self.index(x, y).is_some_and(|i| self.arena[i])
    }

    /// Se dá para andar de um ponto ao outro. Um destino sólido vale se der para encostar nele.
    pub fn reachable(&self, from: Vec2, to: Vec2) -> bool {
        let seen = self.flood(from);
        let (x, y) = tile_of(to);
        let near = |(dx, dy)| self.index(x + dx, y + dy).is_some_and(|i| seen[i]);
        near((0, 0)) || (self.solid(x, y) && STEPS.into_iter().any(near))
    }

    /// Todos os blocos livres ligados a este.
    fn flood(&self, from: Vec2) -> Vec<bool> {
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
        let gap = to - from;
        let pieces = (gap.length() / (TILE / 2.0)).ceil().max(1.0);
        (0..=pieces as u32).all(|n| {
            let (x, y) = tile_of(from + gap * (n as f32 / pieces));
            !self.tile(x, y).opaque()
        })
    }

    fn blocked(&self, pos: Vec2, half: Vec2) -> bool {
        // Encostar na borda de um bloco não é entrar nele.
        const EDGE: f32 = 0.001;
        let first = |v: f32| ((v + EDGE) / TILE).floor() as i32;
        let last = |v: f32| ((v - EDGE) / TILE).floor() as i32;
        (first(pos.y - half.y)..=last(pos.y + half.y))
            .any(|y| (first(pos.x - half.x)..=last(pos.x + half.x)).any(|x| self.solid(x, y)))
    }

    /// Move um corpo de meia-medida `half`, um eixo por vez, encostando nas paredes.
    pub fn slide(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        // Avanços longos vão aos poucos, para não pular por cima de uma parede.
        let pieces = (delta.length() / (TILE / 2.0)).ceil().max(1.0);
        let piece = delta * (1.0 / pieces);
        (0..pieces as u32).fold(pos, |p, _| self.slide_piece(p, half, piece))
    }

    fn slide_piece(&self, pos: Vec2, half: Vec2, delta: Vec2) -> Vec2 {
        let mut p = pos;
        p.x += delta.x;
        if self.blocked(p, half) {
            p.x = snap(pos.x, half.x, delta.x);
        }
        p.y += delta.y;
        if self.blocked(p, half) {
            p.y = snap(pos.y, half.y, delta.y);
        }
        p
    }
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
