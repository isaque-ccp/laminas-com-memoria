use laminas_core::data::{ClassId, EnemyKind, SwordId};

use crate::storage;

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
    Map,
    Filter, Previous, Next, Gear,
    /// Passa a página de uma ficha que não coube.
    More,
    /// Apagar um save ou reciclar peças.
    Erase,
    /// Comprar um orbe na Forja.
    Buy,
}

/// O que as telas precisam saber para escolher a próxima.
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuCtx {
    /// Se existe algum save.
    pub has_save: bool,
    /// Se o save sob o cursor tem um jogo.
    pub filled: bool,
    /// Se o save sob o cursor é de outra versão.
    pub locked: bool,
    /// Se nenhum save pode receber um jogo novo sem que um seja apagado.
    pub no_room: bool,
    pub cursor: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    /// Os três saves, lado a lado.
    Saves,
    ConfirmErase,
    ClassSelect,
    Playing,
    /// O ferreiro oferece as três espadas iniciais.
    Starter,
    Backpack, ConfirmPieces,
    Inventory,
    /// O menu de equipamento, a página seguinte à mochila e às armas.
    Outfit,
    /// A aba de skills, depois do equipamento.
    Skills,
    /// A aba da árvore de passivas, entre Skills e Status.
    Tree,
    /// A escolha e o painel de ascendência, abertos pela árvore ou após o primeiro chefe.
    Ascent,
    /// A aba dos status, só para ver.
    Status,
    /// As escolhas em tela cheia: na criação, ou quando o personagem deve uma.
    FirstSkill,
    FirstMod,
    NewMod,
    Workshop,
    Recycle,
    /// Os orbes, abertos pela Forja.
    Craft,
    Chest(laminas_core::loot::Treasure, u32),
    Map,
    Paused,
    Dialog(String),
    Victory,
    /// Os três bônus de um chefe vencido. Só fecha com uma escolha.
    Boon(EnemyKind),
    /// De volta à porta do chefe: tentar de novo ou sair do castelo.
    Door(EnemyKind),
    /// Depois de descansar: ficar, ou viajar para uma destas fogueiras.
    Fire(Vec<u8>),
    Quit,
}

pub const CONTINUE: &str = "Continuar";
pub const NEW_GAME: &str = "Novo jogo";
pub const SAVES: &str = "Saves";
pub const LEAVE: &str = "Sair";
pub const VOLUME: &str = "Volume";
pub const SHAKE: &str = "Tremor da tela";
pub const FULLSCREEN: &str = "Tela cheia";
pub const SAVE_AND_LEAVE: &str = "Salvar e sair";
pub const PAUSE_ITEMS: [&str; 5] = [CONTINUE, VOLUME, SHAKE, FULLSCREEN, SAVE_AND_LEAVE];
pub const DOOR_ITEMS: [&str; 2] = ["Enfrentar de novo", "Sair do castelo"];
pub const CONFIRM_ITEMS: [&str; 2] = ["Voltar", "Apagar"];
/// As armas no inventário: as da vila e das missões, uma fila para cada reino, com a do chefe no fim, e
/// uma para as do viajante.
pub const RACK: [SwordId; SwordId::ALL.len()] = [
    SwordId::VentoRaso,
    SwordId::QuebraMuro,
    SwordId::Agulha,
    SwordId::LuaPartida,
    SwordId::EspinhoDaRainha,
    SwordId::FioDaForja,
    SwordId::Aticador,
    SwordId::LancaDoPortao,
    SwordId::Juramento,
    SwordId::Podadeira,
    SwordId::FerraoRubro,
    SwordId::HasteCarmesim,
    SwordId::UltimaGota,
    SwordId::LinguaBifida,
    SwordId::Mandibula,
    SwordId::CaudaLonga,
    SwordId::Presa,
    SwordId::DuasIrmas,
    SwordId::FimDeTarde,
    SwordId::VelaDeOsso,
    SwordId::CaminhoLongo,
    SwordId::MaosVazias,
];
/// Onde cada fila começa e quantas casas ela tem.
pub const SHELVES: [(usize, usize); 5] = [(0, 5), (5, 4), (9, 4), (13, 4), (17, 5)];
/// Só as armas: os atributos ficam na aba Status.
pub const INVENTORY_ROWS: usize = RACK.len();

/// A fila e a casa do cursor no inventário.
pub fn shelf_of(cursor: usize) -> (usize, usize) {
    let row = SHELVES.iter().rposition(|(from, _)| *from <= cursor);
    let row = row.unwrap_or(0);
    (row, cursor - SHELVES[row].0)
}

/// Para onde o cursor do inventário vai com uma seta, ou `None` se o comando não é uma.
pub fn stroll(cursor: usize, action: MenuAction) -> Option<usize> {
    let (row, col) = shelf_of(cursor);
    let (from, count) = SHELVES[row];
    let jump = |row: usize| {
        let (from, count) = SHELVES[row % SHELVES.len()];
        from + col.min(count - 1)
    };
    Some(match action {
        MenuAction::Up => jump(row + SHELVES.len() - 1),
        MenuAction::Down => jump(row + 1),
        MenuAction::Left => from + (col + count - 1) % count,
        MenuAction::Right => from + (col + 1) % count,
        _ => return None,
    })
}

pub fn title_items(has_save: bool) -> &'static [&'static str] {
    if has_save {
        &[CONTINUE, SAVES, LEAVE]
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
            Screen::Saves => storage::SAVES,
            Screen::ConfirmErase => CONFIRM_ITEMS.len(),
            Screen::ClassSelect => ClassId::ALL.len(),
            Screen::Starter | Screen::Boon(_) => 3,
            Screen::Door(_) => DOOR_ITEMS.len(),
            Screen::Fire(trips) => trips.len() + 1,
            Screen::Backpack=>1, Screen::ConfirmPieces=>2,
            Screen::Inventory => INVENTORY_ROWS,
            Screen::Outfit => crate::outfit::SPOTS.len(),
            Screen::Skills => 3,
            Screen::Tree | Screen::Ascent => 1,
            Screen::Status => crate::statbook::ROWS,
            // As telas de escolha contam as próprias opções, em `skillbook.rs`.
            Screen::FirstSkill | Screen::FirstMod | Screen::NewMod => 1,
            Screen::Workshop => 5,
            Screen::Recycle => 2,
            Screen::Craft => laminas_core::orb::OrbKind::ALL.len(),
            Screen::Chest(..) => 1,
            Screen::Paused => PAUSE_ITEMS.len(),
            Screen::Playing | Screen::Map | Screen::Dialog(_) | Screen::Victory | Screen::Quit => 1,
        }
    }
}

/// A tela seguinte a um comando. Sem mudança, devolve a mesma.
pub fn next(screen: &Screen, action: MenuAction, ctx: &MenuCtx) -> Screen {
    use MenuAction::*;
    match (screen, action) {
        (Screen::Title, Confirm) => match title_items(ctx.has_save)[ctx.cursor] {
            CONTINUE => Screen::Playing,
            SAVES => Screen::Saves,
            // Os três são de outra versão: o jogador escolhe qual afastar.
            NEW_GAME if ctx.no_room => Screen::Saves,
            NEW_GAME => Screen::ClassSelect,
            _ => Screen::Quit,
        },
        (Screen::Saves, Confirm) if ctx.filled => Screen::Playing,
        (Screen::Saves, Confirm) if ctx.locked => Screen::Saves,
        (Screen::Saves, Confirm) => Screen::ClassSelect,
        (Screen::Saves, Erase) if ctx.filled || ctx.locked => Screen::ConfirmErase,
        (Screen::ConfirmErase, Confirm | Back) => Screen::Saves,
        (Screen::ClassSelect, Back) if ctx.has_save => Screen::Saves,
        (Screen::Saves | Screen::ClassSelect, Back) => Screen::Title,
        (Screen::ClassSelect, Confirm) => Screen::FirstSkill,
        (Screen::Playing, Inventory) => Screen::Backpack,
        (Screen::Playing, Gear) | (Screen::Backpack, Map) => Screen::Inventory,
        (Screen::Backpack, Inventory) => Screen::Outfit,
        (Screen::Backpack, Back|Pause) => Screen::Playing,
        (Screen::ConfirmPieces, Confirm|Back|Pause) => Screen::Backpack,
        (Screen::Playing, Pause) => Screen::Paused,
        (Screen::Playing, Map) => Screen::Map,
        (Screen::Inventory, Inventory) => Screen::Outfit,
        (Screen::Outfit, Map) => Screen::Workshop,
        (Screen::Outfit, Inventory) => Screen::Skills,
        (Screen::Skills, Inventory) => Screen::Tree,
        (Screen::Tree, Inventory) => Screen::Status,
        (Screen::Ascent, Back | Pause) => Screen::Tree,
        (Screen::Workshop, Back | Pause | Inventory) => Screen::Playing,
        (Screen::Recycle, Confirm | Back | Pause) => Screen::Workshop,
        (Screen::Craft, Pause | Inventory) => Screen::Playing,
        (Screen::Chest(..), Confirm | Back) => Screen::Playing,
        (Screen::Paused, Confirm) => match PAUSE_ITEMS[ctx.cursor] {
            CONTINUE => Screen::Playing,
            SAVE_AND_LEAVE => Screen::Title,
            _ => Screen::Paused,
        },
        (Screen::Paused, Back | Pause)
        | (Screen::Inventory, Back | Pause)
        | (Screen::Map, Back | Map | Pause | Confirm)
        | (Screen::Outfit, Back | Pause)
        | (Screen::Skills, Back | Pause)
        | (Screen::Tree, Back | Pause)
        | (Screen::Status, Back | Inventory | Pause)
        | (Screen::Starter, Confirm | Back)
        | (Screen::Boon(_), Confirm)
        | (Screen::Door(_), Confirm | Back)
        | (Screen::Fire(_), Confirm | Back | Pause)
        | (Screen::Dialog(_) | Screen::Victory, Confirm | Back) => Screen::Playing,
        _ => screen.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(cursor: usize, has_save: bool) -> MenuCtx {
        MenuCtx {
            has_save,
            filled: has_save,
            cursor,
            ..Default::default()
        }
    }

    #[test]
    fn the_arrows_reach_every_weapon() {
        for id in SwordId::ALL {
            assert_eq!(RACK.iter().filter(|r| **r == id).count(), 1, "{id:?}");
        }
        let mut seen = vec![0];
        let mut n = 0;
        while n < seen.len() {
            use MenuAction::*;
            for action in [Up, Down, Left, Right] {
                let to = stroll(seen[n], action).unwrap();
                if !seen.contains(&to) {
                    seen.push(to);
                }
            }
            n += 1;
        }
        assert_eq!(seen.len(), INVENTORY_ROWS);
        assert_eq!(stroll(0, MenuAction::Confirm), None);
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
    fn an_empty_save_starts_a_game_and_a_full_one_opens_it() {
        let screen = next(&Screen::Title, MenuAction::Confirm, &at(1, true));
        assert_eq!(screen, Screen::Saves);
        let empty = MenuCtx {
            filled: false,
            ..at(1, true)
        };
        let full = at(0, true);
        let go = |action, ctx| next(&Screen::Saves, action, ctx);
        assert_eq!(go(MenuAction::Confirm, &full), Screen::Playing);
        assert_eq!(go(MenuAction::Confirm, &empty), Screen::ClassSelect);
        assert_eq!(go(MenuAction::Erase, &empty), Screen::Saves);
        assert_eq!(go(MenuAction::Erase, &full), Screen::ConfirmErase);
        assert_eq!(go(MenuAction::Back, &empty), Screen::Title);
        let back = next(&Screen::ClassSelect, MenuAction::Back, &empty);
        assert_eq!(back, Screen::Saves);
        // O save de outra versão não abre nem recebe um jogo novo, mas dá para afastá-lo.
        let locked = MenuCtx {
            locked: true,
            ..empty
        };
        assert_eq!(go(MenuAction::Confirm, &locked), Screen::Saves);
        assert_eq!(go(MenuAction::Erase, &locked), Screen::ConfirmErase);
        let full_of_old = MenuCtx {
            no_room: true,
            ..at(0, false)
        };
        let new = next(&Screen::Title, MenuAction::Confirm, &full_of_old);
        assert_eq!(new, Screen::Saves);
    }

    #[test]
    fn the_world_stops_outside_the_game_screen() {
        assert!(Screen::Playing.runs_world());
        for screen in [
            Screen::Paused,
            Screen::Inventory,
            Screen::Outfit,
            Screen::Map,
            Screen::Starter,
            Screen::Dialog("oi".into()),
            Screen::Victory,
            Screen::Boon(EnemyKind::Bragar),
            Screen::Door(EnemyKind::Akane),
            Screen::Fire(vec![0]),
            Screen::Title,
        ] {
            assert!(!screen.runs_world(), "{screen:?}");
        }
    }

    #[test]
    fn the_same_key_walks_through_both_inventory_pages() {
        let mut screen = Screen::Playing;
        let pages = [
            Screen::Backpack,
            Screen::Outfit,
            Screen::Skills,
            Screen::Tree,
            Screen::Status,
            Screen::Playing,
        ];
        for page in pages {
            screen = next(&screen, MenuAction::Inventory, &at(0, true));
            assert_eq!(screen, page);
        }
    }

    #[test]
    fn a_boon_has_to_be_chosen() {
        let screen = Screen::Boon(EnemyKind::Bragar);
        for action in [MenuAction::Back, MenuAction::Pause] {
            assert_eq!(next(&screen, action, &at(0, true)), screen);
        }
        let after = next(&screen, MenuAction::Confirm, &at(2, true));
        assert_eq!(after, Screen::Playing);
    }

    #[test]
    fn every_screen_over_the_game_can_be_closed() {
        for screen in [
            Screen::Paused,
            Screen::Inventory,
            Screen::Outfit,
            Screen::Map,
            Screen::Starter,
            Screen::Dialog("oi".into()),
            Screen::Victory,
            Screen::Door(EnemyKind::Bragar),
            Screen::Fire(vec![0, 4]),
        ] {
            let after = next(&screen, MenuAction::Back, &at(0, true));
            assert_eq!(after, Screen::Playing, "{screen:?}");
        }
        assert_eq!(
            next(&Screen::Paused, MenuAction::Confirm, &at(4, true)),
            Screen::Title
        );
        assert_eq!(
            next(&Screen::Paused, MenuAction::Confirm, &at(1, true)),
            Screen::Paused
        );
    }
}
