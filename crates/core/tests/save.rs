mod common;

use common::*;
use laminas_core::blades::Blade;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{AffixKind, Effect};
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::modifier::ModId;
use laminas_core::progress::Stat;
use laminas_core::save::{SAVE_VERSION, SaveError, from_text, to_text, version_of};
use laminas_core::skill::SkillId;
use laminas_core::world::World;

/// Uma partida já bem avançada.
fn advanced() -> World {
    let mut w = game(ClassId::Knight, 3);
    w.flags.chests[0] = true;
    w.player.owned.push(SwordId::QuebraMuro);
    w.player.gain_xp(1000);
    for stat in [Stat::Strength, Stat::Vigor, Stat::Vigor, Stat::Stamina] {
        assert!(w.player.spend_point(stat));
    }
    w.flags.stone = true;
    w.player.owned.push(SwordId::EspinhoDaRainha);
    w.player.gain_sword_xp(SwordId::VentoRaso, 680);
    w.player.gain_sword_xp(SwordId::QuebraMuro, 75);
    assert!(w.player.equip(1, SwordId::EspinhoDaRainha));
    assert!(w.player.put_skill(0, Some(SkillId::PassoCortante)));
    w.flags.duelist = true;
    w.flags.bragar = true;
    w.deaths = 4;
    use_marker(&mut w, Marker::Campfire(1));
    w.steps = 98_765;
    w
}

fn load(text: &str) -> Result<World, SaveError> {
    from_text(text, data(), all_lands())
}

#[test]
fn everything_that_matters_survives_closing_the_game() {
    let before = advanced();
    let after = load(&to_text(&before)).unwrap();
    let (a, b) = (&before.player, &after.player);
    assert_eq!(
        (a.class, a.level, a.xp, a.points),
        (b.class, b.level, b.xp, b.points)
    );
    assert_eq!(
        (a.strength, a.vigor, a.endurance),
        (b.strength, b.vigor, b.endurance)
    );
    assert_eq!((a.max_hp, a.max_stamina), (b.max_hp, b.max_stamina));
    assert_eq!(b.hp, b.max_hp);
    assert_eq!(
        (&a.owned, a.equipped, &a.loadout),
        (&b.owned, b.equipped, &b.loadout)
    );
    for id in SwordId::ALL {
        assert_eq!(a.memory(id), b.memory(id), "{id:?}");
    }
    assert_eq!(before.flags, after.flags);
    assert_eq!(
        (after.last_campfire, after.steps, after.deaths),
        (1, 98_765, 4)
    );
    let fire = after.map.find(Marker::Campfire(1))[0];
    assert_eq!(b.pos, fire + vec2(0.0, 16.0));
    assert_eq!(
        before.enemies.len(),
        after.enemies.len(),
        "vencidos não voltam"
    );
}

#[test]
fn a_new_game_without_a_sword_can_be_saved() {
    let w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    let mut again = load(&to_text(&w)).unwrap();
    assert_eq!(again.player.sword(), None);
    assert!(again.choose_starter(SwordId::Agulha));
}

#[test]
fn problems_are_told_apart() {
    let text = to_text(&advanced());
    let half = &text[..text.len() / 2];
    assert!(matches!(load(half), Err(SaveError::Unreadable(_))));
    assert!(matches!(load(""), Err(SaveError::Unreadable(_))));

    let newer = text.replace(
        &format!("version: {}", laminas_core::save::SAVE_VERSION),
        "version: 99",
    );
    assert_ne!(newer, text);
    assert!(matches!(load(&newer), Err(SaveError::Version(99))));

    let unknown = text.replace("EspinhoDaRainha", "Excalibur");
    assert!(matches!(load(&unknown), Err(SaveError::UnknownContent(_))));
}

#[test]
fn impossible_values_are_refused_instead_of_breaking_the_game() {
    let text = to_text(&advanced());
    for (from, to) in [
        ("level: 5", "level: 0"),
        ("level: 5", "level: 4000000000"),
        ("last_campfire: 1", "last_campfire: 99"),
        ("vigor: 2", "vigor: 200"),
        ("Some(EspinhoDaRainha)", "Some(Juramento)"),
        ("Some(PassoCortante)", "Some(Tremor)"),
    ] {
        let broken = text.replacen(from, to, 1);
        assert_ne!(broken, text, "o teste não mudou {from}: {text}");
        assert!(
            matches!(load(&broken), Err(SaveError::Unreadable(_))),
            "{to}"
        );
    }
}

/// Uma peça favorita, uma mítica em uso e outra guardada.
fn armoury() -> World {
    let mut w = game(ClassId::Knight, 3);
    let id = SwordId::VentoRaso;
    for rarity in [Rarity::Mythic, Rarity::Uncommon] {
        w.collect_blade(Blade { id, rarity }, &mut Vec::new());
    }
    let mythic = w.player.gear().iter().find(|g| g.rarity == Rarity::Mythic);
    let mythic = mythic.unwrap().id;
    let other = w.player.gear().last().unwrap().id;
    assert!(w.player.equip_gear(0, mythic));
    w.player.toggle_favorite(other);
    w
}

#[test]
fn gear_survives_closing_the_game() {
    let mut before = armoury();
    let mut after = load(&to_text(&before)).unwrap();
    assert_eq!(version_of(&to_text(&before)), Some(SAVE_VERSION));
    assert_eq!(SAVE_VERSION, 6);
    assert_eq!(after.player.gear(), before.player.gear());
    let id = SwordId::VentoRaso;
    assert_eq!(after.player.gear_of(id), before.player.gear_of(id));
    assert!(after.player.gear_of(id).unwrap().effect.is_some());
    assert!(after.player.gear().iter().any(|g| g.favorite));
    // O próximo número continua de onde parou.
    for w in [&mut before, &mut after] {
        w.collect_blade(
            Blade {
                id,
                rarity: Rarity::Common,
            },
            &mut Vec::new(),
        );
    }
    let next = |w: &World| w.player.gear().last().unwrap().id;
    assert_eq!(next(&after), next(&before));
}

/// Grava uma partida depois de estragar as peças dela.
fn spoiled(change: impl FnOnce(&mut Vec<String>)) -> String {
    let text = to_text(&armoury());
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    change(&mut lines);
    lines.join("\n")
}

/// Troca a primeira linha depois de `after` que começa por `start`.
fn line(text: &str, after: &str, start: &str, new: &str) -> String {
    let from = text.find(after).unwrap();
    let at = from + text[from..].find(start).unwrap();
    let end = at + text[at..].find('\n').unwrap();
    format!("{}{new}{}", &text[..at], &text[end..])
}

#[test]
fn impossible_pieces_are_refused() {
    let text = spoiled(|_| {});
    assert!(load(&text).is_ok());
    let w = armoury();
    let pieces = w.player.gear();
    // A segunda peça é a mítica, com quatro status; a última, a incomum.
    let mythic = &pieces[1];
    assert_eq!(mythic.rarity, Rarity::Mythic);
    let kind = |i: usize| format!("kind: {:?},", mythic.affixes[i].kind);
    let effect = format!("effect: Some({:?}),", mythic.effect.unwrap());
    assert!(AffixKind::SWORD.len() > mythic.affixes.len() && Effect::of(mythic.item).len() == 6);
    // Só dentro da mítica, porque outra peça pode ter o mesmo status.
    let (before, inside) = text.split_at(text.find("rarity: Mythic").unwrap());
    let again = format!("{before}{}", inside.replacen(&kind(1), &kind(0), 1));
    let cases = [
        (
            "número repetido",
            text.replacen(
                &format!("id: {},", pieces[pieces.len() - 1].id),
                &format!("id: {},", pieces[0].id),
                1,
            ),
        ),
        (
            "tier acima do grau",
            text.replacen("tier: 1,", "tier: 2,", 1),
        ),
        ("tier zero", line(&text, "affixes: [", "tier:", "tier: 0,")),
        ("status repetido", again),
        (
            "status demais",
            text.replacen("rarity: Mythic", "rarity: Uncommon", 1)
                .replacen(&effect, "effect: None,", 1),
        ),
        (
            "valor zero",
            line(&text, "affixes: [", "value:", "value: 0,"),
        ),
        (
            "valor acima de 100",
            line(&text, "affixes: [", "value:", "value: 101,"),
        ),
        (
            "efeito abaixo da mítica",
            text.replacen("rarity: Mythic", "rarity: Legendary", 1),
        ),
        (
            "em uso que não existe",
            line(&text, "in_use: [", "(VentoRaso", "(VentoRaso, 999),"),
        ),
        (
            "em uso de outra arma",
            line(&text, "in_use: [", "(VentoRaso", "(Agulha, 1),"),
        ),
        (
            "duas peças em uso na mesma arma",
            line(&text, "in_use: [", "(VentoRaso", &{
                let used = w.player.gear_of(SwordId::VentoRaso).unwrap().id;
                format!("(VentoRaso, {used}), (VentoRaso, {used}),")
            }),
        ),
        (
            "próximo número atrás",
            line(&text, "next_gear:", "next_gear:", "next_gear: 0,"),
        ),
    ];
    for (name, broken) in cases {
        assert_ne!(broken, text, "o teste não mudou nada: {name}");
        assert!(
            matches!(load(&broken), Err(SaveError::Unreadable(_))),
            "{name}: {broken}"
        );
    }
    // Menos status do que o grau permite é aceito.
    let fewer = text.replacen("rarity: Uncommon", "rarity: Rare", 1);
    assert_ne!(fewer, text);
    assert!(load(&fewer).is_ok());
}

const PINNED: &str = include_str!("saves/v5_pinned.ron");
const TWO: &str = include_str!("saves/v5_two.ron");
const LEVEL_TWO: &str = include_str!("saves/v5_level2.ron");
const UNARMED: &str = include_str!("saves/v5_unarmed.ron");

#[test]
fn a_version_5_save_keeps_its_technique_on_the_same_button() {
    use SkillId::*;
    let w = load(PINNED).unwrap();
    assert_eq!(
        w.player.loadout.slots,
        [Some(Tremor), Some(MilPontos), None]
    );
    assert!(w.player.knows(PassoCortante));
    assert!(w.player.mastered(SwordId::QuebraMuro));
    assert_eq!((w.steps, w.deaths), (98765, 4));
    assert_eq!(w.player.gear().len(), 3);
    assert!(matches!(
        load(&PINNED.replace("Some(Tremor)", "Some(MilPontos)")),
        Err(SaveError::Unreadable(_))
    ));
}

#[test]
fn both_equipped_weapons_teach_their_skill() {
    use SkillId::*;
    let w = load(TWO).unwrap();
    assert_eq!(
        w.player.loadout.slots,
        [Some(PassoCortante), Some(MilPontos), None]
    );
    for id in w.player.equipped.into_iter().flatten() {
        assert!(!w.player.mastered(id));
        assert!(w.player.knows(SkillId::taught_by(id)));
    }
    assert!(w.player.knows(Roda) && w.player.knows(Risco));
    assert!(!w.owes_build());
    assert_eq!(w.owed_mods(), 1);
    let second_only = TWO.replace("Some(VentoRaso)", "None");
    let w = load(&second_only).unwrap();
    assert_eq!(w.player.loadout.slots, [Some(MilPontos), None, None]);
}

#[test]
fn the_second_waits_when_the_slot_is_closed() {
    use SkillId::*;
    let mut w = load(LEVEL_TWO).unwrap();
    assert_eq!(w.player.loadout.slots, [Some(PassoCortante), None, None]);
    assert!(w.player.knows(MilPontos));
    assert!(w.owes_build());
    assert!(w.start_build(Risco, ModId::Leque));
    let mut w = load(&to_text(&w)).unwrap();
    assert_eq!(w.player.loadout.slots[0], Some(PassoCortante));
    assert!(!w.owes_build());
    w.player.gain_xp(2000);
    assert!(w.player.put_skill(1, Some(MilPontos)));
}

#[test]
fn old_characters_are_owed_a_build_and_boss_modifiers() {
    let mut w = load(UNARMED).unwrap();
    assert_eq!(w.player.loadout.slots, [None; 3]);
    assert!(w.owes_build());
    assert!(w.start_build(SkillId::Roda, ModId::Pavio));
    assert_eq!(w.owed_mods(), 0);
    let mut w = load(PINNED).unwrap();
    assert_eq!(w.flags.embers, [false; 3]);
    assert_eq!(w.owed_mods(), 3);
    assert!(w.choose_mod(ModId::Brasa));
    let w = load(&to_text(&w)).unwrap();
    assert_eq!(w.owed_mods(), 2);
    assert_eq!(w.player.loadout.slots[0], Some(SkillId::Tremor));
}

#[test]
fn the_loadout_survives_closing_the_game() {
    let mut w = load(PINNED).unwrap();
    w.flags.embers[1] = true;
    assert!(w.player.put_skill(0, Some(SkillId::Risco)));
    for (slot, id) in [(0, ModId::Leque), (0, ModId::Brasa), (1, ModId::Peconha)] {
        assert!(w.choose_mod(id));
        assert!(w.fit(slot, id));
    }
    let text = to_text(&w);
    assert_eq!(version_of(&text), Some(6));
    assert!(!text.contains("pinned:"));
    let again = load(&text).unwrap();
    assert_eq!(again.player.loadout, w.player.loadout);
    assert_eq!(again.owed_mods(), 1);
    assert_eq!(again.flags, w.flags);
    assert_eq!(again.player.gear(), w.player.gear());
    assert!(matches!(
        load(&text.replace("loadout:", "missing:")),
        Err(SaveError::Unreadable(_))
    ));
}

#[test]
fn impossible_loadouts_are_refused() {
    use ModId::*;
    use SkillId::*;
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.start_build(Risco, Leque));
    w.player.gain_xp(2050);
    w.flags.embers[0] = true;
    assert!(w.player.put_skill(1, Some(Roda)));
    assert!(w.choose_mod(Brasa));
    assert!(w.fit(1, Brasa));
    let good = w.player.loadout.clone();
    assert!(load(&to_text(&w)).is_ok());
    let mut refuse = |change: fn(&mut laminas_core::loadout::Loadout)| {
        w.player.loadout = good.clone();
        change(&mut w.player.loadout);
        assert!(
            matches!(load(&to_text(&w)), Err(SaveError::Unreadable(_))),
            "{:?}",
            w.player.loadout
        );
    };
    refuse(|b| b.slots[1] = Some(Tremor));
    refuse(|b| b.slots.swap(0, 1));
    refuse(|b| {
        b.fits[0].form = None;
        b.fits[0].effect = Some(Brasa);
    });
    refuse(|b| {
        b.slots.swap(1, 2);
        b.fits.swap(1, 2);
    });
    refuse(|b| b.mods.push(Sangria));
    refuse(|b| {
        b.mods[0] = Brasa;
        b.fits[0].form = None;
    });
    refuse(|b| b.taught.push(Risco));
    refuse(|b| b.taught.push(Roda));
    refuse(|b| b.taught.push(Desafio));
    refuse(|b| b.taught.push(Tremor));

    let mut pending = load(LEVEL_TWO).unwrap();
    pending.player.loadout.mods.push(Brasa);
    assert!(matches!(
        load(&to_text(&pending)),
        Err(SaveError::Unreadable(_))
    ));
}

#[test]
fn migration_preserves_every_other_saved_field() {
    for old in [UNARMED, LEVEL_TWO, TWO, PINNED] {
        let new = to_text(&load(old).unwrap());
        // As fogueiras acesas são um campo novo, e a da vila já vem acesa.
        let new = new.replace("    fires: Some([\n        0,\n    ]),\n", "");
        let unchanged = |text: &str, field: &str| {
            let (before, rest) = text.split_once(field).unwrap();
            let (_, after) = rest.split_once("chests:").unwrap();
            format!("{before}{after}")
        };
        assert_eq!(
            unchanged(&old.replace("version: 5", "version: 6"), "pinned:"),
            unchanged(&new, "loadout:")
        );
    }
}
