//! Os lugares do jogo. Cada um tem um mapa próprio, e as portas levam de um ao outro.

use serde::{Deserialize, Serialize};

use crate::data::EnemyKind;
use crate::loot::Drop;
use crate::map::{Map, Marker, TILE, tile_of};
use crate::math::{Vec2, vec2};
use crate::seen::Seen;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// A vila do ferreiro, com a praça dos portais.
    #[default]
    Village,
    /// A mata e a Campina dos Uivos.
    Forest,
    /// As ruínas, o cemitério e a porta da Fortaleza.
    Ruins,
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
    pub const ALL: [Place; 8] = [
        Place::Village,
        Place::Forest,
        Place::Ruins,
        Place::Crimson,
        Place::Swamp,
        Place::Forge,
        Place::Palace,
        Place::Nest,
    ];

    /// Os mundos, na ordem em que se jogam. Cada um tem um portal na praça da vila.
    pub const WORLDS: [Place; 4] = [Place::Forest, Place::Ruins, Place::Crimson, Place::Swamp];

    /// O arquivo do mapa, em `data/`.
    pub fn file(self) -> &'static str {
        match self {
            Place::Village => "village.txt",
            Place::Forest => "forest.txt",
            Place::Ruins => "ruins.txt",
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
            Place::Forge => Place::Ruins,
            Place::Palace => Place::Crimson,
            Place::Nest => Place::Swamp,
            _ => Place::Village,
        }
    }

    /// O mundo a que este lugar pertence: o de um castelo é o de fora dele.
    pub fn world(self) -> Place {
        if self.castle() { self.outside() } else { self }
    }

    /// O chefe que precisa cair para o portal deste mundo se abrir.
    pub fn warden(self) -> Option<EnemyKind> {
        match self {
            Place::Crimson => Some(EnemyKind::Bragar),
            Place::Swamp => Some(EnemyKind::Akane),
            _ => None,
        }
    }

    /// Os níveis para os quais um mundo foi feito.
    pub fn levels(self) -> Option<(u32, u32)> {
        match self {
            Place::Forest => Some((1, 5)),
            Place::Ruins => Some((5, 10)),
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
            Place::Village | Place::Forest => None,
            Place::Edge | Place::Thicket | Place::Howling | Place::Grove | Place::Heart => None,
            Place::Outskirts | Place::Graveyard | Place::Road | Place::Foundry => Some(Realm::Forge),
            Place::Ruins | Place::Forge => Some(Realm::Forge),
            Place::Crimson | Place::Palace => Some(Realm::Blood),
            Place::Swamp | Place::Nest => Some(Realm::Venom),
        }
    }
}

/// Um lugar com o que o jogador já viu e deixou no chão dele.
#[derive(Clone, Debug)]
pub(crate) struct Land {
    pub(crate) map: Map,
    pub(crate) seen: Seen,
    pub(crate) drops: Vec<Drop>,
}

impl Land {
    fn new(mut map: Map, place: Place) -> Self {
        map.place = place;
        Land {
            seen: Seen::new(&map),
            map,
            drops: Vec::new(),
        }
    }
}

/// Os mapas de uma partida, na ordem de `Place::ALL`.
#[derive(Clone, Debug)]
pub struct Lands(pub(crate) Vec<Land>);

/// Um mundo de um mapa só.
impl From<Map> for Lands {
    fn from(map: Map) -> Self {
        Lands(vec![Land::new(map, Place::Village)])
    }
}

impl From<[Map; 8]> for Lands {
    fn from(maps: [Map; 8]) -> Self {
        let named = maps.into_iter().zip(Place::ALL);
        Lands(named.map(|(map, place)| Land::new(map, place)).collect())
    }
}

impl Lands {
    pub(crate) fn get(&self, place: Place) -> Option<&Land> {
        self.0.get(place as usize)
    }

    /// O mapa de um lugar.
    pub fn map(&self, place: Place) -> Option<&Map> {
        self.get(place).map(|land| &land.map)
    }

    /// Em que lugar fica esta fogueira.
    pub(crate) fn of_fire(&self, n: u8) -> Option<Place> {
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
