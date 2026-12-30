//! Os lugares do jogo. Cada um tem um mapa próprio, e as portas levam de um ao outro.

use serde::{Deserialize, Serialize};

use crate::areas::Pieces;
use crate::data::EnemyKind;
use crate::loot::Drop;
use crate::map::{Map, Marker, TILE, tile_of};
use crate::math::{Rng, Vec2, vec2};
use crate::seen::Seen;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// A vila do ferreiro, com a praça dos portais.
    #[default]
    Village,
    /// O Jardim Carmesim, o Bosque Rubro e a porta do Palácio.
    Crimson,
    /// O Pântano de Murasaki.
    Swamp,
    /// A Fortaleza da Forja, o castelo de Bragar.
    Forge,
    /// O Palácio Carmesim, o castelo de Akane.
    Palace,
    /// O Ninho de Escamas, o castelo de Murasaki.
    Nest,
    /// As áreas de mapa sorteado, do nível 1 ao 9: Beira da Mata.
    #[serde(alias = "Forest")]
    Edge,
    /// Mata Fechada.
    Thicket,
    /// Campina dos Uivos, opcional.
    Howling,
    /// Bosque do Santuário.
    Grove,
    /// Coração da Floresta, com o mini chefe.
    Heart,
    /// Ruínas de Fora.
    #[serde(alias = "Ruins")]
    Outskirts,
    /// Cemitério, opcional.
    Graveyard,
    /// Estrada da Forja.
    Road,
    /// Fundição Velha, opcional.
    Foundry,
}

/// Os três reinos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Realm {
    Forge,
    Blood,
    Venom,
}

impl Realm {
    pub fn level(self) -> u32 {
        [10, 20, 30][self as usize]
    }

    pub const ALL: [Realm; 3] = [Realm::Forge, Realm::Blood, Realm::Venom];
}

impl Place {
    pub const FIXED: [Place; 6] = [
        Place::Village, Place::Crimson, Place::Swamp, Place::Forge, Place::Palace, Place::Nest,
    ];

    pub const ALL: [Place; 15] = [
        Place::Village, Place::Crimson, Place::Swamp, Place::Forge, Place::Palace, Place::Nest,
        Place::Edge, Place::Thicket, Place::Howling, Place::Grove, Place::Heart,
        Place::Outskirts, Place::Graveyard, Place::Road, Place::Foundry,
    ];

    /// Os mundos, na ordem em que se jogam. Cada um tem um portal na praça da vila.
    pub const WORLDS: [Place; 4] = [Place::Edge, Place::Outskirts, Place::Crimson, Place::Swamp];

    /// O arquivo do mapa, em `data/`.
    pub fn file(self) -> &'static str {
        match self {
            Place::Village => "village.txt",
            Place::Crimson => "crimson.txt",
            Place::Swamp => "swamp.txt",
            Place::Forge => "forge.txt",
            Place::Palace => "palace.txt",
            Place::Nest => "nest.txt",
            _ => "pieces.txt",
        }
    }

    /// Para onde se sai: de um castelo para o mundo dele, e de um mundo para a vila.
    pub fn outside(self) -> Place {
        match self {
            Place::Forge => Place::Road,
            Place::Palace => Place::Crimson,
            Place::Nest => Place::Swamp,
            _ => Place::Village,
        }
    }

    /// O mundo a que este lugar pertence, identificado pelo destino do portal da vila.
    pub fn world(self) -> Place {
        match self {
            Place::Edge | Place::Thicket | Place::Howling | Place::Grove | Place::Heart => Place::Edge,
            Place::Outskirts | Place::Graveyard | Place::Road | Place::Foundry | Place::Forge => Place::Outskirts,
            Place::Palace | Place::Nest => self.outside(),
            _ => self,
        }
    }

    /// O chefe que precisa cair para o portal deste mundo se abrir.
    pub fn warden(self) -> Option<EnemyKind> {
        match self {
            Place::Outskirts => Some(EnemyKind::Skeleton),
            Place::Crimson => Some(EnemyKind::Bragar),
            Place::Swamp => Some(EnemyKind::Akane),
            _ => None,
        }
    }

    /// Os níveis para os quais um mundo foi feito.
    pub fn levels(self) -> Option<(u32, u32)> {
        match self {
            Place::Edge => Some((1, 5)),
            Place::Outskirts => Some((6, 10)),
            Place::Crimson => Some((11, 20)),
            Place::Swamp => Some((21, 30)),
            _ => None,
        }
    }

    /// O castelo onde este chefe espera.
    pub fn of_boss(boss: EnemyKind) -> Option<Place> {
        match boss {
            EnemyKind::Bragar => Some(Place::Forge),
            EnemyKind::Akane => Some(Place::Palace),
            EnemyKind::Murasaki => Some(Place::Nest),
            _ => None,
        }
    }

    /// Se é o castelo de um chefe. Entrar em um acende a fogueira da entrada.
    pub fn castle(self) -> bool {
        matches!(self, Place::Nest | Place::Forge | Place::Palace)
    }

    /// De que reino é este lugar.
    pub fn realm(self) -> Option<Realm> {
        match self {
            Place::Village | Place::Edge | Place::Thicket | Place::Howling | Place::Grove | Place::Heart => None,
            Place::Outskirts | Place::Graveyard | Place::Road | Place::Foundry | Place::Forge => Some(Realm::Forge),
            Place::Crimson | Place::Palace => Some(Realm::Blood),
            Place::Swamp | Place::Nest => Some(Realm::Venom),
        }
    }
}

/// Um mapa com o que o jogador já viu.
#[derive(Clone, Debug)]
pub(crate) struct Land {
    pub(crate) map: Map,
    pub(crate) seen: Seen,
}

impl Land {
    fn new(mut map: Map, place: Place) -> Self {
        map.place = place;
        Land {
            seen: Seen::new(&map),
            map,
        }
    }
}

/// O chão pode guardar peças mesmo antes do próximo sorteio do mapa.
#[derive(Clone, Debug)]
pub struct Lands {
    maps: Vec<Option<Land>>,
    pub(crate) drops: [Vec<Drop>; Place::ALL.len()],
    pieces: Option<Pieces>,
}

impl From<Map> for Lands {
    fn from(map: Map) -> Self {
        Self::fixed([(Place::Village, map)])
    }
}

impl From<[Map; Place::ALL.len()]> for Lands {
    fn from(maps: [Map; Place::ALL.len()]) -> Self {
        Self::fixed(Place::ALL.into_iter().zip(maps))
    }
}

impl Lands {
    fn fixed(maps: impl IntoIterator<Item = (Place, Map)>) -> Self {
        let mut lands = Lands {
            maps: vec![None; Place::ALL.len()],
            drops: Default::default(),
            pieces: None,
        };
        for (place, map) in maps {
            lands.maps[place as usize] = Some(Land::new(map, place));
        }
        lands
    }

    pub fn new(fixed: Vec<(Place, Map)>, pieces: Pieces) -> Self {
        let mut lands = Self::fixed(fixed);
        lands.pieces = Some(pieces);
        lands
    }

    pub(crate) fn get(&self, place: Place) -> Option<&Land> {
        self.maps[place as usize].as_ref()
    }

    pub(crate) fn get_mut(&mut self, place: Place) -> Option<&mut Land> {
        self.maps[place as usize].as_mut()
    }

    pub(crate) fn redraw(&mut self) {
        if self.pieces.is_some() {
            for place in Place::AREAS {
                self.maps[place as usize] = None;
                self.drops[place as usize].retain(|drop| drop.kept);
            }
        }
    }

    pub(crate) fn prepare(&mut self, place: Place, charts: &mut Rng) {
        let (Some(pieces), Some([entry, _])) = (&self.pieces, place.fires()) else { return };
        let slot = &mut self.maps[place as usize];
        if slot.is_some() { return }
        let map = pieces.draw(place, charts.next_seed());
        let drops = &mut self.drops[place as usize];
        if !drops.is_empty() {
            let fire = map.first(Marker::Campfire(entry)).expect("fogueira da entrada");
            let bed = fire + vec2(0.0, TILE);
            let ground = map.flood(bed);
            let mut free: Vec<_> = ground.iter().enumerate().filter(|(_, open)| **open)
                .map(|(i, _)| vec2((i % map.w) as f32 + 0.5, (i / map.w) as f32 + 0.5) * TILE)
                .filter(|at| map.exit_at(*at).is_none() && (*at - fire).length() <= 3.0 * TILE)
                .collect();
            free.sort_by(|a, b| (*a - fire).length().total_cmp(&(*b - fire).length()));
            for (drop, pos) in drops.iter_mut().zip(free.into_iter().cycle()) {
                drop.pos = pos;
            }
        }
        *slot = Some(Land::new(map, place));
    }

    /// O mapa de um lugar.
    pub fn map(&self, place: Place) -> Option<&Map> {
        self.get(place).map(|land| &land.map)
    }

    /// Em que lugar fica esta fogueira.
    pub(crate) fn of_fire(&self, n: u8) -> Option<Place> {
        if self.pieces.is_some()
            && let Some(area) = Place::AREAS.into_iter().find(|p| p.fires().unwrap().contains(&n))
        {
            return Some(area);
        }
        let has = |place: &Place| {
            let map = self.map(*place);
            map.is_some_and(|map| map.first(Marker::Campfire(n)).is_some())
        };
        Place::ALL.into_iter().find(has)
    }

    /// Portas sem volta, lugares sem caminho e fogueiras repetidas.
    pub fn problems(&self) -> Vec<String> {
        let mut found = Vec::new();
        for (place, marker) in Marker::REQUIRED {
            if self
                .map(place)
                .is_none_or(|map| map.first(marker).is_none())
            {
                found.push(format!("{place:?}: falta {marker:?}"));
            }
        }
        for place in Place::ALL {
            let Some(map) = self.map(place) else { continue };
            let mut open = map.clone();
            open.open_all();
            let start = open.origin();
            for (marker, at) in map.markers() {
                if matches!(marker, Marker::Spawn(_)) {
                    continue;
                }
                if !open.reachable(start, *at) {
                    found.push(format!("{place:?}: não há caminho até {marker:?}"));
                }
                if let Marker::Exit(to) = marker {
                    if self.pieces.is_some() && to.doors().contains(&place) {
                        continue;
                    }
                    let back = self.map(*to).and_then(|map| {
                        let mut map = map.clone();
                        map.open_all();
                        arrival(&map, place)
                    });
                    if back.is_none() {
                        found.push(format!("{to:?}: falta a porta que volta para {place:?}"));
                    }
                }
                if let Marker::Campfire(n) = marker
                    && self.of_fire(*n) != Some(place)
                {
                    found.push(format!("a fogueira {n} existe em dois lugares"));
                }
                if let Marker::Champion(kind) = marker
                    && map.den_near(*at).is_none()
                {
                    found.push(format!("{place:?}: {kind:?} não tem o que guardar"));
                }
            }
            for (marker, boss) in Marker::ARENAS {
                if Some(place) == Place::of_boss(boss) && map.first(marker).is_none() {
                    found.push(format!("{place:?}: falta {marker:?}"));
                }
            }
            if place.castle() && castle_fire(map).is_none() {
                found.push(format!("{place:?}: falta a fogueira da entrada"));
            }
        }
        found
    }
}

/// A fogueira que se acende ao entrar em um castelo: a mais próxima da porta.
pub(crate) fn castle_fire(map: &Map) -> Option<u8> {
    let door = map.origin();
    let fires = map
        .markers()
        .iter()
        .filter_map(|(marker, at)| match marker {
            Marker::Campfire(n) => Some((*n, (*at - door).length())),
            _ => None,
        });
    fires.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, _)| n)
}

/// Onde aparece quem chega de `from`: um passo depois da porta, e nunca em cima dela. Devolve
/// também para que lado a porta deixa a pessoa olhando.
pub(crate) fn arrival(map: &Map, from: Place) -> Option<(Vec2, Vec2)> {
    let doors = map.find(Marker::Exit(from));
    let door = *doors.get(doors.len() / 2)?;
    let ways = [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)];
    let free = |at: Vec2| !map.solid_at(at) && doors.iter().all(|d| tile_of(*d) != tile_of(at));
    ways.into_iter()
        .map(|(x, y)| vec2(x, y))
        .find(|way| free(door + *way * TILE))
        .map(|way| (door + way * TILE, way))
}
