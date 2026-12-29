//! O nome das armas do viajante, que dizem em que reino a peça nasceu.

use laminas_core::data::{GameData, SwordId};
use laminas_core::gear::{AffixKind, Gear, Slot};
use laminas_core::lands::Realm;
use laminas_core::workshop::Item;
use macroquad::prelude::Color;

use crate::font::Font;
use crate::menus::realm_color;
use crate::spoils::name_of;

/// O que o nome de uma peça nascida neste reino ganha no fim.
pub fn suffix(realm: Realm) -> &'static str {
    match realm {
        Realm::Forge => " da Forja",
        Realm::Blood => " do Jardim",
        Realm::Venom => " do Pântano",
    }
}

/// O nome de uma peça. `origin` é o reino em que ela nasceu, que só as armas do viajante têm.
pub fn piece_name(item: Item, origin: Option<Realm>, data: &GameData) -> String {
    let name = name_of(item, data);
    match (item, origin) {
        (Item::Weapon(id), Some(realm)) if id.traveler() => format!("{name}{}", suffix(realm)),
        _ => name.to_string(),
    }
}

/// O nome de uma peça, contando a etérea, que troca o nome dela pelo do espaço e diz de onde veio:
/// "Luva etérea do Jardim".
pub fn full_name(item: Item, origin: Option<Realm>, ethereal: bool, data: &GameData) -> String {
    let base = match item {
        Item::Wear(Slot::Helm, _) if ethereal => "Capacete etéreo",
        Item::Wear(Slot::Glove, _) if ethereal => "Luva etérea",
        Item::Wear(Slot::Belt, _) if ethereal => "Cinto etéreo",
        Item::Wear(Slot::Boot, _) if ethereal => "Bota etérea",
        _ => return piece_name(item, origin, data),
    };
    format!("{base}{}", item.realm().map_or(" do Andarilho", suffix))
}

/// O nome de uma peça que se tem.
pub fn gear_name(gear: &Gear, data: &GameData) -> String {
    full_name(gear.item, gear.origin, gear.ethereal, data)
}

/// Onde, em um texto qualquer, está o reino de uma arma do viajante.
pub fn realm_span(text: &str, data: &GameData) -> Option<(usize, usize, Realm)> {
    SwordId::ALL
        .into_iter()
        .filter(|id| id.traveler())
        .find_map(|id| {
            let name = &data.sword(id).name;
            let from = text.find(name.as_str())? + name.len();
            let realm = Realm::ALL
                .into_iter()
                .find(|&r| text[from..].starts_with(suffix(r)))?;
            Some((from, from + suffix(realm).len(), realm))
        })
}

/// O nome de um status onde há `width` pixels: o de `data/loot.ron` e, se ele não couber, o curto.
pub fn stat_label(kind: AffixKind, data: &GameData, font: &Font, width: u32) -> String {
    let full = &data.loot.affixes[kind as usize].name;
    if font.width(full) <= width {
        full.clone()
    } else {
        short_name(kind).to_string()
    }
}

/// O nome do status que cabe na ficha estreita.
pub(crate) fn short_name(kind: AffixKind) -> &'static str {
    match kind {
        AffixKind::Edge => "Dano",
        AffixKind::Fire => "Dano de fogo",
        AffixKind::Venom => "Dano de veneno",
        AffixKind::Blood => "Dano de sangue",
        AffixKind::Skill => "Dano de skill",
        AffixKind::Weight => "Postura",
        AffixKind::Life => "Vida máxima",
        AffixKind::Ward => "Escudo máx.",
        AffixKind::Mana => "Mana máx.",
        AffixKind::Breath => "Fôlego",
        AffixKind::Guard => "Menos dano",
        AffixKind::Keen => "Crítico",
        AffixKind::Cruel => "Dano crítico",
        AffixKind::Haste => "Vel. ataque",
        AffixKind::Burn => "Queimar",
        AffixKind::Poison => "Envenenar",
        AffixKind::Bleed => "Sangrar",
        AffixKind::Linger => "Duração",
        AffixKind::Area => "Área",
        AffixKind::ManaHit => "Mana/acerto",
        AffixKind::LifeHit => "Vida/acerto",
        AffixKind::Thirst => "Vida ao matar",
        AffixKind::Mend => "Cura",
        AffixKind::FireRes => "Res. fogo",
        AffixKind::BloodRes => "Res. sangue",
        AffixKind::VenomRes => "Res. veneno",
        AffixKind::Rhythm => "Volta fôlego",
        AffixKind::Light => "Esquiva",
        AffixKind::Stride => "Andar",
        AffixKind::Luck => "Sorte",
    }
}

/// Escreve uma linha, com o reino de uma arma do viajante na cor dele.
pub fn draw(font: &Font, data: &GameData, text: &str, x: f32, y: f32, color: Color) {
    let Some((from, to, realm)) = realm_span(text, data) else {
        font.draw(text, x, y, color);
        return;
    };
    // A largura de duas partes juntas tem um pixel entre elas.
    let after = |end: usize| x + font.width(&text[..end]) as f32 + 1.0;
    font.draw(&text[..from], x, y, color);
    let own = Color {
        a: color.a,
        ..realm_color(realm)
    };
    font.draw(&text[from..to], after(from), y, own);
    if to < text.len() {
        font.draw(&text[to..], after(to), y, color);
    }
}

pub fn centered(font: &Font, data: &GameData, text: &str, x: f32, y: f32, color: Color) {
    let left = (x - font.width(text) as f32 / 2.0).round();
    draw(font, data, text, left, y, color);
}

#[cfg(test)]
mod tests {
    use laminas_core::data::SwordId;
    use laminas_core::lands::Realm;
    use laminas_core::workshop::Item;

    use super::*;

    #[test]
    fn a_traveler_weapon_says_where_it_was_born() {
        let data = crate::load_data(&crate::root()).unwrap();
        let bow = Item::Weapon(SwordId::FimDeTarde);
        let name = |origin| piece_name(bow, origin, &data);
        assert_eq!(name(None), "Fim de Tarde");
        assert_eq!(name(Some(Realm::Forge)), "Fim de Tarde da Forja");
        assert_eq!(name(Some(Realm::Blood)), "Fim de Tarde do Jardim");
        assert_eq!(name(Some(Realm::Venom)), "Fim de Tarde do Pântano");
    }

    #[test]
    fn an_ethereal_piece_is_named_by_its_slot_and_agrees_in_gender() {
        use crate::hud::full_grade;
        use laminas_core::gear::Family;
        use laminas_core::loot::Rarity;
        let data = crate::load_data(&crate::root()).unwrap();
        let cases = [
            (Slot::Helm, Family::Forge, "Capacete etéreo da Forja", "raro"),
            (Slot::Glove, Family::Blood, "Luva etérea do Jardim", "rara"),
            (Slot::Belt, Family::Venom, "Cinto etéreo do Pântano", "raro"),
            (Slot::Boot, Family::Wanderer, "Bota etérea do Andarilho", "rara"),
        ];
        for (slot, family, name, grade) in cases {
            let item = Item::Wear(slot, family);
            assert_eq!(full_name(item, None, true, &data), name);
            assert_eq!(full_grade(item, Rarity::Rare, true), grade);
            assert_eq!(full_name(item, None, false, &data), piece_name(item, None, &data));
        }
        // A que não é etérea segue com o plural de sempre.
        let gloves = Item::Wear(Slot::Glove, Family::Blood);
        assert_eq!(full_grade(gloves, Rarity::Rare, false), "raras");
    }

    #[test]
    fn only_the_realm_of_a_traveler_weapon_gets_its_color() {
        let data = crate::load_data(&crate::root()).unwrap();
        for id in SwordId::ALL.into_iter().filter(|id| id.traveler()) {
            for realm in Realm::ALL {
                let name = piece_name(Item::Weapon(id), Some(realm), &data);
                let text = format!("Você encontrou {name}!");
                let (from, to, found) = realm_span(&text, &data).unwrap();
                assert_eq!((found, &text[from..to]), (realm, suffix(realm)));
            }
        }
        assert_eq!(realm_span("Fio da Forja subiu ao nível 2", &data), None);
        assert_eq!(realm_span("Vela de Osso", &data), None);
    }
}
