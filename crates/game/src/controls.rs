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
mod tests;
