//! Cria as imagens e os sons iniciais do jogo. Nunca sobrescreve um arquivo que já existe.

mod arms;
mod bog;
mod busts;
mod castles;
mod class_skills;
mod crimson;
mod farewell;
mod figure;
mod flasks;
mod foes;
mod font;
mod gleam;
mod hands;
mod heroes;
mod ink;
mod land;
mod logo;
mod loot;
mod marks;
mod orbs;
mod pins;
#[cfg(test)]
mod preserve;
mod scenes;
mod serpent;
mod shots;
mod skills;
mod souls;
mod sounds;
mod sprites;
mod venom;
mod wear;
mod wilds;

use std::path::Path;
use std::process::ExitCode;
use std::{fs, io};

fn main() -> ExitCode {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let images = sprites::all()
        .into_iter()
        .map(|(name, sheet)| (format!("sprites/{name}.png"), sheet.png()));
    let sounds = sounds::all()
        .into_iter()
        .map(|(name, samples)| (format!("sounds/{name}.wav"), sounds::wav(&samples)));
    for (name, bytes) in images.chain(sounds) {
        match write_if_missing(&assets.join(&name), &bytes) {
            Ok(true) => println!("criado    {name}"),
            Ok(false) => println!("mantido   {name} (já existia)"),
            Err(e) => {
                eprintln!("não consegui gravar {name}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Grava o arquivo só se ele ainda não existir. Devolve se gravou.
fn write_if_missing(path: &Path, bytes: &[u8]) -> io::Result<bool> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    match fs::File::create_new(path) {
        Ok(mut file) => io::Write::write_all(&mut file, bytes).map(|()| true),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn an_existing_file_is_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("arte-teste-{}", std::process::id()));
        let path = dir.join("sprites/player.png");

        assert!(
            write_if_missing(&path, b"inicial").unwrap(),
            "deveria criar o arquivo"
        );
        fs::write(&path, b"redesenhado").unwrap();
        assert!(!write_if_missing(&path, b"inicial").unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"redesenhado");

        fs::remove_dir_all(&dir).unwrap();
    }

    /// Personagens e cenário têm contorno firme; só luz, sombra e golpes são translúcidos.
    const SOFT: [&str; 7] = ["fx", "slash", "thrust", "quake", "light", "haze", "house"];

    #[test]
    fn characters_and_scenery_have_crisp_edges() {
        for (name, sheet) in sprites::all() {
            let mut drawn = sheet.pixels.iter().filter(|p| p[3] > 0).peekable();
            assert!(drawn.peek().is_some(), "{name} está vazia");
            assert!(
                SOFT.contains(&name) || drawn.all(|p| p[3] == 255),
                "{name} tem pixel meio transparente"
            );
        }
    }

    #[test]
    fn no_pose_of_the_player_is_cut_in_half() {
        const CELL: usize = 64;
        let (_, sheet) = sprites::all()
            .into_iter()
            .find(|(n, _)| *n == "player")
            .unwrap();
        assert_eq!((sheet.w, sheet.h), (CELL * 16, CELL * 21));
        for top in (0..sheet.h).step_by(CELL) {
            for left in (0..sheet.w).step_by(CELL) {
                let filled = |y: usize| {
                    (left..left + CELL).any(|x| sheet.pixels[(top + y) * sheet.w + x][3] > 0)
                };
                let first = (0..CELL).find(|&y| filled(y)).expect("quadro vazio");
                let last = (0..CELL).rfind(|&y| filled(y)).unwrap();
                assert!((first..=last).all(filled), "fresta no quadro {left},{top}");
                assert!(first > 0 && last < CELL - 1, "cortado em {left},{top}");
            }
        }
    }
}
