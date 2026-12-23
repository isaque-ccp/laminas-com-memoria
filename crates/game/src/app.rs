use std::path::PathBuf;

use laminas_core::data::{ClassId, GameData, SwordId};
use laminas_core::map::Map;
use laminas_core::progress::Stat;
use laminas_core::save::to_text;
use laminas_core::technique::TechniqueId;
use laminas_core::world::World;

use crate::audio::Sfx;
use crate::controls::Latch;
use crate::screens::{MenuAction, MenuCtx, PAUSE_ITEMS, SHAKE, Screen, VOLUME, next};
use crate::session::{Moment, Session};
use crate::storage::{self, LoadOutcome, Settings};
use crate::texts::Texts;

/// O jogo inteiro: telas, partida em andamento e arquivos.
pub struct App {
    pub screen: Screen,
    pub cursor: usize,
    pub session: Option<Session>,
    pub settings: Settings,
    pub has_save: bool,
    /// Aviso na tela de título.
    pub notice: Option<String>,
    /// Passos desde que o jogo abriu, para animar os menus.
    pub clock: u32,
    pub data: GameData,
    pub texts: Texts,
    pub sounds: Vec<Sfx>,
    map: Map,
    dir: PathBuf,
}

impl App {
    /// `dir` é a pasta do jogo salvo.
    pub fn new(data: GameData, map: Map, texts: Texts, dir: PathBuf) -> Self {
        let mut app = App {
            screen: Screen::Title,
            cursor: 0,
            session: None,
            settings: Settings::load(&dir),
            has_save: false,
            notice: None,
            clock: 0,
            data,
            texts,
            sounds: Vec::new(),
            map,
            dir,
        };
        app.has_save = app.read_save().is_some();
        app
    }

    /// Abre o jogo salvo. Se ele estiver danificado, explica na tela de título.
    fn read_save(&mut self) -> Option<Box<World>> {
        match storage::load(&self.dir, &self.data, &self.map) {
            LoadOutcome::None => None,
            LoadOutcome::Loaded(world) => Some(world),
            LoadOutcome::Damaged { backup, why } => {
                let copy = backup
                    .as_deref()
                    .and_then(|path| path.file_name())
                    .map_or("Não consegui guardar uma cópia.".into(), |name| {
                        format!("Guardei uma cópia em {}.", name.to_string_lossy())
                    });
                self.notice = Some(format!("Não consegui abrir o jogo salvo ({why}). {copy}"));
                None
            }
        }
    }

    /// Grava a partida. Devolve `false` se não conseguiu.
    pub fn save(&mut self) -> bool {
        let Some(session) = &mut self.session else {
            return true;
        };
        session.save_due = false;
        match storage::store(&self.dir, &to_text(&session.world)) {
            Ok(()) => {
                self.has_save = true;
                true
            }
            Err(e) => {
                let text = format!("Não consegui salvar: {e}");
                eprintln!("{text}");
                session.toast("Não consegui salvar o jogo");
                self.notice = Some(text);
                false
            }
        }
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.cursor = 0;
    }

    /// Avança um passo. O mundo só anda na tela de jogo.
    pub fn tick(&mut self, latch: &mut Latch) {
        self.clock += 1;
        if !self.screen.runs_world() {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        session.tick(latch, &self.texts);
        self.sounds.append(&mut session.sounds);
        let moment = session.moment.take();
        if session.save_due {
            self.save();
        }
        match moment {
            Some(Moment::Offer) => self.go(Screen::Starter),
            Some(Moment::Say(text)) => self.go(Screen::Dialog(text)),
            Some(Moment::Victory) => self.go(Screen::Victory),
            None => {}
        }
    }

    /// O controle foi desconectado no meio do jogo.
    pub fn pad_lost(&mut self) {
        if self.screen.runs_world() {
            self.go(Screen::Paused);
        }
    }

    pub fn act(&mut self, action: MenuAction) {
        let rows = self.screen.rows(self.has_save);
        // Os cartões ficam lado a lado, então as setas laterais também andam.
        let cards = matches!(self.screen, Screen::ClassSelect | Screen::Starter);
        match action {
            MenuAction::Up => self.cursor = (self.cursor + rows - 1) % rows,
            MenuAction::Down => self.cursor = (self.cursor + 1) % rows,
            MenuAction::Left if cards => self.cursor = (self.cursor + rows - 1) % rows,
            MenuAction::Right if cards => self.cursor = (self.cursor + 1) % rows,
            _ => self.choose(action),
        }
    }

    fn choose(&mut self, action: MenuAction) {
        let ctx = MenuCtx {
            has_save: self.has_save,
            cursor: self.cursor,
        };
        let target = next(&self.screen, action, &ctx);
        match (&self.screen, action) {
            (Screen::Title, MenuAction::Confirm) if target == Screen::Playing => {
                match self.read_save() {
                    Some(world) => self.session = Some(Session::new(*world)),
                    None => {
                        self.has_save = false;
                        self.cursor = 0;
                        return;
                    }
                }
            }
            (Screen::ClassSelect, MenuAction::Confirm) => {
                self.new_game(ClassId::ALL[self.cursor]);
                return;
            }
            (Screen::Starter, MenuAction::Confirm) => {
                if let Some(session) = &mut self.session
                    && session.world.choose_starter(SwordId::STARTERS[self.cursor])
                {
                    self.sounds.push(Sfx::SwordFound);
                    self.save();
                    self.go(Screen::Dialog(self.texts.smith_chosen.clone()));
                    return;
                }
            }
            (Screen::Inventory, _) if target == Screen::Inventory => self.manage(action),
            (Screen::Paused, _) if target == Screen::Paused => self.adjust(action),
            (Screen::Paused, _) if target == Screen::Title => {
                // Sem conseguir gravar, sair daqui perderia a partida.
                let saved = self.save();
                if !saved {
                    return;
                }
                self.notice = None;
            }
            _ => {}
        }
        if target != self.screen {
            self.go(target);
        }
    }

    fn new_game(&mut self, class: ClassId) {
        // A hora do relógio só varia os sorteios de Bragar entre partidas.
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |t| t.as_secs());
        let world = World::new_game(self.data.clone(), self.map.clone(), class, seed);
        self.session = Some(Session::new(world));
        self.notice = None;
        self.go(Screen::Dialog(self.texts.intro.clone()));
    }

    /// Comandos do inventário: equipar, fixar técnica e gastar pontos.
    fn manage(&mut self, action: MenuAction) {
        let Some(session) = &mut self.session else {
            return;
        };
        let player = &mut session.world.player;
        let done = match (self.cursor, action) {
            (row @ 0..=5, MenuAction::Left) => player.equip(0, SwordId::ALL[row]),
            (row @ 0..=5, MenuAction::Right) => player.equip(1, SwordId::ALL[row]),
            (row @ 0..=5, MenuAction::Confirm) => {
                let technique = TechniqueId::of(SwordId::ALL[row]);
                let pinned = player.pinned == Some(technique);
                player.pin_technique((!pinned).then_some(technique))
            }
            (row @ 6..=8, MenuAction::Confirm) => {
                player.spend_point([Stat::Strength, Stat::Vigor, Stat::Stamina][row - 6])
            }
            _ => false,
        };
        if done {
            self.sounds.push(Sfx::Block);
            session.save_due = true;
        }
    }

    fn adjust(&mut self, action: MenuAction) {
        let settings = &mut self.settings;
        match (PAUSE_ITEMS[self.cursor], action) {
            (VOLUME, MenuAction::Left) => settings.volume = settings.volume.saturating_sub(1),
            (VOLUME, MenuAction::Right) => settings.volume = (settings.volume + 1).min(10),
            (SHAKE, MenuAction::Left | MenuAction::Right | MenuAction::Confirm) => {
                settings.shake = !settings.shake;
            }
            _ => return,
        }
        self.sounds.push(Sfx::Hit);
        if let Err(e) = self.settings.store(&self.dir) {
            eprintln!("Aviso: não consegui guardar os ajustes ({e}).");
        }
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::math::vec2;

    use super::*;

    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn folder(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("laminas-app-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Folder(dir)
    }

    fn open(dir: &Folder) -> App {
        let root = crate::root();
        let (data, map) = (
            crate::load_data(&root).unwrap(),
            crate::load_map(&root).unwrap(),
        );
        App::new(data, map, crate::load_texts(&root).unwrap(), dir.0.clone())
    }

    /// Do título até receber a rapieira, com o Cavaleiro.
    fn start(app: &mut App) {
        use MenuAction::*;
        app.act(Confirm);
        assert_eq!(app.screen, Screen::ClassSelect);
        app.act(Right);
        app.act(Confirm);
        assert!(matches!(app.screen, Screen::Dialog(_)));
        app.act(Confirm);
        assert_eq!(app.screen, Screen::Playing);
        let world = &mut app.session.as_mut().unwrap().world;
        world.player.pos =
            world.map.first(laminas_core::map::Marker::Smith).unwrap() + vec2(0.0, 16.0);
        let mut latch = Latch::default();
        latch.read(laminas_core::input::Input {
            interact: true,
            ..Default::default()
        });
        app.tick(&mut latch);
        assert_eq!(app.screen, Screen::Starter);
        app.act(Left);
        app.act(Confirm);
        assert!(matches!(app.screen, Screen::Dialog(_)));
        app.act(Confirm);
    }

    #[test]
    fn a_new_game_goes_from_the_title_to_a_sword_in_hand_and_is_saved() {
        let dir = folder("novo");
        let mut app = open(&dir);
        assert!(!app.has_save);
        start(&mut app);
        let player = &app.session.as_ref().unwrap().world.player;
        assert_eq!(
            (player.class, player.sword()),
            (ClassId::Knight, Some(SwordId::Agulha))
        );

        let mut again = open(&dir);
        assert!(again.has_save);
        again.act(MenuAction::Confirm);
        assert_eq!(again.screen, Screen::Playing);
        let player = &again.session.as_ref().unwrap().world.player;
        assert_eq!(player.sword(), Some(SwordId::Agulha));
    }

    #[test]
    fn leaving_before_the_first_sword_still_lets_the_smith_give_it() {
        let dir = folder("sem-espada");
        let mut app = open(&dir);
        app.act(MenuAction::Confirm);
        app.act(MenuAction::Confirm);
        assert!(app.save());

        let mut again = open(&dir);
        again.act(MenuAction::Confirm);
        assert_eq!(again.screen, Screen::Playing);
        let world = &mut again.session.as_mut().unwrap().world;
        assert!(world.player.owned.is_empty());
        assert!(world.choose_starter(SwordId::QuebraMuro));
    }

    #[test]
    fn the_world_waits_while_a_menu_is_open() {
        let dir = folder("pausa");
        let mut app = open(&dir);
        start(&mut app);
        let steps = |app: &App| app.session.as_ref().unwrap().world.steps;
        for open in [MenuAction::Pause, MenuAction::Inventory] {
            app.act(open);
            let before = steps(&app);
            for _ in 0..30 {
                app.tick(&mut Latch::default());
            }
            assert_eq!(steps(&app), before, "{open:?}");
            app.act(MenuAction::Back);
            app.tick(&mut Latch::default());
            assert_eq!(steps(&app), before + 1);
        }
    }

    #[test]
    fn losing_the_pad_pauses_only_the_game() {
        let dir = folder("controle");
        let mut app = open(&dir);
        app.pad_lost();
        assert_eq!(app.screen, Screen::Title);
        start(&mut app);
        app.pad_lost();
        assert_eq!(app.screen, Screen::Paused);
    }

    #[test]
    fn the_inventory_equips_spends_points_and_pins() {
        let dir = folder("inventario");
        let mut app = open(&dir);
        start(&mut app);
        let world = &mut app.session.as_mut().unwrap().world;
        world.player.gain_xp(50);
        world.player.gain_sword_xp(SwordId::Agulha, 680);
        app.act(MenuAction::Inventory);
        app.act(MenuAction::Left);
        // A linha 3 é a Agulha; as duas primeiras ele não tem.
        assert_eq!(app.session.as_ref().unwrap().world.player.equipped[1], None);
        app.act(MenuAction::Down);
        app.act(MenuAction::Down);
        app.act(MenuAction::Confirm);
        for _ in 0..4 {
            app.act(MenuAction::Down);
        }
        app.act(MenuAction::Confirm);
        let player = &app.session.as_ref().unwrap().world.player;
        assert_eq!(player.pinned, Some(TechniqueId::MilPontos));
        assert_eq!(player.strength, 1);
        assert_eq!(player.points, 0);
    }

    #[test]
    fn a_damaged_save_is_explained_and_does_not_stop_a_new_game() {
        let dir = folder("estragado");
        std::fs::create_dir_all(&dir.0).unwrap();
        std::fs::write(dir.0.join("save.ron"), "(version: 99)").unwrap();
        let mut app = open(&dir);
        assert!(!app.has_save);
        assert!(app.notice.as_ref().unwrap().contains("save.danificado.ron"));
        start(&mut app);
        assert!(open(&dir).has_save);
    }

    #[test]
    fn leaving_waits_when_the_game_cannot_be_saved() {
        let dir = folder("sem-gravar");
        let mut app = open(&dir);
        start(&mut app);
        // Uma pasta no lugar do arquivo temporário faz a gravação falhar.
        std::fs::create_dir(dir.0.join("save.ron.tmp")).unwrap();
        app.act(MenuAction::Pause);
        app.act(MenuAction::Up);
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::Paused);
        std::fs::remove_dir(dir.0.join("save.ron.tmp")).unwrap();
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::Title);
    }

    #[test]
    fn volume_stays_between_zero_and_ten_and_is_remembered() {
        let dir = folder("volume");
        let mut app = open(&dir);
        start(&mut app);
        app.act(MenuAction::Pause);
        app.act(MenuAction::Down);
        for _ in 0..12 {
            app.act(MenuAction::Left);
        }
        assert_eq!((app.settings.volume, &app.screen), (0, &Screen::Paused));
        assert_eq!(open(&dir).settings.volume, 0);
        for _ in 0..12 {
            app.act(MenuAction::Right);
        }
        assert_eq!(app.settings.volume, 10);
    }
}
