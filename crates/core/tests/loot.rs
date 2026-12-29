//! Gotas de vida, amuletos e raridades.

mod common;

use common::*;
use laminas_core::gear::AffixKind;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::{Family, Gear, Slot};
use laminas_core::lands::Realm;
use laminas_core::loot::{Charm, CharmKind, ORB_STEPS, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

fn charm(kind: CharmKind, rarity: Rarity) -> Charm {
    Charm { kind, rarity }
}

fn give(w: &mut World, kind: CharmKind, rarity: Rarity, times: u32) {
    for _ in 0..times {
        let g = Gear::plain(0, Item::Amulet(kind), rarity);
        w.collect_gear(g, &mut vec![]);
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
    w.drops.iter().map(|d| d.prize.clone()).collect()
}

fn charms(prizes: &[Prize]) -> Vec<Charm> {
    let found = prizes.iter().filter_map(|p| match p.equipment()? {
        (Item::Amulet(kind), rarity) => Some(charm(kind, rarity)),
        _ => None,
    });
    found.collect()
}

#[test]
fn enemies_drop_charms_and_orbs_at_the_written_chance() {
    // Com metade da chance, dobramos as derrotas para manter a amostra de amuletos.
    const N: usize = 4000;
    let all = harvest(EnemyKind::Acolyte, N, false);
    let found = charms(&all);
    let part = |n: usize, of: usize| n as f32 / of as f32;
    let rate = part(found.len(), N);
    assert!((0.11..0.15).contains(&rate), "amuletos {rate}");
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
    let lucky = charms(&harvest(EnemyKind::Acolyte, N, true)).len();
    assert!(lucky as f32 > found.len() as f32 * 1.4, "{lucky}");
}

#[test]
fn a_charm_waits_on_the_ground_until_it_is_picked_up() {
    let mut w = arena(SwordId::VentoRaso);
    let prize = Prize::Gear(w.roll_gear(Item::Amulet(CharmKind::Fang), Rarity::Rare));
    w.let_fall(prize, w.player.pos + vec2(100.0, 0.0));
    run(&mut w, NONE, ORB_STEPS * 2);
    assert_eq!(w.drops.len(), 1);
    let events = pick_up(&mut w);
    let g = w.player.worn(Slot::Amulet).unwrap();
    assert!(
        events.contains(&Event::Taken {
            gear: g.id,
            item: Item::Amulet(CharmKind::Fang),
            rarity: Rarity::Rare,
            new: true
        }) && w.drops.is_empty()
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
    assert_eq!(w.player.max_stamina, 100.0);
    w.player.hp = 120.0;
    assert!(w.take_off(Slot::Amulet));
    assert_eq!((w.player.max_hp, w.player.hp), (100.0, 100.0));
    assert!(w.wear(w.player.current(Item::Amulet(CharmKind::Heart)).unwrap()));
    assert_eq!((w.player.max_hp, w.player.hp), (126.0, 100.0));
}

#[test]
fn only_one_charm_fits_and_only_owned_ones() {
    let mut w = arena(SwordId::VentoRaso);
    assert!(!w.wear(99));
    for kind in CharmKind::ALL {
        give(&mut w, kind, Rarity::Common, 1);
    }
    assert_eq!(
        w.player.worn(Slot::Amulet).unwrap().item,
        Item::Amulet(CharmKind::Fang)
    );
    assert!(w.wear(w.player.current(Item::Amulet(CharmKind::Luck)).unwrap()));
    assert_eq!(
        w.player.worn(Slot::Amulet).unwrap().item,
        Item::Amulet(CharmKind::Luck)
    );
}

#[test]
fn charms_survive_the_save() {
    let mut w = game(ClassId::Knight, 1);
    give(&mut w, CharmKind::Heart, Rarity::Rare, 2);
    give(&mut w, CharmKind::Luck, Rarity::Common, 1);
    let text = to_text(&w);
    let again = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(again.player.gear(), w.player.gear());
    assert_eq!(again.player.worn(Slot::Amulet), w.player.worn(Slot::Amulet));
    assert_eq!((again.player.max_hp, again.player.hp), (151.0, 151.0));
}

#[test]
fn what_is_on_the_ground_stays_after_resting() {
    let mut w = game(ClassId::Ronin, 1);
    go_to(&mut w, Marker::Stone);
    let far = w.map.first(Marker::Stone).unwrap();
    let g = w.roll_gear(Item::Amulet(CharmKind::Fang), Rarity::Common);
    w.let_fall(Prize::Gear(g), far);
    use_marker(&mut w, Marker::Campfire(2));
    assert_eq!(w.drops.len(), 1);
}

fn wearing(sword: SwordId, realm: Realm, n: usize) -> World {
    let mut w = arena(sword);
    for (i, slot) in Slot::ALL.into_iter().take(n).enumerate() {
        w.collect_gear(
            Gear::plain(
                i as u32,
                Item::Wear(slot, Family::of(Some(realm))),
                Rarity::Common,
            ),
            &mut vec![],
        );
    }
    w
}

#[test]
fn two_pieces_of_a_realm_add_a_little_and_four_change_the_fight() {
    for realm in Realm::ALL {
        assert_eq!(CharmKind::of(realm).count(), 3);
    }
    let bonus = |n| wearing(SwordId::Agulha, Realm::Forge, n).player.bonus;
    let guard = |n| bonus(n).sheet.get(AffixKind::Guard);
    assert_eq!(guard(2) - guard(1), 0.04);
    assert!(!bonus(3).sparks && bonus(4).sparks);
}

#[test]
fn four_of_the_forge_answer_a_parry_with_sparks() {
    let burnt = |n| {
        let mut w = wearing(SwordId::Agulha, Realm::Forge, n);
        w.spawn(EnemyKind::Slime, w.player.pos + vec2(0.0, 30.0));
        striking_skeleton(&mut w, 1.0, 1);
        let events = run(&mut w, GUARD, 2);
        assert!(events.iter().any(|e| matches!(e, Event::Parried)));
        w.enemies[0].hp < 30.0
    };
    assert!(burnt(4));
    assert!(!burnt(3));
}

#[test]
fn four_of_the_venom_poison_with_heavy_blows() {
    let lost = |kinds| {
        let mut w = wearing(SwordId::VentoRaso, Realm::Venom, kinds);
        dummy(&mut w, vec2(15.0, 0.0));
        tap(&mut w, HEAVY, 200);
        100_000.0 - w.enemies[0].hp
    };
    let (plain, full) = (lost(3), lost(4));
    assert!(plain > 0.0 && full > plain * 1.2, "{plain} e {full}");
}

#[test]
fn four_of_the_blood_leave_many_more_drops_of_life() {
    let orbs = |kinds| {
        let mut w = wearing(SwordId::VentoRaso, Realm::Blood, kinds);
        for _ in 0..300 {
            w.spawn(EnemyKind::Wolf, w.player.pos + vec2(100.0, 0.0));
            w.enemies.last_mut().unwrap().hp = 0.0;
            w.step(&NONE);
        }
        w.drops.iter().filter(|d| d.prize == Prize::Orb).count()
    };
    let (plain, full) = (orbs(3), orbs(4));
    assert!(full > plain * 2, "{plain} e {full}");
}
