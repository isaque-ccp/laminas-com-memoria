use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;

use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::map::TILE;
use laminas_core::math::{Dir8, Vec2 as Pos};
use laminas_core::player::{Action, AttackState, Move, Phase, Player, on_glint};
use macroquad::prelude::*;

use crate::camera::{VIEW_H, VIEW_W, fit};
use crate::session::{Fx, FxKind, Session};
use crate::sprites::{Look, Sheet, Sprites};

const DARK: Color = Color::new(0.10, 0.08, 0.14, 1.0);
const LIFE: Color = Color::new(0.85, 0.26, 0.31, 1.0);
const BREATH: Color = Color::new(0.66, 0.88, 0.54, 1.0);
const EMPTY: Color = Color::new(0.24, 0.24, 0.34, 1.0);
const CRIT: Color = Color::new(1.0, 0.85, 0.35, 1.0);

const DUST_FRAME: u32 = 3;
const GLINT_FRAME: (u32, u32) = (5, 0);
const SHADOW_FRAME: (u32, u32) = (6, 0);
const SLASH_SIZE: f32 = 48.0;

/// Desenha o jogo em 320×180 e amplia para a janela.
pub struct Screen {
    sprites: Sprites,
    target: RenderTarget,
}

impl Screen {
    pub fn new(sprites: Sprites) -> Self {
        let target = render_target(VIEW_W as u32, VIEW_H as u32);
        target.texture.set_filter(FilterMode::Nearest);
        Screen { sprites, target }
    }

    pub fn draw(&self, session: &Session) {
        let view = Rect::new(0.0, 0.0, VIEW_W, VIEW_H);
        set_camera(&Camera2D {
            render_target: Some(self.target.clone()),
            ..Camera2D::from_display_rect(view)
        });
        clear_background(DARK);
        self.floor(session);
        self.bodies(session);
        for fx in &session.fx {
            self.effect(fx);
        }
        self.bars(&session.world.player);
        set_default_camera();
    }

    /// Amplia a imagem para a janela, com faixas escuras se sobrar espaço.
    pub fn show(&self) {
        clear_background(BLACK);
        let (scale, x, y) = fit(
            screen_width() * screen_dpi_scale(),
            screen_height() * screen_dpi_scale(),
        );
        let points = 1.0 / screen_dpi_scale();
        let params = DrawTextureParams {
            dest_size: Some(vec2(VIEW_W, VIEW_H) * scale * points),
            flip_y: true,
            ..Default::default()
        };
        draw_texture_ex(&self.target.texture, x * points, y * points, WHITE, params);
    }

    pub fn save(&self, path: &Path) {
        self.target
            .texture
            .get_texture_data()
            .export_png(&path.to_string_lossy());
    }

    fn sprite(&self, sheet: Sheet, frame: (u32, u32), x: f32, y: f32, look: Look) {
        self.sprites.draw(sheet, 16.0, frame, (x, y), look);
    }

    fn floor(&self, session: &Session) {
        let map = &session.world.map;
        for y in 0..map.h as i32 {
            for x in 0..map.w as i32 {
                let col = if map.solid(x, y) {
                    // O muro mostra a frente quando há chão logo abaixo.
                    if map.solid(x, y + 1) { 4 } else { 5 }
                } else {
                    match scatter(x, y) % 24 {
                        0..=4 => 1,
                        5..=8 => 2,
                        9 => 3,
                        _ => 0,
                    }
                };
                self.sprite(
                    Sheet::Tiles,
                    (col, 0),
                    x as f32 * TILE,
                    y as f32 * TILE,
                    Look::default(),
                );
            }
        }
    }

    /// Jogador e inimigos, de cima para baixo na tela.
    fn bodies(&self, session: &Session) {
        let world = &session.world;
        for pos in world
            .enemies
            .iter()
            .map(|e| e.pos)
            .chain([world.player.pos])
        {
            self.sprite(
                Sheet::Fx,
                SHADOW_FRAME,
                pos.x - 8.0,
                pos.y - 4.0,
                Look::default(),
            );
        }
        let mut enemies: Vec<&Enemy> = world.enemies.iter().collect();
        enemies.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        let behind = enemies.partition_point(|e| e.pos.y <= world.player.pos.y);
        for enemy in &enemies[..behind] {
            self.enemy(session, enemy);
        }
        self.player(session);
        for enemy in &enemies[behind..] {
            self.enemy(session, enemy);
        }
        for enemy in &enemies {
            self.enemy_signs(session, enemy);
        }
    }

    fn enemy(&self, session: &Session, enemy: &Enemy) {
        let frame = match enemy.state {
            EnemyState::Windup { .. } => 2,
            EnemyState::Strike { .. } => 3,
            _ => session.clock / 14 % 2,
        };
        let look = Look {
            flip_x: enemy.dir.x > 0.0,
            white: session.flash.contains_key(&enemy.id),
            ..Look::default()
        };
        self.sprite(
            Sheet::Slime,
            (frame, 0),
            enemy.pos.x - 8.0,
            enemy.pos.y - 12.0,
            look,
        );
    }

    fn enemy_signs(&self, session: &Session, enemy: &Enemy) {
        let (x, y) = (enemy.pos.x, enemy.pos.y);
        if matches!(enemy.state, EnemyState::Windup { .. }) {
            self.sprite(Sheet::Fx, (0, 0), x - 8.0, y - 25.0, Look::default());
        }
        let max = session.world.data.enemy(enemy.kind).hp;
        if enemy.hp < max {
            bar(
                x.round() - 8.0,
                y.round() + 5.0,
                16.0,
                3.0,
                enemy.hp / max,
                LIFE,
            );
        }
    }

    fn player(&self, session: &Session) {
        let player = &session.world.player;
        let (row, flip_x) = view_of(player.facing);
        let (x, y) = (player.pos.x - 8.0, player.pos.y - 12.0);
        let mut look = Look {
            flip_x,
            ..Look::default()
        };
        let col = match &player.action {
            Action::Free if player.walking => 1 + session.clock / 7 % 4,
            Action::Free => 0,
            Action::Charge { .. } => 5,
            Action::Guard { .. } | Action::Thorns { .. } => 7,
            Action::Attack(a) if a.phase() == Phase::Windup => 5,
            Action::Attack(_) => 6,
            Action::Dodge { t, .. } => {
                let turn = (t / 4) as f32 * FRAC_PI_2;
                look.turn = if flip_x { -turn } else { turn };
                8
            }
            Action::Hurt { t } => {
                look.white = *t < 4;
                9
            }
            Action::Dead => {
                look.turn = FRAC_PI_2;
                9
            }
        };
        // Pisca enquanto está protegido depois de um golpe.
        let blinking = player.alive()
            && player.recently_hurt()
            && !matches!(player.action, Action::Hurt { .. });
        if blinking && (session.clock / 4).is_multiple_of(2) {
            return;
        }
        let sword = sword_angle(player);
        let sword_behind = row == 2 || sword.is_none();
        if let (Some(angle), true) = (sword, sword_behind) {
            self.sword(player, angle);
        }
        self.sprite(Sheet::Player, (col, row), x, y, look);
        if let (Some(angle), false) = (sword, sword_behind) {
            self.sword(player, angle);
        }
        if let Action::Attack(attack) = &player.action {
            self.slash(player, attack);
        }
        if let Action::Charge { t } = player.action
            && on_glint(t)
        {
            let tip = hand(player) + Vec2::from_angle(sword.unwrap_or(0.0)) * 15.0;
            self.sprite(
                Sheet::Fx,
                GLINT_FRAME,
                tip.x - 8.0,
                tip.y - 8.0,
                Look::default(),
            );
        }
    }

    /// A espada gira em volta da mão, que fica no cabo.
    fn sword(&self, player: &Player, angle: f32) {
        let center = hand(player) + Vec2::from_angle(angle) * 6.0;
        let look = Look {
            turn: angle,
            ..Look::default()
        };
        self.sprite(Sheet::Swords, (0, 0), center.x - 8.0, center.y - 8.0, look);
    }

    fn slash(&self, player: &Player, attack: &AttackState) {
        let done = attack.t as f32 / attack.total as f32;
        let frame = match done {
            d if d <= 0.3 => return,
            d if d <= 0.4 => 0,
            d if d <= 0.55 => 1,
            d if d <= 0.7 => 2,
            d if d <= 0.8 => 3,
            _ => return,
        };
        let look = Look {
            turn: angle_of(player.facing),
            flip_y: attack.mv == Move::Light(2),
            tint: if attack.crit { CRIT } else { WHITE },
            ..Look::default()
        };
        let corner = (
            player.pos.x - SLASH_SIZE / 2.0,
            player.pos.y - 3.0 - SLASH_SIZE / 2.0,
        );
        self.sprites
            .draw(Sheet::Slash, SLASH_SIZE, (frame, 0), corner, look);
    }

    fn effect(&self, fx: &Fx) {
        let half = fx.age * 2 / fx.kind.life();
        let (x, y) = (fx.pos.x - 8.0, fx.pos.y - 8.0);
        match fx.kind {
            FxKind::Spark => self.sprite(Sheet::Fx, (1 + half, 0), x, y - 4.0, Look::default()),
            FxKind::Dust => self.sprite(Sheet::Fx, (DUST_FRAME + half, 0), x, y, Look::default()),
            FxKind::Number { amount, crit } => {
                let rise = (fx.age as f32 * 0.6).min(10.0);
                self.number(
                    amount,
                    fx.pos.x,
                    fx.pos.y - 18.0 - rise,
                    if crit { CRIT } else { WHITE },
                );
            }
        }
    }

    fn number(&self, amount: i32, center_x: f32, y: f32, tint: Color) {
        let text = amount.to_string();
        let left = center_x - text.len() as f32 * 2.0;
        for (i, digit) in text.bytes().enumerate() {
            let frame = (u32::from(digit - b'0'), 0);
            self.sprite(
                Sheet::Digits,
                frame,
                left + i as f32 * 4.0,
                y,
                Look {
                    tint,
                    ..Look::default()
                },
            );
        }
    }

    fn bars(&self, player: &Player) {
        bar(6.0, 3.0, 82.0, 6.0, player.hp / player.max_hp, LIFE);
        bar(
            6.0,
            10.0,
            62.0,
            4.0,
            player.stamina / player.max_stamina,
            BREATH,
        );
    }
}

/// Número fixo por bloco, para espalhar grama e flores sem formar desenho.
fn scatter(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^ (n >> 13)
}

/// Barra com contorno de um pixel.
fn bar(x: f32, y: f32, w: f32, h: f32, filled: f32, color: Color) {
    draw_rectangle(x, y, w, h, DARK);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, h - 2.0, EMPTY);
    let inner = ((w - 2.0) * filled.clamp(0.0, 1.0)).ceil();
    draw_rectangle(x + 1.0, y + 1.0, inner, h - 2.0, color);
}

/// Linha da folha do jogador e se ela é espelhada.
fn view_of(facing: Dir8) -> (u32, bool) {
    match facing {
        Dir8::Down => (0, false),
        Dir8::Right | Dir8::DownRight | Dir8::UpRight => (1, false),
        Dir8::Left | Dir8::DownLeft | Dir8::UpLeft => (1, true),
        Dir8::Up => (2, false),
    }
}

fn angle_of(facing: Dir8) -> f32 {
    let Pos { x, y } = facing.vec();
    y.atan2(x)
}

fn hand(player: &Player) -> Vec2 {
    let dir = player.facing.vec();
    vec2(player.pos.x + dir.x * 4.0, player.pos.y - 2.0 + dir.y * 3.0)
}

/// Para onde a espada aponta, ou `None` se ela não aparece.
fn sword_angle(player: &Player) -> Option<f32> {
    let facing = angle_of(player.facing);
    // De um lado ao outro do corpo; o segundo golpe do combo volta pelo caminho contrário.
    let (from, to) = (-0.65 * PI, 0.45 * PI);
    match &player.action {
        Action::Attack(a) => {
            let swing = ((a.t as f32 / a.total as f32 - 0.25) / 0.3).clamp(0.0, 1.0);
            let angle = from + (to - from) * swing;
            Some(
                facing
                    + if a.mv == Move::Light(2) {
                        -angle
                    } else {
                        angle
                    },
            )
        }
        Action::Charge { .. } => Some(facing + from),
        Action::Guard { .. } | Action::Thorns { .. } => Some(facing - 0.4 * PI),
        Action::Free => Some(match view_of(player.facing) {
            (1, true) => 0.75 * PI,
            (2, _) => -0.25 * PI,
            _ => 0.25 * PI,
        }),
        Action::Dodge { .. } | Action::Hurt { .. } | Action::Dead => None,
    }
}
