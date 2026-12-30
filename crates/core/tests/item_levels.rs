mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::{Family, Gear, Slot, level_tier};
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Rng, vec2};
use laminas_core::progress::{MAX_LEVEL, xp_for_next};
use laminas_core::save::{from_text, to_text, version_of};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

#[test]
fn the_real_v8_bag_and_ground_keep_their_stats_and_strength() {
    #[derive(serde::Deserialize)]
    struct Old { gear: Vec<Gear>, ground: Vec<Drop> }
    #[derive(serde::Deserialize)]
    struct Drop { prize: Gear }

    let text = include_str!("data/save-v8.ron");
    let old: Old = ron::from_str(text).unwrap();
    assert_eq!(version_of(text), Some(8));
    let open = |s| from_text(s, data(), all_lands()).unwrap();
    let mut w = open(text);
    let saved = to_text(&w);
    assert_eq!(version_of(&saved), Some(10));
    // Valores de strength() anotados ao gerar a partida na versão 8, na ordem dos IDs.
    let strength = [1., 1.06, 1.06, 1.06, 1.06, 1.06, 1.06, 1.06, 1.06,
        2.225, 2.9787498, 3.3675, 1.2, 1.25];
    for game in [&w, &open(&saved)] {
        assert_eq!(game.player.worn(Slot::Ring).unwrap().id, 12);
        assert_eq!(game.player.gear_of(SwordId::DuasIrmas).unwrap().id, 11);
        let floor = game.drops.iter().filter_map(|d| match &d.prize {
            Prize::Gear(g) => Some(g),
            _ => None,
        });
        let pieces: Vec<_> = game.player.gear().iter().chain(floor).collect();
        assert_eq!(pieces.len(), strength.len());
        for (gear, before) in pieces.into_iter().zip(old.gear.iter().chain([&old.ground[0].prize])) {
            let mut expected = before.clone();
            expected.level = before.realm().map_or(1, Realm::level);
            expected.ancient = matches!(before.id, 3 | 4 | 13);
            assert_eq!(gear, &expected);
            assert_eq!(gear.strength(), strength[gear.id as usize]);
        }
    }
    w.player.workshop.fragments = 100;
    assert!(w.craft_copy_of(3));
    let copy = w.player.gear().last().unwrap();
    assert!(!copy.ancient && copy.level == 1 && copy.strength() < 1.);
}

#[test]
fn invalid_levels_and_false_antiques_are_refused() {
    for (level, ancient) in [(0, false), (MAX_LEVEL + 1, false), (1, true)] {
        let mut w = game(ClassId::Knight, 1);
        let mut gear = w.roll_at(Item::Weapon(SwordId::Agulha), Rarity::Common, None, level);
        gear.ancient = ancient;
        w.collect_gear(gear, &mut vec![]);
        assert!(from_text(&to_text(&w), data(), all_lands()).is_err());
    }
}

#[test]
fn the_two_curves_interpolate_and_stop_and_themes_are_close() {
    let data = data();
    let pace = |id, level| {
        let mut g = Gear::plain(0, Item::Weapon(id), Rarity::Common);
        g.level = level;
        g.pace(&data, 0.)
    };
    for (level, theme, smith) in [(1, 1.4, 1.), (10, 1.78, 1.27), (15, 2.0815, 1.485),
        (20, 2.383, 1.70), (30, 2.694, 1.92), (40, 2.694, 1.92)] {
        let mut g = Gear::plain(0, Item::Weapon(SwordId::DuasIrmas), Rarity::Common);
        g.level = level;
        assert!((g.strength() - smith).abs() < 1e-5);
        for realm in Realm::ALL {
            g.origin = Some(realm);
            assert!((g.strength() - theme).abs() < 1e-5);
        }
    }
    for level in 1..=MAX_LEVEL {
        let means = Realm::ALL.map(|r| {
            let mut total = 0.;
            let mut count = 0;
            for id in SwordId::of(r) {
                for other in SwordId::ALL {
                    if other.realm().is_none() && data.sword(other).kind == data.sword(id).kind {
                        assert!(pace(other, level) < pace(id, level), "{level} {other:?} {id:?}");
                    }
                }
                if !id.exclusive() {
                    total += pace(id, level);
                    count += 1;
                }
            }
            total / count as f32
        });
        for a in means {
            for b in means {
                assert!(a <= b * 1.05, "{level} {means:?}");
            }
        }
    }
}

#[test]
fn both_caps_apply_at_birth_and_on_every_upgrade() {
    let mut w = arena(SwordId::VentoRaso);
    let mut rng = Rng::new(9);
    for (level, cap) in [(1,1), (4,1), (5,2), (9,2), (10,3), (17,3),
        (18,4), (25,4), (26,5), (40,5)] {
        assert_eq!(level_tier(level), cap);
        for rarity in Rarity::ALL {
            let mut g = w.roll_at(Item::Wear(Slot::Ring, Family::Blood), rarity, None, level);
            loop {
                assert_eq!(g.level, level);
                assert_eq!(g.top_tier(), cap.min(g.rarity.top_tier()));
                assert!(g.affixes.iter().all(|a| a.tier <= g.top_tier()));
                if g.rarity == Rarity::Celestial {
                    assert!(g.affixes.iter().any(|a| a.tier == cap));
                    break;
                }
                assert!(g.raise(&w.data.loot, &mut rng));
            }
        }
    }
}

#[test]
fn rematches_use_the_new_health_damage_phases_and_prizes() {
    use EnemyKind::*;
    for (kind, place, marker, level, hp, damage, xp) in [
        (Bragar, Place::Forge, Marker::Arena, 20, 4100., 68., 4000),
        (Bragar, Place::Forge, Marker::Arena, 30, 7000., 88., 7200),
        (Akane, Place::Palace, Marker::Clearing, 30, 5200., 88., 7200),
    ] {
        let mut w = inside(place, ClassId::Ronin, 8);
        w.flags.bragar = true;
        w.flags.akane = true;
        w.flags.murasaki = level == 30;
        // A porta do chefe diz este mesmo nível, ainda sem ele na arena. Quem não caiu luta no dele.
        assert_eq!(w.fight_level(kind), level);
        if level == 20 {
            assert_eq!(w.fight_level(Murasaki), 30);
        }
        w.enemies.clear();
        assert!(use_marker(&mut w, marker).contains(&Event::Rematch));
        w.player.pos = w.map.first(marker).unwrap() + vec2(0., 40.);
        w.step(&NONE);
        let i = w.enemies.iter().position(|e| e.kind == kind).unwrap();
        let def = w.data.foe(&w.enemies[i]);
        assert_eq!((def.level, def.hp, def.damage, def.xp, w.enemies[i].hp), (level, hp, damage, xp, hp));
        // Rende mais que a primeira luta e menos que o chefe daquele nível.
        let master = if level == 20 { Akane } else { Murasaki };
        assert!((w.data.enemy(kind).xp..w.data.enemy(master).xp).contains(&xp));
        let threshold = if kind == Akane { w.data.akane.phase_two_at } else { w.data.boss.phase_two_at };
        w.enemies[i].hp = hp * threshold + 1.;
        w.step(&NONE);
        assert_eq!(w.boss.as_ref().unwrap().phase, 1);
        w.enemies[i].hp -= 2.;
        w.step(&NONE);
        assert_eq!(w.boss.as_ref().unwrap().phase, 2);
        w.enemies[i].hp = 0.;
        let earned = |w: &World| w.player.xp + (1..w.player.level).filter_map(xp_for_next).sum::<u32>();
        let before = earned(&w);
        let events = w.step(&NONE);
        assert_eq!(earned(&w) - before, xp);
        let chest = events.into_iter().find_map(|e| match e {
            Event::Treasure(t) => Some(t),
            _ => None,
        }).unwrap();
        for reward in chest.rewards {
            assert_eq!(w.player.gear_by(reward.piece).unwrap().level, level);
        }
    }
}

#[test]
fn salvage_keeps_the_strongest_and_copies_keep_the_level() {
    let mut w = game(ClassId::Ronin, 3);
    for item in [Item::Weapon(SwordId::QuebraMuro), Item::Wear(Slot::Ring, Family::Blood),
        Item::Amulet(laminas_core::loot::CharmKind::Shell)] {
        let ids = [1, 23, 12].map(|level| {
            let rarity = if level == 1 && item.slot().is_none() { Rarity::Rare } else { Rarity::Common };
            let g = w.roll_at(item, rarity, None, level);
            let id = g.id;
            w.collect_gear(g, &mut vec![]);
            id
        });
        if let Some(slot) = item.slot() {
            w.take_off(slot);
            assert_eq!(w.player.current(item), Some(ids[1]));
        } else {
            w.player.equip(1, SwordId::VentoRaso);
            w.player.workshop.fragments = 50;
            assert!(w.craft_copy_of(ids[1]));
            assert_eq!(w.player.gear().last().unwrap().level, 23);
        }
        w.player.recycle();
        // Armadura e anel desprotegidos vão todos; de arma e amuleto fica o melhor.
        let wear = matches!(item, Item::Wear(..));
        assert_eq!(w.player.gear_by(ids[1]).is_some(), !wear);
        assert!(w.player.gear_by(ids[2]).is_none());
    }
}
