use std::path::{Path, PathBuf};
use std::{fs, io};

use laminas_core::data::GameData;
use laminas_core::map::Map;
use laminas_core::save::from_text;
use laminas_core::world::World;
use serde::{Deserialize, Serialize};

const FILE: &str = "save.ron";
const TEMPORARY: &str = "save.ron.tmp";
const BACKUP: &str = "save.danificado.ron";
const SETTINGS: &str = "ajustes.ron";

pub enum LoadOutcome {
    None,
    Loaded(Box<World>),
    /// O arquivo não abre. Uma cópia fica em `backup`, se deu para fazer.
    Damaged {
        backup: Option<PathBuf>,
        why: String,
    },
}

/// A pasta do jogo salvo no Mac.
pub fn folder() -> PathBuf {
    let home = std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from);
    home.join("Library/Application Support/laminas-com-memoria")
}

/// Grava em um arquivo temporário e só então troca o antigo, para nunca perder os dois.
pub fn store(dir: &Path, text: &str) -> io::Result<()> {
    replace(dir, FILE, TEMPORARY, text)
}

fn replace(dir: &Path, name: &str, temporary: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let temporary = dir.join(temporary);
    let mut file = fs::File::create(&temporary)?;
    io::Write::write_all(&mut file, text.as_bytes())?;
    file.sync_all()?;
    fs::rename(temporary, dir.join(name))
}

pub fn load(dir: &Path, data: &GameData, map: &Map) -> LoadOutcome {
    let path = dir.join(FILE);
    let why = match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return LoadOutcome::None,
        Err(e) => e.to_string(),
        Ok(bytes) => match String::from_utf8(bytes) {
            Err(_) => "não é um texto".into(),
            Ok(text) => match from_text(&text, data.clone(), map.clone()) {
                Ok(world) => return LoadOutcome::Loaded(Box::new(world)),
                Err(problem) => problem.to_string(),
            },
        },
    };
    let backup = free_backup(dir);
    let copied = fs::copy(&path, &backup).is_ok();
    LoadOutcome::Damaged {
        backup: copied.then_some(backup),
        why,
    }
}

/// Um nome de cópia que ainda não existe, para uma cópia nunca apagar outra.
fn free_backup(dir: &Path) -> PathBuf {
    let numbered = (2..).map(|n| dir.join(format!("save.danificado-{n}.ron")));
    std::iter::once(dir.join(BACKUP))
        .chain(numbered)
        .find(|path| !path.exists())
        .expect("sempre há um número livre")
}

/// Preferências do jogador, guardadas à parte da partida.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// De 0 a 10.
    pub volume: u8,
    pub shake: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            volume: 7,
            shake: true,
        }
    }
}

impl Settings {
    /// Se o arquivo não existir ou não abrir, usa o padrão.
    pub fn load(dir: &Path) -> Self {
        let text = fs::read_to_string(dir.join(SETTINGS)).unwrap_or_default();
        let read: Settings = ron::from_str(&text).unwrap_or_default();
        Settings {
            volume: read.volume.min(10),
            ..read
        }
    }

    pub fn store(&self, dir: &Path) -> io::Result<()> {
        let text = ron::to_string(self).map_err(io::Error::other)?;
        replace(dir, SETTINGS, "ajustes.ron.tmp", &text)
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::save::to_text;

    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("laminas-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn game() -> (GameData, Map, String) {
        let root = crate::root();
        let (data, map) = (
            crate::load_data(&root).unwrap(),
            crate::load_map(&root).unwrap(),
        );
        let mut world = World::new_game(data.clone(), map.clone(), ClassId::Knight, 1);
        world.choose_starter(SwordId::Agulha);
        let text = to_text(&world);
        (data, map, text)
    }

    #[test]
    fn what_is_stored_can_be_loaded() {
        let dir = Folder::new("guardar");
        let (data, map, text) = game();
        assert!(matches!(load(&dir.0, &data, &map), LoadOutcome::None));
        store(&dir.0, &text).unwrap();
        store(&dir.0, &text).unwrap();
        let LoadOutcome::Loaded(world) = load(&dir.0, &data, &map) else {
            panic!("deveria abrir")
        };
        assert_eq!(world.player.sword(), Some(SwordId::Agulha));
        assert!(!dir.0.join(TEMPORARY).exists());
    }

    #[test]
    fn a_damaged_file_is_copied_and_never_overwrites_another_copy() {
        let dir = Folder::new("danificado");
        let (data, map, text) = game();
        for (broken, copy) in [
            (&text.as_bytes()[..40], "save.danificado.ron"),
            (&[0xff, 0xfe, 0x00][..], "save.danificado-2.ron"),
        ] {
            fs::create_dir_all(&dir.0).unwrap();
            fs::write(dir.0.join(FILE), broken).unwrap();
            let LoadOutcome::Damaged { backup, .. } = load(&dir.0, &data, &map) else {
                panic!("deveria avisar")
            };
            assert_eq!(backup, Some(dir.0.join(copy)));
            assert_eq!(fs::read(dir.0.join(copy)).unwrap(), broken);
        }
    }

    #[test]
    fn if_writing_fails_the_previous_game_stays_whole() {
        let dir = Folder::new("falha");
        store(&dir.0, "antigo").unwrap();
        // Uma pasta no lugar do temporário faz a gravação falhar.
        fs::create_dir(dir.0.join(TEMPORARY)).unwrap();
        assert!(store(&dir.0, "novo").is_err());
        assert_eq!(fs::read_to_string(dir.0.join(FILE)).unwrap(), "antigo");
    }

    #[test]
    fn settings_come_back_and_survive_a_bad_file() {
        let dir = Folder::new("ajustes");
        assert_eq!(Settings::load(&dir.0), Settings::default());
        let quiet = Settings {
            volume: 0,
            shake: false,
        };
        quiet.store(&dir.0).unwrap();
        assert_eq!(Settings::load(&dir.0), quiet);
        fs::write(dir.0.join(SETTINGS), "(volume: 200, shake: true)").unwrap();
        assert_eq!(Settings::load(&dir.0).volume, 10);
        fs::write(dir.0.join(SETTINGS), "???").unwrap();
        assert_eq!(Settings::load(&dir.0), Settings::default());
    }
}
