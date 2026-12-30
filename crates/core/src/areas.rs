//! As áreas até Bragar: o nível de cada uma, por onde se passa e o sorteio do mapa.

use crate::data::EnemyKind;
use crate::lands::Place;
use crate::map::{Map, Marker, Tile, TILE};
use crate::math::vec2;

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
            // Até a entrega 3, o Capitão dos Ossos é o mini chefe daqui, e não aparece nas Ruínas de Fora.
            Place::Heart => &[Marker::Den(0), Marker::Champion(EnemyKind::Skeleton)],
            Place::Outskirts => &[Marker::Stone, Marker::Shrine(1)],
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

/// Os lugares importantes, desenhados à mão, que o sorteio espalha pelas áreas.
#[derive(Clone, Debug, Default)]
pub struct Pieces {}

impl Pieces {
    /// Lê `data/pieces.txt`.
    pub fn parse(_text: &str) -> Result<Self, String> {
        Ok(Pieces {})
    }

    /// Sorteia o mapa de uma área. A mesma semente dá sempre o mesmo mapa.
    ///
    /// Provisório: um corredor com tudo que a área precisa ter, até o sorteio de verdade chegar.
    pub fn draw(&self, place: Place, seed: u64) -> Map {
        let must = place.must();
        let (w, h) = (must.len() * 12 + 12, 24);
        let mut tiles: Vec<_> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                if edge { Tile::Tree } else if y == 12 { Tile::Path } else { Tile::Grass }
            })
            .collect();
        let mut markers = Vec::new();
        for (n, marker) in must.into_iter().enumerate() {
            let (x, y) = (n * 12 + 6, 10);
            markers.push((marker, vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE));
            if place == Place::Heart && marker == Marker::Exit(Place::Outskirts) {
                tiles[y * w + x] = Tile::Veil(Place::Outskirts);
            }
        }
        let mut map = Map::build(w, h, tiles, markers);
        map.place = place;
        map.seed = seed;
        map
    }
}
