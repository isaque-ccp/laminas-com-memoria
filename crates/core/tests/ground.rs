//! A coleta à mão: o toque pega, segurar recicla, e as peças dos guardas ficam salvas.

mod common;

use common::*;
use laminas_core::gear::AffixKind;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::ground::{Focus, RECYCLE_HOLD};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{Charm, CharmKind, Drop, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Vec2, vec2};
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// O passo em que o botão desce, e os passos em que ele continua apertado.
const PRESS: Input = Input {
    interact: true,
    interact_held: true,
    ..NONE
};
const HOLD: Input = Input {
    interact_held: true,
    ..NONE
};

const AMULET: Charm = Charm {
    kind: CharmKind::Fang,
    rarity: Rarity::Rare,
};

/// Deixa uma arma no chão, a `offset` do jogador, e espera ela assentar.
fn weapon(w: &mut World, id: SwordId, rarity: Rarity, offset: Vec2) {
    let gear = w.roll_gear(Item::Weapon(id), rarity);
    w.let_fall(Prize::Gear(gear), w.player.pos + offset);
    run(w, NONE, 30);
}

fn amulet(w: &mut World, offset: Vec2) {
    let gear = w.roll_gear(Item::Amulet(AMULET.kind), AMULET.rarity);
    w.let_fall(Prize::Gear(gear), w.player.pos + offset);
    run(w, NONE, 30);
}

/// Uma arena com uma arma conhecida no pé do jogador.
fn over_a_piece() -> World {
    let mut w = arena(SwordId::VentoRaso);
    weapon(&mut w, SwordId::VentoRaso, Rarity::Rare, Vec2::ZERO);
    w
}

fn holding() -> World {
    let mut w = over_a_piece();
    w.step(&PRESS);
    run(&mut w, HOLD, 5);
    assert!(w.picking.is_some());
    w
}

fn scrapped(events: &[Event]) -> Vec<u32> {
    let found = events.iter().filter_map(|e| match e {
        Event::Scrapped { fragments, .. } => Some(*fragments),
        _ => None,
    });
    found.collect()
}

#[test]
fn walking_over_a_piece_leaves_it_there() {
    let mut w = arena(SwordId::VentoRaso);
    weapon(&mut w, SwordId::VentoRaso, Rarity::Rare, Vec2::ZERO);
    amulet(&mut w, Vec2::ZERO);
    let events = run(&mut w, NONE, 120);
    assert_eq!(w.drops.len(), 2);
    assert!(w.drops.iter().all(|d| d.pos == w.player.pos), "nada voa");
    assert!(w.player.gear().is_empty() && armed(&events).is_empty());
    assert_eq!(w.player.current(Item::Amulet(CharmKind::Fang)), None);

    w.player.hp = 50.0;
    w.let_fall(Prize::Orb, w.player.pos + vec2(30.0, 0.0));
    assert!(run(&mut w, NONE, 60).contains(&Event::Healed { amount: 10 }));
    assert_eq!(w.drops.len(), 2);
}

#[test]
fn a_piece_that_just_fell_cannot_be_touched() {
    let mut w = arena(SwordId::VentoRaso);
    let gear = w.roll_gear(Item::Amulet(AMULET.kind), AMULET.rarity);
    w.let_fall(Prize::Gear(gear), w.player.pos);
    w.step(&INTERACT);
    assert_eq!((w.focus(), w.drops.len()), (None, 1));
}

#[test]
fn a_tap_takes_one_piece() {
    let mut w = arena(SwordId::VentoRaso);
    weapon(&mut w, SwordId::VentoRaso, Rarity::Rare, Vec2::ZERO);
    weapon(&mut w, SwordId::VentoRaso, Rarity::Common, Vec2::ZERO);
    assert_ne!(w.drops[0].id, w.drops[1].id);
    assert_eq!(armed(&w.step(&INTERACT)).len(), 1);
    assert_eq!((w.drops.len(), w.player.gear().len()), (1, 1));
    assert_eq!(armed(&w.step(&INTERACT)).len(), 1);
    assert_eq!((w.drops.len(), w.player.gear().len()), (0, 2));

    // Um toque que ainda não soltou só pega ao soltar.
    amulet(&mut w, Vec2::ZERO);
    assert!(w.step(&PRESS).is_empty());
    assert!(w.step(&NONE).iter().any(|e|matches!(e,Event::Taken{item:Item::Amulet(kind),rarity,..} if (*kind,*rarity)==(AMULET.kind,AMULET.rarity))));
    assert!(w.drops.is_empty() && w.picking.is_none());
}

#[test]
fn holding_scraps_once() {
    let mut w = over_a_piece();
    weapon(&mut w, SwordId::VentoRaso, Rarity::Epic, Vec2::ZERO);
    let before = w.player.workshop.fragments;
    let mut events = w.step(&PRESS);
    events.extend(run(&mut w, HOLD, RECYCLE_HOLD - 2));
    assert!(scrapped(&events).is_empty() && w.drops.len() == 2);
    events.extend(run(&mut w, HOLD, 100));
    assert_eq!(scrapped(&events), [Rarity::Rare.value()]);
    assert_eq!(w.player.workshop.fragments, before + Rarity::Rare.value());
    assert_eq!(w.drops.len(), 1, "a outra fica, mesmo com o botão apertado");
    assert!(w.player.gear().is_empty() && armed(&events).is_empty());

    // Soltar um passo antes pega.
    let mut w = over_a_piece();
    w.step(&PRESS);
    run(&mut w, HOLD, RECYCLE_HOLD - 2);
    assert_eq!(armed(&w.step(&NONE)).len(), 1);
    assert_eq!(w.player.workshop.fragments, 0);
}

#[test]
fn a_full_purse_does_not_overflow() {
    let mut w = over_a_piece();
    w.player.workshop.fragments = u32::MAX - 1;
    w.step(&PRESS);
    run(&mut w, HOLD, RECYCLE_HOLD);
    assert_eq!(w.player.workshop.fragments, u32::MAX);
    assert!(w.drops.is_empty());
}

#[test]
fn a_press_that_began_elsewhere_does_nothing() {
    let mut w = arena(SwordId::VentoRaso);
    let at = w.player.pos;
    weapon(&mut w, SwordId::VentoRaso, Rarity::Rare, Vec2::ZERO);
    w.player.pos = at + vec2(60.0, 0.0);
    w.step(&PRESS);
    run(&mut w, HOLD, 5);
    w.player.pos = at;
    let events = run(&mut w, HOLD, 100);
    assert!(scrapped(&events).is_empty() && w.picking.is_none());
    run(&mut w, NONE, 2);
    assert_eq!((w.drops.len(), w.player.gear().len()), (1, 0));
}

#[test]
fn moving_is_fine_while_the_same_piece_stays_in_reach() {
    let mut w = holding();
    let right = Input {
        mv: vec2(1.0, 0.0),
        ..HOLD
    };
    run(&mut w, right, 5);
    assert!(w.picking.is_some());
    assert_eq!(scrapped(&run(&mut w, HOLD, RECYCLE_HOLD)).len(), 1);
}

#[test]
fn being_hit_leaving_dying_or_crossing_a_portal_cancels() {
    let kept = |w: &World| {
        assert!(w.picking.is_none());
        assert_eq!((w.drops.len(), w.player.gear().len()), (1, 0));
        assert_eq!(w.player.workshop.fragments, 0);
    };

    let mut w = holding();
    striking_skeleton(&mut w, 1.0, 1);
    assert!(hurts(&run(&mut w, HOLD, 2)) > 0);
    run(&mut w, HOLD, 60);
    kept(&w);

    let mut w = holding();
    w.player.pos += vec2(40.0, 0.0);
    w.step(&HOLD);
    kept(&w);

    let mut w = holding();
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, HOLD, 2);
    assert!(!w.player.alive());
    kept(&w);

    let mut w = game(ClassId::Ronin, 1);
    weapon(&mut w, SwordId::VentoRaso, Rarity::Rare, Vec2::ZERO);
    w.step(&PRESS);
    assert!(w.picking.is_some());
    w.travel(Place::Edge, &mut Vec::new());
    assert!(w.picking.is_none());
    run(&mut w, HOLD, 40);
    w.travel(Place::Village, &mut Vec::new());
    assert_eq!(w.drops.len(), 1);
    assert_eq!(w.player.workshop.fragments, 0);

    let mut w = holding();
    w.step(&Input {
        dodge: true,
        ..HOLD
    });
    run(&mut w, HOLD, 60);
    kept(&w);
}

#[test]
fn an_unknown_weapon_cannot_be_scrapped() {
    let mut w = arena(SwordId::VentoRaso);
    weapon(&mut w, SwordId::QuebraMuro, Rarity::Rare, Vec2::ZERO);
    assert!(!w.can_scrap(&w.drops[0]));
    w.step(&PRESS);
    let events = run(&mut w, HOLD, 100);
    assert!(scrapped(&events).is_empty() && w.drops.len() == 1);
    assert_eq!(armed(&w.step(&NONE)).len(), 1);
    assert!(w.player.owned.contains(&SwordId::QuebraMuro));

    // O primeiro amuleto do tipo também fica.
    amulet(&mut w, Vec2::ZERO);
    assert!(!w.can_scrap(&w.drops[0]));
}

#[test]
fn the_nearest_thing_wins() {
    let mut w = game(ClassId::Ronin, 1);
    let smith = w.map.first(Marker::Smith).unwrap();
    w.player.pos = smith + vec2(0.0, 16.0);
    assert_eq!(w.focus(), Some(Focus::Marker(Marker::Smith)));
    amulet(&mut w, vec2(0.0, 20.0));
    assert_eq!(w.focus(), Some(Focus::Marker(Marker::Smith)));
    assert!(w.step(&INTERACT).contains(&Event::Talk(0)));
    assert_eq!(w.drops.len(), 1);

    // No empate, a peça.
    let id = w.drops[0].id;
    w.drops[0].pos = w.player.pos + vec2(0.0, 16.0);
    assert_eq!(w.focus(), Some(Focus::Drop(id)));
    w.drops[0].pos = w.player.pos + vec2(0.0, 4.0);
    assert_eq!(w.focus(), Some(Focus::Drop(id)));
    let events = w.step(&INTERACT);
    assert!(events.iter().any(|e|matches!(e,Event::Taken{item:Item::Amulet(kind),rarity,..} if (*kind,*rarity)==(AMULET.kind,AMULET.rarity))));
    assert!(!events.contains(&Event::Talk(0)));
}

fn equipment(drops: &[Drop]) -> Vec<&Drop> {
    let pieces = drops.iter().filter(|d| matches!(d.prize, Prize::Gear(_)));
    pieces.collect()
}

/// O que identifica uma peça no chão, sem o número dela lá, que é refeito ao abrir.
fn laid(drops: &[Drop]) -> Vec<(Vec2, Prize, bool)> {
    let pieces = equipment(drops).into_iter();
    pieces.map(|d| (d.pos, d.prize.clone(), d.kept)).collect()
}

/// Uma partida na Fortaleza com o que o Vigia deixou.
fn warden_fell() -> World {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    w.enemies.retain(|e| e.kind == EnemyKind::Warden);
    w.enemies[0].hp = 0.0;
    w.step(&NONE);
    run(&mut w, NONE, 2);
    w
}

#[test]
fn one_time_guards_leave_kept_pieces() {
    let guards = EnemyKind::VASSALS
        .into_iter()
        .chain([EnemyKind::Duelist, EnemyKind::Gardener]);
    for kind in guards {
        let mut w = arena(SwordId::VentoRaso);
        let mut events = Vec::new();
        for _ in 0..40 {
            w.spawn(kind, w.player.pos + vec2(100.0, 0.0));
            w.enemies.last_mut().unwrap().hp = 0.0;
            events.extend(w.step(&NONE));
        }
        assert!(armed(&events).is_empty(), "{kind:?}");
        assert!(!events.iter().any(|e| matches!(
            e,
            Event::Taken {
                item: Item::Amulet(_),
                ..
            }
        )));
        let pieces = equipment(&w.drops);
        assert!(!pieces.is_empty(), "{kind:?}");
        assert!(pieces.iter().all(|d| d.kept), "{kind:?}");
        let told = |e: &Event| matches!(e, Event::Dropped { kept: true, .. });
        assert!(events.iter().any(told), "{kind:?}");
    }

    let mut w = warden_fell();
    let left = laid(&w.drops);
    assert!(
        left.iter()
            .any(|p| matches!(&p.1, Prize::Gear(g) if g.sword().is_some()))
    );
    // De outro lugar, também se grava.
    w.travel(Place::Road, &mut Vec::new());
    let mut again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    again.travel(Place::Forge, &mut Vec::new());
    assert_eq!(laid(&again.drops), left);
    let events = run(&mut again, NONE, 3);
    assert!(!events.iter().any(|e| matches!(e, Event::Dropped { .. })));

    // Pegar tira do save.
    let drops = again.drops.len();
    again.enemies.clear();
    again.player.pos = again.drops[0].pos;
    again.step(&INTERACT);
    assert_eq!(again.drops.len(), drops - 1);
    let mut third = from_text(&to_text(&again), data(), all_lands()).unwrap();
    third.travel(Place::Forge, &mut Vec::new());
    assert_eq!(laid(&third.drops), laid(&again.drops));
}

#[test]
fn common_enemies_and_renewable_dens_are_not_saved() {
    let mut w = inside(Place::Crimson, ClassId::Ronin, 1);
    // Sorte de sobra, para todo inimigo deixar as três peças.
    w.player.bonus.sheet.add(AffixKind::Luck, 1000.0);
    let leech = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Leech && e.den.is_none() && e.horde.is_none());
    leech.unwrap().hp = 0.0;
    w.step(&NONE);
    let pieces = |w: &World| w.drops.iter().filter(|d| matches!(d.prize, Prize::Gear(_))).count();
    assert_eq!(pieces(&w), 3);
    let champion = w.enemies.iter_mut().find(|e| e.den.is_some() && !e.kind.elite());
    let champion = champion.unwrap();
    let den = champion.den.unwrap();
    champion.hp = 0.0;
    w.step(&NONE);
    use_marker(&mut w, Marker::Den(den));
    assert!(pieces(&w) >= 6);
    assert!(w.drops.iter().all(|d| !d.kept));
    let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(!to_text(&again).contains("Blade("));
}

#[test]
fn an_impossible_piece_on_the_ground_is_refused() {
    let w = warden_fell();
    let text = to_text(&w);
    let from = text.find("    ground: [").expect("falta o chão no save");
    let (head, ground) = text.split_at(from);
    let load = |ground: String| from_text(&format!("{head}{ground}"), data(), all_lands());
    assert!(load(ground.to_string()).is_ok());

    let swap = |start: &str, new: &str| {
        let at = ground.find(start).unwrap_or_else(|| panic!("{start}"));
        let end = at + ground[at..].find('\n').unwrap();
        format!("{}{new}{}", &ground[..at], &ground[end..])
    };
    for bad in [
        swap("pos: ", "pos: (-40.0, 20.0),"),
        swap("pos: ", "pos: (20.0, 900000.0),"),
        swap("pos: ", "pos: (NaN, 20.0),"),
        swap("pos: ", "pos: (20.0, inf),"),
        swap("place: ", "place: Nenhures,"),
        // A peça do Vigia é rara ou melhor, com mais status do que uma comum tem.
        {
            let at = ground.find("item: Weapon(").unwrap();
            let (charm, blade) = ground.split_at(at);
            let start = blade.find("rarity: ").unwrap();
            let end = start + blade[start..].find('\n').unwrap();
            format!("{charm}{}rarity: Common,{}", &blade[..start], &blade[end..])
        },
        swap("id: ", "id: 999999,"),
    ] {
        assert!(load(bad.clone()).is_err(), "{bad}");
    }

    // O número de uma peça da mochila não se repete no chão.
    let owned = w.player.gear()[0].id;
    assert!(load(swap("id: ", &format!("id: {owned},"))).is_err());
}
