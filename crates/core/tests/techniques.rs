//! O que cada técnica deixa no mundo.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::field::WaveKind;
use laminas_core::input::Input;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::skill::SkillId;
use laminas_core::world::{Echo, Event, World};

fn charged(sword: SwordId) -> World {
    let mut w = arena(sword);
    equip_sword_skill(&mut w);
    w.player.charges = 1;
    w
}

/// Aperta a técnica a cada quatro passos.
fn mash(w: &mut World, steps: u32) -> Vec<Event> {
    (0..steps)
        .flat_map(|n| w.step(if n % 4 == 0 { &SKILL } else { &NONE }))
        .collect()
}

fn echoes(events: &[Event], kind: Echo) -> usize {
    let of = |e: &&Event| matches!(e, Event::Echo { echo, .. } if *echo == kind);
    events.iter().filter(of).count()
}

#[test]
fn passo_cortante_links_three_times_for_one_charge() {
    let mut w = charged(SwordId::VentoRaso);
    dummy(&mut w, vec2(34.0, 0.0));
    let events = mash(&mut w, 90);
    let cuts = hits(&events);
    assert_eq!(cuts.len(), 3, "{cuts:?}");
    assert!(cuts[2] > cuts[1], "o último é o mais forte");
    assert_eq!(w.player.charges, 0);
}

#[test]
fn passo_cortante_only_links_after_a_hit() {
    let mut w = charged(SwordId::VentoRaso);
    w.player.charges = 1;
    let start = w.player.pos.x;
    mash(&mut w, 90);
    assert!(w.player.pos.x - start < 80.0);

    // Com outra carga, errar deixa tentar de novo, pagando.
    let mut w = charged(SwordId::VentoRaso);
    w.player.charges = 2;
    mash(&mut w, 60);
    assert_eq!(w.player.charges, 0);
}

#[test]
fn a_link_goes_where_the_player_points() {
    let mut w = charged(SwordId::VentoRaso);
    dummy(&mut w, vec2(34.0, 0.0));
    w.step(&SKILL);
    run(&mut w, NONE, 8);
    let y = w.player.pos.y;
    let down = Input {
        mv: vec2(0.0, 1.0),
        skills: [true, false, false],
        ..NONE
    };
    w.step(&down);
    for _ in 0..16 {
        w.step(&Input {
            skills: [false; 3],
            ..down
        });
    }
    assert!(w.player.pos.y - y > 20.0);
}

#[test]
fn the_wall_holds_enemies_and_walkers() {
    let mut w = charged(SwordId::QuebraMuro);
    tap(&mut w, SKILL, 40);
    let wall = w.rampart.clone().expect("um muro").blocks;
    assert_eq!(wall.len(), 3);
    assert!(wall[1].x > w.player.pos.x + 25.0);

    w.spawn(EnemyKind::Skeleton, w.player.pos + vec2(70.0, 0.0));
    let mut events = Vec::new();
    for _ in 0..150 {
        events.extend(w.step(&NONE));
        assert!(w.enemies[0].pos.x > w.player.pos.x + 30.0, "passou");
    }
    assert_eq!(hurts(&events), 0);

    let walk = Input {
        mv: vec2(1.0, 0.0),
        ..NONE
    };
    w.enemies.clear();
    let x = wall[1].x;
    run(&mut w, walk, 60);
    assert!(w.player.pos.x < x, "quem anda também para nele");
    run(&mut w, NONE, 360);
    assert!(w.rampart.is_none(), "some depois de 6 segundos");
}

#[test]
fn a_heavy_shatters_the_wall_and_a_light_does_not() {
    let mut w = charged(SwordId::QuebraMuro);
    tap(&mut w, SKILL, 40);
    tap(&mut w, LIGHT, 60);
    assert!(w.rampart.is_some());
    dummy(&mut w, vec2(80.0, 0.0));
    let events = tap(&mut w, HEAVY, 80);
    assert!(w.rampart.is_none());
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::RampartBroken { .. }))
    );
    assert!(!hits(&events).is_empty(), "os estilhaços chegam longe");
    assert!(w.waves.is_empty());
}

#[test]
fn a_second_tremor_throws_the_first_wall() {
    let mut w = charged(SwordId::QuebraMuro);
    w.player.charges = 2;
    tap(&mut w, SKILL, 40);
    let events = tap(&mut w, SKILL, 13);
    assert!(w.rampart.is_some(), "o novo fica de pé");
    let broken = |e: &&Event| matches!(e, Event::RampartBroken { .. });
    assert_eq!(events.iter().filter(broken).count(), 1);
    assert!(w.waves.iter().any(|w| w.kind == WaveKind::Shard));
}

#[test]
fn a_wall_never_grows_inside_a_wall() {
    let mut w = charged(SwordId::QuebraMuro);
    w.player.pos = vec2(295.0, 88.0);
    tap(&mut w, SKILL, 40);
    let blocks = w.rampart.map_or(Vec::new(), |r| r.blocks);
    assert!(blocks.iter().all(|at| !w.map.solid_at(*at)));
}

#[test]
fn an_enemy_under_the_wall_is_pushed_out() {
    let mut w = charged(SwordId::QuebraMuro);
    dummy(&mut w, vec2(30.0, 0.0));
    tap(&mut w, SKILL, 40);
    let wall = w.rampart.unwrap().blocks;
    let at = w.enemies[0].pos;
    assert!(
        wall.iter().all(|b| (*b - at).length() > 12.0),
        "{at:?} {wall:?}"
    );
}

#[test]
fn bragar_breaks_the_wall_and_is_left_open() {
    let mut w = charged(SwordId::QuebraMuro);
    tap(&mut w, SKILL, 40);
    w.spawn(EnemyKind::Bragar, w.player.pos + vec2(52.0, 0.0));
    w.enemies[0].dir = vec2(-1.0, 0.0);
    w.enemies[0].state = EnemyState::Strike { left: 15 };
    run(&mut w, NONE, 6);
    assert!(w.rampart.is_none());
    assert!(matches!(w.enemies[0].state, EnemyState::Recover { .. }));
}

#[test]
fn mil_pontos_sews_the_target_to_who_is_near() {
    let mut w = charged(SwordId::Agulha);
    dummy(&mut w, vec2(16.0, 0.0));
    dummy(&mut w, vec2(30.0, 40.0));
    dummy(&mut w, vec2(150.0, 0.0));
    let events = tap(&mut w, SKILL, 50);
    assert_eq!(
        w.thread.as_ref().unwrap().ids.len(),
        2,
        "só quem está perto"
    );
    assert_eq!(echoes(&events, Echo::Thread), 8);
    assert_eq!(w.enemies[0].stitches, 6);
    let before = w.enemies[1].hp;
    let cut = hits(&tap(&mut w, LIGHT, 20))[0];
    assert_eq!(before - w.enemies[1].hp, (cut as f32 / 2.0).round());
    run(&mut w, NONE, 300);
    assert!(w.thread.is_none());
}

#[test]
fn mil_pontos_alone_sews_nothing() {
    let mut w = charged(SwordId::Agulha);
    dummy(&mut w, vec2(16.0, 0.0));
    tap(&mut w, SKILL, 50);
    assert!(w.thread.is_none());
}

#[test]
fn dying_on_the_thread_teaches_the_sword_and_unties_it() {
    let mut w = charged(SwordId::Agulha);
    dummy(&mut w, vec2(16.0, 0.0));
    dummy_of(&mut w, EnemyKind::Wolf, vec2(30.0, 40.0));
    w.enemies[1].hp = 5.0;
    let events = tap(&mut w, SKILL, 50);
    assert_eq!(w.enemies.len(), 1);
    assert!(w.thread.is_none());
    assert_eq!(w.player.memory(SwordId::Agulha).xp, 22);
    let fell = |e: &&Event| matches!(e, Event::EnemyDefeated { .. });
    assert_eq!(events.iter().filter(fell).count(), 1);
}

#[test]
fn crescente_follows_the_hand_that_threw_it() {
    let mut w = charged(SwordId::LuaPartida);
    w.player.pos = vec2(40.0, 60.0);
    tap(&mut w, SKILL, 45);
    let down = Input {
        mv: vec2(0.0, 1.0),
        ..NONE
    };
    dummy(&mut w, vec2(0.0, 40.0));
    run(&mut w, down, 60);
    assert!(w.waves.is_empty(), "voltou para a mão");
}

#[test]
fn roseira_roots_whoever_attacked() {
    let mut w = charged(SwordId::EspinhoDaRainha);
    w.step(&SKILL);
    striking_skeleton(&mut w, 1.0, 1);
    let events = run(&mut w, NONE, 10);
    assert!(events.iter().any(|e| matches!(e, Event::Rooted { .. })));
    let at = w.enemies[0].pos;
    let events = run(&mut w, NONE, 100);
    assert_eq!(w.enemies[0].pos, at);
    assert_eq!(hurts(&events), 0);
    assert_eq!(w.player.soul.roses, 1);
}

#[test]
fn investida_smashes_against_the_wall_once() {
    let mut w = charged(SwordId::Juramento);
    w.player.pos = vec2(240.0, 88.0);
    dummy(&mut w, vec2(30.0, 0.0));
    dummy(&mut w, vec2(30.0, 6.0));
    let events = tap(&mut w, SKILL, 40);
    let smashed = |e: &&Event| matches!(e, Event::Smashed { .. });
    assert_eq!(events.iter().filter(smashed).count(), 2);
    assert_eq!(hits(&events).len(), 4);
    for e in &w.enemies {
        assert!(!w.map.solid_at(e.pos), "dentro da parede: {:?}", e.pos);
    }
}

#[test]
fn bragar_is_too_heavy_to_be_carried() {
    let mut w = charged(SwordId::Juramento);
    dummy_of(&mut w, EnemyKind::Bragar, vec2(30.0, 0.0));
    let at = w.enemies[0].pos;
    tap(&mut w, SKILL, 40);
    assert!((w.enemies[0].pos - at).length() < 12.0);
}

#[test]
fn any_mastered_skill_works_in_any_hand() {
    for skill in SkillId::ALL {
        let Some(source) = skill.sword() else {
            continue;
        };
        for sword in SwordId::ALL {
            let mut w = arena(sword);
            w.player.charges = 1;
            w.player.gain_sword_xp(source, 680);
            assert!(w.player.put_skill(0, Some(skill)));
            dummy(&mut w, vec2(20.0, 0.0));
            striking_skeleton(&mut w, 1.0, 20);
            let events = mash(&mut w, 200);
            assert!(!hits(&events).is_empty(), "{skill:?} com {sword:?}");
        }
    }
}

#[test]
fn resting_clears_the_wall_the_thread_and_the_air() {
    let mut w = game(ClassId::Knight, 1);
    w.player.equipped[0] = Some(SwordId::QuebraMuro);
    equip_sword_skill(&mut w);
    w.player.charges = 1;
    use_marker(&mut w, Marker::Campfire(0));
    tap(&mut w, SKILL, 40);
    assert!(w.rampart.is_some());
    use_marker(&mut w, Marker::Campfire(0));
    assert!(w.rampart.is_none() && w.thread.is_none() && w.waves.is_empty());
}
