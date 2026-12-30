//! Os castelos em sequência: grades, guardas, capangas e o que os chefes deixam.

mod common;

use common::*;
use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::lands::Place;
use laminas_core::map::{Marker, TILE};
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::trial::Trial;
use laminas_core::world::{Event, World};

/// Se dá para andar da entrada deste lugar até um marcador agora.
fn walkable(w: &World, to: Marker) -> bool {
    if w.map.first(to).is_some_and(|at| w.map.veiled(at)) {
        return false;
    }
    let from = [Marker::Start, Marker::Exit(w.place.outside())];
    let from = from.into_iter().find_map(|m| w.map.first(m)).unwrap();
    w.map
        .find(to)
        .into_iter()
        .any(|at| w.map.reachable(from, at))
}

fn fell(w: &mut World, kind: EnemyKind) -> Vec<Event> {
    let foe = w.enemies.iter_mut().find(|e| e.kind == kind);
    foe.unwrap_or_else(|| panic!("falta {kind:?}")).hp = 0.0;
    w.step(&NONE)
}

fn beaten(bragar: bool, akane: bool) -> World {
    let mut w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    assert!(w.choose_starter(SwordId::VentoRaso));
    w.flags.midway = true;
    (w.flags.bragar, w.flags.akane) = (bragar, akane);
    from_text(&to_text(&w), data(), all_lands()).unwrap()
}

#[test]
fn only_the_next_world_can_be_reached() {
    let doors = [Place::Outskirts, Place::Crimson, Place::Swamp].map(Marker::Exit);
    for (bragar, akane, open) in [
        (false, false, [true, false, false]),
        (true, false, [true, true, false]),
        (true, true, [true, true, true]),
    ] {
        let w = beaten(bragar, akane);
        assert_eq!(doors.map(|door| walkable(&w, door)), open);
    }
}

#[test]
fn each_castle_has_two_guards_before_its_boss() {
    for (place, first, throne) in [
        (Place::Forge, 0, Marker::Arena),
        (Place::Palace, 2, Marker::Clearing),
    ] {
        let mut w = inside(place, ClassId::Ronin, 1);
        assert!(!walkable(&w, throne), "{place:?}");
        let kinds = [first, first + 1].map(|n| EnemyKind::VASSALS[n]);
        for kind in kinds {
            assert!(!walkable(&w, throne), "{place:?}: falta vencer {kind:?}");
            assert!(walkable(&w, Marker::Spawn(kind)), "{kind:?} preso");
            assert!(fell(&mut w, kind).contains(&Event::SealBroken { kind }));
        }
        assert!(walkable(&w, throne), "{place:?}");
        // Descansar traz os capangas de volta, mas não os guardas.
        let fire = if place == Place::Forge { 8 } else { 9 };
        use_marker(&mut w, Marker::Campfire(fire));
        assert!(w.enemies.iter().all(|e| !kinds.contains(&e.kind)));
        assert!(w.enemies.len() >= 7, "{place:?}: poucos capangas");
        let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
        assert_eq!(again.flags.vassals, w.flags.vassals);
        assert!(walkable(&again, throne));
    }
}

#[test]
fn the_nest_also_has_its_two_guards() {
    let mut w = inside(Place::Nest, ClassId::Ronin, 1);
    for kind in [EnemyKind::Apothecary, EnemyKind::Captain] {
        assert!(walkable(&w, Marker::Spawn(kind)), "{kind:?}");
        fell(&mut w, kind);
    }
    assert!(w.map.seal_open(4) && w.map.seal_open(5));
}

#[test]
fn guards_give_a_good_charm_and_a_closed_seal_answers() {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    let (x, y) = (0..w.map.h as i32)
        .flat_map(|y| (0..w.map.w as i32).map(move |x| (x, y)))
        .find(|(x, y)| w.map.tile(*x, *y) == laminas_core::map::Tile::Seal(0))
        .unwrap();
    w.enemies.retain(|e| e.kind == EnemyKind::Warden);
    w.player.pos = vec2(x as f32 - 0.4, y as f32 + 0.5) * TILE;
    w.player.facing = laminas_core::math::Dir8::Right;
    assert!(w.step(&INTERACT).contains(&Event::SealTouched(0)));
    fell(&mut w, EnemyKind::Warden);
    let events = pick_up(&mut w);
    let charm =
        |e: &Event| matches!(e, Event::Taken {item:laminas_core::workshop::Item::Amulet(_),rarity,..} if *rarity >= laminas_core::loot::Rarity::Rare);
    assert!(events.iter().any(charm), "{events:?}");
}

#[test]
fn the_iron_shield_stops_even_heavy_blows_from_the_front() {
    let hurt = |state: EnemyState| {
        let mut w = arena(SwordId::VentoRaso);
        w.spawn(EnemyKind::Warden, w.player.pos + vec2(26.0, 0.0));
        w.step(&HEAVY);
        for _ in 0..30 {
            w.enemies[0].pos = w.player.pos + vec2(26.0, 0.0);
            w.enemies[0].dir = vec2(-1.0, 0.0);
            w.enemies[0].state = state;
            w.step(&NONE);
        }
        w.enemies[0].hp < 560.0
    };
    assert!(!hurt(EnemyState::Windup { left: 60 }));
    assert!(
        hurt(EnemyState::Recover { left: 60 }),
        "depois do golpe, abre"
    );
}

#[test]
fn every_guard_warns_before_hurting() {
    for kind in EnemyKind::VASSALS.into_iter().chain([
        EnemyKind::Guard,
        EnemyKind::Scaled,
        EnemyKind::Gardener,
        EnemyKind::Viper,
        EnemyKind::Toad,
    ]) {
        let mut w = arena(SwordId::VentoRaso);
        w.spawn(kind, w.player.pos + vec2(60.0, 0.0));
        w.enemies[0].state = EnemyState::Chase;
        let (mut warned, mut hurt) = (0, 0);
        for _ in 0..1800 {
            w.player.hp = w.player.max_hp;
            let threat = |e: &laminas_core::enemy::Enemy| e.attacking();
            let marks = w.blood.thorns.iter().any(|t| t.wait > 0);
            warned += 1;
            if !(marks || w.enemies.iter().any(threat) || !w.shots.is_empty()) {
                warned = 0;
            }
            let before = warned;
            if hurts(&w.step(&NONE)) > 0 {
                hurt += 1;
                assert!(before >= 15, "{kind:?} feriu com {before} passos de aviso");
            }
        }
        assert!(
            hurt >= 3,
            "{kind:?} só acertou {hurt} vezes quem ficou parado"
        );
    }
}

#[test]
fn the_brood_of_the_matron_gives_nothing_and_has_a_limit() {
    let mut w = arena(SwordId::VentoRaso);
    w.spawn(EnemyKind::Matron, w.player.pos + vec2(90.0, 0.0));
    w.enemies[0].state = EnemyState::Chase;
    let mut most = 0;
    for _ in 0..3600 {
        w.player.hp = w.player.max_hp;
        w.step(&NONE);
        most = most.max(w.enemies.len() - 1);
    }
    assert!((1..=3).contains(&most), "{most} crias");
    let xp = w.player.xp;
    for foe in w.enemies.iter_mut().filter(|e| e.kind == EnemyKind::Leech) {
        foe.hp = 0.0;
    }
    run(&mut w, NONE, 2);
    assert_eq!((w.player.xp, w.drops.len()), (xp, 0));
}

#[test]
fn leaving_or_falling_ends_a_trial_without_the_sword() {
    let mut w = game(ClassId::Ronin, 1);
    let chest = Marker::Chest(1);
    use_marker(&mut w, chest);
    run(&mut w, NONE, 120);
    let around = w.map.first(chest).unwrap();
    let near = w
        .enemies
        .iter()
        .filter(|e| (e.pos - around).length() < 120.0);
    assert!(near.count() >= Trial::waves(chest)[0].len());
    let before = w.enemies.len();
    w.player.pos = w.map.first(Marker::Campfire(4)).unwrap() + vec2(0.0, TILE);
    assert!(w.step(&NONE).contains(&Event::TrialLost));
    assert!(w.trial.is_none() && w.enemies.len() < before);
    assert!(!w.flags.chests[1]);
    // Dá para tentar de novo.
    run(&mut w, NONE, 60);
    assert!(use_marker(&mut w, chest).contains(&Event::TrialWave(0)));
    assert!(
        beat_trial(&mut w)
            .iter()
            .any(|e| matches!(e, Event::SwordFound(_)))
    );
}

#[test]
fn each_boss_gives_one_of_three_small_boons() {
    let mut w = inside(Place::Forge, ClassId::Ronin, 1);
    assert_eq!(w.owed_boon(), None);
    assert!(!w.choose_boon(Boon::AnvilArm), "ainda não ganhou");
    fell(&mut w, EnemyKind::Bragar);
    assert_eq!(w.owed_boon(), Some(EnemyKind::Bragar));
    assert_eq!(Boon::offered(EnemyKind::Bragar).len(), 3);
    assert!(!w.choose_boon(Boon::ThickBlood), "este é de Akane");
    let stamina = w.player.max_stamina;
    assert!(w.choose_boon(Boon::BellowsBreath));
    assert_eq!(w.player.max_stamina, stamina + 10.0);
    assert!(!w.choose_boon(Boon::AnvilArm), "só um");
    let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(again.player.boons, [Boon::BellowsBreath]);
    assert_eq!(again.player.max_stamina, w.player.max_stamina);
    assert_eq!(again.owed_boon(), None);
}

#[test]
fn who_beat_the_bosses_before_the_boons_can_still_choose() {
    let mut w = beaten(true, true);
    assert_eq!(w.owed_boon(), Some(EnemyKind::Bragar));
    assert!(w.choose_boon(Boon::IronSkin));
    assert_eq!(w.owed_boon(), Some(EnemyKind::Akane));
    let hp = w.player.max_hp;
    assert!(w.choose_boon(Boon::ThickBlood));
    assert_eq!(w.player.max_hp, hp + 15.0);
    assert_eq!(w.owed_boon(), None);
    // Um arquivo com um bônus que o jogador não ganhou é recusado.
    let text = to_text(&w).replace("bragar: true", "bragar: false");
    assert!(from_text(&text, data(), all_lands()).is_err());
}

/// Com os dois guardas do castelo já vencidos.
fn at_the_throne(place: Place) -> World {
    let mut w = inside(place, ClassId::Ronin, 1);
    let first = if place == Place::Forge { 0 } else { 2 };
    for n in [first, first + 1] {
        fell(&mut w, EnemyKind::VASSALS[n]);
    }
    w
}

fn fall(w: &mut World) -> Vec<Event> {
    w.player.hp = 0.0;
    w.player.action = laminas_core::player::Action::Dead;
    run(w, NONE, 200)
}

#[test]
fn the_door_of_each_boss_is_a_checkpoint() {
    for (place, boss, throne) in [
        (Place::Forge, EnemyKind::Bragar, Marker::Arena),
        (Place::Palace, EnemyKind::Akane, Marker::Clearing),
    ] {
        let mut w = at_the_throne(place);
        let door = w.map.doorstep().unwrap();
        assert!(!w.map.in_arena(door) && walkable(&w, throne));
        // Antes de chegar à porta, cair ainda leva à fogueira da entrada.
        assert!(!fall(&mut w).contains(&Event::AtTheDoor(boss)));
        w.player.pos = door;
        assert!(run(&mut w, NONE, 8).contains(&Event::Checkpoint));
        assert!(
            !run(&mut w, NONE, 30).contains(&Event::Checkpoint),
            "uma vez só"
        );
        w.player.pos = w.map.first(throne).unwrap() + vec2(0.0, 64.0);
        assert!(w.step(&NONE).contains(&Event::ArenaLocked));
        let events = fall(&mut w);
        assert!(events.contains(&Event::AtTheDoor(boss)));
        assert_eq!(w.player.pos, door);
        assert!(!w.arena_locked && w.player.hp == w.player.max_hp);
        // Fechar o jogo ali não perde o checkpoint.
        let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
        assert_eq!((again.place, again.player.pos), (place, door));
        assert_eq!(again.boss_ahead(), Some(boss));
        // Vencer o chefe encerra o checkpoint.
        fell(&mut w, boss);
        assert_eq!(w.boss_ahead(), None);
    }
}

#[test]
fn leaving_the_castle_keeps_what_was_beaten() {
    let mut w = at_the_throne(Place::Forge);
    w.player.pos = w.map.doorstep().unwrap();
    run(&mut w, NONE, 8);
    fall(&mut w);
    assert_eq!(w.leave_castle(), [Event::Entered(Place::Road)]);
    assert_eq!((w.place, w.boss_ahead()), (Place::Road, None));
    let near = Place::Road.fires().unwrap().into_iter().min_by(|&a, &b| {
        let gap = |n| (w.map.first(Marker::Campfire(n)).unwrap() - w.player.pos).length();
        gap(a).total_cmp(&gap(b))
    });
    assert_eq!(Some(w.last_campfire), near, "a fogueira mais perto da Fortaleza");
    fall(&mut w);
    assert_eq!(w.place, Place::Road);
    cross(&mut w, Place::Forge);
    assert!(walkable(&w, Marker::Arena), "os guardas não voltam");
}

#[test]
fn a_checkpoint_without_a_throne_is_refused() {
    let text = to_text(&at_the_throne(Place::Forge));
    let odd = text.replace("doorstep: None", "doorstep: Some(Ruins)");
    assert_ne!(odd, text);
    assert!(from_text(&odd, data(), all_lands()).is_err());
}

#[test]
fn walking_out_leaves_the_checkpoint_behind() {
    let mut w = at_the_throne(Place::Forge);
    w.player.pos = w.map.doorstep().unwrap();
    assert!(run(&mut w, NONE, 8).contains(&Event::Checkpoint));
    w.travel(Place::Road, &mut Vec::new());
    assert_eq!(w.boss_ahead(), None);
    let events = fall(&mut w);
    assert!(!events.contains(&Event::AtTheDoor(EnemyKind::Bragar)));
}
