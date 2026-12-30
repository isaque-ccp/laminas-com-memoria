//! Os covis: o campeão, o baú que ele guarda e a volta dos dois.

mod common;

use common::*;
use laminas_core::workshop::Item;
use laminas_core::data::{CHAMPION_SIZE, ClassId, EnemyKind, SwordId};
use laminas_core::dens::Den;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Prize};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::world::{Event, World};

/// Uma partida que acabou de entrar neste mundo.
fn arrived(place: Place) -> World {
    inside(place, ClassId::Ronin, 5)
}

fn dens(place: Place) -> std::ops::Range<u8> {
    0..if place.area_level().is_some() { 1 } else { Marker::DENS as u8 }
}

/// Derruba o campeão de um covil.
fn defeat(w: &mut World, den: u8) -> Vec<Event> {
    let foe = w.enemies.iter_mut().find(|e| e.den == Some(den));
    foe.unwrap().hp = 0.0;
    w.step(&NONE)
}

#[test]
fn each_den_has_one_champion() {
    for place in den_places() {
        let w = arrived(place);
        for den in dens(place) {
            let at = w.map.first(Marker::Den(den)).unwrap();
            let mut champions = w.enemies.iter().filter(|e| e.den == Some(den));
            let champion = champions
                .next()
                .unwrap_or_else(|| panic!("{place:?} {den}"));
            assert!((champion.pos - at).length() < 11.0 * 16.0);
            assert!(champions.next().is_none());
            assert_eq!(w.den(den), Den::Guarded);
            let entry = place.doors().first().copied().unwrap_or(Place::Village);
            let road = w.map.first(Marker::Exit(entry)).unwrap();
            assert!(
                (road - at).length() > 200.0,
                "{place:?} {den} ao lado do portal"
            );
        }
    }
}

#[test]
fn a_champion_is_a_stronger_version_of_an_enemy_of_that_world() {
    for place in den_places() {
        let w = arrived(place);
        let (_, top) = place.world().levels().unwrap();
        // Galhada é um mini chefe único, e não a versão maior de um comum.
        for champion in w.enemies.iter().filter(|e| e.den.is_some() && e.kind != EnemyKind::Stag) {
            let mut plain = champion.clone();
            plain.den = None;
            let (own, common) = (w.data.foe(champion), w.data.foe(&plain));
            assert_eq!(champion.hp, own.hp);
            assert!(own.hp > common.hp * 1.3, "{}", own.name);
            assert!(own.damage > common.damage && own.xp > common.xp);
            assert!(
                own.level >= common.level && own.level <= top + 1,
                "{}",
                own.name
            );
            assert_ne!(own.name, common.name);
        }
    }
    const { assert!(CHAMPION_SIZE > 1.0) };
}

#[test]
fn the_chest_only_opens_after_the_champion_falls_and_only_once() {
    let mut w = arrived(Place::Edge);
    assert_eq!(use_marker(&mut w, Marker::Den(0)), [Event::DenClosed]);
    assert!(defeat(&mut w, 0).contains(&Event::DenOpened));
    assert_eq!((w.den(0), w.den(1)), (Den::Open, Den::Guarded));
    w.drops.clear();
    assert!(use_marker(&mut w, Marker::Den(0)).contains(&Event::DenLooted));
    assert_eq!(w.den(0), Den::Looted);
    let again = use_marker(&mut w, Marker::Den(0));
    assert!(!again.contains(&Event::DenLooted) && !again.contains(&Event::DenClosed));
}

#[test]
fn resting_or_coming_back_fills_the_den_again() {
    let mut w = arrived(Place::Crimson);
    defeat(&mut w, 0);
    use_marker(&mut w, Marker::Den(0));
    use_marker(&mut w, Marker::Campfire(3));
    assert_eq!(w.den(0), Den::Guarded);
    assert!(w.enemies.iter().any(|e| e.den == Some(0)));
}

/// O que caiu de um baú de covil aberto agora.
fn prizes(w: &mut World, den: u8) -> (SwordId, CharmKind) {
    defeat(w, den);
    w.drops.clear();
    w.player.pos = w.map.first(Marker::Den(den)).unwrap() + vec2(0.0, 16.0);
    let events = w.step(&INTERACT);
    let mut blade = armed(&events).first().map(|b| b.id);
    let mut charm = events.iter().find_map(|e| match e {
        Event::Taken {
            item: Item::Amulet(kind),
            ..
        } => Some(*kind),
        _ => None,
    });
    for drop in &w.drops {
        match &drop.prize {
            Prize::Gear(gear) => match gear.item {
                Item::Weapon(id) => blade = Some(id),
                Item::Amulet(k) => charm = Some(k),
                Item::Wear(..) => {}
            },
            Prize::Orb | Prize::Craft(_) => {}
        }
    }
    (
        blade.expect("falta a arma"),
        charm.expect("falta o amuleto"),
    )
}

#[test]
fn every_den_gives_the_champions_level_and_no_exclusive() {
    for place in den_places() {
        for den in dens(place) {
            let mut w = arrived(place);
            let foe = w.enemies.iter().find(|e| e.den == Some(den)).unwrap();
            let level = w.data.foe(foe).level;
            let (blade, _) = prizes(&mut w, den);
            assert!(!blade.exclusive(), "{blade:?}");
            for drop in &w.drops {
                if let Prize::Gear(g) = &drop.prize {
                    assert_eq!(g.level, level);
                }
            }
        }
    }
}

#[test]
fn the_duelist_of_a_den_is_not_the_one_of_the_quest() {
    let mut w = arrived(Place::Graveyard);
    let den = w
        .enemies
        .iter()
        .find(|e| e.kind == EnemyKind::Duelist && e.den.is_some());
    let den = den.unwrap().den.unwrap();
    let events = defeat(&mut w, den);
    assert!(events.contains(&Event::DenOpened));
    assert!(!w.flags.duelist && !w.player.owned.contains(&SwordId::LuaPartida));
    use_marker(&mut w, Marker::Campfire(21));
    let duelists = w.enemies.iter().filter(|e| e.kind == EnemyKind::Duelist);
    assert_eq!(duelists.count(), 2);
}

#[test]
fn a_den_leaves_three_pieces() {
    for place in den_places() {
        for den in dens(place) {
            let mut w = arrived(place);
            prizes(&mut w, den);
            assert_eq!(w.drops.iter().filter(|d| d.prize.equipment().is_some()).count(), 3);
            assert_eq!(w.drops.len(), 6);
            let events = pick_up(&mut w);
            let items: Vec<_> = events
                .iter()
                .filter_map(|e| match e {
                    Event::Taken { item, .. } => Some(*item),
                    _ => None,
                })
                .collect();
            assert_eq!(items.len(), 3);
            assert!(
                items
                    .iter()
                    .any(|i| matches!(i, Item::Wear(..)))
            );
        }
    }
}
