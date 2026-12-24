mod common;

use common::*;
use laminas_core::blades::Blade;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{AffixKind, Effect, Gear};
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::progress::Stat;
use laminas_core::save::{SAVE_VERSION, SaveError, from_text, to_text, version_of};
use laminas_core::technique::TechniqueId;
use laminas_core::workshop::{Item, Piece};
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
    assert!(w.player.pin_technique(Some(TechniqueId::PassoCortante)));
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
        (&a.owned, a.equipped, a.pinned),
        (&b.owned, b.equipped, b.pinned)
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
    w.player.toggle_favorite(Piece::Gear(other));
    w
}

#[test]
fn gear_survives_closing_the_game() {
    let mut before = armoury();
    let mut after = load(&to_text(&before)).unwrap();
    assert_eq!(version_of(&to_text(&before)), Some(SAVE_VERSION));
    assert_eq!(SAVE_VERSION, 4);
    assert_eq!(after.player.gear(), before.player.gear());
    let id = SwordId::VentoRaso;
    assert_eq!(after.player.gear_of(id), before.player.gear_of(id));
    assert!(after.player.gear_of(id).unwrap().effect.is_some());
    assert!(after.player.gear().iter().any(|g| g.favorite));
    assert_eq!(after.melted, 0);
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

/// Quantas peças de cada grau, por arma.
fn grades(w: &World, id: SwordId) -> [u32; 7] {
    Rarity::ALL.map(|r| w.player.copies(id, r))
}

#[test]
fn old_saves_become_pieces() {
    for (version, text) in [(3, OLD_V3), (2, OLD_V2)] {
        assert_eq!(version_of(text), Some(version));
        let w = load(text).unwrap();
        let p = &w.player;
        assert_eq!((p.level, p.xp, p.strength, p.vigor), (5, 149, 1, 2));
        let memory = |id| (p.memory(id).level, p.memory(id).xp);
        assert_eq!(memory(SwordId::VentoRaso), (5, 0));
        assert_eq!(memory(SwordId::QuebraMuro), (2, 15));
        let hands = [Some(SwordId::VentoRaso), Some(SwordId::QuebraMuro)];
        assert_eq!(p.equipped, hands);
        assert_eq!(grades(&w, SwordId::VentoRaso), [4, 0, 0, 1, 0, 0, 0]);
        assert_eq!(grades(&w, SwordId::Agulha), [0, 0, 2, 0, 0, 0, 0]);
        assert_eq!(grades(&w, SwordId::QuebraMuro), [0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(p.rarity(SwordId::VentoRaso), Rarity::Epic);
        assert!(
            p.gear()
                .iter()
                .all(|g| g.affixes.len() == g.rarity.affixes())
        );
        let favorite = |g: &Gear| g.favorite == (g.item == Item::Weapon(SwordId::Agulha));
        assert!(p.gear().iter().all(favorite));
        assert_eq!(p.workshop.favorites, [Item::Amulet(CharmKind::Fang)]);
        assert_eq!(p.workshop.fragments, 40);
        assert_eq!(
            p.stock(Item::Amulet(CharmKind::Heart)),
            [1, 0, 1, 0, 0, 0, 0]
        );
        assert_eq!(
            p.bag.worn(),
            &[Some(CharmKind::Heart), Some(CharmKind::Fang), None]
        );
        assert_eq!(w.melted, 0);
    }

    let w = load(OLD_THREE_GRADES).unwrap();
    let p = &w.player;
    assert_eq!((p.level, p.strength, p.vigor), (3, 1, 1));
    assert_eq!(
        p.equipped,
        [Some(SwordId::VentoRaso), Some(SwordId::Agulha)]
    );
    assert_eq!(grades(&w, SwordId::VentoRaso), [8, 0, 3, 0, 2, 0, 0]);
    assert_eq!(grades(&w, SwordId::Agulha), [1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(
        p.stock(Item::Amulet(CharmKind::Heart)),
        [4, 0, 2, 0, 1, 0, 0]
    );
    assert!(p.bag.wears(CharmKind::Heart));
    assert_eq!(p.workshop, Default::default());

    let w = load(OLD_NO_GRADES).unwrap();
    for id in [SwordId::VentoRaso, SwordId::Agulha] {
        assert_eq!(grades(&w, id), [0, 0, 1, 0, 0, 0, 0], "{id:?}");
    }
    assert_eq!(w.player.memory(SwordId::Agulha).level, 2);
}

#[test]
fn opening_an_old_save_twice_gives_the_same_pieces() {
    for text in [OLD_V3, OLD_V2, OLD_THREE_GRADES, OLD_NO_GRADES] {
        let (a, b) = (load(text).unwrap(), load(text).unwrap());
        assert_eq!(a.player.gear(), b.player.gear());
    }
}

#[test]
fn a_known_weapon_without_any_copy_gets_a_common_one() {
    let text = OLD_V3.replace(
        "copies: (0, 0, 2, 0, 0, 0, 0)",
        "copies: (0, 0, 0, 0, 0, 0, 0)",
    );
    assert_ne!(text, OLD_V3);
    let w = load(&text).unwrap();
    assert_eq!(grades(&w, SwordId::Agulha), [1, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn an_old_save_with_millions_of_copies_keeps_twenty() {
    let text = OLD_V3.replace(
        "copies: (4, 0, 0, 1, 0, 0, 0)",
        "copies: (4294967295, 0, 0, 1, 0, 0, 0)",
    );
    assert_ne!(text, OLD_V3);
    let start = std::time::Instant::now();
    let w = load(&text).unwrap();
    assert!(start.elapsed().as_secs() < 1);
    assert_eq!(grades(&w, SwordId::VentoRaso), [19, 0, 0, 1, 0, 0, 0]);
    assert_eq!(w.player.rarity(SwordId::VentoRaso), Rarity::Epic);
    assert_eq!(w.melted, u32::MAX - 19);
    assert_eq!(w.player.workshop.fragments, u32::MAX);

    let all =
        "(4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295, 4294967295)";
    let text = OLD_V3.replace("(4, 0, 0, 1, 0, 0, 0)", all);
    let w = load(&text).unwrap();
    assert_eq!(grades(&w, SwordId::VentoRaso), [0, 0, 0, 0, 0, 0, 20]);
    assert_eq!(
        (w.melted, w.player.workshop.fragments),
        (u32::MAX, u32::MAX)
    );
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
