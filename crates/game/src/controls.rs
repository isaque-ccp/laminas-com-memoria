use laminas_core::input::Input;
use laminas_core::math::{TICK_RATE, vec2};
use macroquad::prelude::{KeyCode, is_key_down, is_key_pressed};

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
        technique: is_key_pressed(KeyCode::L),
        dodge: is_key_pressed(KeyCode::Space),
        guard: down(&[KeyCode::LeftShift, KeyCode::RightShift]),
        swap: is_key_pressed(KeyCode::Q),
        interact: is_key_pressed(KeyCode::E),
    }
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
        t.technique |= input.technique;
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
