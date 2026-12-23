use std::collections::HashMap;

use laminas_core::data::SwordId;
use laminas_core::enemy::EntityId;
use laminas_core::finish::WALL_RADIUS;
use laminas_core::math::Vec2;
use laminas_core::player::Move;
use laminas_core::technique::{TREMOR_RADIUS, TechniqueId};
use laminas_core::world::{Echo, Event, World};

use crate::audio::{Sfx, sound_for};
use crate::controls::Latch;
use crate::moves;
use crate::texts::Texts;

/// Passos em que tudo congela depois de um acerto, e depois de um golpe pesado.
const HIT_STOP: u32 = 3;
const HEAVY_STOP: u32 = 5;
/// Congelamento de um golpe final e de uma esquiva perfeita.
const FINISH_STOP: u32 = 11;
const PERFECT_STOP: u32 = 7;
const FLASH: u32 = 6;
const SHAKE: u32 = 10;
const TOAST: u32 = 170;
/// Espera entre a queda de Bragar e a tela final.
const VICTORY_WAIT: u32 = 150;

/// Um efeito que só existe na tela.
pub struct Fx {
    pub kind: FxKind,
    pub pos: Vec2,
    pub age: u32,
    /// A espada na mão quando aconteceu, que dá a cor.
    pub sword: Option<SwordId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxKind {
    Spark,
    Dust,
    Number {
        amount: i32,
        crit: bool,
    },
    Word(&'static str),
    /// Dano de sangue ou de fio.
    Echo {
        amount: i32,
        echo: Echo,
    },
    /// Os pontos da Agulha estourando.
    Burst {
        stitches: u8,
    },
    /// O que sobra do muro.
    Rubble,
    Quake {
        radius: f32,
    },
    /// O anel de uma esquiva perfeita.
    Ring,
    /// O corte que atravessa a tela em um golpe final.
    Finish,
}

impl FxKind {
    pub fn life(self) -> u32 {
        match self {
            FxKind::Spark => 10,
            FxKind::Dust => 18,
            FxKind::Number { .. } => 36,
            FxKind::Word(_) => 40,
            FxKind::Echo { .. } => 26,
            FxKind::Burst { .. } => 16,
            FxKind::Rubble => 50,
            FxKind::Quake { .. } => 18,
            FxKind::Ring => 22,
            FxKind::Finish => 24,
        }
    }
}

/// Uma conversa ou acontecimento que muda de tela.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moment {
    /// O ferreiro oferece a primeira espada.
    Offer,
    Say(String),
    Victory,
}

/// Uma partida em andamento, com o que a tela precisa além das regras.
pub struct Session {
    pub world: World,
    pub fx: Vec<Fx>,
    /// Passos de clarão que faltam para cada inimigo.
    pub flash: HashMap<EntityId, u32>,
    /// Passos desde o começo, para animar.
    pub clock: u32,
    /// Passos de tremor que faltam.
    pub shake: u32,
    /// Avisos no alto da tela, com a idade em passos.
    pub toasts: Vec<(String, u32)>,
    /// Para quem cuida de som, arquivos e telas. Quem lê esvazia.
    pub sounds: Vec<Sfx>,
    pub save_due: bool,
    pub moment: Option<Moment>,
    frozen: u32,
    talks: usize,
    victory_in: Option<u32>,
}

impl Session {
    pub fn new(world: World) -> Self {
        Session {
            world,
            fx: Vec::new(),
            flash: HashMap::new(),
            clock: 0,
            shake: 0,
            toasts: Vec::new(),
            sounds: Vec::new(),
            save_due: false,
            moment: None,
            frozen: 0,
            talks: 0,
            victory_in: None,
        }
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toasts.push((text.into(), 0));
        if self.toasts.len() > 3 {
            self.toasts.remove(0);
        }
    }

    /// Avança um passo. Enquanto a ação está congelada, os comandos ficam guardados.
    pub fn tick(&mut self, latch: &mut Latch, texts: &Texts) {
        self.clock += 1;
        self.shake = self.shake.saturating_sub(1);
        for (_, age) in &mut self.toasts {
            *age += 1;
        }
        self.toasts.retain(|(_, age)| *age < TOAST);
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
            let sword = self.world.player.sword();
            self.sounds.extend(sound_for(&event, sword));
            self.react(event, texts);
        }
        if let Some(left) = &mut self.victory_in {
            *left -= 1;
            if *left == 0 {
                self.victory_in = None;
                self.moment = Some(Moment::Victory);
            }
        }
    }

    fn show(&mut self, kind: FxKind, mut pos: Vec2) {
        if matches!(kind, FxKind::Word(_)) {
            // Palavras que chegam juntas ficam uma em cima da outra.
            let fresh = |fx: &&Fx| {
                matches!(fx.kind, FxKind::Word(_)) && fx.age < 12 && (fx.pos - pos).length() < 60.0
            };
            if let Some(top) = self
                .fx
                .iter()
                .filter(fresh)
                .map(|fx| fx.pos.y)
                .reduce(f32::min)
            {
                pos.y = top - 12.0;
            }
        }
        self.fx.push(Fx {
            kind,
            pos,
            age: 0,
            sword: self.world.player.sword(),
        });
    }

    fn react(&mut self, event: Event, texts: &Texts) {
        let player = self.world.player.pos;
        match event {
            Event::Hit {
                id,
                pos,
                amount,
                heavy,
                crit,
            } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Number { amount, crit }, pos);
                self.flash.insert(id, FLASH);
                self.frozen = if heavy { HEAVY_STOP } else { HIT_STOP };
                if heavy {
                    self.shake = SHAKE;
                }
            }
            Event::Swung(Move::Technique(TechniqueId::Tremor)) => {
                let radius = TREMOR_RADIUS;
                self.show(FxKind::Quake { radius }, player);
                self.shake = SHAKE;
            }
            Event::Quake { pos } => {
                let radius = self.world.data.boss.tremor_radius;
                self.show(FxKind::Quake { radius }, pos);
                self.shake = SHAKE;
            }
            Event::PerfectDodge { pos } => {
                self.show(FxKind::Ring, pos);
                self.show(FxKind::Word("Perfeita!"), pos);
                self.frozen = PERFECT_STOP;
            }
            Event::Finished { pos, sword } => {
                self.show(FxKind::Finish, pos);
                self.show(FxKind::Word(moves::finisher(sword)), pos);
                if sword == SwordId::QuebraMuro {
                    let radius = WALL_RADIUS;
                    self.show(FxKind::Quake { radius }, pos);
                }
                self.frozen = FINISH_STOP;
                self.shake = SHAKE;
            }
            Event::Trick { pos, .. } => self.show(FxKind::Dust, pos),
            Event::Landed { pos, radius } => {
                self.show(FxKind::Quake { radius }, pos);
                self.show(FxKind::Dust, pos);
                self.shake = SHAKE;
            }
            Event::Returned { pos } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Word("Devolvido!"), player);
                self.frozen = HEAVY_STOP;
            }
            Event::ShotBroken { pos } => self.show(FxKind::Spark, pos),
            Event::Echo {
                id,
                pos,
                amount,
                echo,
            } => {
                self.show(FxKind::Echo { amount, echo }, pos);
                self.flash.insert(id, 2);
            }
            Event::SoulReady(sword) => {
                let word = match sword {
                    SwordId::VentoRaso => "Vento!",
                    SwordId::LuaPartida => "Lua cheia!",
                    SwordId::EspinhoDaRainha => "Em flor!",
                    SwordId::Juramento => "Juramento!",
                    SwordId::QuebraMuro | SwordId::Agulha => return,
                };
                self.show(FxKind::Word(word), player);
            }
            Event::Endured { .. } => {
                self.show(FxKind::Spark, player);
                self.show(FxKind::Word("Firme!"), player);
                self.frozen = HIT_STOP;
            }
            Event::Burst { pos, stitches } => {
                self.show(FxKind::Burst { stitches }, pos);
                self.shake = SHAKE;
            }
            Event::RampartRaised { pos } => self.show(FxKind::Dust, pos),
            Event::RampartBroken { pos } => {
                self.show(FxKind::Rubble, pos);
                self.show(FxKind::Dust, pos);
                self.shake = SHAKE;
            }
            Event::Smashed { pos } => {
                self.show(FxKind::Quake { radius: 24.0 }, pos);
                self.show(FxKind::Word("Esmagou!"), pos);
                self.shake = SHAKE;
            }
            Event::EnemyDefeated { pos, .. } => self.show(FxKind::Dust, pos),
            Event::PostureBroken { pos } => self.show(FxKind::Word("Quebrou!"), pos),
            Event::EnemyBlocked { pos } => {
                self.show(FxKind::Spark, pos);
                self.show(FxKind::Word("Defendeu"), pos);
            }
            Event::Dodged => self.show(FxKind::Dust, player),
            Event::Blocked => {
                self.show(FxKind::Spark, player);
                self.frozen = HIT_STOP;
            }
            Event::Parried => {
                self.show(FxKind::Spark, player);
                self.show(FxKind::Word("Aparou!"), player);
                self.frozen = HEAVY_STOP;
            }
            Event::PlayerHurt { .. } => self.frozen = HIT_STOP,
            Event::LevelUp(level) => {
                self.toast(format!("Nível {level}! Você tem pontos no inventário"));
                self.save_due = true;
            }
            Event::SwordLevel { id, level } => {
                let name = &self.world.data.sword(id).name;
                let text = if self.world.player.mastered(id) {
                    format!("{name} dominada! {} é sua", texts.sword(id).technique)
                } else {
                    format!("{name} subiu ao nível {level}")
                };
                self.toast(text);
            }
            Event::SwordFound(id) => {
                let name = self.world.data.sword(id).name.clone();
                self.toast(format!("Você encontrou {name}"));
                self.save_due = true;
            }
            Event::Rested => {
                self.toast("Você descansou. Os monstros voltaram");
                self.save_due = true;
            }
            Event::Respawned => {
                self.fx.clear();
                self.flash.clear();
            }
            Event::Talk(0) if self.world.player.owned.is_empty() => {
                self.moment = Some(Moment::Offer);
            }
            Event::Talk(who) => {
                self.moment = Some(Moment::Say(texts.speech(who, self.talks).into()));
                self.talks += 1;
            }
            Event::ChestClosed => self.moment = Some(Moment::Say(texts.chest_closed.clone())),
            Event::StoneRefused => self.moment = Some(Moment::Say(texts.stone_refused.clone())),
            Event::ArenaLocked => {
                self.toast("A saída se fechou");
            }
            Event::BossPhase(_) => {
                self.toast("Bragar bate no chão com fúria");
            }
            Event::BossDefeated => {
                self.victory_in = Some(VICTORY_WAIT);
                self.save_due = true;
            }
            Event::Swung(_)
            | Event::Transition { .. }
            | Event::Technique(_)
            | Event::Charged(_)
            | Event::Rooted { .. }
            | Event::Died => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, EnemyKind, SwordId};
    use laminas_core::enemy::EnemyState;
    use laminas_core::input::Input;
    use laminas_core::math::{Dir8, vec2};
    use laminas_core::player::Action;

    use super::*;

    fn session() -> (Session, Texts) {
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        let mut world = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
        world.player.facing = Dir8::Right;
        let pos = world.player.pos + vec2(18.0, 0.0);
        world.spawn(EnemyKind::Slime, pos);
        world.enemies[0].state = EnemyState::Recover { left: 1000 };
        (Session::new(world), crate::load_texts(&root).unwrap())
    }

    fn light() -> Input {
        Input {
            light: true,
            ..Input::default()
        }
    }

    #[test]
    fn a_hit_freezes_three_steps_without_losing_the_next_command() {
        let (mut s, texts) = session();
        let mut latch = Latch::default();
        latch.read(light());
        while s.world.enemies[0].hp == 30.0 {
            s.tick(&mut latch, &texts);
            latch.read(Input::default());
        }
        assert_eq!(s.sounds, [Sfx::Swing, Sfx::Hit]);
        let Action::Attack(at_hit) = s.world.player.action.clone() else {
            panic!("sem golpe")
        };
        latch.read(light());
        latch.read(Input::default());
        for _ in 0..3 {
            s.tick(&mut latch, &texts);
            assert_eq!(s.world.player.action, Action::Attack(at_hit.clone()));
        }
        for _ in 0..18 {
            s.tick(&mut latch, &texts);
        }
        let Action::Attack(next) = &s.world.player.action else {
            panic!("perdeu o comando")
        };
        assert_eq!(next.mv, Move::Light(2));
    }

    #[test]
    fn only_heavy_hits_shake_the_screen() {
        for (heavy, shakes) in [(false, false), (true, true)] {
            let (mut s, texts) = session();
            let hit = Event::Hit {
                id: 0,
                pos: Vec2::ZERO,
                amount: 5,
                heavy,
                crit: false,
            };
            s.react(hit, &texts);
            assert_eq!(s.shake > 0, shakes);
        }
    }

    #[test]
    fn doors_and_new_phases_do_not_shake_the_screen() {
        for event in [Event::ArenaLocked, Event::BossPhase(2)] {
            let (mut s, texts) = session();
            s.react(event, &texts);
            assert_eq!(s.shake, 0);
        }
    }

    #[test]
    fn important_moments_ask_to_be_saved() {
        for event in [
            Event::Rested,
            Event::LevelUp(2),
            Event::SwordFound(SwordId::LuaPartida),
            Event::BossDefeated,
        ] {
            let (mut s, texts) = session();
            s.react(event.clone(), &texts);
            assert!(s.save_due, "{event:?}");
        }
    }

    #[test]
    fn beating_bragar_leads_to_the_final_screen() {
        let (mut s, texts) = session();
        s.react(Event::BossDefeated, &texts);
        for _ in 0..VICTORY_WAIT {
            assert_eq!(s.moment, None);
            s.tick(&mut Latch::default(), &texts);
        }
        assert_eq!(s.moment, Some(Moment::Victory));
    }

    #[test]
    fn the_smith_offers_a_sword_only_to_who_has_none() {
        let (mut s, texts) = session();
        s.react(Event::Talk(0), &texts);
        assert!(matches!(s.moment, Some(Moment::Say(_))));
        s.world.player.owned.clear();
        s.react(Event::Talk(0), &texts);
        assert_eq!(s.moment, Some(Moment::Offer));
    }

    #[test]
    fn words_that_arrive_together_do_not_overlap() {
        let (mut s, texts) = session();
        let pos = s.world.player.pos;
        let sword = SwordId::VentoRaso;
        s.react(Event::Finished { pos, sword }, &texts);
        s.react(Event::SoulReady(sword), &texts);
        let words = s.fx.iter().filter(|f| matches!(f.kind, FxKind::Word(_)));
        let heights: Vec<f32> = words.map(|f| f.pos.y).collect();
        assert_eq!(heights.len(), 2);
        assert!((heights[0] - heights[1]).abs() >= 11.0);
    }
}
