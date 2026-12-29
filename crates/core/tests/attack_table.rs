//! A tabela de antes dos status de ataque: sem nenhum deles, todo dano e todo tempo das 22 armas e
//! 22 skills são os mesmos, passo a passo.
//!
//! Ela só se grava de novo quando o desenho muda o golpe de propósito:
//! `REGRAVAR_TABELA=1 cargo test -p laminas-core --test attack_table`.
mod common;

use std::fmt::Write;

use common::*;
use laminas_core::data::{ClassId, SwordId, SwordKind};
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::loot::Rarity;
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::{Action, Move};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const TABLE: &str = include_str!("attack_table.txt");

/// Põe na mão uma peça desta arma sem status nenhum.
fn arm(w: &mut World, slot: usize, sword: SwordId) {
    let mut gear = w.roll_at(Item::Weapon(sword), Rarity::Common, None, reference_level(sword));
    gear.affixes.clear();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(slot, id));
}

fn world(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(data(), class, sword, 1);
    arm(&mut w, 0, sword);
    w.player.facing = Dir8::Right;
    w
}

/// Anota, passo a passo, o que começou e o que feriu. Os alvos ficam no lugar.
struct Log {
    text: String,
    step: u32,
    last: Option<(Move, u32)>,
    home: Vec2,
    spots: Vec<Vec2>,
}

impl Log {
    fn new(w: &World) -> Self {
        Log {
            text: String::new(),
            step: 0,
            last: None,
            home: w.player.pos,
            spots: w.enemies.iter().map(|e| e.pos).collect(),
        }
    }

    fn step(&mut self, w: &mut World, input: Input) {
        self.step += 1;
        let events = w.step(&input);
        for (enemy, at) in w.enemies.iter_mut().zip(&self.spots) {
            enemy.pos = *at;
        }
        if let Action::Attack(a) = &w.player.action {
            let new = self.last.is_none_or(|(mv, t)| mv != a.mv || a.t < t);
            if new {
                // Quem avança a cada golpe acabaria passando do alvo.
                w.player.pos = self.home;
                write!(self.text, " [{:?} {}@{}]", a.mv, a.total, self.step).unwrap();
            }
            self.last = Some((a.mv, a.t));
        } else {
            self.last = None;
        }
        for event in events {
            let amount = match event {
                Event::Hit { amount, crit, .. } => format!("{amount}{}", if crit { "!" } else { "" }),
                Event::Echo { amount, echo, .. } => format!("{amount}{echo:?}"),
                _ => continue,
            };
            write!(self.text, " {}:{amount}", self.step).unwrap();
        }
    }

    fn run(&mut self, w: &mut World, input: Input, steps: u32) {
        for _ in 0..steps {
            self.step(w, input);
        }
    }

    /// Solta as mãos até o golpe sair da preparação.
    fn until_cut(&mut self, w: &mut World) {
        for _ in 0..80 {
            let windup = matches!(&w.player.action, Action::Attack(a)
                if a.phase() == laminas_core::player::Phase::Windup);
            if !windup {
                break;
            }
            self.step(w, NONE);
        }
    }
}

fn target(w: &mut World) {
    dummy(w, vec2(16.0, 0.0));
}

fn weapon_lines(sword: SwordId, out: &mut String) {
    let line = |name: &str, log: Log, out: &mut String| {
        writeln!(out, "{sword:?} {name}:{}", log.text).unwrap();
    };
    let start = || {
        let mut w = world(ClassId::Ronin, sword);
        target(&mut w);
        let log = Log::new(&w);
        (w, log)
    };

    let (mut w, mut log) = start();
    log.run(&mut w, LIGHT, 150);
    line("leves", log, out);

    let (mut w, mut log) = start();
    log.step(&mut w, HEAVY);
    log.run(&mut w, NONE, 200);
    line("pesado", log, out);

    let (mut w, mut log) = start();
    log.run(&mut w, HEAVY, 36);
    log.run(&mut w, NONE, 200);
    line("carregado", log, out);

    for lights in [1, 2] {
        let (mut w, mut log) = start();
        log.step(&mut w, LIGHT);
        for _ in 1..lights {
            log.until_cut(&mut w);
            log.step(&mut w, LIGHT);
            while matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Light(1)) {
                log.step(&mut w, NONE);
            }
        }
        log.until_cut(&mut w);
        log.step(&mut w, HEAVY);
        log.run(&mut w, NONE, 200);
        line(&format!("combo{lights}"), log, out);
    }

    let (mut w, mut log) = start();
    w.enemies[0].state = EnemyState::Stunned { left: 100_000 };
    log.step(&mut w, HEAVY);
    log.run(&mut w, NONE, 200);
    line("final", log, out);

    let other = if sword == SwordId::VentoRaso { SwordId::Agulha } else { SwordId::VentoRaso };
    let mut w = world(ClassId::Ronin, other);
    arm(&mut w, 1, sword);
    target(&mut w);
    let mut log = Log::new(&w);
    log.step(&mut w, LIGHT);
    while !matches!(&w.player.action, Action::Attack(a)
        if a.phase() == laminas_core::player::Phase::Recovery)
        && log.step < 60
    {
        log.step(&mut w, NONE);
    }
    log.step(&mut w, SWAP);
    log.run(&mut w, NONE, 200);
    line("troca", log, out);

    let mut w = world(ClassId::Ronin, sword);
    if w.data.sword(sword).kind == SwordKind::Katana {
        striking_skeleton(&mut w, 1.0, 4);
        w.enemies[0].hp = 100_000.0;
        w.enemies[0].posture = 100_000.0;
        let mut log = Log::new(&w);
        log.run(&mut w, GUARD, 1);
        log.run(&mut w, NONE, 90);
        line("contra", log, out);
    }
}

fn skill_line(skill: SkillId, effect: Option<ModId>, form: Option<ModId>, out: &mut String) {
    let class = skill.class().unwrap_or(ClassId::Ronin);
    let sword = skill.sword().unwrap_or(match class {
        ClassId::Ronin => SwordId::VentoRaso,
        ClassId::Knight => SwordId::QuebraMuro,
        ClassId::Berserker => SwordId::QuebraMuro,
        ClassId::Assassin => SwordId::DuasIrmas,
        ClassId::Archer => SwordId::FimDeTarde,
        ClassId::Mage => SwordId::VelaDeOsso,
        ClassId::Monk => SwordId::MaosVazias,
    });
    let mut w = world(class, sword);
    equip_skill(&mut w, skill);
    for id in [form, effect].into_iter().flatten() {
        w.player.loadout.mods.push(id);
        assert!(w.fit(0, id), "{id:?} em {skill:?}");
    }
    mana_for(&mut w, 1);
    if skill == SkillId::Roseira {
        striking_skeleton(&mut w, 1.0, 12);
        w.enemies[0].hp = 100_000.0;
        w.enemies[0].posture = 100_000.0;
    } else {
        dummy(&mut w, vec2(16.0, 0.0));
        dummy(&mut w, vec2(64.0, 4.0));
    }
    let mut log = Log::new(&w);
    log.run(&mut w, SKILL, 36);
    log.run(&mut w, NONE, 400);
    writeln!(out, "{skill:?} {form:?} {effect:?}:{}", log.text).unwrap();
}

fn table() -> String {
    let mut out = String::new();
    for sword in SwordId::ALL {
        weapon_lines(sword, &mut out);
    }
    for skill in SkillId::ALL {
        skill_line(skill, None, None, &mut out);
    }
    for (skill, effect) in [
        (SkillId::Roda, ModId::Brasa),
        (SkillId::Risco, ModId::Sangria),
        (SkillId::Badalada, ModId::Peconha),
        (SkillId::BolaDeFogo, ModId::Brasa),
        (SkillId::CemPunhos, ModId::Peconha),
        (SkillId::MareRubra, ModId::Sangria),
    ] {
        skill_line(skill, Some(effect), None, &mut out);
    }
    for (skill, form) in [
        (SkillId::Kunai, ModId::Leque),
        (SkillId::Risco, ModId::Retorno),
        (SkillId::Roda, ModId::Pavio),
    ] {
        skill_line(skill, None, Some(form), &mut out);
    }
    out
}

#[test]
fn without_a_new_stat_every_damage_and_frame_is_the_same_as_before() {
    let now = table();
    if std::env::var_os("REGRAVAR_TABELA").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/attack_table.txt");
        std::fs::write(path, &now).unwrap();
        return;
    }
    for (line, (now, before)) in now.lines().zip(TABLE.lines()).enumerate() {
        assert_eq!(now, before, "linha {line}");
    }
    assert_eq!(now.lines().count(), TABLE.lines().count());
}
