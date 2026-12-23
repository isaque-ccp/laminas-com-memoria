//! Migração, economia e recompensas da Forja das Memórias.
mod common;
use common::*;
use laminas_core::blades::Blade;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::lands::Place;
use laminas_core::loot::{Charm, CharmKind, Rarity};
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::{Item, Salvage, promotion_chance};
use laminas_core::world::Event;

#[test]
fn all_three_original_grades_keep_their_meaning() {
    let mut w = game(ClassId::Knight, 10);
    let kind = CharmKind::Heart;
    w.collect(
        Charm {
            kind,
            rarity: Rarity::Legendary,
        },
        &mut vec![],
    );
    let saved = to_text(&w);
    let old = saved
        .replace("version: 2", "version: 1")
        .replace("copies: (1, 0, 0, 0, 0, 0, 0)", "copies: (8, 3, 2)")
        .replace("counts: (0, 0, 0, 0, 1, 0, 0)", "counts: (4, 2, 1)");
    let old = old.split("    workshop:").next().unwrap().to_string() + ")";
    let restored = from_text(&old, data(), all_lands()).unwrap();
    let p = &restored.player;
    assert_eq!(
        p.stock(Item::Weapon(SwordId::VentoRaso)),
        &[8, 0, 3, 0, 2, 0, 0]
    );
    assert_eq!(p.stock(Item::Amulet(kind)), &[4, 0, 2, 0, 1, 0, 0]);
    assert_eq!(p.max_hp, w.player.max_hp);
    assert_eq!(p.workshop, Default::default());
    assert_eq!(p.equipped, w.player.equipped);
}

#[test]
fn salvage_keeps_best_equipment_favorites_mastery_and_bonuses() {
    let mut w = game(ClassId::Ronin, 1);
    let id = SwordId::VentoRaso;
    let kind = CharmKind::Heart;
    let heart = Item::Amulet(kind);
    w.player.gain_sword_xp(id, 134);
    for rarity in Rarity::ALL {
        w.collect_blade(Blade { id, rarity }, &mut vec![]);
        w.collect(Charm { kind, rarity }, &mut vec![]);
    }
    let p = &mut w.player;
    let before = (p.memory(id), p.equipped, p.max_hp, p.bonus);
    p.toggle_favorite(heart);
    let expected = Salvage {
        copies: 7,
        fragments: 1 + 1 + 3 + 10 + 30 + 100 + 350,
    };
    assert_eq!(p.salvage_preview(), expected);
    assert_eq!(p.recycle(), expected);
    assert_eq!(p.recycle(), Salvage::default());
    assert_eq!(p.stock(heart), &[1; 7]);
    assert_eq!(p.stock(Item::Weapon(id)), &[0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(before, (p.memory(id), p.equipped, p.max_hp, p.bonus));
    assert!(w.buy_fortune());
    let mut restored = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(restored.player.workshop, w.player.workshop);
    assert_eq!(restored.player.workshop.fortune, 25);
    assert_eq!(restored.player.workshop.fragments, expected.fragments - 25);
    restored.player.toggle_favorite(heart);
    assert_eq!(restored.player.recycle().copies, 6);
    assert_eq!(restored.player.bag.best(kind), Some(Rarity::Celestial));
    assert!(restored.player.bag.wears(kind));
}

#[test]
fn upgrades_and_fusion_charge_only_on_success() {
    let mut w = game(ClassId::Ronin, 1);
    let id = SwordId::VentoRaso;
    let kind = CharmKind::Heart;
    w.collect(
        Charm {
            kind,
            rarity: Rarity::Common,
        },
        &mut vec![],
    );
    let hp = w.player.max_hp;
    let heart = Item::Amulet(kind);
    assert!(!w.upgrade(heart));
    w.player.workshop.fragments = 6;
    assert!(w.upgrade(heart));
    assert!(w.player.max_hp > hp);
    assert_eq!(w.player.workshop.fragments, 0);
    for _ in 0..3 {
        w.collect_blade(
            Blade {
                id,
                rarity: Rarity::Mythic,
            },
            &mut vec![],
        );
    }
    assert!(w.player.forge_sword(id).is_none());
    assert_eq!(w.player.copies(id, Rarity::Mythic), 3);
    w.player.workshop.fragments = 155;
    assert_eq!(w.player.forge_sword(id).unwrap().rarity, Rarity::Celestial);
    assert!(!w.upgrade(Item::Weapon(id)));
    assert!(!w.player.craft_copy(SwordId::Presa));
    assert!(w.player.craft_copy(id));
    assert_eq!(w.player.workshop.fragments, 0);
    assert_eq!(w.player.recycle().fragments, 2);
}

#[test]
fn fortune_caps_at_forty_percent_and_coin_is_optional() {
    assert_eq!(
        [0, 50, 100, 250, 500, 1000, 1300].map(promotion_chance),
        [0, 500, 1000, 2000, 3000, 4000, 4000]
    );
    let mut w = game(ClassId::Ronin, 1);
    assert_eq!(w.fortune(), 0);
    let kind = CharmKind::Luck;
    w.collect(
        Charm {
            kind,
            rarity: Rarity::Rare,
        },
        &mut vec![],
    );
    assert_eq!(w.fortune(), 100);
    assert_eq!(w.player.bonus.luck, 0.4);
    assert!(w.wear_charm(kind));
    assert_eq!(w.fortune(), 0);
    w.player.workshop.fragments = 100_000;
    for _ in 0..40 {
        assert!(w.buy_fortune());
    }
    assert!(!w.buy_fortune());
    assert_eq!(w.fortune(), 1000);
    w.player.workshop.fortune = 900;
    assert!(w.wear_charm(kind));
    let balance = w.player.workshop.fragments;
    assert!(!w.buy_fortune());
    assert_eq!(w.player.workshop.fragments, balance);
}

#[test]
fn each_miniboss_guarantees_a_weapon_and_boss_chests_are_already_saved() {
    for (index, (place, boss)) in [
        (Place::Forge, EnemyKind::Bragar),
        (Place::Palace, EnemyKind::Akane),
        (Place::Nest, EnemyKind::Murasaki),
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = inside(place, ClassId::Knight, 17);
        for guard in &EnemyKind::VASSALS[index * 2..index * 2 + 2] {
            w.enemies.iter_mut().find(|e| e.kind == *guard).unwrap().hp = 0.0;
            let drops = armed(&w.step(&NONE));
            assert_eq!(drops.len(), 1);
            assert!(drops[0].rarity >= Rarity::Rare);
            assert!(!drops[0].id.exclusive());
        }
        w.enemies.iter_mut().find(|e| e.kind == boss).unwrap().hp = 0.0;
        let events = w.step(&NONE);
        let chest = events
            .iter()
            .find_map(|e| {
                if let Event::Treasure(t) = e {
                    Some(t)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(chest.boss, boss);
        assert!(chest.extra.len() <= 2);
        assert!((1..=3).contains(&chest.items.len()));
        assert!((12..=25).contains(&chest.fragments));
        let mut restored = from_text(&to_text(&w), data(), all_lands()).unwrap();
        assert_eq!(restored.player.workshop.fragments, chest.fragments);
        for &(item, r, _) in chest.items.iter().chain(&chest.extra) {
            assert!(restored.player.stock(item)[r as usize] > 0);
            match item {
                Item::Weapon(id) => {
                    assert_eq!(id.realm(), place.realm());
                    assert!(!id.exclusive());
                }
                Item::Amulet(k) => assert_eq!(Some(k.realm()), place.realm()),
            }
        }
        assert!(restored.claim_rewards().is_empty());
        assert_eq!(restored.player.workshop.fragments, chest.fragments);
    }
}
