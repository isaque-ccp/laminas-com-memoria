use std::path::{Path, PathBuf};
use std::{fs, io};

use laminas_core::data::GameData;
use laminas_core::lands::Lands;
use laminas_core::save::{SaveError, from_text, readable, version_of};
use laminas_core::world::World;
use serde::{Deserialize, Serialize};

/// Quantos jogos podem ficar guardados ao mesmo tempo.
pub const SAVES: usize = 3;
const SETTINGS: &str = "ajustes.ron";

pub enum LoadOutcome {
    None,
    Loaded(Box<World>),
    /// O save é de outra versão do jogo. O arquivo fica como está.
    OtherVersion {
        why: String,
    },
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

/// O começo do nome dos arquivos de cada save. O primeiro mantém o nome de quando só havia um.
fn stem(slot: usize) -> String {
    match slot {
        0 => "save".into(),
        n => format!("save-{}", n + 1),
    }
}

fn file(slot: usize) -> String {
    format!("{}.ron", stem(slot))
}

/// Tira o save da lista. O arquivo muda de nome em vez de sumir, para dar para voltar atrás.
pub fn erase(dir: &Path, slot: usize) -> io::Result<()> {
    let kept = free_name(dir, &format!("{}.apagado", stem(slot)));
    fs::rename(dir.join(file(slot)), dir.join(kept))
}

/// Grava em um arquivo temporário e só então troca o antigo, para nunca perder os dois. Um save de
/// outra versão nunca é regravado.
pub fn store(dir: &Path, slot: usize, text: &str) -> io::Result<()> {
    let old = match fs::read(dir.join(file(slot))) {
        Ok(bytes) => String::from_utf8(bytes).ok(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    if let Some(version) = old.as_deref().and_then(other_version) {
        return Err(io::Error::other(SaveError::Version(version).to_string()));
    }
    replace(dir, &file(slot), text)
}

/// A versão deste save, se este jogo não a abre.
fn other_version(text: &str) -> Option<u32> {
    version_of(text).filter(|&version| !readable(version))
}

fn replace(dir: &Path, name: &str, text: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let temporary = dir.join(format!("{name}.tmp"));
    let mut file = fs::File::create(&temporary)?;
    io::Write::write_all(&mut file, text.as_bytes())?;
    file.sync_all()?;
    fs::rename(temporary, dir.join(name))
}

pub fn load(dir: &Path, slot: usize, data: &GameData, lands: &Lands) -> LoadOutcome {
    let path = dir.join(file(slot));
    let why = match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return LoadOutcome::None,
        Err(e) => e.to_string(),
        Ok(bytes) => match String::from_utf8(bytes) {
            Err(_) => "não é um texto".into(),
            Ok(text) => match from_text(&text, data.clone(), lands.clone()) {
                Ok(world) => return LoadOutcome::Loaded(Box::new(world)),
                Err(problem) if other_version(&text).is_some() => {
                    let why = problem.to_string();
                    return LoadOutcome::OtherVersion { why };
                }
                Err(problem) => problem.to_string(),
            },
        },
    };
    let backup = dir.join(free_name(dir, &format!("{}.danificado", stem(slot))));
    let copied = fs::copy(&path, &backup).is_ok();
    LoadOutcome::Damaged {
        backup: copied.then_some(backup),
        why,
    }
}

/// Os nomes das cópias, em ordem.
fn copy_names(base: &str) -> impl Iterator<Item = String> + '_ {
    let numbered = (2..).map(move |n| format!("{base}-{n}.ron"));
    std::iter::once(format!("{base}.ron")).chain(numbered)
}

/// Um nome de cópia que ainda não existe, para uma cópia nunca apagar outra.
fn free_name(dir: &Path, base: &str) -> String {
    copy_names(base)
        .find(|name| !dir.join(name).exists())
        .expect("sempre há um número livre")
}

/// Preferências do jogador, guardadas à parte da partida.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    /// De 0 a 10.
    pub volume: u8,
    pub shake: bool,
    #[serde(default = "yes")]
    pub fullscreen: bool,
    /// O último save aberto, que "Continuar" abre.
    #[serde(default)]
    pub slot: usize,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            volume: 7,
            shake: true,
            fullscreen: true,
            slot: 0,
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
            slot: read.slot.min(SAVES - 1),
            ..read
        }
    }

    pub fn store(&self, dir: &Path) -> io::Result<()> {
        let text = ron::to_string(self).map_err(io::Error::other)?;
        replace(dir, SETTINGS, &text)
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

    fn game() -> (GameData, Lands, String) {
        let root = crate::root();
        let (data, lands) = (
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
        );
        let mut world = World::new_game(data.clone(), lands.clone(), ClassId::Knight, 1);
        world.choose_starter(SwordId::Agulha);
        let text = to_text(&world);
        (data, lands, text)
    }

    #[test]
    fn what_is_stored_can_be_loaded() {
        let dir = Folder::new("guardar");
        let (data, lands, text) = game();
        assert!(matches!(load(&dir.0, 0, &data, &lands), LoadOutcome::None));
        store(&dir.0, 0, &text).unwrap();
        store(&dir.0, 0, &text).unwrap();
        let LoadOutcome::Loaded(world) = load(&dir.0, 0, &data, &lands) else {
            panic!("deveria abrir")
        };
        assert_eq!(world.player.sword(), Some(SwordId::Agulha));
        assert!(!dir.0.join("save.ron.tmp").exists());
    }

    #[test]
    fn a_damaged_file_is_copied_and_never_overwrites_another_copy() {
        let dir = Folder::new("danificado");
        let (data, lands, text) = game();
        for (broken, copy) in [
            (&text.as_bytes()[..40], "save.danificado.ron"),
            (&[0xff, 0xfe, 0x00][..], "save.danificado-2.ron"),
        ] {
            fs::create_dir_all(&dir.0).unwrap();
            fs::write(dir.0.join("save.ron"), broken).unwrap();
            let LoadOutcome::Damaged { backup, .. } = load(&dir.0, 0, &data, &lands) else {
                panic!("deveria avisar")
            };
            assert_eq!(backup, Some(dir.0.join(copy)));
            assert_eq!(fs::read(dir.0.join(copy)).unwrap(), broken);
        }
    }

    #[test]
    fn if_writing_fails_the_previous_game_stays_whole() {
        let dir = Folder::new("falha");
        store(&dir.0, 0, "antigo").unwrap();
        // Uma pasta no lugar do temporário faz a gravação falhar.
        fs::create_dir(dir.0.join("save.ron.tmp")).unwrap();
        assert!(store(&dir.0, 0, "novo").is_err());
        assert_eq!(
            fs::read_to_string(dir.0.join("save.ron")).unwrap(),
            "antigo"
        );
    }

    /// Os arquivos da pasta, em ordem.
    fn names(dir: &Path) -> Vec<String> {
        let found = fs::read_dir(dir).unwrap();
        let mut names: Vec<String> = found
            .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_save_of_another_version_is_left_byte_for_byte() {
        let dir = Folder::new("outras-versoes");
        let (data, lands, text) = game();
        let older = include_str!("../../core/tests/saves/v5_pinned.ron").to_string();
        let six = text.replacen("version: 10", "version: 6", 1);
        let seven = text.replacen("version: 10", "version: 7", 1);
        let odd = [0, 1, 4, 99].map(|v| format!("(version: {v})\n\n"));
        fs::create_dir_all(&dir.0).unwrap();
        for old in [older, six, seven].iter().chain(&odd) {
            fs::write(dir.0.join("save.ron"), old).unwrap();
            let version = version_of(old).unwrap();
            let LoadOutcome::OtherVersion { why } = load(&dir.0, 0, &data, &lands) else {
                panic!("deveria recusar a versão {version}")
            };
            assert_eq!(
                why,
                format!("é da versão {version}, e este jogo lê a versão 10")
            );
            assert!(store(&dir.0, 0, &text).is_err(), "{version}");
            assert_eq!(fs::read(dir.0.join("save.ron")).unwrap(), old.as_bytes());
            // Nem cópia: não há nada a proteger de uma gravação que não acontece.
            assert_eq!(names(&dir.0), ["save.ron"]);
        }
    }

    #[test]
    fn a_save_of_version_eight_opens_and_can_be_saved_again() {
        let dir = Folder::new("versao-oito");
        let (data, lands, _) = game();
        let old = include_str!("../../core/tests/data/save-v8.ron");
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(dir.0.join("save.ron"), old).unwrap();
        let LoadOutcome::Loaded(world) = load(&dir.0, 0, &data, &lands) else {
            panic!("a versão 8 deveria abrir")
        };
        store(&dir.0, 0, &laminas_core::save::to_text(&world)).unwrap();
        let text = fs::read_to_string(dir.0.join("save.ron")).unwrap();
        assert_eq!(version_of(&text), Some(10));
        assert_eq!(names(&dir.0), ["save.ron"]);
    }

    #[test]
    fn setting_old_saves_aside_never_replaces_an_earlier_one() {
        let dir = Folder::new("afastar");
        let (_, _, text) = game();
        fs::create_dir_all(&dir.0).unwrap();
        for (old, kept) in [
            ("(version: 5)", "save.apagado.ron"),
            ("(version: 6)", "save.apagado-2.ron"),
        ] {
            fs::write(dir.0.join("save.ron"), old).unwrap();
            erase(&dir.0, 0).unwrap();
            assert_eq!(fs::read_to_string(dir.0.join(kept)).unwrap(), old);
            store(&dir.0, 0, &text).unwrap();
            fs::remove_file(dir.0.join("save.ron")).unwrap();
        }
        let first = fs::read_to_string(dir.0.join("save.apagado.ron")).unwrap();
        assert_eq!(first, "(version: 5)");
    }

    #[test]
    fn settings_come_back_and_survive_a_bad_file() {
        let dir = Folder::new("ajustes");
        assert_eq!(Settings::load(&dir.0), Settings::default());
        let quiet = Settings {
            volume: 0,
            shake: false,
            fullscreen: false,
            slot: 2,
        };
        quiet.store(&dir.0).unwrap();
        assert_eq!(Settings::load(&dir.0), quiet);
        fs::write(dir.0.join(SETTINGS), "(volume: 200, shake: true)").unwrap();
        assert_eq!(Settings::load(&dir.0).volume, 10);
        assert!(Settings::load(&dir.0).fullscreen, "ajustes antigos abrem em tela cheia");
        fs::write(dir.0.join(SETTINGS), "???").unwrap();
        assert_eq!(Settings::load(&dir.0), Settings::default());
    }

    #[test]
    fn each_save_has_its_own_file_and_erasing_keeps_a_copy() {
        let dir = Folder::new("tres");
        let (data, lands, text) = game();
        let loads = |slot| matches!(load(&dir.0, slot, &data, &lands), LoadOutcome::Loaded(_));
        store(&dir.0, 0, &text).unwrap();
        store(&dir.0, 2, &text).unwrap();
        assert_eq!([0, 1, 2].map(loads), [true, false, true]);
        erase(&dir.0, 0).unwrap();
        assert_eq!([0, 1, 2].map(loads), [false, false, true]);
        let kept = fs::read_to_string(dir.0.join("save.apagado.ron")).unwrap();
        assert_eq!(kept, text);
        assert!(erase(&dir.0, 1).is_err(), "não há o que apagar");
    }
}
