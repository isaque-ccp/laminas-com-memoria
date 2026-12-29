//! As ascendências: os pontos que os chefes dão, a escolha, as casas de cada ramo e o save.

mod common;

use std::collections::HashSet;

use common::*;
use laminas_core::ascent::{Ascent, CHANGE_PRICE, Deed};
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::AffixKind;
use laminas_core::math::vec2;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::stats::Source;
use laminas_core::world::World;

use AffixKind::*;

fn load(text: &str) -> Result<World, SaveError> {
    from_text(text, data(), all_lands())
}

/// Derruba um chefe na arena.
fn beat(w: &mut World, boss: EnemyKind) {
    dummy_of(w, boss, vec2(60.0, 0.0));
    w.enemies.last_mut().expect("o chefe").hp = 0.0;
    w.step(&NONE);
    w.enemies.clear();
}

#[test]
fn each_class_has_two_ascents_of_four_branches() {
    let data = data();
    let mut seen = HashSet::new();
    for class in ClassId::ALL {
        for ascent in Ascent::of(class) {
            assert_eq!(ascent.class(), class);
            assert!(seen.insert(ascent), "{ascent:?}");
            let def = data.ascent(ascent);
            assert_eq!((def.kind, def.class), (ascent, class));
        }
    }
    assert_eq!(seen.len(), Ascent::ALL.len());
    assert_eq!(Ascent::ALL.len(), 14);
    assert_eq!(Deed::ALL.len(), 56);
    let deeds: Vec<Deed> = Ascent::ALL
        .into_iter()
        .flat_map(|a| data.ascent(a).branches.iter().map(|b| b.deed))
        .collect();
    assert_eq!(deeds, Deed::ALL, "as notáveis seguem a ordem do desenho");
}

#[test]
fn the_names_and_stats_are_the_ones_of_the_design() {
    let data = data();
    let table: [(&str, [AffixKind; 4]); 14] = [
        ("Duelista", [Haste, Keen, Edge, Cruel]),
        ("Andarilho", [Haste, Edge, ManaHit, Life]),
        ("Baluarte", [Guard, Weight, Edge, Life]),
        ("Paladino", [Ward, Ward, Skill, Life]),
        ("Sanguinário", [Edge, Thirst, Bleed, Life]),
        ("Colosso", [Area, Weight, Guard, Life]),
        ("Peçonhento", [Poison, Keen, Linger, Venom]),
        ("Sombra", [Cruel, Stride, Light, Edge]),
        ("Atirador", [Edge, Keen, Cruel, Breath]),
        ("Caçador", [Blood, Stride, Bleed, Thirst]),
        ("Piromante", [Burn, Fire, Mana, FireRes]),
        ("Arcanista", [Skill, Mana, Area, Ward]),
        ("Mestre do Ki", [Skill, Guard, Light, Mend]),
        ("Punho de Ferro", [Guard, Haste, Area, Life]),
    ];
    let order = [
        ClassId::Ronin,
        ClassId::Knight,
        ClassId::Berserker,
        ClassId::Assassin,
        ClassId::Archer,
        ClassId::Mage,
        ClassId::Monk,
    ];
    for (i, (name, stats)) in table.into_iter().enumerate() {
        let def = data.ascent(Ascent::ALL[i]);
        assert_eq!(def.name, name);
        assert_eq!(def.class, order[i / 2]);
        assert_eq!(def.branches.each_ref().map(|b| b.stat), stats, "{name}");
        for text in [&def.name, &def.text] {
            assert!(!text.is_empty() && text.chars().count() <= 45, "{text}");
        }
        for branch in &def.branches {
            assert!(!branch.name.is_empty() && !branch.text.is_empty());
            for line in branch.name.lines().chain(branch.text.lines()) {
                assert!(line.chars().count() <= 45, "{line}");
            }
        }
    }
    assert_eq!(data.ascent(Ascent::Duelist).branches[0].name, "Lâmina sem Fim");
    assert_eq!(data.ascent(Ascent::IronFist).branches[3].name, "Osso e Vontade");
}

#[test]
fn each_boss_gives_two_points_once() {
    let mut w = arena_with(ClassId::Ronin, SwordId::VentoRaso);
    assert_eq!(w.player.ascent_points, 0);
    beat(&mut w, EnemyKind::Bragar);
    assert_eq!(w.player.ascent_points, 2);
    beat(&mut w, EnemyKind::Bragar);
    assert_eq!(w.player.ascent_points, 2, "a revanche não dá outra vez");
    beat(&mut w, EnemyKind::Akane);
    beat(&mut w, EnemyKind::Murasaki);
    assert_eq!(w.player.ascent_points, 6);
    beat(&mut w, EnemyKind::Skeleton);
    assert_eq!(w.player.ascent_points, 6);
}

/// Um Ronin que venceu os três chefes.
fn victor() -> World {
    let mut w = game(ClassId::Ronin, 3);
    (w.flags.bragar, w.flags.akane, w.flags.murasaki) = (true, true, true);
    w.player.ascent_points = 6;
    w
}

#[test]
fn choosing_takes_a_point_to_spend_and_an_ascent_of_the_class() {
    let mut w = game(ClassId::Ronin, 3);
    assert!(!w.choose_ascent(Ascent::Duelist), "antes do primeiro chefe");
    assert!(!w.take_deed(0));
    w.player.ascent_points = 2;
    assert!(!w.choose_ascent(Ascent::Bulwark), "de outra classe");
    assert!(!w.take_deed(0), "sem ascendência não há ramo");
    assert!(w.choose_ascent(Ascent::Duelist));
    assert_eq!(w.player.ascent, Some(Ascent::Duelist));
    assert_eq!(w.player.ascent_points, 2);
    assert!(!w.choose_ascent(Ascent::Wanderer), "já escolheu");
}

#[test]
fn a_branch_is_a_small_house_and_then_a_notable() {
    let mut w = victor();
    assert!(w.choose_ascent(Ascent::Duelist));
    let haste = w.player.stat(Haste);
    assert!(w.take_deed(0));
    // A pequena vale duas pequenas da árvore.
    assert!((w.player.stat(Haste) - haste - 0.04).abs() < 1e-6);
    assert_eq!(w.player.branch_depth(0), 1);
    assert!(!w.player.deed(Deed::EndlessBlade));
    assert!(w.take_deed(0));
    assert!(w.player.deed(Deed::EndlessBlade));
    assert_eq!((w.player.branch_depth(0), w.player.ascent_points), (2, 4));
    assert!(!w.take_deed(0), "o ramo acabou");
    assert!(!w.take_deed(4), "não há quinto ramo");
    for branch in [1, 1, 3, 3] {
        assert!(w.take_deed(branch));
    }
    // Seis pontos: três das quatro notáveis.
    assert!(!w.take_deed(2));
    assert_eq!(w.player.ascent_points, 0);
    let held: Vec<Deed> = Deed::ALL.into_iter().filter(|&d| w.player.deed(d)).collect();
    assert_eq!(held, [Deed::EndlessBlade, Deed::FirstCut, Deed::Calm]);
    let data = w.data.clone();
    let mine = w.player.sources(Haste, &data).into_iter();
    let mine: Vec<f32> = mine.filter(|s| s.0 == Source::Ascent).map(|s| s.1).collect();
    assert_eq!(mine.len(), 1);
    assert!((mine[0] - 0.04).abs() < 1e-6);
}

#[test]
fn two_branches_of_the_same_stat_come_in_one_share() {
    let mut w = game(ClassId::Knight, 3);
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(Ascent::Paladin));
    assert!(w.take_deed(0) && w.take_deed(1));
    let data = w.data.clone();
    let mine = w.player.sources(Ward, &data).into_iter();
    let mine: Vec<f32> = mine.filter(|s| s.0 == Source::Ascent).map(|s| s.1).collect();
    assert_eq!(mine.len(), 1);
    assert!((mine[0] - 0.2).abs() < 1e-6);
}

#[test]
fn a_life_deed_neither_heals_nor_kills() {
    let mut w = victor();
    assert!(w.choose_ascent(Ascent::Wanderer));
    w.player.hp = 3.0;
    let max = w.player.max_hp;
    assert!(w.take_deed(3));
    assert!((w.player.max_hp - max * 1.06).abs() < 0.01);
    assert_eq!(w.player.hp, 3.0);
    w.player.hp = w.player.max_hp;
    w.player.workshop.fragments = CHANGE_PRICE;
    assert!(w.change_ascent());
    assert_eq!((w.player.max_hp, w.player.hp), (max, max));
}

#[test]
fn changing_ascent_gives_the_points_back_for_a_hundred_fragments() {
    let mut w = victor();
    w.player.workshop.fragments = 150;
    assert!(!w.change_ascent(), "sem ascendência não há o que trocar");
    assert!(w.choose_ascent(Ascent::Duelist));
    for branch in [0, 0, 1] {
        assert!(w.take_deed(branch));
    }
    assert!(w.change_ascent());
    assert_eq!(w.player.ascent, None);
    assert_eq!(w.player.ascent_points, 6);
    assert_eq!(w.player.workshop.fragments, 50);
    assert!(!w.player.deed(Deed::EndlessBlade));
    assert_eq!((0..4).map(|b| w.player.branch_depth(b)).sum::<u8>(), 0);
    assert_eq!(w.player.stat(Haste), 0.0);
    assert!(w.choose_ascent(Ascent::Wanderer));
    // Sem fragmentos, fica como está.
    assert!(w.take_deed(0));
    assert!(!w.change_ascent());
    assert_eq!(w.player.ascent, Some(Ascent::Wanderer));
    assert_eq!((w.player.workshop.fragments, w.player.ascent_points), (50, 5));
}

fn ascended() -> World {
    let mut w = victor();
    assert!(w.choose_ascent(Ascent::Wanderer));
    for branch in [3, 3, 1] {
        assert!(w.take_deed(branch));
    }
    w.player.hp = w.player.max_hp;
    w
}

#[test]
fn the_ascent_survives_closing_the_game() {
    let w = ascended();
    let text = to_text(&w);
    let again = load(&text).unwrap();
    assert_eq!(again.player.ascent, Some(Ascent::Wanderer));
    assert_eq!(again.player.ascent_points, 3);
    assert_eq!([0, 1, 2, 3].map(|b| again.player.branch_depth(b)), [0, 1, 0, 2]);
    assert!(again.player.deed(Deed::FirmStep));
    assert_eq!(again.player.bonus.sheet, w.player.bonus.sheet);
    assert_eq!(again.player.max_hp, w.player.max_hp);
    // Sem escolher, os pontos dos chefes esperam.
    let again = load(&to_text(&victor())).unwrap();
    assert_eq!((again.player.ascent, again.player.ascent_points), (None, 6));
}

#[test]
fn a_save_with_an_impossible_ascent_is_refused() {
    let text = to_text(&ascended());
    let refused = |from: &str, to: &str| {
        let broken = text.replacen(from, to, 1);
        assert_ne!(broken, text, "o teste não mudou {from}: {text}");
        let why = load(&broken).err();
        assert!(matches!(why, Some(SaveError::Unreadable(_))), "{to}: {why:?}");
    };
    // De outra classe, casas sem ascendência, ramo fundo demais e mais casas que pontos.
    refused("Some(Wanderer)", "Some(Bulwark)");
    refused("Some(Wanderer)", "None");
    refused("branches: (0, 1, 0, 2)", "branches: (0, 3, 0, 0)");
    refused("branches: (0, 1, 0, 2)", "branches: (2, 2, 2, 1)");
    // Três casas com um chefe só vencido.
    let one = text.replacen("akane: true", "akane: false", 1);
    let one = one.replacen("murasaki: true", "murasaki: false", 1);
    assert!(matches!(load(&one), Err(SaveError::Unreadable(_))));
    let unknown = text.replacen("Some(Wanderer)", "Some(Necromancer)", 1);
    assert!(matches!(load(&unknown), Err(SaveError::UnknownContent(_))));
}
