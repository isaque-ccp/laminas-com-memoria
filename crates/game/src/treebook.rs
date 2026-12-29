//! A aba Árvore: constelação de 215 casas (7 regiões de classe, rodovias, clusters variados,
//! categorias de skills e 12 pilares), com dois zooms, realce por status ou categoria, navegação
//! por setas, Q/R para ramos ligados e suporte completo a mouse.

use laminas_core::gear::AffixKind;
use laminas_core::skill::Tag;
use laminas_core::tree::{NODES, NodeId, NodeKind, STYLES, Tree, TreeRefusal};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::art;
use crate::audio::Sfx;
use crate::camera::{VIEW_H, VIEW_W};
use crate::emblem;
use crate::font::Font;
use crate::hud::{BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PANEL, PANEL_CHOSEN, PAPER, SKY};
use crate::naming::stat_label;
use crate::scenery::scatter;
use crate::screens::MenuAction;
use crate::sprites::{Sheet, Sprites};

/// Área onde a constelação é desenhada e o painel lateral da casa sob o cursor.
const VIEW: Rect = Rect {
    x: 1.0,
    y: 13.0,
    w: 202.0,
    h: 153.0,
};
const SIDE: Rect = Rect {
    x: 204.0,
    y: 13.0,
    w: 115.0,
    h: 153.0,
};
const SIDE_X: f32 = SIDE.x + 5.0;
const SIDE_W: u32 = 105;

const NEAR_SCALE: f32 = 0.78;
const FAR_SCALE: f32 = 0.27;
const HINT: &str = "E pegar  Q/R ramos  V zoom  F realce  M asc.  X limpar";

/// O que está realçado na roda: um dos 30 status ou uma das 9 categorias de skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Highlight {
    Stat(AffixKind),
    Tag(Tag),
}

impl Highlight {
    pub fn count() -> usize {
        AffixKind::ALL.len() + Tag::ALL.len()
    }

    pub fn from_index(i: usize) -> Option<Self> {
        let stats = AffixKind::ALL.len();
        if i < stats {
            Some(Highlight::Stat(AffixKind::ALL[i]))
        } else {
            Tag::ALL.get(i - stats).copied().map(Highlight::Tag)
        }
    }

    pub fn index(self) -> usize {
        match self {
            Highlight::Stat(k) => k as usize,
            Highlight::Tag(t) => AffixKind::ALL.len() + t as usize,
        }
    }
}

/// Entrada de mouse já convertida para coordenadas virtuais (320x180).
#[derive(Clone, Copy, Debug, Default)]
pub struct MouseInput {
    pub pos: (f32, f32),
    pub left_clicked: bool,
    pub pan_held: bool,
    pub wheel_y: f32,
}

/// Nome curto de cada uma das sete regiões da constelação.
pub fn style_name(style: u8) -> &'static str {
    match style % STYLES {
        0 => "Crítico",
        1 => "Sombra",
        2 => "Fogo",
        3 => "Fluxo",
        4 => "Defesa",
        5 => "Fúria",
        _ => "Caça",
    }
}

/// Cor própria de cada uma das sete regiões da constelação.
pub fn style_color(style: u8) -> Color {
    let (r, g, b) = match style % STYLES {
        0 => (0.94, 0.36, 0.44), // Crítico (Ronin)
        1 => (0.68, 0.46, 0.96), // Sombra (Assassino)
        2 => (0.98, 0.56, 0.22), // Fogo (Mago)
        3 => (0.36, 0.84, 0.96), // Fluxo (Monge)
        4 => (0.50, 0.72, 0.98), // Defesa (Cavaleiro)
        5 => (0.96, 0.74, 0.28), // Fúria (Berserker)
        _ => (0.88, 0.28, 0.40), // Caça (Arqueiro)
    };
    Color::new(r, g, b, 1.0)
}

/// Resposta da aba Árvore a um comando de menu ou mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Pass,
    Moved,
    Saved(Sfx),
    Refused,
    OpenAscent,
}

/// Estado da aba Árvore enquanto aberta.
#[derive(Clone, Debug)]
pub struct Treebook {
    pub cursor: NodeId,
    pub zoom_far: bool,
    pub cam: (f32, f32),
    pub highlight: Option<Highlight>,
    pub confirm_reset: Option<usize>,
    pub note: String,
    /// Pivô para Q/R percorrer as vizinhas ligadas em torno de uma bifurcação.
    branch_from: Option<NodeId>,
    /// Quando o jogador arrasta a câmera com o mouse, ela para de puxar até usar teclado.
    manual_cam: bool,
    last_mouse: Option<(f32, f32)>,
    initialized: bool,
}

impl Default for Treebook {
    fn default() -> Self {
        Treebook {
            cursor: NodeId(0),
            zoom_far: false,
            cam: (0.0, 0.0),
            highlight: None,
            confirm_reset: None,
            note: String::new(),
            branch_from: None,
            manual_cam: false,
            last_mouse: None,
            initialized: false,
        }
    }
}

impl Treebook {
    /// Abre a aba no portão da classe (ou mantém a casa escolhida se já estava nela).
    pub fn enter(&mut self, world: &World) {
        let gate = world.data.tree.gate_of(world.player.class);
        if !self.initialized || usize::from(self.cursor.0) >= NODES {
            self.cursor = gate;
            self.initialized = true;
        }
        self.confirm_reset = None;
        self.branch_from = None;
        self.manual_cam = false;
        self.last_mouse = None;
        self.note.clear();
        self.snap(world);
    }

    /// Centraliza a câmera imediatamente no alvo atual (útil ao abrir e nas capturas).
    pub fn snap(&mut self, world: &World) {
        self.manual_cam = false;
        self.cam = if self.zoom_far {
            (0.0, 0.0)
        } else {
            world.data.tree.node(self.cursor).pos
        };
    }

    pub fn act(&mut self, world: &mut World, action: MenuAction) -> Reply {
        use MenuAction::*;
        if let Some(choice) = self.confirm_reset {
            return self.act_confirm(world, choice, action);
        }
        match action {
            Up | Down | Left | Right => {
                let dir = match action {
                    Up => (0.0, -1.0),
                    Down => (0.0, 1.0),
                    Left => (-1.0, 0.0),
                    _ => (1.0, 0.0),
                };
                self.cursor = step_cursor(&world.data.tree, self.cursor, dir);
                self.branch_from = None;
                self.manual_cam = false;
                self.note.clear();
                Reply::Moved
            }
            More => {
                self.zoom_far = !self.zoom_far;
                self.branch_from = None;
                self.manual_cam = false;
                self.note.clear();
                Reply::Moved
            }
            Filter => {
                self.highlight = match self.highlight {
                    None => Highlight::from_index(0),
                    Some(h) => Highlight::from_index(h.index() + 1),
                };
                self.note.clear();
                Reply::Moved
            }
            Previous | Next => {
                let forward = action == Next;
                if let Some(h) = self.highlight {
                    let len = Highlight::count();
                    let i = h.index();
                    let next_i = if forward { (i + 1) % len } else { (i + len - 1) % len };
                    self.highlight = Highlight::from_index(next_i);
                } else if self.zoom_far {
                    let style = world.data.tree.node(self.cursor).style;
                    let next_style = if forward {
                        (style + 1) % STYLES
                    } else {
                        (style + STYLES - 1) % STYLES
                    };
                    self.cursor = NodeId::gate(next_style);
                    self.branch_from = None;
                    self.manual_cam = false;
                } else {
                    // Em zoom perto, Q/R alterna entre os ramos ligados ao ponto atual (em ordem
                    // horária), para nunca depender de ângulo diagonal nas setas.
                    self.cycle_branch(&world.data.tree, forward);
                    self.manual_cam = false;
                }
                self.note.clear();
                Reply::Moved
            }
            Map => {
                self.note.clear();
                Reply::OpenAscent
            }
            Erase => {
                if world.player.tree_nodes().is_empty() {
                    self.note = "Nenhuma casa para devolver".into();
                    Reply::Refused
                } else {
                    self.confirm_reset = Some(0);
                    self.note.clear();
                    Reply::Moved
                }
            }
            Confirm => {
                self.branch_from = None;
                self.confirm_node(world)
            }
            Inventory | Back | Pause => Reply::Pass,
            _ => Reply::Moved,
        }
    }

    fn cycle_branch(&mut self, tree: &Tree, forward: bool) {
        let pivot = self.branch_from.unwrap_or(self.cursor);
        let mut ring = neighbors_clockwise(tree, pivot);
        if ring.is_empty() {
            return;
        }
        self.branch_from = Some(pivot);
        if self.cursor == pivot {
            self.cursor = if forward { ring[0] } else { *ring.last().unwrap() };
        } else if let Some(at) = ring.iter().position(|&id| id == self.cursor) {
            let len = ring.len();
            let next = if forward { (at + 1) % len } else { (at + len - 1) % len };
            self.cursor = ring[next];
        } else {
            ring.sort_unstable();
            self.cursor = ring[0];
        }
    }

    fn confirm_node(&mut self, world: &mut World) -> Reply {
        if world.player.taken(self.cursor) {
            match world.return_node(self.cursor) {
                Ok(0) => {
                    self.note = "Devolvida (grátis)".into();
                    Reply::Saved(Sfx::Block)
                }
                Ok(price) => {
                    self.note = format!("Devolvida ({price} frag)");
                    Reply::Saved(Sfx::Block)
                }
                Err(why) => {
                    self.note = refusal_text(why);
                    Reply::Refused
                }
            }
        } else {
            match world.take_node(self.cursor) {
                Ok(1) => {
                    self.note = "Casa pega!".into();
                    Reply::Saved(Sfx::LevelUp)
                }
                Ok(n) => {
                    self.note = format!("{n} casas pegas!");
                    Reply::Saved(Sfx::LevelUp)
                }
                Err(why) => {
                    self.note = refusal_text(why);
                    Reply::Refused
                }
            }
        }
    }

    /// Processa mouse na tela da árvore: hover seleciona nó, clique esquerdo pega/devolve,
    /// arraste direito/meio move a câmera e roda do mouse alterna o zoom.
    pub fn mouse(&mut self, world: &mut World, input: MouseInput) -> Reply {
        let (mx, my) = input.pos;
        let prev = self.last_mouse;
        self.last_mouse = Some((mx, my));
        let moved = prev.is_some_and(|(px, py)| (mx - px).abs() > 0.4 || (my - py).abs() > 0.4);

        if let Some(choice) = self.confirm_reset {
            let r = Rect::new(56.0, 50.0, 208.0, 74.0);
            for i in 0..2 {
                let bx = r.x + 26.0 + i as f32 * 86.0;
                let by = r.y + 44.0;
                let br = Rect::new(bx, by, 70.0, 18.0);
                if br.contains(vec2(mx, my)) {
                    if moved {
                        self.confirm_reset = Some(i);
                    }
                    if input.left_clicked {
                        return self.act_confirm(world, i, MenuAction::Confirm);
                    }
                }
            }
            if input.left_clicked && !r.contains(vec2(mx, my)) {
                self.confirm_reset = None;
                return Reply::Moved;
            }
            let _ = choice;
            return Reply::Moved;
        }

        let in_view = VIEW.contains(vec2(mx, my));
        if in_view && input.wheel_y.abs() > 0.01 {
            let want_far = input.wheel_y < 0.0;
            if want_far != self.zoom_far {
                self.zoom_far = want_far;
                self.manual_cam = false;
                self.note.clear();
            }
        }

        let scale = if self.zoom_far { FAR_SCALE } else { NEAR_SCALE };
        if in_view && input.pan_held && !self.zoom_far {
            if let Some((px, py)) = prev {
                let dx = (mx - px) / scale;
                let dy = (my - py) / scale;
                if dx.abs() > 0.01 || dy.abs() > 0.01 {
                    self.cam.0 = (self.cam.0 - dx).clamp(-260.0, 260.0);
                    self.cam.1 = (self.cam.1 - dy).clamp(-260.0, 260.0);
                    self.manual_cam = true;
                }
            }
            return Reply::Moved;
        }

        let hit = if in_view {
            pick_node(&world.data.tree, self.cam, scale, (mx, my))
        } else {
            None
        };

        if moved && let Some(id) = hit && id != self.cursor {
            self.cursor = id;
            self.branch_from = None;
            self.note.clear();
        }

        if input.left_clicked && in_view {
            if let Some(id) = hit {
                self.cursor = id;
                self.branch_from = None;
                return self.confirm_node(world);
            }
            // Clicar no medalhão central abre a ascendência.
            let (cx, cy) = world_to_screen((0.0, 0.0), self.cam, scale);
            let r = (24.0 * scale).clamp(11.0, 26.0);
            if (mx - cx).hypot(my - cy) <= r {
                self.note.clear();
                return Reply::OpenAscent;
            }
        }

        Reply::Moved
    }

    fn act_confirm(&mut self, world: &mut World, choice: usize, action: MenuAction) -> Reply {
        use MenuAction::*;
        match action {
            Left | Right | Up | Down => {
                self.confirm_reset = Some(1 - choice);
                Reply::Moved
            }
            Back => {
                self.confirm_reset = None;
                Reply::Moved
            }
            Pause => {
                self.confirm_reset = None;
                Reply::Pass
            }
            Confirm => {
                self.confirm_reset = None;
                if choice == 0 {
                    return Reply::Moved;
                }
                match world.return_all() {
                    Ok(0) => {
                        self.note = "Árvore devolvida (grátis)".into();
                        Reply::Saved(Sfx::Shatter)
                    }
                    Ok(price) => {
                        self.note = format!("Árvore devolvida ({price} frag)");
                        Reply::Saved(Sfx::Shatter)
                    }
                    Err(why) => {
                        self.note = refusal_text(why);
                        Reply::Refused
                    }
                }
            }
            _ => Reply::Moved,
        }
    }

    /// Aproxima a câmera suavemente do alvo a cada quadro.
    pub fn follow(&mut self, world: &World) {
        if self.manual_cam && !self.zoom_far {
            return;
        }
        let target = if self.zoom_far {
            (0.0, 0.0)
        } else {
            world.data.tree.node(self.cursor).pos
        };
        let dx = target.0 - self.cam.0;
        let dy = target.1 - self.cam.1;
        if dx * dx + dy * dy < 0.25 {
            self.cam = target;
        } else {
            self.cam.0 += dx * 0.24;
            self.cam.1 += dy * 0.24;
        }
    }
}

/// Vizinhas ligadas a `pivot`, ordenadas no sentido horário a partir do alto.
pub fn neighbors_clockwise(tree: &Tree, pivot: NodeId) -> Vec<NodeId> {
    let (x0, y0) = tree.node(pivot).pos;
    let mut list: Vec<NodeId> = tree.next_to(pivot).to_vec();
    list.sort_by(|&a, &b| {
        let ang = |id: NodeId| {
            let (x, y) = tree.node(id).pos;
            (y - y0).atan2(x - x0)
        };
        ang(a).total_cmp(&ang(b))
    });
    list
}

/// Encontra a casa sob o ponto virtual `(mx, my)`, se estiver dentro do raio de clique.
pub fn pick_node(tree: &Tree, cam: (f32, f32), scale: f32, (mx, my): (f32, f32)) -> Option<NodeId> {
    let limit = if scale < 0.4 { 7.5 } else { 11.5 };
    let mut best: Option<(f32, NodeId)> = None;
    for node in &tree.nodes {
        let (x, y) = world_to_screen(node.pos, cam, scale);
        let d = (x - mx).hypot(y - my);
        if d <= limit && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, node.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Texto claro em português para uma recusa da árvore.
pub fn refusal_text(why: TreeRefusal) -> String {
    match why {
        TreeRefusal::Unknown => "Casa inválida".into(),
        TreeRefusal::Taken => "Casa já pega".into(),
        TreeRefusal::Points(1) => "Precisa de 1 ponto".into(),
        TreeRefusal::Points(n) => format!("Precisa de {n} pontos"),
        TreeRefusal::NotTaken => "Casa ainda não pega".into(),
        TreeRefusal::Gate => "O portão inicial não sai".into(),
        TreeRefusal::Strands => "Outra casa depende desta".into(),
        TreeRefusal::Fragments(n) => format!("Precisa de {n} fragmentos"),
    }
}

/// Move o cursor para a casa ligada ou mais próxima na direção da seta, de modo previsível e sem
/// travar: toda casa da constelação pode ser alcançada a partir de qualquer outra.
pub fn step_cursor(tree: &Tree, current: NodeId, dir: (f32, f32)) -> NodeId {
    let (x0, y0) = tree.node(current).pos;
    let best_in = |candidates: &[NodeId], min_cos: f32, base: f32, weight: f32| -> Option<NodeId> {
        let mut best: Option<(f32, NodeId)> = None;
        for &id in candidates {
            if id == current {
                continue;
            }
            let (x, y) = tree.node(id).pos;
            let (dx, dy) = (x - x0, y - y0);
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 0.01 {
                continue;
            }
            let cos = (dx * dir.0 + dy * dir.1) / dist;
            if cos < min_cos {
                continue;
            }
            let score = dist * (base - weight * cos);
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, id));
            }
        }
        best.map(|(_, id)| id)
    };
    // 1) Vizinha diretamente ligada no grafo, com cone generoso para diagonais de clusters.
    if let Some(id) = best_in(tree.next_to(current), 0.28, 2.2, 1.5) {
        return id;
    }
    let all: Vec<NodeId> = (0..NODES as u8).map(NodeId).collect();
    // 2) Casa mais próxima no cone da direção.
    if let Some(id) = best_in(&all, 0.55, 2.4, 1.5) {
        return id;
    }
    // 3) Fallback no semiplano à frente, para nunca travar em pontas.
    if let Some(id) = best_in(&all, 0.12, 2.8, 1.4) {
        return id;
    }
    current
}

/// Recorta um segmento de reta dentro do retângulo `r` (Liang-Barsky), para nada vazar fora da área.
fn clip_segment(r: Rect, (x0, y0): (f32, f32), (x1, y1): (f32, f32)) -> Option<((f32, f32), (f32, f32))> {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let mut t0 = 0.0_f32;
    let mut t1 = 1.0_f32;
    let edges = [
        (-dx, x0 - r.x),
        (dx, r.right() - x0),
        (-dy, y0 - r.y),
        (dy, r.bottom() - y0),
    ];
    for (p, q) in edges {
        if p.abs() < 1e-6 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
            if t0 > t1 {
                return None;
            }
        }
    }
    Some(((x0 + t0 * dx, y0 + t0 * dy), (x0 + t1 * dx, y0 + t1 * dy)))
}

fn world_to_screen(pos: (f32, f32), cam: (f32, f32), scale: f32) -> (f32, f32) {
    let cx = VIEW.x + VIEW.w * 0.5;
    let cy = VIEW.y + VIEW.h * 0.5;
    (cx + (pos.0 - cam.0) * scale, cy + (pos.1 - cam.1) * scale)
}

fn inside(r: Rect, (x, y): (f32, f32), margin: f32) -> bool {
    x >= r.x - margin && x <= r.right() + margin && y >= r.y - margin && y <= r.bottom() + margin
}

/// Desenha o fundo estrelado estilo PoE dentro da janela da árvore.
fn starfield(cam: (f32, f32), scale: f32, clock: u32) {
    draw_rectangle(VIEW.x, VIEW.y, VIEW.w, VIEW.h, Color::new(0.05, 0.04, 0.11, 1.0));
    let (ox, oy) = world_to_screen((0.0, 0.0), cam, scale);
    // Anéis sutis da constelação acompanhando as rodovias e bordas.
    for (rad, a) in [(58.0, 0.11), (122.0, 0.08), (164.0, 0.07), (226.0, 0.06)] {
        let r = rad * scale;
        if inside(VIEW, (ox, oy), r + 2.0) {
            draw_circle_lines(ox, oy, r, 0.8, Color::new(0.46, 0.42, 0.72, a));
        }
    }
    // Estrelas com paralaxe suave.
    let px = cam.0 * 0.18;
    let py = cam.1 * 0.18;
    for i in 0..84u32 {
        let h = scatter(i as i32, 31);
        let sx = VIEW.x + ((h % 199) as f32 - px).rem_euclid(VIEW.w - 4.0) + 2.0;
        let sy = VIEW.y + (((h >> 9) % 149) as f32 - py).rem_euclid(VIEW.h - 4.0) + 2.0;
        let pulse = 0.35 + 0.35 * ((clock as f32 * 0.04) + (h & 31) as f32).sin();
        let col = match i % 5 {
            0 => Color::new(0.98, 0.88, 0.56, pulse),
            1 => Color::new(0.56, 0.82, 0.96, pulse),
            _ => Color::new(0.76, 0.74, 0.92, pulse * 0.8),
        };
        let sz = if i % 11 == 0 { 1.5 } else { 1.0 };
        draw_rectangle(sx, sy, sz, sz, col);
    }
}

/// Medalhão do centro da roda: retrato/emblema da classe e brilho se a ascendência espera.
fn center_medallion(app: &App, sprites: &Sprites, cam: (f32, f32), scale: f32) {
    let Some(session) = &app.session else { return };
    let p = &session.world.player;
    let (cx, cy) = world_to_screen((0.0, 0.0), cam, scale);
    let r = (24.0 * scale).clamp(11.0, 26.0);
    if !inside(VIEW, (cx, cy), r + 4.0) {
        return;
    }
    let class_col = emblem::color(p.class);
    let waiting = p.ascent_points > 0;
    if waiting {
        let pulse = 0.45 + 0.35 * (app.clock as f32 * 0.12).sin();
        draw_circle(cx, cy, r + 4.5, Color { a: pulse * 0.45, ..GOLD });
        draw_circle_lines(cx, cy, r + 3.0, 1.2, Color { a: pulse, ..GOLD });
    }
    draw_circle(cx, cy, r + 2.0, DARK);
    let rim = if waiting || p.ascent.is_some() { GOLD } else { class_col };
    draw_circle_lines(cx, cy, r + 1.5, 1.5, rim);
    draw_circle(cx, cy, r, Color::new(0.11, 0.09, 0.20, 1.0));
    if r >= 17.0 {
        let left = art::portrait_column(p.class) as f32 * 192.0;
        let sz = r * 1.24;
        let dst = Rect::new(cx - sz * 0.5, cy - sz * 0.5, sz, sz);
        if dst.x >= VIEW.x && dst.right() <= VIEW.right() && dst.y >= VIEW.y && dst.bottom() <= VIEW.bottom() {
            sprites.piece(Sheet::Portraits, Rect::new(left + 64.0, 24.0, 64.0, 64.0), dst, WHITE);
        }
        draw_circle_lines(cx, cy, r, 1.4, rim);
    } else {
        emblem::draw(p.class, (cx - 3.5).round(), (cy - 3.5).round(), class_col);
    }
}

/// Desenha um pilar com moldura em losango duplo.
fn draw_pillar_node((x, y): (f32, f32), r: f32, col: Color, flags: [bool; 4]) {
    let [taken, avail, pending, matches] = flags;
    if taken || matches {
        draw_poly(x, y, 4, r + 3.0, 0.0, Color { a: 0.25, ..GOLD });
    }
    let fill = if taken {
        col
    } else if pending {
        Color::new(0.24, 0.34, 0.50, 1.0)
    } else if avail {
        Color::new(0.20, 0.18, 0.32, 1.0)
    } else {
        Color::new(0.11, 0.10, 0.20, 1.0)
    };
    let rim = if taken {
        GOLD
    } else if pending {
        SKY
    } else if avail {
        col
    } else {
        Color { a: 0.55, ..col }
    };
    draw_poly(x, y, 4, r + 1.2, 0.0, DARK);
    draw_poly(x, y, 4, r, 0.0, fill);
    draw_poly_lines(x, y, 4, r + 0.6, 0.0, 1.4, rim);
    if taken {
        draw_poly(x, y, 4, (r * 0.42).max(1.5), 0.0, PAPER);
    }
}

/// Marca o cursor com cantoneiras brilhantes em volta da casa escolhida.
fn draw_cursor(x: f32, y: f32, r: f32, clock: u32) {
    let beat = if (clock / 16).is_multiple_of(2) { 0.0 } else { 1.0 };
    let d = r + 3.0 + beat;
    let arm = (r * 0.55).clamp(2.5, 4.5);
    let col = GOLD;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let cx = x + sx * d;
        let cy = y + sy * d;
        draw_line(cx, cy, cx - sx * arm, cy, 1.2, col);
        draw_line(cx, cy, cx, cy - sy * arm, 1.2, col);
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    let p = &world.player;
    let tree = &world.data.tree;
    let book = &app.tree;
    let scale = if book.zoom_far { FAR_SCALE } else { NEAR_SCALE };
    let cam = book.cam;

    clear_background(Color::new(0.08, 0.07, 0.15, 1.0));
    starfield(cam, scale, app.clock);

    // Caminho previsto até a casa sob o cursor (se ainda não foi pega).
    let pending_path = world.path_to(book.cursor).unwrap_or_default();
    let mut in_path = [false; NODES];
    for &id in &pending_path {
        in_path[usize::from(id.0)] = true;
    }
    let mut pending_edges: Vec<(NodeId, NodeId)> = Vec::new();
    if !pending_path.is_empty() {
        let first = pending_path[0];
        if let Some(&anchor) = tree.next_to(first).iter().find(|&&n| p.taken(n)) {
            pending_edges.push((anchor, first));
        }
        for pair in pending_path.windows(2) {
            pending_edges.push((pair[0], pair[1]));
        }
    }
    let is_pending_edge = |a: NodeId, b: NodeId| {
        pending_edges.contains(&(a, b)) || pending_edges.contains(&(b, a))
    };

    // Ligações entre casas (as ligadas ao cursor acendem para orientar a navegação).
    for &(a, b) in &tree.links {
        let pa = world_to_screen(tree.node(a).pos, cam, scale);
        let pb = world_to_screen(tree.node(b).pos, cam, scale);
        let Some((ca, cb)) = clip_segment(VIEW, pa, pb) else {
            continue;
        };
        let ta = p.taken(a);
        let tb = p.taken(b);
        let touches_cursor = a == book.cursor || b == book.cursor;
        if ta && tb {
            let col = style_color(tree.node(a).style);
            draw_line(ca.0, ca.1, cb.0, cb.1, 3.0, Color { a: 0.28, ..col });
            draw_line(ca.0, ca.1, cb.0, cb.1, 1.4, GOLD);
        } else if is_pending_edge(a, b) {
            let pulse = 0.65 + 0.35 * (app.clock as f32 * 0.14).sin();
            draw_line(ca.0, ca.1, cb.0, cb.1, 2.8, Color { a: 0.32 * pulse, ..SKY });
            draw_line(ca.0, ca.1, cb.0, cb.1, 1.4, Color { a: pulse, ..SKY });
        } else if touches_cursor {
            draw_line(ca.0, ca.1, cb.0, cb.1, 1.4, Color::new(0.72, 0.76, 0.96, 0.92));
        } else if ta || tb {
            draw_line(ca.0, ca.1, cb.0, cb.1, 1.1, Color::new(0.46, 0.48, 0.66, 0.85));
        } else {
            draw_line(ca.0, ca.1, cb.0, cb.1, 0.9, Color::new(0.22, 0.21, 0.35, 0.72));
        }
    }

    center_medallion(app, sprites, cam, scale);

    // Casas da constelação.
    let own_gate = tree.gate_of(p.class);
    let filter = book.highlight;
    for node in &tree.nodes {
        let (x, y) = world_to_screen(node.pos, cam, scale);
        let r = match node.kind {
            NodeKind::Small => if book.zoom_far { 1.8 } else { 3.4 },
            NodeKind::Notable => if book.zoom_far { 3.0 } else { 5.4 },
            NodeKind::Gate => if book.zoom_far { 3.3 } else { 5.8 },
            NodeKind::Pillar => if book.zoom_far { 4.2 } else { 7.4 },
        };
        if !inside(VIEW, (x, y), r + 3.0) {
            continue;
        }
        let taken = p.taken(node.id);
        let avail = !taken && tree.next_to(node.id).iter().any(|&n| p.taken(n));
        let pending = in_path[usize::from(node.id.0)];
        let matches = filter.is_some_and(|want| match want {
            Highlight::Stat(k) => node.stats.iter().any(|&(s, _)| s == k),
            Highlight::Tag(t) => node.tags.iter().any(|&(tag, _)| tag == t),
        });
        let dimmed = filter.is_some() && !matches && !taken && !pending;
        let has_tag = !node.tags.is_empty();
        let mut col = style_color(node.style);
        if dimmed {
            col.a = 0.25;
        }

        if matches {
            let pulse = 0.55 + 0.45 * (app.clock as f32 * 0.14).sin();
            draw_circle(x, y, r + 2.8, Color { a: 0.40 * pulse, ..GOLD });
            draw_circle_lines(x, y, r + 2.5, 1.0, Color { a: pulse, ..GOLD });
        }

        match node.kind {
            NodeKind::Pillar => draw_pillar_node((x, y), r, col, [taken, avail, pending, matches]),
            NodeKind::Notable => {
                if taken {
                    draw_circle(x, y, r + 2.2, Color { a: 0.28, ..col });
                }
                let fill = if taken {
                    col
                } else if pending {
                    Color::new(0.24, 0.34, 0.50, 1.0)
                } else if avail {
                    Color::new(0.19, 0.18, 0.30, 1.0)
                } else {
                    Color::new(0.11, 0.10, 0.19, 1.0)
                };
                let rim = if taken {
                    GOLD
                } else if pending {
                    SKY
                } else if avail {
                    col
                } else {
                    Color { a: if dimmed { 0.22 } else { 0.55 }, ..col }
                };
                draw_circle(x, y, r + 1.0, DARK);
                draw_circle(x, y, r, fill);
                draw_circle_lines(x, y, r + 0.4, 1.2, rim);
                if taken {
                    draw_circle(x, y, (r * 0.38).max(1.2), PAPER);
                } else if has_tag && !book.zoom_far {
                    // Marca sutil em losango para notáveis que fortalecem categorias de skills.
                    draw_poly_lines(x, y, 4, r * 0.55, 0.0, 0.9, Color { a: 0.75, ..SKY });
                }
            }
            NodeKind::Gate => {
                let is_own = node.id == own_gate;
                if is_own || taken {
                    draw_circle(x, y, r + 2.2, Color { a: 0.30, ..col });
                }
                draw_circle(x, y, r + 1.0, DARK);
                draw_circle(
                    x,
                    y,
                    r,
                    if is_own {
                        col
                    } else if taken {
                        Color::new(0.32, 0.30, 0.44, 1.0)
                    } else {
                        Color::new(0.14, 0.13, 0.24, 1.0)
                    },
                );
                draw_circle_lines(x, y, r + 0.5, 1.2, if is_own { GOLD } else { col });
                if !book.zoom_far && is_own {
                    emblem::draw(p.class, (x - 3.5).round(), (y - 3.5).round(), PAPER);
                }
            }
            NodeKind::Small => {
                if taken {
                    draw_circle(x, y, r + 1.5, Color { a: 0.25, ..col });
                }
                let fill = if taken {
                    col
                } else if pending {
                    Color::new(0.28, 0.44, 0.62, 1.0)
                } else if avail {
                    Color::new(0.22, 0.22, 0.35, 1.0)
                } else {
                    Color::new(0.12, 0.11, 0.20, 1.0)
                };
                let rim = if taken {
                    GOLD
                } else if pending {
                    SKY
                } else if avail {
                    Color { a: 0.9, ..col }
                } else {
                    Color { a: if dimmed { 0.20 } else { 0.45 }, ..col }
                };
                if has_tag {
                    draw_poly(x, y, 4, r + 0.4, 0.0, fill);
                    draw_poly_lines(x, y, 4, r + 0.5, 0.0, 0.9, rim);
                } else {
                    draw_circle(x, y, r, fill);
                    draw_circle_lines(x, y, r + 0.2, 0.9, rim);
                }
            }
        }
    }

    // Cursor por cima de todas as casas.
    let sel = tree.node(book.cursor);
    let (sx, sy) = world_to_screen(sel.pos, cam, scale);
    if inside(VIEW, (sx, sy), 12.0) {
        let cr = match sel.kind {
            NodeKind::Small => if book.zoom_far { 2.3 } else { 4.1 },
            NodeKind::Notable => if book.zoom_far { 3.4 } else { 6.0 },
            NodeKind::Gate => if book.zoom_far { 3.6 } else { 6.3 },
            NodeKind::Pillar => if book.zoom_far { 4.6 } else { 8.2 },
        };
        draw_cursor(sx, sy, cr, app.clock);
    }

    // Moldura da área da árvore e faixas de cima/baixo.
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW.y, Color::new(0.08, 0.07, 0.15, 1.0));
    draw_rectangle(0.0, VIEW.bottom(), VIEW_W, VIEW_H - VIEW.bottom(), Color::new(0.08, 0.07, 0.15, 1.0));
    draw_rectangle(VIEW.right(), VIEW.y, VIEW_W - VIEW.right(), VIEW.h, Color::new(0.08, 0.07, 0.15, 1.0));
    draw_rectangle_lines(VIEW.x, VIEW.y, VIEW.w, VIEW.h, 1.5, Color::new(0.36, 0.34, 0.54, 1.0));

    // Cabeçalho.
    font.draw("Árvore", 5.0, 1.0, GOLD);
    let zoom_tag = if book.zoom_far { "Roda" } else { "Perto" };
    if let Some(hl) = book.highlight {
        let label = match hl {
            Highlight::Stat(kind) => stat_label(kind, &app.data, font, 108),
            Highlight::Tag(tag) => format!("Skill: {}", tree.tag_name(tag)),
        };
        let tag = format!("Realce: {label}");
        font.draw(&tag, 52.0, 1.0, SKY);
    } else {
        let sname = style_name(sel.style);
        let info = format!("{zoom_tag} - {sname}");
        font.draw(&info, 52.0, 1.0, style_color(sel.style));
    }
    let stats_right = format!("Pts: {}  Frag: {}", p.points, p.workshop.fragments);
    let right_col = if p.points > 0 { GOLD } else { PAPER };
    font.draw(&stats_right, 315.0 - font.width(&stats_right) as f32, 1.0, right_col);

    // Painel lateral direito.
    draw_side_panel(app, font, sprites, world, &pending_path);

    // Barra de dicas no rodapé.
    let y = VIEW_H - 13.0;
    if !book.note.is_empty() {
        font.centered(&book.note, VIEW_W * 0.5, y, ORANGE);
    } else {
        font.centered(HINT, VIEW_W * 0.5, y, FADED);
    }

    // Confirmação de "Devolver tudo".
    if let Some(choice) = book.confirm_reset {
        draw_reset_confirm(font, sprites, world, choice);
    }
}

fn draw_side_panel(
    app: &App,
    font: &Font,
    sprites: &Sprites,
    world: &World,
    pending_path: &[NodeId],
) {
    let p = &world.player;
    let tree = &world.data.tree;
    let node = tree.node(app.tree.cursor);
    let col = style_color(node.style);
    sprites.frame(PANEL, SIDE, WHITE);

    let kind_label = match node.kind {
        NodeKind::Gate => "Portão",
        NodeKind::Small => if !node.tags.is_empty() { "Categoria" } else { "Casa" },
        NodeKind::Notable => "Notável",
        NodeKind::Pillar => "Pilar",
    };
    let sname = style_name(node.style);
    let header = format!("{kind_label} - {sname}");
    font.draw(&header, SIDE_X, SIDE.y + 4.0, col);

    let mut y = SIDE.y + 15.0;
    let name_col = match node.kind {
        NodeKind::Pillar | NodeKind::Notable => GOLD,
        _ => PAPER,
    };
    for line in font.wrap(&node.name, SIDE_W).into_iter().take(2) {
        font.draw(&line, SIDE_X, y, name_col);
        y += 10.0;
    }
    draw_rectangle(SIDE_X, y + 1.0, SIDE_W as f32, 1.0, Color { a: 0.55, ..col });
    y += 4.0;

    // Descrição / status da casa.
    let max_desc_y = SIDE.bottom() - 48.0;
    for raw_line in node.text.lines() {
        for line in font.wrap(raw_line, SIDE_W) {
            if y + 9.0 > max_desc_y {
                break;
            }
            font.draw(&line, SIDE_X, y, PAPER);
            y += 9.5;
        }
    }

    // Caixa de ação (pegar caminho ou devolver).
    let act_y = SIDE.bottom() - 45.0;
    draw_rectangle(SIDE_X, act_y, SIDE_W as f32, 1.0, Color { a: 0.45, ..EMPTY });
    let own_gate = tree.gate_of(p.class);
    if node.id == own_gate {
        font.draw("Seu início na roda", SIDE_X, act_y + 3.0, SKY);
        font.draw("Grátis desde o Nv 1", SIDE_X, act_y + 13.0, FADED);
    } else if p.taken(node.id) {
        font.draw("Casa pega", SIDE_X, act_y + 3.0, BREATH);
        match world.can_return(node.id) {
            Ok(0) => font.draw("E devolver (grátis)", SIDE_X, act_y + 13.0, GOLD),
            Ok(price) => font.draw(&format!("E devolver ({price} frag)"), SIDE_X, act_y + 13.0, GOLD),
            Err(TreeRefusal::Strands) => font.draw("Liga outras casas", SIDE_X, act_y + 13.0, ORANGE),
            Err(TreeRefusal::Fragments(price)) => {
                font.draw(&format!("Devolver: {price} frag"), SIDE_X, act_y + 13.0, LIFE);
            }
            Err(_) => {}
        }
    } else {
        let cost = pending_path.len() as u32;
        let path_txt = if cost == 1 {
            "Caminho: 1 ponto".to_string()
        } else {
            format!("Caminho: {cost} pontos")
        };
        font.draw(&path_txt, SIDE_X, act_y + 3.0, SKY);
        if p.points >= cost {
            let verb = if cost == 1 { "E pegar casa" } else { "E pegar caminho" };
            font.draw(verb, SIDE_X, act_y + 13.0, GOLD);
        } else {
            let need = cost - p.points;
            let miss = if need == 1 {
                "Falta 1 ponto".to_string()
            } else {
                format!("Faltam {need} pontos")
            };
            font.draw(&miss, SIDE_X, act_y + 13.0, LIFE);
        }
    }

    // Lembrete de ascendência na base do painel.
    let asc_y = SIDE.bottom() - 21.0;
    draw_rectangle(SIDE_X, asc_y, SIDE_W as f32, 1.0, Color { a: 0.45, ..EMPTY });
    match (p.ascent, p.ascent_points) {
        (None, 0) => {
            font.draw("Asc.: chefe (M)", SIDE_X, asc_y + 4.0, FADED);
        }
        (None, _) => {
            let beat = if (app.clock / 18).is_multiple_of(2) { GOLD } else { ORANGE };
            font.draw("Ascendência! (M)", SIDE_X, asc_y + 4.0, beat);
        }
        (Some(a), 0) => {
            let name = &app.data.ascent(a).name;
            font.draw(&format!("{name} (M)"), SIDE_X, asc_y + 4.0, SKY);
        }
        (Some(a), pts) => {
            let name = &app.data.ascent(a).name;
            font.draw(&format!("{name} +{pts} (M)"), SIDE_X, asc_y + 4.0, GOLD);
        }
    }
}

fn draw_reset_confirm(font: &Font, sprites: &Sprites, world: &World, choice: usize) {
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.58, ..DARK });
    let r = Rect::new(56.0, 50.0, 208.0, 74.0);
    sprites.frame(PANEL_CHOSEN, r, WHITE);
    let count = world.player.tree_nodes().len();
    let title = format!("Devolver {count} casas?");
    font.centered(&title, VIEW_W * 0.5, r.y + 8.0, GOLD);
    let price = world.return_all_price();
    let sub = if price == 0 {
        "Grátis até o nível 10".to_string()
    } else if world.player.workshop.fragments >= price {
        format!("Custa {price} fragmentos")
    } else {
        format!("Precisa de {price} fragmentos")
    };
    let sub_col = if world.player.workshop.fragments >= price { PAPER } else { LIFE };
    font.centered(&sub, VIEW_W * 0.5, r.y + 22.0, sub_col);

    let items = ["Voltar", "Devolver"];
    for (i, label) in items.iter().enumerate() {
        let bx = r.x + 26.0 + i as f32 * 86.0;
        let by = r.y + 44.0;
        let br = Rect::new(bx, by, 70.0, 18.0);
        sprites.frame(if i == choice { PANEL_CHOSEN } else { PANEL }, br, WHITE);
        font.centered(label, bx + 35.0, by + 3.0, if i == choice { GOLD } else { PAPER });
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    #[test]
    fn arrows_reach_every_single_node_from_every_gate_without_getting_stuck() {
        use laminas_core::data::ClassId;
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        let tree = &data.tree;
        let dirs = [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)];

        for class in ClassId::ALL {
            let start = tree.gate_of(class);
            let mut seen = [false; NODES];
            seen[usize::from(start.0)] = true;
            let mut q = VecDeque::from([start]);
            while let Some(at) = q.pop_front() {
                for dir in dirs {
                    let next = step_cursor(tree, at, dir);
                    if !seen[usize::from(next.0)] {
                        seen[usize::from(next.0)] = true;
                        q.push_back(next);
                    }
                }
            }
            let missing: Vec<u8> = seen
                .iter()
                .enumerate()
                .filter(|(_, ok)| !**ok)
                .map(|(i, _)| i as u8)
                .collect();
            assert!(
                missing.is_empty(),
                "{class:?}: setas não alcançaram as casas {missing:?}"
            );
        }

        // Nenhuma casa fica presa (toda casa tem pelo menos duas saídas diferentes).
        for id in (0..NODES as u8).map(NodeId) {
            let outs: std::collections::HashSet<NodeId> = dirs
                .into_iter()
                .map(|d| step_cursor(tree, id, d))
                .filter(|&n| n != id)
                .collect();
            assert!(outs.len() >= 2, "casa {} ficou presa: {outs:?}", id.0);
        }
    }

    #[test]
    fn hints_and_side_panel_texts_fit_inside_320x180() {
        let font = crate::font::for_tests();
        assert!(font.width(HINT) <= 316, "dica longa: {}", font.width(HINT));
        for c in HINT.chars() {
            assert!(font.has(c), "falta '{c}' na fonte (HINT)");
        }
        for s in 0..STYLES {
            for label in ["Notável", "Categoria"] {
                let h = format!("{label} - {}", style_name(s));
                assert!(font.width(&h) <= SIDE_W, "cabeçalho longo: {h}");
                for c in h.chars() {
                    assert!(font.has(c), "falta '{c}' na fonte ({h})");
                }
            }
        }
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        for node in &data.tree.nodes {
            for line in font.wrap(&node.name, SIDE_W) {
                assert!(font.width(&line) <= SIDE_W, "{}", node.name);
            }
            for c in node.name.chars().chain(node.text.chars()) {
                if c != '\n' {
                    assert!(font.has(c), "falta '{c}' na fonte (casa {})", node.name);
                }
            }
        }
    }

    #[test]
    fn tree_takes_paths_cycles_branches_supports_mouse_and_saves_immediately() {
        let dir = std::env::temp_dir().join(format!("laminas-treebook-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = crate::root();
        let (data, lands, texts) = (
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
            crate::load_texts(&root).unwrap(),
        );
        let mut app = App::new(data.clone(), lands.clone(), texts.clone(), dir.clone());
        for action in [
            MenuAction::Confirm,
            MenuAction::Confirm,
            MenuAction::Confirm,
            MenuAction::Confirm,
            MenuAction::Confirm,
        ] {
            app.act(action);
        }
        assert_eq!(app.screen, crate::screens::Screen::Playing);
        {
            let p = &mut app.session.as_mut().unwrap().world.player;
            while p.points < 10 {
                p.gain_xp(100);
            }
        }
        let start_points = app.session.as_ref().unwrap().world.player.points;

        // Tab 4 vezes chega em Árvore (Mochila -> Equipamento -> Skills -> Árvore).
        for _ in 0..4 {
            app.act(MenuAction::Inventory);
        }
        assert_eq!(app.screen, crate::screens::Screen::Tree);
        assert!(!app.tree.zoom_far);
        app.act(MenuAction::More);
        assert!(app.tree.zoom_far);
        app.act(MenuAction::More);
        assert!(!app.tree.zoom_far);

        // Q/R em zoom perto percorre todos os ramos ligados ao portão inicial.
        let gate = NodeId::gate(0);
        app.tree.cursor = gate;
        let expected_neighbors = neighbors_clockwise(&data.tree, gate);
        let mut visited = Vec::new();
        for _ in 0..expected_neighbors.len() {
            app.act(MenuAction::Next);
            visited.push(app.tree.cursor);
        }
        assert_eq!(visited, expected_neighbors);

        // Realçar percorre os 30 status + 9 categorias e volta para None.
        assert_eq!(app.tree.highlight, None);
        for i in 0..Highlight::count() {
            app.act(MenuAction::Filter);
            assert_eq!(app.tree.highlight, Highlight::from_index(i));
        }
        app.act(MenuAction::Filter);
        assert_eq!(app.tree.highlight, None);

        // Tentar devolver o portão inicial recusa com mensagem.
        app.tree.cursor = gate;
        app.act(MenuAction::Confirm);
        assert!(!app.tree.note.is_empty());

        // Vai até a notável do cluster principal do Ronin e pega o caminho inteiro.
        let target = NodeId::main_cluster(0, 2);
        app.tree.cursor = target;
        let cost = app.session.as_ref().unwrap().world.path_to(target).unwrap().len();
        app.act(MenuAction::Confirm);
        {
            let p = &app.session.as_ref().unwrap().world.player;
            assert_eq!(p.tree_nodes().len(), cost);
            assert_eq!(p.points, start_points - cost as u32);
        }
        // Salvou imediatamente no disco.
        let reloaded = App::new(data.clone(), lands.clone(), texts.clone(), dir.clone());
        assert!(reloaded.has_save());

        // Mouse: clicar em um nó não pego perto da câmera pega ele imediatamente.
        app.tree.snap(&app.session.as_ref().unwrap().world);
        let next_node = NodeId::main_cluster(0, 4);
        let screen_pt = world_to_screen(data.tree.node(next_node).pos, app.tree.cam, NEAR_SCALE);
        app.tree_mouse(MouseInput {
            pos: screen_pt,
            left_clicked: true,
            ..Default::default()
        });
        assert!(app.session.as_ref().unwrap().world.player.taken(next_node));

        // Devolver tudo pede confirmação; com fragmentos limpa tudo e salva.
        app.act(MenuAction::Erase);
        assert_eq!(app.tree.confirm_reset, Some(0));
        app.act(MenuAction::Confirm); // Voltar
        assert_eq!(app.tree.confirm_reset, None);
        app.session.as_mut().unwrap().world.player.workshop.fragments = 80;
        app.act(MenuAction::Erase);
        app.act(MenuAction::Right); // Devolver
        app.act(MenuAction::Confirm);
        assert_eq!(app.session.as_ref().unwrap().world.player.tree_nodes().len(), 0);
        assert_eq!(app.session.as_ref().unwrap().world.player.points, start_points);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
