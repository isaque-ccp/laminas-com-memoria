//! A árvore de passivas: uma roda de oito estilos, igual para todas as classes. A forma (onde cada
//! casa fica e a que se liga) é daqui, e é dela que sai o número de cada casa; o que cada uma dá vem
//! de `data/tree.ron`. Aqui também se pega e se devolve casa.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::data::ClassId;
use crate::gear::AffixKind;
use crate::loot::LootDef;
use crate::player::Player;
use crate::world::World;

/// As casas da roda, contando os oito portões.
pub const NODES: usize = 188;
const STYLES: u8 = 8;
/// Onde começa cada trecho da numeração: portões (0), anel, caminhos, fronteiras e os pilares delas.
const RING: u8 = 8;
const PATHS: u8 = 24;
const PATH_HOUSES: u8 = 17;
const BORDERS: u8 = 160;
const BORDER_PILLARS: u8 = 184;

/// Devolver uma casa custa isto, do nível seguinte ao `FREE_RETURNS_UNTIL` em diante.
pub const RETURN_PRICE: u32 = 5;
pub const FREE_RETURNS_UNTIL: u32 = 10;

/// O que os robôs e o treino procuram quando gastam pontos sozinhos, o primeiro valendo mais.
pub const ATTACK_FIRST: [AffixKind; 5] = [
    AffixKind::Edge,
    AffixKind::Skill,
    AffixKind::Haste,
    AffixKind::Keen,
    AffixKind::Cruel,
];
pub const LIFE_FIRST: [AffixKind; 5] = [
    AffixKind::Life,
    AffixKind::Guard,
    AffixKind::Mend,
    AffixKind::LifeHit,
    AffixKind::Thirst,
];

/// A roda em números: o raio dos portões, o passo de uma casa à seguinte, e os ângulos, em graus, dos
/// caminhos dos lados e das três casas de fronteira.
const GATE_RADIUS: f32 = 64.0;
const STEP: f32 = 18.0;
const SIDE_DEG: f32 = 11.0;
const BORDER_DEG: [f32; 3] = [18.5, 22.5, 26.5];
const BORDER_STEPS: [f32; 3] = [3.0, 4.0, 3.0];

/// O número de uma casa. Sai da forma da roda, e não da ordem do arquivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub u8);

/// Os três caminhos que saem de um portão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    Left,
    Middle,
    Right,
}

impl Lane {
    pub const ALL: [Lane; 3] = [Lane::Left, Lane::Middle, Lane::Right];

    /// Quantas casas o caminho tem.
    #[allow(clippy::len_without_is_empty)]
    pub const fn len(self) -> u8 {
        match self {
            Lane::Middle => 7,
            Lane::Left | Lane::Right => 5,
        }
    }

    const fn start(self) -> u8 {
        match self {
            Lane::Left => 0,
            Lane::Middle => 5,
            Lane::Right => 12,
        }
    }

    /// O que há em cada casa do caminho, a partir do portão.
    fn kind(self, at: u8) -> NodeKind {
        match (self, at) {
            (Lane::Middle, 6) => NodeKind::Pillar,
            (Lane::Middle, 2 | 5) | (Lane::Left | Lane::Right, 2 | 4) => NodeKind::Notable,
            _ => NodeKind::Small,
        }
    }
}

impl NodeId {
    /// O portão de um estilo, de 0 (Crítico) a 7 (Sangue).
    pub const fn gate(style: u8) -> NodeId {
        NodeId(style)
    }

    /// As duas casas do anel entre o portão deste estilo e o seguinte: 0 é a mais perto dele.
    pub const fn ring(style: u8, at: u8) -> NodeId {
        NodeId(RING + 2 * style + at)
    }

    /// Uma casa de um caminho: 0 é a ligada ao portão.
    pub const fn lane(style: u8, lane: Lane, at: u8) -> NodeId {
        NodeId(PATHS + PATH_HOUSES * style + lane.start() + at)
    }

    /// Uma das três casas da fronteira entre este estilo e o seguinte: 1 é a notável.
    pub const fn border(style: u8, at: u8) -> NodeId {
        NodeId(BORDERS + 3 * style + at)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Gate,
    Small,
    Notable,
    Pillar,
}

/// As casas que mudam uma regra e cobram um preço.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
pub enum Pillar {
    AllOrNothing,
    WindStep,
    Plague,
    BurningHeart,
    BloodMagic,
    Rampart,
    SureBlow,
    RedPact,
    PhantomBlade,
    Fever,
    MindOverFlesh,
    PainIsPower,
}

impl Pillar {
    pub const ALL: [Pillar; 12] = [
        Pillar::AllOrNothing,
        Pillar::WindStep,
        Pillar::Plague,
        Pillar::BurningHeart,
        Pillar::BloodMagic,
        Pillar::Rampart,
        Pillar::SureBlow,
        Pillar::RedPact,
        Pillar::PhantomBlade,
        Pillar::Fever,
        Pillar::MindOverFlesh,
        Pillar::PainIsPower,
    ];
}

#[derive(Clone, Debug)]
pub struct Node {
    pub id: NodeId,
    pub kind: NodeKind,
    /// De que estilo é a casa, para a cor. No anel e nas fronteiras, o do portão mais perto.
    pub style: u8,
    /// Onde fica, com o centro da roda em (0, 0) e o y para baixo.
    pub pos: (f32, f32),
    pub name: String,
    pub text: String,
    /// Na medida da `Sheet`: 0,04 é 4%, e mana e fôlego são pontos.
    pub stats: Vec<(AffixKind, f32)>,
    pub pillar: Option<Pillar>,
}

#[derive(Clone, Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub links: Vec<(NodeId, NodeId)>,
    /// As vizinhas de cada casa, em ordem de número.
    near: Vec<Vec<NodeId>>,
    /// A medida da casa pequena de cada status e a frase que a descreve.
    small: [f32; 30],
    says: Vec<String>,
}

/// Por que uma casa não pôde ser pega ou devolvida.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeRefusal {
    /// Não existe.
    Unknown,
    /// Já foi pega, ou é o portão da classe.
    Taken,
    /// Faltam pontos: o caminho custa isto.
    Points(u32),
    NotTaken,
    /// O portão da classe não se devolve.
    Gate,
    /// Outra casa ficaria solta.
    Strands,
    /// Faltam fragmentos: custa isto.
    Fragments(u32),
}

/// O portão de cada classe. O do Veneno ainda não é de ninguém.
const fn gate_of(class: ClassId) -> NodeId {
    NodeId::gate(match class {
        ClassId::Ronin => 0,
        ClassId::Assassin => 1,
        ClassId::Mage => 3,
        ClassId::Monk => 4,
        ClassId::Knight => 5,
        ClassId::Berserker => 6,
        ClassId::Archer => 7,
    })
}

impl Tree {
    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[usize::from(id.0)]
    }

    /// As casas ligadas a esta. Nenhuma, se ela não existe.
    pub fn next_to(&self, id: NodeId) -> &[NodeId] {
        self.near.get(usize::from(id.0)).map_or(&[], Vec::as_slice)
    }

    pub fn gate_of(&self, class: ClassId) -> NodeId {
        gate_of(class)
    }

    /// A casa de um pilar.
    pub fn pillar_node(&self, pillar: Pillar) -> NodeId {
        let mut nodes = self.nodes.iter();
        let found = nodes.find(|n| n.pillar == Some(pillar));
        found.expect("a árvore tem os doze pilares").id
    }

    /// Quanto uma casa pequena dá deste status.
    pub fn small(&self, kind: AffixKind) -> f32 {
        self.small[kind as usize]
    }

    /// Uma parcela de status escrita por extenso, como "+4% de dano".
    pub fn says(&self, kind: AffixKind, amount: f32) -> String {
        let value = written(kind, amount);
        self.says[kind as usize].replace("{}", &value)
    }

    /// Se todas as casas de `taken` se ligam ao portão da classe passando só por elas. `taken` não
    /// repete casa nem traz o portão.
    pub(crate) fn joined(&self, class: ClassId, taken: &[NodeId]) -> bool {
        let gate = gate_of(class);
        let mut seen = [false; NODES];
        seen[usize::from(gate.0)] = true;
        let mut queue = VecDeque::from([gate]);
        let mut reached = 0;
        while let Some(at) = queue.pop_front() {
            for &next in self.next_to(at) {
                if !seen[usize::from(next.0)] && taken.contains(&next) {
                    seen[usize::from(next.0)] = true;
                    reached += 1;
                    queue.push_back(next);
                }
            }
        }
        reached == taken.len()
    }

    /// Os caminhos mais curtos a partir do que o jogador já tem: para cada casa que ele não tem, a
    /// anterior no caminho.
    fn ways(&self, player: &Player) -> [Option<NodeId>; NODES] {
        let mut from = [None; NODES];
        let held = std::iter::once(gate_of(player.class)).chain(player.tree.iter().copied());
        let mut queue: VecDeque<NodeId> = held.collect();
        while let Some(at) = queue.pop_front() {
            for &next in self.next_to(at) {
                let slot = &mut from[usize::from(next.0)];
                if slot.is_none() && !player.taken(next) {
                    *slot = Some(at);
                    queue.push_back(next);
                }
            }
        }
        from
    }
}

/// O caminho até `id`, na ordem em que as casas seriam pegas. `None` se ela já é do jogador.
fn way(from: &[Option<NodeId>; NODES], id: NodeId) -> Option<Vec<NodeId>> {
    let mut at = id;
    let mut path = Vec::new();
    while let Some(&Some(before)) = from.get(usize::from(at.0)) {
        path.push(at);
        at = before;
    }
    path.reverse();
    (!path.is_empty()).then_some(path)
}

/// O número como o jogo o escreve: "1,5%", "4%" ou "5".
fn written(kind: AffixKind, amount: f32) -> String {
    let (scale, sign) = if kind.flat() { (10.0, "") } else { (1000.0, "%") };
    let tenths = (amount * scale).round() as i32;
    if tenths % 10 == 0 {
        format!("{}{sign}", tenths / 10)
    } else {
        format!("{},{}{sign}", tenths / 10, (tenths % 10).abs())
    }
}

impl Player {
    /// Se a casa é do jogador. O portão da classe é desde o começo.
    pub fn taken(&self, id: NodeId) -> bool {
        id == gate_of(self.class) || self.tree.binary_search(&id).is_ok()
    }

    /// As casas pegas com pontos, em ordem de número.
    pub fn tree_nodes(&self) -> &[NodeId] {
        &self.tree
    }

    /// Se o pilar está valendo.
    pub fn pillar(&self, pillar: Pillar) -> bool {
        self.bonus.pillar(pillar)
    }
}

impl World {
    /// O caminho mais curto até a casa, na ordem em que se pega: o tamanho é o custo em pontos.
    /// `None` se ela já é do jogador ou não existe.
    pub fn path_to(&self, id: NodeId) -> Option<Vec<NodeId>> {
        way(&self.data.tree.ways(&self.player), id)
    }

    /// Pega a casa e o caminho todo até ela, ou nada. Devolve quantos pontos custou. Nada cura nem
    /// enche.
    pub fn take_node(&mut self, id: NodeId) -> Result<usize, TreeRefusal> {
        if usize::from(id.0) >= NODES {
            return Err(TreeRefusal::Unknown);
        }
        let path = self.path_to(id).ok_or(TreeRefusal::Taken)?;
        let cost = path.len() as u32;
        if cost > self.player.points {
            return Err(TreeRefusal::Points(cost));
        }
        self.player.points -= cost;
        let taken = path.len();
        self.player.tree.extend(path);
        self.player.tree.sort_unstable();
        self.player.dress(&self.data);
        Ok(taken)
    }

    /// Quanto custa devolver uma casa agora.
    pub fn return_price(&self) -> u32 {
        if self.player.level <= FREE_RETURNS_UNTIL {
            0
        } else {
            RETURN_PRICE
        }
    }

    /// Se a casa pode ser devolvida, e por quantos fragmentos.
    pub fn can_return(&self, id: NodeId) -> Result<u32, TreeRefusal> {
        let p = &self.player;
        if usize::from(id.0) >= NODES {
            return Err(TreeRefusal::Unknown);
        }
        if id == gate_of(p.class) {
            return Err(TreeRefusal::Gate);
        }
        if !p.taken(id) {
            return Err(TreeRefusal::NotTaken);
        }
        let rest: Vec<NodeId> = p.tree.iter().copied().filter(|&n| n != id).collect();
        if !self.data.tree.joined(p.class, &rest) {
            return Err(TreeRefusal::Strands);
        }
        let price = self.return_price();
        if price > p.workshop.fragments {
            return Err(TreeRefusal::Fragments(price));
        }
        Ok(price)
    }

    /// Devolve uma casa e o ponto dela. Devolve quanto custou.
    pub fn return_node(&mut self, id: NodeId) -> Result<u32, TreeRefusal> {
        let price = self.can_return(id)?;
        self.player.workshop.fragments -= price;
        self.player.tree.retain(|&n| n != id);
        self.player.points += 1;
        self.player.dress(&self.data);
        Ok(price)
    }

    /// A soma do que custa devolver cada casa pega.
    pub fn return_all_price(&self) -> u32 {
        self.return_price() * self.player.tree.len() as u32
    }

    /// Devolve todas as casas de uma vez, ou nenhuma. Devolve quanto custou.
    pub fn return_all(&mut self) -> Result<u32, TreeRefusal> {
        let price = self.return_all_price();
        if price > self.player.workshop.fragments {
            return Err(TreeRefusal::Fragments(price));
        }
        self.player.workshop.fragments -= price;
        self.player.points += self.player.tree.len() as u32;
        self.player.tree.clear();
        self.player.dress(&self.data);
        Ok(price)
    }

    /// Gasta um ponto no rumo do que mais rende, entre os status pedidos, por ponto de caminho: os
    /// primeiros da lista valem mais. É como o treino e os robôs de teste distribuem os pontos.
    /// Devolve `false` se não houver ponto ou casa.
    pub fn grow_towards(&mut self, wanted: &[AffixKind]) -> bool {
        if self.player.points == 0 {
            return false;
        }
        let tree = &self.data.tree;
        let worth = |id: &NodeId| -> f32 {
            let stats = tree.node(*id).stats.iter();
            let wanted = stats.filter_map(|&(kind, amount)| {
                let at = wanted.iter().position(|&w| w == kind)?;
                Some((wanted.len() - at) as f32 * amount / tree.small(kind))
            });
            wanted.sum()
        };
        let from = tree.ways(&self.player);
        let mut best: Option<(f32, usize, NodeId)> = None;
        for id in (0..NODES as u8).map(NodeId) {
            let Some(path) = way(&from, id) else { continue };
            let gain = path.iter().map(worth).sum::<f32>() / path.len() as f32;
            let better = best.is_none_or(|(most, steps, _)| {
                gain > most || (gain == most && path.len() < steps)
            });
            if better {
                best = Some((gain, path.len(), path[0]));
            }
        }
        best.is_some_and(|(.., first)| self.take_node(first).is_ok())
    }
}

#[derive(Deserialize)]
struct TreeFile {
    stats: Vec<StatLine>,
    styles: Vec<StyleFile>,
    borders: Vec<BorderFile>,
    pillars: Vec<PillarFile>,
}

#[derive(Deserialize)]
struct StatLine {
    kind: AffixKind,
    small: f32,
    says: String,
}

#[derive(Deserialize)]
struct StyleFile {
    name: String,
    text: String,
    ring: (AffixKind, AffixKind),
    left: Vec<Entry>,
    middle: Vec<Entry>,
    right: Vec<Entry>,
}

#[derive(Deserialize)]
struct BorderFile {
    nodes: Vec<Entry>,
    pillar: Option<Pillar>,
}

#[derive(Deserialize)]
struct PillarFile {
    pillar: Pillar,
    name: String,
    text: String,
}

/// Uma casa como se escreve nos dados.
#[derive(Deserialize)]
enum Entry {
    Small(AffixKind),
    Notable(String, Vec<(AffixKind, f32)>),
    Pillar(Pillar),
}

/// A posição a `steps` passos dos portões, no ângulo `deg` contado do alto, no sentido do relógio.
fn polar(steps: f32, deg: f32) -> (f32, f32) {
    let radius = GATE_RADIUS + STEP * steps;
    let angle = (deg - 90.0).to_radians();
    (radius * angle.cos(), radius * angle.sin())
}

/// Monta a roda casa por casa, na ordem da numeração.
struct Builder<'a> {
    tree: Tree,
    file: &'a TreeFile,
    loot: &'a LootDef,
}

impl Builder<'_> {
    fn push(&mut self, style: u8, pos: (f32, f32), node: (NodeKind, String, String)) -> NodeId {
        let id = NodeId(self.tree.nodes.len() as u8);
        let (kind, name, text) = node;
        self.tree.nodes.push(Node {
            id,
            kind,
            style,
            pos,
            name,
            text,
            stats: Vec::new(),
            pillar: None,
        });
        id
    }

    fn small(&mut self, style: u8, pos: (f32, f32), stat: AffixKind) {
        let amount = self.tree.small(stat);
        let name = self.loot.affixes[stat as usize].name.clone();
        let text = self.tree.says(stat, amount);
        let id = self.push(style, pos, (NodeKind::Small, name, text));
        self.tree.nodes[usize::from(id.0)].stats = vec![(stat, amount)];
    }

    fn pillar(&mut self, style: u8, pos: (f32, f32), pillar: Pillar) -> Result<(), String> {
        let found = self.file.pillars.iter().find(|p| p.pillar == pillar);
        let def = found.ok_or_else(|| format!("tree.ron: falta o pilar {pillar:?}"))?;
        let node = (NodeKind::Pillar, def.name.clone(), def.text.clone());
        let id = self.push(style, pos, node);
        self.tree.nodes[usize::from(id.0)].pillar = Some(pillar);
        Ok(())
    }

    /// Uma casa escrita nos dados, que precisa ser do tipo que a forma pede naquele lugar.
    fn entry(
        &mut self,
        style: u8,
        pos: (f32, f32),
        kind: NodeKind,
        entry: &Entry,
    ) -> Result<(), String> {
        match (kind, entry) {
            (NodeKind::Small, &Entry::Small(stat)) => self.small(style, pos, stat),
            (NodeKind::Pillar, &Entry::Pillar(pillar)) => self.pillar(style, pos, pillar)?,
            (NodeKind::Notable, Entry::Notable(name, stats)) => {
                let stats: Vec<(AffixKind, f32)> = stats
                    .iter()
                    .map(|&(k, v)| (k, if k.flat() { v } else { v / 100.0 }))
                    .collect();
                let lines: Vec<String> =
                    stats.iter().map(|&(k, v)| self.tree.says(k, v)).collect();
                let node = (NodeKind::Notable, name.clone(), lines.join("\n"));
                let id = self.push(style, pos, node);
                self.tree.nodes[usize::from(id.0)].stats = stats;
            }
            _ => return Err(format!("tree.ron: estilo {style} com casa fora do lugar")),
        }
        Ok(())
    }

    fn link(&mut self, a: NodeId, b: NodeId) {
        self.tree.links.push((a, b));
        self.tree.near[usize::from(a.0)].push(b);
        self.tree.near[usize::from(b.0)].push(a);
    }
}

/// Lê `tree.ron` e monta a roda.
pub(crate) fn parse(text: &str, loot: &LootDef) -> Result<Tree, String> {
    let file: TreeFile = ron::from_str(text).map_err(|e| format!("tree.ron: {e}"))?;
    let rule = |ok: bool, why: &str| if ok { Ok(()) } else { Err(format!("tree.ron: {why}")) };
    rule(
        file.styles.len() == usize::from(STYLES) && file.borders.len() == usize::from(STYLES),
        "são oito estilos e oito fronteiras",
    )?;
    rule(file.pillars.len() == Pillar::ALL.len(), "são doze pilares")?;
    let mut tree = Tree {
        nodes: Vec::with_capacity(NODES),
        links: Vec::new(),
        near: vec![Vec::new(); NODES],
        small: [0.0; 30],
        says: vec![String::new(); 30],
    };
    rule(file.stats.len() == AffixKind::ALL.len(), "falta a medida de um status")?;
    for line in &file.stats {
        let at = line.kind as usize;
        rule(tree.says[at].is_empty(), "status com duas medidas")?;
        rule(line.small > 0.0 && line.says.contains("{}"), "medida ou frase inválida")?;
        tree.small[at] = if line.kind.flat() {
            line.small
        } else {
            line.small / 100.0
        };
        tree.says[at] = line.says.clone();
    }
    let mut b = Builder {
        tree,
        file: &file,
        loot,
    };
    let turn = |style: u8| 360.0 / f32::from(STYLES) * f32::from(style);

    for (style, def) in (0..).zip(&file.styles) {
        let node = (NodeKind::Gate, def.name.clone(), def.text.clone());
        b.push(style, polar(0.0, turn(style)), node);
    }
    for (style, def) in (0..).zip(&file.styles) {
        for (at, stat) in [def.ring.0, def.ring.1].into_iter().enumerate() {
            let near = (style + at as u8) % STYLES;
            let deg = turn(style) + 15.0 * (at + 1) as f32;
            b.small(near, polar(0.0, deg), stat);
        }
    }
    for (style, def) in (0..).zip(&file.styles) {
        for (lane, entries) in Lane::ALL.into_iter().zip([&def.left, &def.middle, &def.right]) {
            rule(entries.len() == usize::from(lane.len()), "caminho do tamanho errado")?;
            let aside = match lane {
                Lane::Left => -SIDE_DEG,
                Lane::Middle => 0.0,
                Lane::Right => SIDE_DEG,
            };
            for (at, entry) in (0..).zip(entries) {
                let pos = polar(f32::from(at) + 1.0, turn(style) + aside);
                b.entry(style, pos, lane.kind(at), entry)?;
            }
        }
    }
    for (style, def) in (0..).zip(&file.borders) {
        rule(def.nodes.len() == 3, "fronteira do tamanho errado")?;
        for (at, entry) in def.nodes.iter().enumerate() {
            let kind = if at == 1 {
                NodeKind::Notable
            } else {
                NodeKind::Small
            };
            // A terceira casa já é do estilo seguinte.
            let near = (style + u8::from(at == 2)) % STYLES;
            let pos = polar(BORDER_STEPS[at], turn(style) + BORDER_DEG[at]);
            b.entry(near, pos, kind, entry)?;
        }
    }
    for (style, def) in (0..).zip(&file.borders) {
        // Uma fronteira sim, uma não: assim o número de cada pilar não muda com os dados.
        rule(def.pillar.is_some() == (style % 2 == 0), "pilar de fronteira fora do lugar")?;
        if let Some(pillar) = def.pillar {
            // Meia casa além do fim dos caminhos dos lados.
            b.pillar(style, polar(5.45, turn(style) + BORDER_DEG[1]), pillar)?;
        }
    }
    rule(b.tree.nodes.len() == NODES, "número de casas errado")?;
    for pillar in Pillar::ALL {
        let times = b.tree.nodes.iter().filter(|n| n.pillar == Some(pillar));
        rule(times.count() == 1, "cada pilar aparece uma vez")?;
    }

    for style in 0..STYLES {
        let next = (style + 1) % STYLES;
        let (one, two) = (NodeId::ring(style, 0), NodeId::ring(style, 1));
        b.link(NodeId::gate(style), one);
        b.link(one, two);
        b.link(two, NodeId::gate(next));
        for lane in Lane::ALL {
            b.link(NodeId::gate(style), NodeId::lane(style, lane, 0));
            for at in 1..lane.len() {
                b.link(NodeId::lane(style, lane, at - 1), NodeId::lane(style, lane, at));
            }
        }
        // O arco de fora: o fim dos lados se liga à quinta casa do meio.
        for side in [Lane::Left, Lane::Right] {
            let fifth = NodeId::lane(style, Lane::Middle, 4);
            b.link(NodeId::lane(style, side, side.len() - 1), fifth);
        }
        let [first, middle, last] = [0, 1, 2].map(|at| NodeId::border(style, at));
        b.link(NodeId::lane(style, Lane::Right, 1), first);
        b.link(first, middle);
        b.link(middle, last);
        b.link(last, NodeId::lane(next, Lane::Left, 1));
        if style % 2 == 0 {
            b.link(middle, NodeId(BORDER_PILLARS + style / 2));
        }
    }
    for near in &mut b.tree.near {
        near.sort_unstable();
    }
    Ok(b.tree)
}
