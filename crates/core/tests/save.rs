mod common;

use common::*;
use laminas_core::blades::Blade;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Effect, Gear, Side, Spot};
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::{Rng, vec2};
use laminas_core::modifier::ModId;
use laminas_core::tree::{ATTACK_FIRST, LIFE_FIRST};
use laminas_core::save::{SAVE_VERSION, SaveError, from_text, to_text, version_of};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::World;

/// Uma partida já bem avançada.
fn advanced() -> World {
    let mut w = game(ClassId::Knight, 3);
    w.flags.chests[0] = true;
    w.player.owned.push(SwordId::QuebraMuro);
    w.player.gain_xp(1000);
    for wanted in [ATTACK_FIRST, LIFE_FIRST, LIFE_FIRST, ATTACK_FIRST] {
        assert!(w.grow_towards(&wanted));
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
    let mut before = advanced();
    assert!(before.enemies.iter().any(|e| e.den == Some(0)));
    before.flags.lairs[0] = true;
    let after = load(&to_text(&before)).unwrap();
    let (a, b) = (&before.player, &after.player);
    assert_eq!(
        (a.class, a.level, a.xp, a.points),
        (b.class, b.level, b.xp, b.points)
    );
    assert_eq!(a.tree_nodes(), b.tree_nodes());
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
    assert!(after.map.first(Marker::Den(0)).is_some());
    assert!(!after.enemies.iter().any(|e| e.den == Some(0)), "o Slime Ancião voltou");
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
        ("points: 0", "points: 200"),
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
    assert_eq!(SAVE_VERSION, 10);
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
    // A segunda peça é a mítica, com cinco ou seis status; a última, a incomum, com dois.
    let mythic = &pieces[1];
    assert_eq!(mythic.rarity, Rarity::Mythic);
    let kind = |i: usize| format!("kind: {:?},", mythic.affixes[i].kind);
    let effect = format!("effect: Some({:?}),", mythic.effect.unwrap());
    assert!(mythic.affixes.len() >= 5 && Effect::of(mythic.item).len() == 6);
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
            "valor acima do limite",
            line(&text, "affixes: [", "value:", "value: 1001,"),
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

#[test]
fn the_loadout_survives_closing_the_game() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.start_build(SkillId::Risco, ModId::Leque));
    w.player.gain_xp(2050);
    (w.flags.bragar, w.flags.akane, w.flags.embers[1]) = (true, true, true);
    assert!(w.player.put_skill(1, Some(SkillId::Roda)));
    for (slot, id) in [(0, ModId::Brasa), (1, ModId::Peconha)] {
        assert!(w.choose_mod(id));
        assert!(w.fit(slot, id));
    }
    let text = to_text(&w);
    assert_eq!(version_of(&text), Some(SAVE_VERSION));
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
}

/// Os jogos de antes desta versão: os três formatos que o jogo já gravou.
fn older() -> [String; 3] {
    let now = to_text(&armoury());
    let as_of = |version| now.replacen("version: 10", &format!("version: {version}"), 1);
    [include_str!("saves/v5_pinned.ron").to_string(), as_of(6), as_of(7)]
}

#[test]
fn saves_of_older_versions_are_refused() {
    for (text, version) in older().iter().zip([5, 6, 7]) {
        assert_eq!(version_of(text), Some(version));
        let why = load(text).err().unwrap();
        assert_eq!(why, SaveError::Version(version));
        assert_eq!(
            why.to_string(),
            format!("é da versão {version}, e este jogo lê a versão 10")
        );
    }
}

/// Uma mítica em uso com selo, maldição, efeito a mais e um status no tier VI.
fn cursed() -> (World, u32) {
    let mut w = game(ClassId::Knight, 3);
    let id = SwordId::VentoRaso;
    let mut gear = w.roll_gear(Item::Weapon(id), Rarity::Mythic);
    let top = gear.draw(gear.affixes[0].kind, 6, &w.data.loot, &mut Rng::new(1));
    gear.affixes[0] = top;
    gear.sealed = Some(gear.affixes[1].kind);
    gear.cursed = true;
    gear.effect = Some(Effect::Ruin);
    gear.extra = Some(Effect::Echo);
    let number = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, number));
    (w, number)
}

#[test]
fn seal_curse_extra_effect_and_the_sixth_tier_survive_closing_the_game() {
    let (w, id) = cursed();
    let before = w.player.gear_by(id).unwrap();
    assert_eq!(before.affixes[0].tier, 6);
    let again = load(&to_text(&w)).unwrap();
    assert_eq!(again.player.gear_by(id), Some(before));
    let kind = before.affixes[0].kind;
    assert_eq!(again.player.stat(kind), w.player.stat(kind));
}

#[test]
fn impossible_curses_and_sides_are_refused() {
    let (w, id) = cursed();
    let good = w.player.gear_by(id).unwrap().clone();
    let refused = |change: &dyn Fn(&mut Gear)| {
        let (mut w, _) = cursed();
        let mut gear = good.clone();
        change(&mut gear);
        gear.id = w.roll_gear(gear.item, Rarity::Common).id;
        w.collect_gear(gear.clone(), &mut Vec::new());
        match load(&to_text(&w)) {
            Ok(_) => false,
            Err(SaveError::Unreadable(_)) => true,
            Err(other) => panic!("{other}"),
        }
    };
    assert!(!refused(&|_| {}));
    let unused = AffixKind::ALL
        .into_iter()
        .find(|&k| good.value(k) == 0)
        .unwrap();
    assert!(refused(&|g| g.sealed = Some(unused)), "selo sem status");
    assert!(refused(&|g| g.cursed = false), "VI e efeito sem maldição");
    assert!(refused(&|g| g.extra = Some(Effect::Ruin)), "efeito repetido");
    assert!(refused(&|g| g.extra = Some(Effect::LiveStep)), "de outra peça");
    assert!(refused(&|g| g.affixes[0].tier = 7), "tier sete");
    // Um status que não nasce em arma.
    let stray = Affix {
        kind: AffixKind::Stride,
        tier: 1,
        value: 10,
    };
    let spots = &w.data.loot.affixes[AffixKind::Stride as usize].spots;
    assert!(!spots.contains(&Spot::Weapon));
    assert!(
        refused(&|g| {
            g.affixes.retain(|a| a.kind.side() == Side::Force);
            g.sealed = None;
            g.affixes.truncate(2);
            g.affixes.push(stray);
        }),
        "status de outra peça"
    );
    // Quatro de um lado em uma peça de seis espaços.
    let force = [AffixKind::Edge, AffixKind::Fire, AffixKind::Venom, AffixKind::Blood];
    let four = |count: usize| {
        move |g: &mut Gear| {
            g.sealed = None;
            g.affixes = force[..count]
                .iter()
                .map(|&kind| Affix {
                    kind,
                    tier: 1,
                    value: 40,
                })
                .collect();
        }
    };
    assert!(!refused(&four(3)));
    assert!(refused(&four(4)), "status demais de um lado");
}
