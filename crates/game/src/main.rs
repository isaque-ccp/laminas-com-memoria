mod camera;
mod capture;
mod controls;
mod render;
mod session;
mod sprites;

use std::path::{Path, PathBuf};

use laminas_core::data::GameData;
use macroquad::prelude::*;

use camera::{VIEW_H, VIEW_W};
use capture::{Capture, Cue};
use controls::{Latch, read_input, steps_for};
use render::Screen;
use session::Session;
use sprites::Sprites;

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
    let mut session = Session::arena(load_data(&root)?);
    let (sprites, warnings) = Sprites::load(&root.join("assets/sprites"));
    for warning in warnings {
        eprintln!("Aviso: {warning}");
    }
    let screen = Screen::new(sprites);

    if let Some(capture) = capture {
        return play_script(&mut session, &screen, capture).await;
    }

    let mut latch = Latch::default();
    let mut time = 0.0;
    while !is_key_pressed(KeyCode::Escape) {
        latch.read(read_input());
        for _ in 0..steps_for(&mut time, get_frame_time()) {
            session.tick(&mut latch);
        }
        screen.draw(&session);
        screen.show();
        next_frame().await;
    }
    Ok(())
}

async fn play_script(
    session: &mut Session,
    screen: &Screen,
    capture: Capture,
) -> Result<(), String> {
    for cue in capture.cues {
        match cue {
            Cue::Steps(steps, input) => {
                let mut latch = Latch::default();
                latch.read(input);
                for _ in 0..steps {
                    session.tick(&mut latch);
                }
            }
            Cue::Photo(name) => {
                screen.draw(session);
                screen.show();
                if name == "janela" {
                    get_screen_data().export_png(&capture.dir.join("janela.png").to_string_lossy());
                    continue;
                }
                next_frame().await;
                screen.save(&capture.dir.join(format!("{name}.png")));
                let world = &session.world;
                let enemies: Vec<_> = world.enemies.iter().map(|e| (e.hp, e.state)).collect();
                println!(
                    "{name}: vida {}, {:?}, {enemies:?}",
                    world.player.hp, world.player.action
                );
            }
        }
    }
    Ok(())
}
