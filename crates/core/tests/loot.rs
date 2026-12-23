//! Gotas de vida, amuletos, raridades e a forja.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::lands::Realm;
use laminas_core::loot::{Charm, CharmKind, ORB_STEPS, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

fn charm(kind: CharmKind, rarity: Rarity) -> Charm {
    Charm { kind, rarity }
}

fn give(w: &mut World, kind: CharmKind, rarity: Rarity, times: u32) {
    for _ in 0..times {
        w.collect(charm(kind, rarity), &mut Vec::new());
    }
}

/// Derruba `count` inimigos longe do jogador e devolve o que deixaram.
fn harvest(kind: EnemyKind, count: usize, lucky: bool) -> Vec<Prize> {
    let mut w = arena(SwordId::VentoRaso);
    if lucky {
        give(&mut w, CharmKind::Luck, Rarity::Legendary, 1);
    }
    for _ in 0..count {
        w.spawn(kind, w.player.pos + vec2(100.0, 0.0));
        w.enemies.last_mut().unwrap().hp = 0.0;
        w.step(&NONE);
    }
    w.drops.iter().map(|d| d.prize).collect()
}

fn charms(prizes: &[Prize]) -> Vec<Charm> {
    let found = prizes.iter().filter_map(|p| match p {
        Prize::Charm(c) => Some(*c),
        Prize::Orb | Prize::Blade(_) => None,
    });
    found.collect()
}

#[test]
fn enemies_drop_charms_and_orbs_at_the_written_chance() {
    let all = harvest(EnemyKind::Acolyte, 2000, false);
    let found = charms(&all);
    let part = |n: usize, of: usize| n as f32 / of as f32;
    let rate = part(found.len(), 2000);
    assert!((0.22..0.30).contains(&rate), "amuletos {rate}");
    // Uma gota some em 25 segundos: só restam as últimas.
    let orbs = all.iter().filter(|p| **p == Prize::Orb).count();
    let orbs = part(orbs, ORB_STEPS as usize);
    assert!((0.20..0.30).contains(&orbs), "gotas {orbs}");
    let rare = found.iter().filter(|c| c.rarity == Rarity::Rare).count();
    let rare = part(rare, found.len());
    assert!((0.16..0.28).contains(&rare), "raros {rare}");
    let best = |c: &&Charm| c.rarity == Rarity::Legendary;
    assert!((1..=45).contains(&found.iter().filter(best).count()));
    // Metade é do tipo preferido, e o resto, só do reino dele.
    let likes = found.iter().filter(|c| c.kind == CharmKind::Fang).count();
    assert!((0.58..0.76).contains(&part(likes, found.len())));
    for kind in CharmKind::ALL {
        let seen = found.iter().any(|c| c.kind == kind);
        assert_eq!(seen, kind.realm() == Realm::Blood, "{kind:?}");
    }
    let lucky = charms(&harvest(EnemyKind::Acolyte, 2000, true)).len();
    assert!(lucky as f32 > found.len() as f32 * 1.4, "{lucky}");
}

#[test]
fn a_charm_waits_on_the_ground_and_flies_to_whoever_comes_close() {
    let mut w = arena(SwordId::VentoRaso);
    let prize = Prize::Charm(charm(CharmKind::Fang, Rarity::Rare));
    w.let_fall(prize, w.player.pos + vec2(100.0, 0.0));
    run(&mut w, NONE, ORB_STEPS * 2);
    assert_eq!(w.drops.len(), 1);
    w.player.pos += vec2(65.0, 0.0);
    let events = run(&mut w, NONE, 30);
    let expected = charm(CharmKind::Fang, Rarity::Rare);
    assert!(events.contains(&Event::Looted(expected)) && w.drops.is_empty());
    assert!(
        w.player.bag.wears(CharmKind::Fang),
        "o primeiro já vai no corpo"
    );
}

#[test]
fn an_orb_only_heals_who_is_hurt() {
    let mut w = arena(SwordId::VentoRaso);
    w.let_fall(Prize::Orb, w.player.pos);
    run(&mut w, NONE, 60);
    assert_eq!(w.drops.len(), 1, "com a vida cheia ela espera");
    w.player.hp = 50.0;
    assert!(w.step(&NONE).contains(&Event::Healed { amount: 10 }));
    assert_eq!((w.player.hp, w.drops.len()), (60.0, 0));
    w.player.hp = w.player.max_hp;
    w.let_fall(Prize::Orb, w.player.pos);
    run(&mut w, NONE, ORB_STEPS);
    assert!(w.drops.is_empty());
}

#[test]
fn worn_charms_change_the_fight() {
    let hit = |rarity: Option<Rarity>| {
        let mut w = arena(SwordId::VentoRaso);
        if let Some(rarity) = rarity {
            give(&mut w, CharmKind::Fang, rarity, 1);
        }
        dummy(&mut w, vec2(15.0, 0.0));
        hits(&tap(&mut w, HEAVY, 60))[0]
    };
    assert!(hit(Some(Rarity::Legendary)) > hit(Some(Rarity::Rare)));
    assert!(hit(Some(Rarity::Rare)) > hit(None));

    let mut w = arena(SwordId::VentoRaso);
    give(&mut w, CharmKind::Shell, Rarity::Rare, 1);
    striking_skeleton(&mut w, 1.0, 1);
    w.step(&NONE);
    assert!((w.player.hp - (100.0 - 24.0 * 0.9)).abs() < 0.01);

    let mut w = arena(SwordId::VentoRaso);
    give(&mut w, CharmKind::Thirst, Rarity::Rare, 1);
    w.player.hp = 50.0;
    w.spawn(EnemyKind::Slime, w.player.pos + vec2(100.0, 0.0));
    w.enemies[0].hp = 0.0;
    w.step(&NONE);
    assert_eq!(w.player.hp, 55.0);
}

#[test]
fn putting_on_and_taking_off_never_heals() {
    let mut w = arena(SwordId::VentoRaso);
    give(&mut w, CharmKind::Heart, Rarity::Rare, 1);
    give(&mut w, CharmKind::Wind, Rarity::Common, 1);
    assert_eq!((w.player.max_hp, w.player.hp), (126.0, 100.0));
    assert_eq!(w.player.max_stamina, 110.0);
    w.player.hp = 120.0;
    assert!(w.wear_charm(CharmKind::Heart));
    assert_eq!((w.player.max_hp, w.player.hp), (100.0, 100.0));
    assert!(w.wear_charm(CharmKind::Heart));
    assert_eq!((w.player.max_hp, w.player.hp), (126.0, 100.0));
}

#[test]
fn only_three_charms_fit_and_only_owned_ones() {
    let mut w = arena(SwordId::VentoRaso);
    assert!(!w.wear_charm(CharmKind::Luck), "não tem");
    for kind in CharmKind::ALL {
        give(&mut w, kind, Rarity::Common, 1);
    }
    assert_eq!(w.player.bag.worn().iter().flatten().count(), 3);
    assert!(!w.wear_charm(CharmKind::Luck), "não cabe");
    assert!(w.wear_charm(CharmKind::Fang));
    assert!(w.wear_charm(CharmKind::Luck));
}

#[test]
fn three_equal_charms_become_a_better_one() {
    let mut w = arena(SwordId::VentoRaso);
    give(&mut w, CharmKind::Heart, Rarity::Common, 2);
    assert_eq!(w.forge_charm(CharmKind::Heart), None);
    give(&mut w, CharmKind::Heart, Rarity::Common, 7);
    for _ in 0..3 {
        let made = Some(charm(CharmKind::Heart, Rarity::Uncommon));
        assert_eq!(w.forge_charm(CharmKind::Heart), made);
    }
    let made = Some(charm(CharmKind::Heart, Rarity::Rare));
    assert_eq!(w.forge_charm(CharmKind::Heart), made);
    assert_eq!(w.player.max_hp, 126.0, "o que está em uso melhora junto");
    give(&mut w, CharmKind::Heart, Rarity::Celestial, 5);
    assert_eq!(w.forge_charm(CharmKind::Heart), None);
}

#[test]
fn charms_survive_the_save_and_old_saves_have_none() {
    let mut w = game(ClassId::Knight, 1);
    give(&mut w, CharmKind::Heart, Rarity::Rare, 2);
    give(&mut w, CharmKind::Luck, Rarity::Common, 1);
    let text = to_text(&w);
    let again = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(again.player.bag, w.player.bag);
    assert_eq!((again.player.max_hp, again.player.hp), (151.0, 151.0));

    let cut = text.find("    charms:").unwrap();
    let old = format!("{})", &text[..cut]);
    let old = from_text(&old, data(), all_lands()).unwrap();
    assert_eq!(old.player.bag, Default::default());

    let stolen = text.replace("Some(Luck)", "Some(Fang)");
    assert_ne!(stolen, text);
    assert!(from_text(&stolen, data(), all_lands()).is_err());
}

#[test]
fn what_is_on_the_ground_stays_after_resting() {
    let mut w = game(ClassId::Ronin, 1);
    go_to(&mut w, Marker::Stone);
    let far = w.map.first(Marker::Stone).unwrap();
    w.let_fall(Prize::Charm(charm(CharmKind::Fang, Rarity::Common)), far);
    use_marker(&mut w, Marker::Campfire(2));
    assert_eq!(w.drops.len(), 1);
}

fn wearing(kinds: [CharmKind; 3]) -> World {
    let mut w = arena(SwordId::VentoRaso);
    for kind in kinds {
        give(&mut w, kind, Rarity::Common, 1);
    }
    w
}

#[test]
fn two_charms_of_a_realm_add_a_little_and_three_change_the_fight() {
    use CharmKind::*;
    let mixed = wearing([Shell, Fang, Heart]).player.bonus;
    assert!(!(mixed.sparks || mixed.feast || mixed.venom));
    let pair = wearing([Shell, Wind, Heart]).player.bonus;
    assert!((pair.shield - mixed.shield - 0.04).abs() < 1e-6);
    assert!(!pair.sparks);
    assert!(wearing([Shell, Wind, Ember]).player.bonus.sparks);
    assert!(wearing([Fang, Thirst, Tear]).player.bonus.feast);
    assert!(wearing([Heart, Luck, Scale]).player.bonus.venom);
    for realm in Realm::ALL {
        assert_eq!(CharmKind::of(realm).count(), 3);
    }
}

#[test]
fn three_of_the_forge_answer_a_parry_with_sparks() {
    use CharmKind::*;
    let burnt = |kinds| {
        // Só a rapieira apara sem depender do instante exato.
        let mut w = arena(SwordId::Agulha);
        for kind in kinds {
            give(&mut w, kind, Rarity::Common, 1);
        }
        w.spawn(EnemyKind::Slime, w.player.pos + vec2(0.0, 30.0));
        striking_skeleton(&mut w, 1.0, 1);
        let events = run(&mut w, GUARD, 2);
        assert!(events.iter().any(|e| matches!(e, Event::Parried)));
        w.enemies[0].hp < 30.0
    };
    assert!(burnt([Shell, Wind, Ember]));
    assert!(!burnt([Shell, Wind, Heart]));
}

#[test]
fn three_of_the_venom_poison_with_heavy_blows() {
    use CharmKind::*;
    let lost = |kinds| {
        let mut w = wearing(kinds);
        dummy(&mut w, vec2(15.0, 0.0));
        tap(&mut w, HEAVY, 200);
        100_000.0 - w.enemies[0].hp
    };
    let (plain, full) = (lost([Heart, Luck, Shell]), lost([Heart, Luck, Scale]));
    assert!(plain > 0.0 && full > plain * 1.2, "{plain} e {full}");
}

#[test]
fn three_of_the_blood_leave_many_more_drops_of_life() {
    use CharmKind::*;
    let orbs = |kinds| {
        let mut w = wearing(kinds);
        for _ in 0..300 {
            w.spawn(EnemyKind::Wolf, w.player.pos + vec2(100.0, 0.0));
            w.enemies.last_mut().unwrap().hp = 0.0;
            w.step(&NONE);
        }
        w.drops.iter().filter(|d| d.prize == Prize::Orb).count()
    };
    let (plain, full) = (orbs([Fang, Thirst, Heart]), orbs([Fang, Thirst, Tear]));
    assert!(full > plain * 2, "{plain} e {full}");
}
