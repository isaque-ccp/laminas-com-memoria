mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::lands::Place;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::{Event, World};

fn common_enemies(w: &World) -> usize {
    use EnemyKind::*;
    w.enemies
        .iter()
        .filter(|e| e.horde.is_none() && matches!(e.kind, Slime | Wolf | Skeleton))
        .count()
}

fn defeat(w: &mut World, kind: EnemyKind) -> Vec<Event> {
    if w.enemies.iter().all(|e| e.kind != kind) {
        go_to(w, Marker::Spawn(kind));
    }
    let foe = |e: &&mut Enemy| e.kind == kind && e.den.is_none();
    let e = w.enemies.iter_mut().find(foe).unwrap();
    e.hp = 0.5;
    e.state = EnemyState::Recover { left: 1000 };
    w.player.pos = e.pos - vec2(14.0, 0.0);
    w.player.facing = laminas_core::math::Dir8::Right;
    tap(w, LIGHT, 20)
}

#[test]
fn the_starter_choice_happens_once_and_fills_the_chests() {
    let mut w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    assert_eq!(w.player.sword(), None);
    assert!(use_marker(&mut w, Marker::Chest(0)).contains(&Event::ChestClosed));
    assert!(
        !w.choose_starter(SwordId::Juramento),
        "não é uma das iniciais"
    );
    assert!(w.choose_starter(SwordId::QuebraMuro));
    assert!(!w.choose_starter(SwordId::Agulha));
    assert_eq!(w.player.owned, [SwordId::QuebraMuro]);

    for (chest, sword) in [(0, SwordId::VentoRaso), (1, SwordId::Agulha)] {
        let events = use_marker(&mut w, Marker::Chest(chest));
        assert!(events.contains(&Event::TrialWave(0)));
        assert!(beat_trial(&mut w).contains(&Event::SwordFound(sword)));
    }
    assert_eq!(
        w.player.equipped,
        [Some(SwordId::QuebraMuro), Some(SwordId::VentoRaso)]
    );
    let again = use_marker(&mut w, Marker::Chest(0));
    assert!(!again.iter().any(|e| matches!(e, Event::SwordFound(_))));
}

#[test]
fn the_stone_only_gives_the_sword_at_level_five() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.level = 4;
    assert!(use_marker(&mut w, Marker::Stone).contains(&Event::StoneRefused));
    assert!(!w.flags.stone);
    w.player.level = 5;
    assert!(use_marker(&mut w, Marker::Stone).contains(&Event::TrialWave(0)));
    assert!(!w.flags.stone, "primeiro a provação");
    let events = beat_trial(&mut w);
    assert!(events.contains(&Event::SwordFound(SwordId::EspinhoDaRainha)));
    assert!(w.flags.stone);
}

#[test]
fn the_duelist_gives_a_sword_and_never_returns() {
    let mut w = game(ClassId::Ronin, 1);
    let events = defeat(&mut w, EnemyKind::Duelist);
    assert!(events.contains(&Event::SwordFound(SwordId::LuaPartida)));
    use_marker(&mut w, Marker::Campfire(21));
    assert!(
        !w.enemies
            .iter()
            .any(|e| e.kind == EnemyKind::Duelist && e.den.is_none())
    );
}

#[test]
fn quests_and_all_three_boss_prizes_fit_in_one_game() {
    let mut w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    w.choose_starter(SwordId::VentoRaso);
    for n in 0..2 {
        use_marker(&mut w, Marker::Chest(n));
        beat_trial(&mut w);
    }
    defeat(&mut w, EnemyKind::Duelist);
    w.player.level = 5;
    use_marker(&mut w, Marker::Stone);
    beat_trial(&mut w);
    w.player.hp = 1000.0;
    cross(&mut w, Place::Forge);
    defeat(&mut w, EnemyKind::Bragar);
    cross(&mut w, Place::Palace);
    defeat(&mut w, EnemyKind::Akane);
    cross(&mut w, Place::Nest);
    defeat(&mut w, EnemyKind::Murasaki);
    for (id, level) in [
        (SwordId::VentoRaso, 1), (SwordId::QuebraMuro, 2), (SwordId::Agulha, 3),
        (SwordId::LuaPartida, 7), (SwordId::EspinhoDaRainha, 6),
    ] {
        assert_eq!(w.player.gear_of(id).unwrap().level, level);
    }
    for level in [10, 20, 30] {
        assert!(w.player.gear().iter().any(|g| g.level == level && g.sword().is_some()));
    }
}

#[test]
fn resting_heals_resets_ronin_and_brings_common_enemies_back() {
    let mut w = game(ClassId::Ronin, 1);
    cross(&mut w, Place::Edge);
    let all = common_enemies(&w);
    defeat(&mut w, EnemyKind::Slime);
    assert_eq!(common_enemies(&w), all - 1);
    w.player.hp = 5.0;
    w.player.stamina = 5.0;
    w.player.streak = 7;
    assert!(use_marker(&mut w, Marker::Campfire(1)).contains(&Event::Rested));
    assert_eq!(
        (w.player.hp, w.player.streak, w.last_campfire),
        (w.player.max_hp, 0, 1)
    );
    assert_eq!(w.player.stamina, w.player.max_stamina);
    assert_eq!(common_enemies(&w), all);
}

#[test]
fn death_returns_to_the_last_campfire_and_keeps_the_progress() {
    let mut w = game(ClassId::Ronin, 1);
    use_marker(&mut w, Marker::Campfire(1));
    w.player.gain_xp(70);
    w.player.pos = w.map.find(Marker::Spawn(EnemyKind::Slime))[0];
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    let events = run(&mut w, NONE, 200);
    assert!(events.contains(&Event::Died) && events.contains(&Event::Respawned));
    let fire = w.map.find(Marker::Campfire(1))[0];
    assert_eq!(w.player.pos, fire + vec2(0.0, 16.0));
    assert_eq!((w.player.level, w.player.xp, w.deaths), (2, 20, 1));
    assert_eq!(w.player.hp, w.player.max_hp);
    assert_eq!(w.player.owned, [SwordId::VentoRaso]);
}

fn attacking(w: &World, kind: EnemyKind) -> usize {
    use EnemyState::*;
    w.enemies
        .iter()
        .filter(|e| e.kind == kind && matches!(e.state, Windup { .. } | Strike { .. }))
        .count()
}

#[test]
fn at_most_two_enemies_attack_at_once_and_only_one_wolf() {
    for (kind, limit) in [(EnemyKind::Slime, 2), (EnemyKind::Wolf, 1)] {
        let mut w = arena(SwordId::VentoRaso);
        for i in 0..5 {
            let angle = i as f32 * 1.25;
            w.spawn(kind, w.player.pos + vec2(angle.cos(), angle.sin()) * 45.0);
        }
        let mut most = 0;
        for _ in 0..900 {
            w.player.hp = 100.0;
            w.step(&NONE);
            most = most.max(attacking(&w, kind));
        }
        assert_eq!(most, limit, "{kind:?}");
    }
}

#[test]
fn a_skeleton_blocks_light_hits_but_not_heavy_ones() {
    let approaching = || {
        let mut w = arena(SwordId::VentoRaso);
        w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(30.0, 0.0));
        w.enemies[0].state = EnemyState::Chase;
        w.enemies[0].dir = vec2(-1.0, 0.0);
        w
    };
    let mut w = approaching();
    let mut events = Vec::new();
    for _ in 0..10 {
        events.extend(w.step(&LIGHT));
        // Fica sempre se aproximando, sem chegar a atacar.
        w.enemies[0].pos = w.player.pos + vec2(27.0, 0.0);
        w.enemies[0].state = EnemyState::Chase;
    }
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::EnemyBlocked { .. })),
        "{events:?}"
    );
    assert_eq!(w.enemies[0].hp, 125.0);

    let mut w = approaching();
    let mut events = w.step(&HEAVY);
    for _ in 0..20 {
        events.extend(w.step(&NONE));
        w.enemies[0].pos = w.player.pos + vec2(27.0, 0.0);
        w.enemies[0].state = EnemyState::Chase;
    }
    assert_eq!(hits(&events), [18]);
}

#[test]
fn whoever_loses_the_player_goes_home_and_heals() {
    let mut w = game(ClassId::Ronin, 1);
    cross(&mut w, Place::Edge);
    let i = w
        .enemies
        .iter()
        .position(|e| e.kind == EnemyKind::Slime && e.den.is_none())
        .unwrap();
    let home = w.enemies[i].pos;
    w.player.pos = home + vec2(30.0, 0.0);
    w.step(&NONE);
    assert_ne!(w.enemies[i].state, EnemyState::Idle);
    w.enemies[i].hp = 5.0;
    w.enemies[i].pos += vec2(20.0, 0.0);
    w.player.pos = home + vec2(2000.0, 0.0);
    run(&mut w, NONE, 400);
    assert_eq!(
        (w.enemies[i].hp, w.enemies[i].state),
        (30.0, EnemyState::Idle)
    );
    assert!((w.enemies[i].pos - home).length() < 3.0);
}

#[test]
fn enemies_do_not_pile_up() {
    let mut w = arena(SwordId::VentoRaso);
    for _ in 0..3 {
        w.spawn(EnemyKind::Slime, w.player.pos + vec2(80.0, 0.0));
    }
    run(&mut w, NONE, 60);
    for a in 0..3 {
        for b in 0..a {
            let gap = (w.enemies[a].pos - w.enemies[b].pos).length();
            assert!(gap > 8.0, "{gap}");
        }
    }
}

#[test]
fn villagers_and_the_smith_talk() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(use_marker(&mut w, Marker::Smith).contains(&Event::Talk(0)));
    assert!(use_marker(&mut w, Marker::Villager(0)).contains(&Event::Talk(1)));
    assert!(use_marker(&mut w, Marker::Villager(1)).contains(&Event::Talk(2)));
}

#[test]
fn a_sign_can_be_read_again_and_again() {
    let mut w = game(ClassId::Ronin, 1);
    for n in 0..Marker::SIGNS as u8 {
        for _ in 0..2 {
            assert!(use_marker(&mut w, Marker::Sign(n)).contains(&Event::Read(n)));
        }
    }
}

#[test]
fn a_shrine_gives_one_point_and_only_once() {
    let mut w = game(ClassId::Ronin, 1);
    let before = w.player.points;
    assert!(use_marker(&mut w, Marker::Shrine(1)).contains(&Event::Prayed(true)));
    assert!(use_marker(&mut w, Marker::Shrine(1)).contains(&Event::Prayed(false)));
    assert_eq!(w.player.points, before + 1);

    // O ponto e a prece sobrevivem ao jogo salvo, gastos ou não.
    let mut back = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(back.player.points, before + 1);
    assert!(use_marker(&mut back, Marker::Shrine(1)).contains(&Event::Prayed(false)));
    assert!(back.grow_towards(&[laminas_core::gear::AffixKind::Life]));
    assert!(from_text(&to_text(&back), data(), all_lands()).is_ok());
}

#[test]
fn a_trial_cannot_spawn_a_skeleton_inside_a_tree_between_its_corners() {
    // O trecho da antiga Floresta onde os cantos do corpo não viam a árvore do meio.
    let map = laminas_core::map::Map::parse(&[
        ".TTTTTTTTTTTTT..T",
        "...TTTTTTTTTTT...",
        "TT.TTTTTTTTTT.T..",
        "TT..TTTTTTTTT....",
        "TT...TTT.TTTTT...",
        "TTT.........TTT..",
        "TTTT.......T.TT..",
        "TTTT.........TT.T",
        "TTTT....a....TT..",
        "TTT...T..........",
        "T........::....::",
        "..........:::.:::",
        ".................",
        ".................",
        "..T......TTTTTTTT",
        "............TTTTT",
        "...............TT",
    ].join("\n")).unwrap();
    let mut w = World::new_game(data(), map, ClassId::Ronin, 3);
    w.choose_starter(SwordId::VentoRaso);
    use_marker(&mut w, Marker::Chest(0));
    w.trial.as_mut().unwrap().wave = 2;
    w.enemies.clear();
    w.player.pos = vec2(279., 632.) - vec2(12., 28.) * 16.;
    for _ in 0..90 {
        w.step(&NONE);
        if !w.enemies.is_empty() { break; }
    }
    assert_eq!(w.enemies.len(), 4);
    for e in &w.enemies {
        assert!(!w.map.solid_at(e.pos), "{:?} {:?}", e.kind, e.pos);
    }
}
