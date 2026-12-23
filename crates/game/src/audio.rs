use std::path::Path;

use laminas_core::data::SwordId;
use laminas_core::player::Move;
use laminas_core::technique::TechniqueId;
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
    /// O golpe de cada espada; o da Vento Raso é o `Swing`.
    SwingStone,
    SwingNeedle,
    SwingMoon,
    SwingThorn,
    SwingOath,
    Charge,
    Ready,
    Burst,
    Rise,
    Shatter,
    Roots,
    /// Esquiva perfeita, golpe final, ataque especial e crescente devolvido.
    Perfect,
    Finish,
    Trick,
    Return,
}

impl Sfx {
    /// Os arquivos, na ordem de `Sfx`.
    const FILES: [&str; 22] = [
        "swing.wav",
        "hit.wav",
        "block.wav",
        "dodge.wav",
        "hurt.wav",
        "level_up.wav",
        "sword_found.wav",
        "swing_stone.wav",
        "swing_needle.wav",
        "swing_moon.wav",
        "swing_thorn.wav",
        "swing_oath.wav",
        "charge.wav",
        "ready.wav",
        "burst.wav",
        "rise.wav",
        "shatter.wav",
        "roots.wav",
        "perfect.wav",
        "finish.wav",
        "trick.wav",
        "return.wav",
    ];

    fn swing(sword: SwordId) -> Sfx {
        match sword {
            SwordId::VentoRaso => Sfx::Swing,
            SwordId::QuebraMuro => Sfx::SwingStone,
            SwordId::Agulha => Sfx::SwingNeedle,
            SwordId::LuaPartida => Sfx::SwingMoon,
            SwordId::EspinhoDaRainha => Sfx::SwingThorn,
            SwordId::Juramento => Sfx::SwingOath,
        }
    }
}

/// O som de um acontecimento, com `sword` na mão.
pub fn sound_for(event: &Event, sword: Option<SwordId>) -> Option<Sfx> {
    Some(match event {
        // O Tremor soa pelo muro que ergue; as outras técnicas, pela espada de onde vieram.
        Event::Swung(Move::Technique(TechniqueId::Tremor)) => return None,
        Event::Swung(Move::Technique(id)) => Sfx::swing(id.sword()),
        Event::Swung(_) => Sfx::swing(sword?),
        Event::PerfectDodge { .. } => Sfx::Perfect,
        Event::Finished { .. } => Sfx::Finish,
        Event::Trick { .. } => Sfx::Trick,
        Event::Returned { .. } => Sfx::Return,
        Event::Landed { .. } | Event::ShotBroken { .. } => Sfx::Hit,
        Event::Charged(_) => Sfx::Charge,
        Event::SoulReady(_) => Sfx::Ready,
        Event::Burst { .. } => Sfx::Burst,
        Event::RampartRaised { .. } => Sfx::Rise,
        Event::RampartBroken { .. } | Event::Smashed { .. } => Sfx::Shatter,
        Event::Rooted { .. } | Event::Technique(TechniqueId::Roseira) => Sfx::Roots,
        Event::Endured { .. } => Sfx::Hurt,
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
    use laminas_core::math::Vec2;

    use super::*;

    #[test]
    fn every_moment_has_its_sound_and_file() {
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
            (Event::Charged(2), Sfx::Charge),
            (Event::RampartRaised { pos }, Sfx::Rise),
            (Event::Smashed { pos }, Sfx::Shatter),
            (Event::PerfectDodge { pos }, Sfx::Perfect),
            (Event::Returned { pos }, Sfx::Return),
        ];
        for (event, sfx) in moments {
            let sword = Some(SwordId::VentoRaso);
            assert_eq!(sound_for(&event, sword), Some(sfx), "{event:?}");
        }
        for file in Sfx::FILES {
            assert!(
                crate::root().join("assets/sounds").join(file).exists(),
                "{file}"
            );
        }
    }

    #[test]
    fn each_sword_swings_with_its_own_sound() {
        let swing = Event::Swung(Move::Light(1));
        let sounds = SwordId::ALL.map(|id| sound_for(&swing, Some(id)).unwrap());
        for (i, sound) in sounds.iter().enumerate() {
            assert!(!sounds[..i].contains(sound), "{sound:?} se repete");
        }
    }
}
