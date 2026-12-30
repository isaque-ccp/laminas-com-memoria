use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use laminas_core::blood::{Blaze, Burst, THORN_UP, Thorn};
use laminas_core::boss::{Boss, BossMove};
use laminas_core::branch::Branch;
use laminas_core::data::{EnemyKind, SwordId, SwordKind};
use laminas_core::dens::Den;
use laminas_core::enemy::{Enemy, EnemyState, StagMove};
use laminas_core::field::WaveKind;
use laminas_core::lands::{Lands, Place};
use laminas_core::loot::{CharmKind, Drop, ORB_STEPS, Prize, Rarity};
use laminas_core::map::{Map, Marker, TILE, Tile};
use laminas_core::math::{Dir8, Vec2 as Pos, ticks, vec2 as pos};
use laminas_core::player::{
    Action, AttackState, DODGE_DISTANCE, DODGE_S, Move, Phase, Player,
};
use laminas_core::soul::Gift;
use laminas_core::modifier::ModId;
use laminas_core::skill::{LAMINA_RUBRA_RADIUS, RISCO_RADIUS, SkillId, TREMOR_RADIUS};
use laminas_core::trick::ShotKind;
use laminas_core::world::{Echo, MATRON_CUP};
use macroquad::prelude::*;

use crate::craft;
use crate::app::App;
use crate::art;
use crate::atlas::Atlas;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W, corner, fit, sharp};
use crate::class_fx;
use crate::dodges;
use crate::farewell::Farewell;
use crate::font::Font;
use crate::gauges;
use crate::glow::{self, Glow};
use crate::ground::{Cloths, Ground};
use crate::hud::{self, DARK, FADED, GOLD, LIFE, ORANGE, PAPER, SKY, bar, rarity_color};
use crate::melee_fx;
use crate::wraps;
use crate::menus;
use crate::scenery::{
    BOWL, BRAZIER, FIRE, Lamp, PALE, Region, SHRINE, SIGN, Scenery, Thing, gate, gate_row,
    passage, portal_light,
};
use crate::screens::Screen;
use crate::serpent;
use crate::session::{Fx, FxKind, Session, VEIL, place_name};
use crate::sprites::{DENSITY, Look, Sheet, Sprites, snap};

const SPARK_FRAME: u32 = 1;
const DUST_FRAME: u32 = 5;
const GLINT_FRAME: u32 = 9;
pub const SHADOW_FRAME: u32 = 10;
const SLASH_SIZE: f32 = 48.0;
/// Alcance para o qual o rastro do corte foi desenhado.
const SLASH_REACH: f32 = 24.0;
/// Quadros de cada linha da folha do jogador e das folhas de rastro.
const PLAYER_ROW: u32 = 16;
const SLASH_ROW: u32 = 6;
const THRUST_ROW: u32 = 4;
/// Quadros da folha `hemo.png`.
const BUBBLES: u32 = 4;
const THORNS: u32 = 8;
const LANCE: u32 = 12;
/// Cor dos golpes críticos: a linha do Juramento.
const CRIT_TRAIL: u32 = 5;

/// Onde fica a mão da espada em cada vista (frente, lado, costas) e pose (solta, preparo, corte,
/// guarda), em pixels do desenho.
pub const HANDS: [[(f32, f32); 4]; 3] = [
    [(21.0, 45.0), (41.0, 39.0), (32.0, 46.0), (35.0, 42.0)],
    [(33.0, 46.0), (27.0, 37.0), (44.0, 41.0), (41.0, 40.0)],
    [(43.0, 45.0), (23.0, 39.0), (32.0, 36.0), (28.0, 39.0)],
];

impl Canvas {
    /// A fonte, para quem precisa medir nomes fora do desenho.
    pub fn font(&self) -> &Font {
        &self.font
    }
}

/// Desenha o jogo em 320×180, com o dobro de detalhe, e amplia para a janela.
pub struct Canvas {
    sprites: Sprites,
    font: Font,
    target: RenderTarget,
    /// A imagem já ampliada em um número inteiro, com esse número. Só existe se a janela precisar.
    large: RefCell<Option<(f32, RenderTarget)>>,
    glow: Glow,
    cloths: Arc<Cloths>,
    stages: RefCell<Stages<Stage>>,
}

/// Tudo que fica de pé no mundo e pode passar na frente de outra coisa.
enum Body<'a> {
    Thing(&'a Thing),
    Gate(f32, f32),
    /// A grade de um guarda de castelo.
    Bars(f32, f32),
    /// Um portal entre mundos, com o meio do vão e o pé.
    Portal(Place, f32, f32),
    Object {
        sheet: Sheet,
        frame: u32,
        at: Pos,
    },
    Enemy(&'a Enemy),
    /// Um chefe caindo, ou o que restou dele.
    Fallen(&'a Farewell),
    /// Uma pedra do muro do Tremor.
    Block(usize),
    /// Espinhos de sangue de pé.
    Thorns(&'a Thorn),
    /// Uma chama do fogo que a Lanterna deixou: a do meio ou a de um lado.
    Blaze(&'a Blaze, i32),
    /// Um amuleto ou uma gota de vida no chão.
    Drop(&'a Drop),
    Player,
}

/// Quanto a câmera sobe perto da porta de um castelo, para mostrar a frente dele inteira.
fn rise(map: &Map, at: Pos) -> f32 {
    const MOST: f32 = 74.0;
    const FROM: f32 = 13.0 * TILE;
    let castles = Place::ALL.into_iter().filter(|place| place.castle());
    let doors = castles.filter_map(|castle| {
        let doors = map.find(Marker::Exit(castle));
        doors.get(doors.len() / 2).copied()
    });
    let far = |door: &Pos| (*door - at).length();
    let Some(door) = doors.min_by(|a, b| far(a).total_cmp(&far(b))) else {
        return 0.0;
    };
    let away = ((door - at).length() - TILE * 2.0).max(0.0) / FROM;
    let near = (1.0 - away).max(0.0);
    MOST * near * near * (3.0 - 2.0 * near)
}

/// O desenho de um lugar. O chão é pintado aos poucos, perto da câmera.
#[derive(Clone)]
struct Stage {
    scenery: Arc<Scenery>,
    ground: Rc<Ground>,
    atlas: Rc<Atlas>,
}

impl Stage {
    fn new(map: &Map, cloths: &Arc<Cloths>) -> Self {
        let scenery = Arc::new(Scenery::new(map));
        Stage {
            ground: Rc::new(Ground::new(map, &scenery, cloths)),
            atlas: Rc::new(Atlas::new(map, &scenery)),
            scenery,
        }
    }
}

/// Guarda os cenários dos mapas fixos e só o da área sorteada atual.
struct Stages<S> {
    fixed: Vec<(Place, S)>,
    area: Option<((Place, u64), S)>,
    here: (Place, u64),
}

impl<S: Clone> Stages<S> {
    fn new(fixed: Vec<(Place, S)>) -> Self {
        Stages {
            fixed,
            area: None,
            here: (Place::Village, 0),
        }
    }

    fn get(&self, (place, seed): (Place, u64)) -> Option<&S> {
        if seed == 0
            && let Some((_, s)) = self.fixed.iter().find(|(p, _)| *p == place)
        {
            return Some(s);
        }
        self.area.as_ref().and_then(|(k, s)| (*k == (place, seed)).then_some(s))
    }

    fn sync(
        &mut self,
        map: &Map,
        build: impl FnOnce(&Map) -> S,
        forget: impl FnOnce(&S),
    ) -> S {
        let key = (map.place(), map.seed());
        if self.here != key {
            if let Some(prev) = self.get(self.here) {
                forget(prev);
            }
            if key.0 == Place::Village {
                self.area = None;
            }
            self.here = key;
        }
        if let Some(found) = self.get(key) {
            return found.clone();
        }
        let stage = build(map);
        self.area = Some((key, stage.clone()));
        stage
    }
}

impl Canvas {
    pub fn new(images: &[Image], font: Font, lands: &Lands) -> Self {
        let size = vec2(VIEW_W, VIEW_H) * DENSITY;
        let target = render_target(size.x as u32, size.y as u32);
        target.texture.set_filter(FilterMode::Nearest);
        let cloths = Arc::new(Cloths::new(images));
        let fixed = Place::FIXED
            .into_iter()
            .filter_map(|place| Some((place, Stage::new(lands.map(place)?, &cloths))))
            .collect();
        Canvas {
            sprites: Sprites::load(images),
            font,
            target,
            large: RefCell::default(),
            cloths,
            stages: RefCell::new(Stages::new(fixed)),
            glow: Glow::new(),
        }
    }

    /// Garante que o cenário do mapa atual está pronto e solta o da área antiga quando muda.
    fn stage_for(&self, map: &Map) -> Stage {
        self.stages.borrow_mut().sync(
            map,
            |m| Stage::new(m, &self.cloths),
            |old| old.ground.forget(),
        )
    }

    pub fn player_region(&self, world: &laminas_core::world::World) -> Region {
        let at = world.player.pos;
        let stage = self.stage_for(&world.map);
        stage.scenery.region(at.x, at.y)
    }

    pub fn draw(&self, app: &App) {
        let over_world = matches!(
            app.screen,
            Screen::Playing
                | Screen::Dialog(_)
                | Screen::Chest(..)
                | Screen::Paused
                | Screen::Victory
                | Screen::Door(_)
                | Screen::Fire(_)
        );
        if let (Some(session), true) = (&app.session, over_world) {
            let world = &session.world;
            let stage = self.stage_for(&world.map);
            let size = (world.map.w as f32 * TILE, world.map.h as f32 * TILE);
            let at = world.player.pos;
            let pull = session.farewell.as_ref().map_or(Vec2::ZERO, |f| f.pull(at));
            let eye = (at.x + pull.x, at.y + pull.y - rise(&world.map, at));
            let (mut x, mut y) = corner(eye, size);
            if app.settings.shake && session.shake > 0 && app.screen.runs_world() {
                let strength = (session.shake as f32 / 5.0).clamp(1.0, 3.0);
                x += (session.clock as f32 * 2.1).sin().signum() * strength;
                y += (session.clock as f32 * 1.3).cos().signum() * strength / 2.0;
            }
            self.world(session, &stage, Rect::new(x.round(), y.round(), VIEW_W, VIEW_H));
            self.look_at(0.0, 0.0);
            if session.veil > 0 {
                let a = session.veil as f32 / VEIL as f32;
                draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a, ..DARK });
            }
            // Na queda de um chefe, os painéis dão lugar a duas faixas.
            let farewell_stage = session.farewell.as_ref().map_or(0.0, Farewell::stage);
            if farewell_stage > 0.0 {
                let high = 13.0 * farewell_stage;
                draw_rectangle(0.0, 0.0, VIEW_W, high, BLACK);
                draw_rectangle(0.0, VIEW_H - high, VIEW_W, high, BLACK);
            } else {
                if !matches!(app.screen, Screen::Chest(..)) {
                    hud::draw(session, &self.font, &self.sprites);
                }
            }
        } else {
            self.look_at(0.0, 0.0);
            clear_background(DARK);
        }
        menus::draw(app, &self.font, &self.sprites);
        if let (Some(session), Screen::Map) = (&app.session, &app.screen) {
            let stage = self.stage_for(&session.world.map);
            stage
                .atlas
                .draw(session, &self.font, &self.sprites);
        }
        set_default_camera();
    }

    fn world(&self, session: &Session, stage: &Stage, view: Rect) {
        let clock = session.clock;
        let lamps = self.lamps(session, stage, view);
        self.glow
            .prepare(&self.sprites, &stage.scenery, &lamps, view, clock);
        self.look_at(view.x, view.y);
        clear_background(DARK);
        self.water(stage, view, clock);
        stage.ground.draw(view, session.veil > VEIL * 2 / 3);
        for thing in stage.scenery.flat(view) {
            self.flat(thing, clock);
        }
        self.bodies(session, stage, view);
        glow::fog(&self.sprites, &stage.scenery, view, clock);
        self.glow.apply(&self.sprites, &lamps, view, clock);
        self.glow.rays(&stage.scenery, view, clock);
        glow::air(
            &self.sprites,
            &stage.scenery,
            &self.glow,
            view,
            clock,
        );
        let world = &session.world;
        if world.slow > 0 {
            aura::slow_time(view, world.slow);
            // Quem esquivou continua claro.
            self.player(session);
        }
        // Efeitos do jogador ficam sempre abaixo dos avisos "!" / "!!" e dos círculos de perigo.
        aura::threads(&session.world, clock);
        if !class_fx::hidden(&world.player) {
            aura::around(&world.player, &self.sprites, clock);
            aura::sickness(&world.player, clock);
            gauges::sip_glow(&world.player, clock);
            if world.player.alive() {
                class_fx::equipment(&self.sprites, &world.player, hand(&world.player), clock);
            }
        }
        for enemy in world.enemies.iter().filter(|e| e.frozen() && !e.submerged) {
            class_fx::ice(&self.sprites, enemy.pos, enemy.ice_left());
        }
        self.strikes(session);
        // Números e palavras ficam por cima dos clarões; efeitos voadores vêm antes dos avisos inimigos.
        let text = |fx: &&Fx| {
            matches!(
                fx.kind,
                FxKind::Number { .. } | FxKind::Word(_) | FxKind::Echo { .. } | FxKind::Heal { .. }
            )
        };
        let flying = |fx: &&Fx| !text(fx) && fx.kind != FxKind::Hole;
        for fx in session.fx.iter().filter(flying) {
            self.effect(fx, &session.world.player);
        }
        self.warning_rings(session, stage);
        for enemy in &session.world.enemies {
            if !enemy.submerged {
                aura::on_enemy(enemy, &self.sprites, clock, world.player.max_doses());
                if enemy.kind == EnemyKind::Akane && enemy.guarding {
                    aura::veil(enemy.pos, clock);
                }
            }
            self.enemy_signs(session, enemy);
        }
        if let Some(farewell) = &session.farewell {
            farewell.sparks(world.player.pos, &self.sprites);
        }
        crate::spoils::ground(session,&self.sprites,&self.font,view);
        self.gate_names(session, view);
        for fx in session.fx.iter().filter(text) {
            self.effect(fx, &session.world.player);
        }
    }

    /// O nome e o nível do portal ou passagem mais próxima, para quem chega perto.
    fn gate_names(&self, session: &Session, view: Rect) {
        const NEAR: f32 = 92.0;
        let world = &session.world;
        let door = Place::ALL
            .into_iter()
            .filter_map(|to| {
                if let Some((x, base)) = gate(&world.map, to) {
                    Some((to, x, base, true))
                } else {
                    let (x, base) = passage(&world.map, to)?;
                    Some((to, x, base, false))
                }
            })
            .map(|(to, x, base, is_portal)| {
                let gap = (pos(x, base) - world.player.pos).length();
                (to, x, base, is_portal, gap)
            })
            .filter(|&(.., gap)| gap < NEAR)
            .min_by(|a, b| a.4.total_cmp(&b.4));
        let Some((to, x, base, is_portal, gap)) = door else {
            return;
        };
        let a = ((NEAR - gap) / 24.0).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let name = place_name(to).to_string();
        let open = world.map.portal_open(to);
        let mut rows: Vec<(String, Color)> = vec![(name, portal_light(to))];
        if !open && to == Place::Outskirts {
            let boss = &world.data.enemy(EnemyKind::Stag).name;
            rows.push((format!("Falta vencer {boss},"), FADED));
            rows.push((format!("no {}", place_name(Place::Heart)), FADED));
        } else if !open
            && let Some(boss) = to.warden()
        {
            rows.push((
                format!("Fechado: vença {}", world.data.enemy(boss).name),
                FADED,
            ));
        } else if is_portal && let Some((from, up)) = to.levels() {
            rows.push((format!("Nível {from} a {up}"), PAPER));
        } else if let Some(lvl) = to.area_level() {
            let note = if to.optional() {
                format!("Nível {lvl} – opcional")
            } else {
                format!("Nível {lvl}")
            };
            rows.push((note, PAPER));
        }
        let wide = rows.iter().map(|(text, _)| self.font.width(text)).max();
        let (wide, high) = (
            wide.unwrap_or(0) as f32 + 10.0,
            rows.len() as f32 * 12.0,
        );
        let left = (x - wide / 2.0).clamp(view.x + 1.0, view.right() - wide - 1.0);
        let lift = if is_portal { 86.0 } else { 26.0 };
        let top = (base - lift - high).clamp(view.y + 34.0, view.bottom() - high - 32.0);
        // Os avisos do alto da tela têm a vez.
        if top - view.y < 32.0 + 16.0 * session.toasts.len() as f32 && !session.toasts.is_empty() {
            return;
        }
        draw_rectangle(
            left,
            top,
            wide,
            high + 1.0,
            Color {
                a: 0.84 * a,
                ..DARK
            },
        );
        for (i, (text, color)) in rows.iter().enumerate() {
            let color = Color { a, ..*color };
            self.font
                .centered(text, left + wide / 2.0, top + i as f32 * 12.0, color);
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
        let (scale, x, y) = fit(
            screen_width() * screen_dpi_scale(),
            screen_height() * screen_dpi_scale(),
        );
        let points = 1.0 / screen_dpi_scale();
        let texture = match sharp(scale) {
            Some(times) => self.enlarge(times),
            None => self.target.texture.clone(),
        };
        clear_background(BLACK);
        let params = DrawTextureParams {
            dest_size: Some(vec2(VIEW_W, VIEW_H) * DENSITY * scale * points),
            flip_y: true,
            ..Default::default()
        };
        draw_texture_ex(&texture, x * points, y * points, WHITE, params);
    }

    /// A imagem ampliada com os pixels nítidos, para a janela só suavizar as beiras deles.
    fn enlarge(&self, times: f32) -> Texture2D {
        let size = vec2(VIEW_W, VIEW_H) * DENSITY * times;
        let mut large = self.large.borrow_mut();
        if large.as_ref().is_none_or(|(old, _)| *old != times) {
            let target = render_target(size.x as u32, size.y as u32);
            target.texture.set_filter(FilterMode::Linear);
            *large = Some((times, target));
        }
        let (_, target) = large.as_ref().expect("acabou de ser criada");
        set_camera(&Camera2D {
            render_target: Some(target.clone()),
            ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, size.x, size.y))
        });
        let params = DrawTextureParams {
            dest_size: Some(size),
            flip_y: true,
            ..Default::default()
        };
        draw_texture_ex(&self.target.texture, 0.0, 0.0, WHITE, params);
        set_default_camera();
        target.texture.clone()
    }

    /// Converte uma posição do mouse na janela para coordenadas virtuais (320x180).
    pub fn view_pos(&self, mx: f32, my: f32) -> (f32, f32) {
        let dpi = screen_dpi_scale();
        let (scale, x, y) = fit(screen_width() * dpi, screen_height() * dpi);
        let px_per_unit = DENSITY * scale / dpi;
        ((mx - x / dpi) / px_per_unit, (my - y / dpi) / px_per_unit)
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
    fn lamps(&self, session: &Session, stage: &Stage, view: Rect) -> Vec<Lamp> {
        let world = &session.world;
        let near = |l: &Lamp| {
            l.x + l.radius > view.x
                && l.x - l.radius < view.right()
                && l.y + l.radius > view.y
                && l.y - l.radius < view.bottom()
        };
        let mut lamps: Vec<Lamp> = stage
            .scenery
            .lamps
            .iter()
            .copied()
            .filter(near)
            .collect();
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
            if matches!(marker, Marker::Campfire(n) if world.fire_lit(n)) {
                add(at, 92.0, FIRE);
            }
            // Envenenado, o jogador vê as flores que limpam o veneno brilhando.
            if marker == Marker::Lotus && world.lotus().any(|(p, open)| open && p == at) {
                let calls = if world.player.venom > 0.0 { 62.0 } else { 34.0 };
                add(at, calls, aura::PINK);
            }
            if matches!(marker, Marker::Den(n) if world.den(n) == Den::Open) {
                add(at, 74.0, aura::GOLDEN);
            }
            // As velas do santuário ficam acesas até a primeira prece.
            if matches!(marker, Marker::Shrine(n) if !world.flags.shrines[usize::from(n)]) {
                add(at, 56.0, FIRE);
            }
        }
        // Quem joga nunca fica no escuro: a luz própria só aparece onde falta a do lugar.
        let pos = world.player.pos;
        let [r, g, b] = stage
            .scenery
            .ambient(pos.x, pos.y)
            .map(|c| (1.0 - c) * 1.1);
        add(pos, 80.0, Color::new(r, g, b, 1.0));
        for wave in &world.waves {
            match wave.kind {
                WaveKind::Shard => {}
                WaveKind::Tide => add(wave.pos, 56.0, aura::PINK),
                WaveKind::Serpent => add(wave.pos, 46.0, aura::VENOM),
                _ => add(wave.pos, 40.0, PALE),
            }
        }
        for drop in &world.drops {
            match drop.prize.equipment() {
                Some((_, rarity)) if rarity > Rarity::Common => {
                    add(drop.pos, 44.0, rarity_color(rarity));
                }
                _ => {}
            }
        }
        for foe in &world.enemies {
            if foe.kind == EnemyKind::Murasaki && !foe.submerged {
                add(foe.pos, 84.0, aura::VIOLET);
            }
        }
        if let Some((at, radius, color)) = session.farewell.as_ref().and_then(Farewell::light) {
            add(at, radius, color);
        }
        for blaze in world.blood.blazes.iter().filter(|b| b.wait == 0) {
            add(blaze.pos, 60.0, FIRE);
        }
        for foe in world.enemies.iter().filter(|e| e.kind == EnemyKind::Lantern && !e.stunned()) {
            add(foe.pos, 44.0, FIRE);
        }
        for shot in &world.shots {
            let color = match shot.kind {
                ShotKind::Crescent => aura::VIOLET,
                ShotKind::Lance => aura::PINK,
                ShotKind::Bone => PALE,
            };
            add(shot.pos, 40.0, color);
        }
        lamps
    }

    fn water(&self, stage: &Stage, view: Rect, clock: u32) {
        let side = Sheet::Water.size().x;
        let (x0, y0) = ((view.x / side).floor(), (view.y / side).floor());
        for row in 0..=(VIEW_H / side) as i32 + 1 {
            for col in 0..=(VIEW_W / side) as i32 + 1 {
                let at = ((x0 + col as f32) * side, (y0 + row as f32) * side);
                let middle = (at.0 + side / 2.0, at.1 + side / 2.0);
                let sheet = match stage.scenery.region(middle.0, middle.1) {
                    Region::Garden | Region::Palace => Sheet::Blood,
                    Region::Forge | Region::Foundry => Sheet::Lava,
                    Region::Swamp | Region::Nest => Sheet::Venom,
                    _ => Sheet::Water,
                };
                self.sprite(sheet, clock / 9 % 8, at.0, at.1, Look::default());
            }
        }
    }

    /// Salta ao cair e depois flutua. Quanto mais raro, mais alto o facho de luz.
    fn drop(&self, drop: &Drop, clock: u32) {
        let (x, y) = (drop.pos.x, drop.pos.y);
        let jump = (drop.age as f32 / 20.0).min(1.0) * PI;
        let lift = jump.sin() * 14.0 + 5.0 + (clock as f32 / 16.0 + x).sin() * 1.2;
        self.shadow(drop.pos, 0.6);
        if let Prize::Craft(orb) = drop.prize {
            let color = crate::hud::rarity_color(craft::orb_grade(orb));
            draw_circle(x, y - lift, 7.0, Color { a: 0.2, ..color });
            craft::icon(&self.sprites, orb, x, y - lift, 1.0);
            // Uma faísca que gira, para o olho achar.
            let a = clock as f32 / 14.0 + x;
            draw_rectangle(x + a.cos() * 7.0, y - lift + a.sin() * 5.0, 1.0, 1.0, color);
            return;
        }
        if drop.prize!=Prize::Orb {return;}
        let frame=CharmKind::ALL.len() as u32;
        // A gota pisca antes de sumir.
        let left = ORB_STEPS.saturating_sub(drop.age);
        if drop.prize == Prize::Orb && left < 240 && (clock / 6).is_multiple_of(2) {
            return;
        }
        self.sprite(Sheet::Loot, frame, x - 8.0, y - 8.0 - lift, Look::default());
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
            _ if thing.sheet == Sheet::Mire => {}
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
    fn bodies(&self, session: &Session, stage: &Stage, view: Rect) {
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
                Marker::Campfire(n) if world.fire_lit(n) => {
                    (Sheet::Props, session.clock / 6 % 6)
                }
                Marker::Campfire(_) => (Sheet::Props, 6),
                Marker::Chest(n) => (Sheet::Props, 7 + u32::from(flags.chests[usize::from(n)])),
                Marker::Stone => (Sheet::Props, 9 + u32::from(flags.stone)),
                Marker::Sign(_) => (Sheet::Props, SIGN),
                Marker::Shrine(n) => (
                    Sheet::Props,
                    SHRINE + u32::from(flags.shrines[usize::from(n)]),
                ),
                Marker::Den(n) => (Sheet::Props, 7 + u32::from(world.den(n) == Den::Looted)),
                Marker::Lotus => {
                    let open = world.lotus().any(|(p, open)| open && p == at);
                    let sway = (session.clock / 40 + at.x as u32 / 16) % 2;
                    let frame = if open {
                        serpent::LOTUS + sway
                    } else {
                        serpent::LOTUS_CUT
                    };
                    (Sheet::Serpent, frame)
                }
                Marker::Start
                | Marker::Arena
                | Marker::Throne
                | Marker::Clearing
                | Marker::Exit(_)
                | Marker::Champion(_)
                | Marker::Horde(_)
                | Marker::Spawn(_) => continue,
            };
            seen.push(at);
            bodies.push((at.y + 5.0, Body::Object { sheet, frame, at }));
        }
        for to in Place::ALL {
            if let Some((x, base)) = gate(&world.map, to).filter(|(x, y)| near(pos(*x, *y))) {
                bodies.push((base - 1.0, Body::Portal(to, x, base)));
            }
        }
        let enemies = || world.enemies.iter().filter(|e| near(e.pos));
        bodies.extend(enemies().map(|e| (e.pos.y + 4.0, Body::Enemy(e))));
        seen.extend(enemies().map(|e| e.pos));
        if let Some(farewell) = &session.farewell {
            bodies.push((farewell.pos().y + 4.0, Body::Fallen(farewell)));
            seen.push(farewell.pos());
        }
        bodies.extend(
            stage
                .scenery
                .standing(view)
                .map(|t| (t.base, Body::Thing(t))),
        );
        for (x, y) in tiles(view) {
            let (left, top) = (x as f32 * TILE, y as f32 * TILE);
            match world.map.tile(x, y) {
                Tile::Gate if world.map.locked() => {
                    bodies.push((top + TILE, Body::Gate(left, top - TILE)));
                }
                Tile::Veil(to)
                    if !world.map.portal_open(to) && gate(&world.map, to).is_none() =>
                {
                    bodies.push((top + TILE, Body::Gate(left, top - TILE)));
                }
                Tile::Seal(n) if !world.map.seal_open(n) => {
                    bodies.push((top + TILE, Body::Bars(left, top - TILE)));
                }
                _ => {}
            }
        }
        if let Some(rampart) = &world.rampart {
            let blocks = rampart.blocks.iter().enumerate();
            bodies.extend(blocks.map(|(n, at)| (at.y + 6.0, Body::Block(n))));
        }
        let risen = world.blood.thorns.iter().filter(|t| t.wait == 0);
        bodies.extend(risen.map(|t| (t.pos.y + 7.0, Body::Thorns(t))));
        for blaze in world.blood.blazes.iter().filter(|b| b.wait == 0) {
            for side in -1..=1 {
                // A do meio fica um pouco à frente das outras.
                let foot = blaze.pos.y + if side == 0 { 6.0 } else { 3.0 };
                bodies.push((foot, Body::Blaze(blaze, side)));
            }
        }
        for drop in world.drops.iter().filter(|d| near(d.pos)) {
            bodies.push((drop.pos.y + 3.0, Body::Drop(drop)));
            seen.push(drop.pos);
        }
        bodies.sort_by(|a, b| a.0.total_cmp(&b.0));

        serpent::green(world, view, session.clock, &self.sprites);
        self.pools(session);
        for fx in session.fx.iter().filter(|fx| fx.kind == FxKind::Hole) {
            let left = 1.0 - fx.age as f32 / fx.kind.life() as f32;
            serpent::hole(fx.pos, (left * 4.0).min(1.0), &self.sprites);
        }
        self.summoning(session);
        if let Some(mark) = world.fuse_mark() {
            aura::pavio(&mark, world.fuse_left(), session.clock);
        }
        self.warnings(session, stage);
        aura::ground(&world.player, session.clock);
        let struck = |e: &Enemy| e.kind == EnemyKind::Murasaki && session.flash.contains_key(&e.id);
        serpent::body(world, world.enemies.iter().any(struck), session.clock);
        if let Some(farewell) = &session.farewell {
            farewell.floor(&self.sprites);
        }
        if !class_fx::hidden(&world.player) {
            self.shadow(world.player.pos, 1.0);
        }
        let round = |e: &&Enemy| !e.submerged && e.kind != EnemyKind::Murasaki;
        for enemy in enemies().filter(round) {
            let wide = match enemy.kind {
                EnemyKind::Bragar => 2.6,
                EnemyKind::Akane => 1.7,
                EnemyKind::Slime | EnemyKind::Wolf | EnemyKind::Leech | EnemyKind::Viper => 1.2,
                EnemyKind::Boar => 1.3,
                EnemyKind::Stag => 2.2,
                EnemyKind::Toad => 1.4,
                kind if kind.vassal().is_some() => 1.6,
                _ => 1.0,
            };
            if enemy.crowned() {
                aura::crown(enemy.pos, session.clock);
            }
            let wide = wide * enemy.scale();
            // A sombra encolhe com a altura do salto.
            self.shadow(
                enemy.pos,
                wide * (1.0 - enemy.height().unwrap_or(0.0) * 0.45),
            );
        }
        for (_, body) in &bodies {
            match body {
                Body::Thing(thing) => self.thing(thing, &seen, session.clock),
                // O redemoinho usa o mesmo quadro do arco, que tem 120×88 pixels no mundo.
                Body::Portal(to, x, base) => {
                    if let Some(row) = gate_row(*to) {
                        let step = if world.map.portal_open(*to) {
                            1 + session.clock / 7 % 4
                        } else {
                            5
                        };
                        let frame = row * 6 + step;
                        self.sprite(Sheet::Gates, frame, x - 60.0, base - 84.0, Look::default());
                    }
                }
                Body::Gate(x, y) => {
                    let hers = world.place == Place::Nest;
                    let sheet = if hers { Sheet::Keep } else { Sheet::Walls };
                    self.sprite(sheet, 6, *x, *y, Look::default());
                }
                Body::Bars(x, y) => self.sprite(Sheet::Keep, 6, *x, *y, Look::default()),
                Body::Object { sheet, frame, at } => {
                    if *sheet == Sheet::People {
                        self.shadow(*at, 1.0);
                    }
                    self.sprite(*sheet, *frame, at.x - 16.0, at.y - 22.0, Look::default());
                }
                Body::Enemy(enemy) => self.enemy(session, enemy),
                Body::Fallen(farewell) => farewell.stand(world.player.pos, &self.sprites),
                Body::Block(n) => {
                    if let Some(rampart) = &world.rampart {
                        aura::block(rampart, *n, &self.sprites);
                    }
                }
                Body::Thorns(thorn) if thorn.kind != Burst::Blood => {
                    // O fogo e o veneno tremem enquanto estão altos.
                    let step = match thorn.up {
                        0..3 => 0,
                        up if up + 4 > THORN_UP => 0,
                        up => 1 + up / 3 % 2,
                    };
                    let look = Look {
                        scale: thorn.radius / 13.0,
                        ..Look::default()
                    };
                    let (x, y) = (thorn.pos.x - 16.0, thorn.pos.y - 22.0);
                    let (sheet, frame) = match thorn.kind {
                        // Brotam, ficam altas e murcham.
                        Burst::Root if thorn.up < 3 => (Sheet::Roots, 1),
                        Burst::Root if thorn.up + 4 > THORN_UP => (Sheet::Roots, 3),
                        Burst::Root => (Sheet::Roots, 2),
                        Burst::Venom => (Sheet::Bursts, 3 + step),
                        _ => (Sheet::Bursts, step),
                    };
                    self.sprite(sheet, frame, x, y, look);
                }
                Body::Blaze(blaze, side) => {
                    // Uma chama no meio e duas dos lados, que baixam antes de apagar.
                    let x = blaze.pos.x + *side as f32 * blaze.radius * 0.55;
                    let step = (session.clock + (*side + 1) as u32 * 5) / 6 % 2;
                    let frame = if blaze.left < 20 { 0 } else { 1 + step };
                    let scale = if *side == 0 { 0.95 } else { 0.75 };
                    let look = Look { scale, ..Look::default() };
                    self.sprite(Sheet::Bursts, frame, x - 16.0, blaze.pos.y - 20.0, look);
                }
                Body::Thorns(thorn) => {
                    // Sobem de uma vez e afundam no fim.
                    let frame = match thorn.up {
                        0..2 => 0,
                        2..4 => 1,
                        up if up + 4 > THORN_UP => 3,
                        _ => 2,
                    };
                    let (x, y) = (thorn.pos.x - 16.0, thorn.pos.y - 21.0);
                    self.sprite(Sheet::Hemo, THORNS + frame, x, y, Look::default());
                }
                Body::Drop(drop) => self.drop(drop, session.clock),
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
        if matches!(thing.sheet, Sheet::Trees | Sheet::GardenTrees) {
            // As copas balançam em ondas de vento.
            look.turn = (clock as f32 / 58.0 - x / 90.0).sin() * 0.011;
            look.pivot = Some(vec2(x + thing.sheet.size().x / 2.0, thing.base));
        }
        self.sprite(thing.sheet, thing.frame, x, y, look);
        if thing.sheet == Sheet::Toxic && thing.frame == BOWL {
            let frame = (clock / 6 + x as u32) % 6;
            let source = Rect::new((frame + 2) as f32 * 64.0 + 12.0, 8.0, 40.0, 36.0);
            let to = Rect::new(x + 6.0, y - 2.0, 20.0, 18.0);
            self.sprites.piece(Sheet::Toxic, source, to, WHITE);
        }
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

    /// Os avisos dos inimigos das áreas: a corrida, o coice, a mira e o fogo por acender. Com
    /// `rings`, só os contornos, que passam por cima dos efeitos do jogador.
    fn beast_warnings(&self, session: &Session, rings: bool) {
        let world = &session.world;
        for enemy in &world.enemies {
            let def = world.data.foe(enemy);
            let EnemyState::Windup { left } = enemy.state else { continue };
            let grown = |all: f32| 1.0 - left as f32 / ticks(all) as f32;
            if let Some(kick) = def.kick.filter(|_| enemy.stag_move() == Some(StagMove::Kick)) {
                aura::kick(enemy.pos, enemy.dir, kick.reach, grown(kick.windup_s), rings);
            } else if let Some(dir) = enemy.charge_dir() {
                let (size, grown) = ((def.lunge, def.size), grown(def.windup_s));
                if rings {
                    aura::lane_ring(enemy.pos, dir, size, grown);
                } else {
                    aura::lane(enemy.pos, dir, size, grown, session.clock);
                }
            } else if let Some((from, to, locked)) = world.aim_line(enemy) {
                aura::aim(from, to, locked);
            }
        }
        for blaze in &world.blood.blazes {
            let grown = 1.0 - blaze.wait as f32 / blaze.warned.max(1) as f32;
            if blaze.wait == 0 {
                aura::embers(blaze.pos, blaze.radius, FIRE);
            } else if rings {
                aura::danger_ring(blaze.pos, blaze.radius, grown, FIRE);
            } else {
                aura::danger(blaze.pos, blaze.radius, grown, session.clock, FIRE);
            }
        }
    }

    /// Mostra no chão até onde vão os ataques especiais e o tremor de Bragar.
    fn warnings(&self, session: &Session, stage: &Stage) {
        let world = &session.world;
        for enemy in world.enemies.iter().filter(|e| e.tricking()) {
            let trick = world.data.foe(enemy).trick;
            let reach = trick.map_or(world.data.boss.leap_radius, |t| t.reach);
            let region = stage.scenery.region(enemy.pos.x, enemy.pos.y);
            let bright = matches!(region, Region::Garden | Region::Palace);
            aura::trick_mark(enemy, reach, session.clock, bright);
            if let (true, Some(trick), EnemyState::Windup { left }) =
                (enemy.kind.thrusts(), trick, enemy.state)
            {
                let grown = 1.0 - left as f32 / ticks(trick.windup_s) as f32;
                aura::lane(
                    enemy.pos,
                    enemy.dir,
                    (trick.reach, 7.0),
                    grown,
                    session.clock,
                );
            }
        }
        for thorn in world.blood.thorns.iter().filter(|t| t.wait > 0) {
            let grown = 1.0 - thorn.wait as f32 / thorn.warned.max(1) as f32;
            let color = aura::burst_color(thorn.kind);
            aura::danger(thorn.pos, thorn.radius, grown, session.clock, color);
        }
        self.beast_warnings(session, false);
        let Some(boss) = &world.boss else { return };
        let found = world.enemies.iter().find(|e| e.kind == boss.kind);
        let Some(body) = found else { return };
        serpent::warnings(world, session.clock);
        let dives = body.submerged && body.kind == EnemyKind::Akane;
        if let (true, EnemyState::Windup { left }) = (dives, body.state) {
            let akane = &world.data.akane;
            let grown = 1.0 - left as f32 / ticks(akane.dive_rise_s) as f32;
            aura::danger(body.mark, akane.dive_radius, grown, session.clock, LIFE);
        }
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

    /// Re-desenha os contornos dos círculos de perigo acima dos ataques do jogador para que
    /// nenhum efeito do jogador esconda um aviso inimigo.
    fn warning_rings(&self, session: &Session, stage: &Stage) {
        let world = &session.world;
        for enemy in world.enemies.iter().filter(|e| e.tricking()) {
            let trick = world.data.foe(enemy).trick;
            let reach = trick.map_or(world.data.boss.leap_radius, |t| t.reach);
            let region = stage.scenery.region(enemy.pos.x, enemy.pos.y);
            let bright = matches!(region, Region::Garden | Region::Palace);
            aura::trick_ring(enemy, reach, bright);
            if let (true, Some(trick), EnemyState::Windup { left }) =
                (enemy.kind.thrusts(), trick, enemy.state)
            {
                let grown = 1.0 - left as f32 / ticks(trick.windup_s) as f32;
                aura::lane_ring(enemy.pos, enemy.dir, (trick.reach, 7.0), grown);
            }
        }
        for thorn in world.blood.thorns.iter().filter(|t| t.wait > 0) {
            let grown = 1.0 - thorn.wait as f32 / thorn.warned.max(1) as f32;
            let color = aura::burst_color(thorn.kind);
            aura::danger_ring(thorn.pos, thorn.radius, grown, color);
        }
        self.beast_warnings(session, true);
        // Os avisos de Murasaki voltam por cima só quando um golpe do jogador pode tapá-los.
        // Os rastros do bastão, das adagas e dos punhos também chegam longe o bastante para tapar.
        let casting = matches!(&world.player.action, Action::Attack(a)
            if matches!(a.mv, Move::Skill(_))
                || matches!(a.kind, SwordKind::Daggers | SwordKind::Pole | SwordKind::Fists));
        let blast = |fx: &Fx| matches!(fx.kind, FxKind::Class(_) | FxKind::Blast { .. } | FxKind::Quake { .. });
        let armed = matches!(world.player.sword(), Some(SwordId::FimDeTarde | SwordId::VelaDeOsso));
        if casting || armed || world.enemies.iter().any(Enemy::frozen)
            || !world.waves.is_empty() || session.fx.iter().any(blast)
        {
            serpent::warnings(world, session.clock);
        }
        let Some(boss) = &world.boss else { return };
        let Some(body) = world.enemies.iter().find(|e| e.kind == boss.kind) else {
            return;
        };
        let dives = body.submerged && body.kind == EnemyKind::Akane;
        if let (true, EnemyState::Windup { left }) = (dives, body.state) {
            let akane = &world.data.akane;
            let grown = 1.0 - left as f32 / ticks(akane.dive_rise_s) as f32;
            aura::danger_ring(body.mark, akane.dive_radius, grown, LIFE);
        }
        if let (BossMove::Tremor, EnemyState::Windup { left }) = (boss.move_, body.state) {
            let radius = world.data.boss.tremor_radius;
            let grow = 1.0 - (left as f32 / 40.0).min(1.0);
            draw_circle_lines(body.pos.x, body.pos.y, radius, 1.5, LIFE);
            draw_circle_lines(body.pos.x, body.pos.y, radius * grow, 1.0, GOLD);
        }
    }

    /// O círculo no meio do trono, onde se chama Akane ou Murasaki de novo.
    fn summoning(&self, session: &Session) {
        let world = &session.world;
        let calls = [
            (Marker::Clearing, LIFE),
            (Marker::Throne, aura::VIOLET),
            (Marker::Arena, ORANGE),
        ];
        let mut calls = calls.into_iter();
        let found = calls.find_map(|(marker, color)| Some((world.map.first(marker)?, color)));
        let Some((at, color)) = found else {
            return;
        };
        if !world.rematch_ready() {
            return;
        }
        let beat = 0.75 + (session.clock as f32 / 18.0).sin() * 0.25;
        let ink = |a: f32| Color {
            a: a * beat,
            ..color
        };
        draw_circle(at.x, at.y, 15.0, ink(0.22));
        draw_circle_lines(at.x, at.y, 15.0, 1.5, ink(0.95));
        draw_circle_lines(at.x, at.y, 11.0, 0.8, ink(0.8));
        // Dois triângulos que giram devagar.
        for turn in [0.0, PI] {
            let start = session.clock as f32 / 160.0 + turn;
            let corner = |n: usize| {
                let angle = start + n as f32 * PI * 2.0 / 3.0;
                (at.x + angle.cos() * 11.0, at.y + angle.sin() * 11.0)
            };
            for n in 0..3 {
                let (from, to) = (corner(n), corner(n + 1));
                draw_line(from.0, from.1, to.0, to.1, 0.8, ink(0.8));
            }
        }
    }

    fn pools(&self, session: &Session) {
        for pool in &session.world.blood.pools {
            let step = session.clock / 8 % 4;
            let frame = if pool.bubbling { BUBBLES + step } else { step };
            let look = Look {
                tint: Color {
                    a: (pool.left as f32 / 90.0).min(1.0),
                    ..WHITE
                },
                ..Look::default()
            };
            let (x, y) = (pool.pos.x - 16.0, pool.pos.y - 16.0);
            self.sprite(Sheet::Hemo, frame, x, y, look);
        }
    }

    /// Quem está bebendo e de quais poças.
    fn drinking(&self, session: &Session) {
        let world = &session.world;
        for enemy in &world.enemies {
            let EnemyState::Windup { .. } = enemy.state else {
                continue;
            };
            if enemy.kind == EnemyKind::Leech && enemy.tricking() {
                aura::stream(enemy.mark, enemy.pos, session.clock);
            }
            if enemy.kind == EnemyKind::Matron && enemy.tricking() {
                for pool in world.blood.near(enemy.pos, MATRON_CUP) {
                    aura::stream(pool, enemy.pos, session.clock);
                }
            }
            let boss = world.boss.as_ref().filter(|b| b.kind == enemy.kind);
            if let Some(boss) = boss.filter(|b| b.move_ == BossMove::Drink) {
                for pool in boss.cup(enemy, &world.data.akane, &world.blood) {
                    aura::stream(pool, enemy.pos, session.clock);
                }
            }
        }
    }

    fn enemy(&self, session: &Session, enemy: &Enemy) {
        let clock = session.clock + enemy.id * 7;
        if enemy.submerged {
            if enemy.kind == EnemyKind::Viper {
                // Só os olhos ficam de fora, e piscam de vez em quando.
                let frame = if clock % 190 > 180 {
                    10
                } else {
                    7 + clock / 18 % 3
                };
                let (x, y) = (enemy.pos.x - 16.0, enemy.pos.y - 24.0);
                self.sprite(Sheet::Viper, frame, x, y, Look::default());
            }
            return;
        }
        if enemy.kind == EnemyKind::Murasaki {
            let white = session.flash.contains_key(&enemy.id);
            serpent::head(&session.world, enemy, white, clock, &self.sprites);
            return;
        }
        let moving = matches!(enemy.state, EnemyState::Chase | EnemyState::Return { .. });
        let striking = matches!(enemy.state, EnemyState::Strike { .. });
        let preparing = matches!(enemy.state, EnemyState::Windup { .. });
        let boss = session.world.boss.as_ref();
        let boss = boss.filter(|b| b.kind == enemy.kind);
        let boss_move = boss.map(|b| b.move_);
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
                    () if preparing
                        && matches!(boss_move, Some(BossMove::Tremor | BossMove::Embers)) =>
                    {
                        14
                    }
                    () if preparing => 8,
                    () if striking && boss_move == Some(BossMove::Charge) => 13,
                    () if enemy.airborne() => 13,
                    () if striking
                        && matches!(boss_move, Some(BossMove::Tremor | BossMove::Embers)) =>
                    {
                        10
                    }
                    () if striking => 9 + clock / 5 % 2,
                    () if enemy.guarding => 11,
                    () if moving => 4 + clock / 9 % 4,
                    () => clock / 18 % 4,
                };
                (Sheet::Bragar, frame)
            }
            EnemyKind::Leech => {
                let frame = match () {
                    () if enemy.stunned() => 8,
                    () if preparing && enemy.tricking() => 6 + clock / 8 % 2,
                    () if preparing => 4,
                    () if striking => 5,
                    () if moving => clock / 6 % 4,
                    () => clock / 16 % 4,
                };
                (Sheet::Leech, frame)
            }
            EnemyKind::Viper => {
                let frame = match () {
                    () if enemy.stunned() => 6,
                    () if preparing => 4,
                    () if striking => 5,
                    () if moving => clock / 6 % 4,
                    () => clock / 15 % 4,
                };
                (Sheet::Viper, frame)
            }
            EnemyKind::Toad => {
                let frame = match enemy.state {
                    _ if enemy.stunned() => 7,
                    EnemyState::Windup { left } if enemy.tricking() => {
                        // Incha em pulsos cada vez mais rápidos.
                        4 + session.clock / if left > 24 { 8 } else { 3 } % 2
                    }
                    _ if preparing => 2,
                    _ if striking && enemy.tricking() => 6,
                    _ if striking => 3,
                    EnemyState::Recover { left } if left > 24 => 6,
                    _ if moving => [0, 2, 3, 2][(clock / 7 % 4) as usize],
                    _ => clock / 22 % 2,
                };
                (Sheet::Toad, frame)
            }
            EnemyKind::Acolyte => {
                let frame = match () {
                    () if enemy.stunned() => 10,
                    () if preparing => 8,
                    () if striking => 9,
                    () if moving => 4 + clock / 8 % 4,
                    () => clock / 16 % 4,
                };
                (Sheet::Acolyte, frame)
            }
            EnemyKind::Guard
            | EnemyKind::Scaled
            | EnemyKind::Warden
            | EnemyKind::Bellows
            | EnemyKind::Matron
            | EnemyKind::HighAcolyte
            | EnemyKind::Apothecary
            | EnemyKind::Captain
            | EnemyKind::Gardener => {
                let frame = match () {
                    () if enemy.stunned() => 11,
                    () if preparing => 9,
                    () if striking => 10,
                    () if enemy.guarding => 8,
                    () if moving => 4 + clock / 8 % 4,
                    () => clock / 17 % 4,
                };
                (soldier(enemy.kind), frame)
            }
            EnemyKind::Akane => {
                let part = boss.map_or(0, |b| b.part as u32);
                let frame = match boss_move {
                    _ if enemy.stunned() => 15,
                    Some(BossMove::Drink) if enemy.attacking() => 11,
                    Some(BossMove::Dive) if preparing => 10,
                    Some(BossMove::Dive) if striking => 11,
                    Some(BossMove::Blade) if preparing => 12,
                    Some(BossMove::Blade) if striking => 13 + part % 2,
                    Some(BossMove::Thorns | BossMove::Rain | BossMove::Moon) if striking => 10,
                    _ if preparing => 8,
                    _ if striking => 9,
                    _ if moving => 4 + clock / 9 % 4,
                    _ => clock / 18 % 4,
                };
                (Sheet::Akane, frame)
            }
            EnemyKind::Boar => {
                let frame = match () {
                    () if enemy.stunned() => 11,
                    () if preparing => 9,
                    () if striking => [8, 10][(clock / 5 % 2) as usize],
                    () if moving => 4 + clock / 6 % 4,
                    () => clock / 18 % 4,
                };
                (Sheet::Boar, frame)
            }
            EnemyKind::BoneArcher | EnemyKind::Lantern => {
                let frame = match () {
                    () if enemy.stunned() => 11,
                    () if enemy.hopping() => 8,
                    () if preparing => 9,
                    () if striking => 10,
                    () if moving => 4 + clock / 8 % 4,
                    () => clock / 16 % 4,
                };
                let archer = enemy.kind == EnemyKind::BoneArcher;
                (if archer { Sheet::BoneArcher } else { Sheet::Lantern }, frame)
            }
            EnemyKind::Stag => {
                let frame = match (enemy.stag_move(), preparing) {
                    _ if enemy.stunned() => 15,
                    (Some(StagMove::Charge), true) => 8,
                    (Some(StagMove::Charge), false) => 9 + clock / 6 % 2,
                    (Some(StagMove::Kick), true) => 11,
                    (Some(StagMove::Kick), false) => 12,
                    (Some(StagMove::Roots), true) => 13,
                    (Some(StagMove::Roots), false) => 14,
                    _ if moving => 4 + clock / 8 % 4,
                    _ => clock / 18 % 4,
                };
                (Sheet::Stag, frame)
            }
            // Desenhada à parte, no começo desta função.
            EnemyKind::Murasaki => return,
        };
        let mut look = Look {
            flip_x: enemy.dir.x > 0.0,
            white: session.flash.contains_key(&enemy.id),
            ..Look::default()
        };
        // Os chefes são grandes: quem luta atrás deles continua visível.
        let gap = enemy.pos - session.world.player.pos;
        let hides = match enemy.kind {
            EnemyKind::Bragar => gap.x.abs() < 24.0 && (0.0..46.0).contains(&gap.y),
            EnemyKind::Akane => gap.x.abs() < 14.0 && (0.0..30.0).contains(&gap.y),
            EnemyKind::Stag => gap.x.abs() < 24.0 && (0.0..40.0).contains(&gap.y),
            kind if kind.vassal().is_some() => gap.x.abs() < 13.0 && (0.0..28.0).contains(&gap.y),
            _ => false,
        };
        if hides {
            look.tint.a = 0.55;
        }
        // No mergulho, afunda na poça até sumir e sai dela de uma vez.
        if boss_move == Some(BossMove::Dive) {
            let akane = &session.world.data.akane;
            look.sunk = match enemy.state {
                EnemyState::Windup { left } => 1.0 - left as f32 / ticks(akane.dive_sink_s) as f32,
                EnemyState::Strike { left } => {
                    (left as f32 / ticks(akane.dive_s) as f32 * 2.0 - 1.0).max(0.0)
                }
                _ => 0.0,
            }
            .clamp(0.0, 1.0)
                * 38.0;
        }
        // O pé fica no meio do quadro, a uma altura própria de cada folha.
        let foot = match enemy.kind {
            EnemyKind::Bragar => 73.0,
            EnemyKind::Akane => 44.0 - look.sunk,
            _ if sheet.size().y > 50.0 => 44.0,
            _ => 28.0,
        };
        let x = enemy.pos.x - sheet.size().x / 2.0;
        let jump = if enemy.kind == EnemyKind::Bragar {
            46.0
        } else {
            30.0
        };
        let mut lift = enemy.height().unwrap_or(0.0) * jump;
        let mut at = vec2(x, enemy.pos.y + 4.0 - foot);
        if let (EnemyKind::Toad, false, EnemyState::Strike { left }) =
            (enemy.kind, enemy.tricking(), enemy.state)
        {
            let def = session.world.data.foe(enemy);
            lift = (left as f32 / ticks(def.lunge_s) as f32 * PI).sin() * 9.0;
        }
        if enemy.kind == EnemyKind::Viper && striking {
            // Esticada, aponta para onde vai. O corpo fica embaixo do meio do quadro.
            let turn = enemy.dir.y.atan2(enemy.dir.x);
            look.turn = if look.flip_x { turn } else { turn - PI };
            at += vec2(look.turn.sin(), 1.0 - look.turn.cos()) * 8.0;
        }
        let scale = enemy.scale();
        // O desenho muda em volta do meio: ajusta para o pé continuar no lugar.
        look.scale = scale;
        at.y -= (foot - sheet.size().y / 2.0) * (scale - 1.0);
        self.sprite(sheet, frame, at.x, at.y - lift, look);
    }

    fn enemy_signs(&self, session: &Session, enemy: &Enemy) {
        let (x, y) = (enemy.pos.x.round(), enemy.pos.y.round());
        let boss = enemy.kind.boss();
        let tall = enemy.scale();
        let head = y - tall
            * match enemy.kind {
                _ if enemy.submerged => 8.0,
                EnemyKind::Bragar => 54.0,
                EnemyKind::Akane => 34.0,
                EnemyKind::Murasaki => 28.0,
                EnemyKind::Slime | EnemyKind::Wolf | EnemyKind::Leech => 13.0,
                EnemyKind::Boar => 16.0,
                EnemyKind::BoneArcher | EnemyKind::Lantern => 25.0,
                EnemyKind::Stag => 46.0,
                EnemyKind::Viper => 17.0,
                kind if kind.vassal().is_some() => 32.0,
                EnemyKind::Gardener => 27.0,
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
        let def = session.world.data.foe(enemy);
        // Os guardas de castelo, os campeões e os líderes têm a barra no alto da tela.
        if boss || enemy.kind.vassal().is_some() || enemy.crowned() {
            return;
        }
        let w = (16.0 * tall).round();
        if enemy.hp < def.hp {
            bar(x - w / 2.0, y + 5.0, w, 3.0, enemy.hp / def.hp, LIFE);
        }
        if !enemy.small() && enemy.posture < def.posture && !enemy.stunned() {
            bar(
                x - w / 2.0,
                y + 7.0,
                w,
                3.0,
                enemy.posture / def.posture,
                GOLD,
            );
        }
    }

    fn player(&self, session: &Session) {
        let player = &session.world.player;
        if class_fx::hidden(player) { return }
        let (mut view, mut flip_x) = view_of(player.facing);
        // A pirueta mostra o corpo por todos os lados.
        if let (Action::Dodge { t, .. }, Some(SwordId::EspinhoDaRainha)) =
            (&player.action, player.sword())
        {
            (view, flip_x) = dodges::spin(*t);
        }
        let row = (art::player_row(player.class) * 3 + view) * PLAYER_ROW;
        let (x, mut y) = (player.pos.x - 16.0, player.pos.y - 24.0 - lift(player));
        let mut look = Look {
            flip_x,
            ..Look::default()
        };
        let col = match &player.action {
            Action::Free if player.walking => 4 + session.clock / 5 % 6,
            Action::Free => session.clock / 15 % 4,
            Action::Drink { .. } if player.walking => 4 + session.clock / 5 % 6,
            Action::Drink { .. } => session.clock / 15 % 4,
            Action::Charge { .. } => 10,
            Action::Guard { .. } | Action::Thorns { .. } => 13,
            Action::Attack(a) => match a.phase() {
                Phase::Windup => 10,
                Phase::Active => 11,
                Phase::Recovery => 12,
            },
            Action::Dodge { t, .. } => {
                let pose = dodges::pose(player.sword(), *t);
                look.turn = if flip_x { -pose.turn } else { pose.turn };
                look.tint.a = pose.alpha;
                look.sunk = pose.sunk;
                y += pose.down();
                pose.col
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
        if let Action::Dodge { t, dir } = &player.action {
            dodges::wake(player, *t, *dir, &self.sprites);
            self.ghosts(player, *t, row + col, look, y);
        }
        // As faixas não são uma arma na mão: ficam nas duas mãos do corpo.
        let bare = player.sword() == Some(SwordId::MaosVazias);
        let wraps = |back| {
            if player.alive() {
                wraps::draw(player, (view, col, flip_x), vec2(x, y), back);
            }
        };
        // Bebendo, o frasco toma o lugar da espada.
        let sipping = matches!(player.action, Action::Drink { .. });
        let sword = player.sword().filter(|_| !bare && !sipping).zip(sword_angle(player));
        gauges::ward_rim(player, &self.sprites, row + col, (x, y), look, session.clock);
        wraps(true);
        if let (Some((id, angle)), 2) = (sword, view) {
            self.sword(player, id, angle);
        }
        // De costas, o frasco fica atrás do corpo, como a espada.
        if view == 2 {
            gauges::drinking(player, hand(player), &self.sprites);
        }
        self.sprite(Sheet::Player, row + col, x, y, look);
        if view != 2 {
            gauges::drinking(player, hand(player), &self.sprites);
        }
        if let (Some((id, angle)), 0 | 1) = (sword, view) {
            self.sword(player, id, angle);
        }
        wraps(false);
        if bare && player.focus > 0 {
            let hand = hand(player);
            let tip = hand + Vec2::from_angle(angle_of(player.facing)) * 7.0;
            aura::edge(hand, tip, player.focus, session.clock, &self.sprites);
        }
        if let (Some((_, angle)), 1..) = (sword, player.focus) {
            let hand = hand(player);
            let angle = melee_fx::held(player, hand).map_or(angle, |(held, _)| held);
            let tip = hand + Vec2::from_angle(angle) * 27.0;
            aura::edge(hand, tip, player.focus, session.clock, &self.sprites);
        }
    }

    /// Rastros, espinhos e brilhos dos golpes, sem a sombra do lugar.
    fn strikes(&self, session: &Session) {
        serpent::breath(&session.world, session.clock);
        self.drinking(session);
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
                WaveKind::Arrow | WaveKind::Kunai | WaveKind::Orb | WaveKind::Gust => {
                    class_fx::wave(&self.sprites, wave, player, session.clock);
                    continue;
                }
                WaveKind::Dagger => {
                    melee_fx::flying_dagger(&self.sprites, player, wave, session.clock);
                    continue;
                }
                WaveKind::Shard => {
                    let (x, y) = (wave.pos.x, wave.pos.y - 5.0);
                    aura::icon(&self.sprites, aura::SHARD, x, y, 0.8, spin, 1.0);
                    continue;
                }
                WaveKind::Serpent => {
                    serpent::living(wave.pos, wave.dir, session.clock, &self.sprites);
                    continue;
                }
                WaveKind::Tide => {
                    aura::tide(wave.pos, wave.dir, session.clock, wave.grow());
                    continue;
                }
                WaveKind::Risco => {
                    let time = session.clock as f32 / 60.0;
                    aura::risco(wave.pos, wave.dir, RISCO_RADIUS, time, wave.effect());
                    continue;
                }
                WaveKind::LaminaRubra => {
                    let time = session.clock as f32 / 60.0;
                    aura::lamina_rubra(wave.pos, wave.dir, LAMINA_RUBRA_RADIUS, time, wave.effect());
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
            match shot.kind {
                ShotKind::Crescent => {
                    let tint = Color::new(1.0, 0.55, 0.85, 1.0);
                    self.crescent(shot.pos, shot.dir, ahead, SwordId::LuaPartida, tint);
                }
                ShotKind::Bone => {
                    let look = Look { turn: ahead, ..Look::default() };
                    let (x, y) = (shot.pos.x - 8.0, shot.pos.y - 5.0 - 8.0);
                    self.sprite(Sheet::BoneArrow, session.clock / 6 % 2, x, y, look);
                }
                ShotKind::Lance => {
                    let look = Look {
                        turn: ahead,
                        ..Look::default()
                    };
                    let (x, y) = (shot.pos.x - 16.0, shot.pos.y - 5.0 - 16.0);
                    let frame = LANCE + session.clock / 4 % 2;
                    self.sprite(Sheet::Hemo, frame, x, y, look);
                }
            }
        }
        // Os globos de veneno voam da boca dela até a marca.
        let world = &session.world;
        let her = world.enemies.iter().find(|e| e.kind == EnemyKind::Murasaki);
        for thorn in world.blood.thorns.iter().filter(|t| t.wait > 0) {
            if let (Some(her), Burst::Venom) = (her, thorn.kind) {
                let flown = 1.0 - thorn.wait as f32 / thorn.warned.max(1) as f32;
                serpent::glob(her.pos, thorn.pos, flown);
            }
        }
        for enemy in &session.world.enemies {
            // O giro do esqueleto fecha um círculo.
            let EnemyState::Strike { left } = enemy.state else {
                continue;
            };
            let blade = |b: &&Boss| b.kind == enemy.kind && b.move_ == BossMove::Blade;
            if session.world.boss.as_ref().filter(blade).is_some() {
                // O corte da lâmina de sangue.
                let reach = enemy.dir * 24.0;
                let ahead = enemy.dir.y.atan2(enemy.dir.x);
                let tint = Color::new(1.0, 0.45, 0.45, 1.0);
                let row = SwordId::EspinhoDaRainha;
                self.crescent(enemy.pos + reach, enemy.dir, ahead, row, tint);
            }
            let def = session.world.data.foe(enemy);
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
            Action::Thorns { t, .. } => aura::rose_storm(player.pos, *t, &self.sprites),
            Action::Attack(attack) => self.slash(session, attack),
            Action::Charge { .. } if player.glinting() => {
                if let Some(angle) = sword_angle(player) {
                    let reach = if player.sword() == Some(SwordId::FimDeTarde) { 15.0 } else { 27.0 };
                    let tip = hand(player) + Vec2::from_angle(angle) * reach;
                    let (x, y) = (tip.x - 8.0, tip.y - 8.0);
                    let look = Look {
                        scale: 1.5,
                        ..Look::default()
                    };
                    self.sprite(Sheet::Fx, GLINT_FRAME, x, y, look);
                }
            }
            Action::Charge { .. } => {
                melee_fx::charging(&self.sprites, player, hand(player), session.clock);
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
        self.sprite(Sheet::Slash, art::trail_row(row) * SLASH_ROW + 2, x, y, look);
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
            Move::Skill(SkillId::PassoCortante | SkillId::Investida) => 1.0,
            Move::Heavy if attack.stabs() => 1.0,
            Move::Branch(Branch::Shoulder | Branch::Skewer) => 1.0,
            Move::Branch(Branch::Retreat) => -1.0,
            Move::Finisher => 1.0,
            _ if melee_fx::lunges(attack) => 1.0,
            _ => return,
        };
        if attack.phase() != Phase::Active && !melee_fx::lunges(attack) {
            return;
        }
        let color = match attack.mv {
            Move::Skill(id) => aura::color_of(id.sword().unwrap_or(attack.sword)),
            _ => player.sword().map_or(SKY, |id| melee_fx::color(player, id)),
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
            let y = player.pos.y - 24.0 - dir.y * back - melee_fx::lift(attack);
            self.sprite(Sheet::Player, frame, x, y, ghost);
        }
    }

    /// Vultos da esquiva, que nunca ficam atrás de onde ela começou.
    fn ghosts(&self, player: &Player, t: u32, frame: u32, look: Look, y: f32) {
        let Action::Dodge { dir, .. } = &player.action else {
            return;
        };
        let (count, apart) = dodges::pose(player.sword(), t).ghosts;
        let gone = t as f32 / ticks(DODGE_S) as f32 * DODGE_DISTANCE;
        let color = player.sword().map_or(SKY, |id| melee_fx::color(player, id));
        for i in (1..=count).rev() {
            let back = i as f32 * apart;
            if back > gone {
                continue;
            }
            let a = 0.60 - i as f32 * 0.12;
            let ghost = Look {
                tint: Color { a, ..color },
                white: true,
                ..look
            };
            let x = player.pos.x - 16.0 - dir.x * back;
            self.sprite(Sheet::Player, frame, x, y - dir.y * back, ghost);
        }
    }

    /// A espada gira em volta da mão, que fica no cabo.
    fn sword(&self, player: &Player, id: SwordId, angle: f32) {
        // Na estocada, a mão acompanha a ponta.
        let push = match &player.action {
            Action::Attack(a) if a.stabs() => {
                // A lança corre mais na mão.
                let lance = a.kind == SwordKind::Lance;
                match (0.0..=1.4).contains(&a.cut()) {
                    true if lance => 11.0,
                    true => 6.0,
                    false if lance => -7.0,
                    false => -3.0,
                }
            }
            _ => 0.0,
        };
        // O cabo está a 8 pixels do começo do desenho e o meio, a 12 da mão.
        let center = hand(player) + Vec2::from_angle(angle) * (12.0 + push);
        // As adagas, o bastão e os punhos se movem de um jeito só deles.
        let (angle, center) =
            melee_fx::held(player, hand(player)).unwrap_or((angle, center));
        // Com uma adaga no ar, a mão fica só com a outra.
        let sunk = melee_fx::crop(player, id);
        let flip_y = angle.cos() < -0.01;
        let look = Look {
            turn: angle,
            flip_y,
            sunk,
            pivot: Some(vec2(snap(center.x - 20.0) + 20.0, snap(center.y - 8.0) + 8.0)),
            ..Look::default()
        };
        self.sprite(
            Sheet::Swords,
            art::sword_frame(id, player.realm_of(id)),
            center.x - 20.0,
            // Espelhado, o pedaço cortado fica em cima.
            center.y - 8.0 + if flip_y { sunk } else { 0.0 },
            look,
        );
    }

    /// O rastro do corte ou da estocada.
    fn slash(&self, session: &Session, attack: &AttackState) {
        let player = &session.world.player;
        // As armas de perto do viajante contam o tempo do rastro por conta própria.
        let area = attack.area(session.world.data.sword(attack.sword));
        if melee_fx::slash(&self.sprites, player, area, attack) {
            return;
        }
        let cut = attack.cut();
        if !(0.0..1.7).contains(&cut) || cut == 0.0 {
            return;
        }
        if attack.mv == Move::Branch(Branch::Kick) {
            return class_fx::kick(player, cut);
        }
        // Um disparo não deixa rastro de corte.
        if attack.shoots() || matches!(attack.mv, Move::Branch(Branch::Nova))
            || (attack.mv == Move::Finisher && attack.kind.shoots())
        {
            return;
        }
        if let Move::Skill(skill) = attack.mv {
            match skill {
                SkillId::CemPunhos => return class_fx::fists(&self.sprites, player, attack),
                SkillId::ChuvaDeFlechas | SkillId::PrisaoDeGelo => return,
                SkillId::Risco
                | SkillId::LaminaRubra
                | SkillId::Kunai
                | SkillId::TiroRecuado
                | SkillId::BolaDeFogo
                | SkillId::PalmaDeVento => return,
                SkillId::Roda | SkillId::Badalada | SkillId::Desafio | SkillId::Machadada => {
                    // Com o Pavio, o golpe só aparece quando a marca sai.
                    if attack.cast.form() != Some(ModId::Pavio) {
                        let t = (cut / 1.7).clamp(0.0, 1.0);
                        let effect = attack.cast.effect();
                        aura::area(skill, player.pos, player.facing.vec(), t, effect, attack.grow());
                    }
                    return;
                }
                _ => {}
            }
        }
        let reach = player
            .sword()
            .map_or(SLASH_REACH, |id| session.world.data.sword(id).reach);
        let angle = angle_of(player.facing);
        let mut look = Look {
            turn: angle,
            ..Look::default()
        };
        if attack.mv == Move::Skill(SkillId::PassoSombrio) {
            look.tint = aura::tinted(WHITE, attack.cast.effect());
        }
        let trail = match (attack.mv, player.sword()) {
            (Move::Skill(id), _) => art::trail_row(id.sword().unwrap_or(attack.sword)),
            _ if attack.gift == Gift::FullMoon => SwordId::LuaPartida as u32,
            _ if attack.crit && attack.gift != Gift::Blood => CRIT_TRAIL,
            (_, Some(id)) => art::trail_row(id),
            (_, None) => return,
        };
        let sweep = trail * SLASH_ROW + ((cut * 3.6) as u32).min(SLASH_ROW - 1);
        let (sheet, frame) = match (attack.mv, attack.kind) {
            (Move::Skill(SkillId::Tremor | SkillId::Roseira), _) => return,
            (Move::Skill(SkillId::MilPontos), _) => {
                if cut > 1.0 {
                    return;
                }
                // Cada estocada sai em um ângulo um pouco diferente.
                look.turn += [-0.22, 0.12, -0.05, 0.25][(attack.t / 4 % 4) as usize];
                (Sheet::Thrust, trail * THRUST_ROW + attack.t % 4)
            }
            (Move::Skill(SkillId::PassoCortante | SkillId::Investida), _) => {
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
            _ if attack.stabs() => {
                if attack.kind == SwordKind::Lance {
                    look.scale = 1.2;
                }
                if attack.heavy() || attack.mv == Move::Branch(Branch::Skewer) {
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
                        Gift::Blood => 1.2,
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

    fn effect(&self, fx: &Fx, player: &Player) {
        let step = |frames: u32| fx.age * frames / fx.kind.life();
        let (x, y) = (fx.pos.x - 8.0, fx.pos.y - 8.0);
        let rise = (fx.age as f32 * 0.6).min(10.0);
        match fx.kind {
            FxKind::Class(flash) => flash.draw(&self.sprites, fx.pos, fx.age),
            // O escudo acompanha quem o veste.
            FxKind::Ward(ward) => gauges::ward_effect(ward, fx.age, player),
            FxKind::Spark => {
                let half = Sheet::Hit.size() / 2.0;
                let mut tint = fx.sword.map_or(WHITE, |id| melee_fx::color(player, id));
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
                    Echo::Venom => (aura::VENOM, -9.0),
                    Echo::Ember => (ORANGE, 9.0),
                    Echo::Relic => (SKY, 9.0),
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
            FxKind::Embers { radius } => {
                // Brasas que voam em volta e se apagam.
                let t = fx.age as f32 / fx.kind.life() as f32;
                let far = radius * (1.0 - (1.0 - t).powi(3));
                let fade = |color: Color| Color {
                    a: 1.0 - t,
                    ..color
                };
                let (cx, cy) = (fx.pos.x, fx.pos.y - 5.0);
                draw_circle_lines(cx, cy, far, 2.0, fade(ORANGE));
                for k in 0..22 {
                    let way = Vec2::from_angle(k as f32 * 2.4);
                    let far = far * (0.6 + (k % 5) as f32 * 0.1);
                    let (px, py) = (cx + way.x * far, cy + way.y * far - t * 6.0);
                    draw_circle(px, py, 2.0, fade(ORANGE));
                    draw_circle(px, py, 1.0, fade(GOLD));
                }
            }
            // Fica no chão, desenhado antes de quem anda.
            FxKind::Hole => {}
            FxKind::Splash { radius, color } => {
                let t = fx.age as f32 / fx.kind.life() as f32;
                let grow = 1.0 - (1.0 - t).powi(3);
                let fade = |color: Color| Color {
                    a: 1.0 - t,
                    ..color
                };
                let (cx, cy) = (fx.pos.x, fx.pos.y);
                draw_circle_lines(cx, cy, radius * grow + 1.0, 2.5, fade(color));
                draw_circle_lines(cx, cy, radius * grow, 1.0, fade(WHITE));
                // Gotas que saltam e caem na borda.
                for k in 0..(radius * 0.5) as u32 {
                    let way = Vec2::from_angle(k as f32 * 2.4);
                    let far = radius * grow * (0.55 + (k % 4) as f32 * 0.16);
                    let high = (t * PI).sin() * (8.0 + (k % 3) as f32 * 5.0);
                    let (px, py) = (cx + way.x * far, cy + way.y * far * 0.8 - high);
                    draw_circle(px, py, 2.2, fade(DARK));
                    draw_circle(px, py, 1.5, fade(color));
                }
            }
            FxKind::Heal { amount } => {
                let text = format!("+{amount}");
                let y = fx.pos.y - 48.0 - rise;
                self.font
                    .centered(&text, fx.pos.x.round(), y.round(), aura::PINK);
            }
            FxKind::Finish => {
                // Dois riscos atravessam o alvo e afinam até sumir.
                let t = fx.age as f32 / fx.kind.life() as f32;
                let center = vec2(fx.pos.x, fx.pos.y - 6.0);
                let color = fx.sword.map_or(WHITE, |id| melee_fx::color(player, id));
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
            FxKind::Catch => {
                let t = fx.age as f32 / fx.kind.life() as f32;
                melee_fx::catch(&self.sprites, player, vec2(fx.pos.x, fx.pos.y), t);
            }
            FxKind::Flourish { sword } => {
                let t = fx.age as f32 / fx.kind.life() as f32;
                let target = vec2(fx.pos.x, fx.pos.y);
                melee_fx::flourish(&self.sprites, player, sword, target, t);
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
            FxKind::Blast { skill, dir, effect, grow } => {
                let t = fx.age as f32 / fx.kind.life() as f32;
                aura::area(skill, fx.pos, dir, t, effect, grow);
            }
            FxKind::Quake { radius } => {
                // Ondas grandes ficam mais transparentes para não esconder avisos inimigos.
                let alpha = (1.0 - ((radius - 24.0).max(0.0) / 50.0) * 0.35).clamp(0.60, 0.95);
                let look = Look {
                    scale: radius / TREMOR_RADIUS,
                    tint: Color { a: alpha, ..WHITE },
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

/// A folha de cada soldado dos castelos. Todas têm as mesmas doze poses.
fn soldier(kind: EnemyKind) -> Sheet {
    match kind {
        EnemyKind::Scaled => Sheet::Scaled,
        EnemyKind::Warden => Sheet::Warden,
        EnemyKind::Bellows => Sheet::Bellows,
        EnemyKind::Matron => Sheet::Matron,
        EnemyKind::HighAcolyte => Sheet::HighAcolyte,
        EnemyKind::Apothecary => Sheet::Apothecary,
        EnemyKind::Captain => Sheet::Captain,
        EnemyKind::Gardener => Sheet::Gardener,
        _ => Sheet::Guard,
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

/// Quanto o jogador sai do chão no salto do montante ou na Machadada.
fn lift(player: &Player) -> f32 {
    match &player.action {
        Action::Attack(a)
            if matches!(a.mv, Move::Branch(Branch::Leap) | Move::Skill(SkillId::Machadada)) =>
        {
            // `cut` vai de -1 a 0 na preparação, e a lâmina cai no 0.
            let done = (1.0 + a.cut()).clamp(0.0, 1.0);
            (done * PI).sin() * 11.0
        }
        Action::Attack(a) => melee_fx::lift(a),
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
        Action::Charge { .. } if player.draw().is_some() => Some(facing),
        Action::Attack(a) if a.shoots() || a.stabs() => Some(facing),
        Action::Attack(a) if a.mv == Move::Branch(Branch::Kick) => Some(facing - PI * 0.6),
        Action::Attack(a) => {
            let swing = (a.cut() + 0.15).clamp(0.0, 1.0);
            let angle = from + (to - from) * swing;
            let back = a.mv == Move::Light(2);
            Some(facing + if back { -angle } else { angle })
        }
        Action::Charge { .. } => Some(facing + from),
        Action::Guard { .. } | Action::Thorns { .. } => Some(facing - 0.4 * PI),
        Action::Free | Action::Drink { .. } => Some(match view_of(player.facing) {
            (1, true) => 0.16 * PI,
            (1, false) => 0.84 * PI,
            (2, _) => 0.30 * PI,
            _ => 0.70 * PI,
        }),
        Action::Dodge { t, dir } => {
            let ahead = dir.y.atan2(dir.x);
            // Do lado esquerdo, a pose se espelha.
            let side = if view_of(player.facing).1 { -1.0 } else { 1.0 };
            let turn = dodges::pose(player.sword(), *t).sword;
            turn.map(|turn| ahead + turn * side)
        }
        Action::Hurt { .. } | Action::Dead => None,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use laminas_core::areas::Pieces;

    use super::*;

    #[test]
    fn stages_rebuild_on_new_seed_and_release_the_old_one() {
        let root = crate::root();
        let lands = crate::load_lands(&root).unwrap();
        let pieces = Pieces::parse(include_str!("../../../data/pieces.txt")).unwrap();
        let mut built = 0usize;
        let mut forgotten = Vec::new();
        let fixed: Vec<_> = Place::FIXED
            .into_iter()
            .map(|p| (p, Arc::new((p, 0u64))))
            .collect();
        let mut stages = Stages::new(fixed);

        // Um mapa fixo já está pronto ao abrir.
        let village = lands.map(Place::Village).unwrap();
        let cur = stages.sync(village, |_| panic!("fixo já existe"), |s| forgotten.push(**s));
        assert_eq!(*cur, (Place::Village, 0));
        assert!(forgotten.is_empty());

        // Primeira visita a uma área cria o cenário dela.
        let edge_one = pieces.draw(Place::Edge, 11);
        let first = stages.sync(
            &edge_one,
            |m| {
                built += 1;
                Arc::new((m.place(), m.seed()))
            },
            |s| forgotten.push(**s),
        );
        assert_eq!((*first, built), ((Place::Edge, 11), 1));
        assert_eq!(forgotten, [(Place::Village, 0)]);

        // Continuar na mesma área com a mesma semente reaproveita o cenário.
        let weak = Arc::downgrade(&first);
        drop(first);
        let same = stages.sync(&edge_one, |_| panic!("não deve refazer"), |_| panic!("mesmo lugar"));
        assert_eq!(*same, (Place::Edge, 11));
        drop(same);
        assert!(weak.upgrade().is_some());

        // Nova semente na mesma área refaz o cenário e solta o anterior.
        let edge_two = pieces.draw(Place::Edge, 22);
        let second = stages.sync(
            &edge_two,
            |m| {
                built += 1;
                Arc::new((m.place(), m.seed()))
            },
            |s| forgotten.push(**s),
        );
        assert_eq!((*second, built), ((Place::Edge, 22), 2));
        assert!(weak.upgrade().is_none(), "o cenário antigo foi liberado");

        // Voltar à vila solta a área guardada.
        let weak_two = Arc::downgrade(&second);
        drop(second);
        stages.sync(village, |_| panic!("fixo"), |s| forgotten.push(**s));
        assert!(weak_two.upgrade().is_none(), "a vila libera a área anterior");
    }

    #[test]
    fn switching_areas_stays_under_budget_across_seeds() {
        let root = crate::root();
        let pieces = Pieces::parse(include_str!("../../../data/pieces.txt")).unwrap();
        let (images, warnings) = crate::sprites::load_images(&root.join("assets/sprites"));
        assert!(warnings.is_empty(), "{warnings:?}");
        let cloths = Arc::new(Cloths::new(&images));
        let seeds = [1u64, 2, 3, 4, 5];

        let mut frame_worst = 0.0f64;
        let mut worst_ms = 0.0f64;
        for area in Place::AREAS {
            let (mut draw_ms, mut scen_ms, mut gnd_ms, mut map_ms) = (0.0, 0.0, 0.0, 0.0);
            let mut max_frame = 0.0f64;
            let mut max_area = 0.0f64;
            for seed in seeds {
                let t0 = Instant::now();
                let map = pieces.draw(area, seed);
                let d0 = t0.elapsed().as_secs_f64() * 1000.0;

                let t1 = Instant::now();
                let scenery = Arc::new(Scenery::new(&map));
                let d1 = t1.elapsed().as_secs_f64() * 1000.0;

                let entry = map
                    .first(Marker::Campfire(area.fires().unwrap()[0]))
                    .unwrap();
                let size = (map.w as f32 * TILE, map.h as f32 * TILE);
                let (vx, vy) = corner((entry.x, entry.y), size);
                let view = Rect::new(vx, vy, VIEW_W, VIEW_H);

                // Usa vários núcleos: com a máquina ocupada, uma medida só pode sair muito alta.
                let d2 = (0..3).map(|_| {
                    let t2 = Instant::now();
                    let ground = Ground::new(&map, &scenery, &cloths);
                    assert!(ground.paint_cpu(view) > 0);
                    t2.elapsed().as_secs_f64() * 1000.0
                });
                let d2 = d2.fold(f64::MAX, f64::min);

                let t3 = Instant::now();
                let img = crate::atlas::paint(&map, &scenery);
                assert!(img.width > 0);
                let d3 = t3.elapsed().as_secs_f64() * 1000.0;

                // O chão é pintado em threads atrás do véu da porta (`VEIL`); o quadro da troca faz sorteio + cenário + minimapa.
                let frame = d0 + d1 + d3;
                let total = frame + d2;
                draw_ms += d0;
                scen_ms += d1;
                gnd_ms += d2;
                map_ms += d3;
                max_frame = max_frame.max(frame);
                max_area = max_area.max(total);
                frame_worst = frame_worst.max(frame);
                worst_ms = worst_ms.max(total);
            }
            let n = seeds.len() as f64;
            println!(
                "{area:?}: quadro {:.2} ms (pior {:.2} ms) | total c/ chão {:.2} ms (sorteio {:.2}, cenário {:.2}, chão async {:.2}, mapa {:.2})",
                (draw_ms + scen_ms + map_ms) / n,
                max_frame,
                (draw_ms + scen_ms + gnd_ms + map_ms) / n,
                draw_ms / n,
                scen_ms / n,
                gnd_ms / n,
                map_ms / n,
            );
        }
        assert!(frame_worst < 40.0, "quadro da porta lento demais: {frame_worst:.2} ms");
        assert!(worst_ms < 80.0, "troca de área lenta demais: {worst_ms:.2} ms");
    }
}
