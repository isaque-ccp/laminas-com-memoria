use gilrs::{Axis, Button, EventType, Gilrs};
use laminas_core::input::Input;
use laminas_core::math::{TICK_RATE, Vec2, vec2};
use macroquad::prelude::{KeyCode, is_key_down, is_key_pressed};

use crate::screens::MenuAction;

const MAX_STEPS: u32 = 5;

/// Quantos passos o jogo deve dar neste quadro. O que passar de cinco é esquecido, para um
/// quadro muito longo não teleportar ninguém.
pub fn steps_for(accumulated: &mut f32, frame_time: f32) -> u32 {
    *accumulated += frame_time * TICK_RATE;
    let due = accumulated.floor();
    if due > MAX_STEPS as f32 {
        *accumulated = 0.0;
        return MAX_STEPS;
    }
    *accumulated -= due;
    due as u32
}

/// Lê o teclado neste quadro.
pub fn read_input() -> Input {
    let down = |keys: &[KeyCode]| keys.iter().any(|k| is_key_down(*k));
    let axis = |less: bool, more: bool| f32::from(i8::from(more) - i8::from(less));
    Input {
        mv: vec2(
            axis(
                down(&[KeyCode::A, KeyCode::Left]),
                down(&[KeyCode::D, KeyCode::Right]),
            ),
            axis(
                down(&[KeyCode::W, KeyCode::Up]),
                down(&[KeyCode::S, KeyCode::Down]),
            ),
        ),
        light: is_key_pressed(KeyCode::J),
        heavy: is_key_down(KeyCode::K),
        skills: [KeyCode::L, KeyCode::U, KeyCode::O].map(is_key_pressed),
        dodge: is_key_pressed(KeyCode::Space),
        guard: down(&[KeyCode::LeftShift, KeyCode::RightShift]),
        swap: is_key_pressed(KeyCode::Q),
        interact: is_key_pressed(KeyCode::E),
        interact_held: is_key_down(KeyCode::E),
    }
}

/// Lê os comandos de menu do teclado. Durante o jogo, só inventário, mapa e pausa.
pub fn read_menu(playing: bool) -> Vec<MenuAction> {
    use MenuAction::*;
    let game: &[(MenuAction, &[KeyCode])] = &[
        (Inventory, &[KeyCode::Tab]),
        (Pause, &[KeyCode::Escape]),
        (Gear, &[KeyCode::I]),
        (Map, &[KeyCode::M]),
    ];
    let menu: &[(MenuAction, &[KeyCode])] = &[
        (Up, &[KeyCode::W, KeyCode::Up]),
        (Down, &[KeyCode::S, KeyCode::Down]),
        (Left, &[KeyCode::A, KeyCode::Left]),
        (Right, &[KeyCode::D, KeyCode::Right]),
        (
            Confirm,
            &[KeyCode::Enter, KeyCode::E, KeyCode::J, KeyCode::Space],
        ),
        (Back, &[KeyCode::Escape, KeyCode::Backspace]),
        (Inventory, &[KeyCode::Tab]),
        (Map, &[KeyCode::M]),
        (Erase, &[KeyCode::X, KeyCode::Delete]),
        (Filter,&[KeyCode::F]),(Previous,&[KeyCode::Q]),(Next,&[KeyCode::R]),
    ];
    let table = if playing { game } else { menu };
    let pressed = |(_, keys): &&(MenuAction, &[KeyCode])| keys.iter().any(|k| is_key_pressed(*k));
    table
        .iter()
        .filter(pressed)
        .map(|(action, _)| *action)
        .collect()
}

const DEAD_ZONE: f32 = 0.2;

/// Ignora o analógico perto do centro, onde ele nunca fica parado de verdade.
pub fn dead_zone(v: Vec2) -> Vec2 {
    let length = v.length();
    if length < DEAD_ZONE {
        return Vec2::ZERO;
    }
    // Recomeça do zero na borda da zona, para o passo não dar um pulo.
    v.normalized() * ((length - DEAD_ZONE) / (1.0 - DEAD_ZONE)).min(1.0)
}

/// Junta teclado e controle. Quem estiver movendo mais decide a direção.
pub fn merge(keyboard: Input, pad: Input) -> Input {
    let strongest = keyboard.mv.length() >= pad.mv.length();
    Input {
        mv: if strongest { keyboard.mv } else { pad.mv },
        light: keyboard.light || pad.light,
        heavy: keyboard.heavy || pad.heavy,
        skills: std::array::from_fn(|i| keyboard.skills[i] || pad.skills[i]),
        dodge: keyboard.dodge || pad.dodge,
        guard: keyboard.guard || pad.guard,
        swap: keyboard.swap || pad.swap,
        interact: keyboard.interact || pad.interact,
        interact_held: keyboard.interact_held || pad.interact_held,
    }
}

/// Transforma os botões apertados agora em toques do jogo.
fn tap(input: &mut Input, button: Button) {
    match button {
        Button::West => input.light = true,
        Button::North => input.heavy = true,
        Button::RightTrigger => input.skills[0] = true,
        Button::South => input.dodge = true,
        Button::LeftTrigger => input.guard = true,
        Button::RightTrigger2 => input.swap = true,
        Button::East => input.interact = true,
        _ => {}
    }
}

fn menu_button(button: Button, playing: bool) -> Option<MenuAction> {
    Some(match button {
        Button::Select => MenuAction::Inventory,
        Button::Start => MenuAction::Pause,
        Button::LeftTrigger2 => MenuAction::Map,
        _ if playing => return None,
        Button::DPadUp => MenuAction::Up,
        Button::DPadDown => MenuAction::Down,
        Button::DPadLeft => MenuAction::Left,
        Button::DPadRight => MenuAction::Right,
        Button::South => MenuAction::Confirm,
        Button::East => MenuAction::Back,
        Button::North => MenuAction::Erase,
        Button::West=>MenuAction::Filter,
        Button::LeftTrigger=>MenuAction::Previous,
        Button::RightTrigger=>MenuAction::Next,
        _ => return None,
    })
}

/// O que o controle pediu neste quadro.
#[derive(Default)]
pub struct PadFrame {
    pub input: Input,
    pub menu: Vec<MenuAction>,
    /// O controle em uso foi desconectado.
    pub lost: bool,
}

/// O controle, se o sistema permitir usar um.
pub struct Pad {
    gilrs: Option<Gilrs>,
    /// Direção do analógico que já valeu como um passo no menu.
    tilted: Option<MenuAction>,
}

impl Pad {
    pub fn new() -> Self {
        let gilrs = Gilrs::new()
            .map_err(|e| eprintln!("Aviso: o jogo segue sem controle ({e})."))
            .ok();
        Pad {
            gilrs,
            tilted: None,
        }
    }

    pub fn read(&mut self, playing: bool) -> PadFrame {
        let mut frame = PadFrame::default();
        let Some(gilrs) = &mut self.gilrs else {
            return frame;
        };
        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::ButtonPressed(button, _) => {
                    tap(&mut frame.input, button);
                    frame.menu.extend(menu_button(button, playing));
                }
                EventType::Disconnected => frame.lost = true,
                _ => {}
            }
        }
        for (_, pad) in gilrs.gamepads() {
            let stick = dead_zone(vec2(
                pad.value(Axis::LeftStickX),
                -pad.value(Axis::LeftStickY),
            ));
            let axis = |less, more| {
                f32::from(i8::from(pad.is_pressed(more)) - i8::from(pad.is_pressed(less)))
            };
            let cross = vec2(
                axis(Button::DPadLeft, Button::DPadRight),
                axis(Button::DPadUp, Button::DPadDown),
            );
            let held = Input {
                mv: if cross == Vec2::ZERO { stick } else { cross },
                heavy: pad.is_pressed(Button::North),
                guard: pad.is_pressed(Button::LeftTrigger),
                interact_held: pad.is_pressed(Button::East),
                ..Input::default()
            };
            frame.input = merge(frame.input, held);
        }
        if !playing {
            let tilt = tilt(frame.input.mv);
            // As setas do controle já chegam como botões.
            if tilt != self.tilted && frame.menu.is_empty() {
                frame.menu.extend(tilt);
            }
            self.tilted = tilt;
        }
        frame
    }
}

/// O analógico bem inclinado vale como uma seta.
fn tilt(v: Vec2) -> Option<MenuAction> {
    if v.length() < 0.5 {
        return None;
    }
    Some(match (v.x.abs() > v.y.abs(), v.x > 0.0, v.y > 0.0) {
        (true, true, _) => MenuAction::Right,
        (true, false, _) => MenuAction::Left,
        (false, _, true) => MenuAction::Down,
        (false, _, false) => MenuAction::Up,
    })
}

/// Guarda os comandos entre os quadros da tela e os passos do jogo, para um toque rápido
/// não se perder nem valer duas vezes.
#[derive(Default)]
pub struct Latch {
    now: Input,
    tapped: Input,
}

impl Latch {
    pub fn read(&mut self, input: Input) {
        self.now = input;
        let t = &mut self.tapped;
        t.light |= input.light;
        t.heavy |= input.heavy;
        for (tap, down) in t.skills.iter_mut().zip(input.skills) {
            *tap |= down;
        }
        t.dodge |= input.dodge;
        t.guard |= input.guard;
        t.swap |= input.swap;
        t.interact |= input.interact;
    }

    /// Os comandos do próximo passo.
    pub fn take(&mut self) -> Input {
        let tapped = std::mem::take(&mut self.tapped);
        Input {
            mv: self.now.mv,
            heavy: self.now.heavy || tapped.heavy,
            guard: self.now.guard || tapped.guard,
            // Só o botão de agora: um toque que já soltou pega a peça na hora.
            interact_held: self.now.interact_held,
            ..tapped
        }
    }
}

#[cfg(test)]
mod tests {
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
}
