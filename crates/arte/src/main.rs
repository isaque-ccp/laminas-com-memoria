//! Cria as imagens e os sons iniciais do jogo. Nunca sobrescreve um arquivo que já existe.

mod creatures;
mod font;
mod sounds;
mod sprites;
mod world;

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
    use std::collections::HashSet;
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

    #[test]
    fn sheets_fit_the_grid_and_share_one_palette_of_32_colors() {
        let mut colors: HashSet<[u8; 4]> = HashSet::new();
        for (name, sheet) in sprites::all() {
            assert!(
                sheet.w % 16 == 0 && sheet.h % 16 == 0,
                "{name}: {}x{}",
                sheet.w,
                sheet.h
            );
            let drawn: Vec<_> = sheet.pixels.iter().copied().filter(|p| p[3] > 0).collect();
            assert!(!drawn.is_empty(), "{name} está vazia");
            assert!(
                drawn.iter().all(|p| p[3] == 255),
                "{name} tem pixel meio transparente"
            );
            colors.extend(drawn);
        }
        assert!(colors.len() <= 32, "{} cores", colors.len());
    }

    #[test]
    fn no_pose_of_the_player_is_cut_in_half() {
        let (_, sheet) = sprites::all()
            .into_iter()
            .find(|(n, _)| *n == "player")
            .unwrap();
        for top in (0..sheet.h).step_by(16) {
            for left in (0..sheet.w).step_by(16) {
                let filled = |y: usize| {
                    (left..left + 16).any(|x| sheet.pixels[(top + y) * sheet.w + x][3] > 0)
                };
                let first = (0..16).find(|&y| filled(y)).unwrap();
                let last = (0..16).rfind(|&y| filled(y)).unwrap();
                assert!((first..=last).all(filled), "fresta no quadro {left},{top}");
            }
        }
    }
}
