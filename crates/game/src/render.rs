use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;

use laminas_core::boss::BossMove;
use laminas_core::data::{EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::map::{Marker, TILE, Tile};
use laminas_core::math::{Dir8, Vec2 as Pos};
use laminas_core::player::{Action, AttackState, Move, Phase, Player, on_glint};
use laminas_core::technique::{TREMOR_RADIUS, TechniqueId};
use macroquad::prelude::*;

use crate::app::App;
use crate::camera::{VIEW_H, VIEW_W, corner, fit};
use crate::font::Font;
use crate::hud::{self, DARK, GOLD, LIFE, PAPER, SKY, bar};
use crate::menus;
use crate::screens::Screen;
use crate::session::{Fx, FxKind, Session};
use crate::sprites::{Look, Sheet, Sprites};

const DUST_FRAME: u32 = 3;
const GLINT_FRAME: (u32, u32) = (5, 0);
const SHADOW_FRAME: (u32, u32) = (6, 0);
const GRASS: Color = Color::new(93.0 / 255.0, 138.0 / 255.0, 72.0 / 255.0, 1.0);
const SLASH_SIZE: f32 = 48.0;
/// Alcance para o qual o rastro do corte foi desenhado.
const SLASH_REACH: f32 = 24.0;

/// Desenha o jogo em 320×180 e amplia para a janela.
pub struct Canvas {
    sprites: Sprites,
    font: Font,
    target: RenderTarget,
}

/// Tudo que fica de pé no mundo e pode passar na frente de outra coisa.
enum Body<'a> {
    Tree(i32, i32),
    Object { sheet: Sheet, frame: u32, at: Pos },
    Enemy(&'a Enemy),
    Player,
}

impl Canvas {
    pub fn new(sprites: Sprites, font: Font) -> Self {
        let target = render_target(VIEW_W as u32, VIEW_H as u32);
        target.texture.set_filter(FilterMode::Nearest);
        Canvas {
            sprites,
            font,
            target,
        }
    }

    pub fn draw(&self, app: &App) {
        let over_world = matches!(
            app.screen,
            Screen::Playing | Screen::Dialog(_) | Screen::Paused | Screen::Victory
        );
        if let (Some(session), true) = (&app.session, over_world) {
            let world = &session.world;
            let size = (world.map.w as f32 * TILE, world.map.h as f32 * TILE);
            let (mut x, mut y) = corner((world.player.pos.x, world.player.pos.y), size);
            if app.settings.shake && session.shake > 0 && app.screen.runs_world() {
                let strength = (session.shake as f32 / 5.0).clamp(1.0, 3.0);
                x += (session.clock as f32 * 2.1).sin().signum() * strength;
                y += (session.clock as f32 * 1.3).cos().signum() * strength / 2.0;
            }
            self.look_at(x.round(), y.round());
            clear_background(DARK);
            self.ground(session, x, y);
            self.bodies(session, x, y);
            for fx in &session.fx {
                self.effect(fx);
            }
            self.look_at(0.0, 0.0);
            hud::draw(session, &self.font, &self.sprites, &app.texts);
        } else {
            self.look_at(0.0, 0.0);
            clear_background(DARK);
        }
        menus::draw(app, &self.font, &self.sprites);
        set_default_camera();
    }

    fn look_at(&self, x: f32, y: f32) {
        set_camera(&Camera2D {
            render_target: Some(self.target.clone()),
            ..Camera2D::from_display_rect(Rect::new(x, y, VIEW_W, VIEW_H))
        });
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

    /// O chão, as paredes e a água que aparecem na tela.
    fn ground(&self, session: &Session, left: f32, top: f32) {
        let map = &session.world.map;
        let (x0, y0) = ((left / TILE) as i32 - 1, (top / TILE) as i32 - 1);
        for y in y0.max(0)..(y0 + 14).min(map.h as i32) {
            for x in x0.max(0)..(x0 + 23).min(map.w as i32) {
                let at = |sheet, col| {
                    let (px, py) = (x as f32 * TILE, y as f32 * TILE);
                    self.sprite(sheet, (col, 0), px, py, Look::default());
                };
                let is = |dx: i32, dy: i32, tile| map.tile(x + dx, y + dy) == tile;
                let pick = scatter(x, y);
                let grass = || {
                    at(
                        Sheet::Tiles,
                        match pick % 24 {
                            0..=4 => 1,
                            5..=8 => 2,
                            9 => 3,
                            _ => 0,
                        },
                    );
                };
                match map.tile(x, y) {
                    Tile::Grass | Tile::Tree => grass(),
                    Tile::Path => {
                        at(Sheet::Terrain, u32::from(pick.is_multiple_of(9)));
                        let sides = [(0, -1), (0, 1), (-1, 0), (1, 0)];
                        for (side, (dx, dy)) in sides.into_iter().enumerate() {
                            if is(dx, dy, Tile::Grass) || is(dx, dy, Tile::Tree) {
                                tufts(x, y, side);
                            }
                        }
                    }
                    Tile::Floor => {
                        let col = match pick % 14 {
                            0 => 3,
                            1 => 4,
                            _ => 2,
                        };
                        at(Sheet::Terrain, col);
                        if is(0, -1, Tile::Wall) {
                            let (px, py) = (x as f32 * TILE, y as f32 * TILE);
                            draw_rectangle(px, py, TILE, 4.0, Color { a: 0.45, ..DARK });
                        }
                    }
                    Tile::Water => {
                        // A água se mexe devagar, em ondas que atravessam o rio.
                        let phase = (session.clock / 40 + pick % 2) % 2;
                        at(Sheet::Terrain, 5 + phase);
                        if y > 0 && !is(0, -1, Tile::Water) && !is(0, -1, Tile::Bridge) {
                            at(Sheet::Terrain, 22);
                        }
                    }
                    Tile::Bridge => at(Sheet::Terrain, 7),
                    Tile::Gate => at(Sheet::Terrain, 8 + u32::from(map.locked())),
                    // O muro mostra a frente quando não há outro muro logo abaixo.
                    Tile::Wall => {
                        at(Sheet::Tiles, if is(0, 1, Tile::Wall) { 5 } else { 4 });
                        // Escuro em cima e uma sombra embaixo separam o muro do piso.
                        let (px, py) = (x as f32 * TILE, y as f32 * TILE);
                        draw_rectangle(px, py, TILE, TILE, Color { a: 0.42, ..DARK });
                    }
                    Tile::Roof => {
                        let side = match (is(-1, 0, Tile::Roof), is(1, 0, Tile::Roof)) {
                            (false, _) => 0,
                            (true, true) => 1,
                            (true, false) => 2,
                        };
                        at(
                            Sheet::Terrain,
                            10 + side + if is(0, -1, Tile::Roof) { 3 } else { 0 },
                        );
                    }
                    Tile::House => at(Sheet::Terrain, 16 + pick % 2),
                    Tile::Door => at(Sheet::Terrain, 18),
                    Tile::Grave => {
                        grass();
                        at(Sheet::Terrain, 19);
                    }
                    Tile::Fence => {
                        grass();
                        let across = is(-1, 0, Tile::Fence) || is(1, 0, Tile::Fence);
                        at(Sheet::Terrain, if across { 20 } else { 21 });
                    }
                }
            }
        }
    }

    /// Árvores, objetos, inimigos e jogador, de cima para baixo na tela.
    fn bodies(&self, session: &Session, left: f32, top: f32) {
        let world = &session.world;
        let near = |p: Pos| {
            (left - 40.0..left + VIEW_W + 40.0).contains(&p.x)
                && (top - 40.0..top + VIEW_H + 40.0).contains(&p.y)
        };
        let mut bodies: Vec<(f32, Body)> = vec![(world.player.pos.y, Body::Player)];
        let (x0, y0) = ((left / TILE) as i32 - 2, (top / TILE) as i32 - 1);
        for y in y0.max(0)..(y0 + 16).min(world.map.h as i32) {
            for x in x0.max(0)..(x0 + 25).min(world.map.w as i32) {
                if world.map.tile(x, y) == Tile::Tree {
                    bodies.push(((y as f32 + 0.8) * TILE, Body::Tree(x, y)));
                }
            }
        }
        for &(marker, at) in world.map.markers() {
            if !near(at) {
                continue;
            }
            let flags = &world.flags;
            let breath = session.clock / 32 % 2;
            let (sheet, frame) = match marker {
                Marker::Smith => (Sheet::People, breath),
                Marker::Villager(n) => (Sheet::People, 2 + u32::from(n) * 2 + breath),
                Marker::Campfire(n) if n == world.last_campfire => {
                    (Sheet::Props, session.clock / 9 % 2)
                }
                Marker::Campfire(_) => (Sheet::Props, 2),
                Marker::Chest(n) => (Sheet::Props, 3 + u32::from(flags.chests[usize::from(n)])),
                Marker::Stone => (Sheet::Props, 5 + u32::from(flags.stone)),
                Marker::Start | Marker::Arena | Marker::Spawn(_) => continue,
            };
            bodies.push((at.y, Body::Object { sheet, frame, at }));
        }
        let enemies = || world.enemies.iter().filter(|e| near(e.pos));
        bodies.extend(enemies().map(|e| (e.pos.y, Body::Enemy(e))));
        bodies.sort_by(|a, b| a.0.total_cmp(&b.0));

        self.warnings(session);
        self.shadow(world.player.pos, 1.0);
        for enemy in enemies() {
            let wide = if enemy.kind == EnemyKind::Bragar {
                2.0
            } else {
                1.0
            };
            self.shadow(enemy.pos, wide);
        }
        for (_, body) in &bodies {
            match body {
                Body::Tree(x, y) => {
                    let col = scatter(*x, *y) % 3;
                    let corner = ((*x as f32 - 0.5) * TILE, (*y as f32 - 1.0) * TILE);
                    self.sprites
                        .draw(Sheet::Trees, 32.0, (col, 0), corner, Look::default());
                }
                Body::Object { sheet, frame, at } => {
                    self.sprite(*sheet, (*frame, 0), at.x - 8.0, at.y - 8.0, Look::default());
                }
                Body::Enemy(enemy) => self.enemy(session, enemy),
                Body::Player => self.player(session),
            }
        }
        for wave in &world.waves {
            let look = Look {
                turn: wave.dir.y.atan2(wave.dir.x),
                tint: SKY,
                ..Look::default()
            };
            let half = SLASH_SIZE / 2.0;
            let at = (
                wave.pos.x - half - wave.dir.x * 14.0,
                wave.pos.y - half - wave.dir.y * 14.0,
            );
            self.sprites
                .draw(Sheet::Slash, SLASH_SIZE, (1, 0), at, look);
        }
        for enemy in enemies() {
            self.enemy_signs(session, enemy);
        }
    }

    fn shadow(&self, at: Pos, scale: f32) {
        let look = Look {
            scale,
            ..Look::default()
        };
        self.sprite(Sheet::Fx, SHADOW_FRAME, at.x - 8.0, at.y - 4.0, look);
    }

    /// Mostra no chão até onde vai o tremor que Bragar prepara.
    fn warnings(&self, session: &Session) {
        let world = &session.world;
        let Some(boss) = &world.boss else { return };
        let bragar = world.enemies.iter().find(|e| e.kind == EnemyKind::Bragar);
        let Some(body) = bragar else { return };
        if let (BossMove::Tremor, EnemyState::Windup { left }) = (boss.move_, body.state) {
            let radius = world.data.boss.tremor_radius;
            let alpha = if left / 5 % 2 == 0 { 0.28 } else { 0.16 };
            draw_circle(body.pos.x, body.pos.y, radius, Color { a: alpha, ..LIFE });
            draw_circle_lines(body.pos.x, body.pos.y, radius, 1.0, LIFE);
        }
    }

    fn enemy(&self, session: &Session, enemy: &Enemy) {
        let step = match enemy.state {
            EnemyState::Chase | EnemyState::Return { .. } => session.clock / 9 % 2,
            _ => session.clock / 24 % 2,
        };
        let (sheet, size) = match enemy.kind {
            EnemyKind::Slime => (Sheet::Slime, 16.0),
            EnemyKind::Wolf => (Sheet::Wolf, 16.0),
            EnemyKind::Skeleton => (Sheet::Skeleton, 16.0),
            EnemyKind::Duelist => (Sheet::Duelist, 16.0),
            EnemyKind::Bragar => (Sheet::Bragar, 32.0),
        };
        // Slime e lobo não defendem; os outros têm um quadro de guarda entre o passo e o preparo.
        let frame = match (enemy.kind, enemy.state) {
            (EnemyKind::Slime | EnemyKind::Wolf, EnemyState::Windup { .. }) => 2,
            (EnemyKind::Slime | EnemyKind::Wolf, EnemyState::Strike { .. }) => 3,
            (EnemyKind::Slime | EnemyKind::Wolf, _) => step,
            (EnemyKind::Bragar, EnemyState::Windup { .. }) => 2,
            (EnemyKind::Bragar, EnemyState::Strike { .. }) => 3,
            (EnemyKind::Bragar, EnemyState::Stunned { .. }) => 5,
            (EnemyKind::Bragar, _) if enemy.guarding => 4,
            (EnemyKind::Bragar, _) => step,
            (_, EnemyState::Windup { .. }) => 3,
            (_, EnemyState::Strike { .. }) => 4,
            _ if enemy.guarding => 2,
            _ => step,
        };
        let look = Look {
            flip_x: enemy.dir.x > 0.0,
            white: session.flash.contains_key(&enemy.id),
            ..Look::default()
        };
        let corner = (enemy.pos.x - size / 2.0, enemy.pos.y + 4.0 - size);
        self.sprites.draw(sheet, size, (frame, 0), corner, look);
    }

    fn enemy_signs(&self, session: &Session, enemy: &Enemy) {
        let (x, y) = (enemy.pos.x.round(), enemy.pos.y.round());
        let boss = enemy.kind == EnemyKind::Bragar;
        let head = y - if boss { 30.0 } else { 14.0 };
        if matches!(enemy.state, EnemyState::Windup { .. }) {
            self.sprite(Sheet::Fx, (0, 0), x - 8.0, head - 11.0, Look::default());
        }
        if enemy.stunned() {
            for i in 0..3 {
                let turn = session.clock as f32 / 9.0 + i as f32 * 2.1;
                let (sx, sy) = (x + turn.cos() * 8.0, head + turn.sin() * 2.5);
                draw_rectangle(sx.round(), sy.round(), 2.0, 2.0, GOLD);
            }
        }
        let def = session.world.data.enemy(enemy.kind);
        if boss {
            return;
        }
        if enemy.hp < def.hp {
            bar(x - 8.0, y + 5.0, 16.0, 3.0, enemy.hp / def.hp, LIFE);
        }
        if enemy.posture < def.posture && !enemy.stunned() {
            bar(
                x - 8.0,
                y + 7.0,
                16.0,
                3.0,
                enemy.posture / def.posture,
                GOLD,
            );
        }
    }

    fn player(&self, session: &Session) {
        let player = &session.world.player;
        let (view, flip_x) = view_of(player.facing);
        let row = player.class as u32 * 3 + view;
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
        if let Action::Attack(attack) = &player.action {
            self.trail(player, attack, (col, row), look);
        }
        if let Action::Thorns { t } = player.action {
            self.thorns(player.pos, t);
        }
        let sword = player.sword().zip(sword_angle(player));
        if let (Some((id, angle)), 2) = (sword, view) {
            self.sword(player, id, angle);
        }
        self.sprite(Sheet::Player, (col, row), x, y, look);
        if let (Some((id, angle)), 0 | 1) = (sword, view) {
            self.sword(player, id, angle);
        }
        if let Action::Attack(attack) = &player.action {
            self.slash(session, attack);
        }
        if let (Action::Charge { t }, Some((_, angle))) = (&player.action, sword)
            && on_glint(*t)
        {
            let tip = hand(player) + Vec2::from_angle(angle) * 15.0;
            let (x, y) = (tip.x - 8.0, tip.y - 8.0);
            self.sprite(Sheet::Fx, GLINT_FRAME, x, y, Look::default());
        }
    }

    /// Vultos deixados por quem avança cortando.
    fn trail(&self, player: &Player, attack: &AttackState, frame: (u32, u32), look: Look) {
        let dashing = matches!(
            attack.mv,
            Move::Technique(TechniqueId::PassoCortante | TechniqueId::Investida)
        ) || (attack.heavy() && attack.kind == SwordKind::Rapier);
        if !dashing || attack.phase() != Phase::Active {
            return;
        }
        let dir = player.facing.vec();
        for i in 1..=3 {
            let ghost = Look {
                tint: Color {
                    a: 0.5 - i as f32 * 0.13,
                    ..SKY
                },
                ..look
            };
            let back = i as f32 * 9.0;
            let x = player.pos.x - 8.0 - dir.x * back;
            let y = player.pos.y - 12.0 - dir.y * back;
            self.sprite(Sheet::Player, frame, x, y, ghost);
        }
    }

    /// Espinhos girando em volta de quem usa a Roseira.
    fn thorns(&self, at: Pos, t: u32) {
        for i in 0..8 {
            let angle = i as f32 * PI / 4.0 + t as f32 / 14.0;
            let away = 13.0 + (t as f32 / 6.0).sin() * 1.5;
            let tip = vec2(at.x, at.y - 3.0) + Vec2::from_angle(angle) * away;
            let color = if i % 2 == 0 { LIFE } else { GOLD };
            draw_rectangle(tip.x.round() - 1.0, tip.y.round() - 1.0, 3.0, 3.0, DARK);
            draw_rectangle(tip.x.round(), tip.y.round(), 2.0, 2.0, color);
        }
    }

    /// A espada gira em volta da mão, que fica no cabo.
    fn sword(&self, player: &Player, id: SwordId, angle: f32) {
        let scale = match id {
            SwordId::QuebraMuro | SwordId::Juramento => 1.4,
            SwordId::LuaPartida => 1.2,
            _ => 1.0,
        };
        // Na estocada, a mão acompanha a ponta.
        let push = match &player.action {
            Action::Attack(a) if a.kind == SwordKind::Rapier => {
                let cut = a.cut();
                if (0.0..=1.4).contains(&cut) {
                    7.0
                } else {
                    -2.0
                }
            }
            _ => 0.0,
        };
        let center = hand(player) + Vec2::from_angle(angle) * (6.0 * scale + push);
        let look = Look {
            turn: angle,
            scale,
            ..Look::default()
        };
        let (x, y) = (center.x - 8.0, center.y - 8.0);
        self.sprite(Sheet::Swords, (0, id as u32), x, y, look);
    }

    /// O rastro do corte ou da estocada.
    fn slash(&self, session: &Session, attack: &AttackState) {
        let player = &session.world.player;
        let cut = attack.cut();
        if !(0.0..1.7).contains(&cut) || cut == 0.0 {
            return;
        }
        let reach = player
            .sword()
            .map_or(SLASH_REACH, |id| session.world.data.sword(id).reach);
        let angle = angle_of(player.facing);
        let mut look = Look {
            turn: angle,
            tint: if attack.crit { GOLD } else { WHITE },
            ..Look::default()
        };
        let (sheet, frame) = match (attack.mv, attack.kind) {
            (Move::Technique(TechniqueId::Tremor | TechniqueId::Roseira), _) => return,
            (Move::Technique(TechniqueId::MilPontos), _) => {
                if cut > 1.0 {
                    return;
                }
                // Cada estocada sai em um ângulo um pouco diferente.
                look.turn += [-0.22, 0.12, -0.05, 0.25][(attack.t / 4 % 4) as usize];
                look.tint = SKY;
                (Sheet::Thrust, attack.t % 4 / 2)
            }
            (Move::Technique(TechniqueId::PassoCortante | TechniqueId::Investida), _) => {
                look.tint = SKY;
                (Sheet::Slash, ((cut * 2.4) as u32).min(3))
            }
            (Move::Counter, _) => (Sheet::Slash, ((cut * 2.4) as u32).min(3)),
            (_, SwordKind::Rapier) => (Sheet::Thrust, ((cut * 1.8) as u32).min(2)),
            _ => {
                look.scale = reach / SLASH_REACH;
                (Sheet::Slash, ((cut * 2.4) as u32).min(3))
            }
        };
        look.flip_y = attack.mv == Move::Light(2);
        // A estocada foi desenhada de um lado ao outro do quadro, então começa na mão.
        let ahead = if sheet == Sheet::Thrust { 18.0 } else { 0.0 };
        let dir = player.facing.vec();
        let corner = (
            player.pos.x + dir.x * ahead - SLASH_SIZE / 2.0,
            player.pos.y - 3.0 + dir.y * ahead - SLASH_SIZE / 2.0,
        );
        self.sprites
            .draw(sheet, SLASH_SIZE, (frame, 0), corner, look);
    }

    fn effect(&self, fx: &Fx) {
        let half = fx.age * 2 / fx.kind.life();
        let (x, y) = (fx.pos.x - 8.0, fx.pos.y - 8.0);
        let rise = (fx.age as f32 * 0.6).min(10.0);
        match fx.kind {
            FxKind::Spark => self.sprite(Sheet::Fx, (1 + half, 0), x, y - 4.0, Look::default()),
            FxKind::Dust => self.sprite(Sheet::Fx, (DUST_FRAME + half, 0), x, y, Look::default()),
            FxKind::Number { amount, crit } => {
                let tint = if crit { GOLD } else { WHITE };
                self.number(amount, fx.pos.x, fx.pos.y - 18.0 - rise, tint);
            }
            FxKind::Word(text) => {
                let y = fx.pos.y - 34.0 - rise / 2.0;
                self.font.centered(text, fx.pos.x.round(), y.round(), PAPER);
            }
            FxKind::Quake { radius } => {
                let look = Look {
                    scale: radius / TREMOR_RADIUS,
                    ..Look::default()
                };
                let frame = fx.age * 3 / fx.kind.life();
                let at = (fx.pos.x - 64.0, fx.pos.y - 64.0);
                self.sprites.draw(Sheet::Quake, 128.0, (frame, 0), at, look);
            }
        }
    }

    fn number(&self, amount: i32, center_x: f32, y: f32, tint: Color) {
        let text = amount.to_string();
        let left = center_x - text.len() as f32 * 2.0;
        let look = Look {
            tint,
            ..Look::default()
        };
        for (i, digit) in text.bytes().enumerate() {
            let frame = (u32::from(digit - b'0'), 0);
            self.sprite(Sheet::Digits, frame, left + i as f32 * 4.0, y, look);
        }
    }
}

/// A grama invade um pouco a terra, para a borda não ficar reta.
fn tufts(x: i32, y: i32, side: usize) {
    let (left, top) = (x as f32 * TILE, y as f32 * TILE);
    for i in 0..8 {
        let deep = (scatter(x * 8 + i, y * 8 + side as i32) % 4) as f32;
        let along = i as f32 * 2.0;
        let (dx, dy, w, h) = match side {
            0 => (along, 0.0, 2.0, deep),
            1 => (along, TILE - deep, 2.0, deep),
            2 => (0.0, along, deep, 2.0),
            _ => (TILE - deep, along, deep, 2.0),
        };
        draw_rectangle(left + dx, top + dy, w, h, GRASS);
    }
}

/// Número fixo por bloco, para espalhar grama e flores sem formar desenho.
fn scatter(x: i32, y: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n ^ (n >> 13)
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
        Action::Attack(a) if a.kind == SwordKind::Rapier => Some(facing),
        Action::Attack(a) => {
            let swing = (a.cut() + 0.15).clamp(0.0, 1.0);
            let angle = from + (to - from) * swing;
            let back = a.mv == Move::Light(2);
            Some(facing + if back { -angle } else { angle })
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
