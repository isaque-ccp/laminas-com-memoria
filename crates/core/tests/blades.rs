//! As armas que caem: de onde, com que raridade, a forja e o que cada reino faz.

mod common;

use common::*;
use laminas_core::blades::{Blade, exclusive_of};
use laminas_core::data::{ClassId, EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::EnemyState;
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::progress::lesson;
use laminas_core::save::{from_text, to_text};
use laminas_core::soul::SIP;
use laminas_core::world::{Echo, Event, World};

fn give(w: &mut World, id: SwordId, rarity: Rarity, times: u32) {
    for _ in 0..times {
        w.collect_blade(Blade { id, rarity }, &mut Vec::new());
    }
}

/// Derruba `count` inimigos longe do jogador e devolve as armas que ficaram no chão.
fn harvest(w: &mut World, kind: EnemyKind, count: usize) -> Vec<Blade> {
    w.enemies.clear();
    for _ in 0..count {
        w.player.hp = w.player.max_hp;
        w.spawn(kind, w.player.pos + vec2(100.0, 0.0));
        w.enemies.last_mut().unwrap().hp = 0.0;
        w.step(&NONE);
    }
    let blades = w.drops.iter().filter_map(|d| match d.prize {
        Prize::Blade(blade) => Some(blade),
        _ => None,
    });
    blades.collect()
}

#[test]
fn each_realm_drops_its_own_weapons_and_never_the_one_of_the_boss() {
    for (place, kind, realm) in [
        (Place::Forge, EnemyKind::Guard, Realm::Forge),
        (Place::Palace, EnemyKind::Acolyte, Realm::Blood),
        (Place::Swamp, EnemyKind::Toad, Realm::Venom),
    ] {
        let mut w = inside(place, ClassId::Ronin, 3);
        let found = harvest(&mut w, kind, 3000);
        let rate = found.len() as f32 / 3000.0;
        assert!((0.10..0.17).contains(&rate), "{kind:?}: {rate}");
        for id in SwordId::ALL {
            let fell = found.iter().any(|b| b.id == id);
            let should = id.realm() == Some(realm) && !id.exclusive();
            assert_eq!(fell, should, "{id:?} em {place:?}");
        }
        let common = found.iter().filter(|b| b.rarity <= Rarity::Uncommon);
        assert!(
            common.count() * 3 > found.len() * 2,
            "mais de dois terços comuns ou incomuns"
        );
    }
}

#[test]
fn outside_the_realms_only_copies_of_what_was_already_earned_fall() {
    let mut w = game(ClassId::Ronin, 3);
    w.player.pos = w.map.first(Marker::Smith).unwrap();
    let found = harvest(&mut w, EnemyKind::Wolf, 2000);
    assert!(!found.is_empty());
    assert!(found.iter().all(|b| b.id == SwordId::VentoRaso));
}

#[test]
fn a_boss_always_leaves_a_good_weapon_and_the_fifth_win_brings_the_exclusive_one() {
    let mut first = [0; 5];
    for seed in 1..=60 {
        let mut w = inside(Place::Palace, ClassId::Ronin, seed);
        w.flags.bragar = true;
        let hers = exclusive_of(EnemyKind::Akane).unwrap();
        for win in 1..=5 {
            w.enemies.clear();
            w.spawn(EnemyKind::Akane, w.player.pos + vec2(60.0, 0.0));
            w.enemies[0].hp = 0.0;
            let blades = armed(&w.step(&NONE));
            assert_eq!(blades.len(), 1);
            assert_eq!(blades[0].id.realm(), Some(Realm::Blood));
            assert!(blades[0].rarity >= Rarity::Rare);
            assert_eq!(w.tallies[1].wins, win);
            if blades[0].id == hers {
                first[win as usize - 1] += 1;
                break;
            }
        }
        assert!(w.player.owned.contains(&hers), "partida {seed}");
    }
    println!("vitória em que ela veio: {first:?}");
    assert!((6..=26).contains(&first[0]), "{first:?}");
}

#[test]
fn bragar_can_be_called_again() {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar);
    body.unwrap().hp = 0.0;
    assert!(w.step(&NONE).contains(&Event::BossDefeated));
    assert!(use_marker(&mut w, Marker::Arena).contains(&Event::Rematch));
    w.player.pos = w.map.first(Marker::Arena).unwrap() + vec2(0.0, 40.0);
    w.step(&NONE);
    assert!(w.arena_locked && w.boss.is_some());
    let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar);
    body.unwrap().hp = 0.0;
    let events = w.step(&NONE);
    assert_eq!(armed(&events).len(), 1);
    assert!(!w.arena_locked && w.tallies[0].wins == 2);
}

#[test]
fn castle_guards_only_come_back_after_their_boss_falls() {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    let guards = |w: &World| {
        w.enemies
            .iter()
            .filter(|e| e.kind.vassal().is_some())
            .count()
    };
    let fire = Marker::Campfire(w.last_campfire);
    assert_eq!(guards(&w), 2);
    w.flags.vassals[0] = true;
    use_marker(&mut w, fire);
    assert_eq!(guards(&w), 1);
    w.flags.bragar = true;
    use_marker(&mut w, fire);
    assert_eq!(guards(&w), 2);
    assert!(w.map.seal_open(0) && w.map.seal_open(1), "as grades ficam");
}

#[test]
fn a_better_rarity_hits_harder() {
    let hit = |rarity| {
        let mut w = arena(SwordId::QuebraMuro);
        give(&mut w, SwordId::QuebraMuro, rarity, 1);
        dummy(&mut w, vec2(15.0, 0.0));
        hits(&tap(&mut w, LIGHT, 60))[0]
    };
    assert_eq!(Rarity::ALL.map(hit), [20, 21, 22, 24, 26, 28, 31]);
}

#[test]
fn three_equal_weapons_become_a_better_one_and_keep_the_mastery() {
    let mut w = arena(SwordId::VentoRaso);
    give(&mut w, SwordId::Podadeira, Rarity::Common, 2);
    w.player.gain_sword_xp(SwordId::Podadeira, 100);
    let memory = w.player.memory(SwordId::Podadeira);
    assert_eq!(w.player.forge_sword(SwordId::Podadeira), None);
    give(&mut w, SwordId::Podadeira, Rarity::Common, 1);
    let made = Blade {
        id: SwordId::Podadeira,
        rarity: Rarity::Uncommon,
    };
    assert_eq!(w.player.forgeable_sword(made.id), Some(Rarity::Uncommon));
    assert_eq!(w.player.forge_sword(made.id), Some(made));
    assert_eq!(w.player.rarity(made.id), Rarity::Uncommon);
    assert_eq!(w.player.memory(made.id), memory);
    let mine = w.player.owned.iter().filter(|id| **id == made.id);
    assert_eq!(mine.count(), 1, "repetida não ocupa outro lugar");
}

#[test]
fn rarities_survive_the_save_and_old_swords_become_rare() {
    let mut w = game(ClassId::Knight, 1);
    give(&mut w, SwordId::Mandibula, Rarity::Legendary, 2);
    w.tallies[0].dry = 3;
    let text = to_text(&w);
    let again = from_text(&text, data(), all_lands()).unwrap();
    for id in SwordId::ALL {
        for rarity in Rarity::ALL {
            let (a, b) = (again.player.copies(id, rarity), w.player.copies(id, rarity));
            assert_eq!(a, b, "{id:?}");
        }
    }
    assert_eq!(again.tallies, w.tallies);
    let old = from_text(&before_rarities(&text), data(), all_lands()).unwrap();
    assert_eq!(old.player.rarity(SwordId::VentoRaso), Rarity::Rare);
}

fn echoes(events: &[Event], kind: Echo) -> usize {
    let same = |e: &&Event| matches!(e, Event::Echo { echo, .. } if *echo == kind);
    events.iter().filter(same).count()
}

#[test]
fn each_realm_leaves_its_mark() {
    for id in SwordId::ALL {
        let mut w = arena(id);
        w.player.hp = 50.0;
        dummy(&mut w, vec2(15.0, 0.0));
        let events = tap(&mut w, LIGHT, 200);
        let healed = w.player.hp > 50.0;
        let area = id.realm().filter(|_| !id.exclusive());
        assert_eq!(
            echoes(&events, Echo::Ember) > 0,
            id.realm() == Some(Realm::Forge),
            "{id:?}"
        );
        assert_eq!(
            echoes(&events, Echo::Venom) > 0,
            id.realm() == Some(Realm::Venom),
            "{id:?}"
        );
        assert_eq!(healed, area == Some(Realm::Blood), "{id:?}");
    }
}

#[test]
fn the_blood_weapons_only_sip_now_and_then() {
    let mut w = arena(SwordId::FerraoRubro);
    w.player.hp = 10.0;
    dummy(&mut w, vec2(15.0, 0.0));
    for step in 0..20 * 60 {
        w.player.pos = w.map.center();
        w.enemies[0].pos = w.player.pos + vec2(15.0, 0.0);
        w.step(if step % 2 == 0 { &LIGHT } else { &NONE });
    }
    let healed = w.player.hp - 10.0;
    // Em 20 segundos batendo sem parar, no máximo cinco goles.
    let sip = w.player.max_hp * SIP;
    assert!(healed >= sip * 4.0 && healed <= sip * 5.5, "{healed}");
}

#[test]
fn the_lance_reaches_far_pierces_and_sweeps() {
    let lance = SwordId::LancaDoPortao;
    let mut w = arena(lance);
    assert_eq!(w.data.sword(lance).kind, SwordKind::Lance);
    dummy(&mut w, vec2(20.0, 0.0));
    dummy(&mut w, vec2(40.0, 0.0));
    let beside = dummy(&mut w, vec2(0.0, 26.0));
    let events = tap(&mut w, LIGHT, 60);
    assert_eq!(hits(&events).len(), 2, "atravessa os dois da frente");
    // O terceiro golpe pega também quem está do lado.
    let before = w.enemies[beside].hp;
    for step in 0..120 {
        w.player.pos = w.map.center();
        w.step(if step % 2 == 0 { &LIGHT } else { &NONE });
    }
    assert!(w.enemies[beside].hp < before);
}

#[test]
fn the_shaft_of_the_lance_holds_part_of_a_blow() {
    let mut w = arena(SwordId::LancaDoPortao);
    run(&mut w, GUARD, 60);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&GUARD);
    assert!(events.contains(&Event::Blocked), "{events:?}");
    let lost = w.player.max_hp - w.player.hp;
    assert!((lost - 24.0 * 0.35).abs() < 0.01, "{lost}");
}

#[test]
fn weak_enemies_teach_less_to_who_is_far_above() {
    assert_eq!(lesson(100, 10, 3), 100);
    assert_eq!(lesson(100, 10, 15), 100);
    assert_eq!(lesson(100, 10, 17), 76);
    assert_eq!(lesson(100, 1, 40), 10);
}

#[test]
fn a_burning_enemy_stops_burning() {
    let mut w = arena(SwordId::Juramento);
    let foe = dummy(&mut w, vec2(15.0, 0.0));
    tap(&mut w, LIGHT, 40);
    assert!(w.enemies[foe].burning > 0);
    run(&mut w, NONE, 200);
    assert_eq!(w.enemies[foe].burning, 0);
    assert!(matches!(w.enemies[foe].state, EnemyState::Recover { .. }));
}
