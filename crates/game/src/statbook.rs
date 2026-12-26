//! A aba Status: os 30 status em cinco grupos, o valor que a luta usa e de onde vem cada parte. É
//! aqui também que se gasta o ponto de nível.

use laminas_core::data::GameData;
use laminas_core::gear::{AffixKind, GearId};
use laminas_core::lands::Realm;
use laminas_core::math::{TICK_RATE, ticks};
use laminas_core::player::Player;
use laminas_core::progress::Stat;
use laminas_core::stats::{Source, cap};
use macroquad::prelude::*;

use crate::app::App;
use crate::camera::{VIEW_H, VIEW_W};
use crate::font::Font;
use crate::hud::{DARK, EMPTY, FADED, GOLD, PANEL, PAPER, SKY};
use crate::menus::waves;
use crate::naming::{gear_name, stat_label};
use crate::screens::MenuAction;
use crate::sprites::Sprites;
use crate::spoils::percent_text;
use crate::texts::Texts;

pub const GROUPS: [(&str, &[AffixKind]); 5] = {
    use AffixKind::*;
    [
        ("GOLPES", &[Edge, Keen, Cruel, Haste, Weight]),
        ("EFEITOS", &[Fire, Venom, Blood, Burn, Poison, Bleed, Linger]),
        ("SKILLS", &[Skill, Area, Mana, ManaHit]),
        (
            "DEFESA",
            &[Life, Ward, Guard, FireRes, BloodRes, VenomRes, LifeHit, Thirst, Mend],
        ),
        ("MOVIMENTO E OUTROS", &[Breath, Rhythm, Light, Stride, Luck]),
    ]
};

/// Força, Vigor e Fôlego, no alto da aba.
const ATTRIBUTES: [(&str, Stat, &str); 3] = [
    ("Força", Stat::Strength, "Cada ponto aumenta o dano em 4%."),
    ("Vigor", Stat::Vigor, "Cada ponto dá mais 8 de vida."),
    (
        "Fôlego",
        Stat::Stamina,
        "Cada ponto dá mais 6 de fôlego para esquivar e dar golpes pesados.",
    ),
];
/// As linhas do cursor: os três atributos e os trinta status.
pub const ROWS: usize = ATTRIBUTES.len() + 30;

const LIST: Rect = Rect {
    x: 1.0,
    y: 31.0,
    w: 160.0,
    h: 135.0,
};
const DETAIL: Rect = Rect {
    x: 161.0,
    y: 31.0,
    w: 158.0,
    h: 135.0,
};
const DETAIL_X: f32 = DETAIL.x + 4.0;
const DETAIL_W: u32 = 150;
const DETAIL_STEP: f32 = 10.0;
/// Quantas linhas cabem na lista e a distância entre elas.
const VISIBLE: usize = 12;
const STEP: f32 = 10.5;
const NAME_X: f32 = 12.0;
const VALUE_END: f32 = 153.0;
const LIST_NAME_W: u32 = 100;

/// O status da linha do cursor. As três primeiras são os atributos.
pub fn kind_at(cursor: usize) -> Option<AffixKind> {
    let n = cursor.checked_sub(ATTRIBUTES.len())?;
    GROUPS.iter().flat_map(|g| g.1).nth(n).copied()
}

/// A linha do primeiro status de cada grupo.
fn starts() -> [usize; 5] {
    let mut at = ATTRIBUTES.len();
    GROUPS.map(|(_, kinds)| {
        let start = at;
        at += kinds.len();
        start
    })
}

/// Para onde o cursor vai, ou `None` se o comando não o move.
fn stroll(cursor: usize, action: MenuAction) -> Option<usize> {
    let attribute = cursor < ATTRIBUTES.len();
    let count = ATTRIBUTES.len();
    Some(match action {
        MenuAction::Up if attribute => ROWS - 1,
        MenuAction::Up if cursor == count => 0,
        MenuAction::Up => cursor - 1,
        MenuAction::Down if attribute => count,
        MenuAction::Down => (cursor + 1) % ROWS,
        MenuAction::Left if attribute => (cursor + count - 1) % count,
        MenuAction::Right if attribute => (cursor + 1) % count,
        MenuAction::Left | MenuAction::Right => cursor,
        MenuAction::Next => starts().into_iter().find(|&s| s > cursor).unwrap_or(0),
        MenuAction::Previous => {
            let before = starts().into_iter().rfind(|&s| s < cursor);
            match before {
                Some(start) => start,
                None if attribute => starts()[GROUPS.len() - 1],
                None => 0,
            }
        }
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entry {
    Group(&'static str),
    Stat(AffixKind),
}

/// A lista inteira e a primeira linha à vista, com a escolhida no meio sempre que der.
fn window(cursor: usize) -> (Vec<Entry>, usize) {
    let all: Vec<Entry> = GROUPS
        .iter()
        .flat_map(|&(name, kinds)| {
            let heading = std::iter::once(Entry::Group(name));
            heading.chain(kinds.iter().map(|&k| Entry::Stat(k)))
        })
        .collect();
    let at = kind_at(cursor).and_then(|k| all.iter().position(|&e| e == Entry::Stat(k)));
    let first = at.unwrap_or(0).saturating_sub(VISIBLE / 2).min(all.len() - VISIBLE);
    (all, first)
}

/// As linhas da lista à vista.
pub fn visible(cursor: usize) -> Vec<Entry> {
    let (all, first) = window(cursor);
    all[first..first + VISIBLE].to_vec()
}

/// O que a lista mostra ao lado de um status.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub text: String,
    /// Se o valor é nada.
    pub dim: bool,
    /// O que passou do limite e não vale.
    pub excess: Option<String>,
}

/// Golpes leves por segundo da arma na mão, com tanto de velocidade.
fn pace(p: &Player, data: &GameData, haste: f32) -> Option<f32> {
    // Como na luta, que arredonda os passos do golpe antes e depois da Velocidade.
    let light = ticks(data.sword(p.sword()?).light_s) as f32;
    Some(TICK_RATE / (light / (1.0 + haste)).round().max(1.0))
}

fn rate_text(rate: f32) -> String {
    format!("{rate:.1}/s").replace('.', ",")
}

/// Quanta vida um inimigo derrotado devolve.
pub fn kill_heal(p: &Player) -> f32 {
    let share = p.stat(AffixKind::Thirst) * p.max_hp;
    (p.bonus.thirst + share) * (1.0 + p.stat(AffixKind::Mend))
}

pub fn shown(p: &Player, data: &GameData, kind: AffixKind) -> Shown {
    use AffixKind::*;
    let sum = p.stat(kind);
    let whole = |v: f32| (format!("{}", v.round()), v.round() == 0.0);
    let (text, dim) = match kind {
        Life => whole(p.max_hp),
        Ward => whole(p.max_ward),
        Mana => whole(p.max_mana),
        Breath => whole(p.max_stamina),
        Cruel => (percent_text(2.0 + sum), false),
        Haste => match pace(p, data, sum) {
            Some(rate) => (rate_text(rate), false),
            None => (format!("+{}", percent_text(sum)), sum == 0.0),
        },
        Thirst => {
            let points = kill_heal(p).round();
            (format!("+{points}"), points == 0.0)
        }
        Keen | Burn | Poison | Bleed | FireRes | BloodRes | VenomRes | Guard => {
            (percent_text(sum), sum == 0.0)
        }
        Light if sum > 0.0 => (format!("-{}", percent_text(sum)), false),
        Light => ("0%".into(), true),
        LifeHit => (format!("{}/s", percent_text(sum)), sum == 0.0),
        _ => (format!("+{}", percent_text(sum)), sum == 0.0),
    };
    let over = cap(kind).map_or(0.0, |limit| p.stat_raw(kind) - limit);
    let excess = (over > 0.0005).then(|| format!("+{} sobra", percent_text(over)));
    Shown { text, dim, excess }
}

/// De quem é uma parcela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    /// O que o personagem tem sem nada: a classe, a arma nua.
    Base,
    Piece(GearId),
    Pair(Realm),
    Boon(laminas_core::boon::Boon),
    /// A vida que as peças etéreas levam.
    Trade,
    Mend,
}

struct Part {
    owner: Owner,
    name: String,
    points: f32,
    percent: f32,
    /// A parcela que já vem escrita, como a base.
    text: Option<String>,
}

#[derive(Default)]
struct Parts(Vec<Part>);

impl Parts {
    fn part(&mut self, owner: Owner, name: impl FnOnce() -> String) -> &mut Part {
        let at = self.0.iter().position(|p| p.owner == owner);
        let at = at.unwrap_or_else(|| {
            self.0.push(Part {
                owner,
                name: name(),
                points: 0.0,
                percent: 0.0,
                text: None,
            });
            self.0.len() - 1
        });
        &mut self.0[at]
    }

    fn base(&mut self, name: &str, text: String) {
        self.part(Owner::Base, || name.to_string()).text = Some(text);
    }
}

fn owner(p: &Player, data: &GameData, texts: &Texts, source: Source) -> (Owner, String) {
    match source {
        Source::Affix(id) | Source::Power(id) => {
            let name = p.gear_by(id).map(|gear| gear_name(gear, data));
            (Owner::Piece(id), name.unwrap_or_default())
        }
        Source::Pair(realm) => {
            let name = match realm {
                Realm::Forge => "Par da Forja",
                Realm::Blood => "Par do Sangue",
                Realm::Venom => "Par do Veneno",
            };
            (Owner::Pair(realm), name.to_string())
        }
        Source::Boon(boon) => (Owner::Boon(boon), texts.boon(boon).name.clone()),
    }
}

/// Cada parcela de um status pelo nome, com quanto ela soma.
pub fn parts(p: &Player, data: &GameData, texts: &Texts, kind: AffixKind) -> Vec<(String, String)> {
    use AffixKind::*;
    let mut all = Parts::default();
    let sources = p.sources(kind, data);
    let points = |all: &mut Parts, found: Vec<(Source, f32)>| {
        for (source, amount) in found {
            let (key, name) = owner(p, data, texts, source);
            all.part(key, || name).points += amount;
        }
    };
    let percents = |all: &mut Parts| {
        for &(source, amount) in &sources {
            let (key, name) = owner(p, data, texts, source);
            all.part(key, || name).percent += amount;
        }
    };
    match kind {
        Life => {
            let flat = p.point_sources(data, |b| b.hp);
            let whole = p.life_whole() / (1.0 + p.bonus.sheet.get(Life));
            let own: f32 = flat.iter().map(|f| f.1).sum();
            all.base("Classe, nível e Vigor", format!("{}", (whole - own).round()));
            points(&mut all, flat);
            percents(&mut all);
            let lost = (p.life_whole() - p.max_hp).round();
            if lost > 0.0 {
                all.part(Owner::Trade, || "Troca etérea".into()).points -= lost;
            }
        }
        Breath => {
            let base = p.max_stamina - p.stat_raw(Breath);
            all.base("Base e Fôlego", format!("{}", base.round()));
            points(&mut all, sources.clone());
        }
        Mana => {
            all.base("Classe", format!("{}", data.class(p.class).mana.round()));
            points(&mut all, sources.clone());
        }
        Ward => {
            // Cada peça que troca vida por escudo; o Corpo Etéreo fica com o que as outras deixam.
            let worn = laminas_core::gear::Slot::ALL.into_iter().filter_map(|s| p.worn(s));
            let body = |g: &&laminas_core::gear::Gear| {
                g.effects().any(|e| e == laminas_core::gear::Effect::EtherealBody)
            };
            let mut left = p.life_whole();
            let (bodies, others): (Vec<_>, Vec<_>) = worn.partition(body);
            let whole = left;
            for (gear, whole) in others
                .into_iter()
                .map(|g| (g, Some(whole)))
                .chain(bodies.into_iter().map(|g| (g, None)))
            {
                if let Some((out, shield)) = gear.ward_trade(whole.unwrap_or(left)) {
                    left -= out;
                    let name = gear_name(gear, data);
                    all.part(Owner::Piece(gear.id), || name).points += shield;
                }
            }
            percents(&mut all);
        }
        Cruel => {
            all.base("Base do crítico", "200%".into());
            percents(&mut all);
        }
        Haste => {
            if let Some(rate) = pace(p, data, 0.0) {
                all.base("Base da arma", rate_text(rate));
            }
            percents(&mut all);
        }
        Thirst => {
            points(&mut all, p.point_sources(data, |b| b.thirst));
            percents(&mut all);
            let mend = p.stat(Mend);
            if mend > 0.0 && !all.0.is_empty() {
                let name = data.loot.affixes[Mend as usize].name.clone();
                all.part(Owner::Mend, || name).percent += mend;
            }
        }
        _ => percents(&mut all),
    }
    all.0
        .into_iter()
        .map(|part| {
            let share = part.text.unwrap_or_else(|| {
                // Só o escudo mostra os pontos sem sinal: eles são o próprio total.
                let plus = if kind == Ward { "" } else { "+" };
                let mut share = Vec::new();
                if part.points != 0.0 {
                    let points = part.points.round();
                    let sign = if points < 0.0 { "" } else { plus };
                    share.push(format!("{sign}{points}"));
                }
                if part.percent != 0.0 {
                    share.push(format!("+{}", percent_text(part.percent)));
                }
                share.join(" ")
            });
            (part.name, share)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Title,
    Source,
    Note,
    Text,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub text: String,
    pub value: String,
    pub y: f32,
    pub tone: Tone,
}

fn row(text: impl Into<String>, value: impl Into<String>, tone: Tone) -> Row {
    Row {
        text: text.into(),
        value: value.into(),
        y: 0.0,
        tone,
    }
}

/// Um nome e um valor, na mesma linha se couberem. O nome comprido continua embaixo.
fn pair(font: &Font, name: &str, value: &str, tone: Tone) -> Vec<Row> {
    let taken = if value.is_empty() { 0 } else { font.width(value) + 4 };
    let lines = font.wrap(name, DETAIL_W.saturating_sub(taken));
    lines
        .into_iter()
        .enumerate()
        .map(|(n, line)| row(line, if n == 0 { value } else { "" }, tone))
        .collect()
}

/// Põe o título em todas as páginas e reparte o resto, sem partir um bloco no meio.
fn paginate(head: Vec<Row>, blocks: Vec<Vec<Row>>) -> Vec<Vec<Row>> {
    let top = DETAIL.y + 3.0;
    let fit = ((DETAIL.bottom() - 10.0 - top) / DETAIL_STEP) as usize + 1;
    let room = fit - head.len();
    let total: usize = blocks.iter().map(Vec::len).sum();
    // Com mais de uma página, a última linha diz em qual se está.
    let room = if total > room { room - 1 } else { room };
    let mut pages: Vec<Vec<Row>> = vec![Vec::new()];
    for block in blocks {
        let page = pages.last_mut().expect("sempre há uma página");
        if page.len() + block.len() > room && !page.is_empty() {
            pages.push(Vec::new());
        }
        let page = pages.last_mut().expect("sempre há uma página");
        // Uma linha em branco no alto da página não separa nada.
        let skip = usize::from(page.is_empty() && block.first().is_some_and(|r| r.text.is_empty()));
        page.extend(block.into_iter().skip(skip));
    }
    let count = pages.len();
    pages
        .into_iter()
        .enumerate()
        .map(|(n, body)| {
            let mut rows: Vec<Row> = head.iter().cloned().chain(body).collect();
            for (i, r) in rows.iter_mut().enumerate() {
                r.y = top + i as f32 * DETAIL_STEP;
            }
            if count > 1 {
                let mut more = row(format!("V mais {}/{count}", n + 1), "", Tone::Note);
                more.y = top + (fit - 1) as f32 * DETAIL_STEP;
                rows.push(more);
            }
            rows
        })
        .collect()
}

/// As páginas do lado direito para um status: quanto vale, o limite, cada parcela e o que ele faz.
pub fn detail(
    font: &Font,
    p: &Player,
    data: &GameData,
    texts: &Texts,
    kind: AffixKind,
) -> Vec<Vec<Row>> {
    let def = &data.loot.affixes[kind as usize];
    let now = shown(p, data, kind);
    let head = pair(font, &def.name, &now.text, Tone::Title);
    let mut blocks = Vec::new();
    if let Some(limit) = cap(kind) {
        let limit = format!("máximo {}", percent_text(limit));
        let excess = now.excess.unwrap_or_default();
        blocks.push(pair(font, &limit, &excess, Tone::Note));
    }
    for (name, share) in parts(p, data, texts, kind) {
        blocks.push(pair(font, &name, &share, Tone::Source));
    }
    if kind == AffixKind::Thirst && p.stat(kind) > 0.0 {
        blocks.push(pair(font, "O % é da vida máxima.", "", Tone::Note));
    }
    let mut text = vec![row("", "", Tone::Text)];
    text.extend(font.wrap(&def.text, DETAIL_W).into_iter().map(|l| row(l, "", Tone::Text)));
    blocks.push(text);
    paginate(head, blocks)
}

/// O mesmo para um dos três atributos.
fn attribute(font: &Font, p: &Player, at: usize) -> Vec<Vec<Row>> {
    let (name, _, text) = ATTRIBUTES[at];
    let points = [p.strength, p.vigor, p.endurance][at];
    let head = pair(font, name, &points.to_string(), Tone::Title);
    let lines = |text: &str, tone| {
        let lines = font.wrap(text, DETAIL_W);
        lines.into_iter().map(|l| row(l, "", tone)).collect::<Vec<_>>()
    };
    let how = match p.points {
        0 => "Cada nível dá um ponto para gastar aqui.",
        _ => "E gasta um ponto aqui.",
    };
    let mut after = vec![row("", "", Tone::Text)];
    after.extend(lines(how, Tone::Note));
    paginate(head, vec![lines(text, Tone::Text), after])
}

const HINT_ATTRIBUTE: &str = "← → atributo   E gastar   ↑ ↓ ver   Tab jogo   Esc sair";
const HINT_STAT: &str = "↑ ↓ ver   Q R grupo   Tab jogo   Esc sair";
const HINT_MORE: &str = "↑ ↓ ver   Q R grupo   V mais   Tab jogo   Esc sair";

#[cfg(test)]
fn hints() -> Vec<String> {
    [HINT_ATTRIBUTE, HINT_STAT, HINT_MORE].map(String::from).into()
}

impl App {
    /// Os comandos que a aba Status resolve. Devolve `false` para os que trocam de tela.
    pub(crate) fn in_status(&mut self, action: MenuAction) -> bool {
        if let Some(to) = stroll(self.cursor, action) {
            self.cursor = to;
            return true;
        }
        if action != MenuAction::Confirm {
            return false;
        }
        let Some(session) = &mut self.session else {
            return true;
        };
        if let Some(&(_, stat, _)) = ATTRIBUTES.get(self.cursor)
            && session.world.player.spend_point(stat)
        {
            session.save_due = true;
            self.sounds.push(crate::audio::Sfx::Block);
        }
        true
    }
}

/// A moldura dourada da linha escolhida, como nas outras abas.
fn cursor_on(r: Rect) {
    draw_rectangle_lines(r.x - 1.5, r.y - 1.5, r.w + 3.0, r.h + 3.0, 2.0, GOLD);
    for x in [r.x - 1.5, r.right() - 1.5] {
        for y in [r.y - 1.5, r.bottom() - 1.5] {
            draw_rectangle(x, y, 3.0, 3.0, PAPER);
        }
    }
}

/// A linha escolhida da lista: mais fina que o cursor, porque as linhas ficam juntas.
fn chosen_row(r: Rect) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color { a: 0.6, ..EMPTY });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, GOLD);
    for x in [r.x, r.right() - 2.0] {
        for y in [r.y, r.bottom() - 2.0] {
            draw_rectangle(x, y, 2.0, 2.0, PAPER);
        }
    }
}

const ZERO: Color = Color::new(0.62, 0.63, 0.72, 0.45);

fn right(font: &Font, text: &str, x: f32, y: f32, color: Color) {
    font.draw(text, x - font.width(text) as f32, y, color);
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let p = &session.world.player;
    let data = &app.data;
    waves();
    font.draw("Status", 6.0, 1.0, GOLD);
    let who = format!("{}  Nv {}", data.class(p.class).name, p.level);
    font.centered(&who, VIEW_W / 2.0, 1.0, FADED);
    let points = format!("Pontos: {}", p.points);
    let color = if p.points > 0 { GOLD } else { FADED };
    right(font, &points, 314.0, 1.0, color);

    sprites.frame(PANEL, Rect::new(1.0, 13.0, 318.0, 18.0), WHITE);
    for (n, (name, _, _)) in ATTRIBUTES.iter().enumerate() {
        let x = 12.0 + n as f32 * 66.0;
        let value = [p.strength, p.vigor, p.endurance][n];
        let text = format!("{name} {value}");
        if app.cursor == n {
            cursor_on(Rect::new(x - 4.0, 16.0, font.width(&text) as f32 + 9.0, 12.0));
        }
        let color = if app.cursor == n { GOLD } else { PAPER };
        font.draw(&text, x, 16.0, color);
    }
    if p.points > 0 {
        right(font, "E gasta um ponto", 312.0, 16.0, FADED);
    }

    sprites.frame(PANEL, LIST, WHITE);
    let chosen = kind_at(app.cursor);
    let entries = visible(app.cursor);
    for (n, entry) in entries.iter().enumerate() {
        let y = LIST.y + 3.0 + n as f32 * STEP;
        match *entry {
            Entry::Group(name) => font.draw(name, 6.0, y, SKY),
            Entry::Stat(kind) => {
                let now = shown(p, data, kind);
                let own = chosen == Some(kind);
                let color = match (own, now.dim) {
                    (true, _) => GOLD,
                    (false, true) => ZERO,
                    (false, false) => PAPER,
                };
                if own {
                    chosen_row(Rect::new(4.0, y + 1.5, 151.0, 11.0));
                }
                right(font, &now.text, VALUE_END, y, color);
                let free = (VALUE_END - NAME_X) as u32 - font.width(&now.text) - 4;
                let mut name = stat_label(kind, data, font, free.min(LIST_NAME_W));
                if let Some(excess) = &now.excess {
                    // O que sobra vai ao lado do valor, se o nome curto deixar.
                    let short = crate::naming::short_name(kind);
                    let gap = font.width(excess) + 4;
                    if font.width(short) + gap <= free {
                        name = stat_label(kind, data, font, free - gap);
                        let x = VALUE_END - font.width(&now.text) as f32 - 4.0;
                        right(font, excess, x, y, FADED);
                    }
                }
                font.draw(&name, NAME_X, y, color);
            }
        }
    }
    scrollbar(app.cursor);

    sprites.frame(PANEL, DETAIL, WHITE);
    let pages = match chosen {
        Some(kind) => detail(font, p, data, &app.texts, kind),
        None => attribute(font, p, app.cursor),
    };
    for r in &pages[app.page % pages.len()] {
        let color = match r.tone {
            Tone::Title => GOLD,
            Tone::Source => PAPER,
            Tone::Note => FADED,
            Tone::Text => SKY,
        };
        font.draw(&r.text, DETAIL_X, r.y, color);
        right(font, &r.value, DETAIL_X + DETAIL_W as f32, r.y, color);
    }

    let hint = match chosen {
        None => HINT_ATTRIBUTE,
        Some(_) if pages.len() > 1 => HINT_MORE,
        Some(_) => HINT_STAT,
    };
    font.centered(hint, VIEW_W / 2.0, VIEW_H - 13.0, FADED);
}

/// Onde, na lista inteira, está a parte à vista.
fn scrollbar(cursor: usize) {
    let (all, first) = window(cursor);
    let track = VISIBLE as f32 * STEP;
    let top = LIST.y + 3.0;
    let part = |rows: usize| track * rows as f32 / all.len() as f32;
    draw_rectangle(157.0, top, 2.0, track, DARK);
    draw_rectangle(157.0, top + part(first), 2.0, part(VISIBLE), FADED);
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use laminas_core::boon::Boon;
    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::gear::{Affix, AffixKind, Family, GearId, Slot};
    use laminas_core::lands::Realm;
    use laminas_core::loot::{CharmKind, Rarity};
    use laminas_core::workshop::Item;
    use laminas_core::world::World;

    use super::*;
    use crate::app::App;
    use crate::font::for_tests;
    use crate::screens::{MenuAction, Screen};
    use crate::spoils::percent_text;
    use crate::texts::Texts;

    fn texts() -> Texts {
        crate::load_texts(&crate::root()).unwrap()
    }

    fn world() -> World {
        let data = crate::load_data(&crate::root()).unwrap();
        World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1)
    }

    /// Uma peça com exatamente estes status, sem efeito nem escudo, já em uso.
    fn put_on(w: &mut World, item: Item, rarity: Rarity, affixes: &[(AffixKind, u32)]) -> GearId {
        let mut gear = w.roll_gear(item, rarity);
        gear.affixes = affixes
            .iter()
            .map(|&(kind, value)| Affix {
                kind,
                tier: 5,
                value,
            })
            .collect();
        (gear.ethereal, gear.effect, gear.extra) = (false, None, None);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        if item.slot().is_some() {
            w.wear(id);
        } else {
            assert!(w.player.equip_gear(0, id));
        }
        assert!(item.slot().is_none() || w.player.wears(id));
        id
    }

    fn wear(slot: Slot) -> Item {
        Item::Wear(slot, Family::Forge)
    }

    fn told(w: &World, kind: AffixKind) -> Vec<(String, String)> {
        parts(&w.player, &w.data, &texts(), kind)
    }

    fn shown_of(w: &World, kind: AffixKind) -> Shown {
        shown(&w.player, &w.data, kind)
    }

    #[test]
    fn the_five_groups_hold_the_thirty_stats_once() {
        let names: Vec<&str> = GROUPS.iter().map(|g| g.0).collect();
        let expected = ["GOLPES", "EFEITOS", "SKILLS", "DEFESA", "MOVIMENTO E OUTROS"];
        assert_eq!(names, expected);
        assert_eq!(GROUPS.map(|g| g.1.len()), [5, 7, 4, 9, 5]);
        let all: Vec<AffixKind> = GROUPS.iter().flat_map(|g| g.1.iter().copied()).collect();
        for kind in AffixKind::ALL {
            assert_eq!(all.iter().filter(|&&k| k == kind).count(), 1, "{kind:?}");
        }
        assert_eq!(ROWS, 33);
        assert_eq!(kind_at(2), None);
        assert_eq!(kind_at(3), Some(AffixKind::Edge));
        assert_eq!(kind_at(ROWS - 1), Some(AffixKind::Luck));
    }

    #[test]
    fn the_totals_are_the_ones_the_fight_uses() {
        let mut w = world();
        put_on(&mut w, wear(Slot::Helm), Rarity::Rare, &[(AffixKind::Life, 100)]);
        put_on(&mut w, wear(Slot::Belt), Rarity::Rare, &[(AffixKind::Breath, 90)]);
        put_on(&mut w, wear(Slot::Ring), Rarity::Rare, &[(AffixKind::Cruel, 100)]);
        let p = &w.player;
        let whole = |v: f32| format!("{}", v.round());
        assert_eq!(shown_of(&w, AffixKind::Life).text, whole(p.max_hp));
        assert_eq!(shown_of(&w, AffixKind::Mana).text, whole(p.max_mana));
        assert_eq!(shown_of(&w, AffixKind::Breath).text, whole(p.max_stamina));
        assert_eq!(shown_of(&w, AffixKind::Ward).text, whole(p.max_ward));
        assert_eq!(shown_of(&w, AffixKind::Cruel).text, "210%");
        // O leve da Vento Raso dura 18 passos; com 10% de velocidade, 16.
        assert_eq!(shown_of(&w, AffixKind::Haste).text, "3,3/s");
        put_on(&mut w, wear(Slot::Glove), Rarity::Rare, &[(AffixKind::Haste, 100)]);
        assert_eq!(shown_of(&w, AffixKind::Haste).text, "3,8/s");
    }

    #[test]
    fn zero_is_dim_and_what_passes_the_limit_is_apart() {
        let mut w = world();
        let fire = shown_of(&w, AffixKind::Fire);
        assert_eq!((fire.text.as_str(), fire.dim, fire.excess), ("+0%", true, None));
        // Sem desconto, a esquiva não mostra um menos zero.
        assert_eq!(shown_of(&w, AffixKind::Light).text, "0%");
        assert!(!shown_of(&w, AffixKind::Life).dim);
        assert!(shown_of(&w, AffixKind::Ward).dim, "sem peça etérea não há escudo");
        put_on(&mut w, wear(Slot::Boot), Rarity::Rare, &[(AffixKind::Stride, 330)]);
        let stride = shown_of(&w, AffixKind::Stride);
        assert_eq!((stride.text.as_str(), stride.dim), ("+25%", false));
        assert_eq!(stride.excess.as_deref(), Some("+8% sobra"));
        put_on(&mut w, wear(Slot::Helm), Rarity::Rare, &[(AffixKind::FireRes, 110)]);
        let res = shown_of(&w, AffixKind::FireRes);
        assert_eq!((res.text.as_str(), res.excess), ("11%", None));
    }

    #[test]
    fn every_source_is_named_with_its_share() {
        let mut w = world();
        let data = w.data.clone();
        let glove = wear(Slot::Glove);
        put_on(&mut w, glove, Rarity::Rare, &[(AffixKind::Fire, 80), (AffixKind::Edge, 60)]);
        put_on(&mut w, wear(Slot::Ring), Rarity::Rare, &[(AffixKind::Fire, 130)]);
        let blade = Item::Weapon(SwordId::VentoRaso);
        put_on(&mut w, blade, Rarity::Rare, &[(AffixKind::Fire, 200)]);
        w.flags.bragar = true;
        assert!(w.choose_boon(Boon::AnvilArm));
        let name = |item| crate::spoils::name_of(item, &data).to_string();
        let fire = told(&w, AffixKind::Fire);
        for (item, share) in [(glove, "+8%"), (wear(Slot::Ring), "+13%"), (blade, "+20%")] {
            assert!(fire.contains(&(name(item), share.into())), "{fire:?}");
        }
        assert_eq!(fire.len(), 3);
        // O poder fixo e o status da mesma peça vêm numa linha só.
        let edge = told(&w, AffixKind::Edge);
        let power = w.player.worn(Slot::Glove).unwrap().power(&data.loot);
        let share = format!("+{}", percent_text(power + 0.06));
        assert!(edge.contains(&(name(glove), share)), "{edge:?}");
        let boon = texts().boon(Boon::AnvilArm).name.clone();
        assert!(edge.contains(&(boon, "+4%".into())), "{edge:?}");
        // Duas peças do mesmo reino: o par aparece pelo nome.
        put_on(&mut w, Item::Wear(Slot::Helm, Family::Blood), Rarity::Rare, &[]);
        put_on(&mut w, Item::Wear(Slot::Boot, Family::Blood), Rarity::Rare, &[]);
        assert_eq!(w.player.set(Realm::Blood), 2);
        let edge = told(&w, AffixKind::Edge);
        assert!(edge.contains(&("Par do Sangue".into(), "+3%".into())), "{edge:?}");
    }

    #[test]
    fn the_points_per_kill_of_the_amulet_and_the_boss_show_up() {
        let mut w = world();
        let data = w.data.clone();
        let amulet = Item::Amulet(CharmKind::Thirst);
        put_on(&mut w, amulet, Rarity::Rare, &[]);
        put_on(&mut w, wear(Slot::Helm), Rarity::Rare, &[(AffixKind::Thirst, 30)]);
        w.flags.akane = true;
        assert!(w.choose_boon(Boon::QuietThirst));
        let power = w.player.worn(Slot::Amulet).unwrap().power(&data.loot);
        let list = told(&w, AffixKind::Thirst);
        let amulet = crate::spoils::name_of(amulet, &data).to_string();
        assert!(list.contains(&(amulet, format!("+{power}"))), "{list:?}");
        let boon = texts().boon(Boon::QuietThirst).name.clone();
        assert!(list.contains(&(boon, "+2".into())), "{list:?}");
        assert!(list.iter().any(|(_, share)| share == "+3%"), "{list:?}");
        // O total é o que um inimigo derrotado devolve.
        let total = (w.player.bonus.thirst + 0.03 * w.player.max_hp).round();
        assert_eq!(shown_of(&w, AffixKind::Thirst).text, format!("+{total}"));
    }

    #[test]
    fn the_life_per_kill_shown_is_what_a_kill_gives_back() {
        use laminas_core::data::EnemyKind;
        use laminas_core::world::Event;
        use laminas_core::input::Input;
        let mut w = world();
        put_on(&mut w, Item::Amulet(CharmKind::Thirst), Rarity::Rare, &[]);
        let stats = [(AffixKind::Thirst, 30), (AffixKind::Mend, 500)];
        put_on(&mut w, wear(Slot::Helm), Rarity::Rare, &stats);
        let shown = shown_of(&w, AffixKind::Thirst).text;
        w.player.hp = 1.0;
        w.player.facing = laminas_core::math::Dir8::Right;
        let at = w.player.pos + laminas_core::math::vec2(14.0, 0.0);
        w.spawn(EnemyKind::Slime, at);
        w.enemies.last_mut().expect("o alvo").hp = 1.0;
        let light = Input {
            light: true,
            ..Input::default()
        };
        let mut events = w.step(&light);
        for _ in 0..30 {
            events.extend(w.step(&Input::default()));
        }
        let healed: Vec<String> = events
            .iter()
            .filter_map(|e| match e {
                Event::Healed { amount } => Some(format!("+{amount}")),
                _ => None,
            })
            .collect();
        assert_eq!(healed, [shown]);
    }

    #[test]
    fn the_parts_of_the_life_add_up() {
        let mut w = world();
        let data = w.data.clone();
        put_on(&mut w, wear(Slot::Helm), Rarity::Rare, &[(AffixKind::Life, 80)]);
        w.flags.akane = true;
        assert!(w.choose_boon(Boon::ThickBlood));
        w.player.points = 3;
        for _ in 0..3 {
            assert!(w.player.spend_point(laminas_core::progress::Stat::Vigor));
        }
        let list = told(&w, AffixKind::Life);
        let helm = w.player.worn(Slot::Helm).unwrap().power(&data.loot);
        let base = data.class(ClassId::Ronin).base_hp + 24.0;
        assert_eq!(list[0], ("Classe, nível e Vigor".into(), format!("{base}")));
        let name = crate::spoils::name_of(wear(Slot::Helm), &data).to_string();
        assert!(list.contains(&(name, format!("+{helm} +8%"))), "{list:?}");
        let boon = texts().boon(Boon::ThickBlood).name.clone();
        assert!(list.contains(&(boon, "+15".into())), "{list:?}");
        let total = (base + helm + 15.0) * 1.08;
        assert_eq!(shown_of(&w, AffixKind::Life).text, format!("{}", total.round()));

        // A peça etérea tira vida, e a parte dela no escudo tem o nome dela.
        let id = put_on(&mut w, wear(Slot::Glove), Rarity::Rare, &[]);
        let mut glove = w.player.gear_by(id).unwrap().clone();
        glove.id += 1000;
        glove.ethereal = true;
        w.collect_gear(glove.clone(), &mut Vec::new());
        w.wear(glove.id);
        let lost = (w.player.life_whole() - w.player.max_hp).round();
        assert!(lost > 0.0);
        let list = told(&w, AffixKind::Life);
        assert!(list.contains(&("Troca etérea".into(), format!("-{lost}"))), "{list:?}");
        let ward = told(&w, AffixKind::Ward);
        let shield = w.player.max_ward.round();
        let name = crate::naming::gear_name(w.player.worn(Slot::Glove).unwrap(), &data);
        assert!(ward.contains(&(name, format!("{shield}"))), "{ward:?}");
    }

    /// O pior caso de cada linha: seis peças etéreas, a arma de nome mais longo, os pares e os três
    /// presentes, todos com o mesmo status.
    fn crowded(kind: AffixKind) -> World {
        let mut w = world();
        w.flags.bragar = true;
        w.flags.akane = true;
        w.flags.murasaki = true;
        let gift = |offer: &[Boon]| {
            let found = offer.iter().find(|b| {
                format!("{b:?}") == "AnvilArm"
                    || format!("{b:?}") == "ThickBlood"
                    || format!("{b:?}") == "GoldenScale"
            });
            *found.unwrap()
        };
        for offer in [&Boon::ALL[..3], &Boon::ALL[3..6], &Boon::ALL[6..]] {
            assert!(w.choose_boon(gift(offer)));
        }
        let pieces = [
            Item::Wear(Slot::Helm, Family::Wanderer),
            Item::Wear(Slot::Glove, Family::Blood),
            Item::Wear(Slot::Belt, Family::Blood),
            Item::Wear(Slot::Boot, Family::Wanderer),
            Item::Wear(Slot::Ring, Family::Venom),
            Item::Amulet(CharmKind::Heart),
        ];
        for item in pieces {
            let id = put_on(&mut w, item, Rarity::Celestial, &[(kind, 280)]);
            let mut gear = w.player.gear_by(id).unwrap().clone();
            gear.id += 1000;
            gear.ethereal = item.slot().is_some_and(|s| !matches!(s, Slot::Ring | Slot::Amulet));
            w.collect_gear(gear.clone(), &mut Vec::new());
            w.wear(gear.id);
        }
        let blade = Item::Weapon(SwordId::FimDeTarde);
        let mut gear = w.roll_gear(blade, Rarity::Celestial);
        gear.origin = Some(Realm::Venom);
        gear.affixes = vec![Affix {
            kind,
            tier: 5,
            value: 560,
        }];
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.player.equip_gear(0, id));
        w
    }

    /// Soma as parcelas como a tela as escreve: os pontos, e a porcentagem que os multiplica.
    fn added(list: &[(String, String)]) -> (f32, f32) {
        let (mut points, mut percent) = (0.0, 0.0);
        for (_, share) in list {
            for part in share.split_whitespace() {
                let number = part.trim_end_matches('%').replace(',', ".");
                let number: f32 = number.parse().unwrap_or_else(|_| panic!("{share}"));
                if part.ends_with('%') {
                    percent += number / 100.0;
                } else {
                    points += number;
                }
            }
        }
        (points, percent)
    }

    #[test]
    fn the_parts_of_the_mana_and_of_the_shield_add_up_to_the_total() {
        for class in ClassId::ALL {
            let data = crate::load_data(&crate::root()).unwrap();
            let mut w = World::arena(data, class, class.starters()[0], 3);
            put_on(&mut w, wear(Slot::Ring), Rarity::Celestial, &[(AffixKind::Mana, 180)]);
            put_on(&mut w, wear(Slot::Belt), Rarity::Celestial, &[(AffixKind::Mana, 110)]);
            put_on(&mut w, Item::Weapon(SwordId::VentoRaso), Rarity::Rare, &[(AffixKind::Mana, 140)]);
            let (points, percent) = added(&told(&w, AffixKind::Mana));
            assert_eq!(percent, 0.0);
            assert_eq!(points, w.player.max_mana.round(), "{class:?}");
            assert_eq!(shown_of(&w, AffixKind::Mana).text, format!("{points}"));

            // Duas peças etéreas e o status de escudo em uma terceira.
            for (slot, stats) in [
                (Slot::Helm, vec![(AffixKind::Ward, 280)]),
                (Slot::Glove, vec![(AffixKind::Life, 100)]),
            ] {
                let mut gear = w.roll_gear(wear(slot), Rarity::Legendary);
                gear.affixes = stats
                    .into_iter()
                    .map(|(kind, value)| Affix { kind, tier: 5, value })
                    .collect();
                (gear.ethereal, gear.effect, gear.extra) = (true, None, None);
                let id = gear.id;
                w.collect_gear(gear, &mut Vec::new());
                assert!(w.wear(id));
            }
            let (points, percent) = added(&told(&w, AffixKind::Ward));
            assert!(percent > 0.0 && points > 0.0);
            // Cada parcela aparece arredondada, por isso a folga de um ponto por peça.
            let total = points * (1.0 + percent);
            assert!((total - w.player.max_ward).abs() <= 2.0, "{total} {}", w.player.max_ward);
        }
    }

    #[test]
    fn the_worst_of_every_stat_fits_and_shows_every_source() {
        let font = for_tests();
        for kind in AffixKind::ALL {
            let w = crowded(kind);
            let all = told(&w, kind);
            let pages = detail(&font, &w.player, &w.data, &texts(), kind);
            let mut seen = String::new();
            for page in &pages {
                for row in page {
                    let used = font.width(&row.text)
                        + font.width(&row.value)
                        + if row.value.is_empty() { 0 } else { 4 };
                    assert!(used <= DETAIL_W, "{kind:?}: {used} em {row:?}");
                    assert!(row.y + 10.0 <= DETAIL.bottom(), "{kind:?}: {row:?}");
                    assert!(row.y >= DETAIL.y, "{kind:?}: {row:?}");
                    for c in row.text.chars().chain(row.value.chars()) {
                        assert!(font.has(c), "falta '{c}' em {row:?}");
                    }
                    seen.push_str(&row.text);
                    seen.push_str(&row.value);
                    seen.push(' ');
                }
            }
            let squeeze = |s: &str| s.replace(' ', "");
            for (name, share) in &all {
                let seen = squeeze(&seen);
                assert!(seen.contains(&squeeze(share)), "{kind:?}: falta {share}");
                for word in name.split(' ') {
                    assert!(seen.contains(word), "{kind:?}: falta {name}");
                }
            }
        }
    }

    #[test]
    fn the_list_scrolls_with_the_cursor_and_keeps_the_headings() {
        let font = for_tests();
        let data = crate::load_data(&crate::root()).unwrap();
        for cursor in 0..ROWS {
            let rows = visible(cursor);
            assert!(rows.len() <= VISIBLE);
            if let Some(kind) = kind_at(cursor) {
                assert!(rows.contains(&Entry::Stat(kind)), "{cursor}");
            }
        }
        assert_eq!(visible(3)[0], Entry::Group("GOLPES"));
        for kind in AffixKind::ALL {
            let name = crate::naming::stat_label(kind, &data, &font, LIST_NAME_W);
            assert!(font.width(&name) <= LIST_NAME_W, "{name}");
        }
    }

    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn started(name: &str) -> (Folder, App) {
        let dir = std::env::temp_dir().join(format!("laminas-status-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = crate::root();
        let mut app = App::new(
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            texts(),
            dir.clone(),
        );
        for _ in 0..5 {
            app.act(MenuAction::Confirm);
        }
        assert_eq!(app.screen, Screen::Playing);
        (Folder(dir), app)
    }

    #[test]
    fn tab_reaches_the_status_after_the_skills() {
        let (_dir, mut app) = started("tab");
        let pages = [
            Screen::Backpack,
            Screen::Outfit,
            Screen::Skills,
            Screen::Status,
            Screen::Playing,
        ];
        for page in pages {
            app.act(MenuAction::Inventory);
            assert_eq!(app.screen, page);
        }
        for leave in [MenuAction::Back, MenuAction::Pause] {
            for _ in 0..4 {
                app.act(MenuAction::Inventory);
            }
            assert_eq!(app.screen, Screen::Status);
            app.act(leave);
            assert_eq!(app.screen, Screen::Playing);
        }
    }

    #[test]
    fn points_are_spent_here() {
        use MenuAction::*;
        let (_dir, mut app) = started("pontos");
        app.session.as_mut().unwrap().world.player.points = 4;
        for _ in 0..4 {
            app.act(Inventory);
        }
        assert_eq!((&app.screen, app.cursor), (&Screen::Status, 0));
        for action in [Confirm, Right, Confirm, Right, Confirm, Left, Confirm] {
            app.act(action);
        }
        let session = app.session.as_ref().unwrap();
        let p = &session.world.player;
        assert_eq!((p.strength, p.vigor, p.endurance, p.points), (1, 2, 1, 0));
        assert!(session.save_due);
        // Sem pontos, E não faz nada, e em um status também não.
        app.act(Confirm);
        app.act(Down);
        assert_eq!(app.cursor, 3);
        app.act(Confirm);
        assert_eq!(app.session.as_ref().unwrap().world.player.vigor, 2);
    }

    #[test]
    fn the_arrows_reach_every_row_and_the_shoulders_jump_the_groups() {
        use MenuAction::*;
        let (_dir, mut app) = started("setas");
        for _ in 0..4 {
            app.act(Inventory);
        }
        let mut seen = vec![false; ROWS];
        for _ in 0..3 {
            seen[app.cursor] = true;
            app.act(Right);
        }
        assert_eq!(app.cursor, 0, "os atributos dão a volta");
        for _ in 0..31 {
            app.act(Down);
            seen[app.cursor] = true;
        }
        assert!(seen.iter().all(|&s| s), "{seen:?}");
        assert_eq!(app.cursor, 0, "do último volta aos atributos");
        app.act(Up);
        assert_eq!(kind_at(app.cursor), Some(AffixKind::Luck));
        app.cursor = 0;
        for (_, kinds) in GROUPS {
            app.act(Next);
            assert_eq!(kind_at(app.cursor), Some(kinds[0]));
        }
        app.act(Previous);
        assert_eq!(kind_at(app.cursor), Some(GROUPS[3].1[0]));
    }

    #[test]
    fn the_key_that_turns_the_page_keeps_the_cursor() {
        let (_dir, mut app) = started("pagina");
        for _ in 0..4 {
            app.act(MenuAction::Inventory);
        }
        app.act(MenuAction::Down);
        app.act(MenuAction::More);
        app.act(MenuAction::More);
        assert_eq!((app.cursor, app.page), (3, 2));
        app.act(MenuAction::Down);
        assert_eq!((app.cursor, app.page), (4, 0), "mudar de linha volta à primeira");
    }

    #[test]
    fn a_page_turned_on_the_ground_does_not_carry_to_a_menu() {
        let (_dir, mut app) = started("chao");
        app.act(MenuAction::More);
        assert_eq!(app.page, 0, "a do chão é da partida, não dos menus");
        app.act(MenuAction::Inventory);
        app.act(MenuAction::More);
        assert_eq!(app.page, 1);
        app.go(Screen::Status);
        assert_eq!(app.page, 0, "uma tela nova abre na primeira página");
    }

    #[test]
    fn every_label_of_the_status_tab_fits() {
        let font = for_tests();
        for text in hints() {
            assert!(font.width(&text) <= 316, "{text}: {}", font.width(&text));
            assert!(text.chars().all(|c| font.has(c)), "{text}");
        }
        let data = crate::load_data(&crate::root()).unwrap();
        for def in &data.loot.affixes {
            let lines = font.wrap(&def.text, DETAIL_W).len();
            assert!(lines <= 2, "{}", def.text);
        }
    }
}
