use super::*;
use laminas_core::gear::{Family, Slot};
use laminas_core::loot::CharmKind;
use laminas_core::workshop::Item;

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
    let (data, lands) = (
        crate::load_data(&root).unwrap(),
        crate::load_lands(&root).unwrap(),
    );
    App::new(
        data,
        lands,
        crate::load_texts(&root).unwrap(),
        dir.0.clone(),
    )
}

/// Do título até receber a rapieira, com o Cavaleiro.
fn start(app: &mut App) {
    use MenuAction::*;
    app.act(Confirm);
    assert_eq!(app.screen, Screen::ClassSelect);
    app.act(Right);
    app.act(Confirm);
    // A primeira skill e o primeiro modificador.
    app.act(Confirm);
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

/// Uma partida nova parada no baú de um chefe, já gravada.
fn at_the_chest(dir: &Folder) -> (App, laminas_core::loot::Treasure) {
    let mut app = open(dir);
    start(&mut app);
    let treasure = crate::chest::sample(&mut app.session.as_mut().unwrap().world);
    assert!(app.save());
    app.go(Screen::Chest(treasure.clone(), app.clock));
    (app, treasure)
}

fn wait(app: &mut App) {
    for _ in 0..45 {
        app.tick(&mut Latch::default());
    }
}

fn saved(dir: &Folder) -> (usize, u32) {
    let mut app = open(dir);
    app.act(MenuAction::Confirm);
    let player = &app.session.as_ref().unwrap().world.player;
    (player.gear().len(), player.workshop.fragments)
}

#[test]
fn leaving_the_chest_says_which_ethereal_piece_waits_in_the_bag() {
    use laminas_core::gear::{Family, Slot};
    use laminas_core::workshop::Item;
    let dir = folder("bau-etereo");
    let (mut app, mut treasure) = at_the_chest(&dir);
    let world = &mut app.session.as_mut().unwrap().world;
    // A luva do baú é sorteada: aqui ela é trocada por uma etérea, com o espaço vazio.
    let item = Item::Wear(Slot::Glove, Family::Forge);
    let mut glove = world.roll_gear(item, laminas_core::loot::Rarity::Mythic);
    glove.ethereal = true;
    let id = glove.id;
    world.collect_gear(glove, &mut Vec::new());
    let reward = treasure.rewards.iter_mut().find(|r| r.item == item).unwrap();
    reward.piece = id;
    app.go(Screen::Chest(treasure, app.clock));
    wait(&mut app);
    app.act(MenuAction::Back);
    let session = app.session.as_ref().unwrap();
    assert!(session.world.player.worn(Slot::Glove).is_none());
    let told = |text: &str| session.toasts.iter().any(|(t, _)| t == text);
    assert!(told("Luva etérea da Forja espera na mochila"), "{:?}", session.toasts);
}

#[test]
fn the_chest_marks_with_x_and_concludes_with_e() {
    use MenuAction::*;
    let dir = folder("bau");
    let (mut app, treasure) = at_the_chest(&dir);
    let chest = app.screen.clone();
    let (had, fragments) = saved(&dir);
    for action in [Erase, Right, Confirm, Back] {
        app.act(action);
    }
    assert_eq!((&app.screen, app.cursor), (&chest, 0), "cedo demais");
    wait(&mut app);
    app.act(Erase);
    assert!(app.chest.refused.is_empty(), "{:?}", treasure.rewards[0]);
    for action in [Right, Right, Right, Erase] {
        app.act(action);
    }
    assert_eq!((app.cursor, app.chest.refused.clone()), (3, vec![3]));
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Playing);
    assert_eq!(saved(&dir), (had - 1, fragments + 350));
}

#[test]
fn esc_leaves_the_chest_keeping_everything() {
    use MenuAction::*;
    let dir = folder("bau-esc");
    let (mut app, _) = at_the_chest(&dir);
    let before = saved(&dir);
    wait(&mut app);
    for action in [Right, Right, Right, Erase, Back] {
        app.act(action);
    }
    assert_eq!(app.screen, Screen::Playing);
    assert_eq!(saved(&dir), before);
    let amulet = app
        .session
        .as_ref()
        .unwrap()
        .world
        .player
        .worn(Slot::Amulet)
        .unwrap();
    assert_eq!(amulet.rarity, Rarity::Epic);
}

#[test]
fn closing_on_the_chest_screen_keeps_everything() {
    use MenuAction::*;
    let dir = folder("bau-fechar");
    let (mut app, _) = at_the_chest(&dir);
    let before = saved(&dir);
    wait(&mut app);
    for action in [Right, Right, Right, Erase] {
        app.act(action);
    }
    // Fechar a janela só grava, sem passar pela escolha.
    assert!(app.save());
    assert_eq!(saved(&dir), before);
}

#[test]
fn holding_a_piece_does_not_cross_a_menu() {
    use laminas_core::input::Input;
    use laminas_core::loot::Prize;
    use laminas_core::workshop::Item;
    let dir = folder("segurar");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    world.drops.clear();
    let sword = world.player.sword().unwrap();
    let gear = world.roll_gear(Item::Weapon(sword), Rarity::Rare);
    world.let_fall(Prize::Gear(gear), world.player.pos);
    let step = |app: &mut App, interact, interact_held| {
        let mut latch = Latch::default();
        latch.read(Input { interact, interact_held, ..Input::default() });
        app.tick(&mut latch);
    };
    for _ in 0..30 {
        step(&mut app, false, false);
    }
    step(&mut app, true, true);
    for _ in 0..19 {
        step(&mut app, false, true);
    }
    let picking = |app: &App| app.session.as_ref().unwrap().world.picking;
    assert!(picking(&app).is_some());
    app.act(MenuAction::Pause);
    assert_eq!((&app.screen, picking(&app)), (&Screen::Paused, None));
    app.act(MenuAction::Confirm);
    for _ in 0..60 {
        step(&mut app, false, true);
    }
    step(&mut app, false, false);
    assert_eq!(app.session.as_ref().unwrap().world.drops.len(), 1);
}

#[test]
fn recycling_waits_for_confirmation_and_saves_only_the_chosen_transaction() {
    use MenuAction::*;
    let dir = folder("reciclagem");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    let id = world.player.sword().unwrap();
    for _ in 0..3 {
        world.collect_blade(
            Blade {
                id,
                rarity: Rarity::Rare,
            },
            &mut vec![],
        );
    }
    let amulet = laminas_core::loot::Charm {
        kind: CharmKind::Shell,
        rarity: Rarity::Rare,
    };
    world.collect(amulet, &mut vec![]);
    world.collect(amulet, &mut vec![]);
    for a in [Inventory, Inventory, Map] {
        app.act(a);
    }
    assert_eq!(app.screen, Screen::Workshop);
    // A favorita é a peça na mão; as sobras são duas das três raras e um amuleto.
    app.act(Erase);
    let player = &app.session.as_ref().unwrap().world.player;
    assert!(player.gear_of(player.sword().unwrap()).unwrap().favorite);
    app.act(Erase);
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Recycle);
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Workshop);
    assert_eq!(
        app.session
            .as_ref()
            .unwrap()
            .world
            .player
            .workshop
            .fragments,
        0
    );
    for a in [Confirm, Down, Confirm, Down, Confirm] {
        app.act(a);
    }
    let mut again = open(&dir);
    again.act(Confirm);
    let p = &again.session.as_ref().unwrap().world.player;
    // Três raras (10 cada), menos a Fortuna (25).
    assert_eq!(p.workshop.fragments, 5);
    assert_eq!(
        p.stock(Item::Amulet(CharmKind::Shell))[Rarity::Rare as usize],
        1
    );
    assert_eq!(p.workshop.fortune, 25);
    // A mais forte fica, mesmo com outra na mão.
    assert_eq!(p.copies(id, Rarity::Rare), 1);
    assert_eq!(p.sword(), Some(id));
}

/// Um jogo novo com estas cópias na mochila.
fn with_blades(dir: &Folder, blades: &[(SwordId, Rarity)]) -> App {
    let mut app = open(dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    for &(id, rarity) in blades {
        world.collect_blade(Blade { id, rarity }, &mut vec![]);
    }
    app.session.as_mut().unwrap().save_due = false;
    app
}

#[test]
fn confirm_opens_equip_mark_and_protect() {
    use MenuAction::*;
    let dir = folder("acoes");
    let hand = SwordId::STARTERS[2];
    let mut app = with_blades(&dir, &[(hand, Rarity::Epic)]);
    app.act(Inventory);
    app.act(Confirm);
    let piece = app.backpack.actions.as_ref().unwrap().piece;
    app.act(Back);
    assert_eq!(app.screen, Screen::Backpack, "Esc fecha só a lista");
    assert!(app.backpack.actions.is_none());
    // A épica é a primeira; a peça na mão continua sendo a comum.
    app.act(Confirm);
    app.act(Confirm);
    let session = app.session.as_ref().unwrap();
    let used = session.world.player.gear_of(hand).unwrap().id;
    assert_eq!(used, piece);
    assert!(session.save_due);
    // X com a lista aberta continua levando à confirmação das marcadas.
    for a in [Right, Confirm, Down, Down, Confirm, Confirm, Erase] {
        app.act(a);
    }
    assert_eq!(app.screen, Screen::ConfirmPieces);
}

#[test]
fn a_weapon_with_many_copies_leads_to_the_filtered_backpack() {
    use MenuAction::*;
    let dir = folder("filtrada");
    let other = SwordId::STARTERS[1];
    let hand = SwordId::STARTERS[2];
    let blades = [(other, Rarity::Common), (other, Rarity::Rare), (hand, Rarity::Rare)];
    let mut app = with_blades(&dir, &blades);
    app.go(Screen::Inventory);
    let at = RACK.iter().position(|&id| id == other).unwrap();
    let mine = RACK.iter().position(|&id| id == hand).unwrap();
    for (weapon, copies, cursor) in [(other, 2, at), (hand, 2, mine)] {
        app.cursor = cursor;
        app.act(Erase);
        assert_eq!(app.screen, Screen::Backpack);
        let p = &app.session.as_ref().unwrap().world.player;
        let list = app.backpack.list(p);
        assert_eq!(list.len, copies);
        for i in 0..list.len {
            let (item, _) = crate::backpack::look(p, list.get(i).unwrap()).unwrap();
            assert_eq!(item, laminas_core::workshop::Item::Weapon(weapon));
        }
        // Esc fecha a lista de ações, e só depois volta às armas.
        app.act(Confirm);
        app.act(Back);
        assert_eq!(app.screen, Screen::Backpack);
        app.act(Back);
        assert_eq!((&app.screen, app.cursor), (&Screen::Inventory, cursor));
    }
    // Com uma cópia só, X faz o mesmo; sem a arma, nada acontece.
    app.cursor = RACK.iter().position(|&id| id == SwordId::Presa).unwrap();
    app.act(Erase);
    assert_eq!(app.screen, Screen::Inventory);
    // F troca entre a memória da arma e os status da peça.
    assert!(!app.status_view);
    app.act(Filter);
    assert!(app.status_view);
    // Aberta pelo jogo, a mochila não tem para onde voltar além dele.
    app.act(Back);
    app.act(Inventory);
    app.act(Back);
    assert_eq!(app.screen, Screen::Playing);
}

#[test]
fn the_forge_works_on_one_piece() {
    use MenuAction::*;
    use laminas_core::workshop::Item;
    let dir = folder("forja-peca");
    let hand = SwordId::STARTERS[2];
    let blades = [(hand, Rarity::Epic), (hand, Rarity::Common)];
    let mut app = with_blades(&dir, &blades);
    let world = &mut app.session.as_mut().unwrap().world;
    let amulet = laminas_core::loot::Charm {
        kind: CharmKind::Shell,
        rarity: Rarity::Epic,
    };
    world.collect(amulet, &mut vec![]);
    world.player.workshop.fragments = 10_000;
    app.go(Screen::Workshop);
    let selected = |app: &App| {
        let p = &app.session.as_ref().unwrap().world.player;
        crate::forge::pieces(p)[app.work_item]
    };
    // A Forja abre na espada que está na mão.
    let held = app.session.as_ref().unwrap().world.player.gear_of(hand).unwrap().id;
    assert_eq!(selected(&app), held);
    app.work_item = 0;
    // Cada espada por si, e depois os amuletos.
    let mut seen = vec![selected(&app)];
    for _ in 0..3 {
        app.act(Right);
        seen.push(selected(&app));
    }
    let p = &app.session.as_ref().unwrap().world.player;
    assert_eq!(
        p.gear_by(seen[3]).unwrap().item,
        Item::Amulet(CharmKind::Shell)
    );
    assert!(
        seen[..3]
            .iter()
            .all(|&id| p.gear_by(id).unwrap().sword().is_some())
    );
    app.act(Right);
    assert_eq!(selected(&app), seen[0]);
    // A comum vem depois da épica. Melhorar age nela, e a escolha continua sobre ela.
    app.act(Right);
    app.act(Right);
    let target = selected(&app);
    let id = target;
    let gear = |app: &App| app.session.as_ref().unwrap().world.player.gear_by(id).cloned();
    assert_eq!(gear(&app).unwrap().rarity, Rarity::Common);
    let born = gear(&app).unwrap().affixes;
    app.cursor = 2;
    for _ in 0..4 {
        app.act(Confirm);
        assert_eq!(selected(&app), target);
    }
    let raised = gear(&app).unwrap();
    assert_eq!(raised.rarity, Rarity::Legendary);
    // Melhorar abre espaços, não os preenche.
    assert_eq!(raised.affixes, born);
    // Proteger e copiar também agem na escolhida.
    app.act(Erase);
    assert!(gear(&app).unwrap().favorite);
    assert_eq!(selected(&app), target);
    app.cursor = 3;
    let copies = |app: &App| app.session.as_ref().unwrap().world.player.stock(Item::Weapon(hand));
    let before = copies(&app)[0];
    app.act(Confirm);
    assert_eq!(copies(&app)[0], before + 1);
    assert_eq!(selected(&app), target);
    // Reciclada a escolhida, o cursor fica em uma vizinha que ainda existe.
    app.act(Left);
    app.act(Right);
    let p = &app.session.as_ref().unwrap().world.player;
    let all = crate::forge::pieces(p);
    let doomed = p.leftovers();
    let at = all
        .iter()
        .position(|t| doomed.contains(t))
        .expect("há sobra");
    app.work_item = at;
    let gone = selected(&app);
    app.cursor = 0;
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Recycle);
    app.act(Down);
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Workshop);
    let p = &app.session.as_ref().unwrap().world.player;
    let left = crate::forge::pieces(p);
    assert!(!left.contains(&gone));
    let next = all[at..].iter().find(|t| left.contains(t));
    assert_eq!(next.copied().unwrap_or(left[left.len() - 1]), left[app.work_item]);
}

#[test]
fn forge_craft_copy_explains_it_is_only_for_swords() {
    use MenuAction::*;
    use laminas_core::gear::{Family, Slot};
    let dir = folder("forja-copia-armadura");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    let helm = world.roll_gear(Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare);
    let helm_id = helm.id;
    world.collect_gear(helm, &mut Vec::new());
    world.player.workshop.fragments = 100;
    app.go(Screen::Workshop);
    let items = crate::forge::pieces(&app.session.as_ref().unwrap().world.player);
    app.work_item = items.iter().position(|&id| id == helm_id).unwrap();
    app.cursor = 3;
    app.act(Confirm);
    let p = &app.session.as_ref().unwrap().world.player;
    assert_eq!(p.workshop.fragments, 100);
    assert!(app.work_note.contains("espadas"), "{}", app.work_note);
}

#[test]
fn the_forge_teaches_after_bragar() {
    use MenuAction::*;
    use laminas_core::loadout::LESSON_COST;
    let dir = folder("forja-skills");
    let mut app = open(&dir);
    start(&mut app); // Cavaleiro
    app.session.as_mut().unwrap().world.player.workshop.fragments = LESSON_COST * 3;
    app.go(Screen::Workshop);
    // Linha 4 é "Aprender skill". Antes de Bragar, fica trancada e explica o motivo.
    for _ in 0..4 {
        app.act(Down);
    }
    assert_eq!(app.cursor, 4);
    app.act(Confirm);
    assert_eq!(app.work_lesson, None);
    assert!(app.work_note.contains("Bragar"), "{}", app.work_note);
    assert_eq!(
        app.session.as_ref().unwrap().world.player.workshop.fragments,
        LESSON_COST * 3
    );

    // Depois de Bragar, abre a lista das skills de outras classes e ensina por LESSON_COST.
    app.session.as_mut().unwrap().world.flags.bragar = true;
    app.act(Confirm);
    assert_eq!(app.work_lesson, Some(0));
    let offered = crate::forge::lessons(ClassId::Knight);
    assert_eq!(offered.len(), 12);
    assert!(offered.iter().all(|s| s.class() != Some(ClassId::Knight)));

    app.act(Confirm);
    let p = &app.session.as_ref().unwrap().world.player;
    assert!(p.knows(offered[0]));
    assert_eq!(p.workshop.fragments, LESSON_COST * 2);

    // Confirmar de novo na mesma não cobra outra vez.
    app.act(Confirm);
    assert_eq!(
        app.session.as_ref().unwrap().world.player.workshop.fragments,
        LESSON_COST * 2
    );

    // Navega para a próxima e aprende também.
    app.act(Down);
    app.act(Confirm);
    assert!(app.session.as_ref().unwrap().world.player.knows(offered[1]));
    assert_eq!(
        app.session.as_ref().unwrap().world.player.workshop.fragments,
        LESSON_COST
    );

    // Esc fecha a lista de volta para a Forja.
    app.act(Back);
    assert_eq!((&app.screen, app.work_lesson), (&Screen::Workshop, None));

    // Reabrir o save preserva o que foi aprendido.
    let mut again = open(&dir);
    again.act(Confirm);
    let p = &again.session.as_ref().unwrap().world.player;
    assert!(p.knows(offered[0]) && p.knows(offered[1]));
    assert_eq!(p.workshop.fragments, LESSON_COST);
}

#[test]
fn a_new_game_goes_from_the_title_to_a_sword_in_hand_and_is_saved() {
    let dir = folder("novo");
    let mut app = open(&dir);
    assert!(!app.has_save());
    start(&mut app);
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(
        (player.class, player.sword()),
        (ClassId::Knight, Some(SwordId::Agulha))
    );

    let mut again = open(&dir);
    assert!(again.has_save());
    again.act(MenuAction::Confirm);
    assert_eq!(again.screen, Screen::Playing);
    let player = &again.session.as_ref().unwrap().world.player;
    assert_eq!(player.sword(), Some(SwordId::Agulha));
}

#[test]
fn three_saves_live_side_by_side_and_erasing_one_spares_the_others() {
    use MenuAction::*;
    let dir = folder("tres-saves");
    let mut app = open(&dir);
    start(&mut app);
    let leave = |app: &mut App| {
        app.act(Pause);
        app.act(Up);
        app.act(Confirm);
        assert_eq!(app.screen, Screen::Title);
    };
    leave(&mut app);
    let first = std::fs::read(dir.0.join("save.ron")).unwrap();

    // Fechar a janela enquanto escolhe a classe do save 3 não copia o save 1 para lá.
    app.act(Down);
    app.act(Confirm);
    assert_eq!((&app.screen, app.cursor), (&Screen::Saves, 0));
    app.act(Left);
    app.act(Confirm);
    assert_eq!((&app.screen, app.slot), (&Screen::ClassSelect, 2));
    assert!(app.save());
    assert!(!dir.0.join("save-3.ron").exists());
    for _ in 0..4 {
        app.act(Confirm);
    }
    leave(&mut app);
    assert_eq!(std::fs::read(dir.0.join("save.ron")).unwrap(), first);

    // "Continuar" lembra do último, e os dois aparecem na lista.
    let mut again = open(&dir);
    assert_eq!(again.slot, 2);
    let classes = again.saves.map(|s| s.map(|s| s.class));
    assert_eq!(classes, [Some(ClassId::Knight), None, Some(ClassId::Ronin)]);

    again.act(Down);
    again.act(Confirm);
    again.act(Erase);
    assert_eq!(again.screen, Screen::ConfirmErase);
    again.act(Confirm);
    assert!(again.saves[2].is_some(), "a primeira opção não apaga nada");
    again.act(Erase);
    again.act(Down);
    again.act(Confirm);
    assert_eq!((&again.screen, again.saves[2]), (&Screen::Saves, None));
    assert!(dir.0.join("save-3.apagado.ron").exists());
    again.act(Back);
    assert_eq!(again.slot, 0);
    assert_eq!(std::fs::read(dir.0.join("save.ron")).unwrap(), first);
}

#[test]
fn leaving_before_the_first_sword_still_lets_the_smith_give_it() {
    let dir = folder("sem-espada");
    let mut app = open(&dir);
    for _ in 0..4 {
        app.act(MenuAction::Confirm);
    }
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
    for open in [MenuAction::Pause, MenuAction::Inventory, MenuAction::Map] {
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
fn closing_the_victory_screen_tells_about_the_portal() {
    let dir = folder("portal");
    let mut app = open(&dir);
    start(&mut app);
    app.screen = Screen::Victory;
    app.act(MenuAction::Confirm);
    assert_eq!(app.screen, Screen::Playing);
    let toasts = &app.session.as_ref().unwrap().toasts;
    assert!(toasts.iter().any(|(t, _)| *t == app.texts.portal_opened));
    let font = crate::font::for_tests();
    assert!(font.width(&app.texts.portal_opened) <= 300);
}

#[test]
fn training_starts_at_akane_and_never_touches_the_save() {
    let dir = folder("treino");
    let mut app = open(&dir);
    // Sem jogo salvo também dá para treinar.
    app.train(EnemyKind::Akane).unwrap();
    assert!(app.save() && !open(&dir).has_save());

    let mut app = open(&dir);
    start(&mut app);
    let file = dir.0.join("save.ron");
    let before = std::fs::read(&file).unwrap();

    let mut app = open(&dir);
    app.train(EnemyKind::Akane).unwrap();
    assert_eq!(app.screen, Screen::Playing);
    let world = |app: &App| {
        let world = &app.session.as_ref().unwrap().world;
        let akane = world.enemies.iter().filter(|e| e.kind.boss()).count();
        (world.player.sword(), world.deaths, world.flags.akane, akane)
    };
    let fresh = (Some(SwordId::UltimaGota), 0, false, world(&app).3);
    assert_eq!(world(&app), fresh);
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(
        (player.class, player.level),
        (ClassId::Knight, app.data.enemy(EnemyKind::Akane).level)
    );
    for _ in 0..30 {
        app.tick(&mut Latch::default());
    }
    assert!(app.session.as_ref().unwrap().world.boss.is_some());

    // Cair recomeça a luta, e vencer também, depois de um respiro.
    app.session.as_mut().unwrap().world.player.hp = 0.0;
    app.session.as_mut().unwrap().world.deaths = 1;
    for _ in 0..600 {
        app.tick(&mut Latch::default());
        if world(&app).1 == 0 {
            break;
        }
    }
    assert_eq!(world(&app), fresh);
    app.session.as_mut().unwrap().world.flags.akane = true;
    for _ in 0..=AGAIN {
        app.tick(&mut Latch::default());
    }
    assert_eq!(world(&app), fresh);

    assert!(app.save());
    assert_eq!(std::fs::read(&file).unwrap(), before);
    // Continuar volta para a partida de verdade.
    app.go(Screen::Title);
    app.act(MenuAction::Confirm);
    assert!(!app.session.as_ref().unwrap().world.flags.bragar);
}

#[test]
fn training_keeps_a_build_won_from_the_same_boss() {
    let dir = folder("treino-build");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    world.flags.bragar = true;
    world.player.workshop.fragments = 60;
    assert!(world.learn(SkillId::Risco));
    world.player.loadout.mods = vec![ModId::Leque, ModId::Brasa];
    assert!(world.player.put_skill(0, Some(SkillId::Risco)));
    assert!(world.fit(0, ModId::Leque) && world.fit(0, ModId::Brasa));
    let mine = world.player.loadout.clone();
    assert!(app.save());

    let mut app = open(&dir);
    app.train(EnemyKind::Bragar).unwrap();
    assert_eq!(app.session.as_ref().unwrap().world.player.loadout, mine);
}

#[test]
fn training_can_also_start_at_murasaki() {
    let dir = folder("treino-serpente");
    let mut app = open(&dir);
    app.train(EnemyKind::Murasaki).unwrap();
    let start = |app: &App| {
        let world = &app.session.as_ref().unwrap().world;
        (world.place, world.player.sword(), world.flags.murasaki)
    };
    let fresh = (Place::Nest, Some(SwordId::Presa), false);
    assert_eq!(start(&app), fresh);
    for _ in 0..30 {
        app.tick(&mut Latch::default());
    }
    let world = &mut app.session.as_mut().unwrap().world;
    assert_eq!(world.boss.as_ref().unwrap().kind, EnemyKind::Murasaki);
    assert_eq!(world.player.level, 30);
    world.flags.murasaki = true;
    for _ in 0..=AGAIN {
        app.tick(&mut Latch::default());
    }
    assert_eq!(start(&app), fresh);
    assert!(app.save() && !open(&dir).has_save());
}

/// Em pé na porta de um chefe, com os guardas dele vencidos.
fn at_the_door(app: &mut App, castle: Place) {
    let world = &mut app.session.as_mut().unwrap().world;
    world.flags.vassals = [true; EnemyKind::VASSALS.len()];
    world.travel(castle, &mut Vec::new());
    world.player.pos = world.map.doorstep().unwrap();
    for _ in 0..8 {
        app.tick(&mut Latch::default());
    }
}

fn fall(app: &mut App) {
    let player = &mut app.session.as_mut().unwrap().world.player;
    player.hp = 0.0;
    player.action = laminas_core::player::Action::Dead;
    for _ in 0..200 {
        app.tick(&mut Latch::default());
    }
}

#[test]
fn falling_to_a_boss_asks_to_go_on_or_to_leave() {
    let dir = folder("porta");
    let mut app = open(&dir);
    start(&mut app);
    at_the_door(&mut app, Place::Forge);
    let door = Screen::Door(EnemyKind::Bragar);
    fall(&mut app);
    assert_eq!(app.screen, door);
    app.act(MenuAction::Confirm);
    let place = |app: &App| app.session.as_ref().unwrap().world.place;
    assert_eq!((&app.screen, place(&app)), (&Screen::Playing, Place::Forge));

    // Quem fecha o jogo ali encontra a mesma pergunta ao voltar.
    let mut again = open(&dir);
    again.act(MenuAction::Confirm);
    assert_eq!((&again.screen, place(&again)), (&door, Place::Forge));
    again.act(MenuAction::Down);
    again.act(MenuAction::Confirm);
    assert_eq!(
        (&again.screen, place(&again)),
        (&Screen::Playing, Place::Road)
    );
    let mut third = open(&dir);
    third.act(MenuAction::Confirm);
    assert_eq!(
        (&third.screen, place(&third)),
        (&Screen::Playing, Place::Road)
    );
}

#[test]
fn resting_offers_the_other_fires_and_the_trip_is_saved() {
    use laminas_core::map::Marker;
    let dir = folder("fogueira");
    let mut app = open(&dir);
    start(&mut app);
    let stand = |app: &mut App, fire: u8| {
        let world = &mut app.session.as_mut().unwrap().world;
        let at = world.map.first(Marker::Campfire(fire)).unwrap();
        world.player.pos = at + vec2(0.0, 16.0);
        world.enemies.clear();
        for _ in 0..40 {
            app.tick(&mut Latch::default());
        }
    };
    let rest = |app: &mut App| {
        let mut latch = Latch::default();
        latch.read(laminas_core::input::Input {
            interact: true,
            ..Default::default()
        });
        app.tick(&mut latch);
    };
    // Na vila não há para onde ir.
    stand(&mut app, 0);
    rest(&mut app);
    assert_eq!(app.screen, Screen::Playing);
    let world = &mut app.session.as_mut().unwrap().world;
    world.travel(Place::Edge, &mut Vec::new());
    stand(&mut app, 1);
    app.session.as_mut().unwrap().world.travel(Place::Howling, &mut Vec::new());
    stand(&mut app, 4);
    rest(&mut app);
    assert_eq!(app.screen, Screen::Fire(vec![0, 1]));
    // A primeira linha é ficar.
    app.act(MenuAction::Confirm);
    assert_eq!(app.screen, Screen::Playing);
    rest(&mut app);
    app.act(MenuAction::Down);
    app.act(MenuAction::Down);
    app.act(MenuAction::Confirm);
    assert_eq!(app.screen, Screen::Playing);
    let world = |app: &App| app.session.as_ref().unwrap().world.clone();
    assert_eq!((world(&app).place, world(&app).last_campfire), (Place::Edge, 1));
    let mut again = open(&dir);
    again.act(MenuAction::Confirm);
    assert_eq!((world(&again).place, world(&again).last_campfire), (Place::Edge, 1));
    assert!(world(&again).fire_lit(4));
}

#[test]
fn an_old_save_with_beaten_bosses_chooses_one_boon_of_each() {
    let dir = folder("bonus");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    (world.flags.bragar, world.flags.akane) = (true, true);
    assert!(app.save());

    let mut again = open(&dir);
    again.act(MenuAction::Confirm);
    for (boss, moves) in [(EnemyKind::Bragar, 2), (EnemyKind::Akane, 0)] {
        again.tick(&mut Latch::default());
        assert_eq!(again.screen, Screen::Boon(boss));
        again.act(MenuAction::Back);
        assert_eq!(again.screen, Screen::Boon(boss));
        for _ in 0..moves {
            again.act(MenuAction::Right);
        }
        again.act(MenuAction::Confirm);
    }
    // Logo depois dos bônus de chefe, oferece a escolha de ascendência (que pode ser adiada).
    assert_eq!(again.screen, Screen::Ascent);
    again.act(MenuAction::Back);
    assert_eq!(again.screen, Screen::Playing);
    // Depois dos presentes, um modificador por chefe.
    for _ in 0..2 {
        again.tick(&mut Latch::default());
        assert_eq!(again.screen, Screen::NewMod);
        for _ in 0..crate::skillbook::GUARD {
            again.tick(&mut Latch::default());
        }
        again.act(MenuAction::Confirm);
    }
    again.tick(&mut Latch::default());
    assert_eq!(again.screen, Screen::Playing);

    let mut third = open(&dir);
    third.act(MenuAction::Confirm);
    third.tick(&mut Latch::default());
    let player = &third.session.as_ref().unwrap().world.player;
    assert_eq!(player.boons, [Boon::BellowsBreath, Boon::ThickBlood]);
    assert_eq!(third.screen, Screen::Playing);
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
fn the_inventory_equips_without_changing_skills_or_points() {
    let dir = folder("inventario");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    world.player.gain_xp(50);
    world.player.gain_sword_xp(SwordId::Agulha, 680);
    app.act(MenuAction::Gear);
    // A Agulha é a terceira; as duas primeiras ele não tem.
    app.act(MenuAction::Confirm);
    assert_eq!(app.session.as_ref().unwrap().world.player.equipped[1], None);
    app.act(MenuAction::Right);
    app.act(MenuAction::Right);
    app.act(MenuAction::Map);
    // Enter passa a arma de uma mão para a outra.
    let hands = |app: &App| app.session.as_ref().unwrap().world.player.equipped;
    let agulha = Some(SwordId::Agulha);
    assert_eq!(hands(&app), [agulha, None]);
    app.act(MenuAction::Confirm);
    assert_eq!(hands(&app), [None, agulha]);
    app.act(MenuAction::Confirm);
    assert_eq!(hands(&app), [agulha, None]);
    // Cinco filas depois se volta à mesma arma: não há mais atributos aqui.
    let at = app.cursor;
    for _ in 0..5 {
        app.act(MenuAction::Down);
    }
    assert_eq!(app.cursor, at);
    // O ponto não se gasta na aba Status (depois de Equipamento, Skills e Árvore).
    for _ in 0..4 {
        app.act(MenuAction::Inventory);
    }
    assert_eq!(app.screen, Screen::Status);
    app.act(MenuAction::Confirm);
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(player.loadout.slots[0], Some(SkillId::Badalada));
    assert!(player.knows(SkillId::MilPontos));
    assert_eq!(player.points, 1);
}

#[test]
fn the_second_page_is_the_equipment() {
    let dir = folder("equipamento");
    let mut app = open(&dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    let mut add = |rarity| {
        let mut gear = world.roll_gear(Item::Wear(Slot::Helm, Family::Forge), rarity);
        gear.ethereal = false;
        let id = gear.id;
        world.collect_gear(gear, &mut Vec::new());
        id
    };
    let (old, better) = (add(Rarity::Common), add(Rarity::Epic));
    app.act(MenuAction::Inventory);
    app.act(MenuAction::Inventory);
    assert_eq!(app.screen, Screen::Outfit);
    let worn = |app: &App| {
        let player = &app.session.as_ref().unwrap().world.player;
        player.worn(Slot::Helm).map(|g| g.id)
    };
    assert_eq!(worn(&app), Some(old));
    app.act(MenuAction::Confirm);
    app.act(MenuAction::Confirm);
    assert_eq!(worn(&app), Some(better));
    app.act(MenuAction::Confirm);
    app.act(MenuAction::Back);
    assert_eq!(app.screen, Screen::Outfit, "Esc fecha só a lista");
    app.act(MenuAction::Map);
    assert_eq!(app.screen, Screen::Workshop, "a Forja continua ao alcance");
    app.act(MenuAction::Back);
    app.tick(&mut Latch::default());

    let mut again = open(&dir);
    again.act(MenuAction::Confirm);
    assert_eq!(worn(&again), Some(better));
}

#[test]
fn a_save_of_another_version_is_never_touched_by_a_new_game_or_the_autosave() {
    use MenuAction::*;
    let dir = folder("versao-antiga");
    std::fs::create_dir_all(&dir.0).unwrap();
    let old = include_bytes!("../../../core/tests/saves/v5_pinned.ron");
    std::fs::write(dir.0.join("save.ron"), old).unwrap();
    let untouched = |dir: &Folder| std::fs::read(dir.0.join("save.ron")).unwrap() == old;

    let mut app = open(&dir);
    assert!(!app.has_save());
    let notice = app.notice.clone().unwrap();
    assert!(notice.contains("é da versão 5"), "{notice}");
    assert!(notice.contains("fica como está"), "{notice}");
    // O jogo novo vai para o primeiro save livre.
    start(&mut app);
    assert_eq!(app.slot, 1);
    assert!(app.save());
    app.tick(&mut Latch::default());
    assert!(dir.0.join("save-2.ron").exists());
    assert!(untouched(&dir));

    // Na lista, o save antigo não abre.
    let mut again = open(&dir);
    again.act(Down);
    again.act(Confirm);
    assert_eq!((&again.screen, again.cursor), (&Screen::Saves, 1));
    again.act(Left);
    again.act(Confirm);
    assert_eq!(again.screen, Screen::Saves);
    assert!(again.session.is_none());
    // Mesmo que algo tentasse gravar nele, o arquivo não muda.
    again.session = Some(Session::new(World::new_game(
        again.data.clone(),
        again.lands.clone(),
        ClassId::Ronin,
        1,
    )));
    again.slot = 0;
    assert!(!again.save());
    assert!(untouched(&dir));
    assert!(!dir.0.join("save.danificado.ron").exists());
}

#[test]
fn three_old_saves_leave_no_room_until_one_is_set_aside() {
    use MenuAction::*;
    let dir = folder("tres-antigos");
    std::fs::create_dir_all(&dir.0).unwrap();
    let names = ["save.ron", "save-2.ron", "save-3.ron"];
    for name in names {
        std::fs::write(dir.0.join(name), "(version: 6)").unwrap();
    }
    let mut app = open(&dir);
    let notice = app.notice.clone().unwrap();
    assert!(notice.contains("Os saves 1, 2 e 3"), "{notice}");
    app.act(Confirm);
    assert_eq!(app.screen, Screen::Saves);
    app.act(Right);
    app.act(Erase);
    assert_eq!(app.screen, Screen::ConfirmErase);
    app.act(Down);
    app.act(Confirm);
    assert!(app.locked[1].is_none());
    let kept = std::fs::read_to_string(dir.0.join("save-2.apagado.ron")).unwrap();
    assert_eq!(kept, "(version: 6)");
    app.act(Confirm);
    assert_eq!((&app.screen, app.slot), (&Screen::ClassSelect, 1));
    for name in [names[0], names[2]] {
        let text = std::fs::read_to_string(dir.0.join(name)).unwrap();
        assert_eq!(text, "(version: 6)");
    }
}

#[test]
fn a_damaged_save_is_explained_and_does_not_stop_a_new_game() {
    let dir = folder("estragado");
    std::fs::create_dir_all(&dir.0).unwrap();
    // Cortado no meio, como depois de um disco cheio.
    std::fs::write(dir.0.join("save.ron"), "(version: 8, class:").unwrap();
    let mut app = open(&dir);
    assert!(!app.has_save());
    assert!(app.notice.as_ref().unwrap().contains("save.danificado.ron"));
    start(&mut app);
    assert!(open(&dir).has_save());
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

#[test]
fn full_screen_is_chosen_in_the_pause_and_remembered() {
    let dir = folder("tela-cheia");
    let mut app = open(&dir);
    assert!(app.settings.fullscreen);
    start(&mut app);
    app.act(MenuAction::Pause);
    for _ in 0..3 {
        app.act(MenuAction::Down);
    }
    app.act(MenuAction::Confirm);
    assert_eq!((app.settings.fullscreen, &app.screen), (false, &Screen::Paused));
    assert!(!open(&dir).settings.fullscreen);
    app.act(MenuAction::Right);
    assert!(app.settings.fullscreen);
}

#[test]
fn training_always_starts_with_full_flasks() {
    use laminas_core::flask::Flask;
    let dir = folder("treino-frascos");
    let mut app = open(&dir);
    start(&mut app);
    let empty = Flask { uses: 0, quarters: 0 };
    app.session.as_mut().unwrap().world.player.flasks = [empty; 2];
    app.save();
    app.train(EnemyKind::Akane).unwrap();
    let flasks = |app: &App| app.session.as_ref().unwrap().world.player.flasks;
    assert_eq!(flasks(&app), [Flask::full(); 2]);
    app.session.as_mut().unwrap().world.deaths = 1;
    app.tick(&mut Latch::default());
    assert_eq!(flasks(&app), [Flask::full(); 2]);
    // O jogo de verdade continua como estava.
    let mut again = open(&dir);
    again.act(MenuAction::Confirm);
    assert_eq!(flasks(&again), [empty; 2]);
}

#[test]
fn drinking_and_opening_a_menu_never_double_spends_or_corrupts_the_gulp() {
    use laminas_core::flask::{DRINK_STEPS, FLASK_USES, FlaskKind};
    use laminas_core::player::Action;

    let dir = folder("frasco-menu");
    let mut app = open(&dir);
    start(&mut app);

    let world = &mut app.session.as_mut().unwrap().world;
    world.player.hp = world.player.max_hp * 0.4;
    let drink = laminas_core::input::Input {
        flasks: [true, false],
        ..Default::default()
    };

    // Abrir menu antes do passo impede o gole de disparar enquanto o menu está aberto.
    let mut latch = Latch::default();
    latch.read(drink);
    app.act(MenuAction::Pause);
    assert_eq!(app.screen, Screen::Paused);
    app.tick(&mut latch);
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(player.action, Action::Free);
    assert_eq!(player.flasks[0].uses, FLASK_USES);
    app.act(MenuAction::Back);
    assert_eq!(app.screen, Screen::Playing);

    // Começa a beber e abre a mochila no mesmo quadro: o mundo pausa sem gastar duas vezes.
    let mut latch = Latch::default();
    latch.read(drink);
    app.tick(&mut latch);
    app.act(MenuAction::Inventory);
    assert_eq!(app.screen, Screen::Backpack);
    for _ in 0..10 {
        app.tick(&mut latch);
    }
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(
        player.action,
        Action::Drink {
            t: 1,
            kind: FlaskKind::Life
        }
    );
    assert_eq!(player.flasks[0].uses, FLASK_USES);

    // Fechar o menu retoma o gole até concluir uma única vez.
    app.act(MenuAction::Back);
    assert_eq!(app.screen, Screen::Playing);
    for _ in 0..DRINK_STEPS - 1 {
        app.tick(&mut latch);
    }
    let player = &app.session.as_ref().unwrap().world.player;
    assert_eq!(player.action, Action::Free);
    assert_eq!(player.flasks[0].uses, FLASK_USES - 1);
    assert_eq!(player.sipping(FlaskKind::Life), Some(1.0));
}

use laminas_core::gear::{Affix, AffixKind, GearId};
use laminas_core::orb::OrbKind;

/// Uma partida com uma peça desse tipo, já gravada, parada na tela de criar.
fn at_the_orbs(dir: &Folder, item: Item, orbs: &[(OrbKind, u32)]) -> (App, GearId) {
    let mut app = open(dir);
    start(&mut app);
    let world = &mut app.session.as_mut().unwrap().world;
    let mut gear = world.roll_gear(item, Rarity::Rare);
    (gear.ethereal, gear.favorite) = (false, false);
    let affix = |kind| Affix { kind, tier: 2, value: 40 };
    gear.affixes = vec![affix(AffixKind::Edge), affix(AffixKind::Luck)];
    let id = gear.id;
    world.collect_gear(gear, &mut Vec::new());
    for &(orb, n) in orbs {
        world.player.orbs.add(orb, n);
    }
    assert!(app.save());
    app.go(Screen::Workshop);
    let pieces = forge::pieces(&app.session.as_ref().unwrap().world.player);
    app.work_item = pieces.iter().position(|&t| t == id).unwrap();
    app.cursor = forge::CRAFT_ROW;
    app.act(MenuAction::Confirm);
    assert_eq!(app.screen, Screen::Craft);
    (app, id)
}

const RING: Item = Item::Wear(Slot::Ring, Family::Forge);

fn pick(app: &mut App, orb: OrbKind) {
    app.cursor = OrbKind::ALL.iter().position(|&o| o == orb).unwrap();
}

fn have(app: &App, orb: OrbKind) -> u32 {
    app.session.as_ref().unwrap().world.player.orbs.count(orb)
}

fn piece(app: &App, id: GearId) -> Gear {
    app.session.as_ref().unwrap().world.player.gear_by(id).unwrap().clone()
}

/// O que ficou gravado, como se o jogo tivesse fechado agora.
fn reopened(dir: &Folder) -> App {
    let mut app = open(dir);
    app.act(MenuAction::Confirm);
    app
}

#[test]
fn the_forge_opens_the_orbs_on_the_chosen_piece_and_takes_it_back() {
    use MenuAction::*;
    let dir = folder("criar-abre");
    let (mut app, id) = at_the_orbs(&dir, RING, &[]);
    let shown = app.work_item;
    assert_eq!((app.cursor, piece(&app, id).id), (0, id));
    app.act(Right);
    let other = app.work_item;
    assert_ne!(other, shown);
    app.act(Down);
    app.act(Up);
    app.act(Up);
    assert_eq!(app.cursor, OrbKind::ALL.len() - 1);
    // X não faz nada aqui: nem protege, nem gasta.
    app.act(Erase);
    app.act(Back);
    assert_eq!((&app.screen, app.cursor, app.work_item), (&Screen::Workshop, forge::CRAFT_ROW, other));
    app.act(Confirm);
    assert_eq!((&app.screen, app.cursor, app.work_item), (&Screen::Craft, 0, other));
    app.act(Filter);
    assert_eq!(app.craft.panel, crate::craft::Panel::Odds);
    app.act(Back);
    assert_eq!(app.screen, Screen::Craft);
    app.act(Pause);
    assert_eq!(app.screen, Screen::Playing);
}

#[test]
fn an_orb_is_saved_the_moment_it_is_used() {
    let dir = folder("criar-grava");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(OrbKind::Temper, 2)]);
    let before = piece(&app, id);
    pick(&mut app, OrbKind::Temper);
    app.act(MenuAction::Confirm);
    let after = piece(&app, id);
    assert_ne!(after.affixes, before.affixes);
    assert_eq!(have(&app, OrbKind::Temper), 1);
    let change = app.craft.change.as_ref().unwrap();
    assert_eq!((&change.before, &change.after), (&before, &after));
    let saved = reopened(&dir);
    assert_eq!((have(&saved, OrbKind::Temper), piece(&saved, id).affixes), (1, after.affixes));
}

#[test]
fn buying_spends_the_exact_price_and_is_saved_at_once() {
    let dir = folder("criar-compra");
    let (mut app, _) = at_the_orbs(&dir, RING, &[]);
    let price = app.data.orb(OrbKind::Seal).price.unwrap();
    app.session.as_mut().unwrap().world.player.workshop.fragments = price + 3;
    pick(&mut app, OrbKind::Seal);
    app.act(MenuAction::Buy);
    let fragments = |app: &App| app.session.as_ref().unwrap().world.player.workshop.fragments;
    assert_eq!((have(&app, OrbKind::Seal), fragments(&app)), (1, 3));
    // No controle, o mesmo Y manda apagar logo depois: o aviso da compra fica.
    app.act(MenuAction::Erase);
    assert_eq!(app.craft.note, format!("Comprou por {price} fragmentos."));
    let saved = reopened(&dir);
    assert_eq!((have(&saved, OrbKind::Seal), fragments(&saved)), (1, 3));
    app.act(MenuAction::Buy);
    assert_eq!(app.craft.note, format!("Faltam {} fragmentos.", price - 3));
    pick(&mut app, OrbKind::Curse);
    app.act(MenuAction::Buy);
    assert_eq!(app.craft.note, "Não se vende: só cai.");
    assert_eq!((have(&app, OrbKind::Seal), have(&app, OrbKind::Curse), fragments(&app)), (1, 0, 3));
}

#[test]
fn a_refused_orb_is_not_spent() {
    let dir = folder("criar-recusa");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(OrbKind::Ether, 1), (OrbKind::Chance, 1)]);
    let before = piece(&app, id);
    pick(&mut app, OrbKind::Ether);
    app.act(MenuAction::Confirm);
    assert_eq!(app.craft.note, "Só em capacete, luva, cinto ou bota.");
    pick(&mut app, OrbKind::Growth);
    app.act(MenuAction::Confirm);
    assert_eq!(app.craft.note, "Você não tem esse orbe.");
    assert_eq!((have(&app, OrbKind::Ether), have(&app, OrbKind::Chance)), (1, 1));
    assert_eq!(piece(&app, id), before);
    assert_eq!(app.craft.panel, crate::craft::Panel::List);
}

#[test]
fn the_cursed_orb_and_a_protected_piece_ask_before_spending() {
    use crate::craft::Panel;
    use MenuAction::*;
    let dir = folder("criar-confirma");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(OrbKind::Curse, 1), (OrbKind::Chance, 2)]);
    let asking = Panel::Confirm { yes: false, choice: None };
    pick(&mut app, OrbKind::Curse);
    app.act(Confirm);
    // O padrão é voltar: apertar E de novo não gasta.
    assert_eq!(app.craft.panel, asking);
    app.act(Confirm);
    assert_eq!((&app.craft.panel, have(&app, OrbKind::Curse)), (&Panel::List, 1));
    app.act(Confirm);
    app.act(Right);
    app.act(Confirm);
    assert_eq!((have(&app, OrbKind::Curse), piece(&app, id).cursed), (0, true));

    let dir = folder("criar-protegida");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(OrbKind::Chance, 2)]);
    app.session.as_mut().unwrap().world.player.toggle_favorite(id);
    app.act(Confirm);
    assert_eq!(app.craft.panel, asking);
    app.act(Back);
    assert_eq!((&app.craft.panel, have(&app, OrbKind::Chance)), (&Panel::List, 2));
    app.act(Confirm);
    app.act(Left);
    app.act(Confirm);
    assert_eq!(have(&app, OrbKind::Chance), 1);
}

#[test]
fn the_seal_and_the_essences_ask_which_status() {
    use crate::craft::Panel;
    use MenuAction::*;
    let dir = folder("criar-escolha");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(OrbKind::Seal, 1)]);
    pick(&mut app, OrbKind::Seal);
    app.act(Confirm);
    assert_eq!(app.craft.panel, Panel::Choose(0));
    app.act(Down);
    app.act(Confirm);
    assert_eq!(piece(&app, id).sealed, Some(AffixKind::Luck));
    assert_eq!(have(&app, OrbKind::Seal), 0);

    let forge_essence = OrbKind::Essence(Family::Forge);
    let dir = folder("criar-essencia");
    let (mut app, id) = at_the_orbs(&dir, RING, &[(forge_essence, 1)]);
    let world = &app.session.as_ref().unwrap().world;
    let choices = world.orb_choices(forge_essence, id);
    assert!(!choices.is_empty());
    pick(&mut app, forge_essence);
    app.act(Confirm);
    assert_eq!(app.craft.panel, Panel::Choose(0));
    app.act(Back);
    assert_eq!((&app.craft.panel, have(&app, forge_essence)), (&Panel::List, 1));
    app.act(Confirm);
    app.act(Confirm);
    assert_eq!(have(&app, forge_essence), 0);
    assert!(piece(&app, id).affixes.iter().any(|a| a.kind == choices[0]));
}

#[test]
fn only_the_orb_screen_buys() {
    let dir = folder("criar-so-aqui");
    let (mut app, _) = at_the_orbs(&dir, RING, &[]);
    app.act(MenuAction::Back);
    app.work_note = "aviso".into();
    app.act(MenuAction::Buy);
    assert_eq!((app.work_note.as_str(), app.cursor), ("aviso", forge::CRAFT_ROW));
}

#[test]
fn the_orbs_of_a_boss_chest_sound_after_the_pieces() {
    let dir = folder("bau-orbes");
    let (mut app, mut treasure) = at_the_chest(&dir);
    treasure.orbs = vec![OrbKind::Essence(Family::Forge)];
    app.go(Screen::Chest(treasure, app.clock));
    app.sounds.clear();
    wait(&mut app);
    assert!(app.sounds.contains(&Sfx::DropEpic), "{:?}", app.sounds);
}
