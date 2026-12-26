//! O menu de equipamento: oito espaços em volta do personagem, a ficha do que está neles, a lista
//! do que cabe em cada um e a soma do que se veste.
use std::cmp::Reverse;

use laminas_core::data::SwordId;
use laminas_core::gear::{AffixKind, Family, Gear, GearId, Slot};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::player::Player;
use laminas_core::stats::cap;
use laminas_core::workshop::Item;
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::art;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::{Font, LINE};
use crate::gauges::Trade;
use crate::hud::{
    self, BREATH, DARK, EMPTY, FADED, GOLD, ORANGE, PANEL, PAPER, SKY, SLOT, rarity_color,
};
use crate::menus::{boon_icon, hint, realm_color, waves};
use crate::screens::MenuAction;
use crate::spoils::{Card, name_of, percent_text, set_count, sheet};
use crate::sprites::{Look, Sheet, Sprites};

/// Um dos oito lugares do menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Wear(Slot),
    Hand(usize),
}

/// Na ordem do cursor: a coluna da esquerda e depois a da direita.
pub const SPOTS: [Spot; 8] = [
    Spot::Wear(Slot::Helm),
    Spot::Wear(Slot::Glove),
    Spot::Wear(Slot::Belt),
    Spot::Wear(Slot::Boot),
    Spot::Hand(0),
    Spot::Hand(1),
    Spot::Wear(Slot::Ring),
    Spot::Wear(Slot::Amulet),
];

/// Um item da lista de um espaço.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    Piece(GearId),
    /// Um amuleto que ainda não veio: a lista diz onde procurar.
    Unfound(CharmKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// O comando troca de tela.
    Pass,
    Done,
    /// O que está vestido mudou e precisa ser salvo.
    Changed,
}

/// Itens da lista lado a lado.
const PAGE: usize = 6;
/// Largura de uma casa da soma, e quantas cabem em cada uma das duas colunas.
const CELL_W: f32 = 74.0;
#[cfg(test)]
const CELLS: usize = 7;
/// As casas que aparecem embaixo do personagem.
const MAIN_CELLS: usize = 8;
/// O vão entre as duas colunas de espaços.
const MIDDLE_W: u32 = 101;
/// Largura dos textos corridos nos painéis.
const TEXT_W: u32 = 148;
/// Largura do nome de um bônus de chefe, ao lado do ícone.
#[cfg(test)]
const BOON_W: u32 = 132;
const RIGHT: Rect = Rect {
    x: 161.0,
    y: 13.0,
    w: 158.0,
    h: 152.0,
};
/// A ficha do espaço escolhido.
pub(crate) const SLOT_SHEET: Rect = Rect {
    x: 163.0,
    y: 15.0,
    w: 154.0,
    h: 148.0,
};
/// A ficha na lista, embaixo da fila de ícones.
pub(crate) const LIST_SHEET: Rect = Rect {
    x: 163.0,
    y: 41.0,
    w: 154.0,
    h: 123.0,
};
const ONE_IN_HAND: &str = "Uma espada fica sempre na mão: troque, não tire";

#[derive(Default)]
pub struct Outfit {
    /// A lista aberta, e o item sob o cursor.
    pub list: Option<usize>,
    /// A segunda vista, com os conjuntos e a soma inteira.
    pub sets: bool,
    pub note: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Total {
    pub label: &'static str,
    pub value: String,
    pub capped: bool,
}

/// A peça que está neste lugar.
fn worn(p: &Player, spot: Spot) -> Option<&Gear> {
    match spot {
        Spot::Wear(slot) => p.worn(slot),
        Spot::Hand(hand) => p.equipped[hand].and_then(|sword| p.gear_of(sword)),
    }
}

fn fits(gear: &Gear, spot: Spot) -> bool {
    match spot {
        Spot::Wear(slot) => gear.item.slot() == Some(slot),
        Spot::Hand(_) => gear.sword().is_some(),
    }
}

/// O que cabe no lugar, do melhor grau ao pior; no mesmo grau, a peça em uso primeiro. Nos
/// amuletos, os tipos que faltam vêm no fim.
pub fn entries(p: &Player, spot: Spot) -> Vec<Entry> {
    let used = worn(p, spot).map(|g| g.id);
    let mut mine: Vec<&Gear> = p.gear().iter().filter(|g| fits(g, spot)).collect();
    mine.sort_by_key(|g| {
        (
            Reverse(g.rarity),
            Some(g.id) != used,
            g.sword().map(|s| s as usize),
            g.id,
        )
    });
    let mut mine: Vec<GearId> = mine.into_iter().map(|g| g.id).collect();
    crate::forge::strongest_first(p, &mut mine);
    let mut all: Vec<Entry> = mine.into_iter().map(Entry::Piece).collect();
    if spot == Spot::Wear(Slot::Amulet) {
        let missing = CharmKind::ALL
            .into_iter()
            .filter(|&kind| p.current(Item::Amulet(kind)).is_none());
        all.extend(missing.map(Entry::Unfound));
    }
    all
}

/// Se X tira alguma coisa daqui.
fn removable(p: &Player, spot: Spot) -> bool {
    matches!(spot, Spot::Wear(slot) if p.worn(slot).is_some())
}

/// O que está valendo de verdade: o vestido, os bônus dos chefes, a espada na mão e os limites.
/// As oito primeiras casas aparecem sempre; as outras, só quando não são zero.
pub fn totals(p: &Player) -> Vec<Total> {
    let b = p.bonus;
    let percent = |v: f32| (v * 100.0).round();
    let total = |label, value: String| Total {
        label,
        value,
        capped: false,
    };
    // Os status já somam a arma na mão e param no limite.
    let at_limit = |kind| cap(kind).is_some_and(|limit| p.stat_raw(kind) >= limit);
    let off = percent(p.stat(AffixKind::Light));
    let mut all = vec![
        total("Vida", format!("{}", p.max_hp.round())),
        total("Escudo", format!("{}", p.max_ward.round())),
        total("Mana", format!("{}", p.max_mana.round())),
        total("Fôlego", format!("{}", p.max_stamina.round())),
        total(
            "Dano",
            format!("+{}", percent_text(p.stat(AffixKind::Edge))),
        ),
        Total {
            label: "Crítico",
            value: format!("{}%", percent(p.stat(AffixKind::Keen))),
            capped: at_limit(AffixKind::Keen),
        },
        Total {
            label: "Guarda",
            value: format!("{}%", percent(p.stat(AffixKind::Guard))),
            capped: at_limit(AffixKind::Guard),
        },
        Total {
            label: "Esquiva",
            value: if off > 0.0 {
                format!("-{off}%")
            } else {
                "0%".into()
            },
            capped: at_limit(AffixKind::Light),
        },
    ];
    let shares = [
        ("Postura", AffixKind::Weight),
        ("Ritmo", AffixKind::Rhythm),
        ("Cura", AffixKind::Mend),
        ("Sorte", AffixKind::Luck),
    ]
    .map(|(label, kind)| (label, p.stat(kind)));
    for (label, value) in shares {
        if value > 0.0 {
            all.push(total(label, format!("+{}%", percent(value))));
        }
    }
    let thirst = b.thirst + p.stat(AffixKind::Thirst) * p.max_hp;
    for (label, value) in [("Sede", thirst), ("Véu", b.veil)] {
        if value > 0.0 {
            all.push(total(label, format!("+{}", value.round())));
        }
    }
    all
}

impl Outfit {
    pub fn act(&mut self, cursor: &mut usize, world: &mut World, action: MenuAction) -> Reply {
        use MenuAction::*;
        self.note = "";
        if matches!(action, Inventory | Pause | Map) {
            return Reply::Pass;
        }
        if self.sets {
            if matches!(action, Back | Filter) {
                self.sets = false;
            }
            return Reply::Done;
        }
        let spot = SPOTS[*cursor % SPOTS.len()];
        if action == Erase {
            // Tirar muda a ordem da lista: o cursor segue na mesma peça.
            let seen = self.list.and_then(|at| entries(&world.player, spot).get(at).copied());
            let reply = self.take_off(world, spot);
            if let Some(seen) = seen {
                self.list = entries(&world.player, spot).iter().position(|e| *e == seen);
            }
            return reply;
        }
        let list = entries(&world.player, spot);
        if let Some(at) = self.list {
            let len = list.len().max(1);
            let at = at.min(len - 1);
            match action {
                Back => self.list = None,
                Left | Up => self.list = Some((at + len - 1) % len),
                Right | Down => self.list = Some((at + 1) % len),
                Previous | Next => {
                    let pages = len.div_ceil(PAGE);
                    let step = if action == Next { 1 } else { pages - 1 };
                    let page = (at / PAGE + step) % pages;
                    self.list = Some((page * PAGE + at % PAGE).min(len - 1));
                }
                Confirm => {
                    if let Some(&Entry::Piece(id)) = list.get(at)
                        && worn(&world.player, spot).is_none_or(|g| g.id != id)
                    {
                        let done = match spot {
                            Spot::Wear(_) => world.wear(id),
                            Spot::Hand(hand) => world.player.equip_gear(hand, id),
                        };
                        if done {
                            self.list = None;
                            return Reply::Changed;
                        }
                    }
                }
                _ => {}
            }
            return Reply::Done;
        }
        match action {
            // Cada coluna tem quatro: para os lados atravessa, para cima e baixo dá a volta nela.
            Up => *cursor = *cursor / 4 * 4 + (*cursor + 3) % 4,
            Down => *cursor = *cursor / 4 * 4 + (*cursor + 1) % 4,
            Left | Right => *cursor = (*cursor + 4) % SPOTS.len(),
            Confirm if !list.is_empty() => self.list = Some(0),
            Filter => self.sets = true,
            Back => return Reply::Pass,
            _ => {}
        }
        Reply::Done
    }

    fn take_off(&mut self, world: &mut World, spot: Spot) -> Reply {
        match spot {
            Spot::Wear(slot) if world.take_off(slot) => Reply::Changed,
            Spot::Wear(_) => Reply::Done,
            Spot::Hand(_) => {
                self.note = ONE_IN_HAND;
                Reply::Done
            }
        }
    }
}

fn spot_name(spot: Spot) -> &'static str {
    match spot {
        Spot::Hand(0) => "Espada 1",
        Spot::Hand(_) => "Espada 2",
        Spot::Wear(Slot::Helm) => "Capacete",
        Spot::Wear(Slot::Glove) => "Luva",
        Spot::Wear(Slot::Belt) => "Cinto",
        Spot::Wear(Slot::Boot) => "Bota",
        Spot::Wear(Slot::Ring) => "Anel",
        Spot::Wear(Slot::Amulet) => "Amuleto",
    }
}

/// Para que o lugar serve e de onde vêm as peças dele.
fn about(spot: Spot) -> (&'static str, &'static str) {
    const ARMOR: &str = "Cai de inimigos, guardas, covis e baús de chefes. Cada reino tem a sua; na Floresta, a do Andarilho.";
    match spot {
        Spot::Hand(_) => (
            "A espada que você empunha nesta mão. Q troca de mão na luta.",
            "O ferreiro dá a primeira. As outras vêm de inimigos, chefes e missões.",
        ),
        Spot::Wear(Slot::Helm) => ("Aumenta a vida máxima.", ARMOR),
        Spot::Wear(Slot::Glove) => ("Aumenta o dano.", ARMOR),
        Spot::Wear(Slot::Belt) => ("Aumenta o fôlego máximo.", ARMOR),
        Spot::Wear(Slot::Boot) => ("Deixa a esquiva mais barata.", ARMOR),
        Spot::Wear(Slot::Ring) => ("Dá chance de crítico.", ARMOR),
        Spot::Wear(Slot::Amulet) => (
            "Um poder que depende do tipo do amuleto.",
            "Vem de inimigos, cada um com o seu preferido, e de baús de chefes.",
        ),
    }
}

/// A linha de comandos da vista dos espaços. `open` diz o que E abre, se abre algo.
fn slot_hint(open: Option<&str>, off: bool) -> String {
    let open = open.map_or(String::new(), |what| format!("E {what}   "));
    let off = if off { "X tirar   " } else { "" };
    format!("{open}{off}F conjuntos   Tab skills   M forja   Esc sair")
}

fn list_hint(pages: bool, wear: bool, off: bool) -> String {
    let pages = if pages { "Q R página   " } else { "" };
    let wear = if wear { "E vestir   " } else { "" };
    let off = if off { "X tirar   " } else { "" };
    format!("← → ver   {pages}{wear}{off}Esc voltar")
}

const SETS_HINT: &str = "F ou Esc voltar   M forja";

#[cfg(test)]
fn hints() -> Vec<String> {
    let mut all = vec![SETS_HINT.to_string()];
    for a in [false, true] {
        for b in [false, true] {
            for open in [
                None,
                Some("trocar"),
                Some("escolher"),
                Some("procurar"),
                Some("ver"),
            ] {
                all.push(slot_hint(open, a));
            }
            all.push(list_hint(a, b, false));
            all.push(list_hint(a, b, true));
        }
    }
    all
}

fn short_name(realm: Realm) -> &'static str {
    match realm {
        Realm::Forge => "Forja",
        Realm::Blood => "Sangue",
        Realm::Venom => "Veneno",
    }
}

fn right(font: &Font, text: &str, x: f32, y: f32, color: Color) {
    font.draw(text, x - font.width(text) as f32, y, color);
}

fn outline(r: Rect, out: f32, thick: f32, color: Color) {
    draw_rectangle_lines(
        r.x - out,
        r.y - out,
        r.w + 2.0 * out,
        r.h + 2.0 * out,
        thick,
        color,
    );
}

/// O cursor das outras telas: moldura dourada com cantos claros.
fn cursor_on(r: Rect) {
    outline(r, 2.0, 2.4, GOLD);
    for x in [r.x - 2.0, r.right() - 1.0] {
        for y in [r.y - 2.0, r.bottom() - 1.0] {
            draw_rectangle(x, y, 3.0, 3.0, PAPER);
        }
    }
}

/// A moldura e o ícone de uma peça, na cor do grau.
fn tile(sprites: &Sprites, r: Rect, gear: &Gear, clock: u32) {
    let c = rarity_color(gear.rarity);
    sprites.frame(SLOT, r, WHITE);
    draw_rectangle(
        r.x + 1.0,
        r.y + 1.0,
        r.w - 2.0,
        r.h - 2.0,
        Color { a: 0.2, ..c },
    );
    outline(r, -0.5, 1.4, c);
    let middle = r.center();
    hud::gear_icon(sprites, gear, (middle.x, middle.y), 1.0, clock);
}

/// O desenho apagado de um lugar vazio.
fn silhouette(sprites: &Sprites, r: Rect, spot: Spot) {
    sprites.frame(SLOT, r, WHITE);
    draw_rectangle(
        r.x + 2.0,
        r.y + 2.0,
        r.w - 4.0,
        r.h - 4.0,
        Color { a: 0.55, ..EMPTY },
    );
    let (x, y) = (r.center().x, r.center().y);
    let tint = Color::new(0.09, 0.07, 0.15, 0.9);
    let look = Look {
        tint,
        ..Look::default()
    };
    match spot {
        Spot::Hand(_) => {
            let look = Look {
                turn: -std::f32::consts::FRAC_PI_4,
                scale: 0.62,
                ..look
            };
            sprites.draw(
                Sheet::Swords,
                SwordId::VentoRaso as u32,
                (x - 20.0, y - 8.0),
                look,
            );
        }
        Spot::Wear(Slot::Amulet) => hud::charm_icon(sprites, CharmKind::Heart, (x, y), 1.2, tint),
        Spot::Wear(slot) => {
            let look = Look { scale: 1.2, ..look };
            let frame = hud::wear_frame(slot, Family::Wanderer);
            sprites.draw(Sheet::Wear, frame, (x - 8.0, y - 8.0), look);
        }
    }
}

/// Onde fica cada um dos oito espaços.
fn slot_rect(at: usize) -> Rect {
    let x = if at < 4 { 6.0 } else { 133.0 };
    Rect::new(x, 17.0 + (at % 4) as f32 * 24.0, 22.0, 22.0)
}

fn panel(sprites: &Sprites, r: Rect) {
    sprites.frame(PANEL, r, WHITE);
}

fn header(app: &App, font: &Font, sprites: &Sprites, title: &str) {
    let Some(s) = &app.session else { return };
    let p = &s.world.player;
    font.draw(title, 6.0, 1.0, GOLD);
    let wallet = format!(
        "Fortuna {}   {} frag.",
        s.world.fortune(),
        p.workshop.fragments
    );
    right(font, &wallet, 314.0, 1.0, SKY);
    // Os presentes já ganhos, ao lado do título.
    if !app.outfit.sets {
        let from = 14.0 + font.width(title) as f32;
        for (n, boon) in p.boons.iter().enumerate() {
            boon_icon(sprites, *boon, (from + n as f32 * 14.0, 6.0), 0.75);
        }
    }
}

/// Em que peça e em que página se está. Com peças demais para caber entre os espaços, só a peça.
fn place_in_list(font: &Font, item: usize, len: usize) -> String {
    let short = format!("{} de {len}", item + 1);
    if len <= PAGE {
        return short;
    }
    let full = format!("{short}   pág. {}/{}", item / PAGE + 1, len.div_ceil(PAGE));
    if font.width(&full) <= MIDDLE_W { full } else { short }
}

/// A metade esquerda: o personagem no meio e os oito espaços em volta.
fn figure(app: &App, font: &Font, sprites: &Sprites, p: &Player) {
    panel(sprites, Rect::new(1.0, 13.0, 159.0, 101.0));
    let at = app.cursor % SPOTS.len();
    draw_circle(80.0, 62.0, 30.0, Color { a: 0.35, ..EMPTY });
    draw_circle(80.0, 62.0, 22.0, Color { a: 0.35, ..EMPTY });
    draw_ellipse(80.0, 87.0, 20.0, 5.0, 0.0, Color { a: 0.5, ..DARK });
    let frame = art::player_row(p.class) * 48 + app.clock / 16 % 4;
    let look = Look {
        scale: 3.0,
        ..Look::default()
    };
    sprites.draw(Sheet::Player, frame, (64.0, 49.0), look);
    font.centered(spot_name(SPOTS[at]), 80.0, 16.0, GOLD);
    // Com a lista aberta, o lugar do nome diz em que peça e em que página se está.
    match app.outfit.list {
        Some(item) => {
            let len = entries(p, SPOTS[at]).len().max(1);
            let item = item.min(len - 1);
            font.centered(&place_in_list(font, item, len), 80.0, 98.0, PAPER);
        }
        None => {
            let who = format!("{}  Nv {}", app.data.class(p.class).name, p.level);
            font.centered(&who, 80.0, 98.0, FADED);
        }
    }
    for (n, spot) in SPOTS.into_iter().enumerate() {
        let r = slot_rect(n);
        match worn(p, spot) {
            Some(gear) => tile(sprites, r, gear, app.clock),
            None => silhouette(sprites, r, spot),
        }
        if n == at {
            cursor_on(r);
        }
    }
    // A espada que está em uso tem um ponto ao lado.
    if p.sword().is_some() {
        let hand = slot_rect(4 + p.active);
        draw_circle(hand.x - 5.0, hand.center().y, 1.8, GOLD);
    }
}

/// Os três conjuntos, com uma conta acesa para cada peça.
fn beads(x: f32, y: f32, have: usize, color: Color) {
    for n in 0..4 {
        let x = x + n as f32 * 8.0;
        draw_circle(x, y, 3.2, DARK);
        draw_circle(x, y, 2.3, if n < have { color } else { EMPTY });
    }
}

fn cells(font: &Font, all: &[Total], x: f32, y: f32, step: f32) {
    for (n, t) in all.iter().enumerate() {
        let x = x + (n % 2) as f32 * (CELL_W + 4.0);
        let y = y + (n / 2) as f32 * step;
        font.draw(t.label, x, y, FADED);
        // No limite, o valor muda de cor e ganha um sublinhado.
        let color = if t.capped { ORANGE } else { PAPER };
        right(font, &t.value, x + CELL_W, y, color);
        if t.capped {
            let w = font.width(&t.value) as f32;
            draw_rectangle(x + CELL_W - w, y + 9.5, w, 1.0, ORANGE);
        }
    }
}

/// Embaixo do personagem: os conjuntos e o principal da soma.
fn summary(font: &Font, p: &Player) {
    for (n, realm) in Realm::ALL.into_iter().enumerate() {
        let middle = 28.0 + n as f32 * 52.0;
        let have = p.set(realm);
        let color = if have >= 2 { realm_color(realm) } else { FADED };
        font.centered(short_name(realm), middle, 113.0, color);
        beads(middle - 12.0, 126.0, have, realm_color(realm));
    }
    let all = totals(p);
    cells(font, &all[..MAIN_CELLS], 5.0, 129.0, 9.0);
}

/// O que fica embaixo da ficha de um amuleto: o que ele é, de onde vem e a Fortuna da moeda.
fn lore(app: &App, font: &Font, kind: CharmKind, gear: Option<&Gear>, mut y: f32, floor: f32) {
    let x = SLOT_SHEET.x + 3.0;
    let text = app.texts.charm(kind);
    let mut block = |text: &str, color: Color| {
        let lines = font.wrap(text, TEXT_W).len() as f32;
        if y + lines * LINE <= floor {
            y = font.paragraph(text, x, y, TEXT_W, color);
        }
    };
    if let Some(gear) = gear.filter(|_| kind == CharmKind::Luck) {
        block(&format!("+{} de Fortuna", gear.rarity.coin_bonus()), BREATH);
    }
    block(&format!("De: {}", text.from), FADED);
    block(&text.text, PAPER);
}

fn piece_sheet(
    app: &App,
    font: &Font,
    p: &Player,
    gear: &Gear,
    against: Option<&Gear>,
    foot: &str,
    area: Rect,
) {
    let lines = [foot];
    let footer: &[&str] = if foot.is_empty() { &[] } else { &lines };
    let card = Card {
        gear,
        against,
        set: set_count(p, gear),
        trade: Trade::of(p, &app.data.loot, gear, against),
        damage: p.bonus.sheet.get(AffixKind::Edge),
        new: false,
        footer,
        progress: None,
        page: app.page,
    };
    let height = sheet(&card, &app.data, font, area);
    if let Item::Amulet(kind) = gear.item {
        lore(
            app,
            font,
            kind,
            Some(gear),
            area.y + height + 2.0,
            RIGHT.bottom() - 2.0,
        );
    }
}

/// A ficha do espaço sob o cursor, ou a explicação dele se está vazio.
fn chosen_slot(app: &App, font: &Font, p: &Player) {
    let spot = SPOTS[app.cursor % SPOTS.len()];
    if let Some(gear) = worn(p, spot) {
        let foot = match spot {
            Spot::Hand(hand) => format!("Na mão {}", hand + 1),
            Spot::Wear(_) => "Em uso".into(),
        };
        piece_sheet(app, font, p, gear, None, &foot, SLOT_SHEET);
        return;
    }
    let x = SLOT_SHEET.x + 3.0;
    font.draw(spot_name(spot), x, 17.0, GOLD);
    font.draw("Vazio", x, 29.0, FADED);
    let (what, from) = about(spot);
    let y = font.paragraph(what, x, 46.0, TEXT_W, PAPER);
    let y = font.paragraph(from, x, y + 6.0, TEXT_W, FADED);
    let have = p.gear().iter().filter(|g| fits(g, spot)).count();
    if have > 0 {
        let plural = if have == 1 { "peça" } else { "peças" };
        font.draw(&format!("{have} {plural} na mochila"), x, y + 8.0, BREATH);
    }
}

/// A lista do que cabe no espaço: uma fila de ícones e a ficha do escolhido, contra o vestido.
fn list(app: &App, font: &Font, sprites: &Sprites, p: &Player, at: usize) {
    let spot = SPOTS[app.cursor % SPOTS.len()];
    let all = entries(p, spot);
    if all.is_empty() {
        return;
    }
    let at = at.min(all.len() - 1);
    let page = at / PAGE;
    let used = worn(p, spot);
    for (n, entry) in all.iter().skip(page * PAGE).take(PAGE).enumerate() {
        let r = Rect::new(165.0 + n as f32 * 25.4, 17.0, 22.0, 22.0);
        match *entry {
            Entry::Piece(id) => {
                let Some(gear) = p.gear_by(id) else { continue };
                tile(sprites, r, gear, app.clock);
                if used.is_some_and(|g| g.id == id) {
                    // Um visto marca a peça em uso.
                    draw_rectangle(r.right() - 9.0, r.y, 9.0, 8.0, DARK);
                    draw_line(
                        r.right() - 8.0,
                        r.y + 3.5,
                        r.right() - 5.5,
                        r.y + 6.0,
                        1.7,
                        BREATH,
                    );
                    draw_line(
                        r.right() - 5.8,
                        r.y + 6.0,
                        r.right() - 1.0,
                        r.y + 1.0,
                        1.7,
                        BREATH,
                    );
                } else if p.in_hand(id) {
                    draw_rectangle(r.right() - 7.0, r.y, 7.0, 7.0, DARK);
                    draw_circle(r.right() - 3.5, r.y + 3.5, 2.0, SKY);
                }
            }
            Entry::Unfound(_) => {
                sprites.frame(SLOT, r, Color { a: 0.6, ..WHITE });
                font.centered("?", r.center().x, r.y + 5.0, FADED);
            }
        }
        if page * PAGE + n == at {
            cursor_on(r);
        }
    }
    let x = SLOT_SHEET.x + 3.0;
    match all[at] {
        Entry::Piece(id) => {
            let Some(gear) = p.gear_by(id) else { return };
            let mine = used.is_some_and(|g| g.id == id);
            let foot = match spot {
                _ if mine => "Em uso",
                Spot::Hand(hand) if p.in_hand(id) => {
                    ["Na mão 2: E troca", "Na mão 1: E troca"][hand]
                }
                _ => "",
            };
            piece_sheet(app, font, p, gear, used.filter(|_| !mine), foot, LIST_SHEET);
        }
        Entry::Unfound(kind) => {
            let name = name_of(Item::Amulet(kind), &app.data);
            font.draw(name, x, 45.0, PAPER);
            let y = font.paragraph(
                "Você ainda não encontrou este amuleto.",
                x,
                59.0,
                TEXT_W,
                FADED,
            );
            let from = format!("De: {}", app.texts.charm(kind).from);
            let y = font.paragraph(&from, x, y + 3.0, TEXT_W, BREATH);
            let set = app.texts.set(kind.realm());
            font.paragraph(&set.name, x, y + 3.0, TEXT_W, realm_color(kind.realm()));
        }
    }
}

/// A segunda vista: o que cada conjunto dá, a soma inteira e os presentes dos chefes.
fn sets_view(app: &App, font: &Font, sprites: &Sprites, p: &Player) {
    panel(sprites, Rect::new(1.0, 13.0, 158.0, 152.0));
    panel(sprites, RIGHT);
    let mut y = 18.0;
    for realm in Realm::ALL {
        let set = app.texts.set(realm);
        let have = p.set(realm);
        let color = if have >= 2 { realm_color(realm) } else { FADED };
        font.draw(&set.name, 6.0, y, color);
        beads(126.0, y + 5.0, have, realm_color(realm));
        y += 13.0;
        for (need, text) in [(2, &set.two), (4, &set.four)] {
            let color = if have >= need { PAPER } else { FADED };
            y = font.paragraph(&format!("{need}: {text}"), 6.0, y, TEXT_W, color);
        }
        y += 8.0;
    }
    cells(font, &totals(p), 164.0, 16.0, 9.0);
    draw_rectangle(166.0, 82.0, 148.0, 1.0, EMPTY);
    font.draw("Bônus dos chefes", 166.0, 85.0, GOLD);
    if p.boons.is_empty() {
        let text = "Nenhum ainda. Cada chefe vencido oferece um.";
        font.paragraph(text, 166.0, 100.0, TEXT_W, FADED);
    }
    for (n, boon) in p.boons.iter().enumerate() {
        let y = 98.0 + n as f32 * 22.0;
        let text = app.texts.boon(*boon);
        boon_icon(sprites, *boon, (172.0, y + 5.0), 0.75);
        font.draw(&text.name, 181.0, y, PAPER);
        font.draw(&text.effect, 166.0, y + 10.0, BREATH);
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let Some(s) = &app.session else { return };
    let p = &s.world.player;
    waves();
    if app.outfit.sets {
        header(app, font, sprites, "Conjuntos e totais");
        sets_view(app, font, sprites, p);
        hint(font, SETS_HINT);
        return;
    }
    header(app, font, sprites, "Equipamento");
    figure(app, font, sprites, p);
    summary(font, p);
    panel(sprites, RIGHT);
    let spot = SPOTS[app.cursor % SPOTS.len()];
    let line = if let Some(at) = app.outfit.list {
        list(app, font, sprites, p, at);
        let all = entries(p, spot);
        let wear = matches!(all.get(at), Some(Entry::Piece(id)) if worn(p, spot).is_none_or(|g| g.id != *id));
        list_hint(all.len() > PAGE, wear, removable(p, spot))
    } else {
        chosen_slot(app, font, p);
        let all = entries(p, spot);
        let used = worn(p, spot).map(|g| g.id);
        let other = all
            .iter()
            .any(|e| matches!(e, Entry::Piece(id) if Some(*id) != used));
        let open = match all.first() {
            None => None,
            Some(Entry::Unfound(_)) => Some("procurar"),
            Some(_) if used.is_none() => Some("escolher"),
            Some(_) if other => Some("trocar"),
            Some(_) => Some("ver"),
        };
        slot_hint(open, removable(p, spot))
    };
    if app.outfit.note.is_empty() {
        hint(font, &line);
    } else {
        font.centered(app.outfit.note, VIEW_W / 2.0, VIEW_H - 14.0, ORANGE);
    }
}

/// Peças de todos os espaços e de vários graus, para as fotos. Fica vestido o conjunto da Forja
/// com um anel, e o amuleto fica de fora.
pub fn sample(world: &mut World) {
    let mut add = |item: Item, rarity: Rarity| {
        let mut gear = world.roll_gear(item, rarity);
        // A etérea não se veste sozinha, e o conjunto ficaria pela metade.
        gear.ethereal = false;
        world.collect_gear(gear, &mut Vec::new());
    };
    // A primeira peça de um espaço vazio já vem vestida: a da Forja vai na frente.
    for (n, slot) in Slot::ALL.into_iter().take(5).enumerate() {
        add(Item::Wear(slot, Family::Forge), Rarity::ALL[3 + n % 4]);
        for (m, family) in [Family::Wanderer, Family::Blood, Family::Venom]
            .into_iter()
            .enumerate()
        {
            add(Item::Wear(slot, family), Rarity::ALL[(n + 2 * m) % 6]);
        }
    }
    // Muitos capacetes, para a lista passar de uma página.
    for n in 0..10 {
        add(
            Item::Wear(Slot::Helm, Family::ALL[n % 4]),
            Rarity::ALL[n % 3],
        );
    }
    for (n, kind) in CharmKind::ALL.into_iter().step_by(2).enumerate() {
        add(Item::Amulet(kind), Rarity::ALL[(6 + n * 5) % 7]);
    }
    for (id, rarity) in [
        (SwordId::VentoRaso, Rarity::Rare),
        (SwordId::Agulha, Rarity::Mythic),
        (SwordId::FioDaForja, Rarity::Epic),
        (SwordId::VentoRaso, Rarity::Common),
    ] {
        add(Item::Weapon(id), rarity);
    }
    world.player.equip(0, SwordId::Agulha);
    world.player.equip(1, SwordId::VentoRaso);
    world.take_off(Slot::Amulet);
    world.player.workshop.fragments = 4_700;
}

#[cfg(test)]
mod tests {
    use laminas_core::boon::Boon;
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::gear::{Affix, AffixKind, Family, Gear};
    use laminas_core::workshop::Item;

    use super::*;
    use crate::spoils::{layout, row_width};

    fn world() -> World {
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        World::new_game(data, crate::load_lands(&root).unwrap(), ClassId::Ronin, 1)
    }

    fn give(world: &mut World, item: Item, rarity: Rarity) -> GearId {
        let mut gear = world.roll_gear(item, rarity);
        gear.ethereal = false;
        let id = gear.id;
        world.collect_gear(gear, &mut Vec::new());
        id
    }

    #[test]
    fn the_strongest_piece_of_a_traveler_weapon_comes_first() {
        use laminas_core::lands::Realm;
        let mut w = world();
        let mut born = |origin, rarity| {
            let mut gear = w.roll_gear(Item::Weapon(SwordId::FimDeTarde), rarity);
            gear.origin = origin;
            let id = gear.id;
            w.collect_gear(gear, &mut Vec::new());
            id
        };
        let weak = born(None, Rarity::Epic);
        let strong = born(Some(Realm::Venom), Rarity::Common);
        let first: Vec<_> = entries(&w.player, Spot::Hand(0))
            .into_iter()
            .filter(|e| [Entry::Piece(weak), Entry::Piece(strong)].contains(e))
            .collect();
        assert_eq!(first, [Entry::Piece(strong), Entry::Piece(weak)]);
        let bag = crate::backpack::Backpack::of_weapon(SwordId::FimDeTarde).list(&w.player);
        assert_eq!((bag.get(0), bag.get(1)), (Some(strong), Some(weak)));
    }

    fn helm(family: Family) -> Item {
        Item::Wear(Slot::Helm, family)
    }

    #[test]
    fn arrows_walk_the_eight_slots() {
        use MenuAction::*;
        let mut world = world();
        let mut menu = Outfit::default();
        let mut seen = vec![0];
        let mut n = 0;
        while n < seen.len() {
            for action in [Up, Down, Left, Right] {
                let mut cursor = seen[n];
                assert_eq!(menu.act(&mut cursor, &mut world, action), Reply::Done);
                if !seen.contains(&cursor) {
                    seen.push(cursor);
                }
            }
            n += 1;
        }
        assert_eq!(seen.len(), SPOTS.len());
        // Para baixo desce na coluna; para o lado, atravessa na mesma altura.
        let go = |from: usize, action, menu: &mut Outfit, world: &mut World| {
            let mut cursor = from;
            menu.act(&mut cursor, world, action);
            SPOTS[cursor]
        };
        assert_eq!(go(3, Down, &mut menu, &mut world), SPOTS[0]);
        assert_eq!(go(1, Right, &mut menu, &mut world), Spot::Hand(1));
        assert_eq!(go(7, Left, &mut menu, &mut world), SPOTS[3]);
    }

    #[test]
    fn confirm_lists_only_what_fits_the_slot() {
        let mut world = world();
        let worn = give(&mut world, helm(Family::Wanderer), Rarity::Common);
        let best = give(&mut world, helm(Family::Forge), Rarity::Legendary);
        let mid = give(&mut world, helm(Family::Blood), Rarity::Rare);
        give(
            &mut world,
            Item::Wear(Slot::Boot, Family::Forge),
            Rarity::Celestial,
        );
        give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Mythic);
        let list = entries(&world.player, SPOTS[0]);
        assert_eq!(list, [best, mid, worn].map(Entry::Piece));
        assert!(
            world.player.wears(worn),
            "a primeira do espaço já vem vestida"
        );
        let mut menu = Outfit::default();
        let mut cursor = 0;
        assert_eq!(
            menu.act(&mut cursor, &mut world, MenuAction::Confirm),
            Reply::Done
        );
        assert_eq!(menu.list, Some(0));
        // Esc volta um nível de cada vez.
        assert_eq!(
            menu.act(&mut cursor, &mut world, MenuAction::Back),
            Reply::Done
        );
        assert_eq!(menu.list, None);
        assert_eq!(
            menu.act(&mut cursor, &mut world, MenuAction::Back),
            Reply::Pass
        );
        // Os amuletos que faltam vêm depois dos que se tem.
        let amulets = entries(&world.player, SPOTS[7]);
        assert_eq!(amulets.len(), CharmKind::ALL.len());
        assert!(amulets.iter().all(|e| matches!(e, Entry::Unfound(_))));
    }

    #[test]
    fn wearing_and_taking_off_from_the_menu() {
        use MenuAction::*;
        let mut world = world();
        let first = give(&mut world, helm(Family::Wanderer), Rarity::Common);
        let better = give(&mut world, helm(Family::Forge), Rarity::Epic);
        let mut menu = Outfit::default();
        let mut cursor = 0;
        menu.act(&mut cursor, &mut world, Confirm);
        assert_eq!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
        assert!(world.player.wears(better) && !world.player.wears(first));
        assert_eq!(menu.list, None);
        assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
        assert!(world.player.worn(Slot::Helm).is_none());
        assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Done);
        // Tirar com a lista aberta não muda a peça sob o cursor, embora a ordem mude.
        give(&mut world, helm(Family::Blood), Rarity::Epic);
        let last = give(&mut world, helm(Family::Venom), Rarity::Epic);
        assert!(world.wear(last));
        menu.act(&mut cursor, &mut world, Confirm);
        menu.act(&mut cursor, &mut world, Right);
        let seen = |menu: &Outfit, world: &World| entries(&world.player, SPOTS[0])[menu.list.unwrap()];
        let before = seen(&menu, &world);
        assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
        assert_eq!(seen(&menu, &world), before);
        menu.act(&mut cursor, &mut world, Back);
        // Uma espada não se tira.
        give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Rare);
        world.player.equip(0, SwordId::Agulha);
        let mut cursor = 4;
        assert_eq!(menu.act(&mut cursor, &mut world, Erase), Reply::Done);
        assert_eq!(world.player.equipped[0], Some(SwordId::Agulha));
        assert!(!menu.note.is_empty());
        // Trocar a cópia da espada na mão.
        let rare = give(&mut world, Item::Weapon(SwordId::Agulha), Rarity::Celestial);
        menu.act(&mut cursor, &mut world, Confirm);
        assert_eq!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
        assert_eq!(world.player.gear_of(SwordId::Agulha).unwrap().id, rare);
    }

    #[test]
    fn the_totals_match_the_bonus() {
        let mut world = world();
        let value = |world: &World, label: &str| {
            let found = totals(&world.player).into_iter().find(|t| t.label == label);
            found.map(|t| (t.value, t.capped))
        };
        let player = &world.player;
        assert_eq!(
            value(&world, "Vida").unwrap().0,
            format!("{}", player.max_hp)
        );
        assert_eq!(value(&world, "Dano").unwrap().0, "+0%");
        assert_eq!(value(&world, "Sorte"), None);
        give(&mut world, helm(Family::Forge), Rarity::Celestial);
        give(
            &mut world,
            Item::Wear(Slot::Glove, Family::Forge),
            Rarity::Celestial,
        );
        let player = &world.player;
        let damage = format!("+{}", percent_text(player.stat(AffixKind::Edge)));
        assert_eq!(value(&world, "Dano").unwrap().0, damage);
        assert_eq!(
            value(&world, "Vida").unwrap().0,
            format!("{}", player.max_hp.round())
        );
        // A espada na mão entra na conta.
        let mut blade = Gear::plain(900, Item::Weapon(SwordId::Agulha), Rarity::Celestial);
        blade.affixes = vec![Affix {
            kind: AffixKind::Edge,
            tier: 5,
            value: 150,
        }];
        world.collect_gear(blade, &mut Vec::new());
        world.player.equip(0, SwordId::Agulha);
        let with = percent_text(world.player.bonus.sheet.get(AffixKind::Edge) + 0.15);
        assert_eq!(value(&world, "Dano").unwrap().0, format!("+{with}"));
        // Os limites valem e ficam marcados.
        world.player.bonus.sheet.add(AffixKind::Guard, 0.9);
        world.player.bonus.sheet.add(AffixKind::Light, 0.9);
        assert_eq!(value(&world, "Guarda").unwrap(), ("50%".into(), true));
        assert_eq!(value(&world, "Esquiva").unwrap(), ("-60%".into(), true));
    }

    #[test]
    fn an_empty_outfit_opens_without_trouble() {
        use MenuAction::*;
        let mut world = world();
        let mut menu = Outfit::default();
        assert!(!totals(&world.player).is_empty());
        for (at, spot) in SPOTS.into_iter().enumerate() {
            let mut cursor = at;
            let amulet = spot == Spot::Wear(Slot::Amulet);
            assert_eq!(entries(&world.player, spot).is_empty(), !amulet);
            assert_ne!(menu.act(&mut cursor, &mut world, Erase), Reply::Changed);
            menu.act(&mut cursor, &mut world, Confirm);
            assert_eq!(menu.list.is_some(), amulet, "{spot:?}");
            assert_ne!(menu.act(&mut cursor, &mut world, Confirm), Reply::Changed);
            menu.act(&mut cursor, &mut world, Erase);
            menu.list = None;
        }
        menu.act(&mut 0, &mut world, Filter);
        assert!(menu.sets);
        assert_eq!(menu.act(&mut 0, &mut world, Back), Reply::Done);
        assert!(!menu.sets);
        for action in [Inventory, Pause, Map, Back] {
            assert_eq!(
                menu.act(&mut 0, &mut world, action),
                Reply::Pass,
                "{action:?}"
            );
        }
    }

    #[test]
    fn every_label_fits() {
        use laminas_core::gear::{Effect, MAX_AFFIX_VALUE, Side};
        let font = crate::font::for_tests();
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        let texts = crate::load_texts(&root).unwrap();
        // A soma, com os valores mais largos que o jogo alcança.
        let mut world = world();
        world.player.max_hp = 999.0;
        world.player.max_stamina = 999.0;
        let b = &mut world.player.bonus;
        for kind in AffixKind::ALL {
            b.sheet.add(kind, 1.99);
        }
        (b.thirst, b.veil) = (99.0, 99.0);
        let all = totals(&world.player);
        assert!(all.len() <= CELLS * 2, "{}", all.len());
        for t in &all {
            let width = font.width(t.label) + 4 + font.width(&t.value);
            assert!(width <= CELL_W as u32, "{} {}: {width}", t.label, t.value);
        }
        for len in [7, 99, 1_000, 9_999] {
            let text = place_in_list(&font, len - 1, len);
            assert!(font.width(&text) <= MIDDLE_W, "{text}");
        }
        for hint in hints() {
            assert!(font.width(&hint) <= 316, "{hint}");
        }
        assert!(font.width(ONE_IN_HAND) <= 316);
        for spot in SPOTS {
            assert!(font.width(spot_name(spot)) <= 98, "{spot:?}");
            let (what, from) = about(spot);
            let lines = font.wrap(what, TEXT_W).len() + font.wrap(from, TEXT_W).len();
            assert!(lines <= 9, "{spot:?}: {lines}");
        }
        for kind in CharmKind::ALL {
            let (def, text) = (data.loot.charm(kind), texts.charm(kind));
            assert!(font.width(&def.name) <= TEXT_W, "{}", def.name);
            let lines = font.wrap(&text.text, TEXT_W).len();
            let from = font.wrap(&format!("De: {}", text.from), TEXT_W).len();
            assert!(lines + from <= 5, "{kind:?}: {lines} + {from}");
        }
        for realm in laminas_core::lands::Realm::ALL {
            let set = texts.set(realm);
            assert!(font.width(&set.name) <= 108, "{}", set.name);
            let lines: usize = [(2, &set.two), (4, &set.four)]
                .iter()
                .map(|(n, text)| font.wrap(&format!("{n}: {text}"), TEXT_W).len())
                .sum();
            assert!(lines <= 3, "{realm:?}: {lines}");
        }
        for boon in Boon::ALL {
            let text = texts.boon(boon);
            assert!(font.width(&text.name) <= BOON_W, "{}", text.name);
            assert!(font.width(&text.effect) <= TEXT_W, "{}", text.effect);
        }
        // As fichas, na área mais apertada, a da lista.
        let max = (LIST_SHEET.w - 8.0) as u32;
        // Três de um lado: o máximo que uma peça leva de cada.
        let wide = |side| {
            AffixKind::ALL
                .into_iter()
                .filter(move |k| k.side() == side)
                .take(3)
        };
        let mut pieces: Vec<Gear> = Vec::new();
        for slot in Slot::ALL {
            for family in Family::ALL.into_iter().filter(|_| slot != Slot::Amulet) {
                pieces.push(world.roll_gear(Item::Wear(slot, family), Rarity::Celestial));
            }
        }
        for kind in CharmKind::ALL {
            pieces.push(world.roll_gear(Item::Amulet(kind), Rarity::Celestial));
        }
        for id in SwordId::ALL {
            for &effect in Effect::of(Item::Weapon(id)) {
                let mut gear = Gear::plain(1, Item::Weapon(id), Rarity::Celestial);
                gear.affixes = wide(Side::Force)
                    .map(|kind| Affix {
                        kind,
                        tier: 5,
                        value: MAX_AFFIX_VALUE,
                    })
                    .collect();
                gear.effect = Some(effect);
                pieces.push(gear);
            }
        }
        for gear in &pieces {
            // Contra outra da mesma família, com os status que a nova não tem.
            let mut old = gear.clone();
            old.effect = None;
            for a in &mut old.affixes {
                a.value = 1;
            }
            if let Some(sword) = gear.sword() {
                old.affixes = wide(Side::Way)
                    .map(|kind| Affix {
                        kind,
                        tier: 5,
                        value: MAX_AFFIX_VALUE,
                    })
                    .collect();
                old.item = Item::Weapon(SwordId::ALL[(sword as usize + 1) % SwordId::ALL.len()]);
            }
            let card = Card {
                gear,
                against: Some(&old),
                trade: crate::spoils::tests::trade_of(gear, Some(&old)),
                damage: 0.0,
                new: false,
                set: gear.item.realm().filter(|_| gear.sword().is_none()).map(|_| 4),
                footer: &[],
                progress: None,
                page: 0,
            };
            let (rows, height) = layout(&card, &data, &font, LIST_SHEET);
            assert!(height <= LIST_SHEET.h, "{:?}: {height}", gear.item);
            for row in &rows {
                assert!(
                    row_width(&font, row) <= max,
                    "{:?}: {}",
                    gear.item,
                    row.text
                );
            }
        }
    }
}
