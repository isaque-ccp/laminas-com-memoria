//! Disparos, marcas no chão e golpes das classes viajantes.
use std::f32::consts::{FRAC_PI_2, TAU};

use laminas_core::data::SwordId;
use laminas_core::field::{Wave, WaveKind};
use laminas_core::lands::Realm;
use laminas_core::math::Vec2 as Pos;
use laminas_core::modifier::ModId;
use laminas_core::player::{Action, AttackState, Move, Phase, Player};
use laminas_core::ranged::Flight;
use laminas_core::skill::{FIST_REACH, SkillId, TIDE_HALF};
use macroquad::prelude::*;

use crate::aura::{self, NIGHT, VIOLET, tinted};
use crate::hud::{GOLD, ORANGE, SKY};
use crate::sprites::{Look, Sheet, Sprites};

fn point(pos: Pos) -> Vec2 {
    vec2(pos.x, pos.y)
}

fn fade(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

fn shot(sprites: &Sprites, frame: u32, at: Vec2, turn: f32, scale: f32, tint: Color) {
    let look = Look { turn, scale, tint, ..Look::default() };
    sprites.draw(Sheet::Shots, frame, (at.x - 16.0, at.y - 16.0), look);
}

pub fn realm_color(realm: Option<Realm>, base: Color) -> Color {
    match realm {
        Some(Realm::Forge) => ORANGE,
        Some(Realm::Blood) => aura::CRIMSON,
        Some(Realm::Venom) => aura::VENOM,
        None => base,
    }
}

pub fn hidden(player: &Player) -> bool {
    matches!(&player.action, Action::Attack(a)
        if a.mv == Move::Skill(SkillId::PassoSombrio) && a.phase() == Phase::Windup)
}

pub fn cast(player: &Player) -> Option<ModId> {
    match &player.action {
        Action::Attack(a) => a.cast.effect(),
        _ => None,
    }
}

pub fn wave(sprites: &Sprites, w: &Wave, player: &Player, clock: u32) {
    let at = point(w.pos) - vec2(0.0, 5.0);
    let dir = if w.returning() {
        point(player.pos - w.pos).normalize_or_zero()
    } else {
        point(w.dir)
    };
    let angle = dir.y.atan2(dir.x);
    let tint = tinted(realm_color(w.shot_realm(), WHITE), w.effect());
    let (frame, scale, base) = match w.kind {
        WaveKind::Kunai => (8, 0.85, SKY),
        WaveKind::Arrow => (u32::from(w.strong_arrow()), 1.0, GOLD),
        WaveKind::Orb if w.fireball() => (9 + clock / 3 % 4, 1.0, ORANGE),
        WaveKind::Orb => {
            if let Some(Flight::Orbit { center, .. }) = w.flight() {
                let r = (w.pos - center).length();
                draw_circle_lines(center.x, center.y - 5.0, r, 1.0, fade(tint, 0.45));
            }
            (if w.flight() == Some(Flight::Blast) { 3 } else { 2 }, 1.0, VIOLET)
        }
        WaveKind::Gust => {
            let color = tinted(SKY, w.effect());
            for side in [-1.0, 1.0] {
                let tip = at + dir.perp() * TIDE_HALF * side - dir * 6.0;
                let mid = at + dir.perp() * TIDE_HALF * 0.55 * side + dir * 3.0;
                draw_line(mid.x, mid.y, tip.x, tip.y, 2.0, fade(color, 0.8));
            }
            shot(sprites, 17 + clock / 3 % 4, at, angle, 1.55, tint);
            return;
        }
        _ => return,
    };
    let color = tinted(realm_color(w.shot_realm(), base), w.effect());
    for i in 1..=5 {
        let p = at - dir * (i as f32 * 3.5);
        let r = if w.fireball() { 5.0 } else { 2.5 };
        draw_circle(p.x, p.y, r * (1.0 - i as f32 / 6.0), fade(color, 0.75));
    }
    shot(sprites, frame, at, angle, scale, tint);
}

pub fn equipment(sprites: &Sprites, player: &Player, hand: Vec2, clock: u32) {
    let Some(id @ (SwordId::FimDeTarde | SwordId::VelaDeOsso)) = player.sword() else { return };
    let dir = point(player.facing.vec());
    let at = point(player.pos) - vec2(0.0, 8.0);
    let tint = realm_color(player.realm_of(id), WHITE);
    if player.barrier() {
        let color = realm_color(player.realm_of(id), SKY);
        let arc = |i: i32| at + dir.rotate(Vec2::from_angle(i as f32 * 0.18)) * 18.0;
        for i in -6..6 {
            let (a, b) = (arc(i), arc(i + 1));
            draw_triangle(at, a, b, fade(color, 0.14));
            draw_line(a.x, a.y, b.x, b.y, 3.0, fade(color, 0.65));
            draw_line(a.x, a.y, b.x, b.y, 1.0, WHITE);
        }
    }
    if id == SwordId::VelaDeOsso {
        for i in 0..player.soul.candles {
            let t = clock as f32 * 0.07 + f32::from(i) * TAU / 3.0;
            let p = at + vec2(14.0 * t.cos(), 4.0 * t.sin() - 14.0);
            shot(sprites, 2, p, t, 0.45, tint);
        }
    }
    let Some(draw) = player.draw() else { return };
    if id == SwordId::FimDeTarde {
        let nock = hand - dir * (2.0 + draw * 6.0);
        for sign in [-1.0, 1.0] {
            let tip = hand + dir.perp() * (7.0 * sign) - dir * 2.0;
            draw_line(tip.x, tip.y, nock.x, nock.y, 2.0, NIGHT);
            draw_line(tip.x, tip.y, nock.x, nock.y, 1.0, GOLD);
        }
        draw_circle(nock.x, nock.y, 1.0 + 1.5 * draw, WHITE);
        let head = hand + dir * 15.0;
        draw_line(hand.x, hand.y, head.x, head.y, 1.4, fade(GOLD, draw));
    } else {
        shot(sprites, 3, hand + dir * 27.0, clock as f32 * 0.08, 0.25 + draw * 0.7, tint);
    }
}

pub fn ice(sprites: &Sprites, pos: Pos, left: u32) {
    let stage = (left / 4).min(3);
    shot(sprites, 13 + stage, point(pos) - vec2(0.0, 9.0), 0.0, 1.0,
        fade(WHITE, 0.45 + stage as f32 * 0.13));
}

pub fn kick(player: &Player, cut: f32) {
    let dir = point(player.facing.vec());
    let foot = point(player.pos) - vec2(0.0, 3.0);
    let t = (cut / 1.7).min(1.0);
    let tip = foot + dir * (9.0 + 11.0 * (t * std::f32::consts::PI).sin());
    for i in -1_i32..=1 {
        let end = tip + dir.perp() * (i as f32 * 4.0);
        let from = end - dir * (11.0 - i.abs() as f32 * 4.0);
        draw_line(from.x, from.y, end.x, end.y, 2.5, fade(NIGHT, 1.0 - t));
        draw_line(from.x, from.y, end.x, end.y, 1.2, fade(GOLD, 1.0 - t));
    }
    draw_circle_lines(tip.x, tip.y, 2.0 + t * 7.0, 1.5, fade(WHITE, 1.0 - t));
}

pub fn fists(sprites: &Sprites, player: &Player, attack: &AttackState) {
    if attack.phase() != Phase::Active { return }
    let (punch, age) = attack.fist_step();
    let side = if punch.is_multiple_of(2) { 1.0 } else { -1.0 };
    let dir = point(player.facing.vec());
    let p = point(player.pos) + dir * (FIST_REACH * 0.65) + dir.perp() * side * 4.0;
    let tint = tinted(WHITE, attack.cast.effect());
    shot(sprites, 21 + age.min(3), p - vec2(0.0, 7.0), dir.y.atan2(dir.x), 0.92, tint);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flash {
    Smoke(Color),
    Rain(f32, Color),
    Arrows(f32, Color),
    Blast(f32, Color),
    Finish(SwordId, Color),
}

impl Flash {
    pub fn life(self) -> u32 {
        match self {
            Self::Smoke(_) => 16,
            Self::Rain(..) => 70,
            Self::Arrows(..) => 12,
            Self::Blast(..) | Self::Finish(..) => 22,
        }
    }

    pub fn draw(self, sprites: &Sprites, pos: Pos, age: u32) {
        let at = point(pos);
        let t = age as f32 / self.life() as f32;
        let alpha = 1.0 - t;
        match self {
            Self::Smoke(color) => {
                for i in 0..10 {
                    let p = at + Vec2::from_angle(i as f32 * 2.4) * (4.0 + 9.0 * t)
                        - vec2(0.0, 6.0 + 9.0 * t);
                    draw_circle(p.x, p.y, 5.0 * alpha, fade(NIGHT, alpha * 0.8));
                    draw_circle(p.x, p.y, 2.0 * alpha, fade(color, alpha));
                }
            }
            Self::Rain(r, color) => {
                draw_circle(at.x, at.y, r, fade(color, 0.10));
                draw_circle_lines(at.x, at.y, r, 1.2, fade(color, 0.85));
                for i in 0..8 {
                    let d = Vec2::from_angle(i as f32 * TAU / 8.0 + t);
                    let (a, b) = (at + d * (r - 4.0), at + d * r);
                    draw_line(a.x, a.y, b.x, b.y, 1.5, WHITE);
                }
            }
            Self::Arrows(r, color) => {
                for i in 0..7 {
                    let target = at + Vec2::from_angle(i as f32 * 2.4) * r * (i as f32 / 8.0).sqrt();
                    let fall = (t * 1.6 - (i % 3) as f32 * 0.15).clamp(0.0, 1.0);
                    let p = target - vec2(0.0, 7.0 + (1.0 - fall) * 46.0);
                    shot(sprites, 0, p, FRAC_PI_2, 0.7, fade(color, (alpha * 4.0).min(1.0)));
                }
            }
            Self::Blast(r, color) => {
                draw_circle_lines(at.x, at.y, r, 1.5, fade(color, alpha));
                let spread = r * (1.0 - alpha.powi(4));
                draw_circle_lines(at.x, at.y, spread, 3.0, fade(color, alpha));
                for i in 0..16 {
                    let p = at + Vec2::from_angle(i as f32 * 2.4) * spread * (0.6 + (i % 4) as f32 * 0.13);
                    draw_circle(p.x, p.y, 4.0 * alpha, fade(color, alpha));
                    draw_circle(p.x, p.y, 1.5 * alpha, fade(WHITE, alpha));
                }
            }
            Self::Finish(id, color) => {
                let center = at - vec2(0.0, 7.0);
                for i in 0..3 {
                    let a = i as f32 * TAU / 3.0 + t * 2.0;
                    let bow = id == SwordId::FimDeTarde;
                    let p = center + Vec2::from_angle(a) * (9.0 + t * 24.0);
                    shot(sprites, if bow { 1 } else { 3 }, p, a, 0.9, fade(color, alpha));
                }
            }
        }
    }
}

pub fn blast_source(w: &Wave) -> Option<(Pos, bool, Color)> {
    if w.fireball() {
        Some((w.pos, true, tinted(ORANGE, w.effect())))
    } else if w.flight() == Some(Flight::Blast) {
        Some((w.pos, false, realm_color(w.shot_realm(), VIOLET)))
    } else {
        None
    }
}
