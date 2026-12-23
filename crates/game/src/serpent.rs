//! Murasaki na tela: o corpo anel por anel, a cabeça, os avisos dos golpes dela e o verde do chão.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use laminas_core::boss::{Boss, BossMove};
use laminas_core::data::EnemyKind;
use laminas_core::enemy::{Enemy, EnemyState, coil_size};
use laminas_core::math::{Vec2 as Pos, ticks};
use laminas_core::murasaki::SKIN_SIZE;
use laminas_core::venom::PUDDLE_S;
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::aura::{NIGHT, VENOM, VIOLET, danger, lane};
use crate::hud::{DARK, GOLD, PAPER};
use crate::sprites::{Look, Sheet, Sprites};

/// Quadros da folha `serpent.png`.
pub const LOTUS: u32 = 0;
pub const LOTUS_CUT: u32 = 2;
const HOLE: u32 = 3;
const PUDDLE: u32 = 4;
const LIVING: u32 = 8;
/// O raio da poça desenhada, em pixels do mundo.
const PUDDLE_ART: f32 = 13.5;
/// Linhas da folha `murasaki.png`, com 16 direções cada.
const TURNS: u32 = 16;
const CALM: u32 = 0;
const TONGUE: u32 = 1;
pub const OPEN: u32 = 2;
pub const BITE: u32 = 3;
const SPIT: u32 = 4;
pub const STUNNED: u32 = 5;
/// Quanto o corpo e a cabeça ficam acima do chão.
const LIFT: f32 = 3.0;
pub const HEAD_LIFT: f32 = 6.0;

/// As cores do corpo, de fora para dentro: contorno, ventre, sombra, base e luz, e as marcas.
pub struct Skin {
    rim: Color,
    belly: [Color; 2],
    dark: Color,
    base: Color,
    light: Color,
    mark: Color,
    eye: Color,
}

const fn rgb(hex: u32) -> Color {
    Color::new(
        (hex >> 16 & 255) as f32 / 255.0,
        (hex >> 8 & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
        1.0,
    )
}

pub const LIVE: Skin = Skin {
    rim: rgb(0x1b1430),
    belly: [rgb(0x1f7a3f), rgb(0x4fc24a)],
    dark: rgb(0x4b2a86),
    base: rgb(0x7646bd),
    light: rgb(0xa678e2),
    mark: rgb(0x2c1a52),
    eye: rgb(0x9cf05a),
};
/// Depois da troca de pele, o roxo fica mais vivo.
pub const FRESH: Skin = Skin {
    belly: [rgb(0x2b9a4a), rgb(0x8fe85a)],
    dark: rgb(0x5a2aa0),
    base: rgb(0x9150e0),
    light: rgb(0xc39aff),
    mark: rgb(0x33155f),
    eye: rgb(0xe8ffb0),
    ..LIVE
};
pub const OLD: Skin = Skin {
    rim: rgb(0x3a3350),
    belly: [rgb(0x7d7f86), rgb(0xa9aebf)],
    dark: rgb(0x8d86a4),
    base: rgb(0xb8b0c8),
    light: rgb(0xe4def0),
    mark: rgb(0x8078a0),
    eye: rgb(0xcfc8dc),
};

fn faded(color: Color, a: f32) -> Color {
    Color { a, ..color }
}

fn mixed(a: Color, b: Color, t: f32) -> Color {
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), a.a)
}

fn at(p: Pos) -> Vec2 {
    vec2(p.x, p.y)
}

/// Um tubo que passa pelos pontos, do rabo para a cabeça. Quem está mais perto da cabeça cobre o
/// resto, e o contorno só aparece onde uma volta passa por cima da outra.
pub fn tube(points: &[(Vec2, f32)], skin: &Skin, white: f32) {
    let tint = |c: Color| mixed(c, WHITE, white);
    // Um ponto a mais entre dois anéis deixa a borda lisa.
    let mut line: Vec<(Vec2, f32)> = Vec::with_capacity(points.len() * 2);
    for pair in points.windows(2) {
        line.push(pair[0]);
        line.push(((pair[0].0 + pair[1].0) / 2.0, (pair[0].1 + pair[1].1) / 2.0));
    }
    line.extend(points.last());
    for (p, r) in &line {
        draw_ellipse(
            p.x,
            p.y + r * 0.55,
            r * 1.12,
            r * 0.8,
            0.0,
            faded(DARK, 0.30),
        );
    }
    let layers = [
        (0.0, 0.0, 0.0, skin.belly[0]),
        (0.0, 0.9, 0.7, skin.belly[1]),
        (0.0, 2.6, 0.7, skin.dark),
        (-0.4, 3.6, 1.8, skin.base),
    ];
    for i in 0..line.len() {
        let (p, r) = line[i];
        draw_circle(p.x, p.y - LIFT, r + 1.0, skin.rim);
        for (dx, up, less, color) in layers {
            for (q, r) in &line[i.saturating_sub(1)..=i] {
                // Fino, o rabo tem as mesmas faixas, só que mais juntas.
                let up = up * (r / 9.0).min(1.0);
                let size = (r - less).max(0.6);
                draw_circle(q.x + dx, q.y - LIFT - up, size, tint(color));
            }
        }
        for (q, r) in &line[i.saturating_sub(2)..=i] {
            let up = 5.2 * (r / 9.0).min(1.0);
            draw_circle(q.x - 1.0, q.y - LIFT - up, r * 0.42, tint(skin.light));
        }
        // Um losango por anel, no lugar que nenhum outro ponto cobre mais.
        if i >= 4 && i % 2 == 0 {
            let (q, r) = line[i - 3];
            let ahead = (line[i - 2].0 - line[i - 4].0).normalize_or_zero();
            let side = ahead.perp();
            let mid = q - vec2(0.0, LIFT + 3.0 * (r / 9.0).min(1.0));
            let diamond = |long: f32, wide: f32, color: Color| {
                let (a, b) = (ahead * long, side * wide);
                draw_triangle(mid + a, mid + b, mid - b, color);
                draw_triangle(mid - a, mid + b, mid - b, color);
            };
            diamond(r * 0.62, r * 0.58, tint(skin.mark));
            diamond(r * 0.34, r * 0.30, tint(skin.eye));
        }
    }
}

/// Se o corpo dela aparece: some depois de entrar inteiro no buraco.
fn hidden(boss: &Boss, body: &Enemy) -> bool {
    body.submerged && boss.part != 1
}

fn her(world: &World) -> Option<(&Boss, &Enemy)> {
    let boss = world.boss.as_ref()?;
    let body = world.enemies.iter().find(|e| e.kind == boss.kind)?;
    (boss.kind == EnemyKind::Murasaki).then_some((boss, body))
}

/// O verde do chão: as poças e o que sobe das paredes do trono.
pub fn green(world: &World, view: Rect, clock: u32, sprites: &Sprites) {
    let room = world.map.room_of(EnemyKind::Murasaki);
    if let (Some((a, b)), true) = (room, world.venom.tide > 0.0) {
        rise((at(a), at(b)), world.venom.tide, view, clock, sprites);
    }
    for (n, puddle) in world.venom.puddles.iter().enumerate() {
        let age = ticks(PUDDLE_S) - puddle.left.min(ticks(PUDDLE_S));
        let grow = ((age as f32 + 3.0) / 14.0).min(1.0);
        let look = Look {
            scale: puddle.radius / PUDDLE_ART * grow,
            tint: faded(WHITE, (puddle.left as f32 / 70.0).min(1.0) * 0.92),
            ..Look::default()
        };
        let frame = PUDDLE + (clock / 11 + n as u32) % 4;
        let corner = (puddle.pos.x - 16.0, puddle.pos.y - 16.0);
        sprites.draw(Sheet::Serpent, frame, corner, look);
    }
}

fn rise((a, b): (Vec2, Vec2), tide: f32, view: Rect, clock: u32, sprites: &Sprites) {
    const CELL: f32 = 16.0;
    let inner = Rect::new(
        a.x + tide,
        a.y + tide,
        b.x - a.x - tide * 2.0,
        b.y - a.y - tide * 2.0,
    );
    let bands = [
        Rect::new(a.x, a.y, b.x - a.x, tide),
        Rect::new(a.x, inner.bottom(), b.x - a.x, tide),
        Rect::new(a.x, inner.y, tide, inner.h),
        Rect::new(inner.right(), inner.y, tide, inner.h),
    ];
    for band in bands {
        let Some(seen) = band.intersect(view) else {
            continue;
        };
        let mut y = (seen.y / CELL).floor() * CELL;
        while y < seen.bottom() {
            let mut x = (seen.x / CELL).floor() * CELL;
            while x < seen.right() {
                if let Some(part) = Rect::new(x, y, CELL, CELL).intersect(seen) {
                    sprites.tile(Sheet::Venom, clock / 9 % 8, part, faded(WHITE, 0.86));
                }
                x += CELL;
            }
            y += CELL;
        }
    }
    // A borda ondula e brilha, para se ver onde o chão ainda é seguro.
    let edge = [
        (vec2(inner.x, inner.y), vec2(inner.right(), inner.y)),
        (
            vec2(inner.right(), inner.y),
            vec2(inner.right(), inner.bottom()),
        ),
        (
            vec2(inner.right(), inner.bottom()),
            vec2(inner.x, inner.bottom()),
        ),
        (vec2(inner.x, inner.bottom()), vec2(inner.x, inner.y)),
    ];
    for (from, to) in edge {
        let steps = ((to - from).length() / 7.0).max(1.0) as u32;
        for k in 0..=steps {
            let p = from.lerp(to, k as f32 / steps as f32);
            if !view.contains(p) {
                continue;
            }
            let wave = (k as f32 * 0.9 + clock as f32 / 14.0).sin();
            draw_circle(p.x, p.y, 4.6 + wave, rgb(0x1f7a3f));
            draw_circle(p.x, p.y, 3.6 + wave, rgb(0x5cc84a));
            draw_circle(p.x - 0.8, p.y - 1.0, 1.4 + wave * 0.4, rgb(0xd8ff8a));
        }
    }
}

/// Um buraco no chão, que se fecha aos poucos.
pub fn hole(pos: Pos, alpha: f32, sprites: &Sprites) {
    let look = Look {
        scale: 1.15,
        tint: faded(WHITE, alpha),
        ..Look::default()
    };
    sprites.draw(Sheet::Serpent, HOLE, (pos.x - 16.0, pos.y - 16.0), look);
}

/// Onde o golpe dela vai cair. O roxo com borda clara machuca.
pub fn warnings(world: &World, clock: u32) {
    let Some((boss, body)) = her(world) else {
        return;
    };
    let EnemyState::Windup { left } = body.state else {
        return;
    };
    let def = &world.data.murasaki;
    let phase = usize::from(boss.phase) - 1;
    let grown = |seconds: f32| 1.0 - (left as f32 / ticks(seconds) as f32).min(1.0);
    match (boss.move_, boss.part) {
        (BossMove::Bite, _) => {
            // Com a mira presa, a faixa fica mais forte.
            let locked = left <= ticks(def.bite_lock_s);
            let half = world.data.enemy(body.kind).size + 2.0;
            let long = def.bite_lunge + half;
            let grown = grown(def.bite_windup_s[phase]);
            lane(body.pos, body.dir, (long, half), grown, clock);
            let (from, ahead) = (at(body.pos), at(body.dir));
            let side = ahead.perp() * (half + 1.5);
            for edge in [side, -side] {
                let (a, b) = (from + edge, from + edge + ahead * long);
                draw_line(a.x, a.y, b.x, b.y, 1.0, WHITE);
            }
            if locked {
                let (a, b) = (from + ahead * long + side, from + ahead * long - side);
                draw_line(a.x, a.y, b.x, b.y, 2.0, WHITE);
            }
        }
        (BossMove::Tail, _) => {
            let from = body.coils.len() - def.tail_coils;
            let reach = Boss::tail_reach(&world.data) + 7.0;
            let middle = boss.aim.y.atan2(boss.aim.x);
            fan(
                at(body.coils[from]),
                middle,
                (reach, FRAC_PI_2),
                grown(def.tail_windup_s),
                clock,
            );
        }
        (BossMove::Breath, _) => {
            let middle = boss.aim.y.atan2(boss.aim.x);
            let half = def.breath_turn / 2.0 + def.breath_half;
            let grown = grown(def.breath_windup_s);
            fan(at(body.pos), middle, (def.breath_reach, half), grown, clock);
            // Uma seta clara mostra de que lado o sopro começa.
            let first = boss.breath_at(def, 0.0);
            let (from, ahead) = (at(body.pos), at(first));
            let tip = from + ahead * def.breath_reach;
            draw_line(from.x, from.y, tip.x, tip.y, 2.5, faded(VENOM, 0.9));
        }
        (BossMove::Coil, 0) => {
            // Quem ficar dentro deste círculo quando o corpo fechar, fica preso.
            let grown = grown(def.ring_s);
            danger(body.mark, def.ring_radius - 7.0, grown, clock, VIOLET);
        }
        (BossMove::Coil, _) => {
            danger(
                body.mark,
                def.ring_radius - 7.0,
                grown(def.hold_s),
                clock,
                VIOLET,
            );
        }
        (BossMove::Burrow, 2) => {
            cracks(at(body.mark), grown(def.burrow_rise_s));
            danger(
                body.mark,
                def.burrow_radius,
                grown(def.burrow_rise_s),
                clock,
                VIOLET,
            );
        }
        _ => {}
    }
}

/// O sopro: nuvens que saem da boca e se abrem até o fim do alcance.
pub fn breath(world: &World, clock: u32) {
    let Some((boss, body)) = her(world) else {
        return;
    };
    let blows = matches!(body.state, EnemyState::Strike { .. });
    if boss.move_ != BossMove::Breath || !blows {
        return;
    }
    let def = &world.data.murasaki;
    let (hub, ahead) = (at(body.pos), at(body.dir));
    for k in 0..64_u32 {
        // Cada nuvem sai em um momento e para um lado que não se repetem em fila.
        let run = (clock as f32 * 0.045 + k as f32 * 0.618_034).fract();
        let spread = ((k as f32 * 0.754_878).fract() * 2.0 - 1.0) * def.breath_half;
        let way = Vec2::from_angle(spread).rotate(ahead);
        let p = hub + way * (10.0 + run * (def.breath_reach - 10.0));
        let size = 1.5 + run * 7.5 + (k % 3) as f32;
        let alpha = (1.0 - run * 0.75) * 0.75;
        let color = match k % 4 {
            0 => VIOLET,
            1 => WHITE,
            _ => VENOM,
        };
        draw_circle(p.x, p.y, size + 1.0, faded(NIGHT, alpha * 0.35));
        draw_circle(
            p.x,
            p.y,
            size,
            faded(color, alpha * if k % 4 == 1 { 0.4 } else { 0.8 }),
        );
    }
}

/// O leque que um golpe varre, com `half` radianos para cada lado do meio.
fn fan(hub: Vec2, middle: f32, (reach, half): (f32, f32), grown: f32, clock: u32) {
    const PARTS: u32 = 18;
    let pulse = if (clock / 5).is_multiple_of(2) {
        0.38
    } else {
        0.24
    };
    let point = |k: u32, far: f32| {
        let turn = middle - half + 2.0 * half * k as f32 / PARTS as f32;
        hub + Vec2::from_angle(turn) * far
    };
    for k in 0..PARTS {
        draw_triangle(
            hub,
            point(k, reach),
            point(k + 1, reach),
            faded(NIGHT, 0.40),
        );
        let far = reach * grown;
        draw_triangle(hub, point(k, far), point(k + 1, far), faded(VIOLET, pulse));
    }
    for (more, wide, color) in [(1.0, 1.5, WHITE), (0.0, 1.0, VIOLET)] {
        let mut last = hub;
        for k in 0..=PARTS {
            let next = point(k, reach + more);
            draw_line(last.x, last.y, next.x, next.y, wide, color);
            last = next;
        }
        draw_line(last.x, last.y, hub.x, hub.y, wide, color);
    }
}

/// A terra racha onde ela vai sair.
fn cracks(mid: Vec2, grown: f32) {
    for k in 0..9 {
        let turn = k as f32 * TAU / 9.0 + 0.3;
        let mut from = mid + Vec2::from_angle(turn) * 3.0;
        for step in 0..4 {
            let bend = ((k * 7 + step * 3) as f32).sin() * 0.7;
            let to = from + Vec2::from_angle(turn + bend) * 8.0 * grown;
            draw_line(from.x, from.y, to.x, to.y, 2.5, DARK);
            draw_line(from.x, from.y, to.x, to.y, 1.0, VENOM);
            from = to;
        }
    }
}

/// O corpo e a pele antiga, colados no chão, embaixo de quem anda.
pub fn body(world: &World, struck: bool, clock: u32) {
    if let Some(boss) = world.boss.as_ref().filter(|b| !b.skin.is_empty()) {
        let old: Vec<(Vec2, f32)> = boss
            .skin
            .iter()
            .rev()
            .map(|p| (at(*p), SKIN_SIZE))
            .collect();
        tube(&old, &OLD, 0.0);
    }
    for foe in world
        .enemies
        .iter()
        .filter(|e| e.kind == EnemyKind::Murasaki)
    {
        let boss = world.boss.as_ref().filter(|b| b.kind == foe.kind);
        if boss.is_some_and(|b| hidden(b, foe)) {
            continue;
        }
        let count = foe.coils.len();
        // Os anéis que já entraram no buraco não aparecem.
        let gone = |p: &Pos| foe.submerged && (*p - foe.mark).length() < 9.0;
        let mut points: Vec<(Vec2, f32)> = (0..count)
            .rev()
            .filter(|n| !gone(&foe.coils[*n]))
            .map(|n| (at(foe.coils[n]), coil_size(n, count) * 1.12))
            .collect();
        if !foe.submerged {
            points.push((at(foe.pos), 9.5));
        }
        if points.len() < 3 {
            continue;
        }
        let shedding = boss.is_some_and(|b| b.move_ == BossMove::Shed);
        let pale = match (struck, shedding) {
            (true, _) => 0.45,
            (_, true) => 0.35 + (clock as f32 / 3.0).sin() * 0.3,
            _ => 0.0,
        };
        let fresh = boss.is_some_and(|b| b.phase > 1 && b.move_ != BossMove::Shed);
        tube(&points, if fresh { &FRESH } else { &LIVE }, pale);
        rattle(boss, foe, clock);
        if let Some(n) = foe.weak {
            weak(
                at(foe.coils[n]),
                foe.loosened,
                world.data.murasaki.ring_hits,
                clock,
            );
        }
    }
}

/// O guizo na ponta do rabo, que treme antes da rabada.
pub fn rattle(boss: Option<&Boss>, foe: &Enemy, clock: u32) {
    let [.., before, last] = foe.coils[..] else {
        return;
    };
    // Logo depois de sair do chão, o rabo ainda está no buraco.
    if foe.submerged || (last - before).length() < 2.0 {
        return;
    }
    let warns = boss.is_some_and(|b| b.move_ == BossMove::Tail) && foe.attacking();
    let shake = if warns {
        (clock as f32 * 2.3).sin() * 1.6
    } else {
        0.0
    };
    let way = at(last - before).normalize_or_zero();
    let from = at(last) + way.perp() * shake - vec2(0.0, LIFT);
    if warns {
        draw_circle(from.x, from.y, 11.0, faded(VIOLET, 0.35));
        draw_circle_lines(from.x, from.y, 11.0, 1.0, WHITE);
    }
    for (k, size) in [3.8, 3.2, 2.5].into_iter().enumerate() {
        let p = from + way * (2.0 + k as f32 * 3.6);
        draw_circle(p.x, p.y, size + 1.0, LIVE.rim);
        draw_circle(p.x, p.y, size, rgb(0xb8a690));
        draw_circle(p.x - 0.4, p.y - 0.8, size * 0.7, rgb(0xfdf6df));
    }
}

/// O trecho do cerco que cede, com quantos acertos faltam.
fn weak(mid: Vec2, hits: u8, most: u8, clock: u32) {
    let beat = (clock as f32 / 5.0).sin();
    let mid = mid - vec2(0.0, LIFT + 1.0);
    draw_circle(mid.x, mid.y, 13.0 + beat * 1.5, faded(GOLD, 0.35));
    draw_circle(mid.x, mid.y, 8.0, faded(GOLD, 0.75));
    draw_circle(mid.x - 1.0, mid.y - 1.5, 4.5, faded(PAPER, 0.9));
    draw_circle_lines(mid.x, mid.y, 13.0 + beat * 1.5, 1.5, WHITE);
    for k in 0..most {
        let x = mid.x + (f32::from(k) - f32::from(most - 1) / 2.0) * 7.0;
        let y = mid.y - 20.0;
        draw_circle(x, y, 3.0, DARK);
        let color = if k < hits { rgb(0x5a5a70) } else { GOLD };
        draw_circle(x, y, 2.1, color);
    }
}

/// O quadro de uma cara virada para `dir`.
pub fn facing(face: u32, dir: Pos) -> u32 {
    let turn = dir.y.atan2(dir.x) / TAU * TURNS as f32;
    face * TURNS + turn.round().rem_euclid(TURNS as f32) as u32 % TURNS
}

/// A cabeça, virada para onde ela olha.
pub fn head(world: &World, foe: &Enemy, white: bool, clock: u32, sprites: &Sprites) {
    if foe.submerged {
        return;
    }
    let boss = world.boss.as_ref().filter(|b| b.kind == foe.kind);
    let (doing, part) = boss.map_or((BossMove::Rest, 0), |b| (b.move_, b.part));
    let warns = matches!(foe.state, EnemyState::Windup { .. });
    let strikes = matches!(foe.state, EnemyState::Strike { .. });
    let face = match doing {
        _ if foe.stunned() => STUNNED,
        BossMove::Bite if warns => OPEN,
        BossMove::Bite if strikes || part == 1 => BITE,
        BossMove::Spit | BossMove::Breath if warns || strikes => SPIT,
        BossMove::Burrow if strikes => BITE,
        _ if clock % 96 < 16 => TONGUE,
        _ => CALM,
    };
    // De perto, quem luta atrás dela continua visível.
    let gap = foe.pos - world.player.pos;
    let hides = gap.x.abs() < 20.0 && (0.0..26.0).contains(&gap.y);
    let mut lift = HEAD_LIFT;
    if let (BossMove::Burrow, EnemyState::Strike { left }) = (doing, foe.state) {
        // Sai do chão de uma vez e desce.
        let t = left as f32 / ticks(world.data.murasaki.burrow_s) as f32;
        lift += (t * PI).sin() * 16.0;
    }
    let shake = if warns && doing != BossMove::Coil {
        (clock as f32 * 1.7).sin() * 0.6
    } else {
        0.0
    };
    let look = Look {
        white,
        tint: faded(WHITE, if hides { 0.6 } else { 1.0 }),
        ..Look::default()
    };
    let corner = (foe.pos.x - 28.0 + shake, foe.pos.y - 28.0 - lift);
    sprites.draw(Sheet::Murasaki, facing(face, foe.dir), corner, look);
}

/// O globo que voa da boca dela até a marca no chão. `flown` vai de 0 a 1.
pub fn glob(from: Pos, to: Pos, flown: f32) {
    let high = (flown * PI).sin() * 34.0;
    let p = at(from).lerp(at(to), flown) - vec2(0.0, high + 8.0 * (1.0 - flown));
    for k in 1..4 {
        let back = (flown - k as f32 * 0.05).max(0.0);
        let q = at(from).lerp(at(to), back) - vec2(0.0, (back * PI).sin() * 34.0);
        draw_circle(q.x, q.y, 3.4 - k as f32 * 0.7, faded(VENOM, 0.6));
    }
    draw_circle(p.x, p.y, 5.4, rgb(0x0f3a2c));
    draw_circle(p.x, p.y, 4.4, rgb(0x4fc24a));
    draw_circle(p.x - 1.0, p.y - 1.2, 2.2, rgb(0xe8ffb0));
}

/// A Presa viva, que ondula para onde caça.
pub fn living(pos: Pos, dir: Pos, clock: u32, sprites: &Sprites) {
    let turn = dir.y.atan2(dir.x);
    for k in 1..4 {
        let p = at(pos) - at(dir) * (12.0 + k as f32 * 6.0);
        draw_circle(p.x, p.y - 5.0, 2.6 - k as f32 * 0.6, faded(VENOM, 0.5));
    }
    let look = Look {
        turn,
        flip_y: turn.cos() < 0.0,
        scale: 1.1,
        ..Look::default()
    };
    let corner = (pos.x - 16.0, pos.y - 21.0);
    sprites.draw(Sheet::Serpent, LIVING + clock / 4 % 4, corner, look);
}
