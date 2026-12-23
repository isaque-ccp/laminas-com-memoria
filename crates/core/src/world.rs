use crate::data::{ClassId, GameData, SwordId};
use crate::input::Input;
use crate::map::Map;
use crate::player::Player;

/// O que aconteceu em um passo, para a tela e o som reagirem.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Dodged,
}

/// Todo o estado de uma partida.
#[derive(Clone, Debug)]
pub struct World {
    pub data: GameData,
    pub map: Map,
    pub player: Player,
}

impl World {
    /// Sala de treino de 20×11 blocos, do tamanho da tela.
    pub fn arena(data: GameData, class: ClassId, _sword: SwordId, _seed: u64) -> Self {
        let map = Map::room(20, 11);
        let player = Player::new(map.center(), class, data.class(class).base_hp);
        World { data, map, player }
    }

    /// Avança 1/60 de segundo.
    pub fn step(&mut self, input: &Input) -> Vec<Event> {
        self.player.step(input, &self.map);
        Vec::new()
    }
}
