//! A aba Skills e as escolhas em tela cheia: a skill e o modificador da criação, e cada
//! modificador ganho depois.
use laminas_core::ailment::Theme;
use laminas_core::boon::Boon;
use laminas_core::combat::{DamageInput, damage};
use laminas_core::data::{ClassId, EnemyKind, GameData, SwordId};
use laminas_core::gear::AffixKind;
use laminas_core::loadout::LESSON_COST;
use laminas_core::modifier::{ModId, ModKind};
use laminas_core::skill::{LAMINA_RUBRA_COST, SkillDef, SkillId, Tag};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::audio::Sfx;
use crate::camera::{VIEW_H, VIEW_W};
use crate::emblem;
use crate::font::Font;
use crate::gauges::MANA;
use crate::hud::{
    BREATH, DARK, EMPTY, FADED, GOLD, ORANGE, PANEL, PANEL_CHOSEN, PAPER, SKY, SLOT, SLOT_CHOSEN,
    mod_icon, skill_icon,
};
use crate::menus::{hint, waves};
use crate::screens::{MenuAction, Screen};
use crate::session::Session;
use crate::sprites::Sprites;

/// A letra de cada espaço, na ordem deles.
const BUTTONS: [&str; 3] = ["L", "U", "O"];
/// O nível em que cada espaço abre.
const OPENS: [u32; 3] = [1, 6, 14];
/// Passos em que uma escolha aberta no meio do jogo não aceita E: o toque dado junto com um golpe
/// não pode gastar uma escolha que não se desfaz.
pub const GUARD: u32 = 30;
/// Quantas skills são de classe. Vêm primeiro na grade, em duas filas de pares.
const CLASSED: usize = ClassId::ALL.len() * 2;
/// Onde cada fila da grade começa e quantas casas tem. A primeira tem três classes e deixa lugar para
/// a contagem; a segunda, as outras quatro; a terceira, as das armas.
const ROWS: [(usize, usize); 3] = [(0, 6), (6, 8), (CLASSED, SkillId::ALL.len() - CLASSED)];
/// O alto e a altura das casas de cada fila.
const ROW_AT: [(f32, f32); 3] = [(101.0, 16.0), (126.0, 16.0), (148.0, 17.0)];
/// A distância entre o começo de um par de classe e o do próximo.
const PAIR_STEP: f32 = 39.0;
/// Quanto a mais separa a classe do jogador das outras.
const OWN_GAP: f32 = 4.0;
const WHERE: &str = "Troque na vila, fogueira acesa ou porta de chefe";
const ALLOWED: &str = "troca liberada";
const NOT_YOURS: &str = "Você ainda não tem esta skill";
const FILL_FIRST: &str = "Ponha uma skill no espaço antes";
/// Largura da ficha da direita, e onde ela tem de acabar.
const SHEET_W: u32 = 148;
const SHEET_X: f32 = 165.0;
#[cfg(test)]
const SHEET_BOTTOM: f32 = 164.0;
/// Largura dos textos nos cartões da criação e na ficha das telas de escolha.
const CARD_W: u32 = 136;
const CHOICE_W: u32 = 284;
/// Altura de uma linha nos textos corridos daqui, um pouco mais juntos que o normal.
const ROW: f32 = 10.0;

/// Onde está o cursor da aba.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panel {
    /// Nos três espaços: o cursor é o dos menus.
    #[default]
    Slots,
    /// Na grade das skills, pelo índice de `order`.
    Skills(usize),
    /// Na lista dos modificadores, pelo índice de `ModId::ALL`.
    Mods(usize),
}

#[derive(Default)]
pub struct Skillbook {
    pub panel: Panel,
    /// Um modificador em outra skill, esperando a confirmação para mudar de lugar.
    pub moving: Option<ModId>,
    pub note: &'static str,
    /// A classe de quem está sendo criado. Sem ela, a escolha é de um personagem que já existe.
    birth: Option<ClassId>,
    /// A skill escolhida no primeiro passo.
    skill: Option<SkillId>,
    /// Quando a tela de escolha abriu.
    since: u32,
}

impl Skillbook {
    pub fn enter(&mut self, screen: &Screen, clock: u32) {
        (self.panel, self.moving, self.note) = (Panel::Slots, None, "");
        self.since = clock;
        if !matches!(screen, Screen::FirstSkill | Screen::FirstMod) {
            self.birth = None;
        }
    }
}

/// As skills na ordem da grade: as da classe, as das outras e as das armas.
pub fn order(class: ClassId) -> [SkillId; SkillId::ALL.len()] {
    let classes = [class]
        .into_iter()
        .chain(ClassId::ALL.into_iter().filter(|&c| c != class));
    let mut all: Vec<SkillId> = classes.flat_map(SkillId::of_class).collect();
    all.extend(SkillId::ALL.into_iter().filter(|s| s.class().is_none()));
    all.try_into().expect("cada skill aparece uma vez")
}

fn list_of(names: &[&str]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} e {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// Como se consegue uma skill que ainda falta.
pub fn source(world: &World, data: &GameData, skill: SkillId) -> String {
    match skill.class() {
        Some(class) if class == world.player.class => "Chega no nível 4.".into(),
        Some(class) => {
            let when = if world.flags.bragar {
                ""
            } else {
                ", depois de vencer Bragar"
            };
            match SwordId::ALL.into_iter().find(|&s| SkillId::taught_by(s) == skill) {
                Some(sword) => {
                    let sword = &data.sword(sword).name;
                    format!("Domine {sword} (nível 5) ou aprenda na Forja{when}, por {LESSON_COST} fragmentos.")
                }
                None => {
                    let who = &data.class(class).name;
                    format!("Skill de {who}: aprenda na Forja{when}, por {LESSON_COST} fragmentos.")
                }
            }
        }
        None => {
            let swords: Vec<&str> = SwordId::ALL
                .into_iter()
                .filter(|&s| SkillId::taught_by(s) == skill)
                .map(|s| data.sword(s).name.as_str())
                .collect();
            match swords[..] {
                [one] => format!("Domine a arma {one} (nível 5)."),
                _ => format!("Domine (nível 5) uma destas: {}.", list_of(&swords)),
            }
        }
    }
}

/// O próximo momento em que se ganha um modificador.
pub fn next_mod(world: &World) -> String {
    let flags = &world.flags;
    let moments = [
        (flags.embers[0], "abra um baú de covil na Floresta"),
        (flags.bragar, "vença Bragar"),
        (flags.embers[1], "abra um baú de covil no Jardim"),
        (flags.akane, "vença Akane"),
        (flags.embers[2], "abra um baú de covil no Pântano"),
    ];
    match moments.into_iter().find(|(done, _)| !done) {
        Some((_, what)) => format!("Para ganhar outro, {what}."),
        None => "Escolha o seu ao voltar para o jogo.".into(),
    }
}

/// As skills que aceitam um modificador, por extenso.
fn accepted_by(data: &GameData, id: ModId) -> String {
    let names: Vec<&str> = SkillId::ALL
        .into_iter()
        .filter(|&s| id.fits(s))
        .map(|s| data.skill(s).name.as_str())
        .collect();
    if names.len() == SkillId::ALL.len() {
        "todas as skills".into()
    } else {
        list_of(&names)
    }
}

/// Onde um modificador entra: é o motivo de ele aparecer apagado nas outras.
fn serves(data: &GameData, id: ModId) -> String {
    format!("Serve em {}.", accepted_by(data, id))
}

/// O dano de um acerto da skill com a arma na mão, sem crítico nem bônus de momento.
pub fn damage_of(world: &World, data: &GameData, skill: SkillId) -> Option<i32> {
    let p = &world.player;
    let sword = data.sword(p.sword()?);
    let theme = skill.theme().map_or(0.0, |theme| {
        p.stat(match theme {
            Theme::Fire => AffixKind::Fire,
            Theme::Venom => AffixKind::Venom,
            Theme::Blood => AffixKind::Blood,
        })
    });
    Some(damage(&DamageInput {
        base: sword.base,
        mv: data.skill(skill).power * sword.skill_pace(),
        level: p.level,
        sword_level: p.memory(sword.id).level,
        class_mult: (1.0 + p.stat(AffixKind::Edge))
            * p.edge(sword.id)
            * (1.0 + p.stat(AffixKind::Skill) + p.bonus.skill_tag_bonus(&data.skill(skill).tags))
            * (1.0 + theme),
        posture_broken: false,
        crit: false,
        cruel: 0.0,
    }))
}

/// Do que é cada acerto, quando um uso não é um golpe só.
fn per_hit(skill: SkillId) -> &'static str {
    match skill {
        SkillId::PassoCortante => "por passo",
        SkillId::MilPontos => "por estocada",
        SkillId::SerpenteViva => "por mordida",
        _ => "por acerto",
    }
}

fn tag_name(tag: Tag) -> &'static str {
    match tag {
        Tag::Blow => "golpe",
        Tag::Area => "área",
        Tag::Shot => "projétil",
        Tag::Motion => "movimento",
        Tag::Posture => "postura",
        Tag::Blood => "sangue",
        Tag::Guard => "defesa",
        Tag::Ambush => "emboscada",
        Tag::Elemental => "elemental",
    }
}

fn tags(def: &SkillDef) -> String {
    let names: Vec<&str> = def.tags.iter().map(|&t| tag_name(t)).collect();
    names.join("  ")
}

fn kind_name(id: ModId) -> &'static str {
    match id.kind() {
        ModKind::Form => "forma",
        ModKind::Effect => "efeito",
    }
}

/// Uma linha de uma ficha.
pub struct Line {
    text: String,
    y: f32,
    color: Color,
}

/// Onde a ficha acaba.
#[cfg(test)]
fn height(lines: &[Line]) -> f32 {
    lines.last().map_or(0.0, |line| line.y + ROW)
}

/// Uma ficha sendo escrita, de cima para baixo.
struct Writer<'a> {
    font: &'a Font,
    y: f32,
    lines: Vec<Line>,
}

impl<'a> Writer<'a> {
    fn new(font: &'a Font) -> Self {
        Writer {
            font,
            y: 16.0,
            lines: Vec::new(),
        }
    }

    fn put(&mut self, text: &str, color: Color) {
        for text in self.font.wrap(text, SHEET_W) {
            self.lines.push(Line {
                text,
                y: self.y,
                color,
            });
            self.y += ROW;
        }
    }

    fn gap(&mut self, space: f32) {
        self.y += space;
    }
}

/// O que um uso gasta.
fn cost_text(def: &SkillDef) -> String {
    let mana = format!("Custo: {} de mana", def.cost.round());
    if def.id == SkillId::LaminaRubra {
        format!("{mana} e {}% da vida", (LAMINA_RUBRA_COST * 100.0).round())
    } else {
        mana
    }
}

/// A ficha de uma skill: o que é, quanto tira, o que está encaixado e, se falta, onde achar.
fn skill_lines(
    font: &Font,
    data: &GameData,
    skill: SkillId,
    hurt: Option<i32>,
    mods: &[ModId],
    missing: Option<&str>,
) -> Vec<Line> {
    let def = data.skill(skill);
    let mut w = Writer::new(font);
    w.put(&def.name, GOLD);
    w.gap(1.0);
    w.put(&tags(def), SKY);
    w.gap(2.0);
    w.put(&def.text, PAPER);
    w.gap(2.0);
    w.put(&cost_text(def), MANA);
    match hurt {
        Some(n) => w.put(&format!("Dano base {n} {}", per_hit(skill)), GOLD),
        None => w.put("Sem arma na mão: fale com o ferreiro", FADED),
    }
    w.gap(2.0);
    if let Some(how) = missing {
        w.put(how, SKY);
        w.gap(2.0);
    }
    for &id in mods {
        let def = data.modifier(id);
        w.put(&format!("{}: {}", def.name, def.gain), BREATH);
        w.put(&def.price, ORANGE);
    }
    if mods.is_empty() {
        let all: Vec<&str> = ModId::ALL
            .into_iter()
            .filter(|m| m.fits(skill))
            .map(|m| data.modifier(m).name.as_str())
            .collect();
        w.put(&format!("Aceita {}.", list_of(&all)), FADED);
    }
    w.lines
}

/// A ficha de um modificador, com a situação dele no espaço escolhido.
fn mod_lines(font: &Font, data: &GameData, id: ModId, state: Option<(&str, Color)>) -> Vec<Line> {
    let def = data.modifier(id);
    let mut w = Writer::new(font);
    w.put(&def.name, GOLD);
    w.gap(1.0);
    w.put(kind_name(id), SKY);
    w.gap(3.0);
    w.put(&def.gain, PAPER);
    w.gap(2.0);
    w.put(&def.price, ORANGE);
    w.gap(4.0);
    w.put(&serves(data, id), FADED);
    if let Some((state, color)) = state {
        w.gap(4.0);
        w.put(state, color);
    }
    w.lines
}

/// Os modificadores encaixados em um espaço: forma e depois efeito.
fn fitted(world: &World, slot: usize) -> Vec<ModId> {
    let fit = world.player.loadout.fits[slot];
    fit.form.into_iter().chain(fit.effect).collect()
}

fn slot_of(world: &World, skill: SkillId) -> Option<usize> {
    world
        .player
        .loadout
        .slots
        .iter()
        .position(|&s| s == Some(skill))
}

fn holder(world: &World, id: ModId) -> Option<usize> {
    (0..3).find(|&slot| fitted(world, slot).contains(&id))
}

/// O que dizer de um modificador olhando do espaço `slot`, que tem a skill `skill`.
fn mod_state(world: &World, data: &GameData, slot: usize, skill: SkillId, id: ModId) -> String {
    let name = &data.skill(skill).name;
    if !world.player.loadout.mods.contains(&id) {
        return next_mod(world);
    }
    if !id.fits(skill) {
        return format!("Não serve em {name}.");
    }
    match holder(world, id) {
        Some(at) if at == slot => format!("Encaixado em {name}."),
        Some(at) => {
            let other = world.player.loadout.slots[at].map_or("", |s| &data.skill(s).name);
            format!("Está em {other}, no {}.", BUTTONS[at])
        }
        // Quem só tem um encaixe perde o que estava nele.
        None => match replaced(world, slot, id) {
            Some(old) => format!("Entra no lugar de {}.", data.modifier(old).name),
            None => "Livre.".into(),
        },
    }
}

/// O modificador que sai quando `id` entra no espaço.
fn replaced(world: &World, slot: usize, id: ModId) -> Option<ModId> {
    let all = fitted(world, slot);
    let two = slot == 0 && world.flags.bragar;
    all.into_iter()
        .find(|old| *old != id && (!two || old.kind() == id.kind()))
}

fn can_fit(world: &World, slot: usize, id: ModId) -> bool {
    let p = &world.player;
    world.may_train()
        && p.loadout.mods.contains(&id)
        && p.loadout.slots[slot].is_some_and(|s| id.fits(s))
}

fn slot_hint(world: &World, slot: usize) -> String {
    let may = world.may_train();
    let open = slot < world.player.open_slots();
    let skill = world.player.loadout.slots[slot];
    let e = match (may && open, skill) {
        (false, _) => "ver skills",
        (true, None) => "escolher",
        (true, Some(_)) => "trocar",
    };
    let f = match skill {
        Some(_) if may => "F modificar   ",
        Some(_) => "F modificadores   ",
        None => "",
    };
    format!("E {e}   {f}Tab status   Esc sair")
}

/// O que E faz com a skill sob o cursor da grade, se faz algo.
fn pick_action(world: &World, slot: usize, skill: SkillId) -> Option<String> {
    let p = &world.player;
    if !world.may_train() || slot >= p.open_slots() || !p.knows(skill) {
        return None;
    }
    Some(match slot_of(world, skill) {
        Some(at) if at == slot => "E tirar".into(),
        Some(at) if p.loadout.slots[slot].is_some() => format!("E trocar com {}", BUTTONS[at]),
        Some(at) => format!("E trazer do {}", BUTTONS[at]),
        None => "E pôr".into(),
    })
}

fn pick_hint(action: Option<&str>) -> String {
    let action = action.map_or(String::new(), |a| format!("{a}   "));
    format!("← → ↑ ↓ ver   {action}Esc voltar")
}

fn mods_action(world: &World, slot: usize, id: ModId) -> Option<&'static str> {
    can_fit(world, slot, id).then(|| match holder(world, id) {
        Some(at) if at == slot => "E tirar",
        Some(_) => "E mover para cá",
        None => "E encaixar",
    })
}

fn mods_hint(action: Option<&str>) -> String {
    let action = action.map_or(String::new(), |a| format!("{a}   "));
    format!("↑ ↓ ver   {action}Esc voltar")
}

fn moving_hint(data: &GameData, world: &World, id: ModId) -> String {
    let from = holder(world, id).and_then(|at| world.player.loadout.slots[at]);
    let name = from.map_or("", |s| &data.skill(s).name);
    format!("Tirar de {name} e pôr aqui?   E sim   Esc não")
}

/// A escolha que um personagem está devendo, quando a tela está calma.
pub fn owed(session: &Session) -> Option<Screen> {
    let world = &session.world;
    if !session.calm() || world.owed_boon().is_some() {
        return None;
    }
    if world.owes_build() {
        return Some(Screen::FirstSkill);
    }
    (world.owed_mods() > 0 && !missing_mods(world).is_empty()).then_some(Screen::NewMod)
}

fn missing_mods(world: &World) -> Vec<ModId> {
    let mine = &world.player.loadout.mods;
    ModId::ALL
        .into_iter()
        .filter(|id| !mine.contains(id))
        .collect()
}

fn accepted(skill: SkillId) -> Vec<ModId> {
    ModId::ALL.into_iter().filter(|m| m.fits(skill)).collect()
}

impl App {
    fn choice_class(&self) -> Option<ClassId> {
        self.book
            .birth
            .or_else(|| self.session.as_ref().map(|s| s.world.player.class))
    }

    /// Se a tela de escolha já aceita E. Só as abertas no meio do jogo esperam.
    fn answers(&self) -> bool {
        self.book.birth.is_some() || self.clock.wrapping_sub(self.book.since) >= GUARD
    }

    /// Passa da escolha da classe para a da primeira skill, sem criar nada ainda.
    pub(crate) fn begin_birth(&mut self, class: ClassId) {
        self.book.birth = Some(class);
    }

    /// Os comandos das três telas de escolha. Só as da criação voltam atrás.
    pub(crate) fn in_choice(&mut self, action: MenuAction) {
        use MenuAction::*;
        let Some(class) = self.choice_class() else {
            return;
        };
        let birth = self.book.birth;
        let skills = SkillId::of_class(class);
        let cards: Vec<ModId> = match (&self.screen, self.book.skill, &self.session) {
            (Screen::FirstMod, Some(skill), _) => accepted(skill),
            (Screen::NewMod, _, Some(s)) => missing_mods(&s.world),
            _ => Vec::new(),
        };
        let len = match self.screen {
            Screen::FirstSkill => skills.len(),
            _ => cards.len(),
        }
        .max(1);
        match action {
            Left | Up => self.cursor = (self.cursor + len - 1) % len,
            Right | Down => self.cursor = (self.cursor + 1) % len,
            Back if self.screen == Screen::FirstMod => {
                let at = skills.iter().position(|&s| Some(s) == self.book.skill);
                self.go(Screen::FirstSkill);
                self.cursor = at.unwrap_or(0);
            }
            Back if self.screen == Screen::FirstSkill && birth.is_some() => {
                self.go(Screen::ClassSelect);
                self.cursor = ClassId::ALL.iter().position(|&c| c == class).unwrap_or(0);
            }
            Confirm if !self.answers() => {}
            Confirm if self.screen == Screen::FirstSkill => {
                self.book.skill = Some(skills[self.cursor % len]);
                self.go(Screen::FirstMod);
            }
            Confirm => {
                let Some(&id) = cards.get(self.cursor) else {
                    return;
                };
                if self.screen == Screen::FirstMod {
                    let Some(skill) = self.book.skill else { return };
                    if let Some(class) = birth {
                        self.new_game(class, skill, id);
                        return;
                    }
                    let Some(s) = &mut self.session else { return };
                    if !s.world.start_build(skill, id) {
                        return;
                    }
                    let name = &self.data.skill(skill).name;
                    s.toast(format!("Você aprendeu {name}"));
                } else {
                    let Some(s) = &mut self.session else { return };
                    if !s.world.choose_mod(id) {
                        return;
                    }
                    let name = &self.data.modifier(id).name;
                    s.toast(format!("{name}: encaixe na aba Skills"));
                }
                self.sounds.push(Sfx::LevelUp);
                self.save();
                self.go(Screen::Playing);
            }
            _ => {}
        }
    }

    /// Os comandos da aba. Devolve `false` para os que trocam de tela.
    pub(crate) fn in_skills(&mut self, action: MenuAction) -> bool {
        use MenuAction::*;
        let Some(session) = &mut self.session else {
            return false;
        };
        if matches!(action, Inventory | Pause | Map) {
            return false;
        }
        let world = &mut session.world;
        let book = &mut self.book;
        let slot = self.cursor % 3;
        book.note = "";
        let confirmed = std::mem::take(&mut book.moving);
        let mut changed = false;
        match book.panel {
            Panel::Slots => match action {
                Up => self.cursor = (slot + 2) % 3,
                Down => self.cursor = (slot + 1) % 3,
                Confirm => {
                    let all = order(world.player.class);
                    let here = world.player.loadout.slots[slot];
                    let at = all.iter().position(|&s| Some(s) == here);
                    book.panel = Panel::Skills(at.unwrap_or(0));
                }
                Filter => match world.player.loadout.slots[slot] {
                    Some(skill) => {
                        let first = fitted(world, slot).first().copied();
                        let first = first.or_else(|| {
                            let mine = world.player.loadout.mods.iter();
                            mine.copied().find(|m| m.fits(skill))
                        });
                        let at = ModId::ALL.iter().position(|&m| Some(m) == first);
                        book.panel = Panel::Mods(at.unwrap_or(0));
                    }
                    None if slot >= world.player.open_slots() => {}
                    None => book.note = FILL_FIRST,
                },
                Back => return false,
                _ => {}
            },
            Panel::Skills(at) => {
                // Os lados dão a volta na fila, e as setas de cima e de baixo, nas filas.
                let row = ROWS.iter().rposition(|(from, _)| *from <= at).unwrap_or(0);
                let (from, len) = ROWS[row];
                let col = at - from;
                let jump = |row: usize| {
                    let (from, len) = ROWS[row % ROWS.len()];
                    Panel::Skills(from + col.min(len - 1))
                };
                match action {
                    Left => book.panel = Panel::Skills(from + (col + len - 1) % len),
                    Right => book.panel = Panel::Skills(from + (col + 1) % len),
                    Up => book.panel = jump(row + ROWS.len() - 1),
                    Down => book.panel = jump(row + 1),
                    Back => book.panel = Panel::Slots,
                    Confirm => {
                        let skill = order(world.player.class)[at];
                        if slot >= world.player.open_slots() {
                        } else if !world.may_train() {
                            book.note = WHERE;
                        } else if !world.player.knows(skill) {
                            book.note = NOT_YOURS;
                        } else if slot_of(world, skill) == Some(slot) {
                            changed = world.player.put_skill(slot, None);
                        } else {
                            changed = world.player.put_skill(slot, Some(skill));
                            if changed {
                                book.panel = Panel::Slots;
                            }
                        }
                    }
                    _ => {}
                }
            }
            Panel::Mods(at) => {
                let len = ModId::ALL.len();
                let id = ModId::ALL[at];
                match action {
                    Up => book.panel = Panel::Mods((at + len - 1) % len),
                    Down => book.panel = Panel::Mods((at + 1) % len),
                    // Esc na pergunta desiste só da mudança.
                    Back if confirmed.is_some() => {}
                    Back => book.panel = Panel::Slots,
                    Confirm if !world.may_train() => book.note = WHERE,
                    Confirm if !can_fit(world, slot, id) => {}
                    Confirm => match holder(world, id) {
                        Some(at) if at == slot => changed = world.unfit(id),
                        Some(_) if confirmed != Some(id) => book.moving = Some(id),
                        _ => changed = world.fit(slot, id),
                    },
                    _ => {}
                }
            }
        }
        if changed {
            session.save_due = true;
            self.sounds.push(Sfx::Block);
        }
        true
    }
}

fn panel(sprites: &Sprites, r: Rect) {
    sprites.frame(PANEL, r, WHITE);
}

fn frame(r: Rect, out: f32, thick: f32, color: Color) {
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
    frame(r, 1.5, 2.0, GOLD);
    for x in [r.x - 1.5, r.right() - 1.5] {
        for y in [r.y - 1.5, r.bottom() - 1.5] {
            draw_rectangle(x, y, 3.0, 3.0, PAPER);
        }
    }
}

fn padlock(x: f32, y: f32, color: Color) {
    draw_rectangle_lines(x + 2.0, y, 5.0, 6.0, 1.6, color);
    draw_rectangle(x + 0.5, y + 3.5, 8.0, 6.0, color);
    draw_rectangle(x + 4.0, y + 5.5, 1.0, 2.0, DARK);
}

const UNKNOWN: Color = Color::new(0.34, 0.32, 0.46, 1.0);

fn sheet(font: &Font, lines: &[Line]) {
    for line in lines {
        font.draw(&line.text, SHEET_X, line.y, line.color);
    }
}

fn slot_rect(n: usize) -> Rect {
    Rect::new(5.0, 16.0 + n as f32 * 25.5, 152.0, 23.5)
}

/// Um modificador pequeno, com o nome ao lado. Devolve onde ele acaba.
fn chip(font: &Font, sprites: &Sprites, data: &GameData, id: ModId, x: f32, y: f32) -> f32 {
    mod_icon(sprites, id, (x + 6.0, y + 6.0), 0.75, WHITE);
    let name = &data.modifier(id).name;
    font.draw(name, x + 14.0, y + 1.0, BREATH);
    x + 20.0 + font.width(name) as f32
}

/// Um encaixe sem nada.
fn socket(font: &Font, x: f32, y: f32, text: &str) -> f32 {
    draw_rectangle(x + 1.0, y + 1.0, 10.0, 10.0, Color { a: 0.7, ..DARK });
    draw_rectangle_lines(x + 1.0, y + 1.0, 10.0, 10.0, 1.0, UNKNOWN);
    font.draw(text, x + 14.0, y + 1.0, FADED);
    x + 20.0 + font.width(text) as f32
}

/// Um espaço: o botão, a skill e os encaixes dela.
fn slot_row(app: &App, font: &Font, sprites: &Sprites, world: &World, n: usize) {
    let r = slot_rect(n);
    let chosen = app.cursor % 3 == n;
    let open = n < world.player.open_slots();
    let back = if chosen { 0.75 } else { 0.35 };
    draw_rectangle(r.x, r.y, r.w, r.h, Color { a: back, ..EMPTY });
    if chosen {
        if app.book.panel == Panel::Slots {
            cursor_on(r);
        } else {
            frame(r, 0.5, 1.0, GOLD);
        }
    }
    // A tecla, como uma peça de teclado.
    let key = Rect::new(r.x + 3.0, r.y + 5.5, 11.0, 13.0);
    draw_rectangle(key.x, key.y, key.w, key.h, DARK);
    draw_rectangle_lines(
        key.x,
        key.y,
        key.w,
        key.h,
        1.0,
        if open { PAPER } else { UNKNOWN },
    );
    font.centered(
        BUTTONS[n],
        key.x + 5.5,
        key.y + 1.5,
        if open { GOLD } else { FADED },
    );
    let tile = Rect::new(r.x + 17.0, r.y + 1.0, 21.5, 21.5);
    sprites.frame(SLOT, tile, WHITE);
    let x = r.x + 42.0;
    if !open {
        padlock(tile.x + 6.5, tile.y + 6.0, UNKNOWN);
        font.draw(&format!("Abre no nível {}", OPENS[n]), x, r.y + 7.0, FADED);
        return;
    }
    let Some(skill) = world.player.loadout.slots[n] else {
        font.centered("+", tile.center().x, tile.y + 5.0, FADED);
        font.draw("Espaço vazio", x, r.y + 7.0, FADED);
        return;
    };
    let middle = tile.center();
    skill_icon(sprites, skill, (middle.x, middle.y), 1.0, WHITE);
    font.draw(&app.data.skill(skill).name, x, r.y + 1.0, PAPER);
    let y = r.y + 11.0;
    let all = fitted(world, n);
    let mut at = x;
    for &id in &all {
        at = chip(font, sprites, &app.data, id, at, y);
    }
    // A principal tem um segundo encaixe, que só abre depois de Bragar.
    let sockets = if n == 0 { 2 } else { 1 };
    let usable = if n == 0 && world.flags.bragar { 2 } else { 1 };
    for empty in all.len()..sockets {
        if empty < usable {
            at = socket(font, at, y, "vazio");
        } else {
            padlock(at + 2.0, y + 1.0, UNKNOWN);
            font.draw("Bragar", at + 14.0, y + 1.0, UNKNOWN);
        }
    }
}

fn tile_rect(at: usize) -> Rect {
    let row = ROWS.iter().rposition(|(from, _)| *from <= at).unwrap_or(0);
    let col = at - ROWS[row].0;
    let (y, h) = ROW_AT[row];
    let x = if at < CLASSED {
        let own_gap = if row == 0 && col >= 2 { OWN_GAP } else { 0.0 };
        5.0 + (col / 2) as f32 * PAIR_STEP + (col % 2) as f32 * 18.0 + own_gap
    } else {
        5.0 + col as f32 * 19.3
    };
    Rect::new(x, y, 17.0, h)
}

/// Uma placa na cor da classe atrás de cada par, com o símbolo dela em cima.
fn class_marks(own: ClassId) {
    let all = order(own);
    for (pair, skills) in all[..CLASSED].chunks(2).enumerate() {
        let Some(class) = skills[0].class() else {
            continue;
        };
        let first = tile_rect(pair * 2);
        let color = emblem::color(class);
        let strength = if class == own { 0.42 } else { 0.18 };
        let back = Color { a: strength, ..color };
        draw_rectangle(first.x - 1.0, first.y - 8.0, 37.0, first.h + 9.0, back);
        emblem::draw(class, first.x + 14.0, first.y - 8.0, color);
    }
    // Um fio com uma espada separa as skills das armas.
    let line = Color { a: 0.45, ..FADED };
    draw_rectangle(6.0, 145.0, 68.0, 1.0, line);
    draw_rectangle(88.0, 145.0, 68.0, 1.0, line);
    for (x, y, w, h) in [(77.0, 145.0, 9.0, 1.0), (78.0, 143.5, 1.0, 4.0), (75.0, 145.0, 2.0, 1.0)] {
        draw_rectangle(x, y, w, h, PAPER);
    }
}

/// Todas as skills, com as que faltam apagadas.
fn grid(app: &App, font: &Font, sprites: &Sprites, world: &World) {
    let p = &world.player;
    let all = order(p.class);
    class_marks(p.class);
    let have = all.iter().filter(|&&s| p.knows(s)).count();
    let count = format!("{have}/{}", all.len());
    font.draw(&count, 156.0 - font.width(&count) as f32, 102.0, SKY);
    for (at, &skill) in all.iter().enumerate() {
        let r = tile_rect(at);
        let known = p.knows(skill);
        let slot = slot_of(world, skill);
        let style = if slot.is_some() { SLOT_CHOSEN } else { SLOT };
        sprites.frame(
            style,
            r,
            if known {
                WHITE
            } else {
                Color { a: 0.45, ..WHITE }
            },
        );
        let tint = if known { WHITE } else { UNKNOWN };
        let middle = r.center();
        skill_icon(sprites, skill, (middle.x, middle.y), 1.0, tint);
        if app.book.panel == Panel::Skills(at) {
            cursor_on(r);
        }
        // A letra do botão em que ela está.
        if let Some(slot) = slot {
            draw_rectangle(r.right() - 7.0, r.bottom() - 8.0, 7.0, 8.0, DARK);
            font.draw(BUTTONS[slot], r.right() - 6.0, r.bottom() - 9.5, GOLD);
        }
    }
}

/// A lista dos modificadores do espaço escolhido, no lugar da grade.
fn mod_list(app: &App, font: &Font, sprites: &Sprites, world: &World, at: usize) {
    let slot = app.cursor % 3;
    let Some(skill) = world.player.loadout.slots[slot] else {
        return;
    };
    for (n, id) in ModId::ALL.into_iter().enumerate() {
        let y = 92.0 + n as f32 * 11.7;
        let owned = world.player.loadout.mods.contains(&id);
        let fits = id.fits(skill);
        if n == at {
            draw_rectangle(5.0, y + 1.5, 152.0, 11.5, EMPTY);
            frame(Rect::new(5.0, y + 1.5, 152.0, 11.5), 0.0, 1.0, GOLD);
        }
        let usable = owned && fits;
        let tint = if usable { WHITE } else { UNKNOWN };
        mod_icon(sprites, id, (13.0, y + 7.2), 0.75, tint);
        let color = if usable { PAPER } else { UNKNOWN };
        font.draw(&app.data.modifier(id).name, 23.0, y + 1.5, color);
        let (mark, color) = match holder(world, id) {
            _ if !owned => ("falta", FADED),
            _ if !fits => ("não serve", FADED),
            Some(h) if h == slot => ("aqui", BREATH),
            Some(h) => (["no L", "no U", "no O"][h], SKY),
            None => ("livre", PAPER),
        };
        font.draw(mark, 154.0 - font.width(mark) as f32, y + 1.5, color);
    }
}

/// A metade direita: a ficha do que está sob o cursor. Devolve a linha de comandos.
fn details(app: &App, font: &Font, sprites: &Sprites, world: &World) -> String {
    let slot = app.cursor % 3;
    let p = &world.player;
    let data = &app.data;
    let skill_sheet = |skill: SkillId, mods: &[ModId]| {
        let known = p.knows(skill);
        let how = (!known).then(|| source(world, data, skill));
        let hurt = damage_of(world, data, skill);
        sheet(
            font,
            &skill_lines(font, data, skill, hurt, mods, how.as_deref()),
        );
        let tint = if known { WHITE } else { UNKNOWN };
        skill_icon(sprites, skill, (307.0, 23.0), 1.0, tint);
    };
    match app.book.panel {
        Panel::Slots => {
            let button = BUTTONS[slot];
            if slot >= p.open_slots() {
                font.draw(&format!("Espaço do botão {button}"), SHEET_X, 16.0, GOLD);
                padlock(303.0, 16.0, UNKNOWN);
                let text = format!("Abre no nível {}. Você está no {}.", OPENS[slot], p.level);
                font.paragraph(&text, SHEET_X, 32.0, SHEET_W, FADED);
            } else if let Some(skill) = p.loadout.slots[slot] {
                skill_sheet(skill, &fitted(world, slot));
            } else {
                font.draw(&format!("Espaço do botão {button}"), SHEET_X, 16.0, GOLD);
                let text = "Vazio. E mostra as skills: escolha uma para usar na luta.";
                let y = font.paragraph(text, SHEET_X, 32.0, SHEET_W, PAPER);
                let text = "Cada uso gasta mana, que volta sozinha e ao acertar com a arma.";
                font.paragraph(text, SHEET_X, y + 6.0, SHEET_W, FADED);
            }
            slot_hint(world, slot)
        }
        Panel::Skills(at) => {
            let skill = order(p.class)[at];
            let mods = slot_of(world, skill).map_or(Vec::new(), |s| fitted(world, s));
            skill_sheet(skill, &mods);
            pick_hint(pick_action(world, slot, skill).as_deref())
        }
        Panel::Mods(at) => {
            let id = ModId::ALL[at];
            let state = p.loadout.slots[slot].map(|s| {
                // Em laranja o que impede, em verde o que já dá para usar.
                let usable = p.loadout.mods.contains(&id) && id.fits(s);
                let color = if usable { BREATH } else { ORANGE };
                (mod_state(world, data, slot, s, id), color)
            });
            let state = state.as_ref().map(|(text, color)| (text.as_str(), *color));
            sheet(font, &mod_lines(font, data, id, state));
            mod_icon(sprites, id, (307.0, 23.0), 1.0, WHITE);
            mods_hint(mods_action(world, slot, id))
        }
    }
}

fn page(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    let p = &world.player;
    waves();
    font.draw("Skills", 6.0, 1.0, GOLD);
    let right = |text: &str, color: Color| {
        font.draw(text, 314.0 - font.width(text) as f32, 1.0, color);
    };
    if world.may_train() {
        right(ALLOWED, BREATH);
        let who = format!("{}  Nv {}", app.data.class(p.class).name, p.level);
        font.centered(&who, VIEW_W / 2.0, 1.0, FADED);
    } else {
        right(WHERE, ORANGE);
    }
    panel(sprites, Rect::new(1.0, 13.0, 160.0, 153.0));
    panel(sprites, Rect::new(161.0, 13.0, 158.0, 153.0));
    for n in 0..3 {
        slot_row(app, font, sprites, world, n);
    }
    match app.book.panel {
        Panel::Mods(at) => mod_list(app, font, sprites, world, at),
        _ => grid(app, font, sprites, world),
    }
    let line = details(app, font, sprites, world);
    let y = VIEW_H - 13.0;
    if let Some(id) = app.book.moving {
        font.centered(&moving_hint(&app.data, world, id), VIEW_W / 2.0, y, ORANGE);
    } else if !app.book.note.is_empty() {
        font.centered(app.book.note, VIEW_W / 2.0, y, ORANGE);
    } else {
        font.centered(&line, VIEW_W / 2.0, y, FADED);
    }
}

const PICK_SKILL: &str = "← → escolher   Enter continuar   Esc voltar";
const PICK_OWED: &str = "← → escolher   Enter continuar";
const PICK_MOD: &str = "← → escolher   Enter confirmar   Esc voltar";
const TAKE_MOD: &str = "← → escolher   Enter levar";

/// Os modificadores lado a lado, como peças.
fn mod_row(app: &App, font: &Font, sprites: &Sprites, cards: &[ModId], y: f32) {
    let step = 50.0;
    let from = VIEW_W / 2.0 - step * cards.len() as f32 / 2.0;
    for (n, &id) in cards.iter().enumerate() {
        let x = from + n as f32 * step;
        let chosen = n == app.cursor;
        let r = Rect::new(x + 11.0, y, 28.0, 28.0);
        let style = if chosen { SLOT_CHOSEN } else { SLOT };
        sprites.frame(style, r, WHITE);
        let tint = if chosen {
            WHITE
        } else {
            Color::new(0.62, 0.58, 0.78, 1.0)
        };
        mod_icon(sprites, id, (r.center().x, r.center().y), 1.0, tint);
        if chosen {
            cursor_on(r);
        }
        let color = if chosen { GOLD } else { FADED };
        font.centered(&app.data.modifier(id).name, x + 25.0, y + 30.0, color);
    }
}

/// O que o modificador sob o cursor faz.
fn mod_card(app: &App, font: &Font, sprites: &Sprites, id: ModId, r: Rect) {
    panel(sprites, r);
    let def = app.data.modifier(id);
    let x = r.x + 8.0;
    font.draw(&def.name, x, r.y + 5.0, GOLD);
    font.draw(
        kind_name(id),
        x + font.width(&def.name) as f32 + 8.0,
        r.y + 5.0,
        SKY,
    );
    let mut y = r.y + 18.0;
    for (text, color) in [(&def.gain, PAPER), (&def.price, ORANGE)] {
        for line in font.wrap(text, CHOICE_W) {
            font.draw(&line, x, y, color);
            y += ROW;
        }
        y += 1.0;
    }
}

/// O que dizer da skill que não for escolhida. O Mago já começa com as duas.
fn sub_of(class: ClassId, name: &str) -> String {
    match class {
        ClassId::Mage => format!("{name}: a outra já começa no segundo botão"),
        _ => format!("{name}: a outra chega no nível 4"),
    }
}

fn first_skill(app: &App, font: &Font, sprites: &Sprites, class: ClassId) {
    waves();
    let birth = app.book.birth.is_some();
    let title = if birth {
        "Escolha a sua primeira skill"
    } else {
        "Escolha uma skill da sua classe"
    };
    font.centered(title, VIEW_W / 2.0, 2.0, GOLD);
    let who = app.data.class(class);
    let sub = sub_of(class, &who.name);
    font.centered(&sub, VIEW_W / 2.0, 14.0, FADED);
    for (n, skill) in SkillId::of_class(class).into_iter().enumerate() {
        let r = Rect::new(7.0 + n as f32 * 156.0, 28.0, 150.0, 134.0);
        let chosen = n == app.cursor;
        draw_rectangle(r.x + 2.0, r.y + 3.0, r.w, r.h, Color { a: 0.45, ..DARK });
        sprites.frame(if chosen { PANEL_CHOSEN } else { PANEL }, r, WHITE);
        let middle = r.center().x;
        if chosen {
            let glow = 0.16 + (app.clock as f32 / 20.0).sin() * 0.05;
            draw_circle(middle, r.y + 22.0, 19.0, Color { a: glow, ..GOLD });
        }
        let tint = if chosen {
            WHITE
        } else {
            Color::new(0.56, 0.52, 0.72, 1.0)
        };
        skill_icon(sprites, skill, (middle, r.y + 22.0), 2.0, tint);
        let def = app.data.skill(skill);
        font.centered(
            &def.name,
            middle,
            r.y + 42.0,
            if chosen { GOLD } else { PAPER },
        );
        font.centered(&tags(def), middle, r.y + 53.0, SKY);
        for (i, line) in font.wrap(&def.text, CARD_W).iter().enumerate() {
            font.centered(line, middle, r.y + 67.0 + i as f32 * ROW, PAPER);
        }
        font.centered("Modificadores", middle, r.y + 101.0, FADED);
        let mods = accepted(skill);
        let from = middle - 9.0 * mods.len() as f32;
        for (i, id) in mods.into_iter().enumerate() {
            mod_icon(
                sprites,
                id,
                (from + 9.0 + i as f32 * 18.0, r.y + 120.0),
                1.0,
                tint,
            );
        }
    }
    if app.answers() {
        hint(font, if birth { PICK_SKILL } else { PICK_OWED });
    }
}

fn first_mod(app: &App, font: &Font, sprites: &Sprites, skill: SkillId) {
    waves();
    let name = &app.data.skill(skill).name;
    let title = if app.book.birth.is_some() {
        "Escolha o primeiro modificador"
    } else {
        "Escolha um modificador"
    };
    font.centered(title, VIEW_W / 2.0, 2.0, GOLD);
    font.centered(
        &format!("Ele muda como {name} funciona"),
        VIEW_W / 2.0,
        14.0,
        FADED,
    );
    let cards = accepted(skill);
    mod_row(app, font, sprites, &cards, 29.0);
    let Some(&id) = cards.get(app.cursor) else {
        return;
    };
    mod_card(app, font, sprites, id, Rect::new(8.0, 72.0, 304.0, 56.0));
    // A build que se está montando, por inteiro.
    let both = format!("{name} + {}", app.data.modifier(id).name);
    let w = font.width(&both) as f32 + 52.0;
    let x = (VIEW_W / 2.0 - w / 2.0).round();
    panel(sprites, Rect::new(x - 8.0, 133.0, w + 16.0, 28.0));
    skill_icon(sprites, skill, (x + 9.0, 147.0), 1.0, WHITE);
    font.draw(&both, x + 22.0, 142.0, PAPER);
    mod_icon(sprites, id, (x + w - 9.0, 147.0), 1.0, WHITE);
    if app.answers() {
        hint(font, PICK_MOD);
    }
}

/// Onde vai o ícone `n` de `count` skills que aceitam o modificador: uma fila, ou duas quando são
/// muitas.
fn serves_at(n: usize, count: usize) -> (f32, f32) {
    let per_row = if count <= 14 { 14 } else { count.div_ceil(2) };
    let y = match (count <= per_row, n / per_row) {
        (true, _) => 146.5,
        (false, 0) => 139.0,
        _ => 155.0,
    };
    (80.0 + (n % per_row) as f32 * 16.5, y)
}

fn new_mod(app: &App, font: &Font, sprites: &Sprites, world: &World) {
    waves();
    font.centered("Um novo modificador", VIEW_W / 2.0, 2.0, GOLD);
    font.centered(
        "Escolha um. Os outros podem vir depois.",
        VIEW_W / 2.0,
        14.0,
        FADED,
    );
    let cards = missing_mods(world);
    mod_row(app, font, sprites, &cards, 29.0);
    let Some(&id) = cards.get(app.cursor) else {
        return;
    };
    mod_card(app, font, sprites, id, Rect::new(8.0, 72.0, 304.0, 56.0));
    panel(sprites, Rect::new(8.0, 130.0, 304.0, 33.0));
    let mine: Vec<SkillId> = order(world.player.class)
        .into_iter()
        .filter(|&s| world.player.knows(s))
        .collect();
    let fit: Vec<SkillId> = mine.iter().copied().filter(|&s| id.fits(s)).collect();
    if fit.is_empty() {
        font.draw(
            "Nenhuma das suas skills o aceita ainda",
            16.0,
            135.0,
            ORANGE,
        );
        font.draw("Ele fica guardado para quando aceitar", 16.0, 146.0, FADED);
    } else {
        font.draw("Serve em:", 16.0, 141.0, FADED);
        for (n, &skill) in fit.iter().enumerate() {
            skill_icon(sprites, skill, serves_at(n, fit.len()), 1.0, WHITE);
        }
        // Com poucas, os nomes cabem ao lado dos ícones.
        let names: Vec<&str> = fit
            .iter()
            .map(|&s| app.data.skill(s).name.as_str())
            .collect();
        let text = list_of(&names);
        let x = 72.0 + fit.len() as f32 * 17.0;
        if x + font.width(&text) as f32 <= 306.0 {
            font.draw(&text, x, 141.0, BREATH);
        }
    }
    if app.answers() {
        hint(font, TAKE_MOD);
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let world = app.session.as_ref().map(|s| &s.world);
    match (&app.screen, app.choice_class(), app.book.skill) {
        (Screen::Skills, ..) => page(app, font, sprites),
        (Screen::FirstSkill, Some(class), _) => first_skill(app, font, sprites, class),
        (Screen::FirstMod, _, Some(skill)) => first_mod(app, font, sprites, skill),
        (Screen::NewMod, ..) => {
            if let Some(world) = world {
                new_mod(app, font, sprites, world);
            }
        }
        _ => {}
    }
}

/// Deixa o personagem com várias skills e quatro modificadores, para as fotos.
pub fn sample(world: &mut World) {
    if world.player.sword().is_none() {
        world.choose_starter(SwordId::VentoRaso);
    }
    while world.player.level < OPENS[2] {
        world.player.gain_xp(10);
    }
    world.flags.bragar = true;
    world.choose_boon(Boon::offered(EnemyKind::Bragar)[0]);
    world.flags.embers = [true, true, false];
    let build = &mut world.player.loadout;
    *build = Default::default();
    build.taught = vec![
        SkillId::of_class(world.player.class)[0],
        SkillId::MilPontos,
        SkillId::Crescente,
        SkillId::PassoCortante,
        SkillId::Tremor,
    ];
    build.mods = vec![ModId::Leque, ModId::Brasa, ModId::Peconha, ModId::Pavio];
    let class = SkillId::of_class(world.player.class);
    let main = match world.player.class {
        ClassId::Ronin => SkillId::Risco,
        ClassId::Berserker => SkillId::LaminaRubra,
        ClassId::Knight => SkillId::Crescente,
        other => SkillId::of_class(other)[0],
    };
    let other = class.into_iter().find(|&s| s != main).unwrap_or(class[0]);
    for (slot, skill) in [main, SkillId::MilPontos, other].into_iter().enumerate() {
        world.player.put_skill(slot, Some(skill));
    }
    for (slot, id) in [
        (0, ModId::Leque),
        (0, ModId::Brasa),
        (1, ModId::Peconha),
        (2, ModId::Pavio),
    ] {
        world.fit(slot, id);
    }
}

#[cfg(test)]
fn mod_states(data: &GameData) -> Vec<String> {
    let longest = |names: Vec<&String>| {
        names
            .into_iter()
            .max_by_key(|n| n.len())
            .cloned()
            .unwrap_or_default()
    };
    let skill = longest(data.skills.skills.iter().map(|s| &s.name).collect());
    let other = longest(data.skills.mods.iter().map(|m| &m.name).collect());
    vec![
        "Para ganhar outro, abra um baú de covil no Pântano.".into(),
        format!("Não serve em {skill}."),
        format!("Encaixado em {skill}."),
        format!("Está em {skill}, no O."),
        format!("Entra no lugar de {other}."),
    ]
}

#[cfg(test)]
fn hints() -> Vec<String> {
    let longest = "Passo Cortante";
    let mut all: Vec<String> = [
        PICK_SKILL, PICK_OWED, PICK_MOD, TAKE_MOD, NOT_YOURS, FILL_FIRST, WHERE,
    ]
    .map(String::from)
    .into();
    for e in ["ver skills", "escolher", "trocar"] {
        for f in ["", "F modificar   ", "F modificadores   "] {
            all.push(format!("E {e}   {f}Tab status   Esc sair"));
        }
    }
    for action in [
        "E tirar",
        "E trocar com O",
        "E trazer do O",
        "E pôr",
        "E mover para cá",
        "E encaixar",
    ] {
        all.push(pick_hint(Some(action)));
        all.push(mods_hint(Some(action)));
    }
    all.push(format!("Tirar de {longest} e pôr aqui?   E sim   Esc não"));
    all
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use laminas_core::data::{ClassId, SwordId};
    use laminas_core::input::Input;
    use laminas_core::lands::Place;
    use laminas_core::modifier::ModId;
    use laminas_core::skill::SkillId;
    use laminas_core::world::World;

    use super::*;
    use crate::app::App;
    use crate::controls::Latch;
    use crate::screens::{MenuAction, Screen};

    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn folder(name: &str) -> Folder {
        let dir =
            std::env::temp_dir().join(format!("laminas-skills-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Folder(dir)
    }

    fn open(dir: &Folder) -> App {
        let root = crate::root();
        App::new(
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
            dir.0.clone(),
        )
    }

    fn step(app: &mut App, steps: u32) {
        for _ in 0..steps {
            app.tick(&mut Latch::default());
        }
    }

    /// Um Ronin novo, já jogando.
    fn started(dir: &Folder) -> App {
        let mut app = open(dir);
        for _ in 0..4 {
            app.act(MenuAction::Confirm);
        }
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::Playing);
        app
    }

    fn world(app: &mut App) -> &mut World {
        &mut app.session.as_mut().unwrap().world
    }

    #[test]
    fn tab_walks_backpack_outfit_skills_and_play() {
        let dir = folder("tab");
        let mut app = started(&dir);
        for page in [
            Screen::Backpack,
            Screen::Outfit,
            Screen::Skills,
            Screen::Tree,
            Screen::Status,
            Screen::Playing,
        ] {
            app.act(MenuAction::Inventory);
            assert_eq!(app.screen, page);
        }
        for leave in [MenuAction::Back, MenuAction::Pause] {
            for _ in 0..3 {
                app.act(MenuAction::Inventory);
            }
            assert_eq!(app.screen, Screen::Skills);
            app.act(leave);
            assert_eq!(app.screen, Screen::Playing);
        }
    }

    #[test]
    fn a_new_character_picks_a_skill_and_a_modifier() {
        let dir = folder("criacao");
        let mut app = open(&dir);
        app.act(MenuAction::Confirm);
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::FirstSkill);
        assert!(app.session.is_none(), "nada nasce antes do fim");
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::FirstMod);
        // O Risco aceita cinco, o primeiro é o Leque.
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        assert!(matches!(app.screen, Screen::Dialog(_)));
        let p = &world(&mut app).player;
        assert_eq!(p.loadout.slots[0], Some(SkillId::Risco));
        assert_eq!(p.loadout.mods, [ModId::Retorno]);
        assert_eq!(p.loadout.fits[0].form, Some(ModId::Retorno));
        app.act(MenuAction::Confirm);
        step(&mut app, 60);
        assert_eq!(app.screen, Screen::Playing, "nada fica devendo");
    }

    #[test]
    fn backing_out_of_creation_changes_nothing() {
        let dir = folder("volta");
        let mut app = open(&dir);
        app.act(MenuAction::Confirm);
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        app.act(MenuAction::Right);
        app.act(MenuAction::Confirm);
        assert_eq!(app.screen, Screen::FirstMod);
        app.act(MenuAction::Back);
        assert_eq!((&app.screen, app.cursor), (&Screen::FirstSkill, 1));
        app.act(MenuAction::Back);
        assert_eq!((&app.screen, app.cursor), (&Screen::ClassSelect, 1));
        app.act(MenuAction::Confirm);
        assert!(app.save());
        assert!(!open(&dir).has_save());
        app.act(MenuAction::Back);
        app.act(MenuAction::Back);
        assert_eq!(app.screen, Screen::Title);
    }

    #[test]
    fn a_pending_choice_comes_back_once() {
        let dir = folder("pendente");
        let mut app = started(&dir);
        // Um personagem antigo: sem skill, sem modificador e com um baú de covil aberto.
        world(&mut app).player.loadout = Default::default();
        world(&mut app).flags.embers[0] = true;
        assert!(app.save());

        let mut again = open(&dir);
        again.act(MenuAction::Confirm);
        step(&mut again, 1);
        assert_eq!(again.screen, Screen::FirstSkill);
        for action in [
            MenuAction::Back,
            MenuAction::Pause,
            MenuAction::Inventory,
            MenuAction::Map,
        ] {
            again.act(action);
            assert_eq!(again.screen, Screen::FirstSkill, "{action:?}");
        }
        // Um toque dado junto com o golpe não escolhe nada.
        again.act(MenuAction::Confirm);
        assert_eq!(again.screen, Screen::FirstSkill);
        step(&mut again, GUARD);
        again.act(MenuAction::Confirm);
        assert_eq!(again.screen, Screen::FirstMod);
        // Fechar no meio não perde a escolha.
        assert!(again.save());
        let mut third = open(&dir);
        third.act(MenuAction::Confirm);
        step(&mut third, GUARD + 1);
        assert_eq!(third.screen, Screen::FirstSkill);
        third.act(MenuAction::Confirm);
        step(&mut third, GUARD);
        third.act(MenuAction::Confirm);
        assert_eq!(third.screen, Screen::Playing);
        step(&mut third, 1);
        assert_eq!(third.screen, Screen::NewMod, "o do covil vem em seguida");
        third.act(MenuAction::Back);
        assert_eq!(third.screen, Screen::NewMod);
        step(&mut third, GUARD);
        third.act(MenuAction::Confirm);
        assert_eq!(third.screen, Screen::Playing);
        step(&mut third, 60);
        assert_eq!(third.screen, Screen::Playing);

        let mut last = open(&dir);
        last.act(MenuAction::Confirm);
        step(&mut last, 60);
        assert_eq!(last.screen, Screen::Playing, "não volta duas vezes");
        assert_eq!(world(&mut last).player.loadout.mods.len(), 2);
    }

    #[test]
    fn the_new_modifier_comes_after_the_boss_gift() {
        let dir = folder("chefe");
        let mut app = started(&dir);
        world(&mut app).flags.bragar = true;
        step(&mut app, 1);
        assert!(matches!(app.screen, Screen::Boon(_)));
        app.act(MenuAction::Confirm);
        step(&mut app, 1);
        assert_eq!(app.screen, Screen::NewMod);
    }

    #[test]
    fn skills_change_only_where_allowed() {
        let dir = folder("onde");
        let mut app = started(&dir);
        let taught = SkillId::MilPontos;
        world(&mut app).player.loadout.taught.push(taught);
        // No meio da Floresta.
        world(&mut app).travel(Place::Forest, &mut Vec::new());
        assert!(!world(&mut app).may_train());
        for _ in 0..3 {
            app.act(MenuAction::Inventory);
        }
        let before = world(&mut app).player.loadout.clone();
        // Trocar a skill.
        app.act(MenuAction::Confirm);
        pick(&mut app, taught);
        app.act(MenuAction::Confirm);
        assert_eq!(world(&mut app).player.loadout, before);
        assert_eq!(app.book.note, WHERE);
        // Tirar o modificador.
        app.act(MenuAction::Back);
        app.act(MenuAction::Filter);
        app.act(MenuAction::Confirm);
        assert_eq!(world(&mut app).player.loadout, before);
        assert_eq!(app.book.note, WHERE);
        // Na vila vale.
        world(&mut app).travel(Place::Village, &mut Vec::new());
        app.act(MenuAction::Back);
        app.act(MenuAction::Confirm);
        pick(&mut app, taught);
        app.act(MenuAction::Confirm);
        assert_eq!(world(&mut app).player.loadout.slots[0], Some(taught));
        assert!(app.session.as_ref().unwrap().save_due);
    }

    /// Leva o cursor da lista até esta skill, só com as setas.
    fn pick(app: &mut App, skill: SkillId) {
        let order = order(world(app).player.class);
        for _ in 0..3 {
            for _ in 0..order.len() {
                let Panel::Skills(at) = app.book.panel else {
                    panic!("{:?}", app.book.panel)
                };
                if order[at] == skill {
                    return;
                }
                app.act(MenuAction::Right);
            }
            app.act(MenuAction::Down);
        }
        panic!("{skill:?} fora do alcance");
    }

    #[test]
    fn a_used_modifier_moves_after_asking() {
        let dir = folder("mover");
        let mut app = started(&dir);
        sample(world(&mut app));
        for _ in 0..3 {
            app.act(MenuAction::Inventory);
        }
        let brasa = |app: &mut App| {
            let fits = world(app).player.loadout.fits;
            fits.map(|f| f.effect == Some(ModId::Brasa))
        };
        assert_eq!(brasa(&mut app), [true, false, false]);
        // No segundo espaço, a Brasa está em outra skill.
        app.act(MenuAction::Down);
        app.act(MenuAction::Filter);
        go_to_mod(&mut app, ModId::Brasa);
        app.act(MenuAction::Confirm);
        assert_eq!(brasa(&mut app), [true, false, false], "primeiro pergunta");
        assert_eq!(app.book.moving, Some(ModId::Brasa));
        app.act(MenuAction::Back);
        assert_eq!((app.book.moving, brasa(&mut app)[0]), (None, true));
        app.act(MenuAction::Confirm);
        app.act(MenuAction::Confirm);
        assert_eq!(brasa(&mut app), [false, true, false]);
        // De novo: tira.
        app.act(MenuAction::Confirm);
        assert_eq!(brasa(&mut app), [false, false, false]);
    }

    fn go_to_mod(app: &mut App, id: ModId) {
        for _ in 0..ModId::ALL.len() {
            let Panel::Mods(at) = app.book.panel else {
                panic!("{:?}", app.book.panel)
            };
            if ModId::ALL[at] == id {
                return;
            }
            app.act(MenuAction::Down);
        }
        panic!("{id:?} fora do alcance");
    }

    #[test]
    fn missing_ones_say_where_to_find_them() {
        let dir = folder("faltam");
        let mut app = started(&dir);
        let data = app.data.clone();
        let w = world(&mut app);
        let from = |w: &World, skill| source(w, &data, skill);
        assert_eq!(
            from(w, SkillId::MilPontos),
            "Domine a arma Agulha (nível 5)."
        );
        assert_eq!(from(w, SkillId::Roda), "Chega no nível 4.");
        assert!(from(w, SkillId::Badalada).contains("depois de vencer Bragar"));
        let kunai = from(w, SkillId::Kunai);
        assert!(kunai.contains("Duas Irmãs") && kunai.contains("Forja"), "{kunai}");
        let tide = from(w, SkillId::MareRubra);
        assert!(
            tide.contains("Última Gota") && tide.contains("Haste Carmesim"),
            "{tide}"
        );
        assert!(next_mod(w).contains("Floresta"));
        w.flags.embers[0] = true;
        assert!(next_mod(w).contains("Bragar"));
        w.flags.bragar = true;
        assert!(from(w, SkillId::Badalada).contains("60"));
        assert!(!from(w, SkillId::Badalada).contains("depois de vencer"));
        assert_eq!(
            serves(&data, ModId::Pavio),
            "Serve em Roda, Badalada, Desafio, Machadada, Chuva de Flechas e Prisão de Gelo."
        );
    }

    #[test]
    fn the_damage_shown_is_the_one_the_blow_does() {
        // Com armas de tempos diferentes: a força segue o dano por segundo da que está na mão.
        for sword in SwordId::STARTERS {
            let dir = folder(&format!("dano-{sword:?}"));
            let mut app = started(&dir);
            let data = app.data.clone();
            let w = world(&mut app);
            assert_eq!(
                damage_of(w, &data, SkillId::Roda),
                None,
                "sem arma não há conta"
            );
            assert!(w.choose_starter(sword));
            // A arma sorteada pode trazer chance de crítico, que dobraria o golpe de vez em quando.
            let item = laminas_core::workshop::Item::Weapon(sword);
            let mut plain = w.roll_gear(item, laminas_core::loot::Rarity::Common);
            plain.affixes.clear();
            let id = plain.id;
            w.collect_gear(plain, &mut Vec::new());
            assert!(w.player.equip_gear(0, id));
            w.player.loadout.fits = Default::default();
            w.player.loadout.taught.push(SkillId::Roda);
            assert!(w.player.put_skill(0, Some(SkillId::Roda)));
            let shown = damage_of(w, &data, SkillId::Roda).unwrap();
            w.enemies.clear();
            w.player.mana = w.player.max_mana;
            w.spawn(
                laminas_core::data::EnemyKind::Skeleton,
                w.player.pos + laminas_core::math::vec2(18.0, 0.0),
            );
            let foe = w.enemies.last_mut().unwrap();
            (foe.posture, foe.hp, foe.state) = (
                100_000.0,
                100_000.0,
                laminas_core::enemy::EnemyState::Recover { left: 100_000 },
            );
            let mut latch = Latch::default();
            latch.read(Input {
                skills: [true, false, false],
                ..Input::default()
            });
            for _ in 0..90 {
                app.tick(&mut latch);
            }
            let hurt = 100_000.0 - world(&mut app).enemies.last().unwrap().hp;
            assert_eq!(hurt, shown as f32, "{sword:?}");
        }
    }

    #[test]
    fn the_damage_shown_counts_the_skill_and_type_stats() {
        use laminas_core::gear::{Affix, AffixKind, Family, Slot};
        use laminas_core::world::Event;
        // A Roda só leva o dano de skill; a Bola de Fogo leva também o de fogo.
        for (skill, class) in [(SkillId::Roda, ClassId::Ronin), (SkillId::BolaDeFogo, ClassId::Mage)] {
            let data = crate::load_data(&crate::root()).unwrap();
            let sword = class.starters()[0];
            let mut w = World::arena(data.clone(), class, sword, 1);
            w.player.facing = laminas_core::math::Dir8::Right;
            let item = laminas_core::workshop::Item::Weapon(sword);
            let mut plain = w.roll_gear(item, laminas_core::loot::Rarity::Common);
            plain.affixes.clear();
            let id = plain.id;
            w.collect_gear(plain, &mut Vec::new());
            assert!(w.player.equip_gear(0, id));
            let ring = laminas_core::workshop::Item::Wear(Slot::Ring, Family::Forge);
            let mut gear = w.roll_gear(ring, laminas_core::loot::Rarity::Legendary);
            gear.affixes = [(AffixKind::Skill, 220), (AffixKind::Fire, 280)]
                .map(|(kind, value)| Affix { kind, tier: 5, value })
                .into();
            (gear.effect, gear.ethereal) = (None, false);
            // O poder fixo do anel é crítico, que dobraria o golpe de vez em quando.
            let ring_id = gear.id;
            w.collect_gear(gear, &mut Vec::new());
            assert!(w.wear(ring_id) || w.player.wears(ring_id));
            w.player.loadout.fits = Default::default();
            w.player.loadout.taught.push(skill);
            assert!(w.player.put_skill(0, Some(skill)));
            let shown = damage_of(&w, &data, skill).unwrap();
            let mut hits = Vec::new();
            // O crítico é sorteado: basta o primeiro acerto sem ele.
            for _ in 0..20 {
                w.enemies.clear();
                w.waves.clear();
                w.player.mana = w.player.max_mana;
                w.spawn(
                    laminas_core::data::EnemyKind::Skeleton,
                    w.player.pos + laminas_core::math::vec2(18.0, 0.0),
                );
                let foe = w.enemies.last_mut().unwrap();
                (foe.posture, foe.hp, foe.state) = (
                    100_000.0,
                    100_000.0,
                    laminas_core::enemy::EnemyState::Recover { left: 100_000 },
                );
                let mut input = Input { skills: [true, false, false], ..Input::default() };
                for _ in 0..90 {
                    for event in w.step(&input) {
                        if let Event::Hit { amount, crit: false, .. } = event {
                            hits.push(amount);
                        }
                    }
                    input = Input::default();
                }
                if !hits.is_empty() {
                    break;
                }
            }
            assert_eq!(hits.first(), Some(&shown), "{skill:?}");
        }
    }

    #[test]
    fn the_grid_holds_every_skill_without_overlapping() {
        let tiles: Vec<Rect> = (0..SkillId::ALL.len()).map(tile_rect).collect();
        for (i, r) in tiles.iter().enumerate() {
            assert!(r.x >= 5.0 && r.right() <= 158.0 && r.bottom() <= 165.0, "{i}: {r:?}");
            assert!(!tiles[..i].iter().any(|other| r.overlaps(other)), "{i}: {r:?}");
        }
        // Cada par de classe fica junto, na mesma fila.
        for class in ClassId::ALL {
            let all = order(class);
            for pair in 0..ClassId::ALL.len() {
                assert_eq!(all[pair * 2].class(), all[pair * 2 + 1].class());
                assert_eq!(tiles[pair * 2].y, tiles[pair * 2 + 1].y);
            }
            assert_eq!(all[0].class(), Some(class));
        }
        for count in 1..=SkillId::ALL.len() {
            for n in 0..count {
                let (x, y) = serves_at(n, count);
                assert!(x + 8.0 <= 310.0 && y + 8.0 <= 163.0, "{n} de {count}");
            }
        }
    }

    #[test]
    fn every_label_fits() {
        let dir = folder("textos");
        let mut app = started(&dir);
        let data = app.data.clone();
        let font = crate::font::for_tests();
        let w = world(&mut app);
        assert!(w.choose_starter(SwordId::VentoRaso));
        // A ficha de cada skill, com cada par de modificadores que ela aceita.
        for skill in SkillId::ALL {
            let name = &data.skill(skill).name;
            assert!(font.width(name) <= SHEET_W - 18, "{name}");
            let forms = ModId::ALL.into_iter().filter(|m| m.fits(skill));
            let pairs: Vec<Vec<ModId>> = forms
                .clone()
                .flat_map(|a| {
                    forms
                        .clone()
                        .filter(move |b| a.kind() != b.kind())
                        .map(move |b| vec![a, b])
                })
                .chain([vec![]])
                .collect();
            for pair in pairs {
                // Só quem já se tem pode estar em um espaço, e portanto ter encaixes.
                let owned = [true, false];
                for known in owned.into_iter().filter(|&known| known || pair.is_empty()) {
                    let from = (!known).then(|| source(w, &data, skill));
                    let lines = skill_lines(&font, &data, skill, Some(999), &pair, from.as_deref());
                    assert!(
                        height(&lines) <= SHEET_BOTTOM,
                        "{skill:?} {pair:?}: {}",
                        height(&lines)
                    );
                }
            }
            for hint in [WHERE, ALLOWED] {
                assert!(
                    font.width("Skills") + 12 + font.width(hint) <= 308,
                    "{hint}"
                );
            }
        }
        for id in ModId::ALL {
            for state in mod_states(&data) {
                let lines = mod_lines(&font, &data, id, Some((&state, GOLD)));
                assert!(
                    height(&lines) <= SHEET_BOTTOM,
                    "{id:?} {state}: {}",
                    height(&lines)
                );
            }
            // As telas de escolha.
            let def = data.modifier(id);
            let lines =
                font.wrap(&def.gain, CHOICE_W).len() + font.wrap(&def.price, CHOICE_W).len();
            assert!(lines <= 3, "{id:?}: {lines}");
            assert!(font.width(&def.name) <= 56, "{}", def.name);
        }
        for class in ClassId::ALL {
            for skill in SkillId::of_class(class) {
                let def = data.skill(skill);
                assert!(font.wrap(&def.text, CARD_W).len() <= 3, "{}", def.text);
                assert!(font.width(&tags(def)) <= CARD_W, "{}", tags(def));
            }
        }
        for class in ClassId::ALL {
            let sub = sub_of(class, &data.class(class).name);
            assert!(font.width(&sub) <= 316, "{sub}");
        }
        for text in hints() {
            assert!(font.width(&text) <= 316, "{text}: {}", font.width(&text));
        }
    }
}
