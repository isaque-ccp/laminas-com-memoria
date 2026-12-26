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
    keys_input(is_key_down, is_key_pressed)
}

fn keys_input(down: impl Fn(KeyCode) -> bool, pressed: impl Fn(KeyCode) -> bool) -> Input {
    let any = |keys: &[KeyCode]| keys.iter().any(|k| down(*k));
    let axis = |less: bool, more: bool| f32::from(i8::from(more) - i8::from(less));
    Input {
        mv: vec2(
            axis(
                any(&[KeyCode::A, KeyCode::Left]),
                any(&[KeyCode::D, KeyCode::Right]),
            ),
            axis(
                any(&[KeyCode::W, KeyCode::Up]),
                any(&[KeyCode::S, KeyCode::Down]),
            ),
        ),
        light: pressed(KeyCode::J),
        heavy: down(KeyCode::K),
        skills: [KeyCode::L, KeyCode::U, KeyCode::O].map(&pressed),
        flasks: [KeyCode::Key1, KeyCode::Key2].map(&pressed),
        dodge: pressed(KeyCode::Space),
        guard: any(&[KeyCode::LeftShift, KeyCode::RightShift]),
        swap: pressed(KeyCode::Q),
        interact: pressed(KeyCode::E),
        interact_held: down(KeyCode::E),
    }
}

/// Lê os comandos de menu do teclado. Durante o jogo, só inventário, mapa e pausa.
pub fn read_menu(playing: bool) -> Vec<MenuAction> {
    keys_menu(playing, is_key_pressed)
}

fn keys_menu(playing: bool, pressed: impl Fn(KeyCode) -> bool) -> Vec<MenuAction> {
    use MenuAction::*;
    let game: &[(MenuAction, &[KeyCode])] = &[
        (Inventory, &[KeyCode::Tab]),
        (Pause, &[KeyCode::Escape]),
        (Gear, &[KeyCode::I]),
        (Map, &[KeyCode::M]),
        (More, &[KeyCode::V]),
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
        (Buy, &[KeyCode::C]),
        (Filter,&[KeyCode::F]),(Previous,&[KeyCode::Q]),(Next,&[KeyCode::R]),
        (More, &[KeyCode::V]),
    ];
    let table = if playing { game } else { menu };
    let hit = |(_, keys): &&(MenuAction, &[KeyCode])| keys.iter().any(|k| pressed(*k));
    table
        .iter()
        .filter(hit)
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
        flasks: std::array::from_fn(|i| keyboard.flasks[i] || pad.flasks[i]),
        dodge: keyboard.dodge || pad.dodge,
        guard: keyboard.guard || pad.guard,
        swap: keyboard.swap || pad.swap,
        interact: keyboard.interact || pad.interact,
        interact_held: keyboard.interact_held || pad.interact_held,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadEvent {
    Pressed(Button),
    Released(Button),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadHeld {
    pub mv: Vec2,
    pub west: bool,
    pub north: bool,
    pub south: bool,
    pub lt: bool,
    pub guard: bool,
    pub interact: bool,
}

/// Resolve os acordes de LT com X, Y, A e B para nunca escapar golpe, esquiva nem interação,
/// mesmo quando LT chega no mesmo quadro ou é solto antes do botão.
#[derive(Default)]
pub struct PadChord {
    lt: bool,
    swallow_x: bool,
    swallow_y: bool,
    swallow_a: bool,
    swallow_b: bool,
}

impl PadChord {
    pub fn step(&mut self, events: &[PadEvent], held: PadHeld) -> Input {
        let mut input = Input {
            mv: held.mv,
            guard: held.guard,
            ..Input::default()
        };
        // Se LT desceu neste quadro, o acorde vale mesmo que o botão tenha chegado antes na fila.
        let lt_pressed = events
            .iter()
            .any(|e| matches!(e, PadEvent::Pressed(Button::LeftTrigger2)));
        let mut lt = self.lt || lt_pressed || held.lt;
        for &event in events {
            match event {
                PadEvent::Pressed(Button::LeftTrigger2) => lt = true,
                PadEvent::Released(Button::LeftTrigger2) => lt = false,
                PadEvent::Pressed(Button::West) => {
                    if lt {
                        input.skills[1] = true;
                        self.swallow_x = true;
                    } else if !self.swallow_x {
                        input.light = true;
                    }
                }
                PadEvent::Released(Button::West) => self.swallow_x = false,
                PadEvent::Pressed(Button::North) => {
                    if lt {
                        input.skills[2] = true;
                        self.swallow_y = true;
                    } else if !self.swallow_y {
                        input.heavy = true;
                    }
                }
                PadEvent::Released(Button::North) => self.swallow_y = false,
                PadEvent::Pressed(Button::RightTrigger) => input.skills[0] = true,
                PadEvent::Pressed(Button::South) => {
                    if lt {
                        input.flasks[0] = true;
                        self.swallow_a = true;
                    } else if !self.swallow_a {
                        input.dodge = true;
                    }
                }
                PadEvent::Released(Button::South) => self.swallow_a = false,
                PadEvent::Pressed(Button::LeftTrigger) => input.guard = true,
                PadEvent::Pressed(Button::RightTrigger2) => input.swap = true,
                PadEvent::Pressed(Button::East) => {
                    if lt {
                        input.flasks[1] = true;
                        self.swallow_b = true;
                    } else if !self.swallow_b {
                        input.interact = true;
                    }
                }
                PadEvent::Released(Button::East) => self.swallow_b = false,
                _ => {}
            }
        }
        if !held.west {
            self.swallow_x = false;
        }
        if !held.north {
            self.swallow_y = false;
        }
        if !held.south {
            self.swallow_a = false;
        }
        if !held.interact {
            self.swallow_b = false;
        }
        // LT não solta um pesado que já estava carregando nem uma reciclagem já segurada.
        if held.north && !self.swallow_y {
            input.heavy = true;
        }
        if held.interact && !self.swallow_b {
            input.interact_held = true;
        }
        self.lt = held.lt;
        input
    }
}

/// Transforma um toque avulso em comando de jogo, sem LT.
#[cfg(test)]
fn tap(input: &mut Input, button: Button) {
    let mut chord = PadChord::default();
    *input = merge(
        *input,
        chord.step(&[PadEvent::Pressed(button)], PadHeld::default()),
    );
}

fn menu_button(button: Button, playing: bool) -> Option<MenuAction> {
    Some(match button {
        Button::Select => MenuAction::Inventory,
        Button::Start => MenuAction::Pause,
        Button::RightThumb => MenuAction::Map,
        // Passa a página de uma ficha: no chão e nos menus.
        Button::LeftThumb => MenuAction::More,
        _ if playing => return None,
        // Nos menus, LT continua trocando de tela como antes.
        Button::LeftTrigger2 => MenuAction::Map,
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

/// Os comandos de um botão. Y compra na Forja e apaga nas outras telas: cada uma ouve o seu.
fn menu_buttons(button: Button, playing: bool) -> impl Iterator<Item = MenuAction> {
    let buy = (button == Button::North && !playing).then_some(MenuAction::Buy);
    buy.into_iter().chain(menu_button(button, playing))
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
    chord: PadChord,
}

impl Pad {
    pub fn new() -> Self {
        let gilrs = Gilrs::new()
            .map_err(|e| eprintln!("Aviso: o jogo segue sem controle ({e})."))
            .ok();
        Pad {
            gilrs,
            tilted: None,
            chord: PadChord::default(),
        }
    }

    pub fn read(&mut self, playing: bool) -> PadFrame {
        let mut frame = PadFrame::default();
        let Some(gilrs) = &mut self.gilrs else {
            return frame;
        };
        let mut events = Vec::new();
        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::ButtonPressed(button, _) => {
                    events.push(PadEvent::Pressed(button));
                    frame.menu.extend(menu_buttons(button, playing));
                }
                EventType::ButtonReleased(button, _) => {
                    events.push(PadEvent::Released(button));
                }
                EventType::Disconnected => frame.lost = true,
                _ => {}
            }
        }
        let mut held = PadHeld::default();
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
            let mv = if cross == Vec2::ZERO { stick } else { cross };
            if mv.length() > held.mv.length() {
                held.mv = mv;
            }
            held.west |= pad.is_pressed(Button::West);
            held.north |= pad.is_pressed(Button::North);
            held.south |= pad.is_pressed(Button::South);
            held.lt |= pad.is_pressed(Button::LeftTrigger2);
            held.guard |= pad.is_pressed(Button::LeftTrigger);
            held.interact |= pad.is_pressed(Button::East);
        }
        if playing {
            frame.input = self.chord.step(&events, held);
        } else {
            // Botões ainda segurados ao sair do menu não viram golpe ao voltar ao jogo.
            self.chord = PadChord {
                lt: held.lt,
                swallow_x: held.west,
                swallow_y: held.north,
                swallow_a: held.south,
                swallow_b: held.interact,
            };
            frame.input.mv = held.mv;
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
        for (tap, down) in t.flasks.iter_mut().zip(input.flasks) {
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
}
