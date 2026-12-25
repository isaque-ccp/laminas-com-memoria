//! As sete classes, as cinco armas do viajante, onde elas caem e o que guardam de onde vieram.

mod common;

use std::collections::HashSet;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::MAX_DOSES;
use laminas_core::field::WaveKind;
use laminas_core::gear::{Gear, GearId, compare};
use laminas_core::lands::{Lands, Place, Realm};
use laminas_core::loot::{Prize, Rarity};
use laminas_core::map::{Map, Marker};
use laminas_core::math::{Dir8, vec2};
use laminas_core::modifier::ModId;
use laminas_core::rules::Rule;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

const NEW: [SwordId; 5] = [
    SwordId::DuasIrmas,
    SwordId::FimDeTarde,
    SwordId::VelaDeOsso,
    SwordId::CaminhoLongo,
    SwordId::MaosVazias,
];
const OLD_CLASSES: [ClassId; 3] = [ClassId::Ronin, ClassId::Knight, ClassId::Berserker];
const SMITH: [SwordId; 3] = [SwordId::VentoRaso, SwordId::QuebraMuro, SwordId::Agulha];

fn ranged(id: SwordId) -> bool {
    matches!(id, SwordId::FimDeTarde | SwordId::VelaDeOsso)
}

/// Uma partida nova, com a primeira arma que o ferreiro dá à classe.
fn start(class: ClassId, seed: u64) -> World {
    let mut w = World::new_game(data(), all_lands(), class, seed);
    assert!(w.choose_starter(class.starters()[0]));
    w
}

fn standing_in(place: Place, class: ClassId, seed: u64) -> World {
    let mut w = start(class, seed);
    cross(&mut w, place);
    w
}

/// As armas entre o que está no chão, que é varrido.
fn swept(w: &mut World) -> Vec<Gear> {
    let drops = std::mem::take(&mut w.drops);
    let gear = drops.into_iter().filter_map(|d| match d.prize {
        Prize::Gear(gear) if gear.sword().is_some() => Some(gear),
        _ => None,
    });
    gear.collect()
}

/// Derruba `count` inimigos longe do jogador e devolve as armas que deixaram.
fn blades(w: &mut World, kind: EnemyKind, count: usize) -> Vec<Gear> {
    let mut found = Vec::new();
    for _ in 0..count {
        w.enemies.clear();
        w.spawn(kind, w.player.pos + vec2(100.0, 0.0));
        w.enemies.last_mut().unwrap().hp = 0.0;
        w.step(&NONE);
        found.extend(swept(w));
    }
    found
}

fn names(found: &[Gear]) -> HashSet<SwordId> {
    found.iter().filter_map(Gear::sword).collect()
}

/// Guarda uma peça sem status nem efeito, nascida onde se pede.
fn give(w: &mut World, id: SwordId, rarity: Rarity, origin: Option<Realm>) -> GearId {
    let mut gear = w.roll_gear(Item::Weapon(id), rarity);
    (gear.affixes, gear.effect, gear.origin) = (Vec::new(), None, origin);
    let piece = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    piece
}

fn arena_of(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(data(), class, sword, 1);
    w.player.facing = Dir8::Right;
    w
}

#[test]
fn seven_classes_start_with_their_own_life_and_weapon() {
    let expected = [
        (ClassId::Ronin, "Ronin", 100.0, SwordId::VentoRaso),
        (ClassId::Knight, "Cavaleiro", 125.0, SwordId::VentoRaso),
        (ClassId::Berserker, "Berserker", 110.0, SwordId::VentoRaso),
        (ClassId::Assassin, "Assassino", 90.0, SwordId::DuasIrmas),
        (ClassId::Archer, "Arqueiro", 95.0, SwordId::FimDeTarde),
        (ClassId::Mage, "Mago", 85.0, SwordId::VelaDeOsso),
        (ClassId::Monk, "Monge", 105.0, SwordId::MaosVazias),
    ];
    assert_eq!(ClassId::ALL, expected.map(|row| row.0));
    for (class, name, hp, weapon) in expected {
        let w = start(class, 1);
        let def = w.data.class(class);
        assert_eq!((def.name.as_str(), def.base_hp), (name, hp));
        assert_eq!((w.player.hp, w.player.max_hp), (hp, hp));
        assert_eq!(w.player.sword(), Some(weapon), "{class:?}");
        assert_eq!(w.player.rule, Rule::default());
    }
}

#[test]
fn the_smith_offers_the_three_of_the_class() {
    use SwordId::*;
    let new = [
        (ClassId::Assassin, [DuasIrmas, Agulha, VentoRaso]),
        (ClassId::Archer, [FimDeTarde, Agulha, VentoRaso]),
        (ClassId::Mage, [VelaDeOsso, VentoRaso, QuebraMuro]),
        (ClassId::Monk, [MaosVazias, CaminhoLongo, QuebraMuro]),
    ];
    for (class, three) in OLD_CLASSES.map(|c| (c, SMITH)).into_iter().chain(new) {
        assert_eq!(class.starters(), three, "{class:?}");
        let kinds = three.map(|id| data().sword(id).kind);
        assert_eq!(class.kinds(), kinds, "{class:?}");
        for id in SwordId::ALL {
            let mut w = World::new_game(data(), all_lands(), class, 1);
            assert_eq!(w.choose_starter(id), three.contains(&id), "{class:?} {id:?}");
        }
    }
    // As outras duas ficam nos baús, na ordem da oferta, seja qual for a escolhida.
    let mut w = World::new_game(data(), all_lands(), ClassId::Monk, 1);
    assert!(w.choose_starter(CaminhoLongo));
    for (chest, sword) in [(0, MaosVazias), (1, QuebraMuro)] {
        use_marker(&mut w, Marker::Chest(chest));
        assert!(beat_trial(&mut w).contains(&Event::SwordFound(sword)));
    }
}

#[test]
fn the_mage_starts_with_two_skills_and_two_slots() {
    use SkillId::{BolaDeFogo, PrisaoDeGelo};
    for (chosen, other) in [(BolaDeFogo, PrisaoDeGelo), (PrisaoDeGelo, BolaDeFogo)] {
        let mut w = start(ClassId::Mage, 1);
        assert!(w.owes_build());
        assert_eq!(w.player.open_slots(), 2);
        assert!(w.player.knows(BolaDeFogo) && w.player.knows(PrisaoDeGelo));
        let form = if chosen == BolaDeFogo { ModId::Leque } else { ModId::Pavio };
        assert!(w.start_build(chosen, form));
        assert!(!w.owes_build() && !w.start_build(other, ModId::Brasa));
        assert_eq!(w.player.loadout.slots, [Some(chosen), Some(other), None]);
        assert_eq!(w.player.loadout.fits[0].form, Some(form));
        for (level, open) in [(1, 2), (6, 2), (13, 2), (14, 3)] {
            w.player.level = level;
            assert_eq!(w.player.open_slots(), open, "nível {level}");
        }
        w.player.level = 1;
        let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
        assert_eq!(again.player.loadout, w.player.loadout);
    }
}

#[test]
fn others_keep_their_slots() {
    for class in ClassId::ALL.into_iter().filter(|&c| c != ClassId::Mage) {
        let mut w = start(class, 1);
        let [first, second] = SkillId::of_class(class);
        for (level, open) in [(1, 1), (5, 1), (6, 2), (13, 2), (14, 3)] {
            w.player.level = level;
            assert_eq!(w.player.open_slots(), open, "{class:?} no {level}");
            assert_eq!(w.player.knows(first), level >= 4);
            assert_eq!(w.player.knows(second), level >= 4);
        }
        w.player.level = 1;
        assert!(w.start_build(first, fitting(first)));
        assert_eq!(w.player.loadout.slots, [Some(first), None, None], "{class:?}");
    }
}

/// Um modificador que a skill aceita.
fn fitting(skill: SkillId) -> ModId {
    ModId::ALL.into_iter().find(|m| m.fits(skill)).unwrap()
}

#[test]
fn traveler_weapons_are_born_from_the_realm_they_fall_in() {
    for id in SwordId::ALL {
        assert_eq!(id.traveler(), NEW.contains(&id), "{id:?}");
        if id.traveler() {
            assert_eq!((id.realm(), id.exclusive()), (None, false));
        }
    }
    for (place, kind, realm) in [
        (Place::Forest, EnemyKind::Wolf, None),
        (Place::Ruins, EnemyKind::Skeleton, Some(Realm::Forge)),
        (Place::Crimson, EnemyKind::Acolyte, Some(Realm::Blood)),
        (Place::Swamp, EnemyKind::Toad, Some(Realm::Venom)),
    ] {
        let mut w = standing_in(place, ClassId::Archer, 3);
        let found = blades(&mut w, kind, 1500);
        for gear in &found {
            let id = gear.sword().unwrap();
            assert_eq!(gear.origin, realm.filter(|_| id.traveler()), "{id:?} em {place:?}");
        }
        assert!(found.iter().any(|g| g.origin == realm && g.sword().unwrap().traveler()));
    }
}

#[test]
fn a_piece_of_a_realm_is_as_strong_as_the_weapons_there() {
    let data = data();
    let pace = |id: SwordId| data.sword(id).base / data.sword(id).light_s;
    let smith = pace(SwordId::VentoRaso);
    for id in NEW {
        let part = if ranged(id) { 0.7 } else { 1.0 };
        let piece = |origin| Gear {
            origin,
            ..Gear::plain(0, Item::Weapon(id), Rarity::Common)
        };
        assert!((pace(id) / (smith * part) - 1.0).abs() < 0.01, "{id:?} do ferreiro");
        assert_eq!(piece(None).strength(), 1.0);
        for realm in Realm::ALL {
            let common: Vec<f32> = SwordId::of(realm).filter(|s| !s.exclusive()).map(pace).collect();
            let there = common.iter().sum::<f32>() / common.len() as f32;
            let mine = pace(id) * piece(Some(realm)).strength();
            assert!((mine / (there * part) - 1.0).abs() < 0.01, "{id:?} {realm:?}: {mine}");
        }
    }
}

#[test]
fn a_piece_of_a_realm_has_the_effect_of_the_realm() {
    for id in NEW {
        for origin in [None, Some(Realm::Forge), Some(Realm::Blood), Some(Realm::Venom)] {
            let mut w = arena_of(ClassId::Ronin, SwordId::VentoRaso);
            let piece = give(&mut w, id, Rarity::Common, origin);
            assert!(w.player.equip_gear(0, piece));
            assert_eq!(w.player.realm_of(id), origin);
            w.player.hp = 50.0;
            dummy(&mut w, vec2(15.0, 0.0));
            let events = tap(&mut w, LIGHT, 200);
            let echo = |kind| {
                let same = |e: &Event| matches!(e, Event::Echo { echo, .. } if *echo == kind);
                events.iter().any(same)
            };
            assert!(!hits(&events).is_empty(), "{id:?}");
            assert_eq!(echo(Echo::Ember), origin == Some(Realm::Forge), "{id:?} {origin:?}");
            assert_eq!(echo(Echo::Venom), origin == Some(Realm::Venom), "{id:?} {origin:?}");
            assert_eq!(w.player.hp > 50.0, origin == Some(Realm::Blood), "{id:?} {origin:?}");
        }
    }
    // As antigas continuam com o reino delas, tenha ou não a peça um.
    let w = arena_of(ClassId::Ronin, SwordId::Podadeira);
    assert_eq!(w.player.realm_of(SwordId::Podadeira), Some(Realm::Blood));
    assert_eq!(w.player.realm_of(SwordId::VentoRaso), None);
}

#[test]
fn the_finisher_of_a_realm_piece_leaves_the_mark_of_the_realm() {
    let mut w = arena_of(ClassId::Ronin, SwordId::VentoRaso);
    let piece = give(&mut w, SwordId::DuasIrmas, Rarity::Common, Some(Realm::Venom));
    assert!(w.player.equip_gear(0, piece));
    let n = dummy_of(&mut w, EnemyKind::Skeleton, vec2(30.0, 0.0));
    w.enemies[n].state = laminas_core::enemy::EnemyState::Stunned { left: 500 };
    tap(&mut w, HEAVY, 40);
    assert_eq!(w.enemies[n].doses, MAX_DOSES);
}

#[test]
fn they_fall_everywhere_even_if_never_owned() {
    let all: HashSet<SwordId> = NEW.into_iter().collect();
    for (place, kind) in [
        (Place::Forest, EnemyKind::Slime),
        (Place::Ruins, EnemyKind::Skeleton),
        (Place::Crimson, EnemyKind::Leech),
        (Place::Swamp, EnemyKind::Viper),
    ] {
        // Um Ronin, que não recebe nenhuma delas do ferreiro.
        let mut w = standing_in(place, ClassId::Ronin, 5);
        let found = names(&blades(&mut w, kind, 1500));
        assert!(all.is_subset(&found), "{place:?}: {found:?}");
    }
}

#[test]
fn they_come_from_dens_and_the_extras_of_boss_chests() {
    let all: HashSet<SwordId> = NEW.into_iter().collect();
    for (place, kind) in [
        (Place::Forest, EnemyKind::Wolf),
        (Place::Ruins, EnemyKind::Skeleton),
    ] {
        let mut w = standing_in(place, ClassId::Ronin, 7);
        let at = w.map.find(Marker::Den(0))[0];
        let mut found = Vec::new();
        for _ in 0..200 {
            w.enemies.clear();
            w.spawn_champion(kind, at, 0);
            w.enemies.last_mut().unwrap().hp = 0.0;
            w.step(&NONE);
            w.drops.clear();
            w.player.pos = at + vec2(0.0, 16.0);
            w.enemies.clear();
            w.step(&INTERACT);
            found.extend(swept(&mut w));
        }
        assert!(all.is_subset(&names(&found)), "{place:?}: {:?}", names(&found));
        let realm = place.realm();
        for gear in found.iter().filter(|g| g.sword().unwrap().traveler()) {
            assert_eq!(gear.origin, realm, "{place:?}");
        }
    }
    let mut extras = HashSet::new();
    for seed in 0..200 {
        let mut w = standing_in(Place::Forge, ClassId::Ronin, seed);
        w.enemies.clear();
        w.spawn(EnemyKind::Bragar, w.player.pos + vec2(100.0, 0.0));
        w.enemies.last_mut().unwrap().hp = 0.0;
        for event in w.step(&NONE) {
            let Event::Treasure(t) = event else { continue };
            // A garantida do chefe continua sendo uma das antigas do reino dele.
            let Item::Weapon(prize) = t.rewards[0].item else {
                panic!("o baú começa pela arma")
            };
            assert!(!prize.traveler() && prize.realm() == Some(Realm::Forge), "{prize:?}");
            for reward in &t.rewards[1..] {
                let gear = w.player.gear_by(reward.piece).unwrap();
                if let Some(id) = gear.sword().filter(|id| id.traveler()) {
                    assert_eq!(gear.origin, Some(Realm::Forge));
                    extras.insert(id);
                }
            }
        }
    }
    assert_eq!(extras, all);
}

#[test]
fn half_of_the_weapons_fit_the_class() {
    // Nas Ruínas podem cair três antigas e as cinco novas. A metade que vem para a classe sai das
    // famílias dela; a outra, de qualquer uma das oito.
    for (class, of_eight) in [(ClassId::Archer, 3.0), (ClassId::Monk, 2.0), (ClassId::Ronin, 2.0)] {
        let mut w = standing_in(Place::Ruins, class, 11);
        let found = blades(&mut w, EnemyKind::Skeleton, 12_000);
        let kinds = class.kinds();
        let fits = found.iter().filter(|g| {
            let kind: SwordKind = w.data.sword(g.sword().unwrap()).kind;
            kinds.contains(&kind)
        });
        let part = fits.count() as f32 / found.len() as f32;
        let expected = 0.5 + 0.5 * of_eight / 8.0;
        assert!((part - expected).abs() < 0.035, "{class:?}: {part} e {expected}");
    }
}

#[test]
fn missing_starters_fall_in_the_forest_after_both_chests() {
    use SwordId::*;
    for (class, missing) in [
        (ClassId::Monk, vec![VentoRaso, Agulha]),
        (ClassId::Assassin, vec![QuebraMuro]),
        (ClassId::Mage, vec![Agulha]),
        (ClassId::Ronin, vec![]),
    ] {
        let mut w = standing_in(Place::Forest, class, 13);
        let old = |found: Vec<Gear>| -> HashSet<SwordId> {
            names(&found).into_iter().filter(|id| !id.traveler()).collect()
        };
        let owned: HashSet<SwordId> = w.player.owned.iter().copied().filter(|id| !id.traveler()).collect();
        assert_eq!(old(blades(&mut w, EnemyKind::Wolf, 800)), owned, "{class:?}: sem baús");
        w.flags.chests = [true, false];
        assert_eq!(old(blades(&mut w, EnemyKind::Wolf, 800)), owned, "{class:?}: um baú");
        w.flags.chests = [true, true];
        let mut expected = owned.clone();
        expected.extend(missing.iter().copied());
        assert_eq!(old(blades(&mut w, EnemyKind::Wolf, 1500)), expected, "{class:?}");
    }
}

#[test]
fn quest_weapons_never_fall() {
    for (place, kind) in [
        (Place::Forest, EnemyKind::Wolf),
        (Place::Ruins, EnemyKind::Skeleton),
        (Place::Crimson, EnemyKind::Leech),
        (Place::Swamp, EnemyKind::Toad),
    ] {
        for class in ClassId::ALL {
            let mut w = standing_in(place, class, 17);
            w.flags.chests = [true, true];
            for id in names(&blades(&mut w, kind, 400)) {
                let quest = matches!(id, SwordId::LuaPartida | SwordId::EspinhoDaRainha);
                assert!(!quest && !id.exclusive(), "{id:?} em {place:?}");
            }
        }
    }
}

#[test]
fn the_strongest_piece_is_never_scrapped_by_mistake() {
    let id = SwordId::DuasIrmas;
    // A primeira fica em uso e é épica; a mais forte é uma rara do Veneno.
    let mut w = start(ClassId::Ronin, 1);
    let epic = give(&mut w, id, Rarity::Epic, None);
    let forge = give(&mut w, id, Rarity::Common, Some(Realm::Forge));
    let venom = give(&mut w, id, Rarity::Rare, Some(Realm::Venom));
    w.player.recycle();
    assert!(w.player.gear_by(venom).is_some(), "a mais forte fica");
    assert!(w.player.gear_by(epic).is_some(), "a em uso fica");
    assert!(w.player.gear_by(forge).is_none());

    // Com uma favorita mais fraca ao lado, a mais forte também fica.
    let mut w = start(ClassId::Ronin, 1);
    let common = give(&mut w, id, Rarity::Common, None);
    w.player.toggle_favorite(common);
    let venom = give(&mut w, id, Rarity::Rare, Some(Realm::Venom));
    w.player.recycle();
    assert!(w.player.gear_by(venom).is_some() && w.player.gear_by(common).is_some());

    // Quem perde a peça em uso passa à mais forte, contando reino e grau.
    let mut w = start(ClassId::Ronin, 1);
    let used = give(&mut w, id, Rarity::Common, None);
    let venom = give(&mut w, id, Rarity::Common, Some(Realm::Venom));
    let blood = give(&mut w, id, Rarity::Celestial, Some(Realm::Blood));
    assert_eq!(w.player.gear_of(id).unwrap().id, used, "pegar não troca a peça em uso");
    let strength = |w: &World, piece| w.player.gear_by(piece).unwrap().strength();
    assert!(strength(&w, blood) > strength(&w, venom));
    w.player.equipped = [Some(SwordId::VentoRaso), None];
    assert!(w.player.recycle_pieces(&[used]).is_some());
    assert_eq!(w.player.gear_of(id).unwrap().id, blood);
    assert_eq!(w.player.realm_of(id), Some(Realm::Blood));

    // A comparação e o grau melhorado contam o reino.
    let piece = |w: &World, piece| w.player.gear_by(piece).unwrap().clone();
    let better = compare(&piece(&w, blood), Some(&piece(&w, venom)), &w.data, 0.0);
    assert!(better.pace > 0, "{}", better.pace);
    w.player.workshop.fragments = 100_000;
    assert!(w.upgrade(venom));
    assert_eq!(piece(&w, venom).origin, Some(Realm::Venom));
}

#[test]
fn a_realm_piece_hits_harder_than_the_smith_one() {
    let hit = |origin, rarity| {
        let mut w = arena_of(ClassId::Ronin, SwordId::VentoRaso);
        let piece = give(&mut w, SwordId::CaminhoLongo, rarity, origin);
        assert!(w.player.equip_gear(0, piece));
        dummy(&mut w, vec2(15.0, 0.0));
        hits(&tap(&mut w, LIGHT, 60))[0]
    };
    let smith = hit(None, Rarity::Common);
    let blood = hit(Some(Realm::Blood), Rarity::Common);
    assert!((blood as f32 / smith as f32 - 2.38).abs() < 0.2, "{blood} e {smith}");
}

#[test]
fn copies_keep_the_realm() {
    let id = SwordId::VelaDeOsso;
    let mut w = start(ClassId::Ronin, 1);
    w.player.workshop.fragments = 100;
    let used = give(&mut w, id, Rarity::Epic, Some(Realm::Forge));
    let venom = give(&mut w, id, Rarity::Rare, Some(Realm::Venom));
    let newest = |w: &World| {
        let gear = w.player.gear().last().unwrap();
        (gear.sword(), gear.rarity, gear.origin)
    };
    assert!(w.craft_copy_of(venom));
    assert_eq!(newest(&w), (Some(id), Rarity::Common, Some(Realm::Venom)));
    assert!(w.craft_copy_of(used));
    assert_eq!(newest(&w), (Some(id), Rarity::Common, Some(Realm::Forge)));
    // Sem escolher a peça, vale a que está em uso.
    assert!(w.craft_copy(id));
    assert_eq!(newest(&w), (Some(id), Rarity::Common, Some(Realm::Forge)));
    assert!(!w.craft_copy_of(9_999));
}

#[test]
fn mastering_a_new_weapon_teaches_its_skill() {
    for (id, skill) in [
        (SwordId::DuasIrmas, SkillId::Kunai),
        (SwordId::FimDeTarde, SkillId::TiroRecuado),
        (SwordId::VelaDeOsso, SkillId::BolaDeFogo),
        (SwordId::CaminhoLongo, SkillId::PalmaDeVento),
        (SwordId::MaosVazias, SkillId::CemPunhos),
    ] {
        assert_eq!(SkillId::taught_by(id), skill);
        for class in OLD_CLASSES {
            let mut w = start(class, 1);
            assert!(!w.player.knows(skill));
            w.player.gain_sword_xp(id, 680);
            assert!(w.player.knows(skill), "{class:?} {skill:?}");
        }
    }
    assert_eq!(SkillId::ALL.len(), 22);
    let classes = [
        (ClassId::Assassin, [SkillId::Kunai, SkillId::PassoSombrio]),
        (ClassId::Archer, [SkillId::ChuvaDeFlechas, SkillId::TiroRecuado]),
        (ClassId::Mage, [SkillId::BolaDeFogo, SkillId::PrisaoDeGelo]),
        (ClassId::Monk, [SkillId::PalmaDeVento, SkillId::CemPunhos]),
    ];
    for (class, two) in classes {
        assert_eq!(SkillId::of_class(class), two);
        for skill in two {
            assert_eq!(skill.class(), Some(class));
        }
    }
}

#[test]
fn the_new_skills_take_the_forms_of_the_design() {
    use SkillId::*;
    let new = [Kunai, PassoSombrio, ChuvaDeFlechas, TiroRecuado, BolaDeFogo, PrisaoDeGelo, PalmaDeVento, CemPunhos];
    for (form, accepted) in [
        (ModId::Leque, vec![Kunai, TiroRecuado, BolaDeFogo, PalmaDeVento]),
        (ModId::Retorno, vec![Kunai, TiroRecuado, PalmaDeVento]),
        (ModId::Pavio, vec![ChuvaDeFlechas, PrisaoDeGelo]),
    ] {
        for skill in new {
            assert_eq!(form.fits(skill), accepted.contains(&skill), "{form:?} {skill:?}");
        }
    }
}

#[test]
fn an_old_save_opens_the_same() {
    for text in [
        include_str!("saves/v5_pinned.ron"),
        include_str!("saves/v5_two.ron"),
        include_str!("saves/v5_level2.ron"),
        include_str!("saves/v5_unarmed.ron"),
    ] {
        let w = from_text(text, data(), all_lands()).unwrap();
        assert!(w.player.gear().iter().all(|g| g.origin.is_none()));
        for id in SwordId::ALL {
            assert_eq!(w.player.realm_of(id), id.realm(), "{id:?}");
        }
        assert!(!to_text(&w).contains("origin"), "peça antiga não ganha campo");
    }
}

#[test]
fn the_realm_of_a_piece_survives_the_save() {
    let mut w = start(ClassId::Monk, 1);
    let used = give(&mut w, SwordId::CaminhoLongo, Rarity::Rare, Some(Realm::Blood));
    let mut ground = w.roll_gear(Item::Weapon(SwordId::DuasIrmas), Rarity::Common);
    ground.origin = Some(Realm::Forge);
    w.let_fall(Prize::Gear(ground.clone()), w.player.pos + vec2(20.0, 0.0));
    w.drops.last_mut().unwrap().kept = true;
    let text = to_text(&w);
    let again = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(again.player.gear_by(used).unwrap().origin, Some(Realm::Blood));
    assert!(again.drops.iter().any(|d| d.prize == Prize::Gear(ground.clone())));
    // Uma arma antiga nunca tem reino de nascença.
    let mut w = start(ClassId::Ronin, 1);
    let piece = w.player.gear()[0].id;
    let mut gear = w.player.gear_by(piece).unwrap().clone();
    gear.origin = Some(Realm::Blood);
    gear.id = w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Common).id;
    w.collect_gear(gear, &mut Vec::new());
    let loaded = from_text(&to_text(&w), data(), all_lands());
    assert!(matches!(loaded, Err(SaveError::Unreadable(_))));
}

#[test]
fn every_weapon_and_skill_already_works() {
    for class in ClassId::ALL {
        for sword in NEW {
            for input in [LIGHT, HEAVY] {
                let mut w = arena_of(class, sword);
                dummy(&mut w, vec2(15.0, 0.0));
                assert!(!hits(&tap(&mut w, input, 90)).is_empty(), "{class:?} {sword:?}");
            }
        }
    }
    for sword in NEW {
        for skill in SkillId::ALL {
            let mut w = arena_of(ClassId::Ronin, sword);
            equip_skill(&mut w, skill);
            mana_for(&mut w, 1);
            if skill == SkillId::Roseira {
                striking_skeleton(&mut w, 1.0, 3);
            } else {
                dummy(&mut w, vec2(16.0, 0.0));
            }
            let events = tap(&mut w, SKILL, 150);
            assert!(events.contains(&Event::Skill(skill)), "{skill:?} com {sword:?}");
            assert!(!hits(&events).is_empty(), "{skill:?} não acertou com {sword:?}");
        }
        // A defesa e o golpe de troca.
        let mut w = arena_of(ClassId::Ronin, sword);
        // A pancada do arco leva uns passos para sair; o golpe do esqueleto espera por ela.
        let delay = if sword == SwordId::FimDeTarde { 20 } else { 3 };
        striking_skeleton(&mut w, 1.0, delay);
        // Segurado, porque o cajado e o bastão bloqueiam só assim.
        let events = run(&mut w, GUARD, 40);
        let kept = events.iter().any(|e| matches!(e, Event::Parried | Event::Blocked));
        // O arco não segura dano: a defesa dele é a pancada (tests/ranged_weapons.rs).
        if sword == SwordId::FimDeTarde {
            assert!(!kept && events.iter().any(|e| matches!(e, Event::Shoved { .. })));
        } else {
            assert!(kept, "{sword:?} não defendeu");
        }
        let mut w = arena_of(ClassId::Ronin, SwordId::VentoRaso);
        w.player.owned.push(sword);
        w.player.equipped[1] = Some(sword);
        dummy(&mut w, vec2(15.0, 0.0));
        run(&mut w, LIGHT, 1);
        run(&mut w, NONE, 12);
        let mut events = tap(&mut w, SWAP, 40);
        assert!(events.iter().any(|e| matches!(e, Event::Transition { .. })), "{sword:?}");
        events.retain(|e| matches!(e, Event::Hit { .. }));
        assert!(!events.is_empty(), "{sword:?} não acertou na troca");
    }
}

#[test]
fn bow_and_staff_shoot_straight_until_a_wall() {
    let wall = "\
####################
#..................#
#..................#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#..................#
#..................#
####################";
    for (sword, kind) in [(SwordId::FimDeTarde, WaveKind::Arrow), (SwordId::VelaDeOsso, WaveKind::Orb)] {
        // De longe, onde nenhum golpe de perto chega.
        let mut w = arena_of(ClassId::Ronin, sword);
        let near = dummy(&mut w, vec2(60.0, 0.0));
        let far = dummy(&mut w, vec2(90.0, 0.0));
        let since = drain(&mut w);
        let mut shot = false;
        for step in 0..90 {
            w.step(if step == 0 { &LIGHT } else { &NONE });
            shot |= w.waves.iter().any(|wave| wave.kind == kind);
        }
        assert!(shot && w.waves.is_empty(), "{sword:?}");
        assert!(w.enemies[near].hp < 100_000.0, "{sword:?}");
        assert_eq!(w.enemies[far].hp, 100_000.0, "{sword:?} para no primeiro");
        assert_eq!(paid(&w, since), 1.0, "{sword:?}: o disparo devolve mana");

        let lands = Lands::from(Map::parse(wall).unwrap());
        let mut w = World::new_game(data(), lands, ClassId::Ronin, 1);
        assert!(w.choose_starter(SwordId::VentoRaso));
        let piece = give(&mut w, sword, Rarity::Common, None);
        assert!(w.player.equip_gear(0, piece));
        w.player.facing = Dir8::Right;
        w.player.pos = vec2(100.0, 88.0);
        let behind = dummy(&mut w, vec2(110.0, 0.0));
        tap(&mut w, LIGHT, 90);
        assert_eq!(w.enemies[behind].hp, 100_000.0, "{sword:?} não atravessa parede");
    }
}
