use std::collections::HashMap;

use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::enemy::EntityId;
use laminas_core::math::{Vec2, vec2};
use laminas_core::world::{Event, World};

use crate::controls::Latch;

/// Passos em que tudo congela depois de um acerto.
const HIT_STOP: u32 = 3;
const FLASH: u32 = 6;
const NEXT_WAVE: u32 = 60;
const RESTART: u32 = 120;
const MAX_SLIMES: usize = 3;

/// Um efeito que só existe na tela.
pub struct Fx {
    pub kind: FxKind,
    pub pos: Vec2,
    pub age: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxKind {
    Spark,
    Dust,
    Number { amount: i32, crit: bool },
}

impl FxKind {
    pub fn life(self) -> u32 {
        match self {
            FxKind::Spark => 10,
            FxKind::Dust => 18,
            FxKind::Number { .. } => 36,
        }
    }
}

/// Uma partida na arena, com o que a tela precisa além das regras.
pub struct Session {
    pub world: World,
    pub fx: Vec<Fx>,
    /// Passos de clarão que faltam para cada inimigo.
    pub flash: HashMap<EntityId, u32>,
    /// Passos desde o começo, para animar.
    pub clock: u32,
    frozen: u32,
    wave: usize,
    /// Passos desde que a arena ficou vazia ou o jogador caiu.
    waiting: u32,
}

impl Session {
    pub fn arena(data: GameData) -> Self {
        let mut world = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
        world.player.pos = vec2(96.0, 96.0);
        let mut session = Session {
            world,
            fx: Vec::new(),
            flash: HashMap::new(),
            clock: 0,
            frozen: 0,
            wave: 0,
            waiting: 0,
        };
        session.next_wave();
        session
    }

    /// Avança um passo. Enquanto a ação está congelada, os comandos ficam guardados.
    pub fn tick(&mut self, latch: &mut Latch) {
        self.clock += 1;
        if self.frozen > 0 {
            self.frozen -= 1;
            return;
        }
        for fx in &mut self.fx {
            fx.age += 1;
        }
        self.fx.retain(|fx| fx.age < fx.kind.life());
        self.flash.retain(|_, left| {
            *left -= 1;
            *left > 0
        });

        for event in self.world.step(&latch.take()) {
            self.react(event);
        }
        self.keep_going();
    }

    fn react(&mut self, event: Event) {
        let mut show = |kind, pos| self.fx.push(Fx { kind, pos, age: 0 });
        match event {
            Event::Hit {
                id,
                pos,
                amount,
                crit,
                ..
            } => {
                show(FxKind::Spark, pos);
                show(FxKind::Number { amount, crit }, pos);
                self.flash.insert(id, FLASH);
                self.frozen = HIT_STOP;
            }
            Event::EnemyDefeated { pos, .. } => show(FxKind::Dust, pos),
            Event::Dodged => show(FxKind::Dust, self.world.player.pos),
            Event::PlayerHurt { .. } => self.frozen = HIT_STOP,
            _ => {}
        }
    }

    /// Traz a próxima leva quando a arena esvazia e recomeça depois de uma derrota.
    fn keep_going(&mut self) {
        let alive = self.world.player.alive();
        if alive && !self.world.enemies.is_empty() {
            self.waiting = 0;
            return;
        }
        self.waiting += 1;
        if !alive && self.waiting >= RESTART {
            *self = Session::arena(self.world.data.clone());
        } else if alive && self.waiting >= NEXT_WAVE {
            self.next_wave();
        }
    }

    fn next_wave(&mut self) {
        self.waiting = 0;
        self.wave += 1;
        // Longe do jogador, para ninguém nascer em cima dele.
        let mut spots = [
            vec2(264.0, 96.0),
            vec2(56.0, 48.0),
            vec2(264.0, 48.0),
            vec2(56.0, 136.0),
            vec2(264.0, 136.0),
        ];
        let player = self.world.player.pos;
        spots.sort_by(|a, b| (*b - player).length().total_cmp(&(*a - player).length()));
        for spot in spots.into_iter().take(self.wave.min(MAX_SLIMES)) {
            self.world.spawn(EnemyKind::Slime, spot);
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::EnemyKind;
    use laminas_core::enemy::EnemyState;
    use laminas_core::input::Input;
    use laminas_core::math::{Dir8, vec2};
    use laminas_core::player::{Action, Move};

    use super::*;

    fn session() -> Session {
        Session::arena(crate::load_data(&crate::root()).unwrap())
    }

    fn light() -> Input {
        Input {
            light: true,
            ..Input::default()
        }
    }

    #[test]
    fn a_hit_freezes_three_steps_without_losing_the_next_command() {
        let mut s = session();
        s.world.enemies.clear();
        s.world.player.facing = Dir8::Right;
        let pos = s.world.player.pos + vec2(18.0, 0.0);
        s.world.spawn(EnemyKind::Slime, pos);
        s.world.enemies[0].state = EnemyState::Recover { left: 1000 };

        let mut latch = Latch::default();
        latch.read(light());
        while s.world.enemies[0].hp == 30.0 {
            s.tick(&mut latch);
            latch.read(Input::default());
        }
        let Action::Attack(at_hit) = s.world.player.action.clone() else {
            panic!("sem golpe")
        };
        latch.read(light());
        latch.read(Input::default());
        for _ in 0..3 {
            s.tick(&mut latch);
            assert_eq!(s.world.player.action, Action::Attack(at_hit.clone()));
        }
        for _ in 0..18 {
            s.tick(&mut latch);
        }
        let Action::Attack(next) = &s.world.player.action else {
            panic!("perdeu o comando")
        };
        assert_eq!(next.mv, Move::Light(2));
    }

    #[test]
    fn a_cleared_arena_brings_more_slimes() {
        let mut s = session();
        assert_eq!(s.world.enemies.len(), 1);
        for expected in [2, 3, 3] {
            s.world.enemies.clear();
            for _ in 0..120 {
                s.tick(&mut Latch::default());
            }
            assert_eq!(s.world.enemies.len(), expected);
        }
    }

    #[test]
    fn dying_starts_the_arena_over() {
        let mut s = session();
        s.world.player.hp = 1.0;
        s.world.player.pos = s.world.enemies[0].pos + vec2(-40.0, 0.0);
        for _ in 0..600 {
            s.tick(&mut Latch::default());
            if !s.world.player.alive() {
                break;
            }
        }
        assert!(
            !s.world.player.alive(),
            "o slime deveria ter vencido um jogador parado"
        );
        for _ in 0..125 {
            s.tick(&mut Latch::default());
        }
        assert_eq!(s.world.player.hp, 100.0);
        assert_eq!(s.world.enemies.len(), 1);
    }
}
