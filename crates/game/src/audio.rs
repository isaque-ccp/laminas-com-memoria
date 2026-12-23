use std::path::Path;

use laminas_core::player::Move;
use laminas_core::world::Event;
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    Swing,
    Hit,
    Block,
    Dodge,
    Hurt,
    LevelUp,
    SwordFound,
}

impl Sfx {
    /// Os arquivos, na ordem de `Sfx`.
    const FILES: [&str; 7] = [
        "swing.wav",
        "hit.wav",
        "block.wav",
        "dodge.wav",
        "hurt.wav",
        "level_up.wav",
        "sword_found.wav",
    ];
}

pub fn sound_for(event: &Event) -> Option<Sfx> {
    Some(match event {
        // A Roseira não corta ao começar; o som dela vem dos contra-ataques.
        Event::Swung(Move::Technique(_) | Move::Light(_) | Move::Heavy) => Sfx::Swing,
        Event::Swung(Move::Counter | Move::Transition) => Sfx::Swing,
        Event::Hit { .. } | Event::Quake { .. } => Sfx::Hit,
        Event::Blocked | Event::Parried | Event::EnemyBlocked { .. } | Event::ArenaLocked => {
            Sfx::Block
        }
        Event::Dodged => Sfx::Dodge,
        Event::PlayerHurt { .. } => Sfx::Hurt,
        Event::LevelUp(_) | Event::SwordLevel { .. } | Event::Rested => Sfx::LevelUp,
        Event::SwordFound(_) => Sfx::SwordFound,
        _ => return None,
    })
}

/// Os sons carregados. Um que falhe fica mudo, e o jogo segue.
pub struct Audio {
    sounds: Vec<Option<Sound>>,
}

impl Audio {
    pub async fn load(dir: &Path) -> (Self, Vec<String>) {
        let (mut sounds, mut warnings) = (Vec::new(), Vec::new());
        for file in Sfx::FILES {
            let sound = match std::fs::read(dir.join(file)) {
                Ok(bytes) => load_sound_from_bytes(&bytes)
                    .await
                    .map_err(|e| e.to_string()),
                Err(e) => Err(e.to_string()),
            };
            sounds.push(
                sound
                    .map_err(|e| warnings.push(format!("{file}: {e}")))
                    .ok(),
            );
        }
        (Audio { sounds }, warnings)
    }

    /// `volume` vai de 0 a 10.
    pub fn play(&self, sfx: Sfx, volume: u8) {
        if let (Some(sound), 1..) = (&self.sounds[sfx as usize], volume) {
            let params = PlaySoundParams {
                looped: false,
                volume: (f32::from(volume) / 10.0).powi(2),
            };
            play_sound(sound, params);
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::SwordId;
    use laminas_core::math::Vec2;

    use super::*;

    #[test]
    fn the_seven_moments_have_their_sound_and_file() {
        let pos = Vec2::ZERO;
        let hit = Event::Hit {
            id: 0,
            pos,
            amount: 1,
            heavy: false,
            crit: false,
        };
        let moments = [
            (Event::Swung(Move::Light(1)), Sfx::Swing),
            (hit, Sfx::Hit),
            (Event::Blocked, Sfx::Block),
            (Event::Dodged, Sfx::Dodge),
            (Event::PlayerHurt { amount: 1 }, Sfx::Hurt),
            (Event::LevelUp(2), Sfx::LevelUp),
            (Event::SwordFound(SwordId::Agulha), Sfx::SwordFound),
        ];
        for (event, sfx) in moments {
            assert_eq!(sound_for(&event), Some(sfx), "{event:?}");
            let file = Sfx::FILES[sfx as usize];
            assert!(
                crate::root().join("assets/sounds").join(file).exists(),
                "{file}"
            );
        }
    }
}
