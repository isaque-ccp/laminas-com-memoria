//! O que a Forja percorre: cada espada e depois as peças de vestir.

use std::cmp::Reverse;

use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Gear, Slot};
use laminas_core::loadout::LESSON_COST;
use laminas_core::orb::OrbKind;
use laminas_core::player::Player;
use laminas_core::skill::{SkillId, Tag};
use laminas_core::workshop::{Piece, promotion_chance};
use laminas_core::world::World;
use macroquad::math::Rect;

/// Quantas ações a Forja oferece.
pub const ROWS: usize = 7;
/// A linha que abre os orbes.
pub const CRAFT_ROW: usize = 5;
/// A metade esquerda, onde a ficha da espada é desenhada.
pub const SHEET: Rect = Rect {
    x: 4.0,
    y: 13.0,
    w: 149.0,
    h: 132.0,
};
pub const HINT: &str = "← → peça   ↑ ↓ ação   X favorito   E confirmar   Esc sair";
pub const LESSON_HINT: &str = "↑ ↓ skill   E aprender   Esc voltar";
/// O que diz cada linha da Forja, menos a da Fortuna, que tem números.
pub const NOTES: [&str; 6] = [
    "Peças até raras. Protegidas sempre ficam.",
    "Melhora a peça escolhida e mantém o domínio.",
    "Só cria armas que você já encontrou.",
    "Skills de outras classes, após vencer Bragar.",
    "Orbes mudam os status das peças.",
    "Ouça o que o ferreiro tem a dizer.",
];

/// As skills das outras classes, na ordem delas.
pub fn lessons(class: ClassId) -> Vec<SkillId> {
    ClassId::ALL
        .into_iter()
        .filter(|&other| other != class)
        .flat_map(SkillId::of_class)
        .collect()
}

/// A linha de subtítulo da ação "Aprender skill".
pub fn lesson_subtitle(world: &World) -> String {
    if !world.flags.bragar {
        return "Vença Bragar".into();
    }
    let remaining = lessons(world.player.class)
        .into_iter()
        .filter(|&skill| !world.player.knows(skill))
        .count();
    match remaining {
        0 => "Todas aprendidas".into(),
        1 => format!("1 nova, {LESSON_COST} frag."),
        n => format!("{n} novas, {LESSON_COST} cada"),
    }
}

/// Etiquetas de uma skill em português, separadas por vírgula.
pub fn tag_line(tags: &[Tag]) -> String {
    tags.iter()
        .map(|tag| match tag {
            Tag::Blow => "golpe",
            Tag::Area => "área",
            Tag::Shot => "projétil",
            Tag::Motion => "movimento",
            Tag::Posture => "postura",
            Tag::Blood => "sangue",
            Tag::Guard => "defesa",
            Tag::Ambush => "emboscada",
            Tag::Elemental => "elemental",
        })
        .collect::<Vec<_>>()
        .join(", ")
}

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
        r => NOTES[(r - 1).min(NOTES.len() - 1)].into(),
    }
}

/// As espadas, arma por arma e da melhor à pior, e depois armadura por espaço, anéis e amuletos.
pub fn pieces(p: &Player) -> Vec<Piece> {
    let mut all = Vec::new();
    for &sword in &p.owned {
        let mut mine: Vec<&Gear> = p.gear().iter().filter(|g| g.sword() == Some(sword)).collect();
        mine.sort_by(|a, b| b.strength().total_cmp(&a.strength()).then(a.id.cmp(&b.id)));
        all.extend(mine.into_iter().map(|g| g.id));
    }
    for slot in Slot::ALL {
        let mut mine: Vec<&Gear> = p
            .gear()
            .iter()
            .filter(|g| g.item.slot() == Some(slot))
            .collect();
        mine.sort_by_key(|g| (Reverse(g.rarity), Reverse(g.level), g.id));
        all.extend(mine.into_iter().map(|g| g.id));
    }
    all
}

/// Põe as peças de cada arma da mais forte à mais fraca, sem tirar as outras do lugar.
pub fn strongest_first(p: &Player, list: &mut [Piece]) {
    let mut by_id: Vec<(Piece, SwordId, f32)> = p
        .gear()
        .iter()
        .filter_map(|g| Some((g.id, g.sword()?, g.strength())))
        .collect();
    if by_id.len() < 2 {
        return;
    }
    by_id.sort_unstable_by_key(|x| x.0);
    let find = |piece: Piece| {
        by_id
            .binary_search_by_key(&piece, |x| x.0)
            .ok()
            .map(|at| (by_id[at].1, by_id[at].2))
    };
    let mut spots: [Vec<usize>; SwordId::ALL.len()] = std::array::from_fn(|_| Vec::new());
    for (i, &piece) in list.iter().enumerate() {
        if let Some((sword, _)) = find(piece) {
            spots[sword as usize].push(i);
        }
    }
    for spots in spots {
        if spots.len() < 2 {
            continue;
        }
        let mut same: Vec<(Piece, f32)> = spots
            .iter()
            .map(|&i| (list[i], find(list[i]).map_or(0.0, |(_, s)| s)))
            .collect();
        same.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (i, (piece, _)) in spots.into_iter().zip(same) {
            list[i] = piece;
        }
    }
}

/// Onde pôr o cursor depois que a lista mudou: na mesma peça, na seguinte ou na anterior.
pub fn follow(old: &[Piece], index: usize, new: &[Piece]) -> usize {
    let index = index.min(old.len());
    let (before, after) = old.split_at(index);
    after
        .iter()
        .chain(before.iter().rev())
        .find_map(|t| new.iter().position(|n| n == t))
        .unwrap_or(0)
}

/// O que a linha "Criar" diz: quantos orbes há na bolsa.
pub fn orb_line(p: &Player) -> String {
    let count: u64 = OrbKind::ALL.iter().map(|&o| u64::from(p.orbs.count(o))).sum();
    match count {
        0 => "Nenhum orbe".into(),
        1 => "1 orbe".into(),
        n => format!("{n} orbes"),
    }
}

/// A linha de baixo da ficha: por onde se anda, e como está a peça.
pub fn footer(p: &Player, gear: &Gear, index: usize, len: usize) -> String {
    let held = p.in_hand(gear.id);
    let used = gear.sword().and_then(|s| p.gear_of(s)).is_some_and(|g| g.id == gear.id);
    let state = if p.favorite(gear.id) {
        "Favorita"
    } else if held {
        "Na mão"
    } else if p.wears(gear.id) {
        "Vestido"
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
    use laminas_core::world::World;

    use super::*;
    use crate::spoils::{Card, Tone, row_width};

    #[test]
    fn the_nearest_piece_is_the_next_one_or_the_one_before() {
        let [a, b, c, d] = [1, 2, 3, 4];
        assert_eq!(follow(&[a, b, c, d], 1, &[a, b, d]), 1);
        assert_eq!(follow(&[a, b, c, d], 2, &[a, b, d]), 2);
        assert_eq!(follow(&[a, b, c, d], 3, &[a, b]), 1);
        assert_eq!(follow(&[a], 0, &[]), 0);
    }

    #[test]
    fn forge_walks_swords_then_armor_rings_and_amulets_from_best_to_worst() {
        use laminas_core::gear::{Family, Slot};
        use laminas_core::loot::CharmKind;
        use laminas_core::workshop::Item;
        let data = crate::load_data(&crate::root()).unwrap();
        let mut world = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
        world.collect_blade(
            Blade {
                id: SwordId::VentoRaso,
                rarity: Rarity::Common,
            },
            &mut Vec::new(),
        );
        world.collect_blade(
            Blade {
                id: SwordId::VentoRaso,
                rarity: Rarity::Epic,
            },
            &mut Vec::new(),
        );
        let add = |world: &mut World, item, rarity| {
            let mut g = world.roll_gear(item, rarity);
            // A etérea não se veste sozinha, e aqui o que conta é a lista.
            g.ethereal = false;
            let id = g.id;
            world.collect_gear(g, &mut Vec::new());
            id
        };
        let amulet_c = add(&mut world, Item::Amulet(CharmKind::Fang), Rarity::Common);
        let ring_r = add(&mut world, Item::Wear(Slot::Ring, Family::Forge), Rarity::Rare);
        let boot_e = add(&mut world, Item::Wear(Slot::Boot, Family::Venom), Rarity::Epic);
        let helm_c = add(&mut world, Item::Wear(Slot::Helm, Family::Forge), Rarity::Common);
        let helm_l = add(&mut world, Item::Wear(Slot::Helm, Family::Blood), Rarity::Legendary);
        let ring_m = add(&mut world, Item::Wear(Slot::Ring, Family::Blood), Rarity::Mythic);
        let amulet_e = add(&mut world, Item::Amulet(CharmKind::Shell), Rarity::Epic);
        let glove_r = add(&mut world, Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare);
        let belt_u = add(&mut world, Item::Wear(Slot::Belt, Family::Wanderer), Rarity::Uncommon);
        let mut swords: Vec<_> = world
            .player
            .gear()
            .iter()
            .filter(|g| g.sword().is_some())
            .collect();
        swords.sort_by_key(|g| (Reverse(g.rarity), g.id));
        let [sword_e, sword_c] = [swords[0].id, swords[1].id];
        assert_eq!(
            pieces(&world.player),
            vec![
                sword_e, sword_c, helm_l, helm_c, glove_r, belt_u, boot_e, ring_m, ring_r,
                amulet_e, amulet_c
            ]
        );
        let worn_helm = world.player.gear_by(helm_c).unwrap();
        assert!(footer(&world.player, worn_helm, 0, 10).ends_with("Vestido"));

        // Entre peças de mesmo grau (vestíveis e amuletos), a de maior nível vem primeiro.
        let low_ring = world.roll_at(Item::Wear(Slot::Ring, Family::Wanderer), Rarity::Rare, None, 8);
        let high_ring = world.roll_at(Item::Wear(Slot::Ring, Family::Forge), Rarity::Rare, None, 25);
        let (low_id, high_id) = (low_ring.id, high_ring.id);
        world.collect_gear(low_ring, &mut Vec::new());
        world.collect_gear(high_ring, &mut Vec::new());
        let order = pieces(&world.player);
        let pos = |id| order.iter().position(|&x| x == id).unwrap();
        assert!(pos(high_id) < pos(ring_r) && pos(ring_r) < pos(low_id), "{order:?}");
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
            for rarity in Rarity::ALL {
                let origins: &[Option<laminas_core::lands::Realm>] =
                    if gear.sword().is_some_and(SwordId::traveler) {
                        &[
                            None,
                            Some(laminas_core::lands::Realm::Forge),
                            Some(laminas_core::lands::Realm::Blood),
                            Some(laminas_core::lands::Realm::Venom),
                        ]
                    } else {
                        &[None]
                    };
                for &origin in origins {
                    let effects: Vec<Option<Effect>> = if rarity >= Rarity::Mythic {
                        Effect::of(gear.item).iter().copied().map(Some).collect()
                    } else {
                        vec![None]
                    };
                    for effect in effects {
                        let mut gear: Gear = gear.clone();
                        gear.rarity = rarity;
                        gear.level = 28;
                        gear.origin = origin;
                        gear.effect = effect;
                        let lines = [foot.as_str()];
                        let card = Card {
                            gear: &gear,
                            against: None,
                            set: None,
                            trade: None,
                            worn: Default::default(),
                            new: false,
                            footer: &lines,
                            progress: None,
                            page: 0,
                        };
                        let (pages, height) = crate::spoils::every_page(&card, &data, &font, SHEET);
                        let rows = pages.concat();
                        assert!(height <= SHEET.h, "{rarity:?} {effect:?}: {height}");
                        assert!(rows.iter().any(|r| r.text.contains("Nv 28")), "{rows:?}");
                        if effect.is_some() {
                            assert!(rows.iter().any(|r| r.tone == Tone::Detail), "{effect:?}");
                        }
                        for row in &rows {
                            assert!(row_width(&font, row) <= max, "{}", row.text);
                        }
                    }
                }
            }
        }
        // Sem amuletos, só as espadas.
        assert_eq!(pieces(&world.player).len(), world.player.gear().len());
        // Todas as vinte peças de armadura e anel e os nove amuletos cabem na ficha da Forja.
        assert!(font.width("Só para espadas") <= 133);
        assert!(font.width("Criar cópia é só para espadas") <= 316);
        let foot = "← 2000/2000 →   Última usada";
        assert!(font.width(foot) <= max, "{foot}");
        for (gear, against) in crate::spoils::tests::every_piece(&data) {
            if gear.sword().is_some() || against.is_some() {
                continue;
            }
            let set = gear.item.realm().map(|_| 3);
            let lines = [foot];
            let card = Card {
                gear: &gear,
                against: None,
                set,
                trade: crate::spoils::tests::trade_of(&gear, None),
                worn: Default::default(),
                new: false,
                footer: &lines,
                progress: None,
                page: 0,
            };
            let (pages, height) = crate::spoils::every_page(&card, &data, &font, SHEET);
            let rows = pages.concat();
            assert!(height <= SHEET.h, "{gear:?}: {height}");
            assert_eq!(
                rows.iter().any(|r| r.tone == Tone::Detail),
                gear.effect.is_some(),
                "{gear:?}"
            );
            for row in &rows {
                assert!(row_width(&font, row) <= max, "{:?} em {gear:?}", row);
                let all = format!("{}{}{}", row.text, row.value, crate::spoils::mark(row));
                for c in all.chars() {
                    assert!(font.has(c), "falta '{c}' em {all}");
                }
            }
        }
        // Ação de aprender skill na Forja, lista de lições de todas as classes e rótulos da HUD.
        for text in [LESSON_HINT, "Aprender skill", "Vença Bragar", "Todas aprendidas"] {
            assert!(font.width(text) <= 316, "{text}");
            for c in text.chars() {
                assert!(font.has(c), "falta '{c}' em {text}");
            }
        }
        for row in 0..ROWS {
            let line = note(row, 9999);
            assert!(font.width(&line) <= 316, "{row}: {line}");
        }
        for class in ClassId::ALL {
            let offered = lessons(class);
            assert_eq!(offered.len(), 12);
            for skill in offered {
                let def = data.skill(skill);
                assert!(font.width(&def.name) <= 108, "{}", def.name);
                let tags = tag_line(&def.tags);
                assert!(font.width(&tags) <= 146, "{tags}");
                let wrapped = font.wrap(&def.text, 146);
                assert!(wrapped.len() <= 5, "{:?}: {wrapped:?}", skill);
                for c in def.name.chars().chain(tags.chars()).chain(def.text.chars()) {
                    assert!(font.has(c), "falta '{c}' em {:?}", skill);
                }
            }
        }
        for hint in [
            "Sem mana",
            "Espaço vazio",
            "Abre no nível 6",
            "Abre no nível 14",
        ] {
            assert!(font.width(hint) <= 120, "{hint}");
            for c in hint.chars() {
                assert!(font.has(c), "falta '{c}' em {hint}");
            }
        }
    }
}
