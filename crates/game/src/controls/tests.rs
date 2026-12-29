use laminas_core::input::Input;
use laminas_core::math::vec2;

use super::*;

#[test]
fn a_long_frame_runs_five_steps_and_forgets_the_rest() {
    let mut time = 0.0;
    assert_eq!(steps_for(&mut time, 2.0), 5);
    assert_eq!(steps_for(&mut time, 0.0), 0);
}

#[test]
fn frames_of_any_length_add_up_to_sixty_steps_per_second() {
    for fps in [30, 60, 120, 144] {
        let mut time = 0.0;
        let steps: u32 = (0..fps * 10)
            .map(|_| steps_for(&mut time, 1.0 / fps as f32))
            .sum();
        assert!(
            (599..=601).contains(&steps),
            "{fps} quadros por segundo deram {steps}"
        );
    }
}

#[test]
fn a_tap_between_two_steps_is_kept_and_used_once() {
    let mut latch = Latch::default();
    latch.read(Input {
        light: true,
        heavy: true,
        ..Input::default()
    });
    latch.read(Input {
        mv: vec2(1.0, 0.0),
        ..Input::default()
    });
    let first = latch.take();
    assert!(first.light && first.heavy);
    assert_eq!(first.mv, vec2(1.0, 0.0));
    let second = latch.take();
    assert!(!second.light && !second.heavy);
    assert_eq!(second.mv, vec2(1.0, 0.0));
}

#[test]
fn interact_is_held_only_while_the_button_is_down() {
    let down = Input {
        interact: true,
        interact_held: true,
        ..Input::default()
    };
    // Um toque que começou e acabou entre dois passos chega sem estar segurado.
    let mut latch = Latch::default();
    latch.read(down);
    latch.read(Input::default());
    let tap = latch.take();
    assert!(tap.interact && !tap.interact_held);

    latch.read(down);
    let first = latch.take();
    assert!(first.interact && first.interact_held);
    let second = latch.take();
    assert!(!second.interact && second.interact_held);
    assert!(merge(Input::default(), down).interact_held);
}

#[test]
fn a_stick_near_the_center_does_not_move() {
    assert_eq!(dead_zone(vec2(0.13, 0.14)), Vec2::ZERO);
    assert_eq!(dead_zone(vec2(-0.19, 0.0)), Vec2::ZERO);
    assert!(dead_zone(vec2(0.25, 0.0)).x > 0.0);
    assert!((dead_zone(vec2(0.0, -1.0)).y + 1.0).abs() < 1e-5);
    assert!(dead_zone(vec2(1.0, 1.0)).length() <= 1.0001);
}

#[test]
fn keyboard_and_pad_work_together() {
    let keyboard = Input {
        mv: vec2(1.0, 0.0),
        light: true,
        ..Input::default()
    };
    let pad = Input {
        mv: vec2(0.0, 0.3),
        guard: true,
        ..Input::default()
    };
    let both = merge(keyboard, pad);
    assert!(both.light && both.guard);
    assert_eq!(both.mv, vec2(1.0, 0.0));
    assert_eq!(merge(Input::default(), pad).mv, vec2(0.0, 0.3));
}

#[test]
fn skill_taps_from_both_devices_survive_one_step() {
    let mut latch = Latch::default();
    let mut pad = Input::default();
    tap(&mut pad, Button::RightTrigger);
    let keyboard = Input {
        skills: [false, true, false],
        ..Input::default()
    };
    latch.read(merge(keyboard, pad));
    latch.read(Input {
        skills: [false, false, true],
        ..Input::default()
    });
    assert_eq!(latch.take().skills, [true; 3]);
    assert_eq!(latch.take().skills, [false; 3]);
}

#[test]
fn pad_buttons_follow_the_design() {
    let pressed = |button| {
        let mut input = Input::default();
        tap(&mut input, button);
        input
    };
    assert!(pressed(Button::West).light && pressed(Button::North).heavy);
    assert!(pressed(Button::RightTrigger).skills[0] && pressed(Button::South).dodge);
    assert!(pressed(Button::LeftTrigger).guard && pressed(Button::RightTrigger2).swap);
    assert!(pressed(Button::East).interact);
    assert_eq!(menu_button(Button::Start, true), Some(MenuAction::Pause));
    // Y compra e apaga nos menus, e no jogo é só o golpe.
    let north = |playing| menu_buttons(Button::North, playing).collect::<Vec<_>>();
    assert_eq!(north(false), [MenuAction::Buy, MenuAction::Erase]);
    assert!(north(true).is_empty());
    assert_eq!(keys_menu(false, |key| key == KeyCode::C), [MenuAction::Buy]);
    assert!(keys_menu(true, |key| key == KeyCode::C).is_empty());
    assert_eq!(
        menu_button(Button::Select, true),
        Some(MenuAction::Inventory)
    );
    assert_eq!(
        menu_button(Button::South, true),
        None,
        "no jogo, A é esquiva"
    );
    assert_eq!(menu_button(Button::South, false), Some(MenuAction::Confirm));
}

#[test]
fn a_held_button_stays_held() {
    let mut latch = Latch::default();
    latch.read(Input {
        heavy: true,
        guard: true,
        ..Input::default()
    });
    for _ in 0..3 {
        let input = latch.take();
        assert!(input.heavy && input.guard);
    }
}

#[test]
fn l_u_o_and_rb_lt_cast_the_three_skills() {
    let key = |target| keys_input(|_| false, |k| k == target);
    assert_eq!(key(KeyCode::L).skills, [true, false, false]);
    assert_eq!(key(KeyCode::U).skills, [false, true, false]);
    assert_eq!(key(KeyCode::O).skills, [false, false, true]);

    let mut chord = PadChord::default();
    let rb = chord.step(&[PadEvent::Pressed(Button::RightTrigger)], PadHeld::default());
    assert_eq!(rb.skills, [true, false, false]);

    let lt_only = chord.step(
        &[PadEvent::Pressed(Button::LeftTrigger2)],
        PadHeld {
            lt: true,
            ..PadHeld::default()
        },
    );
    assert_eq!(lt_only, Input::default());

    let lt_x = chord.step(
        &[PadEvent::Pressed(Button::West)],
        PadHeld {
            lt: true,
            west: true,
            ..PadHeld::default()
        },
    );
    assert_eq!(lt_x.skills, [false, true, false]);
    assert!(!lt_x.light);

    let lt_y = chord.step(
        &[PadEvent::Pressed(Button::North)],
        PadHeld {
            lt: true,
            north: true,
            ..PadHeld::default()
        },
    );
    assert_eq!(lt_y.skills, [false, false, true]);
    assert!(!lt_y.heavy);

    // Defesa continua valendo com LT seguro; LT + A agora bebe o frasco de vida sem esquivar.
    let lt_defense = chord.step(
        &[
            PadEvent::Pressed(Button::South),
            PadEvent::Pressed(Button::LeftTrigger),
        ],
        PadHeld {
            lt: true,
            south: true,
            guard: true,
            ..PadHeld::default()
        },
    );
    assert!(lt_defense.guard && !lt_defense.dodge);
    assert_eq!(lt_defense.flasks, [true, false]);
}

#[test]
fn keys_1_2_and_lt_a_b_drink_flasks_without_dodging_or_interacting() {
    let key = |target| keys_input(|_| false, |k| k == target);
    assert_eq!(key(KeyCode::Key1).flasks, [true, false]);
    assert_eq!(key(KeyCode::Key2).flasks, [false, true]);

    // LT + A no mesmo quadro, em qualquer ordem, nunca esquiva.
    for events in [
        [
            PadEvent::Pressed(Button::South),
            PadEvent::Pressed(Button::LeftTrigger2),
        ],
        [
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::South),
        ],
    ] {
        let mut chord = PadChord::default();
        let out = chord.step(
            &events,
            PadHeld {
                lt: true,
                south: true,
                ..PadHeld::default()
            },
        );
        assert_eq!(out.flasks, [true, false]);
        assert!(!out.dodge, "nunca esquiva junto");
    }

    // Soltar LT antes de A não dispara esquiva até soltar A e apertar de novo.
    let mut chord = PadChord::default();
    let drink = chord.step(
        &[
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::South),
        ],
        PadHeld {
            lt: true,
            south: true,
            ..PadHeld::default()
        },
    );
    assert!(drink.flasks[0] && !drink.dodge);
    let lt_up = chord.step(
        &[PadEvent::Released(Button::LeftTrigger2)],
        PadHeld {
            south: true,
            ..PadHeld::default()
        },
    );
    assert!(!lt_up.dodge && !lt_up.flasks[0]);
    chord.step(&[PadEvent::Released(Button::South)], PadHeld::default());
    let dodge = chord.step(
        &[PadEvent::Pressed(Button::South)],
        PadHeld {
            south: true,
            ..PadHeld::default()
        },
    );
    assert!(dodge.dodge && !dodge.flasks[0]);

    // LT + B no mesmo quadro, em qualquer ordem, nunca interage nem segura interação.
    for events in [
        [
            PadEvent::Pressed(Button::East),
            PadEvent::Pressed(Button::LeftTrigger2),
        ],
        [
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::East),
        ],
    ] {
        let mut chord = PadChord::default();
        let out = chord.step(
            &events,
            PadHeld {
                lt: true,
                interact: true,
                ..PadHeld::default()
            },
        );
        assert_eq!(out.flasks, [false, true]);
        assert!(!out.interact && !out.interact_held, "nunca interage junto");
    }

    // Soltar LT antes de B não vira interact_held até soltar B.
    let mut chord = PadChord::default();
    chord.step(
        &[
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::East),
        ],
        PadHeld {
            lt: true,
            interact: true,
            ..PadHeld::default()
        },
    );
    let lt_up = chord.step(
        &[PadEvent::Released(Button::LeftTrigger2)],
        PadHeld {
            interact: true,
            ..PadHeld::default()
        },
    );
    assert!(!lt_up.interact && !lt_up.interact_held);
    chord.step(&[PadEvent::Released(Button::East)], PadHeld::default());
    let interact = chord.step(
        &[PadEvent::Pressed(Button::East)],
        PadHeld {
            interact: true,
            ..PadHeld::default()
        },
    );
    assert!(interact.interact && interact.interact_held && !interact.flasks[1]);

    // Latch e merge preservam toques de frasco por um passo.
    let mut latch = Latch::default();
    let merged = merge(
        Input {
            flasks: [true, false],
            ..Input::default()
        },
        Input {
            flasks: [false, true],
            ..Input::default()
        },
    );
    latch.read(merged);
    assert_eq!(latch.take().flasks, [true, true]);
    assert_eq!(latch.take().flasks, [false, false]);
}

#[test]
fn lt_does_not_release_a_charging_heavy() {
    let mut chord = PadChord::default();
    let north = PadHeld {
        north: true,
        ..PadHeld::default()
    };
    assert!(chord.step(&[PadEvent::Pressed(Button::North)], north).heavy);
    let both = PadHeld { lt: true, ..north };
    let input = chord.step(&[PadEvent::Pressed(Button::LeftTrigger2)], both);
    assert!(input.heavy && input.skills == [false; 3]);
    assert!(!chord.step(&[], PadHeld { lt: true, ..PadHeld::default() }).heavy);
}

#[test]
fn lt_with_x_never_swings() {
    // LT e X no mesmo quadro, em qualquer ordem.
    for events in [
        [
            PadEvent::Pressed(Button::West),
            PadEvent::Pressed(Button::LeftTrigger2),
        ],
        [
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::West),
        ],
    ] {
        let mut chord = PadChord::default();
        let out = chord.step(
            &events,
            PadHeld {
                lt: true,
                west: true,
                ..PadHeld::default()
            },
        );
        assert_eq!(out.skills, [false, true, false]);
        assert!(!out.light, "nunca dá golpe leve junto");
    }

    // Soltar LT antes de soltar X: X não dispara leve até ser solto e apertado de novo.
    let mut chord = PadChord::default();
    let cast = chord.step(
        &[
            PadEvent::Pressed(Button::LeftTrigger2),
            PadEvent::Pressed(Button::West),
        ],
        PadHeld {
            lt: true,
            west: true,
            ..PadHeld::default()
        },
    );
    assert!(cast.skills[1] && !cast.light);
    let lt_up = chord.step(
        &[PadEvent::Released(Button::LeftTrigger2)],
        PadHeld {
            west: true,
            ..PadHeld::default()
        },
    );
    assert!(!lt_up.light && !lt_up.skills[1]);
    let x_up = chord.step(&[PadEvent::Released(Button::West)], PadHeld::default());
    assert!(!x_up.light);
    let light = chord.step(
        &[PadEvent::Pressed(Button::West)],
        PadHeld {
            west: true,
            ..PadHeld::default()
        },
    );
    assert!(light.light && !light.skills[1]);

    // O mesmo vale para Y e seu estado segurado (golpe pesado).
    let mut chord = PadChord::default();
    let cast_y = chord.step(
        &[
            PadEvent::Pressed(Button::North),
            PadEvent::Pressed(Button::LeftTrigger2),
        ],
        PadHeld {
            lt: true,
            north: true,
            ..PadHeld::default()
        },
    );
    assert!(cast_y.skills[2] && !cast_y.heavy);
    let lt_up = chord.step(
        &[PadEvent::Released(Button::LeftTrigger2)],
        PadHeld {
            north: true,
            ..PadHeld::default()
        },
    );
    assert!(!lt_up.heavy, "Y ainda segurado não pode virar pesado");
    let still_held = chord.step(
        &[],
        PadHeld {
            north: true,
            ..PadHeld::default()
        },
    );
    assert!(!still_held.heavy);
    chord.step(&[PadEvent::Released(Button::North)], PadHeld::default());
    let heavy = chord.step(
        &[PadEvent::Pressed(Button::North)],
        PadHeld {
            north: true,
            ..PadHeld::default()
        },
    );
    assert!(heavy.heavy && !heavy.skills[2]);
}

#[test]
fn the_map_opens_with_m_and_the_right_stick() {
    assert_eq!(keys_menu(true, |k| k == KeyCode::M), vec![MenuAction::Map]);
    assert_eq!(keys_menu(false, |k| k == KeyCode::M), vec![MenuAction::Map]);
    assert_eq!(menu_button(Button::RightThumb, true), Some(MenuAction::Map));
    assert_eq!(
        menu_button(Button::RightThumb, false),
        Some(MenuAction::Map)
    );
    // No jogo, LT prepara skills; nos menus, mantém o sentido antigo.
    assert_eq!(menu_button(Button::LeftTrigger2, true), None);
    assert_eq!(
        menu_button(Button::LeftTrigger2, false),
        Some(MenuAction::Map)
    );
}
