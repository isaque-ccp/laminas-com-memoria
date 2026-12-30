//! Forja → Criar: a peça à esquerda, os orbes à direita. As regras são do núcleo (`orb.rs`); aqui
//! ficam as escolhas, o que se diz antes de gastar e o que mudou depois.

use laminas_core::data::GameData;
use laminas_core::gear::{Affix, AffixKind, Effect, Gear, GearId};
use laminas_core::loot::Rarity;
use laminas_core::orb::{OrbKind, OrbRefusal};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::audio::Sfx;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::Font;
use crate::forge;
use crate::gauges::{Trade, WARD};
use crate::hud::{BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PAPER, SKY};
use crate::menus::{hint, panel, waves};
use crate::naming;
use crate::screens::{MenuAction, Screen};
use crate::spoils::{self, Card, Line, Tone, decimal, roman};
use crate::sprites::{Look, Sheet, Sprites};

/// A ficha da peça, à esquerda.
pub const SHEET: Rect = Rect { x: 2.0, y: 13.0, w: 204.0, h: 134.0 };
/// A lista de orbes, à direita.
pub const LIST: Rect = Rect { x: 208.0, y: 13.0, w: 110.0, h: 134.0 };
/// Onde começa o nome de um orbe na lista e onde a contagem acaba.
pub const NAME_X: f32 = 15.0;
pub const COUNT_END: f32 = 107.0;
/// A altura de uma linha da lista.
const ROW: f32 = 10.0;

pub const HINT: &str = "← → peça   E usar   F o que sai   C comprar   Esc voltar";
pub const ODDS_HINT: &str = "↑ ↓ orbe   ← → peça   Esc voltar";

/// A janela de "o que pode sair": duas colunas de linhas.
pub const ODDS: Rect = Rect { x: 2.0, y: 13.0, w: 316.0, h: 151.0 };
pub const ODDS_COLUMN: f32 = 148.0;
const ODDS_STEP: f32 = 9.0;

/// Passos em que a peça brilha depois de um orbe, e em que as linhas novas piscam.
const GLOW: u32 = 30;
const BLINK: u32 = 180;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Panel {
    #[default]
    List,
    /// Qual status o Selo protege ou a essência garante.
    Choose(usize),
    /// Antes do Maldito e de qualquer orbe em peça protegida.
    Confirm { yes: bool, choice: Option<AffixKind> },
    /// O que pode sair.
    Odds,
}

/// O que o último orbe fez, para mostrar o antes ao lado.
#[derive(Clone, Debug)]
pub struct Change {
    pub before: Gear,
    pub after: Gear,
    /// O passo do menu em que o orbe foi usado.
    pub at: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Craft {
    pub panel: Panel,
    pub change: Option<Change>,
    pub note: String,
}

/// O nome que cabe na lista. O nome inteiro aparece embaixo e nos avisos.
pub fn short(orb: OrbKind) -> &'static str {
    use laminas_core::gear::Family;
    match orb {
        OrbKind::Chance => "Acaso",
        OrbKind::Growth => "Acréscimo",
        OrbKind::Measure => "Medida",
        OrbKind::Void => "Vazio",
        OrbKind::Ether => "Éter",
        OrbKind::Temper => "Têmpera",
        OrbKind::Seal => "Selo",
        OrbKind::Soul => "Alma",
        OrbKind::Curse => "Maldito",
        OrbKind::Essence(Family::Wanderer) => "Ess. Andarilho",
        OrbKind::Essence(Family::Forge) => "Ess. Forja",
        OrbKind::Essence(Family::Blood) => "Ess. Sangue",
        OrbKind::Essence(Family::Venom) => "Ess. Veneno",
    }
}

/// O quanto um orbe é raro, para a cor do nome no chão e o som.
pub fn orb_grade(orb: OrbKind) -> Rarity {
    match orb {
        OrbKind::Chance | OrbKind::Growth | OrbKind::Measure => Rarity::Uncommon,
        OrbKind::Void | OrbKind::Ether | OrbKind::Temper | OrbKind::Seal | OrbKind::Essence(_) => {
            Rarity::Epic
        }
        OrbKind::Soul | OrbKind::Curse => Rarity::Mythic,
    }
}

/// O quadro do orbe em `orbs.png`.
pub fn frame_of(orb: OrbKind) -> u32 {
    OrbKind::ALL.iter().position(|&o| o == orb).unwrap_or(0) as u32
}

/// Desenha o orbe com o centro em (`x`, `y`).
pub fn icon(sprites: &Sprites, orb: OrbKind, x: f32, y: f32, alpha: f32) {
    let half = Sheet::Orbs.size() / 2.0;
    let look = Look { tint: Color::new(1.0, 1.0, 1.0, alpha), ..Look::default() };
    sprites.draw(Sheet::Orbs, frame_of(orb), (x - half.x, y - half.y), look);
}

/// Por que o orbe não serve agora à peça. Escolher um status não é motivo: se escolhe na hora.
pub fn reason(world: &World, orb: OrbKind, piece: GearId) -> Option<OrbRefusal> {
    match world.orb_would_fit(orb, piece, None) {
        Ok(()) | Err(OrbRefusal::NeedsChoice) => {
            (world.player.orbs.count(orb) == 0).then_some(OrbRefusal::None)
        }
        Err(refusal) => Some(refusal),
    }
}

/// A linha de baixo: o aviso do último comando, ou por que o orbe não serve e quanto custa.
pub fn status_line(world: &World, orb: OrbKind, piece: GearId, note: &str) -> String {
    if !note.is_empty() {
        return note.into();
    }
    let price = match world.data.orb(orb).price {
        Some(price) => format!("C compra por {price}."),
        None => "Não se vende: só cai.".into(),
    };
    match reason(world, orb, piece) {
        Some(OrbRefusal::None) => format!("{} {price}", OrbRefusal::None),
        Some(refusal) => refusal.to_string(),
        None if world.player.favorite(piece) => format!("Peça protegida. {price}"),
        None => price,
    }
}

/// O valor de um status, com a unidade dele.
fn value_text(kind: AffixKind, value: u32) -> String {
    let unit = if kind.flat() { "" } else { "%" };
    format!("+{}{unit}", decimal(value))
}

/// O que a linha de um status era antes do orbe, se mudou.
fn was(kind: AffixKind, before: &Gear, after: &Gear) -> Option<String> {
    let of = |g: &Gear| g.affixes.iter().find(|a| a.kind == kind).copied();
    let old = |a: Affix, tier: bool| {
        let tier = if tier { format!(" {}", roman(a.tier)) } else { String::new() };
        format!("era {}{tier}", value_text(kind, a.value))
    };
    match (of(before), of(after)) {
        (None, Some(_)) => Some("novo".into()),
        (Some(a), None) => Some(old(a, true)),
        (Some(a), Some(b)) if a != b => Some(old(a, a.tier != b.tier)),
        _ if after.sealed == Some(kind) && before.sealed != Some(kind) => Some("selado".into()),
        _ if before.sealed == Some(kind) && after.sealed != Some(kind) => Some("selo gasto".into()),
        _ => None,
    }
}

/// A ficha depois de um orbe: a peça nova, com o antes ao lado do que mudou.
pub fn changed_lines(world: &World, data: &GameData, before: &Gear, after: &Gear) -> Vec<Line> {
    let set = spoils::set_count(&world.player, after);
    let mut all = spoils::lines(after, Some(before), set, data, 0.0);
    all.retain(|l| l.tone != Tone::Rival && !(l.tone == Tone::Stat && l.kind.is_none() && l.text == "Dano por segundo"));
    let had: Vec<&str> = data
        .loot
        .effects
        .iter()
        .filter(|e| before.effects().any(|old| old == e.kind))
        .map(|e| e.name.as_str())
        .collect();
    for line in &mut all {
        match line.tone {
            Tone::Stat | Tone::Empty => {
                line.delta = None;
                line.was = line.kind.and_then(|kind| was(kind, before, after));
            }
            Tone::State => {
                let old = match line.text.as_str() {
                    "Etérea" => before.ethereal,
                    _ => before.cursed,
                };
                line.was = (!old).then(|| "novo".into());
            }
            Tone::Effect if line.lost.is_some() => line.was = Some(String::new()),
            Tone::Effect if line.text != "Sem efeito" && !line.text.is_empty() => {
                line.was = (!had.contains(&line.text.as_str())).then(|| "novo".into());
            }
            _ => {}
        }
    }
    if before.ethereal && !after.ethereal && let Some(at) = all.iter().position(|l| l.tone == Tone::Grade) {
        let mut gone = all[at].clone();
        (gone.tone, gone.text, gone.was) = (Tone::State, "Deixou de ser etérea".into(), Some(String::new()));
        all.insert(at + 1, gone);
    }
    if let Some(trade) = Trade::of(&world.player, &data.loot, after, Some(before)) {
        let at = all.iter().position(|l| l.tone == Tone::Effect).unwrap_or(all.len());
        all.splice(at..at, spoils::trade_lines(trade));
    }
    all
}

/// Uma linha de "o que pode sair": o nome, o nome curto para quando ele não cabe, e o que se diz dele.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub short: String,
    pub value: String,
}

fn row(name: impl Into<String>, value: impl Into<String>) -> Row {
    let name = name.into();
    Row { short: name.clone(), name, value: value.into() }
}

fn stat_row(data: &GameData, kind: AffixKind, value: impl Into<String>) -> Row {
    Row {
        name: data.loot.affixes[kind as usize].name.clone(),
        short: naming::short_name(kind).to_string(),
        value: value.into(),
    }
}

fn percent(chance: f32) -> String {
    match (chance * 100.0).round() as u32 {
        0 => "<1%".into(),
        n => format!("{n}%"),
    }
}

/// O maior tier que a peça aceita agora, e o que o está segurando.
pub fn tier_limit(gear: &Gear) -> String {
    let top = gear.top_tier();
    if laminas_core::gear::level_tier(gear.level) <= gear.rarity.top_tier() {
        format!("Tier máximo {} (nível {})", roman(top), gear.level)
    } else {
        let grade = crate::hud::full_grade(gear.item, gear.rarity, gear.ethereal);
        format!("Tier máximo {} ({grade})", roman(top))
    }
}

/// O que se diz antes de gastar: as frases de cima e uma linha por resultado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Odds {
    pub head: Vec<String>,
    pub rows: Vec<Row>,
}

pub fn odds(world: &World, orb: OrbKind, piece: GearId) -> Odds {
    let mut odds = Odds::default();
    let Some(gear) = world.player.gear_by(piece) else { return odds };
    let data = &world.data;
    // Não ter o orbe não esconde o que ele faria.
    if let Some(refusal) = reason(world, orb, piece).filter(|&r| r != OrbRefusal::None) {
        odds.head.push(refusal.to_string());
        return odds;
    }
    let name = |kind: AffixKind| data.loot.affixes[kind as usize].name.as_str();
    let top = gear.top_tier();
    let limit = tier_limit(gear);
    let free: Vec<Affix> = gear.affixes.iter().filter(|a| Some(a.kind) != gear.sealed).copied().collect();
    let has = |kind: AffixKind| gear.affixes.iter().any(|a| a.kind == kind);
    match orb {
        OrbKind::Chance | OrbKind::Essence(_) => {
            if matches!(orb, OrbKind::Essence(_)) {
                let choices: Vec<_> = world.orb_choices(orb, piece).into_iter().map(name).collect();
                odds.head.push(format!("Garante {}.", choices.join(" ou ")));
            }
            odds.head.push(format!("{limit}, chance de ficar na peça:"));
            odds.rows = world
                .outcomes(orb, piece)
                .into_iter()
                .filter(|o| Some(o.kind) != gear.sealed)
                .map(|o| stat_row(data, o.kind, format!("{} {}", roman(o.tier), percent(o.chance))))
                .collect();
        }
        OrbKind::Growth => {
            odds.head.push(format!("{limit}, chance de ganhar:"));
            odds.rows = world
                .outcomes(orb, piece)
                .into_iter()
                .filter(|o| !has(o.kind))
                .map(|o| stat_row(data, o.kind, format!("{} {}", roman(o.tier), percent(o.chance))))
                .collect();
        }
        OrbKind::Void => {
            odds.head.push("Chance de sair:".into());
            let each = percent(1.0 / free.len() as f32);
            odds.rows = free.iter().map(|a| stat_row(data, a.kind, each.clone())).collect();
        }
        OrbKind::Temper => {
            odds.head.push(format!("Sobe um tier de um deles ({limit}):"));
            let up: Vec<&Affix> = free.iter().filter(|a| a.tier < top).collect();
            let each = percent(1.0 / up.len().max(1) as f32);
            odds.rows = up
                .iter()
                .map(|a| stat_row(data, a.kind, format!("{} → {}  {each}", roman(a.tier), roman(a.tier + 1))))
                .collect();
        }
        OrbKind::Measure => {
            odds.head.push("Valores possíveis, no mesmo tier:".into());
            odds.rows = free
                .iter()
                .map(|a| {
                    let (low, high, _) = gear.range(a.kind, a.tier, &data.loot);
                    let range = if low == high {
                        value_text(a.kind, low)
                    } else {
                        format!("{} a {}", value_text(a.kind, low), value_text(a.kind, high))
                    };
                    stat_row(data, a.kind, range)
                })
                .collect();
        }
        OrbKind::Seal => {
            odds.head.push("Protege um destes do próximo orbe:".into());
            odds.rows = gear
                .affixes
                .iter()
                .map(|a| {
                    let value = if gear.sealed == Some(a.kind) {
                        "selado".into()
                    } else {
                        value_text(a.kind, a.value)
                    };
                    stat_row(data, a.kind, value)
                })
                .collect();
        }
        OrbKind::Soul => {
            odds.head.push("Troca o efeito por um destes:".into());
            let others: Vec<Effect> =
                Effect::of(gear.item).iter().copied().filter(|&e| Some(e) != gear.effect).collect();
            let each = percent(1.0 / others.len() as f32);
            odds.rows = others
                .into_iter()
                .filter_map(|e| data.loot.effects.iter().find(|d| d.kind == e))
                .map(|d| row(d.name.clone(), each.clone()))
                .collect();
        }
        OrbKind::Ether => {
            let mut ghost = gear.clone();
            ghost.ethereal = true;
            let (out, ward) = world.player.trade_with(&ghost, &data.loot);
            let (out, ward) = (out.round(), ward.round());
            if gear.ethereal {
                odds.head.push("Desfaz a troca:".into());
                if has(AffixKind::Ward) {
                    odds.head.push("O Escudo máximo fica parado.".into());
                }
                odds.rows = vec![row("Vida que volta", format!("+{out}")), row("Escudo que sai", format!("-{ward}"))];
            } else {
                odds.head.push("Torna a armadura etérea:".into());
                odds.rows = vec![row("Vida que sai", format!("-{out}")), row("Escudo", format!("+{ward}"))];
            }
        }
        OrbKind::Curse => {
            odds.head.push("Um destes, com a mesma chance cada.".into());
            odds.head.push("Depois, a peça não muda mais.".into());
            let extra = !Effect::of(gear.item).is_empty();
            // Um status antigo, acima do limite do nível, vai mais longe que os outros.
            let open = gear.affixes.iter().filter(|a| Some(a.kind) != gear.sealed);
            let tiers = open.map(|a| laminas_core::orb::curse_tier(gear, a.tier));
            let low = tiers.clone().min().unwrap_or_else(|| laminas_core::orb::curse_tier(gear, 1));
            let high = tiers.max().unwrap_or(low);
            let jump = if low == high {
                format!("Um status vai ao tier {}", roman(low))
            } else {
                format!("Um status: tier {} a {}", roman(low), roman(high))
            };
            odds.rows = vec![row("Nada muda", ""), row("Sorteia tudo de novo", "")];
            if extra {
                odds.rows.push(row(jump, ""));
                odds.rows.push(row("Ganha um efeito extra", ""));
            } else {
                odds.rows.push(row(jump, "em dobro"));
            }
        }
    }
    if gear.sealed.is_some() && !matches!(orb, OrbKind::Seal) {
        odds.head.push("O status selado não muda.".into());
    }
    odds
}

/// Quantas linhas de resultado cabem na janela, nas duas colunas, com `head` frases em cima.
pub fn odds_room(head: usize) -> usize {
    2 * ((ODDS.h - 16.0 - head as f32 * ODDS_STEP - 2.0) / ODDS_STEP) as usize
}

impl App {
    /// Os comandos da tela de criar. Devolve `false` para os que trocam de tela.
    pub(crate) fn in_craft(&mut self, action: MenuAction) -> bool {
        use MenuAction::*;
        if matches!(action, Pause | Inventory) {
            return false;
        }
        // Aqui não se apaga nada. No controle isto chega junto com a compra, no mesmo botão.
        if action == Erase {
            return true;
        }
        let Some(session) = &self.session else {
            return false;
        };
        let world = &session.world;
        let items = forge::pieces(&world.player);
        let len = items.len().max(1);
        let orbs = OrbKind::ALL.len();
        let orb = OrbKind::ALL[self.cursor % orbs];
        let Some(&piece) = items.get(self.work_item) else {
            if action == Back {
                self.leave_craft();
            }
            return true;
        };
        let turned = |at: usize, len: usize| match action {
            Up | Left => (at + len - 1) % len,
            _ => (at + 1) % len,
        };
        match self.craft.panel.clone() {
            Panel::Choose(at) => {
                let choices = world.orb_choices(orb, piece);
                match action {
                    Up | Down | Left | Right => {
                        self.craft.panel = Panel::Choose(turned(at, choices.len().max(1)));
                        self.craft.note.clear();
                    }
                    Back => {
                        self.craft.panel = Panel::List;
                        self.craft.note.clear();
                    }
                    Confirm => {
                        let choice = choices.get(at).copied();
                        match world.orb_fits(orb, piece, choice) {
                            Ok(()) if world.player.favorite(piece) => {
                                self.craft.panel = Panel::Confirm { yes: false, choice };
                            }
                            Ok(()) => self.spend(orb, piece, choice),
                            // A recusa fica na janela, para escolher outro.
                            Err(refusal) => self.craft.note = refusal.to_string(),
                        }
                    }
                    _ => {}
                }
            }
            Panel::Confirm { yes, choice } => match action {
                Up | Down | Left | Right => self.craft.panel = Panel::Confirm { yes: !yes, choice },
                Confirm if yes => self.spend(orb, piece, choice),
                Confirm | Back => self.craft.panel = Panel::List,
                _ => {}
            },
            Panel::Odds => match action {
                Up | Down => self.cursor = turned(self.cursor, orbs),
                Left | Right => {
                    self.work_item = turned(self.work_item, len);
                    self.craft.change = None;
                }
                Back | Filter | Confirm => self.craft.panel = Panel::List,
                _ => {}
            },
            Panel::List => {
                self.craft.note.clear();
                match action {
                    Up | Down => self.cursor = turned(self.cursor, orbs),
                    Left | Right => {
                        self.work_item = turned(self.work_item, len);
                        self.craft.change = None;
                    }
                    Back => self.leave_craft(),
                    Filter => self.craft.panel = Panel::Odds,
                    Buy => self.buy_orb(orb),
                    Confirm => match world.orb_fits(orb, piece, None) {
                        Err(OrbRefusal::NeedsChoice) => self.craft.panel = Panel::Choose(0),
                        Err(refusal) => self.craft.note = refusal.to_string(),
                        Ok(()) if orb == OrbKind::Curse || world.player.favorite(piece) => {
                            self.craft.panel = Panel::Confirm { yes: false, choice: None };
                        }
                        Ok(()) => self.spend(orb, piece, None),
                    },
                    _ => {}
                }
            }
        }
        true
    }

    fn leave_craft(&mut self) {
        self.go(Screen::Workshop);
        self.cursor = forge::CRAFT_ROW;
    }

    /// Usa o orbe e grava na mesma hora: fechar o jogo não devolve o orbe.
    fn spend(&mut self, orb: OrbKind, piece: GearId, choice: Option<AffixKind>) {
        self.craft.panel = Panel::List;
        self.craft.note.clear();
        let Some(session) = &mut self.session else { return };
        let world = &mut session.world;
        let order = forge::pieces(&world.player);
        match world.use_orb(orb, piece, choice) {
            Ok(change) => {
                let (before, after) = (change.before, change.after);
                self.work_item = forge::follow(&order, self.work_item, &forge::pieces(&world.player));
                if orb == OrbKind::Curse
                    && (&before.affixes, before.effect, before.extra) == (&after.affixes, after.effect, after.extra)
                {
                    self.craft.note = "Nada mudou além da maldição.".into();
                }
                self.craft.change = Some(Change { before, after, at: self.clock });
                self.sounds.push(if orb == OrbKind::Curse { Sfx::Shatter } else { Sfx::LevelUp });
                self.save();
            }
            Err(refusal) => self.craft.note = refusal.to_string(),
        }
    }

    fn buy_orb(&mut self, orb: OrbKind) {
        let Some(session) = &mut self.session else { return };
        let world = &mut session.world;
        let Some(price) = world.data.orb(orb).price else {
            self.craft.note = "Não se vende: só cai.".into();
            return;
        };
        if world.buy_orb(orb) {
            self.craft.note = format!("Comprou por {price} fragmentos.");
            self.sounds.push(Sfx::Block);
            self.save();
        } else {
            let missing = price.saturating_sub(world.player.workshop.fragments);
            self.craft.note = format!("Faltam {missing} fragmentos.");
        }
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    let player = &world.player;
    let items = forge::pieces(player);
    let orb = OrbKind::ALL[app.cursor % OrbKind::ALL.len()];
    waves();
    font.draw("Forja: Criar", 4.0, 2.0, GOLD);
    let wallet = format!("{} fragmentos", player.workshop.fragments);
    font.draw(&wallet, VIEW_W - 4.0 - font.width(&wallet) as f32, 2.0, SKY);
    let Some(gear) = items.get(app.work_item).and_then(|&id| player.gear_by(id)) else {
        font.centered("Você ainda não tem peças.", VIEW_W / 2.0, 70.0, PAPER);
        hint(font, "Esc voltar");
        return;
    };
    let foot = forge::footer(player, gear, app.work_item, items.len());
    font.centered(&foot, VIEW_W / 2.0, 2.0, PAPER);
    piece(app, world, gear, font);
    list(world, gear.id, orb, font, sprites);
    naming::centered(font, &app.data, &world.data.orb(orb).text, VIEW_W / 2.0, 148.0, PAPER);
    let status = status_line(world, orb, gear.id, &app.craft.note);
    let blocked = reason(world, orb, gear.id).is_some();
    let color = if !app.craft.note.is_empty() { SKY } else if blocked { ORANGE } else { FADED };
    font.centered(&status, VIEW_W / 2.0, 157.0, color);
    hint(font, HINT);
    match app.craft.panel {
        Panel::List => {}
        Panel::Choose(at) => choose(app, world, orb, gear, at, font, sprites),
        Panel::Confirm { yes, .. } => confirm(world, orb, gear, yes, font, sprites),
        Panel::Odds => window(app, world, orb, gear.id, font, sprites),
    }
}

/// A ficha da peça; depois de um orbe, com o antes ao lado e o brilho.
fn piece(app: &App, world: &World, gear: &Gear, font: &Font) {
    let player = &world.player;
    let limit = tier_limit(gear);
    let foot = [limit.as_str()];
    let card = Card {
        gear,
        against: None,
        set: spoils::set_count(player, gear),
        trade: Trade::of(player, &app.data.loot, gear, None),
        worn: player.bonus.sheet,
        new: false,
        footer: if gear.cursed { &[] } else { &foot },
        progress: None,
        page: app.page,
    };
    let change = app.craft.change.as_ref().filter(|c| c.after.id == gear.id);
    let Some(change) = change else {
        spoils::sheet(&card, &app.data, font, SHEET);
        return;
    };
    let rows = changed_lines(world, &app.data, &change.before, &change.after);
    let (pages, step) = spoils::paginate(rows, &card, font, SHEET);
    let height = spoils::tall(&pages, step, &card, font, SHEET);
    // Abre na primeira página com algo novo.
    let first = pages.iter().position(|p| p.iter().any(|l| l.was.is_some())).unwrap_or(0);
    let age = app.clock.wrapping_sub(change.at);
    let lit = age >= BLINK || (age / 12).is_multiple_of(2);
    spoils::paint(&pages[(first + app.page) % pages.len()], step, height, lit, &card, &app.data, font, SHEET);
    if age < GLOW {
        let fade = 1.0 - age as f32 / GLOW as f32;
        draw_rectangle(SHEET.x, SHEET.y, SHEET.w, height, Color { a: 0.55 * fade, ..GOLD });
        draw_rectangle_lines(SHEET.x, SHEET.y, SHEET.w, height, 2.0, Color { a: fade, ..PAPER });
    }
}

fn list(world: &World, piece: GearId, chosen: OrbKind, font: &Font, sprites: &Sprites) {
    panel(sprites, LIST.x, LIST.y, LIST.w, LIST.h);
    for (i, orb) in OrbKind::ALL.into_iter().enumerate() {
        let y = LIST.y + 2.0 + i as f32 * ROW;
        let count = world.player.orbs.count(orb);
        let usable = reason(world, orb, piece).is_none();
        if orb == chosen {
            draw_rectangle(LIST.x + 2.0, y, LIST.w - 4.0, ROW, EMPTY);
        }
        icon(sprites, orb, LIST.x + 8.0, y + 5.0, if usable { 1.0 } else { 0.4 });
        let color = match (orb == chosen, usable) {
            (true, true) => GOLD,
            (true, false) => ORANGE,
            (false, true) => PAPER,
            (false, false) => FADED,
        };
        font.draw(short(orb), LIST.x + NAME_X, y, color);
        let count = format!("x{count}");
        let x = LIST.x + COUNT_END - font.width(&count) as f32;
        font.draw(&count, x, y, color);
    }
}

fn veil() {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.7, ..DARK });
}

fn choose(app: &App, world: &World, orb: OrbKind, gear: &Gear, at: usize, font: &Font, sprites: &Sprites) {
    let choices = world.orb_choices(orb, gear.id);
    let data = &world.data;
    let height = 42.0 + choices.len() as f32 * 11.0;
    let top = ((VIEW_H - height) / 2.0).round();
    veil();
    panel(sprites, 46.0, top, 228.0, height);
    let question = if orb == OrbKind::Seal { "Qual status proteger?" } else { "Qual status garantir?" };
    font.centered(question, VIEW_W / 2.0, top + 6.0, GOLD);
    for (i, &kind) in choices.iter().enumerate() {
        let y = top + 19.0 + i as f32 * 11.0;
        let chosen = i == at;
        let color = match world.orb_fits(orb, gear.id, Some(kind)) {
            Ok(()) if chosen => GOLD,
            Ok(()) => PAPER,
            Err(_) => FADED,
        };
        if chosen {
            draw_rectangle(54.0, y, 212.0, 11.0, EMPTY);
            font.draw("→", 58.0, y, GOLD);
        }
        // O Selo mostra o que protege; a essência, só o que garante.
        let own = gear.affixes.iter().find(|a| a.kind == kind).filter(|_| orb == OrbKind::Seal);
        let value = own.map_or_else(String::new, |a| format!("{} {}", value_text(kind, a.value), roman(a.tier)));
        let room = 262.0 - 70.0 - font.width(&value) as f32 - 4.0;
        font.draw(&naming::stat_label(kind, data, font, room as u32), 70.0, y, color);
        font.draw(&value, 262.0 - font.width(&value) as f32, y, color);
    }
    let foot = if app.craft.note.is_empty() { "E escolher   Esc voltar" } else { &app.craft.note };
    font.centered(foot, VIEW_W / 2.0, top + height - 15.0, FADED);
}

/// As frases da confirmação de um orbe.
pub fn warning(world: &World, orb: OrbKind, gear: &Gear) -> [String; 2] {
    let first = format!("Usar {}?", world.data.orb(orb).name);
    let second = if world.player.favorite(gear.id) {
        if orb == OrbKind::Curse {
            "Peça protegida. Ela não muda mais depois.".into()
        } else {
            "Essa peça está protegida.".into()
        }
    } else {
        "Depois disso a peça não muda mais.".into()
    };
    [first, second]
}

fn confirm(world: &World, orb: OrbKind, gear: &Gear, yes: bool, font: &Font, sprites: &Sprites) {
    veil();
    panel(sprites, 40.0, 54.0, 240.0, 70.0);
    let [first, second] = warning(world, orb, gear);
    naming::centered(font, &world.data, &first, VIEW_W / 2.0, 62.0, GOLD);
    font.centered(&second, VIEW_W / 2.0, 78.0, if orb == OrbKind::Curse { LIFE } else { PAPER });
    for (label, x, chosen) in [("Voltar", 115.0, !yes), ("Usar", 205.0, yes)] {
        if chosen {
            draw_rectangle(x - 34.0, 101.0, 68.0, 12.0, EMPTY);
            font.draw("→", x - 30.0, 101.0, GOLD);
        }
        font.centered(label, x, 101.0, if chosen { GOLD } else { PAPER });
    }
}

fn window(app: &App, world: &World, orb: OrbKind, piece: GearId, font: &Font, sprites: &Sprites) {
    veil();
    panel(sprites, ODDS.x, ODDS.y, ODDS.w, ODDS.h);
    let told = odds(world, orb, piece);
    let title = world.data.orb(orb).name.as_str();
    let half = font.width(title) as f32 / 2.0;
    naming::centered(font, &app.data, title, VIEW_W / 2.0 + 7.0, ODDS.y + 4.0, GOLD);
    icon(sprites, orb, VIEW_W / 2.0 - half - 2.0, ODDS.y + 9.0, 1.0);
    let mut y = ODDS.y + 15.0;
    for line in &told.head {
        font.centered(line, VIEW_W / 2.0, y, SKY);
        y += ODDS_STEP;
    }
    y += 2.0;
    let per_column = odds_room(told.head.len()) / 2;
    // Poucas linhas ficam em uma coluna no meio.
    let single = told.rows.len() <= per_column;
    for (i, one) in told.rows.iter().enumerate() {
        let x = if single {
            VIEW_W / 2.0 - ODDS_COLUMN / 2.0
        } else {
            ODDS.x + 6.0 + (i / per_column) as f32 * (ODDS_COLUMN + 8.0)
        };
        let y = y + (i % per_column) as f32 * ODDS_STEP;
        let room = ODDS_COLUMN - 4.0 - font.width(&one.value) as f32;
        let name = if font.width(&one.name) as f32 <= room { &one.name } else { &one.short };
        let color = if told.head.is_empty() { PAPER } else { WARD };
        font.draw(name, x, y, if one.value.is_empty() { PAPER } else { color });
        font.draw(&one.value, x + ODDS_COLUMN - font.width(&one.value) as f32, y, BREATH);
    }
    draw_rectangle(0.0, 165.0, VIEW_W, 15.0, DARK);
    hint(font, ODDS_HINT);
}

#[cfg(test)]
mod tests {
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::gear::{Family, Slot};
    use laminas_core::loot::CharmKind;
    use laminas_core::workshop::Item;

    use super::*;

    fn world() -> World {
        let data = crate::load_data(&crate::root()).unwrap();
        World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1)
    }

    /// Todo tipo de item: as armas, as peças de vestir e os amuletos.
    fn items() -> Vec<Item> {
        let mut all: Vec<Item> = SwordId::ALL.into_iter().map(Item::Weapon).collect();
        for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring] {
            all.extend(Family::ALL.map(|family| Item::Wear(slot, family)));
        }
        all.extend(CharmKind::ALL.map(Item::Amulet));
        all
    }

    fn keep(world: &mut World, gear: Gear) -> GearId {
        let id = gear.id;
        world.collect_gear(gear, &mut Vec::new());
        id
    }

    fn check(font: &Font, text: &str, room: f32) {
        assert!(font.width(text) as f32 <= room, "{} > {room}: {text}", font.width(text));
        for c in text.chars() {
            assert!(font.has(c), "falta '{c}' em {text}");
        }
    }

    #[test]
    fn every_orb_fits_the_list_and_says_its_lines_inside_the_screen() {
        let font = crate::font::for_tests();
        let mut world = world();
        check(&font, HINT, VIEW_W - 4.0);
        check(&font, ODDS_HINT, VIEW_W - 4.0);
        let item = Item::Wear(Slot::Glove, Family::Venom);
        let free = world.roll_gear(item, Rarity::Celestial);
        let mut cursed = world.roll_gear(item, Rarity::Celestial);
        cursed.cursed = true;
        let mut kept = world.roll_gear(item, Rarity::Celestial);
        kept.favorite = true;
        let pieces = [keep(&mut world, free), keep(&mut world, cursed), keep(&mut world, kept)];
        for orb in OrbKind::ALL {
            let count = font.width("x999") as f32;
            check(&font, short(orb), COUNT_END - NAME_X - count - 2.0);
            let def = world.data.orb(orb).clone();
            check(&font, &def.text, VIEW_W - 4.0);
            check(&font, &def.name, ODDS.w - 30.0);
            for have in [0, 1] {
                world.player.orbs = Default::default();
                world.player.orbs.add(orb, have);
                for piece in pieces {
                    check(&font, &status_line(&world, orb, piece, ""), VIEW_W - 4.0);
                    let gear = world.player.gear_by(piece).unwrap().clone();
                    for line in warning(&world, orb, &gear) {
                        check(&font, &line, 232.0);
                    }
                }
            }
            if let Some(price) = def.price {
                check(&font, &format!("Comprou por {price} fragmentos."), VIEW_W - 4.0);
                check(&font, &format!("Faltam {price} fragmentos."), VIEW_W - 4.0);
            }
        }
    }

    #[test]
    fn the_bottom_line_says_why_and_what_it_costs() {
        let mut world = world();
        let gear = world.roll_gear(Item::Wear(Slot::Ring, Family::Forge), Rarity::Rare);
        let ring = keep(&mut world, gear);
        let price = world.data.orb(OrbKind::Chance).price.unwrap();
        let line = status_line(&world, OrbKind::Chance, ring, "");
        assert_eq!(line, format!("Você não tem esse orbe. C compra por {price}."));
        // O motivo da peça vem antes da falta do orbe: comprar não adiantaria.
        assert_eq!(status_line(&world, OrbKind::Ether, ring, ""), OrbRefusal::NotArmor.to_string());
        let curse = status_line(&world, OrbKind::Curse, ring, "");
        assert_eq!(curse, "Você não tem esse orbe. Não se vende: só cai.");
        world.player.orbs.add(OrbKind::Seal, 1);
        assert_eq!(reason(&world, OrbKind::Seal, ring), None, "escolher não é motivo");
    }

    #[test]
    fn what_can_come_out_fits_its_window_for_every_piece_and_orb() {
        let font = crate::font::for_tests();
        let mut world = world();
        let mut most = 0;
        for item in items() {
            for rarity in Rarity::ALL {
                for (turn, level) in [(0, 12), (1, 28), (2, 7)] {
                    let mut gear = world.roll_at(item, rarity, None, level);
                    gear.sealed = (turn == 1).then(|| gear.affixes.first().map(|a| a.kind)).flatten();
                    if turn == 2 {
                        gear.affixes.clear();
                        gear.ethereal = matches!(item, Item::Wear(Slot::Helm | Slot::Glove | Slot::Belt | Slot::Boot, _));
                    }
                    let id = keep(&mut world, gear);
                    for orb in OrbKind::ALL {
                        let told = odds(&world, orb, id);
                        most = most.max(told.rows.len());
                        assert!(!told.head.is_empty(), "{orb:?}");
                        for line in &told.head {
                            check(&font, line, ODDS.w - 8.0);
                        }
                        let room = odds_room(told.head.len());
                        assert!(told.rows.len() <= room, "{orb:?} {item:?}: {} > {room}", told.rows.len());
                        for one in &told.rows {
                            let value = font.width(&one.value) as f32;
                            let name = ODDS_COLUMN - 4.0 - value;
                            let shown = if font.width(&one.name) as f32 <= name { &one.name } else { &one.short };
                            check(&font, shown, name);
                            check(&font, &one.value, ODDS_COLUMN);
                        }
                    }
                }
            }
        }
        assert!(most > 10, "as listas compridas precisam aparecer: {most}");
    }

    #[test]
    fn the_odds_say_what_each_orb_would_do() {
        let mut world = world();
        let item = Item::Wear(Slot::Glove, Family::Forge);
        let mut gear = world.roll_gear(item, Rarity::Legendary);
        let top = gear.top_tier();
        gear.affixes = vec![
            Affix { kind: AffixKind::Edge, tier: 2, value: 40 },
            Affix { kind: AffixKind::Fire, tier: top, value: 200 },
        ];
        gear.ethereal = false;
        let id = keep(&mut world, gear);
        let name = |k: AffixKind| world.data.loot.affixes[k as usize].name.clone();
        let (edge, fire) = (name(AffixKind::Edge), name(AffixKind::Fire));
        let rows = |orb| odds(&world, orb, id).rows;
        let pairs = |orb| -> Vec<(String, String)> { rows(orb).into_iter().map(|r| (r.name, r.value)).collect() };
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(pairs(OrbKind::Void), [pair(&edge, "50%"), pair(&fire, "50%")]);
        // Só o que ainda pode subir entra na Têmpera.
        assert_eq!(pairs(OrbKind::Temper), [pair(&edge, "II → III  100%")]);
        assert_eq!(pairs(OrbKind::Seal), [pair(&edge, "+4%"), pair(&fire, "+20%")]);
        let (low, high, _) = world.player.gear_by(id).unwrap().range(AffixKind::Edge, 2, &world.data.loot);
        assert_eq!(rows(OrbKind::Measure)[0].value, format!("+{}% a +{}%", decimal(low), decimal(high)));
        assert!(rows(OrbKind::Growth).iter().all(|r| r.name != edge && r.name != fire));
        assert!(!rows(OrbKind::Growth).is_empty());
        let ether = pairs(OrbKind::Ether);
        assert_eq!((ether[0].0.as_str(), ether[1].0.as_str()), ("Vida que sai", "Escudo"));
        assert_eq!(rows(OrbKind::Curse).len(), 3, "luva não ganha efeito extra");
        assert_eq!(odds(&world, OrbKind::Soul, id).head, [OrbRefusal::NoEffect.to_string()]);
    }

    fn told<'a>(lines: &'a [Line], text: &str) -> &'a Line {
        lines.iter().find(|l| l.text == text).unwrap_or_else(|| panic!("falta {text}: {lines:?}"))
    }

    #[test]
    fn after_an_orb_each_change_has_the_old_value_beside_it() {
        let world = &mut world();
        let item = Item::Wear(Slot::Glove, Family::Forge);
        let mut before = world.roll_gear(item, Rarity::Legendary);
        (before.ethereal, before.cursed, before.sealed) = (false, false, Some(AffixKind::Burn));
        let affix = |kind, tier, value| Affix { kind, tier, value };
        before.affixes = vec![
            affix(AffixKind::Edge, 2, 40),
            affix(AffixKind::Fire, 3, 150),
            affix(AffixKind::Burn, 3, 60),
        ];
        let mut after = before.clone();
        (after.ethereal, after.sealed) = (true, None);
        after.affixes = vec![
            affix(AffixKind::Edge, 3, 70),
            affix(AffixKind::Burn, 3, 60),
            affix(AffixKind::Venom, 1, 50),
        ];
        let data = world.data.clone();
        let name = |k: AffixKind| data.loot.affixes[k as usize].name.clone();
        let lines = changed_lines(world, &data, &before, &after);
        let was = |text: &str| told(&lines, text).was.as_deref().map(str::to_string);
        assert_eq!(was(&name(AffixKind::Edge)), Some("era +4% II".into()));
        assert_eq!(was(&name(AffixKind::Venom)), Some("novo".into()));
        assert_eq!(was(&name(AffixKind::Fire)), Some("era +15% III".into()));
        assert_eq!(told(&lines, &name(AffixKind::Fire)).value, "–");
        assert_eq!(was(&name(AffixKind::Burn)), Some("selo gasto".into()));
        assert_eq!(was("Etérea"), Some("novo".into()));
        assert!(lines.iter().all(|l| l.tone != Tone::Rival && l.delta.is_none() || l.tone == Tone::Trade));
        // E na volta: deixa de ser etérea e o selo aparece.
        let back = changed_lines(world, &data, &after, &before);
        assert!(told(&back, "Deixou de ser etérea").was.is_some());
        assert_eq!(told(&back, &name(AffixKind::Burn)).was.as_deref(), Some("selado"));
    }

    #[test]
    fn a_new_effect_shows_the_one_it_replaced() {
        let world = &mut world();
        let item = Item::Wear(Slot::Ring, Family::Blood);
        let mut before = world.roll_gear(item, Rarity::Celestial);
        let [a, b, ..] = Effect::of(item) else { panic!() };
        (before.effect, before.extra, before.cursed) = (Some(*a), None, false);
        let mut after = before.clone();
        after.effect = Some(*b);
        let data = world.data.clone();
        let name = |e: Effect| data.loot.effects.iter().find(|d| d.kind == e).unwrap().name.clone();
        let lines = changed_lines(world, &data, &before, &after);
        assert_eq!(spoils::mark(told(&lines, &name(*b))), format!("↓ {}", name(*a)));
        after = before.clone();
        (after.cursed, after.extra) = (true, Some(*b));
        let lines = changed_lines(world, &data, &before, &after);
        assert_eq!(told(&lines, &name(*b)).was.as_deref(), Some("novo"));
        assert_eq!(told(&lines, &name(*a)).was, None);
        assert_eq!(told(&lines, "Amaldiçoada").was.as_deref(), Some("novo"));
    }

    #[test]
    fn the_worst_change_still_fits_the_sheet() {
        let font = crate::font::for_tests();
        let world = &mut world();
        // Seis status trocados por outros seis, com dois efeitos, selo, etérea e maldição.
        let (new, old) = spoils::worst(world, &font);
        let mut before = old.clone();
        (before.id, before.item) = (new.id, new.item);
        let data = world.data.clone();
        for (from, to) in [(&before, &new), (&new, &before)] {
            let rows = changed_lines(world, &data, from, to);
            let limit = tier_limit(to);
            let foot = [limit.as_str()];
            let card = Card {
                gear: to,
                against: None,
                set: Some(4),
                trade: None,
                worn: Default::default(),
                new: false,
                footer: if to.cursed { &[] } else { &foot },
                progress: None,
                page: 0,
            };
            let (pages, step) = spoils::paginate(rows, &card, &font, SHEET);
            assert!(spoils::tall(&pages, step, &card, &font, SHEET) <= SHEET.h);
            let all = pages.concat();
            assert!(all.iter().filter(|l| l.was.is_some()).count() >= 12, "{all:?}");
            for row in &all {
                assert!(spoils::row_width(&font, row) as f32 <= SHEET.w - 8.0, "{row:?}");
                for text in [&row.text, &row.value, &spoils::mark(row)] {
                    check(&font, text, SHEET.w);
                }
            }
        }
    }

    #[test]
    fn level_caps_the_top_tier_and_is_told_on_the_craft_screen() {
        use laminas_core::lands::Realm;
        let font = crate::font::for_tests();
        let mut world = world();
        let item = Item::Weapon(SwordId::FimDeTarde);
        let mut gear = world.roll_at(item, Rarity::Legendary, Some(Realm::Venom), 12);
        gear.affixes = vec![
            Affix { kind: AffixKind::Edge, tier: 2, value: 80 },
            Affix { kind: AffixKind::Keen, tier: 3, value: 60 },
        ];
        assert_eq!(gear.top_tier(), 3);
        assert_eq!(tier_limit(&gear), "Tier máximo III (nível 12)");
        let id = keep(&mut world, gear);
        for orb in [OrbKind::Chance, OrbKind::Growth, OrbKind::Temper] {
            let head = odds(&world, orb, id).head.join(" ");
            assert!(head.contains("Tier máximo III (nível 12)"), "{orb:?}: {head}");
        }
        // Têmpera respeita o teto do nível (III), mesmo em peça lendária.
        let temper = odds(&world, OrbKind::Temper, id).rows;
        assert_eq!(temper.len(), 1);
        assert!(temper[0].value.starts_with("II → III"), "{temper:?}");
        // A maldição vai um tier além do limite do nível (III → IV).
        let curse = odds(&world, OrbKind::Curse, id).rows;
        assert!(curse.iter().any(|r| r.name == "Um status vai ao tier IV"), "{curse:?}");

        // Um status antigo, acima do limite, vai um além do que já tem.
        let old = world.player.gear_by(id).unwrap().clone();
        let mut old = Gear { id: old.id + 1000, ..old };
        old.affixes[0].tier = 5;
        let old = keep(&mut world, old);
        let curse = odds(&world, OrbKind::Curse, old).rows;
        let text = "Um status: tier IV a VI";
        assert!(curse.iter().any(|r| r.name == text), "{curse:?}");
        check(&font, &format!("{text}  em dobro"), ODDS.w / 2.0 - 8.0);

        // Quando o grau segura antes do nível, o texto explica pelo grau.
        let low_grade = world.roll_at(Item::Wear(Slot::Helm, Family::Wanderer), Rarity::Common, None, 12);
        assert_eq!(tier_limit(&low_grade), "Tier máximo I (comum)");

        // Ficha de Forja: Criar com rodapé do limite, nível de dois dígitos e nomes longos em todos os graus.
        let data = world.data.clone();
        for rarity in Rarity::ALL {
            let mut blade = world.roll_at(item, rarity, Some(Realm::Venom), 28);
            blade.affixes = spoils::tests::widest(&data, laminas_core::gear::Spot::Weapon).0;
            blade.effect = (rarity >= Rarity::Mythic).then_some(Effect::LastThread);
            let limit = tier_limit(&blade);
            check(&font, &limit, SHEET.w - 8.0);
            let foot = [limit.as_str()];
            let card = Card {
                gear: &blade,
                against: None,
                set: None,
                trade: None,
                worn: Default::default(),
                new: false,
                footer: &foot,
                progress: None,
                page: 0,
            };
            let (pages, height) = spoils::every_page(&card, &data, &font, SHEET);
            assert!(height <= SHEET.h, "{rarity:?}: {height}");
            let rows = pages.concat();
            assert!(rows.iter().any(|r| r.text.contains("Nv 28")), "{rows:?}");
            for row in &rows {
                assert!(spoils::row_width(&font, row) as f32 <= SHEET.w - 8.0, "{row:?}");
            }
        }
    }
}
