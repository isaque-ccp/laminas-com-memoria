//! O que a Forja percorre: cada espada, e depois cada tipo de amuleto.

use std::cmp::Reverse;

use laminas_core::gear::Gear;
use laminas_core::player::Player;
use laminas_core::workshop::{Item, Piece, Upgrade, promotion_chance};
use macroquad::math::Rect;

/// A metade esquerda, onde a ficha da espada é desenhada.
pub const SHEET: Rect = Rect {
    x: 4.0,
    y: 13.0,
    w: 149.0,
    h: 132.0,
};
pub const HINT: &str = "← → peça   ↑ ↓ ação   X favorito   E confirmar   Esc sair";
/// O que diz cada linha da Forja, menos a da Fortuna, que tem números.
pub const NOTES: [&str; 4] = [
    "Armas até raras. Protegidas sempre ficam.",
    "Melhora a peça escolhida e mantém o domínio.",
    "Só cria armas que você já encontrou.",
    "Ouça o que o ferreiro tem a dizer.",
];

/// A Fortuna de agora e para que ela serve.
pub fn fortune_note(fortune: u32, chance: u32) -> String {
    let chance = chance as f32 / 100.0;
    format!("Fortuna {fortune}: {chance:.1}% de cada prêmio subir um grau")
}

/// O que diz a linha escolhida.
pub fn note(row: usize, fortune: u32) -> String {
    match row {
        0 => NOTES[0].into(),
        1 => fortune_note(fortune, promotion_chance(fortune)),
        _ => NOTES[row - 1].into(),
    }
}

/// As espadas, arma por arma e da melhor à pior, e depois um amuleto de cada tipo.
pub fn pieces(p: &Player) -> Vec<Upgrade> {
    let mut all = Vec::new();
    for &sword in &p.owned {
        let mut mine: Vec<&Gear> = p.gear().iter().filter(|g| g.sword() == Some(sword)).collect();
        mine.sort_by_key(|g| (Reverse(g.rarity), g.id));
        all.extend(mine.into_iter().map(|g| Upgrade::Gear(g.id)));
    }
    for item in p.collection() {
        if let Item::Amulet(kind) = item {
            all.push(Upgrade::Charm(kind));
        }
    }
    all
}

/// Onde pôr o cursor depois que a lista mudou: na mesma peça, na seguinte ou na anterior.
pub fn follow(old: &[Upgrade], index: usize, new: &[Upgrade]) -> usize {
    let index = index.min(old.len());
    let (before, after) = old.split_at(index);
    after
        .iter()
        .chain(before.iter().rev())
        .find_map(|t| new.iter().position(|n| n == t))
        .unwrap_or(0)
}

/// A linha de baixo da ficha: por onde se anda, e como está a peça.
pub fn footer(p: &Player, gear: &Gear, index: usize, len: usize) -> String {
    let held = p.in_hand(gear.id);
    let used = gear.sword().and_then(|s| p.gear_of(s)).is_some_and(|g| g.id == gear.id);
    let state = if p.favorite(Piece::Gear(gear.id)) {
        "Favorita"
    } else if held {
        "Na mão"
    } else if used {
        "Última usada"
    } else {
        "Guardada"
    };
    format!("← {}/{len} →   {state}", index + 1)
}

#[cfg(test)]
mod tests {
    use laminas_core::blades::Blade;
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::gear::{Effect, Gear};
    use laminas_core::loot::Rarity;
    use laminas_core::workshop::Upgrade;
    use laminas_core::world::World;

    use super::*;
    use crate::spoils::{Card, Tone, layout, row_width};

    #[test]
    fn the_nearest_piece_is_the_next_one_or_the_one_before() {
        let [a, b, c, d] = [1, 2, 3, 4].map(Upgrade::Gear);
        assert_eq!(follow(&[a, b, c, d], 1, &[a, b, d]), 1);
        assert_eq!(follow(&[a, b, c, d], 2, &[a, b, d]), 2);
        assert_eq!(follow(&[a, b, c, d], 3, &[a, b]), 1);
        assert_eq!(follow(&[a], 0, &[]), 0);
    }

    #[test]
    fn every_label_fits() {
        let font = crate::font::for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        let mut world = World::arena(data.clone(), ClassId::Ronin, SwordId::VentoRaso, 1);
        for id in SwordId::ALL {
            let blade = Blade {
                id,
                rarity: Rarity::Celestial,
            };
            world.collect_blade(blade, &mut Vec::new());
        }
        for text in NOTES.into_iter().chain([HINT]) {
            assert!(font.width(text) <= 316, "{text}");
        }
        let line = format!("+25!   {}", fortune_note(9999, 4000));
        assert!(font.width(&line) <= 316, "{line}");
        let max = (SHEET.w - 8.0) as u32;
        for gear in world.player.gear() {
            let foot = footer(&world.player, gear, 1999, 2000);
            assert!(font.width(&foot) <= max, "{foot}");
            for &effect in Effect::of(gear.item) {
                let mut gear: Gear = gear.clone();
                gear.effect = Some(effect);
                let lines = [foot.as_str()];
                let card = Card {
                    gear: &gear,
                    against: None,
                    new: false,
                    footer: &lines,
                    progress: None,
                };
                let (rows, height) = layout(&card, &data, &font, SHEET);
                assert!(height <= SHEET.h, "{effect:?}: {height}");
                // Na Forja o texto do efeito sempre cabe.
                assert!(rows.iter().any(|r| r.tone == Tone::Detail), "{effect:?}");
                for row in &rows {
                    assert!(row_width(&font, row) <= max, "{}", row.text);
                }
            }
        }
        // Sem amuletos, só as espadas.
        assert_eq!(pieces(&world.player).len(), world.player.gear().len());
    }
}
