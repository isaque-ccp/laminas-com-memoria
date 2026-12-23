use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;

use laminas_core::boss::BossMove;
use laminas_core::branch::Branch;
use laminas_core::data::{EnemyKind, SwordId, SwordKind};
use laminas_core::enemy::{Enemy, EnemyState};
use laminas_core::field::WaveKind;
use laminas_core::map::{Map, Marker, TILE, Tile};
use laminas_core::math::{Dir8, Vec2 as Pos};
use laminas_core::player::{Action, AttackState, Move, Phase, Player, on_glint};
use laminas_core::soul::Gift;
use laminas_core::technique::{TREMOR_RADIUS, TechniqueId};
use laminas_core::world::Echo;
use macroquad::prelude::*;

use crate::app::App;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W, corner, fit};
use crate::font::Font;
use crate::glow::{self, Glow};
use crate::ground::Ground;
use crate::hud::{self, DARK, GOLD, LIFE, PAPER, SKY, bar};
use crate::menus;
use crate::scenery::{BRAZIER, FIRE, Lamp, PALE, Scenery, Thing};
use crate::screens::Screen;
use crate::session::{Fx, FxKind, Session};
use crate::sprites::{DENSITY, Look, Sheet, Sprites, snap};

const SPARK_FRAME: u32 = 1;
const DUST_FRAME: u32 = 5;
const GLINT_FRAME: u32 = 9;
const SHADOW_FRAME: u32 = 10;
const SLASH_SIZE: f32 = 48.0;
/// Alcance para o qual o rastro do corte foi desenhado.
const SLASH_REACH: f32 = 24.0;
/// Quadros de cada linha da folha do jogador e das folhas de rastro.
const PLAYER_ROW: u32 = 16;
const SLASH_ROW: u32 = 6;
const THRUST_ROW: u32 = 4;
/// Cor dos golpes críticos: a linha do Juramento.
const CRIT_TRAIL: u32 = 5;

/// Onde fica a mão da espada em cada vista (frente, lado, costas) e pose (solta, preparo, corte,
/// guarda), em pixels do desenho.
const HANDS: [[(f32, f32); 4]; 3] = [
    [(21.0, 45.0), (41.0, 39.0), (32.0, 46.0), (35.0, 42.0)],
    [(33.0, 46.0), (27.0, 37.0), (44.0, 41.0), (41.0, 40.0)],
    [(43.0, 45.0), (23.0, 39.0), (32.0, 36.0), (28.0, 39.0)],
];

/// Desenha o jogo em 320×180, com o dobro de detalhe, e amplia para a janela.
pub struct Canvas {
    sprites: Sprites,
    font: Font,
    target: RenderTarget,
    scenery: Scenery,
    ground: Ground,
    glow: Glow,
}

/// Tudo que fica de pé no mundo e pode passar na frente de outra coisa.
enum Body<'a> {
    Thing(&'a Thing),
    Gate(f32, f32),
    Object {
        sheet: Sheet,
        frame: u32,
        at: Pos,
    },
    Enemy(&'a Enemy),
    /// Uma pedra do muro do Tremor.
    Block(usize),
    Player,
}

impl Canvas {
    pub fn new(images: &[Image], font: Font, map: &Map) -> Self {
        let size = vec2(VIEW_W, VIEW_H) * DENSITY;
        let target = render_target(size.x as u32, size.y as u32);
        target.texture.set_filter(FilterMode::Nearest);
        let scenery = Scenery::new(map);
        let ground = Ground::new(map, &scenery, images);
        Canvas {
            sprites: Sprites::load(images),
            font,
            target,
            scenery,
            ground,
            glow: Glow::new(),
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
            self.world(session, Rect::new(x.round(), y.round(), VIEW_W, VIEW_H));
            self.look_at(0.0, 0.0);
            hud::draw(session, &self.font, &self.sprites, &app.texts);
        } else {
            self.look_at(0.0, 0.0);
            clear_background(DARK);
        }
        menus::draw(app, &self.font, &self.sprites);
        set_default_camera();
    }

    fn world(&self, session: &Session, view: Rect) {
        let clock = session.clock;
        let lamps = self.lamps(session, view);
        self.glow
            .prepare(&self.sprites, &self.scenery, &lamps, view, clock);
        self.look_at(view.x, view.y);
        clear_background(DARK);
        self.water(view, clock);
        self.ground.draw(view);
        for thing in self.scenery.flat(view) {
            self.flat(thing, clock);
        }
        self.bodies(session, view);
        glow::fog(&self.sprites, &self.scenery, view, clock);
        self.glow.apply(&self.sprites, &lamps, view, clock);
        self.glow.rays(&self.scenery, view, clock);
        glow::air(&self.sprites, &self.scenery, &self.glow, view, clock);
        let world = &session.world;
        if world.slow > 0 {
            aura::slow_time(view, world.slow);
            // Quem esquivou continua claro.
            self.player(session);
        }
        // Golpes e avisos brilham por cima da luz do lugar.
        aura::threads(&session.world, clock);
        aura::around(&session.world.player, &self.sprites, clock);
        self.strikes(session);
        for enemy in &session.world.enemies {
            aura::on_enemy(enemy, &self.sprites, clock);
            self.enemy_signs(session, enemy);
        }
        // Números e palavras ficam por cima dos clarões.
        let text = |fx: &&Fx| {
            matches!(
                fx.kind,
                FxKind::Number { .. } | FxKind::Word(_) | FxKind::Echo { .. }
            )
        };
        for fx in session.fx.iter().filter(|fx| !text(fx)) {
            self.effect(fx);
        }
        for fx in session.fx.iter().filter(text) {
            self.effect(fx);
        }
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
            dest_size: Some(vec2(VIEW_W, VIEW_H) * DENSITY * scale * points),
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

    fn sprite(&self, sheet: Sheet, frame: u32, x: f32, y: f32, look: Look) {
        self.sprites.draw(sheet, frame, (x, y), look);
    }

    /// As luzes acesas nesta vista.
    fn lamps(&self, session: &Session, view: Rect) -> Vec<Lamp> {
        let world = &session.world;
        let near = |l: &Lamp| {
            l.x + l.radius > view.x
                && l.x - l.radius < view.right()
                && l.y + l.radius > view.y
                && l.y - l.radius < view.bottom()
        };
        let mut lamps: Vec<Lamp> = self.scenery.lamps.iter().copied().filter(near).collect();
        let mut add = |at: Pos, radius: f32, color: Color| {
            let lamp = Lamp {
                x: at.x,
                y: at.y - 4.0,
                radius,
                color,
            };
            if near(&lamp) {
                lamps.push(lamp);
            }
        };
        for &(marker, at) in world.map.markers() {
            if matches!(marker, Marker::Campfire(n) if n == world.last_campfire) {
                add(at, 92.0, FIRE);
            }
        }
        // Quem joga nunca fica no escuro: a luz própria só aparece onde falta a do lugar.
        let pos = world.player.pos;
        let [r, g, b] = self.scenery.ambient(pos.x, pos.y).map(|c| (1.0 - c) * 1.1);
        add(pos, 80.0, Color::new(r, g, b, 1.0));
        for wave in &world.waves {
            if wave.kind != WaveKind::Shard {
                add(wave.pos, 40.0, PALE);
            }
        }
        for shot in &world.shots {
            add(shot.pos, 40.0, aura::VIOLET);
        }
        lamps
    }

    fn water(&self, view: Rect, clock: u32) {
        let side = Sheet::Water.size().x;
        let (x0, y0) = ((view.x / side).floor(), (view.y / side).floor());
        for row in 0..=(VIEW_H / side) as i32 + 1 {
            for col in 0..=(VIEW_W / side) as i32 + 1 {
                let at = ((x0 + col as f32) * side, (y0 + row as f32) * side);
                self.sprite(Sheet::Water, clock / 9 % 8, at.0, at.1, Look::default());
            }
        }
    }

    /// Capim que balança com o vento e plantas baixas.
    fn flat(&self, thing: &Thing, clock: u32) {
        let (x, y) = thing.corner;
        let mut look = Look {
            flip_x: thing.flip,
            ..Look::default()
        };
        let mut frame = thing.frame;
        let gust = (clock as f32 / 42.0 - x / 60.0).sin();
        let mut lift = 0.0;
        match frame {
            0 => frame = [0, 1, 2, 1][(clock / 14 + (x / 9.0) as u32) as usize % 4],
            11 => lift = (clock as f32 / 40.0 + x).sin() * 0.6,
            3..=6 | 10 | 14 => {
                look.turn = gust * 0.05;
                look.pivot = Some(vec2(x + 8.0, y + 15.0));
            }
            _ => {}
        }
        self.sprite(thing.sheet, frame, x, y + lift, look);
    }

    /// Árvores, casas, objetos, inimigos e jogador, de cima para baixo na tela.
    fn bodies(&self, session: &Session, view: Rect) {
        let world = &session.world;
        let near = |p: Pos| {
            (view.x - 60.0..view.right() + 60.0).contains(&p.x)
                && (view.y - 60.0..view.bottom() + 80.0).contains(&p.y)
        };
        let mut bodies: Vec<(f32, Body)> = vec![(world.player.pos.y + 4.0, Body::Player)];
        // Quem está atrás de uma árvore a deixa transparente.
        let mut seen = vec![world.player.pos];
        for &(marker, at) in world.map.markers() {
            if !near(at) {
                continue;
            }
            let flags = &world.flags;
            let breath = session.clock / 16 % 4;
            let (sheet, frame) = match marker {
                Marker::Smith => (Sheet::People, breath),
                Marker::Villager(n) => (Sheet::People, 4 + u32::from(n) * 4 + breath),
                Marker::Campfire(n) if n == world.last_campfire => {
                    (Sheet::Props, session.clock / 6 % 6)
                }
                Marker::Campfire(_) => (Sheet::Props, 6),
                Marker::Chest(n) => (Sheet::Props, 7 + u32::from(flags.chests[usize::from(n)])),
                Marker::Stone => (Sheet::Props, 9 + u32::from(flags.stone)),
                Marker::Start | Marker::Arena | Marker::Spawn(_) => continue,
            };
            seen.push(at);
            bodies.push((at.y + 5.0, Body::Object { sheet, frame, at }));
        }
        let enemies = || world.enemies.iter().filter(|e| near(e.pos));
        bodies.extend(enemies().map(|e| (e.pos.y + 4.0, Body::Enemy(e))));
        seen.extend(enemies().map(|e| e.pos));
        bodies.extend(
            self.scenery
                .standing(view)
                .map(|t| (t.base, Body::Thing(t))),
        );
        if world.map.locked() {
            for (x, y) in tiles(view) {
                if world.map.tile(x, y) == Tile::Gate {
                    let (left, top) = (x as f32 * TILE, y as f32 * TILE);
                    bodies.push((top + TILE, Body::Gate(left, top - TILE)));
                }
            }
        }
        if let Some(rampart) = &world.rampart {
            let blocks = rampart.blocks.iter().enumerate();
            bodies.extend(blocks.map(|(n, at)| (at.y + 6.0, Body::Block(n))));
        }
        bodies.sort_by(|a, b| a.0.total_cmp(&b.0));

        self.warnings(session);
        aura::ground(&world.player, session.clock);
        self.shadow(world.player.pos, 1.0);
        for enemy in enemies() {
            let wide = match enemy.kind {
                EnemyKind::Bragar => 2.6,
                EnemyKind::Slime | EnemyKind::Wolf => 1.2,
                _ => 1.0,
            };
            // A sombra encolhe com a altura do salto.
            self.shadow(
                enemy.pos,
                wide * (1.0 - enemy.height().unwrap_or(0.0) * 0.45),
            );
        }
        for (_, body) in &bodies {
            match body {
                Body::Thing(thing) => self.thing(thing, &seen, session.clock),
                Body::Gate(x, y) => self.sprite(Sheet::Walls, 6, *x, *y, Look::default()),
                Body::Object { sheet, frame, at } => {
                    if *sheet == Sheet::People {
                        self.shadow(*at, 1.0);
                    }
                    self.sprite(*sheet, *frame, at.x - 16.0, at.y - 22.0, Look::default());
                }
                Body::Enemy(enemy) => self.enemy(session, enemy),
                Body::Block(n) => {
                    if let Some(rampart) = &world.rampart {
                        aura::block(rampart, *n, &self.sprites);
                    }
                }
                Body::Player => self.player(session),
            }
        }
    }

    fn thing(&self, thing: &Thing, seen: &[Pos], clock: u32) {
        let (x, y) = thing.corner;
        let mut look = Look {
            flip_x: thing.flip,
            ..Look::default()
        };
        if let Some(area) = thing.hides {
            let hidden = |p: &Pos| p.y + 4.0 < thing.base && area.contains(vec2(p.x, p.y - 6.0));
            if seen.iter().any(hidden) {
                look.tint.a = 0.42;
            }
        }
        if thing.sheet == Sheet::Trees {
            // As copas balançam em ondas de vento.
            look.turn = (clock as f32 / 58.0 - x / 90.0).sin() * 0.011;
            look.pivot = Some(vec2(x + thing.sheet.size().x / 2.0, thing.base));
        }
        self.sprite(thing.sheet, thing.frame, x, y, look);
        if thing.sheet == Sheet::Props && thing.frame == BRAZIER {
            // O fogo do braseiro é a parte de cima da fogueira.
            let frame = (clock / 6 + x as u32) % 6;
            let source = Rect::new(frame as f32 * 64.0 + 12.0, 8.0, 40.0, 36.0);
            let to = Rect::new(x + 6.0, y - 2.0, 20.0, 18.0);
            self.sprites.piece(Sheet::Props, source, to, WHITE);
        }
    }

    fn shadow(&self, at: Pos, scale: f32) {
        let look = Look {
            scale,
            ..Look::default()
        };
        self.sprite(Sheet::Fx, SHADOW_FRAME, at.x - 8.0, at.y - 4.5, look);
    }

    /// Mostra no chão até onde vão os ataques especiais e o tremor de Bragar.
    fn warnings(&self, session: &Session) {
        let world = &session.world;
        for enemy in world.enemies.iter().filter(|e| e.tricking()) {
            let trick = world.data.enemy(enemy.kind).trick;
            let reach = trick.map_or(world.data.boss.leap_radius, |t| t.reach);
            aura::trick_mark(enemy, reach, session.clock);
        }
        let Some(boss) = &world.boss else { return };
        let bragar = world.enemies.iter().find(|e| e.kind == EnemyKind::Bragar);
        let Some(body) = bragar else { return };
        if let (BossMove::Tremor, EnemyState::Windup { left }) = (boss.move_, body.state) {
            let radius = world.data.boss.tremor_radius;
            let alpha = if left / 5 % 2 == 0 { 0.28 } else { 0.16 };
            draw_circle(body.pos.x, body.pos.y, radius, Color { a: alpha, ..LIFE });
            draw_circle_lines(body.pos.x, body.pos.y, radius, 1.5, LIFE);
            // Um segundo anel cresce até a borda quando o golpe está para sair.
            let grow = 1.0 - (left as f32 / 40.0).min(1.0);
            draw_circle_lines(body.pos.x, body.pos.y, radius * grow, 1.0, GOLD);
        }
    }

    fn enemy(&self, session: &Session, enemy: &Enemy) {
        let clock = session.clock + enemy.id * 7;
        let moving = matches!(enemy.state, EnemyState::Chase | EnemyState::Return { .. });
        let striking = matches!(enemy.state, EnemyState::Strike { .. });
        let preparing = matches!(enemy.state, EnemyState::Windup { .. });
        let boss_move = session.world.boss.as_ref().map(|b| b.move_);
        let (sheet, frame) = match enemy.kind {
            EnemyKind::Slime => {
                let frame = match enemy.state {
                    _ if preparing => 4,
                    _ if striking => 5 + clock / 5 % 2,
                    EnemyState::Recover { left } if left > 20 => 7,
                    _ if moving => [0, 5, 6, 7][(clock / 8 % 4) as usize],
                    _ => clock / 13 % 4,
                };
                (Sheet::Slime, frame)
            }
            EnemyKind::Wolf => {
                let frame = match () {
                    () if preparing => 6,
                    () if striking => 7,
                    () if moving => 2 + clock / 5 % 4,
                    () => clock / 28 % 2,
                };
                (Sheet::Wolf, frame)
            }
            EnemyKind::Skeleton | EnemyKind::Duelist => {
                let frame = match () {
                    () if enemy.stunned() => 11,
                    () if preparing => 9,
                    () if striking => 10,
                    () if enemy.guarding => 8,
                    () if moving => 4 + clock / 7 % 4,
                    () => clock / 16 % 4,
                };
                let sheet = if enemy.kind == EnemyKind::Duelist {
                    Sheet::Duelist
                } else {
                    Sheet::Skeleton
                };
                (sheet, frame)
            }
            EnemyKind::Bragar => {
                let frame = match () {
                    () if enemy.stunned() => 12,
                    () if preparing && boss_move == Some(BossMove::Tremor) => 14,
                    () if preparing => 8,
                    () if striking && boss_move == Some(BossMove::Charge) => 13,
                    () if enemy.airborne() => 13,
                    () if striking && boss_move == Some(BossMove::Tremor) => 10,
                    () if striking => 9 + clock / 5 % 2,
                    () if enemy.guarding => 11,
                    () if moving => 4 + clock / 9 % 4,
                    () => clock / 18 % 4,
                };
                (Sheet::Bragar, frame)
            }
        };
        let mut look = Look {
            flip_x: enemy.dir.x > 0.0,
            white: session.flash.contains_key(&enemy.id),
            ..Look::default()
        };
        // Bragar é enorme: quem luta atrás dele continua visível.
        let gap = enemy.pos - session.world.player.pos;
        if enemy.kind == EnemyKind::Bragar && gap.x.abs() < 24.0 && (0.0..46.0).contains(&gap.y) {
            look.tint.a = 0.55;
        }
        // O pé fica no meio do quadro, a uma altura própria de cada folha.
        let foot = if enemy.kind == EnemyKind::Bragar {
            73.0
        } else {
            28.0
        };
        let x = enemy.pos.x - sheet.size().x / 2.0;
        let jump = if enemy.kind == EnemyKind::Bragar {
            46.0
        } else {
            30.0
        };
        let lift = enemy.height().unwrap_or(0.0) * jump;
        self.sprite(sheet, frame, x, enemy.pos.y + 4.0 - foot - lift, look);
    }

    fn enemy_signs(&self, session: &Session, enemy: &Enemy) {
        let (x, y) = (enemy.pos.x.round(), enemy.pos.y.round());
        let boss = enemy.kind == EnemyKind::Bragar;
        let head = y - match enemy.kind {
            EnemyKind::Bragar => 54.0,
            EnemyKind::Slime | EnemyKind::Wolf => 13.0,
            _ => 22.0,
        };
        if matches!(enemy.state, EnemyState::Windup { .. }) {
            let hop = (session.clock as f32 / 4.0).sin().abs() * 1.5;
            if enemy.tricking() {
                aura::icon(
                    &self.sprites,
                    aura::ALARM,
                    x,
                    head - 5.0 - hop,
                    1.15,
                    0.0,
                    1.0,
                );
            } else {
                self.sprite(Sheet::Fx, 0, x - 8.0, head - 13.0 - hop, Look::default());
            }
        }
        if enemy.stunned() {
            for i in 0..3 {
                let turn = session.clock as f32 / 9.0 + i as f32 * 2.1;
                let (sx, sy) = (x + turn.cos() * 8.0, head + turn.sin() * 2.5);
                draw_rectangle(sx.round() - 0.5, sy.round() - 0.5, 3.0, 3.0, DARK);
                draw_rectangle(sx.round(), sy.round(), 2.0, 2.0, GOLD);
                draw_rectangle(sx.round(), sy.round(), 1.0, 1.0, WHITE);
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
        let row = (player.class as u32 * 3 + view) * PLAYER_ROW;
        let (x, mut y) = (player.pos.x - 16.0, player.pos.y - 24.0 - lift(player));
        let mut look = Look {
            flip_x,
            ..Look::default()
        };
        let col = match &player.action {
            Action::Free if player.walking => 4 + session.clock / 5 % 6,
            Action::Free => session.clock / 15 % 4,
            Action::Charge { .. } => 10,
            Action::Guard { .. } | Action::Thorns { .. } => 13,
            Action::Attack(a) => match a.phase() {
                Phase::Windup => 10,
                Phase::Active => 11,
                Phase::Recovery => 12,
            },
            Action::Dodge { t, .. } => {
                let turn = (t / 3) as f32 * FRAC_PI_2 / 1.5;
                look.turn = if flip_x { -turn } else { turn };
                y += 4.0;
                14
            }
            Action::Hurt { t } => {
                look.white = *t < 4;
                15
            }
            Action::Dead => {
                look.turn = FRAC_PI_2;
                y += 7.0;
                15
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
            self.trail(player, attack, row + col, look);
        }
        let sword = player.sword().zip(sword_angle(player));
        if let (Some((id, angle)), 2) = (sword, view) {
            self.sword(player, id, angle);
        }
        self.sprite(Sheet::Player, row + col, x, y, look);
        if let (Some((id, angle)), 0 | 1) = (sword, view) {
            self.sword(player, id, angle);
        }
        if let (Some((_, angle)), 1..) = (sword, player.focus) {
            let hand = hand(player);
            let tip = hand + Vec2::from_angle(angle) * 27.0;
            aura::edge(hand, tip, player.focus, session.clock, &self.sprites);
        }
    }

    /// Rastros, espinhos e brilhos dos golpes, sem a sombra do lugar.
    fn strikes(&self, session: &Session) {
        let player = &session.world.player;
        for wave in &session.world.waves {
            let ahead = wave.dir.y.atan2(wave.dir.x);
            let spin = session.clock as f32 * 0.45;
            let turn = match wave.kind {
                WaveKind::Returned => {
                    let id = session.world.player.sword().unwrap_or(SwordId::LuaPartida);
                    self.crescent(wave.pos, wave.dir, ahead, id, WHITE);
                    continue;
                }
                WaveKind::Shard => {
                    let (x, y) = (wave.pos.x, wave.pos.y - 5.0);
                    aura::icon(&self.sprites, aura::SHARD, x, y, 0.8, spin, 1.0);
                    continue;
                }
                WaveKind::Crescent { back: false } => ahead,
                // Na volta, a lua gira até chegar à mão.
                WaveKind::Crescent { back: true } => spin,
            };
            self.crescent(wave.pos, wave.dir, turn, SwordId::LuaPartida, WHITE);
        }
        for shot in &session.world.shots {
            let ahead = shot.dir.y.atan2(shot.dir.x);
            let tint = Color::new(1.0, 0.55, 0.85, 1.0);
            self.crescent(shot.pos, shot.dir, ahead, SwordId::LuaPartida, tint);
        }
        for enemy in &session.world.enemies {
            // O giro do esqueleto fecha um círculo.
            let EnemyState::Strike { left } = enemy.state else {
                continue;
            };
            let def = session.world.data.enemy(enemy.kind);
            if let (true, EnemyKind::Skeleton, Some(trick)) =
                (enemy.tricking(), enemy.kind, def.trick)
            {
                let frame = SwordId::LuaPartida as u32 * SLASH_ROW + 3 - (left / 5).min(3);
                let look = Look {
                    turn: left as f32 * -0.35,
                    scale: trick.reach / SLASH_REACH,
                    tint: Color::new(1.0, 0.75, 0.95, 1.0),
                    ..Look::default()
                };
                let half = SLASH_SIZE / 2.0;
                self.circle(frame, enemy.pos.x - half, enemy.pos.y - 5.0 - half, look);
            }
        }
        match &player.action {
            Action::Thorns { t } => aura::rose_storm(player.pos, *t, &self.sprites),
            Action::Attack(attack) => self.slash(session, attack),
            Action::Charge { t, .. }
                if on_glint(*t) && player.sword() != Some(SwordId::QuebraMuro) =>
            {
                if let Some(angle) = sword_angle(player) {
                    let tip = hand(player) + Vec2::from_angle(angle) * 27.0;
                    let (x, y) = (tip.x - 8.0, tip.y - 8.0);
                    let look = Look {
                        scale: 1.5,
                        ..Look::default()
                    };
                    self.sprite(Sheet::Fx, GLINT_FRAME, x, y, look);
                }
            }
            _ => {}
        }
    }

    /// Um corte que voa, com o meio em `at`.
    fn crescent(&self, at: Pos, dir: Pos, turn: f32, row: SwordId, tint: Color) {
        let half = SLASH_SIZE / 2.0;
        let look = Look {
            turn,
            tint,
            ..Look::default()
        };
        let (x, y) = (at.x - half - dir.x * 14.0, at.y - half - dir.y * 14.0);
        self.sprite(Sheet::Slash, row as u32 * SLASH_ROW + 2, x, y, look);
    }

    /// Cinco cortes que fecham a volta toda.
    fn circle(&self, frame: u32, x: f32, y: f32, look: Look) {
        for turn in [0.0, 1.26, 2.51, 3.77, 5.03] {
            let look = Look {
                turn: look.turn + turn,
                ..look
            };
            self.sprite(Sheet::Slash, frame, x, y, look);
        }
    }

    /// Vultos deixados por quem avança cortando.
    fn trail(&self, player: &Player, attack: &AttackState, frame: u32, look: Look) {
        // Para que lado ele corre: 1 em frente, -1 recuando.
        let way = match attack.mv {
            Move::Technique(TechniqueId::PassoCortante | TechniqueId::Investida) => 1.0,
            Move::Heavy if attack.kind == SwordKind::Rapier => 1.0,
            Move::Branch(Branch::Shoulder) => 1.0,
            Move::Branch(Branch::Retreat) => -1.0,
            Move::Finisher => 1.0,
            _ => return,
        };
        if attack.phase() != Phase::Active {
            return;
        }
        let color = match attack.mv {
            Move::Technique(id) => aura::color_of(id.sword()),
            _ => player.sword().map_or(SKY, aura::color_of),
        };
        let dir = player.facing.vec();
        for i in 1..=4 {
            let ghost = Look {
                tint: Color {
                    a: 0.62 - i as f32 * 0.13,
                    ..color
                },
                white: true,
                ..look
            };
            let back = i as f32 * 9.0 * way;
            let x = player.pos.x - 16.0 - dir.x * back;
            let y = player.pos.y - 24.0 - dir.y * back;
            self.sprite(Sheet::Player, frame, x, y, ghost);
        }
    }

    /// A espada gira em volta da mão, que fica no cabo.
    fn sword(&self, player: &Player, id: SwordId, angle: f32) {
        // Na estocada, a mão acompanha a ponta.
        let push = match &player.action {
            Action::Attack(a) if a.kind == SwordKind::Rapier => {
                if (0.0..=1.4).contains(&a.cut()) {
                    6.0
                } else {
                    -3.0
                }
            }
            _ => 0.0,
        };
        // O cabo está a 8 pixels do começo do desenho e o meio, a 12 da mão.
        let center = hand(player) + Vec2::from_angle(angle) * (12.0 + push);
        let look = Look {
            turn: angle,
            flip_y: angle.cos() < 0.0,
            ..Look::default()
        };
        self.sprite(
            Sheet::Swords,
            id as u32,
            center.x - 20.0,
            center.y - 8.0,
            look,
        );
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
            ..Look::default()
        };
        let trail = match (attack.mv, player.sword()) {
            (Move::Technique(id), _) => id.sword() as u32,
            _ if attack.gift == Gift::FullMoon => SwordId::LuaPartida as u32,
            _ if attack.crit => CRIT_TRAIL,
            (_, Some(id)) => id as u32,
            (_, None) => return,
        };
        let sweep = trail * SLASH_ROW + ((cut * 3.6) as u32).min(SLASH_ROW - 1);
        let (sheet, frame) = match (attack.mv, attack.kind) {
            (Move::Technique(TechniqueId::Tremor | TechniqueId::Roseira), _) => return,
            (Move::Technique(TechniqueId::MilPontos), _) => {
                if cut > 1.0 {
                    return;
                }
                // Cada estocada sai em um ângulo um pouco diferente.
                look.turn += [-0.22, 0.12, -0.05, 0.25][(attack.t / 4 % 4) as usize];
                (Sheet::Thrust, trail * THRUST_ROW + attack.t % 4)
            }
            (Move::Technique(TechniqueId::PassoCortante | TechniqueId::Investida), _) => {
                look.scale = 1.3;
                (Sheet::Slash, sweep)
            }
            (Move::Counter, _) => (Sheet::Slash, sweep),
            (Move::Branch(Branch::Shoulder), _) => return,
            (Move::Branch(Branch::Triple), _) => {
                if cut > 1.0 {
                    return;
                }
                look.turn += [-0.20, 0.0, 0.20][((cut * 2.99) as usize).min(2)];
                (Sheet::Thrust, trail * THRUST_ROW + attack.t % THRUST_ROW)
            }
            (_, SwordKind::Rapier) => {
                if attack.heavy() {
                    look.scale = 1.35;
                }
                let step = ((cut * 2.4) as u32).min(THRUST_ROW - 1);
                (Sheet::Thrust, trail * THRUST_ROW + step)
            }
            _ => {
                look.scale = reach / SLASH_REACH
                    * match attack.gift {
                        Gift::FullMoon | Gift::Charge(3) | Gift::Oath(_) => 1.5,
                        Gift::Charge(2) => 1.3,
                        _ if attack.mv == Move::Finisher => 1.6,
                        _ if matches!(attack.mv, Move::Branch(_)) => 1.25,
                        _ if attack.heavy() => 1.12,
                        _ => 1.0,
                    };
                (Sheet::Slash, sweep)
            }
        };
        look.flip_y = attack.mv == Move::Light(2);
        // A estocada foi desenhada de um lado ao outro do quadro, então começa na mão.
        let ahead = if sheet == Sheet::Thrust { 24.0 } else { 0.0 };
        let dir = player.facing.vec();
        let (x, y) = (
            player.pos.x + dir.x * ahead - SLASH_SIZE / 2.0,
            player.pos.y - 5.0 + dir.y * ahead - SLASH_SIZE / 2.0,
        );
        // A lua cheia e o giro da katana fecham o círculo.
        if attack.gift == Gift::FullMoon || attack.mv == Move::Branch(Branch::Spin) {
            self.circle(frame, x, y, look);
        } else {
            self.sprite(sheet, frame, x, y, look);
        }
    }

    fn effect(&self, fx: &Fx) {
        let step = |frames: u32| fx.age * frames / fx.kind.life();
        let (x, y) = (fx.pos.x - 8.0, fx.pos.y - 8.0);
        let rise = (fx.age as f32 * 0.6).min(10.0);
        match fx.kind {
            FxKind::Spark => {
                let half = Sheet::Hit.size() / 2.0;
                let mut tint = fx.sword.map_or(WHITE, aura::color_of);
                // Só um toque da cor da espada, para o acerto continuar claro.
                for part in [&mut tint.r, &mut tint.g, &mut tint.b] {
                    *part = 0.35 + *part * 0.65;
                }
                let look = Look {
                    turn: fx.pos.x + fx.pos.y,
                    scale: 0.9,
                    tint,
                    ..Look::default()
                };
                let (hx, hy) = (fx.pos.x - half.x, fx.pos.y - 6.0 - half.y);
                self.sprite(Sheet::Hit, step(5), hx, hy, look);
                self.sprite(Sheet::Fx, SPARK_FRAME + step(4), x, y - 6.0, look);
            }
            FxKind::Dust => {
                let look = Look {
                    scale: 1.4,
                    ..Look::default()
                };
                self.sprite(Sheet::Fx, DUST_FRAME + step(4), x, y - 1.0, look);
            }
            FxKind::Number { amount, crit } => {
                let tint = if crit { GOLD } else { WHITE };
                // O número salta grande e assenta.
                let pop = 1.0 + (1.0 - fx.age as f32 / 7.0).max(0.0) * 0.8;
                let scale = pop * if crit { 1.5 } else { 1.0 };
                self.number(amount, fx.pos.x, fx.pos.y - 22.0 - rise, scale, tint);
            }
            FxKind::Echo { amount, echo } => {
                let (tint, side) = match echo {
                    Echo::Blood => (LIFE, -9.0),
                    Echo::Thread => (GOLD, 9.0),
                };
                self.number(amount, fx.pos.x + side, fx.pos.y - 14.0 - rise, 1.0, tint);
            }
            FxKind::Burst { stitches } => {
                // A linha estoura em raios, um para cada ponto.
                let t = fx.age as f32 / fx.kind.life() as f32;
                let center = vec2(fx.pos.x, fx.pos.y - 6.0);
                for k in 0..u32::from(stitches) * 2 {
                    let ray = Vec2::from_angle(k as f32 * PI / f32::from(stitches) + 0.4);
                    let (a, b) = (center + ray * t * 26.0, center + ray * (8.0 + t * 26.0));
                    let color = Color { a: 1.0 - t, ..GOLD };
                    draw_line(a.x, a.y, b.x, b.y, 2.0, DARK);
                    draw_line(a.x, a.y, b.x, b.y, 1.0, color);
                }
                draw_circle_lines(center.x, center.y, 4.0 + t * 18.0, 1.0, WHITE);
            }
            FxKind::Ring => {
                let t = fx.age as f32 / fx.kind.life() as f32;
                let (cx, cy) = (fx.pos.x, fx.pos.y - 5.0);
                let grow = 1.0 - (1.0 - t).powi(3);
                let color = Color { a: 1.0 - t, ..SKY };
                draw_circle_lines(cx, cy, 6.0 + grow * 46.0, 2.0, color);
                let white = Color {
                    a: 1.0 - t,
                    ..WHITE
                };
                draw_circle_lines(cx, cy, 4.0 + grow * 34.0, 1.0, white);
            }
            FxKind::Finish => {
                // Dois riscos atravessam o alvo e afinam até sumir.
                let t = fx.age as f32 / fx.kind.life() as f32;
                let center = vec2(fx.pos.x, fx.pos.y - 6.0);
                let color = fx.sword.map_or(WHITE, aura::color_of);
                let long = 26.0 + (1.0 - (1.0 - t).powi(4)) * 44.0;
                for (angle, size) in [(-0.62, 1.0), (0.85, 0.7)] {
                    let ray = Vec2::from_angle(angle);
                    let side = ray.perp() * 4.0 * size * (1.0 - t);
                    let ends = [center - ray * long * size, center + ray * long * size];
                    for (wide, tint) in [(1.8, DARK), (1.3, color), (0.6, WHITE)] {
                        let tint = Color {
                            a: (1.6 - t * 1.6).min(1.0),
                            ..tint
                        };
                        draw_triangle(ends[0], center + side * wide, center - side * wide, tint);
                        draw_triangle(ends[1], center + side * wide, center - side * wide, tint);
                    }
                }
            }
            FxKind::Rubble => {
                let look = Look {
                    tint: Color {
                        a: 1.0 - fx.age as f32 / fx.kind.life() as f32,
                        ..WHITE
                    },
                    ..Look::default()
                };
                let (x, y) = (fx.pos.x - 16.0, fx.pos.y - 23.0);
                self.sprite(Sheet::Works, aura::RUBBLE, x, y, look);
            }
            FxKind::Word(text) => {
                let y = fx.pos.y - 40.0 - rise / 2.0;
                self.font.centered(text, fx.pos.x.round(), y.round(), PAPER);
            }
            FxKind::Quake { radius } => {
                let look = Look {
                    scale: radius / TREMOR_RADIUS,
                    ..Look::default()
                };
                self.sprite(
                    Sheet::Quake,
                    step(4),
                    fx.pos.x - 64.0,
                    fx.pos.y - 64.0,
                    look,
                );
            }
        }
    }

    fn number(&self, amount: i32, center_x: f32, y: f32, scale: f32, tint: Color) {
        let text = amount.to_string();
        let left = center_x - text.len() as f32 * 2.0 * scale;
        for (i, digit) in text.bytes().enumerate() {
            let source = Rect::new(f32::from(digit - b'0') * 32.0, 0.0, 10.0, 14.0);
            let size = vec2(5.0, 7.0) * scale;
            let x = snap(left + i as f32 * 4.0 * scale);
            let to = Rect::new(x, snap(y), size.x, size.y);
            self.sprites.piece(Sheet::Digits, source, to, tint);
        }
    }
}

/// Os blocos desta vista, com uma linha de sobra embaixo.
fn tiles(view: Rect) -> impl Iterator<Item = (i32, i32)> {
    let (x0, y0) = ((view.x / TILE) as i32, (view.y / TILE) as i32);
    let across = (VIEW_W / TILE) as i32 + 1;
    let down = (VIEW_H / TILE) as i32 + 2;
    (y0..=y0 + down).flat_map(move |y| (x0..=x0 + across).map(move |x| (x, y)))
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

/// Quanto o jogador sai do chão no salto do montante.
fn lift(player: &Player) -> f32 {
    match &player.action {
        Action::Attack(a) if a.mv == Move::Branch(Branch::Leap) => {
            // `cut` vai de -1 a 0 na preparação, e a lâmina cai no 0.
            let done = (1.0 + a.cut()).clamp(0.0, 1.0);
            (done * PI).sin() * 11.0
        }
        _ => 0.0,
    }
}

/// A mão que segura a espada, no mundo.
fn hand(player: &Player) -> Vec2 {
    let (view, flip) = view_of(player.facing);
    let pose = match &player.action {
        Action::Charge { .. } => 1,
        Action::Attack(a) if a.phase() == Phase::Windup => 1,
        Action::Attack(_) => 2,
        Action::Guard { .. } | Action::Thorns { .. } => 3,
        _ => 0,
    };
    let (x, y) = HANDS[view as usize][pose];
    let side = if flip { 32.0 - x } else { x - 32.0 };
    vec2(
        player.pos.x + side / DENSITY,
        player.pos.y + 4.0 + (y - 56.0) / DENSITY - lift(player),
    )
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
            (1, true) => 0.16 * PI,
            (1, false) => 0.84 * PI,
            (2, _) => 0.30 * PI,
            _ => 0.70 * PI,
        }),
        Action::Dodge { .. } | Action::Hurt { .. } | Action::Dead => None,
    }
}
