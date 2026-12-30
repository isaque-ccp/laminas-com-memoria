mod app;
mod art;
mod ascents;
mod atlas;
mod audio;
mod backpack;
mod aura;
mod camera;
mod capture;
mod chest;
mod class_fx;
mod classpick;
mod controls;
mod craft;
mod emblem;
mod dodges;
mod farewell;
mod font;
mod forge;
mod gauges;
mod glow;
mod ground;
mod hud;
mod melee_fx;
mod menus;
mod outfit;
mod moves;
mod music;
mod naming;
mod render;
mod rulemark;
mod scenery;
mod screens;
mod serpent;
mod session;
mod skillbook;
mod spoils;
mod sprites;
mod statbook;
mod wraps;
mod storage;
mod texts;
mod treebook;

use std::path::{Path, PathBuf};

use laminas_core::blades::Blade;
use laminas_core::workshop::Item;
use laminas_core::boss::BossMove;
use laminas_core::data::{EnemyKind, GameData, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::flask::FlaskKind;
use laminas_core::gear::{Family, GearId, Slot, Spot};
use laminas_core::input::Input;
use laminas_core::lands::{Lands, Place, Realm};
use laminas_core::loot::{Charm, CharmKind, Prize, Rarity, Reward, Treasure};
use laminas_core::map::{Map, TILE};
use laminas_core::modifier::ModId;
use laminas_core::rules::MAX_KI;
use laminas_core::skill::SkillId;
use laminas_core::soul::{FULL_MOON, MAX_OATH, MAX_ROSES};
use macroquad::prelude::*;

use app::App;
use audio::Audio;
use camera::{VIEW_H, VIEW_W};
use capture::{Capture, Cue, Where};
use controls::{Latch, Pad, merge, read_input, read_menu, steps_for};
use font::Font;
use render::Canvas;
use screens::Screen;
use texts::Texts;

fn window() -> Conf {
    Conf {
        window_title: "記憶の刃".into(),
        window_width: VIEW_W as i32 * 4,
        window_height: VIEW_H as i32 * 4,
        high_dpi: true,
        ..Default::default()
    }
}

/// A pasta que contém `data` e `assets`: a atual, a do programa ou a do projeto.
fn root() -> PathBuf {
    let exe = std::env::current_exe().ok();
    let beside = exe.as_deref().and_then(Path::parent).map(Path::to_path_buf);
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    [std::env::current_dir().ok(), beside]
        .into_iter()
        .flatten()
        .find(|dir| dir.join("data/swords.ron").exists())
        .unwrap_or(project)
}

fn load_data(root: &Path) -> Result<GameData, String> {
    let read = |file: &str| {
        let path = root.join("data").join(file);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    GameData::parse(
        &read("swords.ron")?,
        &read("classes.ron")?,
        &read("enemies.ron")?,
        &read("boss.ron")?,
        &read("akane.ron")?,
        &read("murasaki.ron")?,
        &read("loot.ron")?,
        &read("skills.ron")?,
    )
}

fn load_lands(root: &Path) -> Result<Lands, String> {
    let read = |file: &str| {
        let path = root.join("data").join(file);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Map::parse(&text).map_err(|e| format!("{file}: {e}"))
    };
    let mut maps = Vec::new();
    for place in Place::FIXED {
        maps.push((place, read(place.file())?));
    }
    let path = root.join("data/pieces.txt");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let lands = Lands::new(maps, laminas_core::areas::Pieces::parse(&text)?);
    let problems = lands.problems();
    if problems.is_empty() {
        Ok(lands)
    } else {
        Err(format!("mapas: {}", problems.join("; ")))
    }
}

fn load_texts(root: &Path) -> Result<Texts, String> {
    let path = root.join("data/texts.ron");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Texts::parse(&text)
}

#[macroquad::main(window)]
async fn main() {
    if let Err(problem) = run().await {
        eprintln!("O jogo não pôde abrir. {problem}");
        std::process::exit(1);
    }
}

/// O chefe do treino pedido na linha de comando.
fn training(args: &[String]) -> Option<EnemyKind> {
    let at = args.iter().position(|a| a == "--treino")?;
    Some(match args.get(at + 1).map(String::as_str) {
        Some("murasaki") => EnemyKind::Murasaki,
        Some("bragar") => EnemyKind::Bragar,
        _ => EnemyKind::Akane,
    })
}

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let capture = Capture::from_args(&args)?;
    // `--treino` abre direto na luta contra Akane; `--treino bragar` e `--treino murasaki`, nas outras.
    let training = training(&args);
    let root = root();
    let (data, lands, texts) = (load_data(&root)?, load_lands(&root)?, load_texts(&root)?);
    let (images, mut warnings) = sprites::load_images(&root.join("assets/sprites"));
    let (font, plain) = Font::load(&root.join("assets/sprites"));
    warnings.extend(plain);
    let (audio, silent) = Audio::load(&root.join("assets/sounds")).await;
    warnings.extend(silent);
    for warning in warnings {
        eprintln!("Aviso: {warning}");
    }
    let mut music = music::Music::load(&root.join("assets/music")).await;
    let canvas = Canvas::new(&images, font, &lands);
    drop(images);

    if let Some(capture) = capture {
        // As fotos usam uma pasta própria, semente fixa e nunca tocam no jogo salvo de verdade.
        let mut app = App::new(data, lands, texts, capture.dir.join("save"));
        app.seed = Some(1);
        if let Some(boss) = training {
            app.train(boss)?;
        }
        return play_script(&mut app, &canvas, &audio, &mut music, capture).await;
    }
    let mut app = App::new(data, lands, texts, storage::folder());
    if let Some(boss) = training {
        app.train(boss)?;
    }
    let mut pad = Pad::new();
    let mut latch = Latch::default();
    let mut time = 0.0;
    let mut fullscreen = false;
    prevent_quit();
    while app.screen != Screen::Quit {
        if is_quit_requested() {
            app.save();
            break;
        }
        let playing = app.screen.runs_world();
        let frame = pad.read(playing);
        if frame.lost {
            app.pad_lost();
        }
        for action in read_menu(playing).into_iter().chain(frame.menu) {
            app.act(action);
        }
        if app.screen == Screen::Tree {
            let (mx, my) = mouse_position();
            let (_, wheel_y) = mouse_wheel();
            app.tree_mouse(treebook::MouseInput {
                pos: canvas.view_pos(mx, my),
                left_clicked: is_mouse_button_pressed(MouseButton::Left),
                pan_held: is_mouse_button_down(MouseButton::Right)
                    || is_mouse_button_down(MouseButton::Middle),
                wheel_y,
            });
        }
        if playing && app.screen.runs_world() {
            latch.read(merge(read_input(), frame.input));
        } else {
            // Um botão que fechou o menu não vira golpe no jogo.
            latch = Latch::default();
        }
        for _ in 0..steps_for(&mut time, get_frame_time()) {
            app.tick(&mut latch);
        }
        if app.settings.fullscreen != fullscreen {
            fullscreen = app.settings.fullscreen;
            set_fullscreen(fullscreen);
        }
        music.update(&app, &canvas, get_frame_time());
        play_sounds(&mut app, &audio);
        canvas.draw(&app);
        canvas.show();
        next_frame().await;
    }
    Ok(())
}

/// Toca os sons do quadro. O mesmo som não toca duas vezes juntas.
fn play_sounds(app: &mut App, audio: &Audio) {
    let mut sounds = std::mem::take(&mut app.sounds);
    sounds.dedup();
    for sfx in sounds {
        audio.play(sfx, app.settings.volume);
    }
}

/// A peça de um grau e de um espaço, para os roteiros.
fn item_of(grade: usize, spot: Spot) -> Item {
    match spot {
        Spot::Weapon => Item::Weapon(SwordId::ALL[grade]),
        Spot::Slot(Slot::Amulet) => Item::Amulet(CharmKind::ALL[grade]),
        Spot::Slot(slot) => Item::Wear(slot, Family::ALL[grade % Family::ALL.len()]),
    }
}

/// Abre a tela de criar em uma peça.
fn craft_on(app: &mut App, piece: Option<GearId>) {
    let at = app.session.as_ref().and_then(|s| {
        forge::pieces(&s.world.player).iter().position(|&id| Some(id) == piece)
    });
    app.go(Screen::Craft);
    app.work_item = at.unwrap_or(0);
}

async fn play_script(
    app: &mut App,
    canvas: &Canvas,
    audio: &Audio,
    music: &mut music::Music,
    capture: Capture,
) -> Result<(), String> {
    for cue in capture.cues {
        match cue {
            Cue::Steps(steps, input) => {
                let mut latch = Latch::default();
                latch.read(input);
                for _ in 0..steps {
                    app.tick(&mut latch);
                }
            }
            Cue::Menu(action) => app.act(action),
            Cue::Finish => app.screen = Screen::Victory,
            Cue::Class(class) => {
                let skill = SkillId::of_class(class)[0];
                let id = ModId::ALL.into_iter().find(|m| m.fits(skill));
                app.new_game(class, skill, id.ok_or("skill sem modificador")?);
            }
            Cue::Born(weapon, birth) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let id = SwordId::ALL.into_iter().filter(|id| id.traveler()).nth(weapon);
                    let births = [None].into_iter().chain(Realm::ALL.map(Some));
                    if let Some((id, origin)) = id.zip(births.into_iter().nth(birth)) {
                        let mut gear = world.roll_gear(Item::Weapon(id), Rarity::Epic);
                        gear.origin = origin;
                        let gap = laminas_core::math::vec2(18.0, 6.0);
                        world.let_fall(Prize::Gear(gear), world.player.pos + gap);
                    }
                }
            }
            Cue::Smith => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let smith = world.map.first(laminas_core::map::Marker::Smith);
                    if let Some(at) = smith {
                        world.player.pos = at + laminas_core::math::vec2(0.0, 16.0);
                    }
                }
            }
            Cue::Travelers => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let births = [None, Some(Realm::Forge), Some(Realm::Blood), Some(Realm::Venom)];
                    let travelers = SwordId::ALL.into_iter().filter(|id| id.traveler());
                    for (n, id) in travelers.enumerate() {
                        // A primeira peça de cada arma fica em uso: cada uma começa em um lugar.
                        for k in 0..births.len() {
                            let at = (n + k) % births.len();
                            let rarity = Rarity::ALL[at + 1];
                            let mut gear = world.roll_gear(Item::Weapon(id), rarity);
                            gear.origin = births[at];
                            world.collect_gear(gear, &mut Vec::new());
                        }
                    }
                }
            }
            Cue::Rule(percent) => {
                if let Some(session) = &mut app.session {
                    let player = &mut session.world.player;
                    let part = percent as f32 / 100.0;
                    player.rule.opening = (part * 180.0) as u32;
                    let skill = SkillId::of_class(player.class)[0];
                    player.rule.last_skill = Some((skill, (part * 480.0) as u32));
                    player.rule.ki = (part * f32::from(MAX_KI)) as u8;
                }
            }
            Cue::Chest => {
                if let Some(session) = &mut app.session {
                    let treasure = chest::sample(&mut session.world);
                    app.screen = Screen::Chest(treasure, app.clock);
                    (app.cursor, app.page) = (0, 0);
                    app.chest = Default::default();
                }
            }
            Cue::Beaten => {
                if let Some(session) = &mut app.session {
                    session.world.flags.akane = true;
                    session.world.map.open_all();
                    session.world.boss = None;
                    session.world.enemies.retain(|e| e.kind != EnemyKind::Akane);
                }
            }
            Cue::Slain => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    world.flags.murasaki = true;
                    world.flags.bragar = true;
                    world.flags.akane = true;
                    world.player.ascent_points = world.player.ascent_points.max(6);
                    world.player.workshop.fragments = world.player.workshop.fragments.max(150);
                    world.map.open_all();
                    world.boss = None;
                    world.enemies.retain(|e| e.kind != EnemyKind::Murasaki);
                }
            }
            Cue::Sick(percent) => {
                if let Some(session) = &mut app.session {
                    let player = &mut session.world.player;
                    player.venom = percent as f32 / 100.0;
                    player.sick = percent >= 100;
                }
            }
            Cue::Charms => {
                if let Some(session) = &mut app.session {
                    for (n, kind) in CharmKind::ALL.into_iter().enumerate() {
                        for (rarity, count) in [(Rarity::Common, 4 - n % 3), (Rarity::Rare, n % 4)]
                        {
                            for _ in 0..count {
                                session
                                    .world
                                    .collect(Charm { kind, rarity }, &mut Vec::new());
                            }
                        }
                    }
                    let (kind, rarity) = (CharmKind::Heart, Rarity::Legendary);
                    session
                        .world
                        .collect(Charm { kind, rarity }, &mut Vec::new());
                }
            }
            Cue::Outfit => {
                if let Some(session) = &mut app.session {
                    outfit::sample(&mut session.world);
                }
            }
            Cue::Skills => {
                if let Some(session) = &mut app.session {
                    skillbook::sample(&mut session.world);
                }
            }
            Cue::Owed => {
                if let Some(session) = &mut app.session {
                    let embers = &mut session.world.flags.embers;
                    if let Some(next) = embers.iter_mut().find(|lit| !**lit) {
                        *next = true;
                    }
                }
            }
            Cue::Forget => {
                if let Some(session) = &mut app.session {
                    session.world.player.loadout = Default::default();
                }
            }
            Cue::Bag => {
                if let Some(session) = &mut app.session {
                    use laminas_core::gear::{Family, Slot};
                    let world = &mut session.world;
                    for (n, id) in SwordId::ALL.into_iter().enumerate() {
                        for copy in 0..1 + n % 5 {
                            let rarity = Rarity::ALL[(n + copy * 3) % Rarity::ALL.len()];
                            world.collect_blade(Blade { id, rarity }, &mut Vec::new());
                        }
                    }
                    // Armadura, anéis e amuletos variados, para mostrar todos os filtros e a Forja.
                    let wear = [
                        (Slot::Helm, Family::Forge, Rarity::Rare),
                        (Slot::Helm, Family::Blood, Rarity::Epic),
                        (Slot::Helm, Family::Wanderer, Rarity::Common),
                        (Slot::Glove, Family::Forge, Rarity::Uncommon),
                        (Slot::Glove, Family::Forge, Rarity::Epic),
                        (Slot::Glove, Family::Venom, Rarity::Legendary),
                        (Slot::Belt, Family::Forge, Rarity::Rare),
                        (Slot::Belt, Family::Blood, Rarity::Epic),
                        (Slot::Boot, Family::Venom, Rarity::Legendary),
                        (Slot::Boot, Family::Wanderer, Rarity::Rare),
                        (Slot::Ring, Family::Forge, Rarity::Mythic),
                        (Slot::Ring, Family::Blood, Rarity::Celestial),
                        (Slot::Ring, Family::Wanderer, Rarity::Rare),
                    ];
                    for (slot, family, rarity) in wear {
                        let gear = world.roll_gear(Item::Wear(slot, family), rarity);
                        world.collect_gear(gear, &mut Vec::new());
                    }
                    let charms = [
                        (CharmKind::Shell, Rarity::Rare),
                        (CharmKind::Fang, Rarity::Mythic),
                        (CharmKind::Heart, Rarity::Epic),
                        (CharmKind::Luck, Rarity::Celestial),
                    ];
                    for (kind, rarity) in charms {
                        let gear = world.roll_gear(Item::Amulet(kind), rarity);
                        world.collect_gear(gear, &mut Vec::new());
                    }
                    // Uma favorita, para o cadeado aparecer.
                    if let Some(id) = world.player.gear().last().map(|g| g.id) {
                        world.player.toggle_favorite(id);
                    }
                    world.player.workshop.fragments = 5_000;
                }
            }
            Cue::Loot => {
                if let Some(session) = &mut app.session {
                    use laminas_core::gear::{Family, Slot};
                    let world = &mut session.world;
                    let fall = |world: &mut laminas_core::world::World, prize, x: f32, y: f32| {
                        world.let_fall(prize, world.player.pos + laminas_core::math::vec2(x, y));
                    };
                    for (n, kind) in CharmKind::ALL.into_iter().enumerate() {
                        let rarity = Rarity::ALL[n % Rarity::ALL.len()];
                        let x = n as f32 * 26.0 - 65.0;
                        let gear = world.roll_gear(Item::Amulet(kind), rarity);
                        fall(world, Prize::Gear(gear), x, 50.0);
                    }
                    for (n, id) in SwordId::ALL.into_iter().skip(8).enumerate() {
                        let rarity = Rarity::ALL[n % Rarity::ALL.len()];
                        let x = n as f32 * 26.0 - 104.0;
                        let gear = world.roll_gear(Item::Weapon(id), rarity);
                        fall(world, Prize::Gear(gear), x, 26.0);
                    }
                    let wear = [
                        (Slot::Helm, Family::Forge, Rarity::Epic),
                        (Slot::Glove, Family::Forge, Rarity::Uncommon),
                        (Slot::Glove, Family::Wanderer, Rarity::Rare),
                        (Slot::Belt, Family::Forge, Rarity::Rare),
                        (Slot::Boot, Family::Venom, Rarity::Legendary),
                        (Slot::Ring, Family::Blood, Rarity::Celestial),
                    ];
                    for (n, (slot, family, rarity)) in wear.into_iter().enumerate() {
                        let x = n as f32 * 26.0 - 65.0;
                        let gear = world.roll_gear(Item::Wear(slot, family), rarity);
                        fall(world, Prize::Gear(gear), x, -22.0);
                    }
                    fall(world, Prize::Orb, -50.0, -46.0);
                    fall(world, Prize::Orb, 48.0, -46.0);
                }
            }
            Cue::Portal => {
                if let Some(session) = &mut app.session {
                    session.world.flags.bragar = true;
                    session.world.flags.akane = true;
                    session.world.map.open_all();
                }
            }
            Cue::Den(n) => {
                if let Some(session) = &mut app.session {
                    for foe in &mut session.world.enemies {
                        if foe.den == Some(n) {
                            foe.hp = 0.0;
                        }
                    }
                }
            }
            Cue::Horde(n) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    if let Some(center) = world.map.first(laminas_core::map::Marker::Horde(n)) {
                        let (cx, cy) = laminas_core::map::tile_of(center);
                        let free = |p| {
                            !world.map.solid_at(p)
                                && !world.map.shallow_at(p)
                                && world.map.reachable(center, p)
                                && world.map.clear(center, p)
                        };
                        let spot = (-4..=4)
                            .flat_map(|dy| (-4..=4).map(move |dx| (dx, dy)))
                            .map(|(dx, dy)| {
                                let x = (cx + dx) as f32 + 0.5;
                                let y = (cy + dy) as f32 + 0.5;
                                (dx * dx + dy * dy, laminas_core::math::vec2(x, y) * TILE)
                            })
                            .filter(|(_, p)| free(*p))
                            .min_by_key(|(d2, _)| (d2 - 5).abs())
                            .map_or(center, |(_, p)| p);
                        world.player.pos = spot;
                        world.call_horde(n, Some(true));
                    }
                }
            }
            Cue::Vassals => {
                if let Some(session) = &mut app.session {
                    session.world.flags.vassals = [true; EnemyKind::VASSALS.len()];
                }
            }
            Cue::Fall => {
                if let Some(session) = &mut app.session {
                    session.world.player.hp = 0.0;
                    session.world.player.action = laminas_core::player::Action::Dead;
                }
            }
            Cue::Mana(percent) => {
                if let Some(session) = &mut app.session {
                    let player = &mut session.world.player;
                    player.mana = player.max_mana * percent as f32 / 100.0;
                }
            }
            Cue::Flask(kind) => {
                if let Some(session) = &mut app.session {
                    let player = &mut session.world.player;
                    match kind {
                        FlaskKind::Life if player.hp >= player.max_hp => {
                            player.hp = player.max_hp * 0.4;
                        }
                        FlaskKind::Mana if player.mana >= player.max_mana => {
                            player.mana = player.max_mana * 0.2;
                        }
                        _ => {}
                    }
                }
                let mut flasks = [false; 2];
                flasks[kind.index()] = true;
                let mut latch = Latch::default();
                latch.read(Input { flasks, ..Input::default() });
                app.tick(&mut latch);
            }
            Cue::Ward(percent) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    if world.player.max_ward <= 0.0 {
                        use laminas_core::gear::{Family, Slot};
                        for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot] {
                            let item = Item::Wear(slot, Family::Forge);
                            let mut gear = world.roll_gear(item, Rarity::Epic);
                            gear.ethereal = true;
                            let id = gear.id;
                            world.collect_gear(gear, &mut Vec::new());
                            world.wear(id);
                        }
                    }
                    world.player.ward = world.player.max_ward * percent as f32 / 100.0;
                }
            }
            Cue::Ethereal(n) => {
                if let Some(session) = &mut app.session {
                    use laminas_core::gear::{Family, Slot};
                    let world = &mut session.world;
                    let slot = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot][n % 4];
                    let item = Item::Wear(slot, Family::ALL[(n + 1) % 4]);
                    let mut gear = world.roll_gear(item, Rarity::ALL[n]);
                    gear.ethereal = true;
                    let gap = laminas_core::math::vec2((n as f32 - 3.0) * 26.0, 34.0);
                    world.let_fall(Prize::Gear(gear), world.player.pos + gap);
                }
            }
            Cue::Level(lvl) => {
                if let Some(session) = &mut app.session {
                    session.world.player.level = lvl;
                }
            }
            Cue::Skill(slot, skill) => {
                if let Some(session) = &mut app.session {
                    let p = &mut session.world.player;
                    if let Some(id) = skill && !p.knows(id) {
                        p.loadout.taught.push(id);
                    }
                    p.put_skill(slot, skill);
                }
            }
            Cue::Fit(slot, id) => {
                if let Some(session) = &mut app.session {
                    let w = &mut session.world;
                    if !w.player.loadout.mods.contains(&id) {
                        w.player.loadout.mods.push(id);
                    }
                    w.fit(slot, id);
                }
            }
            Cue::Seed(seed) => {
                app.seed = Some(seed);
                if let Some(session) = &mut app.session {
                    let prev_place = session.world.place;
                    let mut fresh = laminas_core::world::World::new_game(
                        app.data.clone(),
                        app.lands.clone(),
                        session.world.player.class,
                        seed,
                    );
                    fresh.player = session.world.player.clone();
                    fresh.flags = session.world.flags;
                    fresh.tallies = session.world.tallies;
                    if prev_place != Place::Village {
                        fresh.travel(prev_place, &mut Vec::new());
                    }
                    session.world = fresh;
                }
            }
            Cue::Travel(to) => {
                if let Some(session) = &mut app.session {
                    for event in capture::go(&mut session.world, to) {
                        session.react(event, &app.texts);
                    }
                }
            }
            Cue::Place(x, y) => {
                if let Some(session) = &mut app.session {
                    session.world.player.pos =
                        laminas_core::math::vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE;
                }
            }
            Cue::Near(what) => {
                if let Some(session) = &mut app.session
                    && let Some(spot) = what.spot(&session.world.map)
                {
                    session.world.player.pos = spot;
                }
            }
            Cue::Everything => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    for (n, id) in SwordId::ALL.into_iter().enumerate() {
                        let rarity = Rarity::ALL[n % Rarity::ALL.len()];
                        for _ in 0..1 + n % 4 {
                            world.collect_blade(Blade { id, rarity }, &mut Vec::new());
                        }
                        world.player.gain_sword_xp(id, 10_000);
                    }
                    let player = &mut world.player;
                    player.gain_xp(1_500);
                    player.hp = player.max_hp;
                    player.mana = player.max_mana;
                }
            }
            Cue::Sword(n) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    // Os chefes ficam: a luta depende do corpo que está na arena.
                    world.enemies.retain(|e| e.kind.boss());
                    let player = &mut world.player;
                    let hand = player.active;
                    player.equip(hand, SwordId::ALL[n]);
                    player.mana = player.max_mana;
                    player.stamina = player.max_stamina;
                    player.soul.moon = FULL_MOON;
                    player.soul.roses = MAX_ROSES;
                    player.soul.oath = MAX_OATH;
                }
            }
            Cue::Piece(n) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let gear = world.roll_gear(Item::Weapon(SwordId::ALL[n]), Rarity::ALL[n]);
                    let gap = laminas_core::math::vec2((n as f32 - 3.0) * 40.0, 48.0);
                    world.let_fall(Prize::Gear(gear), world.player.pos + gap);
                }
            }
            Cue::Status => {
                app.screen = Screen::Status;
                (app.cursor, app.page) = (0, 0);
            }
            Cue::Tree => {
                app.go(Screen::Tree);
            }
            Cue::Ascent => {
                app.go(Screen::Ascent);
            }
            Cue::Points(n) => {
                if let Some(session) = &mut app.session {
                    session.world.player.points = n;
                }
            }
            Cue::Orb(orb, count, floor) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    if floor {
                        // Cada orbe tem o seu lugar em uma fila, fora do alcance que o puxa.
                        for n in 0..count {
                            let across = (craft::frame_of(orb) as f32 - 6.0) * 18.0 + n as f32 * 5.0;
                            let gap = laminas_core::math::vec2(across, 48.0 + n as f32 * 5.0);
                            world.let_fall(Prize::Craft(orb), world.player.pos + gap);
                        }
                    } else {
                        world.player.orbs.add(orb, count);
                    }
                }
            }
            Cue::Craft(new) => {
                let piece = app.session.as_mut().and_then(|session| {
                    let world = &mut session.world;
                    let Some((grade, spot)) = new else {
                        let p = &world.player;
                        return p.gear_of(p.sword()?).map(|g| g.id);
                    };
                    let gear = world.roll_gear(item_of(grade, spot), Rarity::ALL[grade]);
                    let id = gear.id;
                    world.collect_gear(gear, &mut Vec::new());
                    Some(id)
                });
                craft_on(app, piece);
            }
            Cue::PieceAt(grade, spot) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let gear = world.roll_gear(item_of(grade, spot), Rarity::ALL[grade]);
                    let gap = laminas_core::math::vec2(16.0, 8.0);
                    world.let_fall(Prize::Gear(gear), world.player.pos + gap);
                }
            }
            Cue::Worst(place) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let (new, old) = spoils::worst(world, canvas.font());
                    let worn = old.id;
                    world.collect_gear(old, &mut Vec::new());
                    world.wear(worn);
                    let (id, item, rarity) = (new.id, new.item, new.rarity);
                    match place {
                        Where::Floor => {
                            let gap = laminas_core::math::vec2(16.0, 8.0);
                            world.let_fall(Prize::Gear(new), world.player.pos + gap);
                        }
                        Where::Kept => world.collect_gear(new, &mut Vec::new()),
                        Where::Craft => {
                            world.collect_gear(new, &mut Vec::new());
                            craft_on(app, Some(id));
                        }
                        Where::Chest => {
                            world.collect_gear(new, &mut Vec::new());
                            let reward = Reward {
                                piece: id,
                                item,
                                rarity,
                                lucky: false,
                                first: false,
                            };
                            let treasure = Treasure {
                                boss: EnemyKind::Bragar,
                                rewards: vec![reward],
                                fragments: 22,
                                orbs: Vec::new(),
                            };
                            app.screen = Screen::Chest(treasure, app.clock);
                            (app.cursor, app.page) = (0, 0);
                            app.chest = Default::default();
                        }
                    }
                }
            }
            Cue::Foe { x, y, strikes } => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let gap = laminas_core::math::vec2(x as f32, y as f32);
                    world.spawn(EnemyKind::Skeleton, world.player.pos + gap);
                    if let Some(foe) = world.enemies.last_mut() {
                        foe.dir = gap.normalized() * -1.0;
                        foe.hp = 100_000.0;
                        foe.posture = 100_000.0;
                        foe.state = if strikes {
                            EnemyState::Strike { left: 12 }
                        } else {
                            EnemyState::Recover { left: 100_000 }
                        };
                    }
                }
            }
            Cue::Special { kind, x, y } => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let gap = laminas_core::math::vec2(x as f32, y as f32);
                    if let Some(boss) = world.boss.as_mut().filter(|_| kind == EnemyKind::Bragar) {
                        let body = world.enemies.iter_mut().find(|e| e.kind == kind);
                        if let Some(body) = body {
                            body.pos = world.player.pos + gap;
                            boss.begin(BossMove::Leap, body, &world.data);
                        }
                    } else {
                        world.spawn(kind, world.player.pos + gap);
                        let def = world.enemies.last().map(|foe| world.data.foe(foe).clone());
                        if let (Some(foe), Some(def)) = (world.enemies.last_mut(), def) {
                            foe.show_trick(&def);
                        }
                    }
                }
            }
            Cue::Order(next) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    if let Some(boss) = &mut world.boss {
                        let body = world.enemies.iter_mut().find(|e| e.kind == boss.kind);
                        if let Some(body) = body {
                            boss.begin(next, body, &world.data);
                        }
                    }
                }
            }
            Cue::Pools(count) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    for n in 0..count {
                        let turn = n as f32 * std::f32::consts::TAU / count as f32 + 0.4;
                        let way = laminas_core::math::vec2(turn.cos() * 1.5, turn.sin());
                        world.blood.spill(world.player.pos + way * 42.0);
                    }
                }
            }
            Cue::Wound(percent) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    if let Some(kind) = world.boss.as_ref().map(|boss| boss.kind) {
                        let hp = world
                            .enemies
                            .iter()
                            .find(|e| e.kind == kind)
                            .map(|body| world.data.foe(body).hp * percent as f32 / 100.0);
                        if let (Some(body), Some(hp)) =
                            (world.enemies.iter_mut().find(|e| e.kind == kind), hp)
                        {
                            body.hp = hp;
                        }
                    }
                }
            }
            Cue::Broken { x, y } => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    let gap = laminas_core::math::vec2(x as f32, y as f32);
                    world.spawn(EnemyKind::Skeleton, world.player.pos + gap);
                    if let Some(foe) = world.enemies.last_mut() {
                        foe.hp = 100_000.0;
                        foe.state = EnemyState::Stunned { left: 90 };
                    }
                }
            }
            Cue::Measure(seconds) => measure(app, canvas, audio, music, seconds).await,
            Cue::Photo(name) => {
                if app.screen == Screen::Tree
                    && let Some(session) = &app.session
                {
                    app.tree.snap(&session.world);
                }
                canvas.draw(app);
                canvas.show();
                if name == "janela" {
                    get_screen_data().export_png(&capture.dir.join("janela.png").to_string_lossy());
                    continue;
                }
                next_frame().await;
                canvas.save(&capture.dir.join(format!("{name}.png")));
                let state = app.session.as_ref().map(|s| {
                    let player = &s.world.player;
                    (player.pos, player.hp, player.action.clone())
                });
                println!("{name}: {state:?}");
            }
        }
    }
    Ok(())
}

/// Roda o jogo de verdade por alguns segundos e escreve quantos quadros por segundo ele fez.
async fn measure(
    app: &mut App,
    canvas: &Canvas,
    audio: &Audio,
    music: &mut music::Music,
    seconds: u32,
) {
    let (mut latch, mut time, mut frames, mut work) =
        (Latch::default(), 0.0, Vec::new(), Vec::new());
    next_frame().await;
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < u64::from(seconds) {
        let begin = std::time::Instant::now();
        for _ in 0..steps_for(&mut time, get_frame_time()) {
            app.tick(&mut latch);
        }
        music.update(app, canvas, get_frame_time());
        play_sounds(app, audio);
        canvas.draw(app);
        canvas.show();
        work.push(begin.elapsed().as_secs_f64() * 1000.0);
        next_frame().await;
        frames.push(begin.elapsed().as_secs_f64() * 1000.0);
    }
    let fps = frames.len() as f64 / start.elapsed().as_secs_f64();
    let worst = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() * 99 / 100]
    };
    println!(
        "{fps:.1} quadros por segundo; 99% dos quadros em até {:.1} ms, com {:.1} ms de trabalho",
        worst(frames),
        worst(work)
    );
}
