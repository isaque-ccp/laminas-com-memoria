//! A queda de cada chefe: uma cena curta, só de imagem e som. As regras já entregaram tudo antes.

use std::f32::consts::{PI, TAU};

use laminas_core::boss::Boss;
use laminas_core::data::EnemyKind;
use laminas_core::enemy::{Enemy, coil_size};
use laminas_core::math::Vec2 as Pos;
use macroquad::prelude::*;

use crate::audio::Sfx;
use crate::aura::{self, VENOM, VIOLET};
use crate::hud::{GOLD, LIFE, ORANGE};
use crate::render::SHADOW_FRAME;
use crate::serpent;
use crate::sprites::{Look, Sheet, Sprites};

/// Passos em que tudo para no golpe que derruba um chefe.
pub const STOP: u32 = 26;
/// Passos em que o corpo aparece todo branco, logo no começo.
const WHITE_OUT: u32 = 3;

/// Bragar cai de joelhos, abaixa a cabeça, queima, e a espada voa até quem o venceu.
const KNEEL: u32 = 50;
const BOW: u32 = 92;
const BURN: u32 = 118;
const FLY: u32 = 194;
const CAUGHT: u32 = 222;
/// Akane sobe, se desfaz em pétalas, e a flor do cabelo cai.
const FLOAT: u32 = 36;
const SCATTER: u32 = 96;
const LET_GO: u32 = 160;
const LANDED: u32 = 216;
/// Murasaki se ergue, desaba, e o corpo murcha do rabo para a cabeça.
const REAR: u32 = 70;
const SLAM: u32 = 86;
const WITHER: u32 = 104;
const HOLLOW: u32 = 204;
/// Passos de cada quadro de um corpo que some, e quantos são.
const FRAME: u32 = 10;
const FRAMES: u32 = 7;

/// Quadros de `bragar_fall.png` e de `akane_fall.png`.
const ASHES: u32 = 10;
const SWORD: u32 = 11;
/// O meio da lâmina fincada, em pixels do mundo dentro do quadro.
const BLADE: Vec2 = Vec2::new(35.0, 58.0);
const FLOWER: u32 = 8;
const FLOWER_DOWN: u32 = 10;

/// Um chefe caindo. Depois do fim, fica o que restou dele até alguém sair dali.
pub struct Farewell {
    pub kind: EnemyKind,
    body: Enemy,
    /// Se Murasaki já tinha trocado de pele.
    fresh: bool,
    pub age: u32,
}

impl Farewell {
    pub fn new(body: Enemy, boss: &Boss) -> Self {
        Farewell {
            kind: body.kind,
            fresh: boss.phase > 1,
            body,
            age: 0,
        }
    }

    pub fn pos(&self) -> Pos {
        self.body.pos
    }

    /// Quantos passos a cena dura.
    pub fn life(&self) -> u32 {
        match self.kind {
            EnemyKind::Murasaki => 250,
            _ => 236,
        }
    }

    pub fn over(&self) -> bool {
        self.age >= self.life()
    }

    /// O som deste passo, e se o chão treme com ele.
    pub fn cue(&self) -> Option<(Sfx, bool)> {
        let burning = |from: u32, every: u32| {
            let t = self.age.checked_sub(from)?;
            (t.is_multiple_of(every)).then_some(t / every)
        };
        Some(match (self.kind, self.age) {
            (EnemyKind::Bragar, 1) => (Sfx::Shatter, true),
            (EnemyKind::Bragar, 26) => (Sfx::Burst, false),
            (EnemyKind::Bragar, KNEEL) => (Sfx::SwingStone, true),
            (EnemyKind::Bragar, BURN) => (Sfx::Rise, false),
            (EnemyKind::Bragar, FLY) => (Sfx::Charge, false),
            (EnemyKind::Bragar, CAUGHT) => (Sfx::Ready, false),
            (EnemyKind::Akane, 1) => (Sfx::SwingBlood, true),
            (EnemyKind::Akane, FLOAT) => (Sfx::Rise, false),
            (EnemyKind::Akane, SCATTER) => (Sfx::Roots, false),
            (EnemyKind::Akane, LANDED) => (Sfx::Ready, false),
            (EnemyKind::Murasaki, 1 | REAR) => (Sfx::Hiss, false),
            (EnemyKind::Murasaki, 34) => (Sfx::Slither, false),
            (EnemyKind::Murasaki, SLAM) => (Sfx::Shatter, true),
            (EnemyKind::Murasaki, HOLLOW) => (Sfx::Burst, true),
            (EnemyKind::Murasaki, WITHER..HOLLOW) if burning(WITHER, 20).is_some() => {
                (Sfx::Venom, false)
            }
            _ => return None,
        })
    }

    /// Quanto a cena tomou a tela, de 0 a 1. Entra e sai devagar.
    pub fn stage(&self) -> f32 {
        let left = self.life().saturating_sub(self.age);
        let t = (self.age as f32 / 26.0).min(left as f32 / 26.0).min(1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Quanto a câmera sai de quem joga, em `from`, para mostrar o chefe sem perder ninguém.
    pub fn pull(&self, from: Pos) -> Vec2 {
        let mut middle = at(self.body.pos) - vec2(0.0, 22.0);
        if let Some(&coil) = self.body.coils.get(self.body.coils.len() / 2) {
            // Comprida, ela aparece melhor entre a cabeça e o meio do corpo.
            middle = at(self.body.pos).lerp(at(coil), 0.5);
        }
        let way = middle - at(from);
        let most = vec2(118.0, 62.0);
        (way * 0.8).clamp(-most, most) * self.stage()
    }

    /// A luz que sai do corpo: raio e cor.
    pub fn light(&self) -> Option<(Pos, f32, Color)> {
        let left = self.life().saturating_sub(self.age) as f32;
        let fade = (left / 40.0).min(1.0);
        let color = match self.kind {
            EnemyKind::Bragar => ORANGE,
            EnemyKind::Akane => aura::PINK,
            _ => VENOM,
        };
        (fade > 0.0).then_some((self.body.pos, 96.0 * fade, color))
    }

    /// O que fica colado no chão, embaixo de quem anda.
    pub fn floor(&self, sprites: &Sprites) {
        if self.kind != EnemyKind::Murasaki {
            // A sombra some junto com o corpo.
            let (gone, wide) = match self.kind {
                EnemyKind::Bragar => (part(self.age, BURN, FLY), 2.6),
                _ => (part(self.age, SCATTER, LET_GO), 1.7 - self.lift() * 0.03),
            };
            let look = Look {
                scale: wide,
                tint: Color {
                    a: 1.0 - gone,
                    ..WHITE
                },
                ..Look::default()
            };
            let corner = (self.body.pos.x - 8.0, self.body.pos.y - 4.5);
            sprites.draw(Sheet::Fx, SHADOW_FRAME, corner, look);
            return;
        }
        if self.age < WITHER {
            serpent::rattle(None, &self.body, self.age);
        }
        let coils = self.coils();
        let front = self.front();
        let mut empty = Vec::new();
        let mut alive = Vec::new();
        for (n, &(p, r)) in coils.iter().enumerate() {
            let away = n as f32 - front;
            if away < 0.0 {
                // A pele vazia murcha em poucos passos.
                let flat = 1.0 - 0.42 * (-away / 2.0).min(1.0);
                empty.push((p, r * flat));
            } else {
                // O que resta de vida se junta logo à frente da parte seca.
                let swell = if front > 0.0 {
                    (3.0 - away).max(0.0) * 0.09
                } else {
                    0.0
                };
                alive.push((p, r * (1.0 + swell)));
            }
        }
        let live = if self.fresh {
            &serpent::FRESH
        } else {
            &serpent::LIVE
        };
        // O ponto da divisa entra nos dois, para o corpo não abrir.
        if let (Some(&(p, r)), false) = (alive.first(), empty.is_empty()) {
            empty.push((p, r * 0.8));
        }
        if !empty.is_empty() {
            serpent::tube(&empty, &serpent::OLD, 0.0);
        }
        if alive.len() > 1 {
            let pale = if self.age < WHITE_OUT { 0.6 } else { 0.0 };
            serpent::tube(&alive, live, pale);
        }
    }

    /// Do rabo para a cabeça, com o corpo se debatendo no começo.
    fn coils(&self) -> Vec<(Vec2, f32)> {
        let count = self.body.coils.len();
        let t = self.age as f32;
        let wild = if self.age < REAR {
            (t / 14.0).min(1.0) * 5.0
        } else {
            (1.0 - (t - REAR as f32) / (SLAM - REAR) as f32).max(0.0) * 5.0
        };
        let mut line: Vec<(Vec2, f32)> = (0..count)
            .rev()
            .map(|n| (at(self.body.coils[n]), coil_size(n, count) * 1.12))
            .collect();
        line.push((at(self.body.pos), 9.5));
        let still = line.clone();
        for (n, (p, _)) in line.iter_mut().enumerate() {
            let (a, b) = (still[n.saturating_sub(1)].0, still[(n + 1).min(count)].0);
            let side = (b - a).normalize_or_zero().perp();
            *p += side * (n as f32 * 0.9 - t * 0.42).sin() * wild;
        }
        line
    }

    /// Até que ponto do corpo, contado do rabo, a pele já secou.
    fn front(&self) -> f32 {
        let t = self.age.saturating_sub(WITHER) as f32 / (HOLLOW - WITHER) as f32;
        t.min(1.0) * (self.body.coils.len() + 2) as f32
    }

    /// O chefe em pé, ou o que sobrou dele.
    pub fn stand(&self, player: Pos, sprites: &Sprites) {
        match self.kind {
            EnemyKind::Bragar => self.smith(player, sprites),
            EnemyKind::Akane => self.lady(sprites),
            _ => self.head(sprites),
        }
    }

    fn look(&self) -> Look {
        Look {
            flip_x: self.body.dir.x > 0.0,
            white: self.age < WHITE_OUT,
            ..Look::default()
        }
    }

    fn smith(&self, player: Pos, sprites: &Sprites) {
        let t = self.age;
        // Quem cai no meio de um salto termina de descer.
        let high = self.body.height().unwrap_or(0.0) * 46.0 * (1.0 - t as f32 / 12.0).max(0.0);
        let shake = match t {
            0..KNEEL => (t as f32 * 2.1).sin() * 0.9,
            BURN..FLY => (t as f32 * 1.7).sin() * 0.4,
            _ => 0.0,
        };
        let corner = (
            self.body.pos.x - 48.0 + shake,
            self.body.pos.y + 4.0 - 73.0 - high,
        );
        let frame = match t {
            0..KNEEL => 0,
            KNEEL..BOW => 1,
            BOW..BURN => 2,
            _ => (3 + (t - BURN) / FRAME).min(ASHES),
        };
        sprites.draw(Sheet::BragarFall, frame, corner, self.look());
        if (BURN..FLY).contains(&t) {
            sprites.draw(Sheet::BragarFall, SWORD, corner, self.look());
        }
        if (FLY..CAUGHT).contains(&t) {
            let k = part(t, FLY, CAUGHT);
            let p = self.thrown(player, k * k);
            let look = Look {
                turn: k * TAU,
                scale: 1.0 - k * 0.45,
                pivot: Some(p),
                ..Look::default()
            };
            // O meio da lâmina fica no ponto do voo.
            let blade = vec2(BLADE.x - 48.0, BLADE.y - 48.0) * look.scale;
            let corner = p - vec2(48.0, 48.0) - blade;
            sprites.draw(Sheet::BragarFall, SWORD, corner.into(), look);
        }
    }

    /// Onde está a espada de Bragar no voo, de 0 a 1.
    fn thrown(&self, player: Pos, k: f32) -> Vec2 {
        let side = if self.body.dir.x > 0.0 { -1.0 } else { 1.0 };
        let from = at(self.body.pos) + vec2((BLADE.x - 48.0) * side, 4.0 - 73.0 + BLADE.y);
        let to = at(player) - vec2(0.0, 8.0);
        from.lerp(to, k) - vec2(0.0, (k * PI).sin() * 34.0)
    }

    fn lady(&self, sprites: &Sprites) {
        let t = self.age;
        let feet = vec2(self.body.pos.x - 32.0, self.body.pos.y + 4.0 - 44.0);
        if t < FLOAT {
            // O mesmo quadro da atordoada: de joelhos, de olhos fechados.
            let shake = (t as f32 * 2.3).sin() * 0.7 * (1.0 - t as f32 / FLOAT as f32);
            sprites.draw(Sheet::Akane, 15, (feet.x + shake, feet.y), self.look());
            return;
        }
        let high = self.lift();
        if t < SCATTER + FRAME * FRAMES {
            let frame = if t < SCATTER {
                0
            } else {
                1 + (t - SCATTER) / FRAME
            };
            sprites.draw(
                Sheet::AkaneFall,
                frame,
                (feet.x, feet.y - high),
                self.look(),
            );
        }
        if t >= LANDED {
            sprites.draw(Sheet::AkaneFall, FLOWER_DOWN, feet.into(), self.look());
        } else if t >= LET_GO {
            let p = self.flower();
            let tilt = (t - LET_GO) / 12 % 2;
            // A flor está no meio do quadro.
            sprites.draw(
                Sheet::AkaneFall,
                FLOWER + tilt,
                (p.x - 32.0, p.y - 24.0),
                self.look(),
            );
        }
    }

    /// Quanto Akane está acima do chão.
    fn lift(&self) -> f32 {
        let k = part(self.age, FLOAT, FLOAT + 54);
        k * (2.0 - k) * 17.0 + (self.age as f32 / 17.0).sin() * 1.4 * k
    }

    fn flower(&self) -> Vec2 {
        let k = part(self.age, LET_GO, LANDED);
        let side = if self.body.dir.x > 0.0 { -5.0 } else { 5.0 };
        let from = at(self.body.pos) + vec2(side, -29.0 - self.lift());
        let sway = (k * TAU * 1.25).sin() * 9.0 * (1.0 - k);
        from.lerp(at(self.body.pos) + vec2(0.0, 1.0), k) + vec2(sway, 0.0)
    }

    fn head(&self, sprites: &Sprites) {
        let t = self.age;
        if t >= HOLLOW + 22 {
            return;
        }
        let (mut high, mut shake) = (serpent::HEAD_LIFT, Vec2::ZERO);
        let face = match t {
            0..REAR => {
                let f = t as f32;
                shake = vec2((f * 0.55).sin() * 4.0, (f * 0.8).cos() * 2.5);
                [serpent::BITE, serpent::OPEN][(t / 9 % 2) as usize]
            }
            REAR..SLAM => {
                high += (part(t, REAR, SLAM) * PI).sin() * 30.0;
                serpent::BITE
            }
            _ => serpent::STUNNED,
        };
        let mut look = self.look();
        look.flip_x = false;
        if t >= HOLLOW {
            // Sobra um clarão que encolhe.
            let k = part(t, HOLLOW, HOLLOW + 22);
            look.white = true;
            look.scale = 1.0 - k * 0.5;
            look.tint = Color {
                a: 1.0 - k,
                ..VENOM
            };
        } else if t >= SLAM {
            // A cor deixa a cabeça aos poucos.
            let k = part(t, WITHER, HOLLOW);
            look.tint = Color::new(1.0 - k * 0.25, 1.0 - k * 0.15, 1.0 - k * 0.3, 1.0);
        }
        let corner = (
            self.body.pos.x - 28.0 + shake.x,
            self.body.pos.y - 28.0 - high + shake.y,
        );
        let frame = serpent::facing(face, self.body.dir);
        sprites.draw(Sheet::Murasaki, frame, corner, look);
    }

    /// Brasas, pétalas e gotas de veneno, por cima da luz do lugar.
    pub fn sparks(&self, player: Pos, sprites: &Sprites) {
        if self.over() {
            return;
        }
        match self.kind {
            EnemyKind::Bragar => self.embers(player),
            EnemyKind::Akane => self.petals(sprites),
            _ => self.motes(),
        }
    }

    fn embers(&self, player: Pos) {
        let base = at(self.body.pos);
        // Fogo escapando pelas frestas da armadura, e depois o corpo todo.
        for (n, age, luck) in born(self.age, 4..BURN + 76, 2, 46) {
            let burning = n * 2 > BURN - 4;
            let body = part(n * 2, BURN - 4, BURN + 66);
            let y = if burning {
                -44.0 + body * 40.0
            } else {
                -12.0 - luck[1] * 30.0
            };
            let wide = if burning { 30.0 } else { 24.0 };
            let k = age as f32 / 46.0;
            let p = base
                + vec2(
                    (luck[0] - 0.5) * wide + (k * 5.0 + luck[1] * TAU).sin() * 5.0,
                    y - k * (26.0 + luck[2] * 26.0),
                );
            spark(
                p,
                (1.0 - k) * (1.1 + luck[2] * 1.3),
                if n % 3 == 0 { GOLD } else { ORANGE },
            );
        }
        if (KNEEL..KNEEL + 18).contains(&self.age) {
            ring(base, part(self.age, KNEEL, KNEEL + 18), 34.0, ORANGE);
        }
        if (FLY..CAUGHT).contains(&self.age) {
            let k = part(self.age, FLY, CAUGHT);
            for step in 2..9 {
                let back = (k - step as f32 * 0.035).max(0.0);
                let p = self.thrown(player, back * back);
                spark(p, 2.4 - step as f32 * 0.24, GOLD);
            }
        } else if self.age >= CAUGHT {
            ring(at(player), part(self.age, CAUGHT, self.life()), 26.0, GOLD);
        }
    }

    fn petals(&self, sprites: &Sprites) {
        let base = at(self.body.pos);
        // Gotas que pingam enquanto ela ainda está de joelhos.
        for (_, age, luck) in born(self.age, 2..FLOAT + 40, 4, 20) {
            let k = age as f32 / 20.0;
            let p = base
                + vec2(
                    (luck[0] - 0.5) * 24.0,
                    -26.0 + luck[1] * 10.0 + k * k * 24.0,
                );
            draw_circle(p.x, p.y, 1.5 * (1.0 - k * 0.5), LIFE);
        }
        for (n, age, luck) in born(self.age, FLOAT..SCATTER + 70, 2, 62) {
            let k = age as f32 / 62.0;
            let loose = part(FLOAT + n * 2, SCATTER, SCATTER + 66);
            let up = if loose > 0.0 {
                loose * 34.0
            } else {
                luck[1] * 30.0
            };
            // Giram em volta dela enquanto sobem.
            let turn = luck[0] * TAU + k * 4.2;
            let far = 7.0 + k * (22.0 + luck[2] * 20.0);
            let p = base
                + vec2(
                    turn.cos() * far,
                    turn.sin() * far * 0.42 - 4.0 - up - self.lift() - k * 26.0,
                );
            let look = Look {
                turn: turn * 2.0,
                scale: 0.55 + luck[2] * 0.35,
                tint: Color::new(1.0, 0.45 + luck[1] * 0.35, 0.55, (1.0 - k) * 2.0),
                ..Look::default()
            };
            sprites.draw(Sheet::Souls, aura::PETAL, (p.x - 8.0, p.y - 8.0), look);
        }
        if self.age >= LANDED {
            let k = part(self.age, LANDED, self.life());
            ring(base, k, 30.0, aura::PINK);
        }
    }

    fn motes(&self) {
        let coils = self.coils();
        if (SLAM..SLAM + 20).contains(&self.age) {
            ring(
                at(self.body.pos),
                part(self.age, SLAM, SLAM + 20),
                46.0,
                VIOLET,
            );
        }
        // Cada anel solta o veneno que guardava quando seca.
        let each = (HOLLOW - WITHER) as f32 / (self.body.coils.len() + 2) as f32;
        for (n, (p, r)) in coils.iter().enumerate() {
            let burst = WITHER + (n as f32 * each) as u32;
            let Some(age) = self.age.checked_sub(burst) else {
                continue;
            };
            if age < 12 {
                let k = age as f32 / 12.0;
                ring(*p, k, r * 2.0, VENOM);
            }
            for k in 0..5 {
                let luck = chance(n as u32 * 11 + k);
                let life = 34.0 + luck[2] * 26.0;
                let t = age as f32 / life;
                if t < 1.0 {
                    let turn = luck[0] * TAU;
                    let out = vec2(turn.cos(), turn.sin() * 0.5) * (4.0 + t * 15.0 * luck[1]);
                    let up = vec2(0.0, 4.0 + t * (18.0 + luck[2] * 22.0));
                    spark(*p + out - up, (1.0 - t) * (1.3 + luck[1] * 1.5), VENOM);
                }
            }
        }
        if self.age >= HOLLOW {
            let k = part(self.age, HOLLOW, HOLLOW + 26);
            ring(at(self.body.pos), k, 40.0, VENOM);
        }
    }
}

fn at(p: Pos) -> Vec2 {
    vec2(p.x, p.y)
}

/// Quanto do trecho entre dois passos já foi, de 0 a 1.
fn part(age: u32, from: u32, to: u32) -> f32 {
    (age.saturating_sub(from) as f32 / (to - from) as f32).min(1.0)
}

/// Três números fixos entre 0 e 1 para cada fagulha.
fn chance(n: u32) -> [f32; 3] {
    [12.9898, 78.233, 37.719].map(|k: f32| {
        ((n as f32 + 1.0) * k)
            .sin()
            .mul_add(4375.85, 0.0)
            .rem_euclid(1.0)
    })
}

/// As fagulhas vivas agora: número, idade e sorte. Nasce uma a cada `every` passos.
fn born(
    now: u32,
    when: std::ops::Range<u32>,
    every: u32,
    life: u32,
) -> impl Iterator<Item = (u32, u32, [f32; 3])> {
    let count = (when.end - when.start) / every;
    (0..count).filter_map(move |n| {
        let age = now.checked_sub(when.start + n * every)?;
        (age < life).then(|| (n, age, chance(n)))
    })
}

fn spark(p: Vec2, size: f32, color: Color) {
    if size <= 0.0 {
        return;
    }
    draw_circle(p.x, p.y, size * 2.2, Color { a: 0.22, ..color });
    draw_circle(p.x, p.y, size, color);
    draw_circle(p.x, p.y, size * 0.45, WHITE);
}

fn ring(p: Vec2, k: f32, radius: f32, color: Color) {
    if k < 1.0 {
        let wide = 0.5 + 2.5 * (1.0 - k);
        draw_circle_lines(
            p.x,
            p.y,
            4.0 + radius * k * (2.0 - k),
            wide,
            Color {
                a: 1.0 - k,
                ..color
            },
        );
    }
}
