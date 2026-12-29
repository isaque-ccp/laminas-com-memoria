use laminas_core::data::{ClassId, GameData, SwordId};
use laminas_core::input::Input;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::player::Action;
use laminas_core::world::World;

fn arena() -> World {
    let data = GameData::parse(
        include_str!("../../../data/swords.ron"),
        include_str!("../../../data/classes.ron"),
        include_str!("../../../data/enemies.ron"),
        include_str!("../../../data/boss.ron"),
        include_str!("../../../data/akane.ron"),
        include_str!("../../../data/murasaki.ron"),
        include_str!("../../../data/loot.ron"),
        include_str!("../../../data/skills.ron"),
    )
    .unwrap();
    World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1)
}

fn walk(x: f32, y: f32) -> Input {
    Input {
        mv: vec2(x, y),
        ..Input::default()
    }
}

fn dodge(mv: Vec2) -> Input {
    Input {
        mv,
        dodge: true,
        ..Input::default()
    }
}

fn run(world: &mut World, input: Input, steps: u32) {
    for _ in 0..steps {
        world.step(&input);
    }
}

#[test]
fn walks_eighty_pixels_per_second_in_every_direction() {
    for dir in [
        vec2(1.0, 0.0),
        vec2(1.0, 1.0),
        vec2(-1.0, 1.0),
        vec2(0.0, -1.0),
    ] {
        let mut w = arena();
        let start = w.player.pos;
        run(&mut w, walk(dir.x, dir.y), 30);
        let walked = (w.player.pos - start).length();
        assert!((walked - 40.0).abs() < 0.1, "{dir:?} andou {walked}");
    }
}

#[test]
fn a_half_tilted_stick_walks_at_half_speed() {
    let mut w = arena();
    let start = w.player.pos;
    run(&mut w, walk(0.5, 0.0), 30);
    assert!(((w.player.pos - start).length() - 20.0).abs() < 0.1);
}

// A sala tem 20×11 blocos de 16 px com um bloco de parede em volta.
fn assert_inside(w: &World) {
    let p = w.player.pos;
    assert!(
        p.x > 16.0 && p.x < 304.0 && p.y > 16.0 && p.y < 160.0,
        "saiu da sala: {p:?}"
    );
}

#[test]
fn walls_stop_walking_and_dodging() {
    for dir in [
        vec2(-1.0, 0.0),
        vec2(1.0, 0.0),
        vec2(0.0, -1.0),
        vec2(0.0, 1.0),
        vec2(1.0, 1.0),
    ] {
        let mut w = arena();
        run(&mut w, walk(dir.x, dir.y), 400);
        assert_inside(&w);
        for _ in 0..4 {
            w.step(&dodge(dir));
            run(&mut w, walk(dir.x, dir.y), 60);
            assert_inside(&w);
        }
    }
}

#[test]
fn slides_along_a_wall_when_walking_diagonally() {
    let mut w = arena();
    run(&mut w, walk(-1.0, 0.0), 300);
    let before = w.player.pos;
    run(&mut w, walk(-1.0, -1.0), 15);
    assert_eq!(w.player.pos.x, before.x);
    assert!(before.y - w.player.pos.y > 10.0);
}

#[test]
fn dodge_lasts_21_steps_and_protects_only_the_first_12() {
    let mut w = arena();
    let mut protected = 0;
    let mut lasted = 0;
    w.step(&dodge(vec2(1.0, 0.0)));
    for step in 1..=30 {
        if w.player.invulnerable() {
            assert_eq!(
                protected,
                step - 1,
                "a proteção deve ser contínua e no começo"
            );
            protected += 1;
        }
        // O passo em que a esquiva termina ainda conta como parte dela.
        if matches!(w.player.action, Action::Dodge { .. }) {
            lasted = step + 1;
        }
        w.step(&Input::default());
    }
    assert_eq!((protected, lasted), (12, 21));
}

#[test]
fn dodge_covers_56_pixels_and_ignores_steering() {
    let mut w = arena();
    let start = w.player.pos;
    w.step(&dodge(vec2(1.0, 0.0)));
    run(&mut w, walk(0.0, 1.0), 20);
    let moved = w.player.pos - start;
    assert!(
        (moved.x - 56.0).abs() < 0.1 && moved.y.abs() < 0.1,
        "{moved:?}"
    );
}

#[test]
fn a_standing_dodge_goes_where_the_player_looks() {
    let mut w = arena();
    w.step(&walk(0.0, -1.0));
    assert_eq!(w.player.facing, Dir8::Up);
    let start = w.player.pos;
    w.step(&dodge(Vec2::ZERO));
    run(&mut w, Input::default(), 20);
    let moved = w.player.pos - start;
    assert!(
        (moved.y + 56.0).abs() < 0.1 && moved.x.abs() < 0.1,
        "{moved:?}"
    );
}

#[test]
fn dodge_costs_20_and_needs_all_of_it() {
    let mut w = arena();
    w.step(&dodge(vec2(1.0, 0.0)));
    assert_eq!(w.player.stamina, 80.0);

    let mut w = arena();
    w.player.stamina = 19.0;
    w.step(&dodge(vec2(1.0, 0.0)));
    assert!(matches!(w.player.action, Action::Free));
    assert!(
        w.player.stamina >= 19.0,
        "uma ação recusada não gasta fôlego"
    );
}

#[test]
fn stamina_waits_30_steps_then_returns_35_per_second_up_to_the_maximum() {
    let mut w = arena();
    w.step(&dodge(vec2(1.0, 0.0)));
    run(&mut w, Input::default(), 20);
    w.step(&dodge(vec2(-1.0, 0.0)));
    run(&mut w, Input::default(), 30);
    assert_eq!(w.player.stamina, 60.0);
    run(&mut w, Input::default(), 60);
    assert!(
        (w.player.stamina - 95.0).abs() < 0.01,
        "{}",
        w.player.stamina
    );
    run(&mut w, Input::default(), 120);
    assert_eq!(w.player.stamina, 100.0);
}
