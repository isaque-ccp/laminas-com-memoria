mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::progress::Stat;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::technique::TechniqueId;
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
