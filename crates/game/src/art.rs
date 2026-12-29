//! Que quadro de cada folha desenha o quê.

use laminas_core::data::{ClassId, SwordId};
use laminas_core::lands::Realm;
use laminas_core::modifier::ModId;
use laminas_core::skill::SkillId;

/// A linha da classe em `player.png`, contada em blocos de 48 quadros.
pub fn player_row(class: ClassId) -> u32 {
    class as u32
}

/// A coluna do retrato em `portraits.png`.
pub fn portrait_column(class: ClassId) -> u32 {
    player_row(class)
}

/// O quadro da arma em `swords.png`. Cada arma do viajante tem quatro, conforme o reino em que a peça
/// nasceu: a do ferreiro, a da Forja, a do Sangue e a do Veneno.
pub fn sword_frame(id: SwordId, origin: Option<Realm>) -> u32 {
    let first = SwordId::DuasIrmas as u32;
    let id = id as u32;
    if id < first {
        return id;
    }
    first + (id - first) * 4 + origin.map_or(0, |realm| realm as u32 + 1)
}

/// Quanto o meio do desenho fica antes do meio do quadro, em pixels do jogo. As armas curtas começam na
/// mão, como as outras, e sobra quadro na frente delas.
pub fn sword_lead(frame: u32) -> f32 {
    let of = |id: SwordId| (0..4).any(|n| frame == sword_frame(id, None) + n);
    if of(SwordId::MaosVazias) {
        9.0
    } else if of(SwordId::FimDeTarde) {
        8.0
    } else if of(SwordId::DuasIrmas) {
        5.0
    } else {
        0.0
    }
}

/// A linha da arma nas folhas de rastros, `slash.png` e `thrust.png`, que só têm as antigas.
pub fn trail_row(id: SwordId) -> u32 {
    let stand_in = match id {
        SwordId::DuasIrmas => SwordId::Agulha,
        SwordId::FimDeTarde => SwordId::LancaDoPortao,
        SwordId::VelaDeOsso => SwordId::Aticador,
        SwordId::CaminhoLongo => SwordId::HasteCarmesim,
        SwordId::MaosVazias => SwordId::VentoRaso,
        old => old,
    };
    stand_in as u32
}

/// O ícone de uma skill.
pub fn skill_frame(id: SkillId) -> u32 {
    id as u32
}

/// O ícone de um modificador. Na folha, eles vêm depois das skills.
pub fn mod_frame(id: ModId) -> u32 {
    SkillId::ALL.len() as u32 + id as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::{Sheet, load_images};

    #[test]
    fn everything_has_a_frame_inside_its_sheet() {
        let (images, warnings) = load_images(&crate::root().join("assets/sprites"));
        assert!(warnings.is_empty(), "{warnings:?}");
        let frames = |sheet: Sheet, w: u16, h: u16| {
            let image = &images[sheet as usize];
            u32::from(image.width / w) * u32::from(image.height / h)
        };
        for class in ClassId::ALL {
            assert!((player_row(class) + 1) * 48 <= frames(Sheet::Player, 64, 64));
            assert!(portrait_column(class) < frames(Sheet::Portraits, 192, 112));
        }
        for id in SwordId::ALL {
            for origin in [None].into_iter().chain(Realm::ALL.map(Some)) {
                assert!(sword_frame(id, origin) < frames(Sheet::Swords, 80, 32), "{id:?}");
            }
            // Seis quadros por linha no corte e quatro na estocada.
            assert!((trail_row(id) + 1) * 6 <= frames(Sheet::Slash, 96, 96), "{id:?}");
            assert!((trail_row(id) + 1) * 4 <= frames(Sheet::Thrust, 96, 96), "{id:?}");
        }
        let icons = frames(Sheet::Skills, 32, 32);
        assert!(SkillId::ALL.into_iter().all(|id| skill_frame(id) < icons));
        assert!(ModId::ALL.into_iter().all(|id| mod_frame(id) < icons));
    }
}
