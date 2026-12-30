use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, Gear};
use laminas_core::workshop::Item;

use super::*;
use crate::spoils::{layout, row_width};

fn world() -> World {
    let root = crate::root();
    let data = crate::load_data(&root).unwrap();
    World::new_game(data, crate::load_lands(&root).unwrap(), ClassId::Ronin, 1)
}

fn give(world: &mut World, item: Item, rarity: Rarity) -> GearId {
    let mut gear = world.roll_gear(item, rarity);
    gear.ethereal = false;
    let id = gear.id;
    world.collect_gear(gear, &mut Vec::new());
    id
}

#[test]
fn the_strongest_piece_of_a_traveler_weapon_comes_first() {
    use laminas_core::lands::Realm;
    let mut w = world();
    let mut born = |origin, rarity| {
        let mut gear = w.roll_gear(Item::Weapon(SwordId::FimDeTarde), rarity);
        gear.origin = origin;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        id
    };
    let weak = born(None, Rarity::Epic);
    let strong = born(Some(Realm::Venom), Rarity::Common);
    let first: Vec<_> = entries(&w.player, Spot::Hand(0))
        .into_iter()
        .filter(|e| [Entry::Piece(weak), Entry::Piece(strong)].contains(e))
        .collect();
    assert_eq!(first, [Entry::Piece(strong), Entry::Piece(weak)]);
    let bag = crate::backpack::Backpack::of_weapon(SwordId::FimDeTarde).list(&w.player);
    assert_eq!((bag.get(0), bag.get(1)), (Some(strong), Some(weak)));

    // Vestíveis e amuletos de mesmo grau: o de maior nível vem primeiro, mesmo com o menor em uso.
    let leveled = |w: &mut World, item, level| {
        let mut gear = w.roll_at(item, Rarity::Rare, None, level);
        gear.ethereal = false;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        id
    };
    let low_helm = leveled(&mut w, Item::Wear(Slot::Helm, Family::Forge), 10);
    let high_helm = leveled(&mut w, Item::Wear(Slot::Helm, Family::Wanderer), 24);
    assert!(w.player.wears(low_helm));
    assert_eq!(
        entries(&w.player, Spot::Wear(Slot::Helm)),
        [Entry::Piece(high_helm), Entry::Piece(low_helm)]
    );
    let low_charm = leveled(&mut w, Item::Amulet(CharmKind::Fang), 6);
    let high_charm = leveled(&mut w, Item::Amulet(CharmKind::Heart), 19);
    let found: Vec<_> = entries(&w.player, Spot::Wear(Slot::Amulet))
        .into_iter()
        .filter(|e| matches!(e, Entry::Piece(_)))
        .collect();
    assert_eq!(found, [Entry::Piece(high_charm), Entry::Piece(low_charm)]);
}

fn helm(family: Family) -> Item {
    Item::Wear(Slot::Helm, family)
}

#[test]
fn arrows_walk_the_eight_slots() {
    use MenuAction::*;
    let mut world = world();
    let mut menu = Outfit::default();
    let mut seen = vec![0];
    let mut n = 0;
    while n < seen.len() {
        for action in [Up, Down, Left, Right] {
            let mut cursor = seen[n];
            assert_eq!(menu.act(&mut cursor, &mut world, action), Reply::Done);
            if !seen.contains(&cursor) {
                seen.push(cursor);
            }
        }
        n += 1;
    }
    assert_eq!(seen.len(), SPOTS.len());
    // Para baixo desce na coluna; para o lado, atravessa na mesma altura.
    let go = |from: usize, action, menu: &mut Outfit, world: &mut World| {
        let mut cursor = from;
        menu.act(&mut cursor, world, action);
        SPOTS[cursor]
    };
    assert_eq!(go(3, Down, &mut menu, &mut world), SPOTS[0]);
    assert_eq!(go(1, Right, &mut menu, &mut world), Spot::Hand(1));
    assert_eq!(go(7, Left, &mut menu, &mut world), SPOTS[3]);
}

#[test]
fn confirm_lists_only_what_fits_the_slot() {
    let mut world = world();
    let worn = give(&mut world, helm(Family::Wanderer), Rarity::Common);
    let best = give(&mut world, helm(Family::Forge), Rarity::Legendary);
    let mid = give(&mut world, helm(Family::Blood), Rarity::Rare);
    give(
        &mut world,
        Item::Wear(Slot::Boot, Family::Forge),
        Rarity::Celestial,
    );
    give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Mythic);
    let list = entries(&world.player, SPOTS[0]);
    assert_eq!(list, [best, mid, worn].map(Entry::Piece));
    assert!(
        world.player.wears(worn),
        "a primeira do espaço já vem vestida"
    );
    let mut menu = Outfit::default();
    let mut cursor = 0;
    assert_eq!(
        menu.act(&mut cursor, &mut world, MenuAction::Confirm),
        Reply::Done
    );
    assert_eq!(menu.list, Some(0));
    // Esc volta um nível de cada vez.
    assert_eq!(
        menu.act(&mut cursor, &mut world, MenuAction::Back),
        Reply::Done
    );
    assert_eq!(menu.list, None);
    assert_eq!(
        menu.act(&mut cursor, &mut world, MenuAction::Back),
        Reply::Pass
    );
    // Os amuletos que faltam vêm depois dos que se tem.
    let amulets = entries(&world.player, SPOTS[7]);
    assert_eq!(amulets.len(), CharmKind::ALL.len());
    assert!(amulets.iter().all(|e| matches!(e, Entry::Unfound(_))));
}

#[test]
fn wearing_and_taking_off_from_the_menu() {
    use MenuAction::*;
    let mut world = world();
    let first = give(&mut world, helm(Family::Wanderer), Rarity::Common);
    let better = give(&mut world, helm(Family::Forge), Rarity::Epic);
    let mut menu = Outfit::default();
    let mut cursor = 0;
    menu.act(&mut cursor, &mut world, Confirm);
    assert_eq!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
    assert!(world.player.wears(better) && !world.player.wears(first));
    assert_eq!(menu.list, None);
    assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
    assert!(world.player.worn(Slot::Helm).is_none());
    assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Done);
    // Tirar com a lista aberta não muda a peça sob o cursor, embora a ordem mude.
    give(&mut world, helm(Family::Blood), Rarity::Epic);
    let last = give(&mut world, helm(Family::Venom), Rarity::Epic);
    assert!(world.wear(last));
    menu.act(&mut cursor, &mut world, Confirm);
    menu.act(&mut cursor, &mut world, Right);
    let seen = |menu: &Outfit, world: &World| entries(&world.player, SPOTS[0])[menu.list.unwrap()];
    let before = seen(&menu, &world);
    assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
    assert_eq!(seen(&menu, &world), before);
    menu.act(&mut cursor, &mut world, Back);
    // Uma espada não se tira.
    give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Rare);
    world.player.equip(0, SwordId::Agulha);
    let mut cursor = 4;
    assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Done);
    assert_eq!(world.player.equipped[0], Some(SwordId::Agulha));
    assert!(!menu.note.is_empty());
    // Trocar a cópia da espada na mão.
    let rare = give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Celestial);
    menu.act(&mut cursor, &mut world, Confirm);
    assert_eq!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
    assert_eq!(world.player.gear_of(SwordId::Agulha).unwrap().id, rare);
}

#[test]
fn the_totals_match_the_bonus() {
    let mut world = world();
    let value = |world: &World, label: &str| {
        let found = totals(&world.player).into_iter().find(|t| t.label == label);
        found.map(|t| (t.value, t.capped))
    };
    let player = &world.player;
    assert_eq!(
        value(&world, "Vida").unwrap().0,
        format!("{}", player.max_hp)
    );
    assert_eq!(value(&world, "Dano").unwrap().0, "+0%");
    assert_eq!(value(&world, "Sorte"), None);
    give(&mut world, helm(Family::Forge), Rarity::Celestial);
    give(
        &mut world,
        Item::Wear(Slot::Glove, Family::Forge),
        Rarity::Celestial,
    );
    let player = &world.player;
    let damage = format!("+{}", percent_text(player.stat(AffixKind::Edge)));
    assert_eq!(value(&world, "Dano").unwrap().0, damage);
    assert_eq!(
        value(&world, "Vida").unwrap().0,
        format!("{}", player.max_hp.round())
    );
    // A espada na mão entra na conta.
    let mut blade = Gear::plain(900, Item::Weapon(SwordId::Agulha), Rarity::Celestial);
    blade.affixes = vec![Affix {
        kind: AffixKind::Edge,
        tier: 5,
        value: 150,
    }];
    world.collect_gear(blade, &mut Vec::new());
    world.player.equip(0, SwordId::Agulha);
    let with = percent_text(world.player.bonus.sheet.get(AffixKind::Edge) + 0.15);
    assert_eq!(value(&world, "Dano").unwrap().0, format!("+{with}"));
    // Os limites valem e ficam marcados.
    world.player.bonus.sheet.add(AffixKind::Guard, 0.9);
    world.player.bonus.sheet.add(AffixKind::Light, 0.9);
    assert_eq!(value(&world, "Guarda").unwrap(), ("50%".into(), true));
    assert_eq!(value(&world, "Esquiva").unwrap(), ("-60%".into(), true));
}

#[test]
fn an_empty_outfit_opens_without_trouble() {
    use MenuAction::*;
    let mut world = world();
    let mut menu = Outfit::default();
    assert!(!totals(&world.player).is_empty());
    for (at, spot) in SPOTS.into_iter().enumerate() {
        let mut cursor = at;
        let amulet = spot == Spot::Wear(Slot::Amulet);
        assert_eq!(entries(&world.player, spot).is_empty(), !amulet);
        assert_ne!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
        menu.act(&mut cursor, &mut world, Confirm);
        assert_eq!(menu.list.is_some(), amulet, "{spot:?}");
        assert_ne!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
        menu.act(&mut cursor, &mut world, Erase);
        menu.list = None;
    }
    menu.act(&mut 0, &mut world, Filter);
    assert!(menu.sets);
    assert_eq!(menu.act(&mut 0, &mut world, Back), Reply::Done);
    assert!(!menu.sets);
    for action in [Inventory, Pause, Map, Back] {
        assert_eq!(
            menu.act(&mut 0, &mut world, action),
            Reply::Pass,
            "{action:?}"
        );
    }
}

#[test]
fn every_label_fits() {
    use laminas_core::gear::{Effect, MAX_AFFIX_VALUE, Side};
    let font = crate::font::for_tests();
    let root = crate::root();
    let data = crate::load_data(&root).unwrap();
    let texts = crate::load_texts(&root).unwrap();
    // A soma, com os valores mais largos que o jogo alcança.
    let mut world = world();
    world.player.max_hp = 999.0;
    world.player.max_stamina = 999.0;
    let b = &mut world.player.bonus;
    for kind in AffixKind::ALL {
        b.sheet.add(kind, 1.99);
    }
    (b.thirst, b.veil) = (99.0, 99.0);
    let all = totals(&world.player);
    assert!(all.len() <= CELLS * 2, "{}", all.len());
    for t in &all {
        let width = font.width(t.label) + 4 + font.width(&t.value);
        assert!(width <= CELL_W as u32, "{} {}: {width}", t.label, t.value);
    }
    for len in [7, 99, 1_000, 9_999] {
        let text = place_in_list(&font, len - 1, len);
        assert!(font.width(&text) <= MIDDLE_W, "{text}");
    }
    for hint in hints() {
        assert!(font.width(&hint) <= 316, "{hint}");
    }
    assert!(font.width(ONE_IN_HAND) <= 316);
    for spot in SPOTS {
        assert!(font.width(spot_name(spot)) <= 98, "{spot:?}");
        let (what, from) = about(spot);
        let lines = font.wrap(what, TEXT_W).len() + font.wrap(from, TEXT_W).len();
        assert!(lines <= 9, "{spot:?}: {lines}");
    }
    for kind in CharmKind::ALL {
        let (def, text) = (data.loot.charm(kind), texts.charm(kind));
        assert!(font.width(&def.name) <= TEXT_W, "{}", def.name);
        let lines = font.wrap(&text.text, TEXT_W).len();
        let from = font.wrap(&format!("De: {}", text.from), TEXT_W).len();
        assert!(lines + from <= 5, "{kind:?}: {lines} + {from}");
    }
    for realm in laminas_core::lands::Realm::ALL {
        let set = texts.set(realm);
        assert!(font.width(&set.name) <= 108, "{}", set.name);
        let lines: usize = [(2, &set.two), (4, &set.four)]
            .iter()
            .map(|(n, text)| font.wrap(&format!("{n}: {text}"), TEXT_W).len())
            .sum();
        assert!(lines <= 3, "{realm:?}: {lines}");
    }
    for boon in Boon::ALL {
        let text = texts.boon(boon);
        assert!(font.width(&text.name) <= BOON_W, "{}", text.name);
        assert!(font.width(&text.effect) <= TEXT_W, "{}", text.effect);
    }
    // As fichas, na área mais apertada, a da lista.
    let max = (LIST_SHEET.w - 8.0) as u32;
    // Três de um lado: o máximo que uma peça leva de cada.
    let wide = |side| {
        AffixKind::ALL
            .into_iter()
            .filter(move |k| k.side() == side)
            .take(3)
    };
    let mut pieces: Vec<Gear> = Vec::new();
    for slot in Slot::ALL {
        for family in Family::ALL.into_iter().filter(|_| slot != Slot::Amulet) {
            for rarity in Rarity::ALL {
                let mut g = world.roll_at(Item::Wear(slot, family), rarity, None, 28);
                if slot != Slot::Ring && rarity == Rarity::Celestial {
                    g.ethereal = true;
                }
                pieces.push(g);
            }
        }
    }
    for kind in CharmKind::ALL {
        for rarity in Rarity::ALL {
            pieces.push(world.roll_at(Item::Amulet(kind), rarity, None, 28));
        }
    }
    for id in SwordId::ALL {
        for rarity in Rarity::ALL {
            let effects: Vec<Option<Effect>> = if rarity >= Rarity::Mythic {
                Effect::of(Item::Weapon(id)).iter().copied().map(Some).collect()
            } else {
                vec![None]
            };
            for effect in effects {
                let mut gear = Gear::plain(1, Item::Weapon(id), rarity);
                gear.level = 28;
                if id.traveler() {
                    gear.origin = Some(laminas_core::lands::Realm::Venom);
                }
                gear.affixes = wide(Side::Force)
                    .map(|kind| Affix {
                        kind,
                        tier: 5,
                        value: MAX_AFFIX_VALUE,
                    })
                    .collect();
                gear.effect = effect;
                pieces.push(gear);
            }
        }
    }
    for gear in &pieces {
        // Contra outra da mesma família e nível diferente, com os status que a nova não tem.
        let mut old = gear.clone();
        old.level = 12;
        old.effect = None;
        for a in &mut old.affixes {
            a.value = 1;
        }
        if let Some(sword) = gear.sword() {
            old.affixes = wide(Side::Way)
                .map(|kind| Affix {
                    kind,
                    tier: 5,
                    value: MAX_AFFIX_VALUE,
                })
                .collect();
            old.item = Item::Weapon(SwordId::ALL[(sword as usize + 1) % SwordId::ALL.len()]);
        }
        let card = Card {
            gear,
            against: Some(&old),
            trade: crate::spoils::tests::trade_of(gear, Some(&old)),
            worn: Default::default(),
            new: false,
            set: gear.item.realm().filter(|_| gear.sword().is_none()).map(|_| 4),
            footer: &[],
            progress: None,
            page: 0,
        };
        let (rows, height) = layout(&card, &data, &font, LIST_SHEET);
        assert!(height <= LIST_SHEET.h, "{:?}: {height}", gear.item);
        for row in &rows {
            assert!(
                row_width(&font, row) <= max,
                "{:?}: {}",
                gear.item,
                row.text
            );
        }
    }
}

/// A força só compara cópias da mesma arma: entre armas diferentes valem o grau e o nível.
#[test]
fn different_weapons_are_listed_by_rarity_and_level() {
    use laminas_core::lands::Realm;
    let mut w = world();
    let mut born = |id, rarity, origin, level| {
        let gear = w.roll_at(Item::Weapon(id), rarity, origin, level);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        id
    };
    let plain = born(SwordId::FimDeTarde, Rarity::Common, None, 1);
    let young = born(SwordId::VentoRaso, Rarity::Celestial, Some(Realm::Venom), 12);
    let best = born(SwordId::Presa, Rarity::Celestial, Some(Realm::Venom), 30);
    let want = [best, young, plain];
    let hand: Vec<_> = entries(&w.player, Spot::Hand(0))
        .into_iter()
        .filter_map(|e| match e {
            Entry::Piece(id) if want.contains(&id) => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(hand, want);
    let bag = crate::backpack::Backpack { filter: 1, ..Default::default() }.list(&w.player);
    let bag: Vec<_> = (0..bag.len).filter_map(|i| bag.get(i)).filter(|id| want.contains(id)).collect();
    assert_eq!(bag, want);
}
