//! A aba Status: os 30 status em cinco grupos, o valor que a luta usa e de onde vem cada parte. Só
//! para ver: os pontos vão na árvore de passivas.

use laminas_core::data::GameData;
use laminas_core::gear::{AffixKind, GearId};
use laminas_core::lands::Realm;
use laminas_core::math::{TICK_RATE, ticks};
use laminas_core::player::Player;
use laminas_core::stats::Source;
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

/// As linhas do cursor: os trinta status.
pub const ROWS: usize = 30;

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

/// O status da linha do cursor.
pub fn kind_at(cursor: usize) -> Option<AffixKind> {
    GROUPS.iter().flat_map(|g| g.1).nth(cursor).copied()
}

/// A linha do primeiro status de cada grupo.
fn starts() -> [usize; 5] {
    let mut at = 0;
    GROUPS.map(|(_, kinds)| {
        let start = at;
        at += kinds.len();
        start
    })
}

/// Para onde o cursor vai, ou `None` se o comando não o move.
fn stroll(cursor: usize, action: MenuAction) -> Option<usize> {
    Some(match action {
        MenuAction::Up => (cursor + ROWS - 1) % ROWS,
        MenuAction::Down => (cursor + 1) % ROWS,
        MenuAction::Left | MenuAction::Right => cursor,
        MenuAction::Next => starts().into_iter().find(|&s| s > cursor).unwrap_or(0),
        MenuAction::Previous => {
            let before = starts().into_iter().rfind(|&s| s < cursor);
            before.unwrap_or(starts()[GROUPS.len() - 1])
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
    (p.bonus.thirst + share) * p.heal_mult()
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
    let over = p.cap(kind).map_or(0.0, |limit| p.stat_raw(kind) - limit);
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
    Tree,
    Ascent,
    /// A vida que as peças etéreas levam.
    Trade,
    Mend,
    Rule(&'static str),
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
        Source::Tree => (Owner::Tree, "Árvore".to_string()),
        Source::Ascent => {
            let name = p.ascent.map(|a| data.ascent(a).name.clone());
            (Owner::Ascent, name.unwrap_or_default())
        }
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
            let whole = p.life_whole() / ((1.0 + p.bonus.sheet.get(Life)) * p.life_mult());
            let own: f32 = flat.iter().map(|f| f.1).sum();
            all.base("Classe e nível", format!("{}", (whole - own).round()));
            points(&mut all, flat);
            percents(&mut all);
            if p.deed(laminas_core::ascent::Deed::Giant) {
                all.part(Owner::Rule("Gigante"), || "Gigante".into()).text =
                    Some("+10%".into());
            }
            if p.deed(laminas_core::ascent::Deed::BoneAndWill) {
                all.part(Owner::Rule("Osso e Vontade"), || "Osso e Vontade".into()).text =
                    Some("+10%".into());
            }
            if p.pillar(laminas_core::tree::Pillar::PhantomBlade) {
                all.part(Owner::Rule("Lâmina Fantasma"), || "Lâmina Fantasma".into()).text =
                    Some("-20%".into());
            }
            let lost = (p.life_whole() - p.max_hp).round();
            if lost > 0.0 {
                all.part(Owner::Trade, || "Troca etérea".into()).points -= lost;
            }
        }
        Breath => {
            let base = p.max_stamina - p.stat_raw(Breath);
            all.base("Base", format!("{}", base.round()));
            points(&mut all, sources.clone());
        }
        Mana => {
            if p.pillar(laminas_core::tree::Pillar::BloodMagic) {
                all.base("Magia de Sangue", "Usa vida".into());
            } else {
                all.base("Classe", format!("{}", data.class(p.class).mana.round()));
                points(&mut all, sources.clone());
            }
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
            if p.deed(laminas_core::ascent::Deed::Mantle) {
                all.part(Owner::Rule("Manto"), || "Manto".into()).points += p.max_hp * 0.1;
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
    if let Some(limit) = p.cap(kind) {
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

const HINT_STAT: &str = "↑ ↓ ver   Q R grupo   Tab jogo   Esc sair";
const HINT_MORE: &str = "↑ ↓ ver   Q R grupo   V mais   Tab jogo   Esc sair";

#[cfg(test)]
fn hints() -> Vec<String> {
    [HINT_STAT, HINT_MORE].map(String::from).into()
}

impl App {
    /// Os comandos que a aba Status resolve. Devolve `false` para os que trocam de tela.
    pub(crate) fn in_status(&mut self, action: MenuAction) -> bool {
        let to = stroll(self.cursor, action);
        if let Some(to) = to {
            self.cursor = to;
        }
        to.is_some()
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
    font.centered("Aqui só se vê. Os pontos vão na árvore.", VIEW_W / 2.0, 16.0, FADED);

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
    let pages = chosen.map_or_else(Vec::new, |kind| detail(font, p, data, &app.texts, kind));
    for r in pages.get(app.page % pages.len().max(1)).into_iter().flatten() {
        let color = match r.tone {
            Tone::Title => GOLD,
            Tone::Source => PAPER,
            Tone::Note => FADED,
            Tone::Text => SKY,
        };
        font.draw(&r.text, DETAIL_X, r.y, color);
        right(font, &r.value, DETAIL_X + DETAIL_W as f32, r.y, color);
    }

    let hint = if pages.len() > 1 { HINT_MORE } else { HINT_STAT };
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
mod tests;
