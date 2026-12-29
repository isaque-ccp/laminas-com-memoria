//! A árvore de passivas: uma constelação de sete regiões ligadas por duas rodovias (anel interno e
//! estrada externa), clusters temáticos variados (rodas, garfos, losangos e arcos), casas de
//! categorias de skills e doze pilares nas bordas. A forma (posições e ligações) é daqui; o
//! conteúdo de cada casa vem de `data/tree.ron`.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::data::ClassId;
use crate::gear::AffixKind;
use crate::loot::LootDef;
use crate::player::Player;
use crate::skill::Tag;
use crate::world::World;

/// As casas da constelação, contando os sete portões das classes.
pub const NODES: usize = 215;
pub const STYLES: u8 = 7;

/// Início de cada trecho na numeração estável:
/// 0..7 portões, 7..21 anel interno, 21..49 saídas e encruzilhadas de setor, 49..77 estrada externa
/// e fronteiras, 77..126 clusters principais, 126..161 clusters híbridos de fronteira, 161..182
/// ramos de categoria de skill, 182..203 ramos secundários, 203..215 os 12 pilares.
const RING: u8 = 7;
const STARTERS: u8 = 21;
const HIGHWAYS: u8 = 49;
const MAIN_CLUSTERS: u8 = 77;
const BORDER_CLUSTERS: u8 = 126;
const CATEGORY_ARCS: u8 = 161;
const SHOULDER_ARCS: u8 = 182;
const BORDER_PILLARS: u8 = 203;
const SECTOR_PILLARS: u8 = 210;
const PLAGUE_PILLAR: u8 = 214;

/// Setores que recebem um pilar na ponta do cluster principal (além dos 7 pilares de fronteira e
/// da Praga no ramo de veneno do Assassino).
pub const PILLAR_SECTORS: [u8; 4] = [1, 2, 3, 5];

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

const STEP_DEG: f32 = 360.0 / 7.0;

/// O número de uma casa. Sai da forma da árvore, e não da ordem do arquivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeId(pub u8);

impl NodeId {
    /// O portão de uma região, de 0 (Crítico / Ronin) a 6 (Caça / Arqueiro).
    pub const fn gate(style: u8) -> NodeId {
        NodeId(style)
    }

    /// As duas casas do anel interno entre o portão `style` e o seguinte.
    pub const fn ring(style: u8, at: u8) -> NodeId {
        NodeId(RING + 2 * style + at)
    }

    /// Saída ofensiva (0), saída vital (1), notável inicial (2) e encruzilhada do setor (3).
    pub const fn starter_part(style: u8, at: u8) -> NodeId {
        NodeId(STARTERS + 4 * style + at)
    }

    pub const fn arm_off(style: u8) -> NodeId {
        Self::starter_part(style, 0)
    }

    pub const fn arm_vit(style: u8) -> NodeId {
        Self::starter_part(style, 1)
    }

    pub const fn starter_notable(style: u8) -> NodeId {
        Self::starter_part(style, 2)
    }

    pub const fn hub(style: u8) -> NodeId {
        Self::starter_part(style, 3)
    }

    /// Estrada externa (0 e 1), notável de bolso intermediária (2) e encruzilhada de fronteira (3).
    pub const fn highway_part(style: u8, at: u8) -> NodeId {
        NodeId(HIGHWAYS + 4 * style + at)
    }

    pub const fn highway(style: u8, at: u8) -> NodeId {
        Self::highway_part(style, at)
    }

    pub const fn mid_notable(style: u8) -> NodeId {
        Self::highway_part(style, 2)
    }

    pub const fn border_hub(style: u8) -> NodeId {
        Self::highway_part(style, 3)
    }

    /// Uma das 7 casas do cluster principal de um setor.
    pub const fn main_cluster(style: u8, at: u8) -> NodeId {
        NodeId(MAIN_CLUSTERS + 7 * style + at)
    }

    /// Uma das 5 casas do cluster híbrido de fronteira entre `style` e o próximo setor.
    pub const fn border_cluster(style: u8, at: u8) -> NodeId {
        NodeId(BORDER_CLUSTERS + 5 * style + at)
    }

    /// Uma das 3 casas do ramo de categoria de skill de um setor.
    pub const fn category_arc(style: u8, at: u8) -> NodeId {
        NodeId(CATEGORY_ARCS + 3 * style + at)
    }

    /// Uma das 3 casas do ramo secundário (vitalidade/utilidade) ligado à estrada `style`.
    pub const fn shoulder_arc(style: u8, at: u8) -> NodeId {
        NodeId(SHOULDER_ARCS + 3 * style + at)
    }

    /// Um dos 7 pilares de fronteira (0..7).
    pub const fn border_pillar(style: u8) -> NodeId {
        NodeId(BORDER_PILLARS + style)
    }

    /// Um dos 4 pilares de ponta de setor (`PILLAR_SECTORS`).
    pub const fn sector_pillar(slot: u8) -> NodeId {
        NodeId(SECTOR_PILLARS + slot)
    }

    /// O pilar Praga, na ponta do ramo de veneno do Assassino.
    pub const fn plague_pillar() -> NodeId {
        NodeId(PLAGUE_PILLAR)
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
    /// De que região é a casa, para a cor (0..7).
    pub style: u8,
    /// Onde fica, com o centro da roda em (0, 0) e o y para baixo.
    pub pos: (f32, f32),
    pub name: String,
    pub text: String,
    /// Na medida da `Sheet`: 0,04 é 4%, e mana e fôlego são pontos.
    pub stats: Vec<(AffixKind, f32)>,
    /// Bônus de dano para skills com esta categoria (`Tag`): 0,08 é +8%.
    pub tags: Vec<(Tag, f32)>,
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
    /// Medida da casa pequena de categoria de skill e textos de cada categoria.
    tag_small: f32,
    tag_names: Vec<String>,
    tag_says: Vec<String>,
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

/// O portão de cada classe no sentido horário, de modo que cada classe fique entre suas duas
/// vizinhas mais afins:
/// 0 Ronin (Crítico) - 1 Assassino (Sombra) - 2 Mago (Fogo) - 3 Monge (Fluxo)
/// - 4 Cavaleiro (Defesa) - 5 Berserker (Fúria) - 6 Arqueiro (Caça).
const fn gate_of(class: ClassId) -> NodeId {
    NodeId::gate(match class {
        ClassId::Ronin => 0,
        ClassId::Assassin => 1,
        ClassId::Mage => 2,
        ClassId::Monk => 3,
        ClassId::Knight => 4,
        ClassId::Berserker => 5,
        ClassId::Archer => 6,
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

    /// Quanto uma casa pequena de categoria de skill dá.
    pub fn tag_small(&self) -> f32 {
        self.tag_small
    }

    /// Nome curto em português de uma categoria de skill (para cabeçalhos e realce).
    pub fn tag_name(&self, tag: Tag) -> &str {
        &self.tag_names[tag as usize]
    }

    /// Uma parcela de status escrita por extenso, como "+4% de dano".
    pub fn says(&self, kind: AffixKind, amount: f32) -> String {
        let value = written(kind, amount);
        self.says[kind as usize].replace("{}", &value)
    }

    /// Uma parcela de categoria escrita por extenso, como "+8% de dano de Emboscada".
    pub fn tag_says(&self, tag: Tag, amount: f32) -> String {
        let value = written_pct(amount);
        self.tag_says[tag as usize].replace("{}", &value)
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

fn written_pct(amount: f32) -> String {
    let tenths = (amount * 1000.0).round() as i32;
    if tenths % 10 == 0 {
        format!("{}%", tenths / 10)
    } else {
        format!("{},{}%", tenths / 10, (tenths % 10).abs())
    }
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
    tag_small: f32,
    tags: Vec<TagLine>,
    sectors: Vec<SectorFile>,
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
struct TagLine {
    tag: Tag,
    name: String,
    says: String,
}

#[derive(Deserialize)]
struct SectorFile {
    name: String,
    text: String,
    ring: (AffixKind, AffixKind),
    arm_off: AffixKind,
    arm_vit: AffixKind,
    starter: Entry,
    hub: AffixKind,
    main: Vec<Entry>,
    category: Vec<Entry>,
    pillar: Option<Pillar>,
}

#[derive(Deserialize)]
struct BorderFile {
    highway: (AffixKind, AffixKind),
    mid: Entry,
    hub: AffixKind,
    cluster: Vec<Entry>,
    shoulder: Vec<Entry>,
    pillar: Pillar,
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
    TagSmall(Tag),
    Notable(String, Vec<(AffixKind, f32)>),
    TagNotable(String, Vec<(AffixKind, f32)>, Vec<(Tag, f32)>),
}

/// Posição em coordenadas polares: raio `r`, ângulo `deg` contado do alto no sentido horário.
fn polar(r: f32, deg: f32) -> (f32, f32) {
    let angle = (deg - 90.0).to_radians();
    (r * angle.cos(), r * angle.sin())
}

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
            tags: Vec::new(),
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

    fn tag_small(&mut self, style: u8, pos: (f32, f32), tag: Tag) {
        let amount = self.tree.tag_small;
        let name = format!("Skills: {}", self.tree.tag_name(tag));
        let text = self.tree.tag_says(tag, amount);
        let id = self.push(style, pos, (NodeKind::Small, name, text));
        self.tree.nodes[usize::from(id.0)].tags = vec![(tag, amount)];
    }

    fn pillar(&mut self, style: u8, pos: (f32, f32), pillar: Pillar) -> Result<(), String> {
        let found = self.file.pillars.iter().find(|p| p.pillar == pillar);
        let def = found.ok_or_else(|| format!("tree.ron: falta o pilar {pillar:?}"))?;
        let node = (NodeKind::Pillar, def.name.clone(), def.text.clone());
        let id = self.push(style, pos, node);
        self.tree.nodes[usize::from(id.0)].pillar = Some(pillar);
        Ok(())
    }

    fn entry(
        &mut self,
        style: u8,
        pos: (f32, f32),
        kind: NodeKind,
        entry: &Entry,
    ) -> Result<(), String> {
        match (kind, entry) {
            (NodeKind::Small, &Entry::Small(stat)) => self.small(style, pos, stat),
            (NodeKind::Small, &Entry::TagSmall(tag)) => self.tag_small(style, pos, tag),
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
            (NodeKind::Notable, Entry::TagNotable(name, stats, tags)) => {
                let stats: Vec<(AffixKind, f32)> = stats
                    .iter()
                    .map(|&(k, v)| (k, if k.flat() { v } else { v / 100.0 }))
                    .collect();
                let tags: Vec<(Tag, f32)> = tags.iter().map(|&(t, v)| (t, v / 100.0)).collect();
                let mut lines: Vec<String> =
                    tags.iter().map(|&(t, v)| self.tree.tag_says(t, v)).collect();
                lines.extend(stats.iter().map(|&(k, v)| self.tree.says(k, v)));
                let node = (NodeKind::Notable, name.clone(), lines.join("\n"));
                let id = self.push(style, pos, node);
                self.tree.nodes[usize::from(id.0)].stats = stats;
                self.tree.nodes[usize::from(id.0)].tags = tags;
            }
            _ => return Err(format!("tree.ron: setor {style} com casa fora do lugar")),
        }
        Ok(())
    }

    fn link(&mut self, a: NodeId, b: NodeId) {
        self.tree.links.push((a, b));
        self.tree.near[usize::from(a.0)].push(b);
        self.tree.near[usize::from(b.0)].push(a);
    }
}

/// Lê `tree.ron` e monta a constelação.
pub(crate) fn parse(text: &str, loot: &LootDef) -> Result<Tree, String> {
    let file: TreeFile = ron::from_str(text).map_err(|e| format!("tree.ron: {e}"))?;
    let rule = |ok: bool, why: &str| if ok { Ok(()) } else { Err(format!("tree.ron: {why}")) };
    rule(
        file.sectors.len() == usize::from(STYLES) && file.borders.len() == usize::from(STYLES),
        "são sete setores e sete fronteiras",
    )?;
    rule(file.pillars.len() == Pillar::ALL.len(), "são doze pilares")?;
    rule(file.tag_small > 0.0, "medida de categoria inválida")?;
    let mut tree = Tree {
        nodes: Vec::with_capacity(NODES),
        links: Vec::new(),
        near: vec![Vec::new(); NODES],
        small: [0.0; 30],
        says: vec![String::new(); 30],
        tag_small: file.tag_small / 100.0,
        tag_names: vec![String::new(); Tag::ALL.len()],
        tag_says: vec![String::new(); Tag::ALL.len()],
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
    rule(file.tags.len() == Tag::ALL.len(), "falta uma categoria de skill")?;
    for line in &file.tags {
        let at = line.tag as usize;
        rule(tree.tag_says[at].is_empty(), "categoria repetida")?;
        rule(!line.name.is_empty() && line.says.contains("{}"), "texto de categoria inválido")?;
        tree.tag_names[at] = line.name.clone();
        tree.tag_says[at] = line.says.clone();
    }

    let mut b = Builder {
        tree,
        file: &file,
        loot,
    };
    let turn = |s: u8| STEP_DEG * f32::from(s);

    // 1. Sete portões das classes (0..7)
    for (s, def) in (0u8..).zip(&file.sectors) {
        let node = (NodeKind::Gate, def.name.clone(), def.text.clone());
        b.push(s, polar(58.0, turn(s)), node);
    }

    // 2. Anel interno entre portões (7..21)
    for (s, def) in (0u8..).zip(&file.sectors) {
        let t = turn(s);
        let ns = (s + 1) % STYLES;
        b.small(s, polar(66.0, t + STEP_DEG / 3.0), def.ring.0);
        b.small(ns, polar(66.0, t + 2.0 * STEP_DEG / 3.0), def.ring.1);
    }

    // 3. Saídas duplas (ofensiva e vital), notável inicial e encruzilhada do setor (21..49)
    for (s, def) in (0u8..).zip(&file.sectors) {
        let t = turn(s);
        b.small(s, polar(90.0, t - 11.5), def.arm_off);
        b.small(s, polar(90.0, t + 11.5), def.arm_vit);
        b.entry(s, polar(96.0, t), NodeKind::Notable, &def.starter)?;
        b.small(s, polar(122.0, t), def.hub);
    }

    // 4. Estrada externa, notável intermediária e encruzilhada de fronteira (49..77)
    for (s, def) in (0u8..).zip(&file.borders) {
        let t = turn(s);
        let ns = (s + 1) % STYLES;
        b.small(s, polar(136.0, t + STEP_DEG * 0.30), def.highway.0);
        b.small(ns, polar(136.0, t + STEP_DEG * 0.70), def.highway.1);
        b.entry(s, polar(104.0, t + STEP_DEG * 0.50), NodeKind::Notable, &def.mid)?;
        b.small(s, polar(164.0, t + STEP_DEG * 0.50), def.hub);
    }

    // 5. Sete clusters principais (77..126), alternando roda dupla (pares) e garfo triplo (ímpares)
    for (s, def) in (0u8..).zip(&file.sectors) {
        rule(def.main.len() == 7, "cluster principal precisa de 7 casas")?;
        let t = turn(s);
        let layout: [(f32, f32, NodeKind); 7] = if s % 2 == 0 {
            [
                (150.0, t - 7.0, NodeKind::Small),
                (150.0, t + 7.0, NodeKind::Small),
                (180.0, t - 8.0, NodeKind::Notable),
                (180.0, t + 8.0, NodeKind::Notable),
                (208.0, t - 5.5, NodeKind::Small),
                (208.0, t + 5.5, NodeKind::Small),
                (226.0, t, NodeKind::Notable),
            ]
        } else {
            [
                (150.0, t, NodeKind::Small),
                (174.0, t - 7.5, NodeKind::Small),
                (174.0, t + 7.5, NodeKind::Small),
                (202.0, t - 8.2, NodeKind::Notable),
                (202.0, t + 8.2, NodeKind::Notable),
                (178.0, t, NodeKind::Small),
                (224.0, t, NodeKind::Notable),
            ]
        };
        for ((r, deg, kind), entry) in layout.into_iter().zip(&def.main) {
            b.entry(s, polar(r, deg), kind, entry)?;
        }
    }

    // 6. Sete clusters híbridos de fronteira (126..161), alternando arco-losango e pipa
    for (s, def) in (0u8..).zip(&file.borders) {
        rule(def.cluster.len() == 5, "cluster de fronteira precisa de 5 casas")?;
        let t = turn(s) + STEP_DEG * 0.50;
        let ns = (s + 1) % STYLES;
        let layout: [(f32, f32, u8, NodeKind); 5] = if s % 2 == 0 {
            [
                (190.0, t - 5.8, s, NodeKind::Small),
                (190.0, t + 5.8, ns, NodeKind::Small),
                (214.0, t - 4.8, s, NodeKind::Small),
                (214.0, t + 4.8, ns, NodeKind::Small),
                (234.0, t, s, NodeKind::Notable),
            ]
        } else {
            [
                (190.0, t, s, NodeKind::Notable),
                (212.0, t - 5.5, s, NodeKind::Small),
                (212.0, t + 5.5, ns, NodeKind::Small),
                (212.0, t, ns, NodeKind::Small),
                (234.0, t, ns, NodeKind::Notable),
            ]
        };
        for ((r, deg, st, kind), entry) in layout.into_iter().zip(&def.cluster) {
            b.entry(st, polar(r, deg), kind, entry)?;
        }
    }

    // 7. Sete ramos de categoria de skill (161..182)
    for (s, def) in (0u8..).zip(&file.sectors) {
        rule(def.category.len() == 3, "ramo de categoria precisa de 3 casas")?;
        let t = turn(s) + 14.3;
        let layout = [
            (162.0, t, NodeKind::Small),
            (188.0, t - 0.5, NodeKind::Small),
            (216.0, t, NodeKind::Notable),
        ];
        for ((r, deg, kind), entry) in layout.into_iter().zip(&def.category) {
            b.entry(s, polar(r, deg), kind, entry)?;
        }
    }

    // 8. Sete ramos secundários (vitalidade / utilidade / resistências, 182..203)
    for (s, def) in (0u8..).zip(&file.borders) {
        rule(def.shoulder.len() == 3, "ramo secundário precisa de 3 casas")?;
        let ns = (s + 1) % STYLES;
        let t = turn(s) + STEP_DEG - 14.3;
        let layout = [
            (162.0, t, NodeKind::Small),
            (188.0, t + 0.5, NodeKind::Small),
            (216.0, t, NodeKind::Notable),
        ];
        for ((r, deg, kind), entry) in layout.into_iter().zip(&def.shoulder) {
            b.entry(ns, polar(r, deg), kind, entry)?;
        }
    }

    // 9. Os 12 pilares (203..215): 7 nas pontas de fronteira, 4 em pontas de setor e Praga no
    //    ramo de veneno do Assassino.
    for (s, def) in (0u8..).zip(&file.borders) {
        let t = turn(s) + STEP_DEG * 0.50;
        b.pillar(s, polar(258.0, t), def.pillar)?;
    }
    for &s in &PILLAR_SECTORS {
        let pillar = file.sectors[usize::from(s)]
            .pillar
            .ok_or_else(|| format!("tree.ron: falta o pilar do setor {s}"))?;
        b.pillar(s, polar(254.0, turn(s)), pillar)?;
    }
    for (s, def) in (0u8..).zip(&file.sectors) {
        if !PILLAR_SECTORS.contains(&s) {
            rule(def.pillar.is_none(), "pilar de setor fora do lugar")?;
        }
    }
    b.pillar(1, polar(244.0, turn(1) + 14.3), Pillar::Plague)?;

    rule(b.tree.nodes.len() == NODES, "número de casas errado")?;
    for pillar in Pillar::ALL {
        let times = b.tree.nodes.iter().filter(|n| n.pillar == Some(pillar));
        rule(times.count() == 1, "cada pilar aparece uma vez")?;
    }

    // Ligações da constelação (100% planares, sem cruzamentos)
    for s in 0..STYLES {
        let ns = (s + 1) % STYLES;
        let gate = NodeId::gate(s);
        let (r0, r1) = (NodeId::ring(s, 0), NodeId::ring(s, 1));
        b.link(gate, r0);
        b.link(r0, r1);
        b.link(r1, NodeId::gate(ns));

        let (ao, av, sn, hb) = (
            NodeId::arm_off(s),
            NodeId::arm_vit(s),
            NodeId::starter_notable(s),
            NodeId::hub(s),
        );
        b.link(gate, ao);
        b.link(gate, av);
        b.link(ao, sn);
        b.link(av, sn);
        b.link(ao, hb);
        b.link(av, hb);

        let (ha, hwb, mn, bh) = (
            NodeId::highway(s, 0),
            NodeId::highway(s, 1),
            NodeId::mid_notable(s),
            NodeId::border_hub(s),
        );
        b.link(hb, ha);
        b.link(ha, hwb);
        b.link(hwb, NodeId::hub(ns));
        b.link(av, ha);
        b.link(NodeId::arm_off(ns), hwb);
        b.link(r0, mn);
        b.link(r1, mn);
        b.link(mn, ha);
        b.link(mn, hwb);
        b.link(ha, bh);
        b.link(hwb, bh);

        // Cluster principal
        let m = |i| NodeId::main_cluster(s, i);
        if s % 2 == 0 {
            b.link(hb, m(0));
            b.link(m(0), m(2));
            b.link(m(2), m(4));
            b.link(m(4), m(6));
            b.link(hb, m(1));
            b.link(m(1), m(3));
            b.link(m(3), m(5));
            b.link(m(5), m(6));
        } else {
            b.link(hb, m(0));
            b.link(m(0), m(1));
            b.link(m(1), m(3));
            b.link(m(3), m(6));
            b.link(m(0), m(2));
            b.link(m(2), m(4));
            b.link(m(4), m(6));
            b.link(m(0), m(5));
            b.link(m(1), m(5));
            b.link(m(2), m(5));
            b.link(m(5), m(6));
        }

        // Cluster híbrido de fronteira
        let bc = |i| NodeId::border_cluster(s, i);
        if s % 2 == 0 {
            b.link(bh, bc(0));
            b.link(bc(0), bc(2));
            b.link(bc(2), bc(4));
            b.link(bh, bc(1));
            b.link(bc(1), bc(3));
            b.link(bc(3), bc(4));
        } else {
            b.link(bh, bc(0));
            b.link(bc(0), bc(1));
            b.link(bc(1), bc(4));
            b.link(bc(0), bc(2));
            b.link(bc(2), bc(4));
            b.link(bc(0), bc(3));
            b.link(bc(3), bc(4));
        }

        // Ramo de categoria e ramo secundário
        b.link(ha, NodeId::category_arc(s, 0));
        b.link(NodeId::category_arc(s, 0), NodeId::category_arc(s, 1));
        b.link(NodeId::category_arc(s, 1), NodeId::category_arc(s, 2));

        b.link(hwb, NodeId::shoulder_arc(s, 0));
        b.link(NodeId::shoulder_arc(s, 0), NodeId::shoulder_arc(s, 1));
        b.link(NodeId::shoulder_arc(s, 1), NodeId::shoulder_arc(s, 2));

        // Pilar de fronteira
        b.link(bc(4), NodeId::border_pillar(s));
    }

    for (slot, &s) in PILLAR_SECTORS.iter().enumerate() {
        b.link(NodeId::main_cluster(s, 6), NodeId::sector_pillar(slot as u8));
    }
    b.link(NodeId::category_arc(1, 2), NodeId::plague_pillar());

    for near in &mut b.tree.near {
        near.sort_unstable();
    }
    Ok(b.tree)
}
