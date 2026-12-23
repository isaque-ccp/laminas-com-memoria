/// Um comando nos menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    Inventory,
    Pause,
}

/// O que as telas precisam saber para escolher a próxima.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuCtx {
    pub has_save: bool,
    pub cursor: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    ConfirmNewGame,
    ClassSelect,
    Playing,
    /// O ferreiro oferece as três espadas iniciais.
    Starter,
    Inventory,
    Paused,
    Dialog(String),
    Victory,
    Quit,
}

pub const CONTINUE: &str = "Continuar";
pub const NEW_GAME: &str = "Novo jogo";
pub const LEAVE: &str = "Sair";
pub const VOLUME: &str = "Volume";
pub const SHAKE: &str = "Tremor da tela";
pub const SAVE_AND_LEAVE: &str = "Salvar e sair";
pub const PAUSE_ITEMS: [&str; 4] = [CONTINUE, VOLUME, SHAKE, SAVE_AND_LEAVE];
pub const CONFIRM_ITEMS: [&str; 2] = ["Voltar", "Apagar e começar outro"];
/// Seis espadas e três atributos.
pub const INVENTORY_ROWS: usize = 9;

pub fn title_items(has_save: bool) -> &'static [&'static str] {
    if has_save {
        &[CONTINUE, NEW_GAME, LEAVE]
    } else {
        &[NEW_GAME, LEAVE]
    }
}

impl Screen {
    /// O mundo só avança durante o jogo.
    pub fn runs_world(&self) -> bool {
        *self == Screen::Playing
    }

    /// Quantas linhas o cursor percorre.
    pub fn rows(&self, has_save: bool) -> usize {
        match self {
            Screen::Title => title_items(has_save).len(),
            Screen::ConfirmNewGame => CONFIRM_ITEMS.len(),
            Screen::ClassSelect | Screen::Starter => 3,
            Screen::Inventory => INVENTORY_ROWS,
            Screen::Paused => PAUSE_ITEMS.len(),
            Screen::Playing | Screen::Dialog(_) | Screen::Victory | Screen::Quit => 1,
        }
    }
}

/// A tela seguinte a um comando. Sem mudança, devolve a mesma.
pub fn next(screen: &Screen, action: MenuAction, ctx: &MenuCtx) -> Screen {
    use MenuAction::*;
    match (screen, action) {
        (Screen::Title, Confirm) => match title_items(ctx.has_save)[ctx.cursor] {
            CONTINUE => Screen::Playing,
            NEW_GAME if ctx.has_save => Screen::ConfirmNewGame,
            NEW_GAME => Screen::ClassSelect,
            _ => Screen::Quit,
        },
        (Screen::ConfirmNewGame, Confirm) if ctx.cursor == 1 => Screen::ClassSelect,
        (Screen::ConfirmNewGame, Confirm | Back) | (Screen::ClassSelect, Back) => Screen::Title,
        (Screen::ClassSelect, Confirm) => Screen::Playing,
        (Screen::Playing, Inventory) => Screen::Inventory,
        (Screen::Playing, Pause) => Screen::Paused,
        (Screen::Paused, Confirm) => match PAUSE_ITEMS[ctx.cursor] {
            CONTINUE => Screen::Playing,
            SAVE_AND_LEAVE => Screen::Title,
            _ => Screen::Paused,
        },
        (Screen::Paused, Back | Pause)
        | (Screen::Inventory, Back | Inventory | Pause)
        | (Screen::Starter, Confirm | Back)
        | (Screen::Dialog(_) | Screen::Victory, Confirm | Back) => Screen::Playing,
        _ => screen.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(cursor: usize, has_save: bool) -> MenuCtx {
        MenuCtx { has_save, cursor }
    }

    #[test]
    fn continue_only_exists_with_a_saved_game() {
        assert!(!title_items(false).contains(&CONTINUE));
        assert_eq!(title_items(true)[0], CONTINUE);
        let confirm = |ctx| next(&Screen::Title, MenuAction::Confirm, &ctx);
        assert_eq!(confirm(at(0, true)), Screen::Playing);
        assert_eq!(confirm(at(0, false)), Screen::ClassSelect);
        assert_eq!(confirm(at(1, false)), Screen::Quit);
    }

    #[test]
    fn a_new_game_over_a_saved_one_asks_first() {
        let asked = next(&Screen::Title, MenuAction::Confirm, &at(1, true));
        assert_eq!(asked, Screen::ConfirmNewGame);
        let answer = |cursor| next(&asked, MenuAction::Confirm, &at(cursor, true));
        assert_eq!(answer(0), Screen::Title, "a primeira opção não apaga nada");
        assert_eq!(answer(1), Screen::ClassSelect);
        assert_eq!(next(&asked, MenuAction::Back, &at(1, true)), Screen::Title);
    }

    #[test]
    fn the_world_stops_outside_the_game_screen() {
        assert!(Screen::Playing.runs_world());
        for screen in [
            Screen::Paused,
            Screen::Inventory,
            Screen::Starter,
            Screen::Dialog("oi".into()),
            Screen::Victory,
            Screen::Title,
        ] {
            assert!(!screen.runs_world(), "{screen:?}");
        }
    }

    #[test]
    fn every_screen_over_the_game_can_be_closed() {
        for screen in [
            Screen::Paused,
            Screen::Inventory,
            Screen::Starter,
            Screen::Dialog("oi".into()),
            Screen::Victory,
        ] {
            let after = next(&screen, MenuAction::Back, &at(0, true));
            assert_eq!(after, Screen::Playing, "{screen:?}");
        }
        assert_eq!(
            next(&Screen::Paused, MenuAction::Confirm, &at(3, true)),
            Screen::Title
        );
        assert_eq!(
            next(&Screen::Paused, MenuAction::Confirm, &at(1, true)),
            Screen::Paused
        );
    }
}
