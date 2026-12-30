//! A trilha da vila até Bragar, incluindo o que fica depois de sortear outro mapa.

mod common;

use common::*;
use laminas_core::campfire::FIRES;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::dens::Den;
use laminas_core::horde::band;
use laminas_core::lands::Place::{self, *};
use laminas_core::loot::Prize;
use laminas_core::map::{Map, Marker, TILE, Tile, tile_of};
use laminas_core::math::vec2;
use laminas_core::player::Action;
use laminas_core::progress::lesson;
use laminas_core::save::{SAVE_VERSION, from_text, to_text};
use laminas_core::world::{Event, World};

fn reopen(w: &World) -> World {
    from_text(&to_text(w), data(), all_lands()).unwrap()
}

fn fall(w: &mut World) {
    w.player.action = Action::Dead;
    w.player.hp = 0.;
    assert!(run(w, NONE, 200).contains(&Event::Respawned));
}

fn defeat(w: &mut World) -> Vec<Event> {
    w.enemies.iter_mut().find(|e| e.den == Some(0)).unwrap().hp = 0.;
    w.step(&NONE)
}

#[test]
fn the_map_lasts_until_the_village_or_a_reload() {
    let lands = all_lands();
    assert!(Place::FIXED.iter().all(|&p| lands.map(p).is_some()));
    assert!(Place::AREAS.iter().all(|&p| lands.map(p).is_none()));
    let mut w = game(ClassId::Ronin, 11);
    cross(&mut w, Edge);
    let first = w.map.seed();
    assert_ne!(first, 0);
    let far = w.map.first(Marker::Den(0)).unwrap();
    w.seen.look(far);
    assert!(use_marker(&mut w, Marker::Campfire(1)).contains(&Event::Rested));
    fall(&mut w);
    assert_eq!(w.map.seed(), first);
    cross(&mut w, Thicket);
    let second = w.map.seed();
    cross(&mut w, Edge);
    assert_eq!(w.map.seed(), first);
    assert!(w.seen.at(far));
    cross(&mut w, Village);
    assert!(w.visited(Edge) && w.visited(Thicket));
    assert_eq!(w.map.seed(), 0);
    use_marker(&mut w, Marker::Campfire(0));
    let mut saved = reopen(&w);
    cross(&mut w, Edge);
    cross(&mut saved, Edge);
    assert_ne!(w.map.seed(), first);
    assert_eq!(saved.map.seed(), w.map.seed(), "o save retoma o próximo sorteio");
    assert_eq!(saved.seen, w.seen);
    assert!(!w.seen.at(w.map.first(Marker::Den(0)).unwrap()));
    cross(&mut w, Thicket);
    assert_ne!(w.map.seed(), second);
    let mut back = reopen(&w);
    assert_eq!(back.place, Thicket);
    assert_ne!(back.map.seed(), w.map.seed());
    assert!(back.visited(Edge));
    cross(&mut back, Edge);
    assert_ne!(back.map.seed(), saved.map.seed());
}

#[test]
fn riding_or_waking_in_the_village_also_replaces_maps() {
    let mut w = game(ClassId::Ronin, 42);
    cross(&mut w, Edge);
    let first = w.map.seed();
    use_marker(&mut w, Marker::Campfire(1));
    assert_eq!(w.ride(0), [Event::Rode(0)]);
    assert_eq!(w.ride(1), [Event::Rode(1)]);
    let second = w.map.seed();
    assert_ne!(first, second);
    w.last_campfire = 0;
    fall(&mut w);
    assert_eq!(w.place, Village);
    cross(&mut w, Edge);
    assert_ne!(w.map.seed(), second);
}

#[test]
fn both_gates_open_on_the_kill_before_the_chest() {
    let mut w = game(ClassId::Ronin, 17);
    let gate = Marker::Exit(Outskirts);
    let locked = |w: &World| {
        let at = w.map.first(gate).unwrap();
        let (x, y) = tile_of(at);
        assert_eq!(w.map.tile(x, y), Tile::Veil(Outskirts));
        assert!(w.map.veiled(at) && w.map.solid_at(at));
    };
    locked(&w);
    assert!(use_marker(&mut w, gate).contains(&Event::PortalSealed(Outskirts)));
    cross(&mut w, Heart);
    locked(&w);
    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(80., 0.));
    w.enemies.last_mut().unwrap().hp = 0.;
    w.step(&NONE);
    locked(&w);
    assert!(defeat(&mut w).contains(&Event::WayOpened(Outskirts)));
    assert!(w.flags.midway && w.flags.beaten(EnemyKind::Stag));
    assert!(!w.map.veiled(w.map.first(gate).unwrap()));
    assert_eq!(w.den(0), Den::Open);
    w.player.pos = w.map.first(gate).unwrap();
    assert!(w.step(&NONE).contains(&Event::Entered(Outskirts)));
    assert_eq!(w.last_campfire, 2);
    let back = w.map.first(Marker::Exit(Heart)).unwrap();
    assert!(!w.map.solid_at(back));
    w.player.pos = back;
    assert!(w.step(&NONE).contains(&Event::Entered(Heart)));
    assert_eq!(w.den(0), Den::Open);
    use_marker(&mut w, Marker::Campfire(19));
    let mut w = reopen(&w);
    assert_eq!(w.place, Heart);
    assert_eq!(w.den(0), Den::Open);
    assert!(w.enemies.iter().all(|e| e.den.is_none()));
    assert!(use_marker(&mut w, Marker::Den(0)).contains(&Event::DenLooted));
    assert!(w.drops.iter().any(|d| matches!(&d.prize, Prize::Gear(g) if g.level == 5)));
    cross(&mut w, Village);
    assert!(w.map.portal_open(Outskirts));
    w.player.pos = w.map.first(gate).unwrap();
    assert!(w.step(&NONE).contains(&Event::Entered(Outskirts)));
}

#[test]
fn an_opened_lair_stays_looted_and_its_gear_waits_by_the_new_fire() {
    for place in [Edge, Howling, Heart, Graveyard, Foundry] {
        let mut w = inside(place, ClassId::Ronin, 8);
        defeat(&mut w);
        use_marker(&mut w, Marker::Den(0));
        assert_eq!(w.flags.embers[0], place.world() == Edge);
        let gear = |w: &World| w.drops.iter().filter_map(|d| match &d.prize {
            Prize::Gear(g) if d.kept => Some(g.clone()),
            _ => None,
        }).collect::<Vec<_>>();
        let left = gear(&w);
        assert_eq!(left.len(), 3);
        let entry = Marker::Campfire(place.fires().unwrap()[0]);
        use_marker(&mut w, entry);
        assert_eq!(w.den(0), Den::Looted);
        cross(&mut w, Village);
        use_marker(&mut w, Marker::Campfire(0));
        let mut back = reopen(&reopen(&w));
        for w in [&mut w, &mut back] {
            cross(w, place);
            assert_eq!(w.den(0), Den::Looted);
            assert!(!w.enemies.iter().any(|e| e.den.is_some()));
            assert_eq!(gear(w), left);
            let at = w.map.first(entry).unwrap();
            for d in &w.drops {
                assert!(!w.map.solid_at(d.pos) && w.map.reachable(w.player.pos, d.pos));
                assert!((d.pos - at).length() <= 3. * TILE);
            }
        }
    }
}

#[test]
fn conquered_trials_shrines_and_duelist_survive_the_new_map() {
    let mut w = game(ClassId::Ronin, 8);
    w.player.gain_xp(2000);
    for (place, marker) in [(Thicket, Marker::Chest(0)), (Howling, Marker::Chest(1)),
        (Grove, Marker::Shrine(0)), (Outskirts, Marker::Shrine(1)), (Outskirts, Marker::Stone)] {
        cross(&mut w, place);
        use_marker(&mut w, marker);
        beat_trial(&mut w);
    }
    cross(&mut w, Graveyard);
    let duel = |e: &laminas_core::enemy::Enemy| e.kind == EnemyKind::Duelist && e.den.is_none();
    w.enemies.iter_mut().find(|e| duel(e)).unwrap().hp = 0.;
    w.step(&NONE);
    let mut w = reopen(&w);
    assert!(!w.enemies.iter().any(duel));
    assert!(w.flags.duelist && w.flags.stone && w.flags.chests == [true; 2]);
    assert_eq!(w.player.gear_of(SwordId::LuaPartida).unwrap().level, 7);
    for prize in [Marker::Chest(0), Marker::Chest(1), Marker::Stone] {
        use_marker(&mut w, prize);
        assert!(w.trial.is_none());
    }
    for n in [0, 1] {
        assert!(use_marker(&mut w, Marker::Shrine(n)).contains(&Event::Prayed(false)));
    }
}

#[test]
fn each_area_sets_the_numbers_of_every_rank_and_the_experience_earned() {
    use EnemyKind::*;
    let kinds = [Slime, Wolf, Wolf, Slime, Skeleton, Skeleton, Skeleton, Guard, Guard];
    for (place, kind) in Place::AREAS.into_iter().zip(kinds) {
        let level = place.area_level().unwrap();
        let mut rows = vec![".".repeat(36); 32];
        rows[1].replace_range(1..2, "@");
        rows[16].replace_range(18..19, "á");
        let map = Map::parse(&rows.join("\n")).unwrap();
        let maps = Place::ALL.map(|p| if p == place { map.clone() } else { Map::room(10, 10) });
        let mut w = World::new_game(data(), maps, ClassId::Ronin, 7);
        w.travel(place, &mut vec![]);
        w.call_horde(0, Some(true));
        w.spawn_champion(kind, w.player.pos, 0);
        w.spawn(kind, w.player.pos);
        assert!(w.enemies.iter().any(|e| e.small()) && w.enemies.iter().any(|e| e.leads()));
        w.player.level = 17;
        for enemy in &w.enemies {
            let def = w.data.foe(enemy);
            let base = if enemy.small() { w.data.small(enemy.kind) }
                else if enemy.leads() { w.data.leader(enemy.kind) }
                else if enemy.den.is_some() { w.data.champion(enemy.kind) }
                else { w.data.enemy(enemy.kind) };
            assert_eq!((def.level, enemy.hp, enemy.posture), (level, def.hp, def.posture));
            let cmp = level.cmp(&base.level);
            assert_eq!(def.hp.total_cmp(&base.hp), cmp);
            assert_eq!(def.damage.total_cmp(&base.damage), cmp);
            assert_eq!(def.xp.cmp(&base.xp), cmp);
        }
        let foe = w.enemies.last_mut().unwrap();
        let xp = lesson(w.data.foe(foe).xp, level, w.player.level);
        foe.hp = 0.;
        w.step(&NONE);
        assert_eq!(w.player.xp, xp);
    }
    for place in [Forge, Crimson, Swamp, Palace, Nest] {
        let w = inside(place, ClassId::Knight, 6);
        for enemy in &w.enemies {
            let def = w.data.foe(enemy);
            let base = if enemy.small() { w.data.small(enemy.kind) }
                else if enemy.leads() { w.data.leader(enemy.kind) }
                else if enemy.den.is_some() { w.data.champion(enemy.kind) }
                else { w.data.enemy(enemy.kind) };
            assert_eq!((def.hp, def.damage, def.xp, def.level), (base.hp, base.damage, base.xp, base.level));
        }
    }
}

#[test]
fn bands_only_bring_local_foes() {
    use EnemyKind::*;
    let kinds: [&[_]; 9] = [&[Slime], &[Slime, Wolf, Boar], &[Wolf], &[Wolf, Slime, Boar],
        &[Wolf, Skeleton, Boar],
        &[Skeleton], &[Skeleton], &[Guard, Skeleton], &[Guard]];
    for (place, kinds) in Place::AREAS.into_iter().zip(kinds) {
        for n in bands(place) {
            let group = band(place, n);
            assert!(!group.is_empty());
            assert!(group.iter().all(|(kind, count)| kinds.contains(kind) && *count > 0));
        }
        assert!(band(place, bands(place).end).is_empty());
    }
}

#[test]
fn only_the_entry_fires_receive_travelers() {
    assert_eq!(FIRES, 26);
    let mut w = game(ClassId::Ronin, 5);
    for area in Place::AREAS {
        cross(&mut w, area);
        let [entry, middle] = area.fires().unwrap();
        assert!(w.visited(area) && w.fire_lit(entry));
        assert_eq!(w.fire_world(middle), Some(area.world()));
        use_marker(&mut w, Marker::Campfire(middle));
        let mut back = reopen(&w);
        assert_eq!((back.place, back.last_campfire), (area, middle));
        let fire = back.map.first(Marker::Campfire(middle)).unwrap();
        assert_eq!(back.player.pos, fire + vec2(0., TILE));
        assert_ne!(back.map.seed(), w.map.seed());
        assert!(back.fire_trips().contains(&entry));
        assert!(back.fire_trips().iter().all(|&n| n == 0 || back.fire_world(n) == Some(area.world())));
        assert_eq!(back.ride(entry), [Event::Rode(entry)]);
        assert!(!back.fire_trips().contains(&middle));
    }
    assert_eq!(w.dark_fires(), 1, "só falta a Fortaleza");
    assert_eq!(w.ride(0), [Event::Rode(0)]);
    assert_eq!(w.fire_trips(), Place::AREAS.map(|p| p.fires().unwrap()[0]));
}

// A partida inventada do teste de itens. A versão 9 acrescentou o nível das peças.
fn old(version: u32, fire: u8) -> String {
    let mut text = include_str!("data/save-v8.ron")
        .replace("last_campfire: 0", &format!("last_campfire: {fire}"))
        .replace("fires: Some([\n        0,", &format!("fires: Some([\n        0, {fire},"));
    if version == 9 {
        text = text.replace("version: 8", "version: 9").replace("item: ", "level: 4, item: ");
    }
    text
}

#[test]
fn old_fires_keep_their_number_and_old_gear_moves_to_the_entry() {
    assert_eq!(SAVE_VERSION, 10);
    for version in [8, 9] {
        for (fire, place, gate) in [(1, Edge, false), (4, Howling, false), (2, Outskirts, true),
            (10, Road, true), (8, Forge, true)] {
            let name = if gate { "Ruins" } else { "Forest" };
            let mut text = old(version, fire).replace("place: Village", &format!("place: {name}"));
            if gate {
                text = text.replace("pos: (536.0, 632.0)", "pos: (536.0, 1256.0)");
            }
            let w = from_text(&text, data(), all_lands()).unwrap();
            assert_eq!((w.place, w.last_campfire, w.flags.midway), (place, fire, gate));
            let mut w = reopen(&w);
            let area = if gate { Outskirts } else { Edge };
            cross(&mut w, area);
            let gear = &w.drops[0];
            assert!(gear.kept && !w.map.solid_at(gear.pos));
            let entry = w.map.first(Marker::Campfire(area.fires().unwrap()[0])).unwrap();
            assert!((gear.pos - entry).length() <= TILE * 3.);
            assert!(matches!(&gear.prize, Prize::Gear(g) if g.id == 13 && g.level == if version == 8 { 1 } else { 4 }));
        }
    }
}

#[test]
fn old_progress_opens_the_gate_even_without_the_ruins_fire() {
    for version in [8, 9] {
        let text = old(version, 0);
        let load = |s: &str| from_text(s, data(), all_lands()).unwrap();
        assert!(!load(&text).flags.midway);
        for flag in ["stone", "duelist", "bragar", "akane", "murasaki"] {
            let changed = text.replace(&format!("{flag}: false"), &format!("{flag}: true"));
            assert!(load(&changed).flags.midway, "{flag}");
        }
        for changed in [
            text.replace("vassals: (false, false", "vassals: (true, false"),
            text.replace("vassals: (false, false", "vassals: (false, true"),
            text.replace("shrines: (false, false", "shrines: (false, true").replace("points: 0", "points: 1"),
            text.replace("(Ruins, [", "(Ruins, [\"1\","),
            text.replace("fires: Some([", "fires: Some([10,"),
        ] {
            let w = load(&changed);
            assert!(w.flags.midway && w.map.portal_open(Outskirts));
        }
        assert!(from_text(&old(version, 25), data(), all_lands()).is_err());
    }
}

#[test]
fn drawing_uses_one_separate_roll_per_new_area() {
    let mut a = game(ClassId::Knight, 15);
    let mut b = a.clone();
    a.travel(Edge, &mut vec![]);
    a.travel(Thicket, &mut vec![]);
    a.travel(Edge, &mut vec![]);
    a.travel(Thicket, &mut vec![]);
    b.travel(Thicket, &mut vec![]);
    b.travel(Edge, &mut vec![]);
    for _ in 0..10 {
        b.roll_gear(laminas_core::workshop::Item::Weapon(SwordId::VentoRaso), laminas_core::loot::Rarity::Rare);
    }
    a.travel(Grove, &mut vec![]);
    b.travel(Grove, &mut vec![]);
    assert_eq!(a.map.seed(), b.map.seed());
}

#[test]
fn the_gardener_and_the_stone_sword_take_the_level_of_the_outskirts() {
    let mut w = inside(Outskirts, ClassId::Knight, 21);
    w.player.gain_xp(2000);
    use_marker(&mut w, Marker::Stone);
    w.trial.as_mut().unwrap().wave = 2;
    w.enemies.clear();
    run(&mut w, NONE, 90);
    let gardener = w.enemies.iter().find(|e| e.kind == EnemyKind::Gardener).unwrap();
    let def = w.data.foe(gardener);
    assert_eq!((def.level, gardener.hp, gardener.posture), (6, def.hp, def.posture));
    assert!(def.hp < w.data.enemy(EnemyKind::Gardener).hp);
    beat_trial(&mut w);
    assert_eq!(w.player.gear_of(SwordId::EspinhoDaRainha).unwrap().level, 6);
}
