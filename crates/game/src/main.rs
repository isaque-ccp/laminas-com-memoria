mod app;
mod audio;
mod aura;
mod camera;
mod capture;
mod controls;
mod font;
mod glow;
mod ground;
mod hud;
mod menus;
mod moves;
mod render;
mod scenery;
mod screens;
mod session;
mod sprites;
mod storage;
mod texts;

use std::path::{Path, PathBuf};

use laminas_core::boss::BossMove;
use laminas_core::data::{EnemyKind, GameData, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::map::{Map, TILE};
use laminas_core::soul::{FULL_MOON, MAX_OATH, MAX_ROSES};
use macroquad::prelude::*;

use app::App;
use audio::Audio;
use camera::{VIEW_H, VIEW_W};
use capture::{Capture, Cue};
use controls::{Latch, Pad, merge, read_input, read_menu, steps_for};
use font::Font;
use render::Canvas;
use screens::Screen;
use texts::Texts;

fn window() -> Conf {
    Conf {
        window_title: "Lâminas com Memória".into(),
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
    )
}

fn load_map(root: &Path) -> Result<Map, String> {
    let path = root.join("data/map.txt");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let map = Map::parse(&text)?;
    let problems = map.problems();
    if problems.is_empty() {
        Ok(map)
    } else {
        Err(format!("map.txt: {}", problems.join("; ")))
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

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let capture = Capture::from_args(&args)?;
    let root = root();
    let (data, map, texts) = (load_data(&root)?, load_map(&root)?, load_texts(&root)?);
    let (images, mut warnings) = sprites::load_images(&root.join("assets/sprites"));
    let (font, plain) = Font::load(&root.join("assets/sprites"));
    warnings.extend(plain);
    let (audio, silent) = Audio::load(&root.join("assets/sounds")).await;
    warnings.extend(silent);
    for warning in warnings {
        eprintln!("Aviso: {warning}");
    }
    let canvas = Canvas::new(&images, font, &map);
    drop(images);

    if let Some(capture) = capture {
        // As fotos usam uma pasta própria e nunca tocam no jogo salvo de verdade.
        let mut app = App::new(data, map, texts, capture.dir.join("save"));
        return play_script(&mut app, &canvas, &audio, capture).await;
    }
    let mut app = App::new(data, map, texts, storage::folder());
    let mut pad = Pad::new();
    let mut latch = Latch::default();
    let mut time = 0.0;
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
        if playing && app.screen.runs_world() {
            latch.read(merge(read_input(), frame.input));
        } else {
            // Um botão que fechou o menu não vira golpe no jogo.
            latch = Latch::default();
        }
        for _ in 0..steps_for(&mut time, get_frame_time()) {
            app.tick(&mut latch);
        }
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

async fn play_script(
    app: &mut App,
    canvas: &Canvas,
    audio: &Audio,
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
            Cue::Place(x, y) => {
                if let Some(session) = &mut app.session {
                    session.world.player.pos =
                        laminas_core::math::vec2(x as f32 + 0.5, y as f32 + 0.5) * TILE;
                }
            }
            Cue::Everything => {
                if let Some(session) = &mut app.session {
                    let player = &mut session.world.player;
                    for id in SwordId::ALL {
                        if !player.owned.contains(&id) {
                            player.owned.push(id);
                        }
                        player.gain_sword_xp(id, 10_000);
                    }
                    player.gain_xp(1_500);
                    player.hp = player.max_hp;
                    player.charges = 3;
                }
            }
            Cue::Sword(n) => {
                if let Some(session) = &mut app.session {
                    let world = &mut session.world;
                    // Bragar fica: a luta dele depende do corpo que está na arena.
                    world.enemies.retain(|e| e.kind == EnemyKind::Bragar);
                    let player = &mut world.player;
                    let hand = player.active;
                    player.equip(hand, SwordId::ALL[n]);
                    player.charges = 3;
                    player.stamina = player.max_stamina;
                    player.soul.moon = FULL_MOON;
                    player.soul.roses = MAX_ROSES;
                    player.soul.oath = MAX_OATH;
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
                    let def = world.data.enemy(kind).clone();
                    if let Some(boss) = world.boss.as_mut().filter(|_| kind == EnemyKind::Bragar) {
                        let body = world.enemies.iter_mut().find(|e| e.kind == kind);
                        if let Some(body) = body {
                            body.pos = world.player.pos + gap;
                            boss.begin(BossMove::Leap, body, &world.data.boss);
                        }
                    } else {
                        world.spawn(kind, world.player.pos + gap);
                        if let Some(foe) = world.enemies.last_mut() {
                            foe.show_trick(&def);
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
            Cue::Measure(seconds) => measure(app, canvas, audio, seconds).await,
            Cue::Photo(name) => {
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
async fn measure(app: &mut App, canvas: &Canvas, audio: &Audio, seconds: u32) {
    let (mut latch, mut time, mut frames, mut work) =
        (Latch::default(), 0.0, Vec::new(), Vec::new());
    next_frame().await;
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < u64::from(seconds) {
        let begin = std::time::Instant::now();
        for _ in 0..steps_for(&mut time, get_frame_time()) {
            app.tick(&mut latch);
        }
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
