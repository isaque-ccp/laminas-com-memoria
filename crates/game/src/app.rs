use std::path::PathBuf;

use laminas_core::blades::{Blade, exclusive_of};
use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::lands::{Lands, Place};
use laminas_core::loot::Rarity;
use laminas_core::map::{Marker, TILE};
use laminas_core::math::vec2;
use laminas_core::modifier::ModId;
use laminas_core::player::Player;
use laminas_core::save::{to_text, training_from_text};
use laminas_core::tree::{ATTACK_FIRST, LIFE_FIRST};
use laminas_core::skill::SkillId;
use laminas_core::world::World;

use crate::audio::Sfx;
use crate::controls::Latch;
use laminas_core::gear::Gear;

use crate::backpack::Backpack;
use crate::forge;
use crate::screens::{FULLSCREEN, MenuAction, MenuCtx, PAUSE_ITEMS, RACK, SHAKE, Screen, VOLUME, next, stroll};
use crate::session::{Moment, Session};
use crate::storage::{self, LoadOutcome, SAVES, Settings};
use crate::texts::Texts;

/// O que a tela de saves mostra de cada um.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    pub class: ClassId,
    pub level: u32,
    pub swords: usize,
    /// Chefes vencidos.
    pub bosses: usize,
    pub steps: u64,
    /// Quanto do mapa já viu, de 0 a 1.
    pub seen: f32,
}

impl Summary {
    fn of(world: &World) -> Self {
        let flags = &world.flags;
        Summary {
            class: world.player.class,
            level: world.player.level,
            swords: world.player.owned.len(),
            bosses: [flags.bragar, flags.akane, flags.murasaki]
                .iter()
                .filter(|b| **b)
                .count(),
            steps: world.steps,
            seen: world.seen.share(),
        }
    }
}

/// O jogo inteiro: telas, partida em andamento e arquivos.
pub struct App {
    pub screen: Screen,
    pub cursor: usize,
    pub backpack: crate::backpack::Backpack,
    /// O menu de equipamento: a lista aberta e a vista.
    pub outfit: crate::outfit::Outfit,
    /// A aba de skills e as telas de escolha.
    pub book: crate::skillbook::Skillbook,
    /// A aba da árvore de passivas.
    pub tree: crate::treebook::Treebook,
    /// A tela de escolha e painel de ascendência.
    pub ascent: crate::ascents::AscentBook,
    /// O que está marcado no baú de chefe aberto.
    pub chest: crate::chest::Choice,
    /// A tela de criar, da Forja.
    pub craft: crate::craft::Craft,
    pub work_item: usize,
    pub work_note: String,
    /// Curso na lista "Aprender skill" da Forja, quando aberta.
    pub work_lesson: Option<usize>,
    /// Na tela das armas: os status da peça em vez da memória.
    pub status_view: bool,
    /// A página da ficha que se vê nos menus.
    pub page: usize,
    pub session: Option<Session>,
    pub settings: Settings,
    /// O resumo de cada save, ou nada se ele estiver vazio.
    pub saves: [Option<Summary>; SAVES],
    /// Por que um save não abre, se ele é de outra versão. O arquivo fica como está.
    pub locked: [Option<String>; SAVES],
    /// O save em uso, ou o que "Continuar" abriria.
    pub slot: usize,
    /// Aviso na tela de título.
    pub notice: Option<String>,
    /// Passos desde que o jogo abriu, para animar os menus.
    pub clock: u32,
    pub data: GameData,
    pub texts: Texts,
    pub sounds: Vec<Sfx>,
    /// Semente fixa da partida nos roteiros de captura.
    pub seed: Option<u64>,
    pub(crate) lands: Lands,
    dir: PathBuf,
    /// Como cada luta do treino começa. Enquanto ele durar, nada é salvo.
    training: Option<String>,
    /// Passos desde que o chefe do treino caiu.
    rested: u32,
}

/// Espera entre vencer no treino e a luta seguinte, em passos.
const AGAIN: u32 = 360;

impl App {
    /// `dir` é a pasta do jogo salvo.
    pub fn new(data: GameData, lands: Lands, texts: Texts, dir: PathBuf) -> Self {
        let mut app = App {
            screen: Screen::Title,
            cursor: 0,
            backpack:Default::default(),
            outfit: Default::default(),
            book: Default::default(),
            tree: Default::default(),
            ascent: Default::default(),
            chest: Default::default(),
            craft: Default::default(),
            work_item: 0,
            work_note: String::new(),
            work_lesson: None,
            status_view: false,
            page: 0,
            session: None,
            settings: Settings::load(&dir),
            saves: [None; SAVES],
            locked: Default::default(),
            slot: 0,
            notice: None,
            clock: 0,
            data,
            texts,
            sounds: Vec::new(),
            seed: None,
            lands,
            dir,
            training: None,
            rested: 0,
        };
        for slot in 0..SAVES {
            app.saves[slot] = app.read_save(slot).map(|world| Summary::of(&world));
        }
        app.warn_of_old_saves();
        app.slot = app.settings.slot;
        app.settle();
        app
    }

    pub fn has_save(&self) -> bool {
        self.saves.iter().any(Option::is_some)
    }

    /// Se o save atual está vazio, aponta para o primeiro que tem um jogo ou, sem nenhum, para o
    /// primeiro que pode receber um.
    fn settle(&mut self) {
        if self.saves[self.slot].is_none() {
            let filled = self.saves.iter().position(Option::is_some);
            let free = || self.locked.iter().position(Option::is_none);
            self.slot = filled.or_else(free).unwrap_or(0);
        }
    }

    /// Um só aviso para os saves de outra versão, antes dos outros.
    fn warn_of_old_saves(&mut self) {
        let old: Vec<(usize, &String)> = self
            .locked
            .iter()
            .enumerate()
            .filter_map(|(slot, why)| Some((slot + 1, why.as_ref()?)))
            .collect();
        let text = match old[..] {
            [] => return,
            [(slot, why)] => {
                format!("Não consegui abrir o save {slot} ({why}). O arquivo fica como está.")
            }
            [ref first @ .., (last, _)] => {
                let first: Vec<String> = first.iter().map(|(slot, _)| slot.to_string()).collect();
                format!(
                    "Os saves {} e {last} são de outra versão do jogo e não abrem. Os arquivos \
                     ficam como estão.",
                    first.join(", ")
                )
            }
        };
        self.notice = Some(match self.notice.take() {
            Some(before) => format!("{text} {before}"),
            None => text,
        });
    }

    /// Abre um save. Se ele estiver danificado, explica na tela de título.
    fn read_save(&mut self, slot: usize) -> Option<Box<World>> {
        match storage::load(&self.dir, slot, &self.data, &self.lands) {
            LoadOutcome::None => None,
            LoadOutcome::Loaded(world) => Some(world),
            LoadOutcome::OtherVersion { why } => {
                self.locked[slot] = Some(why);
                None
            }
            LoadOutcome::Damaged { backup, why } => {
                let copy = backup
                    .as_deref()
                    .and_then(|path| path.file_name())
                    .map_or("Não consegui guardar uma cópia.".into(), |name| {
                        format!("Guardei uma cópia em {}.", name.to_string_lossy())
                    });
                let text = format!("Não consegui abrir o save {} ({why}). {copy}", slot + 1);
                self.notice = Some(match self.notice.take() {
                    Some(before) if before != text => format!("{before} {text}"),
                    _ => text,
                });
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
        if self.training.is_some() {
            return true;
        }
        match storage::store(&self.dir, self.slot, &to_text(&session.world)) {
            Ok(()) => {
                self.saves[self.slot] = Some(Summary::of(&session.world));
                self.remember();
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

    /// Guarda qual foi o último save usado.
    fn remember(&mut self) {
        if self.settings.slot != self.slot {
            self.settings.slot = self.slot;
            self.store_settings();
        }
    }

    fn store_settings(&self) {
        if let Err(e) = self.settings.store(&self.dir) {
            eprintln!("Aviso: não consegui guardar os ajustes ({e}).");
        }
    }

    pub(crate) fn go(&mut self, screen: Screen) {
        if screen == Screen::Title {
            self.settle();
        }
        self.cursor = if screen == Screen::Saves {
            self.slot
        } else {
            0
        };
        // Voltar de reciclar ou de criar mantém a peça escolhida.
        if screen == Screen::Workshop && !matches!(self.screen, Screen::Recycle | Screen::Craft) {
            // A Forja abre na espada que está na mão.
            let held = self.session.as_ref().and_then(|s| {
                let p = &s.world.player;
                let id = p.gear_of(p.sword()?)?.id;
                forge::pieces(p).iter().position(|&t| t == id)
            });
            self.work_item = held.unwrap_or(0);
            self.work_note.clear();
            self.work_lesson = None;
        }
        if screen != Screen::Workshop {
            self.work_lesson = None;
        }
        if screen==Screen::Backpack && self.screen!=Screen::ConfirmPieces {
            self.backpack=Default::default();
        }
        if screen == Screen::Outfit {
            self.outfit = Default::default();
        }
        if screen == Screen::Craft {
            self.craft = Default::default();
        }
        if matches!(screen, Screen::Chest(..)) {
            self.chest = Default::default();
        }
        if screen == Screen::Tree
            && let Some(session) = &self.session
        {
            self.tree.enter(&session.world);
        }
        if screen == Screen::Ascent {
            let back = if self.screen == Screen::Tree {
                Screen::Tree
            } else {
                Screen::Playing
            };
            self.ascent.open(back);
        }
        self.book.enter(&screen, self.clock);
        // Segurar E em uma peça não atravessa um menu: o toque precisa começar no mundo.
        if !screen.runs_world() && let Some(session) = &mut self.session {
            session.world.picking = None;
        }
        self.page = 0;
        self.screen = screen;
    }

    /// Avança um passo. O mundo só anda na tela de jogo.
    pub fn tick(&mut self, latch: &mut Latch) {
        self.clock += 1;
        if self.screen == Screen::Tree
            && let Some(session) = &self.session
        {
            self.tree.follow(&session.world);
        }
        if let Screen::Chest(t, start) = &self.screen {
            let age = self.clock.wrapping_sub(*start);
            if let Some(s) = &mut self.session {
                s.celestial = s.celestial.saturating_sub(1);
                s.shake = s.shake.saturating_sub(1);
                if age == 24 {
                    if let Some(best) = t.rewards.iter().map(|r| r.rarity).max() {
                        s.celebrate(best);
                        self.sounds.push(crate::audio::prize_sound(best));
                    }
                    if t.rewards.iter().any(|r| r.lucky) {
                        self.sounds.push(Sfx::Return);
                    }
                }
                // Os orbes soam um pouco depois das peças, para os dois se ouvirem.
                if age == 40 && let Some(best) = t.orbs.iter().map(|&o| crate::craft::orb_grade(o)).max() {
                    self.sounds.push(crate::audio::prize_sound(best));
                }
            }
        }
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
        self.train_again();
        if self.training.is_some() {
            // No treino não há escolhas: a luta recomeça sozinha.
            return;
        }
        let offer = self.session.as_ref().and_then(Session::offer);
        match moment {
            Some(Moment::Offer) => self.go(Screen::Starter),
            Some(Moment::Workshop) => self.go(Screen::Workshop),
            Some(Moment::Chest(t)) => self.go(Screen::Chest(t, self.clock)),
            Some(Moment::Say(text)) => self.go(Screen::Dialog(text)),
            Some(Moment::Victory) => self.go(Screen::Victory),
            Some(Moment::Door(boss)) => self.go(Screen::Door(boss)),
            Some(Moment::Fire(trips)) => self.go(Screen::Fire(trips)),
            None => {
                if let Some(boss) = offer {
                    self.go(Screen::Boon(boss));
                } else if let Some(choice) = self.session.as_ref().and_then(crate::skillbook::owed) {
                    self.go(choice);
                }
            }
        }
    }

    /// O controle foi desconectado no meio do jogo.
    pub fn pad_lost(&mut self) {
        if self.screen.runs_world() {
            self.go(Screen::Paused);
        }
    }

    pub fn act(&mut self, action: MenuAction) {
        if let Screen::Chest(_, start) = self.screen
            && self.clock.wrapping_sub(start) < 45
        {
            return;
        }
        if self.screen == Screen::Tree && self.in_tree(action) {
            return;
        }
        if self.screen == Screen::Ascent {
            self.in_ascent(action);
            return;
        }
        // Passar a página não mexe em mais nada; qualquer outro comando volta à primeira.
        if action == MenuAction::More {
            // No jogo a página é da peça do chão; nos menus, da tela.
            match &mut self.session {
                Some(session) if self.screen == Screen::Playing => session.turn_sheet(),
                _ => self.page += 1,
            }
            return;
        }
        // Só a tela de criar compra; nas outras o mesmo botão tem outro comando.
        if action == MenuAction::Buy && self.screen != Screen::Craft {
            return;
        }
        self.page = 0;
        if let Screen::Chest(t, _) = &self.screen {
            let Some(session) = &mut self.session else { return };
            let sound = self.chest.act(&mut self.cursor, t, &mut session.world, action);
            self.sounds.extend(sound);
            // As peças já são do jogador: sair só aplica as escolhas, e Esc guarda tudo.
            if matches!(action, MenuAction::Confirm | MenuAction::Back) {
                for reward in &t.rewards {
                    session.tell_waiting(reward.piece);
                }
                self.save();
                self.go(Screen::Playing);
            }
            return;
        }
        if self.screen==Screen::Backpack && self.in_backpack(action) {
            return;
        }
        if self.screen == Screen::Outfit && self.in_outfit(action) {
            return;
        }
        if self.screen == Screen::Workshop && self.work(action) {
            return;
        }
        if self.screen == Screen::Craft && self.in_craft(action) {
            return;
        }
        if self.screen == Screen::Skills && self.in_skills(action) {
            return;
        }
        if self.screen == Screen::Status && self.in_status(action) {
            return;
        }
        if matches!(self.screen, Screen::FirstSkill | Screen::FirstMod | Screen::NewMod) {
            self.in_choice(action);
            return;
        }
        let rows = self.screen.rows(self.has_save());
        // Os cartões ficam lado a lado, então as setas laterais também andam.
        let cards = matches!(
            self.screen,
            Screen::ClassSelect | Screen::Starter | Screen::Saves | Screen::Boon(_)
        );
        if self.screen == Screen::Inventory
            && let Some(to) = stroll(self.cursor, action)
        {
            self.cursor = to;
            return;
        }
        match action {
            MenuAction::Up => self.cursor = (self.cursor + rows - 1) % rows,
            MenuAction::Down => self.cursor = (self.cursor + 1) % rows,
            MenuAction::Left if cards => self.cursor = (self.cursor + rows - 1) % rows,
            MenuAction::Right if cards => self.cursor = (self.cursor + 1) % rows,
            _ => self.choose(action),
        }
    }

    /// Os comandos da aba Árvore. Devolve `false` para os que trocam de tela.
    fn in_tree(&mut self, action: MenuAction) -> bool {
        let reply = {
            let Some(session) = &mut self.session else {
                return false;
            };
            self.tree.act(&mut session.world, action)
        };
        self.apply_tree_reply(reply)
    }

    /// Entrada de mouse na aba Árvore (hover, clique, arraste de câmera e roda de zoom).
    pub fn tree_mouse(&mut self, input: crate::treebook::MouseInput) {
        if self.screen != Screen::Tree {
            return;
        }
        let reply = {
            let Some(session) = &mut self.session else {
                return;
            };
            self.tree.mouse(&mut session.world, input)
        };
        self.apply_tree_reply(reply);
    }

    fn apply_tree_reply(&mut self, reply: crate::treebook::Reply) -> bool {
        use crate::treebook::Reply;
        match reply {
            Reply::Pass => return false,
            Reply::Moved => {}
            Reply::Refused => self.sounds.push(Sfx::Hit),
            Reply::Saved(sfx) => {
                self.sounds.push(sfx);
                self.save();
            }
            Reply::OpenAscent => {
                self.go(Screen::Ascent);
            }
        }
        true
    }

    /// Os comandos da escolha e painel de ascendência.
    fn in_ascent(&mut self, action: MenuAction) {
        use crate::ascents::Reply;
        let reply = {
            let Some(session) = &mut self.session else {
                return;
            };
            self.ascent.act(&mut session.world, action)
        };
        match reply {
            Reply::Stay => {}
            Reply::Refused => self.sounds.push(Sfx::Hit),
            Reply::Saved(sfx) => {
                self.sounds.push(sfx);
                self.save();
            }
            Reply::Close => {
                let back = self.ascent.return_to.clone();
                self.go(back);
            }
        }
    }

    /// Os comandos do menu de equipamento. Devolve `false` para os que trocam de tela.
    fn in_outfit(&mut self, action: MenuAction) -> bool {
        use crate::outfit::Reply;
        let Some(session) = &mut self.session else {
            return false;
        };
        match self.outfit.act(&mut self.cursor, &mut session.world, action) {
            Reply::Pass => return false,
            Reply::Changed => {
                session.save_due = true;
                self.sounds.push(Sfx::Block);
            }
            Reply::Done => {}
        }
        true
    }

    /// Os comandos que a mochila resolve sozinha. Devolve `false` para os que trocam de tela.
    fn in_backpack(&mut self, action: MenuAction) -> bool {
        use MenuAction::*;
        let open = self.backpack.actions.is_some();
        match action {
            Back if !open => {
                let Some(weapon) = self.backpack.from else {
                    return false;
                };
                self.go(Screen::Inventory);
                self.cursor = RACK.iter().position(|&id| id == weapon).unwrap_or(0);
            }
            Pause | Inventory | Map => return false,
            Erase => {
                self.backpack.actions = None;
                if self.backpack.marked.is_empty() {
                    self.backpack.note = "Marque as peças: E, Marcar".into();
                } else {
                    self.go(Screen::ConfirmPieces);
                }
            }
            _ => {
                let Some(session) = &mut self.session else {
                    return true;
                };
                let marks = self.backpack.marked.len();
                let changed = self.backpack.press(&mut session.world, action);
                session.save_due |= changed;
                if changed || marks != self.backpack.marked.len() {
                    self.sounds.push(Sfx::Block);
                }
            }
        }
        true
    }

    fn choose(&mut self, action: MenuAction) {
        let ctx = MenuCtx {
            has_save: self.has_save(),
            filled: self.saves.get(self.cursor).is_some_and(Option::is_some),
            locked: self.locked.get(self.cursor).is_some_and(Option::is_some),
            no_room: self.locked.iter().all(Option::is_some),
            cursor: self.cursor,
        };
        let target = next(&self.screen, action, &ctx);
        if self.screen == Screen::Saves && target != Screen::Title {
            self.slot = self.cursor;
        }
        match (&self.screen, action) {
            (Screen::Title | Screen::Saves, MenuAction::Confirm) if target == Screen::Playing => {
                match self.read_save(self.slot) {
                    Some(world) => {
                        self.training = None;
                        // Quem parou na porta de um chefe escolhe se entra ou se sai.
                        let door = world.boss_ahead();
                        self.session = Some(Session::resume(*world, &self.texts));
                        self.remember();
                        if let Some(boss) = door {
                            self.go(Screen::Door(boss));
                            return;
                        }
                    }
                    None => {
                        self.saves[self.slot] = None;
                        self.warn_of_old_saves();
                        self.go(Screen::Title);
                        return;
                    }
                }
            }
            (Screen::ConfirmErase, MenuAction::Confirm) if self.cursor == 1 => {
                match storage::erase(&self.dir, self.slot) {
                    Ok(()) => {
                        self.saves[self.slot] = None;
                        self.locked[self.slot] = None;
                    }
                    Err(e) => {
                        self.notice = Some(format!("Não consegui apagar o save: {e}"));
                        self.go(Screen::Title);
                        return;
                    }
                }
            }
            (Screen::ClassSelect, MenuAction::Confirm) => {
                self.begin_birth(ClassId::ALL[self.cursor]);
            }
            (Screen::Starter, MenuAction::Confirm) => {
                if let Some(session) = &mut self.session
                    && session
                        .world
                        .choose_starter(session.world.player.class.starters()[self.cursor])
                {
                    self.sounds.push(Sfx::SwordFound);
                    self.save();
                    self.go(Screen::Dialog(self.texts.smith_chosen.clone()));
                    return;
                }
            }
            (Screen::ConfirmPieces,MenuAction::Confirm) if self.cursor==1=>{
                let Some(s)=&mut self.session else{return};
                let p=&mut s.world.player;
                let Some(result)=self.backpack.recycle(p) else {return};
                self.backpack.note=format!("+{} fragmentos recebidos",result.fragments);
                self.sounds.push(Sfx::Shatter);
                if !self.save(){ self.backpack.note="Erro ao salvar a reciclagem".into(); }
            }
            (Screen::Recycle, MenuAction::Confirm) if self.cursor == 1 => {
                if let Some(session) = &mut self.session {
                    let before = forge::pieces(&session.world.player);
                    let result = session.world.player.recycle();
                    let after = forge::pieces(&session.world.player);
                    self.work_item = forge::follow(&before, self.work_item, &after);
                    self.work_note =
                        format!("Reciclagem concluída. +{} fragmentos", result.fragments);
                    self.sounds.push(Sfx::Shatter);
                    self.save();
                }
            }
            (Screen::Inventory, _) if target == Screen::Inventory => {
                // X abre a mochila de dentro de `manage`: a tela não volta.
                self.manage(action);
                return;
            }
            (Screen::Paused, _) if target == Screen::Paused => self.adjust(action),
            (Screen::Paused, _) if target == Screen::Title => {
                // Sem conseguir gravar, sair daqui perderia a partida.
                let saved = self.save();
                if !saved {
                    return;
                }
                self.notice = None;
                // Sem isso, fechar a janela gravaria esta partida no save escolhido depois.
                self.session = None;
            }
            (Screen::Boon(boss), MenuAction::Confirm) => {
                let boon = Boon::offered(*boss)[self.cursor];
                let mut pick_ascent = false;
                if let Some(session) = &mut self.session
                    && session.world.choose_boon(boon)
                {
                    let text = self.texts.boon(boon);
                    session.toast(format!("{}: {}", text.name, text.effect));
                    self.sounds.push(Sfx::LevelUp);
                    pick_ascent = session.offer().is_none()
                        && session.world.player.ascent.is_none()
                        && session.world.player.ascent_points > 0;
                    self.save();
                }
                if pick_ascent {
                    self.go(Screen::Ascent);
                    return;
                }
            }
            (Screen::Door(_), MenuAction::Confirm) if self.cursor == 1 => {
                if let Some(session) = &mut self.session {
                    for event in session.world.leave_castle() {
                        session.react(event, &self.texts);
                    }
                    self.save();
                }
            }
            (Screen::Fire(trips), MenuAction::Confirm) if self.cursor > 0 => {
                let to = trips[self.cursor - 1];
                if let Some(session) = &mut self.session {
                    for event in session.world.ride(to) {
                        self.sounds.extend(crate::audio::sound_for(&event, None));
                        session.react(event, &self.texts);
                    }
                    self.save();
                }
            }
            (Screen::Victory, _) if target == Screen::Playing => {
                if let Some(session) = &mut self.session {
                    session.toast(self.texts.portal_opened.clone());
                }
            }
            _ => {}
        }
        if target != self.screen {
            self.go(target);
        }
    }

    pub(crate) fn new_game(&mut self, class: ClassId, skill: SkillId, id: ModId) {
        // A hora do relógio só varia os sorteios de Bragar entre partidas; nas capturas a semente é fixa.
        let seed = self.seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(1, |t| t.as_secs())
        });
        let mut world = World::new_game(self.data.clone(), self.lands.clone(), class, seed);
        world.start_build(skill, id);
        self.training = None;
        let mut session = Session::new(world);
        session.toast("M abre o mapa");
        self.session = Some(session);
        self.notice = None;
        self.go(Screen::Dialog(self.texts.intro.clone()));
    }

    /// Abre direto na luta contra um chefe, no nível recomendado, com a espada dele na mão e o personagem do jogo
    /// salvo. O jogo salvo não muda.
    pub fn train(&mut self, boss: EnemyKind) -> Result<(), String> {
        let level = self.data.enemy(boss).level;
        let castle = Place::of_boss(boss).ok_or("esse inimigo não é um chefe")?;
        let sword = exclusive_of(boss).ok_or("esse chefe não tem arma")?;
        let mut world = match self.read_save(self.slot) {
            Some(world) => *world,
            None => World::new_game(self.data.clone(), self.lands.clone(), ClassId::Ronin, 1),
        };
        world.choose_starter(SwordId::VentoRaso);
        while world.player.level < level {
            world.player.gain_xp(1);
            // Sem isso, quem não tem jogo salvo lutaria sem nenhum ponto gasto.
            let player = &world.player;
            let life = player.points.is_multiple_of(2) == player.level.is_multiple_of(2);
            world.grow_towards(if life { &LIFE_FIRST } else { &ATTACK_FIRST });
        }
        let rarity = Rarity::Rare;
        world.collect_blade(Blade { id: sword, rarity }, &mut Vec::new());
        // Quem já tinha uma melhor treina com ela. Entre iguais, com a que usa.
        let used = world.player.gear_of(sword).map(|g| g.id);
        let mine = world.player.gear().iter().filter(|g| g.sword() == Some(sword));
        let strongest = mine
            .max_by(|a, b| {
                let ties = (Some(a.id) == used).cmp(&(Some(b.id) == used));
                a.strength().total_cmp(&b.strength()).then(ties)
            })
            .map(|g| g.id);
        // Quem não tem jogo salvo treina com a skill da espada do chefe.
        if world.player.loadout.slots[0].is_none() {
            let skill = SkillId::taught_by(sword);
            if !world.player.knows(skill) {
                world.player.loadout.taught.push(skill);
            }
            world.player.put_skill(0, Some(skill));
        }
        world.flags.bragar = boss != EnemyKind::Bragar;
        world.flags.akane = boss == EnemyKind::Murasaki;
        world.flags.murasaki = false;
        // A porta do trono, com os guardas do castelo já vencidos.
        world.flags.vassals = [true; EnemyKind::VASSALS.len()];
        world.doorstep = Some(castle);
        world.deaths = 0;
        // A espada nova acompanha a melhor que o personagem já tem.
        let player = &mut world.player;
        let best = |p: &Player| p.owned.iter().map(|id| p.memory(*id).level).max();
        while player.memory(sword).level < best(player).unwrap_or(1) {
            player.gain_sword_xp(sword, 1);
        }
        if let Some(gear) = strongest {
            player.equip_gear(0, gear);
        }
        self.training = Some(to_text(&world));
        self.start_training()
    }

    /// Põe o jogador dentro da sala do trono, com a vida cheia e sem ninguém além do chefe.
    fn start_training(&mut self) -> Result<(), String> {
        let Some(text) = &self.training else {
            return Ok(());
        };
        let mut world = training_from_text(text, self.data.clone(), self.lands.clone())
            .map_err(|e| format!("treino: {e}"))?;
        world.enemies.retain(|e| e.kind.boss());
        let thrones = [
            (Marker::Arena, 5.0),
            (Marker::Clearing, 5.0),
            (Marker::Throne, 8.0),
        ];
        for (marker, gap) in thrones {
            if let Some(center) = world.map.first(marker) {
                world.player.pos = center + vec2(0.0, gap) * TILE;
            }
        }
        let mut session = Session::new(world);
        session.toast("Treino: o jogo salvo não muda");
        self.rested = 0;
        self.session = Some(session);
        self.go(Screen::Playing);
        Ok(())
    }

    /// No treino, a luta recomeça depois de cair ou de vencer.
    fn train_again(&mut self) {
        let (Some(_), Some(session)) = (&self.training, &self.session) else {
            return;
        };
        let world = &session.world;
        let beaten = match world.place {
            Place::Nest => world.flags.murasaki,
            Place::Forge => world.flags.bragar,
            _ => world.flags.akane,
        };
        self.rested += u32::from(beaten);
        let fell = world.deaths > 0 && world.player.alive();
        if (fell || self.rested > AGAIN)
            && let Err(problem) = self.start_training()
        {
            eprintln!("Aviso: {problem}");
        }
    }

    /// Comandos da Forja, inclusive a lista de skills de outras classes.
    fn work(&mut self, action: MenuAction) -> bool {
        if let Some(cursor) = self.work_lesson {
            return self.work_lessons(cursor, action);
        }
        match action {
            MenuAction::Up => {
                self.cursor = (self.cursor + forge::ROWS - 1) % forge::ROWS;
                self.work_note.clear();
                return true;
            }
            MenuAction::Down => {
                self.cursor = (self.cursor + 1) % forge::ROWS;
                self.work_note.clear();
                return true;
            }
            MenuAction::Left | MenuAction::Right | MenuAction::Confirm | MenuAction::Erase => {}
            _ => {
                self.work_note.clear();
                return false;
            }
        }
        let Some(s) = &mut self.session else {
            return true;
        };
        let w = &mut s.world;
        let items = forge::pieces(&w.player);
        let target = items.get(self.work_item).copied();
        self.work_note.clear();
        if matches!(action, MenuAction::Left | MenuAction::Right) {
            let len = items.len().max(1);
            let step = if action == MenuAction::Right {
                1
            } else {
                len - 1
            };
            self.work_item = (self.work_item + step) % len;
            return true;
        }
        let sword = target
            .and_then(|id| w.player.gear_by(id))
            .and_then(Gear::sword);
        let done = if action == MenuAction::Erase {
            let Some(piece) = target else { return true };
            w.player.toggle_favorite(piece);
            "Proteção atualizada"
        } else {
            match self.cursor {
                0 => {
                    if w.player.salvage_preview().copies > 0 {
                        self.go(Screen::Recycle);
                    } else {
                        self.work_note = "Nenhuma sobra para reciclar".into();
                    }
                    return true;
                }
                1 if w.buy_fortune() => "Fortuna permanente +25",
                2 if target.is_some_and(|t| w.upgrade(t)) => "Grau melhorado",
                3 if sword.is_some() && target.is_some_and(|t| w.craft_copy_of(t)) => {
                    "Cópia comum criada"
                }
                3 if target.is_some() && sword.is_none() => {
                    self.work_note = "Criar cópia é só para espadas".into();
                    return true;
                }
                4 => {
                    if w.flags.bragar {
                        self.work_lesson = Some(0);
                    } else {
                        self.work_note = "Vença Bragar para aprender de outras classes".into();
                    }
                    return true;
                }
                forge::CRAFT_ROW => {
                    if target.is_some() {
                        self.go(Screen::Craft);
                    } else {
                        self.work_note = "Você ainda não tem peças".into();
                    }
                    return true;
                }
                6 => {
                    let tip = s.smith_tip(&self.texts);
                    self.go(Screen::Dialog(tip));
                    return true;
                }
                _ => {
                    self.work_note = "Confira o custo e o item selecionado".into();
                    return true;
                }
            }
        };
        // Melhorar e copiar mudam a ordem: a escolha continua na mesma peça.
        let after = forge::pieces(&w.player);
        self.work_item = forge::follow(&items, self.work_item, &after);
        // Comprar Fortuna já mostra a chance nova.
        self.work_note = if action == MenuAction::Confirm && self.cursor == 1 {
            format!("+25!   {}", forge::note(1, w.fortune()))
        } else {
            done.into()
        };
        self.sounds.push(if action == MenuAction::Erase {
            Sfx::Block
        } else {
            Sfx::LevelUp
        });
        self.save();
        true
    }

    /// Lista de skills de outras classes dentro da Forja.
    fn work_lessons(&mut self, cursor: usize, action: MenuAction) -> bool {
        use laminas_core::loadout::LESSON_COST;
        let Some(s) = &mut self.session else {
            return true;
        };
        let offered = forge::lessons(s.world.player.class);
        let len = offered.len().max(1);
        match action {
            MenuAction::Up => {
                self.work_lesson = Some((cursor + len - 1) % len);
                self.work_note.clear();
            }
            MenuAction::Down => {
                self.work_lesson = Some((cursor + 1) % len);
                self.work_note.clear();
            }
            MenuAction::Back => {
                self.work_lesson = None;
                self.work_note.clear();
            }
            MenuAction::Confirm => {
                let Some(&skill) = offered.get(cursor) else {
                    return true;
                };
                if s.world.player.knows(skill) {
                    self.work_note = "Você já conhece esta skill".into();
                } else if s.world.learn(skill) {
                    self.work_note = format!("{} aprendida!", self.data.skill(skill).name);
                    self.sounds.push(Sfx::LevelUp);
                    self.save();
                } else {
                    self.work_note = format!("Precisa de {LESSON_COST} fragmentos");
                }
            }
            MenuAction::Pause | MenuAction::Inventory => {
                self.work_lesson = None;
                self.work_note.clear();
                return false;
            }
            _ => {}
        }
        true
    }

    fn manage(&mut self, action: MenuAction) {
        let Some(session) = &mut self.session else {
            return;
        };
        let player = &mut session.world.player;
        let blade = RACK.get(self.cursor).copied();
        if action == MenuAction::Filter {
            self.status_view = !self.status_view;
            return;
        }
        if action == MenuAction::Erase {
            if let Some(id) = blade.filter(|id| player.owned.contains(id)) {
                self.go(Screen::Backpack);
                self.backpack = Backpack::of_weapon(id);
            }
            return;
        }
        let sound = match (blade, action) {
            (Some(id), MenuAction::Confirm) => {
                // Quem já está em uma mão passa para a outra.
                let hand = usize::from(player.equipped[0] == Some(id));
                player.equip(hand, id).then_some(Sfx::Block)
            }
            _ => None,
        };
        if sound.is_some() {
            self.sounds.extend(sound);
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
            (FULLSCREEN, MenuAction::Left | MenuAction::Right | MenuAction::Confirm) => {
                settings.fullscreen = !settings.fullscreen;
            }
            _ => return,
        }
        self.sounds.push(Sfx::Hit);
        self.store_settings();
    }
}

#[cfg(test)]
mod tests;
