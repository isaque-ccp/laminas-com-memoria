//! O baú do chefe: as peças já são do jogador, e aqui ele escolhe o que vira fragmentos.

#[cfg(test)]
use laminas_core::blades::Blade;
#[cfg(test)]
use laminas_core::loot::Charm;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::gear::Gear;
use laminas_core::loot::{CharmKind, Rarity, Reward, Treasure};
use laminas_core::orb::OrbKind;
use laminas_core::player::Player;
use laminas_core::workshop::Item;
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::app::App;
use crate::audio::Sfx;
use crate::camera::{VIEW_H, VIEW_W};
use crate::craft;
use crate::font::Font;
use crate::gauges::{self, Trade};
use crate::hud::{self, DARK, FADED, GOLD, LIFE, ORANGE, PAPER};
use crate::screens::MenuAction;
use crate::spoils::{self, Card};
use crate::sprites::Sprites;

const MIDDLE: f32 = VIEW_W / 2.0;
/// Distância entre os ícones da fila: cabem sete lado a lado.
const GAP: f32 = 40.0;
const ROW: f32 = 23.0;
/// As auras são feitas para o chão; aqui encolhem para não cobrir o título nem a ficha.
const AURA: f32 = 0.62;
pub(crate) const SHEET: Rect = Rect {
    x: 20.0,
    y: 36.0,
    w: 280.0,
    h: 133.0,
};
/// Com orbes no baú, a ficha encolhe e eles ficam em uma coluna à direita.
pub(crate) const NARROW: Rect = Rect { x: 4.0, y: 36.0, w: 224.0, h: 133.0 };
pub(crate) const ORBS: Rect = Rect { x: 230.0, y: 36.0, w: 88.0, h: 133.0 };
const HINT: &str = "←→ escolhe   X reciclar   E concluir   Esc guarda tudo";

/// O que está marcado para reciclar. Começa tudo como "Guardar".
#[derive(Default)]
pub struct Choice {
    /// Índices das recompensas, na ordem em que foram marcadas.
    pub refused: Vec<usize>,
}

impl Choice {
    /// Um comando na tela do baú. Quem chama fecha a tela em `Confirm` e `Back`.
    pub fn act(
        &mut self,
        cursor: &mut usize,
        t: &Treasure,
        world: &mut World,
        action: MenuAction,
    ) -> Option<Sfx> {
        let n = t.rewards.len().max(1);
        match action {
            MenuAction::Left => *cursor = (*cursor + n - 1) % n,
            MenuAction::Right => *cursor = (*cursor + 1) % n,
            MenuAction::Erase => {
                if self.refused.contains(cursor) {
                    self.refused.retain(|i| i != cursor);
                } else if self.can_refuse(world, t, *cursor) {
                    self.refused.push(*cursor);
                } else {
                    return None;
                }
                return Some(Sfx::Block);
            }
            MenuAction::Back => {
                world.refuse(t, &[]);
            }
            MenuAction::Confirm => {
                let result = world.refuse(t, &self.refused);
                return (result.copies > 0).then_some(Sfx::Shatter);
            }
            _ => {}
        }
        None
    }

    fn can_refuse(&self, world: &World, t: &Treasure, at: usize) -> bool {
        let mut all = self.refused.clone();
        all.push(at);
        world.refusal(t, &all).0.contains(&at)
    }
}

/// A peça como está agora. Se ela já saiu da mochila, só o que o baú lembra.
fn gear_of(player: &Player, reward: &Reward) -> Gear {
    let found = player.gear_by(reward.piece).cloned();
    found.unwrap_or_else(|| Gear::plain(0, reward.item, reward.rarity))
}

/// Com o que comparar: a arma que estava na mão ou a peça vestida no mesmo espaço, sem contar as
/// peças deste baú, que já estão na mochila.
fn against(player: &Player, gear: &Gear, t: &Treasure) -> Option<Gear> {
    let given = |id| t.rewards.iter().any(|r| r.piece == id);
    if let Some(slot) = gear.item.slot() {
        return player.worn(slot).filter(|g| !given(g.id)).cloned();
    }
    let hands = std::iter::once(player.sword()).chain(player.equipped);
    let held = hands.flatten().filter_map(|id| player.gear_of(id).cloned());
    let mut all = spoils::rival(player, gear).into_iter().chain(held);
    all.find(|other| !given(other.id))
}

/// O que a ficha diz sobre guardar ou reciclar.
fn verdict(world: &World, t: &Treasure, choice: &Choice, at: usize) -> String {
    let reward = &t.rewards[at];
    let gone = world.player.gear_by(reward.piece).is_none();
    let text = if gone {
        "Já não está na mochila".into()
    } else if reward.first {
        "Guardar (a primeira fica)".into()
    } else if choice.refused.contains(&at) {
        let value = gear_of(&world.player, reward).rarity.value();
        format!("Reciclar +{value}")
    } else if choice.can_refuse(world, t, at) {
        "Guardar".into()
    } else {
        "Guardar (protegida)".into()
    };
    if reward.lucky {
        format!("Fortuna!   {text}")
    } else {
        text
    }
}

fn total(world: &World, t: &Treasure, choice: &Choice) -> String {
    let extra = world.refusal(t, &choice.refused).1.fragments;
    let all = t.fragments.saturating_add(extra);
    if extra > 0 {
        format!("+{all} fragmentos ({extra} reciclando)")
    } else {
        format!("+{all} fragmentos")
    }
}

/// Um baú com as sete peças, para as fotos e os testes. As peças são entregues de verdade.
pub fn sample(world: &mut World) -> Treasure {
    use CharmKind::Shell;
    use laminas_core::gear::{Family, Slot};
    use Rarity::*;
    use SwordId::{Aticador, FioDaForja, Juramento};
    let pieces = [
        (Item::Weapon(Juramento), Legendary),
        (Item::Amulet(Shell), Rare),
        (Item::Wear(Slot::Ring, Family::Forge), Epic),
        (Item::Wear(Slot::Glove, Family::Forge), Mythic),
        (Item::Amulet(Shell), Epic),
        (Item::Weapon(Aticador), Celestial),
        (Item::Weapon(FioDaForja), Epic),
    ];
    let rewards = pieces.map(|(item, rarity)| world.grant(item, rarity, rarity == Celestial));
    let orbs = vec![OrbKind::Void, OrbKind::Void, OrbKind::Essence(Family::Forge), OrbKind::Curse];
    for &orb in &orbs {
        world.player.orbs.add(orb, 1);
    }
    Treasure {
        orbs,
        boss: EnemyKind::Bragar,
        rewards: rewards.into(),
        fragments: 22,
    }
}

fn small_aura(x: f32, y: f32, grade: Rarity, age: u32) {
    let center = vec3(x, y, 0.0);
    let shrink = Mat4::from_translation(center)
        * Mat4::from_scale(vec3(AURA, AURA, 1.0))
        * Mat4::from_translation(-center);
    // A pilha de matrizes só muda o que é desenhado entre o empilhar e o tirar.
    unsafe { get_internal_gl().quad_gl.push_model_matrix(shrink) };
    spoils::aura(x, y, grade, age);
    unsafe { get_internal_gl().quad_gl.pop_model_matrix() };
}

fn coffer(x: f32, y: f32, open: bool) {
    let metal = Color::new(0.63, 0.36, 0.13, 1.0);
    let wood = Color::new(0.45, 0.14, 0.16, 1.0);
    let lid = y - if open { 15.0 } else { 9.0 };
    for (top, h) in [(lid, 9.0), (y, 13.0)] {
        draw_rectangle(x - 20.0, top - 1.0, 40.0, h + 2.0, DARK);
        draw_rectangle(x - 19.0, top, 38.0, h, metal);
        draw_rectangle(x - 18.0, top + 1.0, 36.0, h - 3.0, wood);
        for dx in [-15.0, 12.0] {
            draw_rectangle(x + dx, top, 3.0, h, GOLD);
        }
        draw_rectangle(x - 18.0, top, 36.0, 1.0, GOLD);
        for dx in [-14.0, 13.0] {
            draw_rectangle(x + dx, top + 3.0, 1.0, 1.0, metal);
        }
        draw_rectangle(x - 12.0, top + 2.0, 24.0, 1.0, Color { a: 0.35, ..ORANGE });
        draw_rectangle(
            x - 12.0,
            top + h - 4.0,
            24.0,
            1.0,
            Color { a: 0.38, ..DARK },
        );
    }
    draw_rectangle(x - 4.0, y - 3.0, 8.0, 8.0, GOLD);
    draw_rectangle(x - 1.0, y - 1.0, 2.0, 4.0, DARK);
}

/// A luz e as faíscas do baú aberto.
fn burst_out(x: f32, y: f32, tint: Color, burst: f32) {
    draw_rectangle(x - 18.0, y - 6.0, 36.0, 5.0, tint);
    for i in 0..21 {
        let dy = i as f32;
        let a = (1.0 - dy / 21.0) * (0.54 - 0.27 * burst);
        let (left, wide) = (x - 17.0 - dy * 0.5, 34.0 + dy);
        draw_rectangle(left, y - 6.0 - dy, wide, 1.0, Color { a, ..tint });
    }
    for n in 0..34 {
        let a = n as f32 * 2.39996;
        let d = (20.0 + ((n * 17) % 49) as f32) * burst;
        let color = Color {
            a: 1.0 - burst * 0.75,
            ..tint
        };
        draw_rectangle(
            x + a.cos() * d,
            y - 5.0 + a.sin() * d * 0.62,
            1.5,
            1.5,
            color,
        );
    }
}

/// Os orbes do baú, um por linha, com quantos vieram de cada.
pub(crate) fn orb_rows(orbs: &[OrbKind]) -> Vec<(OrbKind, usize)> {
    OrbKind::ALL
        .into_iter()
        .map(|kind| (kind, orbs.iter().filter(|&&o| o == kind).count()))
        .filter(|&(_, n)| n > 0)
        .collect()
}

/// A altura da coluna com tantas linhas.
fn orbs_height(rows: usize) -> f32 {
    16.0 + rows as f32 * 11.0
}

fn orbs(font: &Font, sprites: &Sprites, got: &[OrbKind]) {
    let rows = orb_rows(got);
    let height = orbs_height(rows.len());
    draw_rectangle(ORBS.x, ORBS.y, ORBS.w, height, Color { a: 0.93, ..DARK });
    font.draw("Orbes", ORBS.x + 4.0, ORBS.y + 1.0, GOLD);
    for (i, (kind, n)) in rows.into_iter().enumerate() {
        let y = ORBS.y + 13.0 + i as f32 * 11.0;
        craft::icon(sprites, kind, ORBS.x + 7.0, y + 4.0, 1.0);
        font.draw(craft::short(kind), ORBS.x + 14.0, y, PAPER);
        if n > 1 {
            let count = format!("x{n}");
            font.draw(&count, ORBS.right() - 2.0 - font.width(&count) as f32, y, PAPER);
        }
    }
}

pub fn draw(app: &App, font: &Font, sprites: &Sprites, t: &Treasure, age: u32) {
    let Some(session) = &app.session else { return };
    let world = &session.world;
    let open = age >= 24;
    let burst = (age.saturating_sub(24) as f32 / 24.0).min(1.0);
    let ready = burst >= 0.8;
    draw_rectangle(0.0, 0.0, VIEW_W, VIEW_H, Color { a: 0.77, ..DARK });
    let best = t.rewards.iter().map(|r| r.rarity).max();
    let best = best.unwrap_or(Rarity::Common);
    let title = if ready && best == Rarity::Celestial {
        "Relíquia celestial!".into()
    } else {
        format!("Baú de {}", app.data.enemy(t.boss).name)
    };
    font.draw(&title, 4.0, 0.0, GOLD);

    let shaking = app.settings.shake && best >= Rarity::Mythic && (24..34).contains(&age);
    let x = MIDDLE
        + if shaking {
            (age as f32 * 2.1).sin() * 2.0
        } else {
            0.0
        };
    let y = 90.0 - (1.0 - (age as f32 / 17.0).min(1.0)).powi(2) * 23.0;
    if !ready {
        coffer(x, y, open);
    }
    if !open {
        return;
    }
    if !ready {
        burst_out(x, y, hud::rarity_color(best), burst);
    }

    // As peças saem do baú e param na fila.
    let fly = 1.0 - (1.0 - burst).powi(2);
    let middle = (t.rewards.len() as f32 - 1.0) / 2.0;
    for (i, reward) in t.rewards.iter().enumerate() {
        let px = x + (i as f32 - middle) * GAP * fly;
        let py = y + (ROW - y) * fly;
        let color = hud::rarity_color(reward.rarity);
        small_aura(px, py, reward.rarity, age);
        draw_circle(px, py, 10.0, DARK);
        draw_circle(px, py, 9.0, Color { a: 0.2, ..color });
        draw_circle_lines(px, py, 10.0, 1.0, color);
        let piece = app.session.as_ref().and_then(|s| s.world.player.gear_by(reward.piece));
        let origin = piece.and_then(|g| g.origin);
        if piece.is_some_and(|g| g.trades_life()) {
            gauges::ether_glow(sprites, reward.item, (px, py), 1.0, app.clock);
        }
        hud::item_icon(sprites, (reward.item, origin), (px, py), 1.0);
        if !ready {
            continue;
        }
        if app.chest.refused.contains(&i) {
            draw_circle(px, py, 10.0, Color { a: 0.65, ..DARK });
            draw_line(px - 6.0, py - 6.0, px + 6.0, py + 6.0, 2.0, LIFE);
            draw_line(px - 6.0, py + 6.0, px + 6.0, py - 6.0, 2.0, LIFE);
        }
        if i == app.cursor {
            draw_rectangle_lines(px - 14.0, py - 11.5, 28.0, 23.0, 2.0, PAPER);
            draw_triangle(
                vec2(px - 3.0, SHEET.y),
                vec2(px + 3.0, SHEET.y),
                vec2(px, SHEET.y - 3.0),
                PAPER,
            );
        }
    }
    if !ready {
        return;
    }
    let area = if t.orbs.is_empty() { SHEET } else { NARROW };
    if !t.orbs.is_empty() {
        orbs(font, sprites, &t.orbs);
    }
    let sum = total(world, t, &app.chest);
    font.draw(&sum, VIEW_W - 4.0 - font.width(&sum) as f32, 0.0, GOLD);
    if let Some(reward) = t.rewards.get(app.cursor) {
        let gear = gear_of(&world.player, reward);
        let old = against(&world.player, &gear, t);
        let footer = verdict(world, t, &app.chest, app.cursor);
        let card = Card {
            gear: &gear,
            against: old.as_ref(),
            set: spoils::set_count(&world.player, &gear),
            trade: Trade::of(&world.player, &world.data.loot, &gear, old.as_ref()),
            worn: world.player.bonus.sheet,
            // O amuleto novo já é anunciado pela ficha, com o gênero certo.
            new: reward.first,
            footer: &[&footer],
            progress: None,
            page: app.page,
        };
        spoils::sheet(&card, &app.data, font, area);
    }
    font.centered(HINT, MIDDLE, VIEW_H - 11.0, FADED);
}

#[cfg(test)]
mod tests {
    use laminas_core::data::ClassId;

    use super::*;

    fn world() -> World {
        let root = crate::root();
        let data = crate::load_data(&root).unwrap();
        World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1)
    }

    #[test]
    fn sample_includes_a_ring_and_a_glove() {
        use laminas_core::gear::{Family, Slot};
        let t = sample(&mut world());
        assert_eq!(t.rewards.len(), 7);
        assert_eq!(t.rewards[2].item, Item::Wear(Slot::Ring, Family::Forge));
        assert_eq!(t.rewards[3].item, Item::Wear(Slot::Glove, Family::Forge));
    }

    #[test]
    fn the_first_weapon_in_an_empty_hand_is_not_compared_with_itself() {
        let mut w = world();
        w.player.owned.clear();
        w.player.equipped = [None; 2];
        let t = sample(&mut w);
        let first = gear_of(&w.player, &t.rewards[0]);
        w.player.equipped = [first.sword(), None];
        assert_eq!(against(&w.player, &first, &t), None);
        // Nem com outra do mesmo baú, que foi para a outra mão.
        w.player.equipped = [first.sword(), Some(SwordId::FioDaForja)];
        assert_eq!(against(&w.player, &first, &t), None);
        // Com uma que já era do jogador, sim.
        w.collect_blade(
            Blade {
                id: SwordId::Agulha,
                rarity: Rarity::Rare,
            },
            &mut Vec::new(),
        );
        w.player.equipped = [first.sword(), Some(SwordId::Agulha)];
        let other = against(&w.player, &first, &t).unwrap();
        assert_eq!(other.sword(), Some(SwordId::Agulha));
    }

    #[test]
    fn an_amulet_is_compared_with_the_one_the_player_already_had() {
        let mut w = world();
        let t = sample(&mut w);
        let rare = gear_of(&w.player, &t.rewards[1]);
        // O outro do mesmo tipo veio neste baú: o jogador não tinha nenhum.
        assert_eq!(against(&w.player, &rare, &t), None);

        let mut w = world();
        let kind = CharmKind::Shell;
        let mine = Charm {
            kind,
            rarity: Rarity::Common,
        };
        w.collect(mine, &mut Vec::new());
        let t = sample(&mut w);
        let other = against(&w.player, &rare, &t).unwrap();
        assert_eq!(other.rarity, Rarity::Common);
    }

    #[test]
    fn worn_pieces_compare_with_current_slot_and_never_same_chest() {
        use laminas_core::gear::{Family, Slot};
        let mut w = world();
        let mut helm = w.roll_gear(Item::Wear(Slot::Helm, Family::Forge), Rarity::Common);
        helm.ethereal = false;
        let amulet = w.roll_gear(Item::Amulet(CharmKind::Fang), Rarity::Common);
        w.collect_gear(helm.clone(), &mut Vec::new());
        w.collect_gear(amulet.clone(), &mut Vec::new());
        let rewards = vec![
            w.grant(Item::Wear(Slot::Helm, Family::Blood), Rarity::Epic, false),
            w.grant(Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare, false),
            w.grant(Item::Wear(Slot::Glove, Family::Blood), Rarity::Epic, false),
            w.grant(Item::Amulet(CharmKind::Shell), Rarity::Rare, false),
        ];
        let t = Treasure {
            orbs: vec![],
            boss: EnemyKind::Bragar,
            rewards,
            fragments: 20,
        };
        let new_helm = gear_of(&w.player, &t.rewards[0]);
        let glove_a = gear_of(&w.player, &t.rewards[1]);
        let glove_b = gear_of(&w.player, &t.rewards[2]);
        let new_amulet = gear_of(&w.player, &t.rewards[3]);
        assert_eq!(against(&w.player, &new_helm, &t), Some(helm));
        // Espaço da luva está vazio: não compara com a outra luva do mesmo baú.
        assert_eq!(against(&w.player, &glove_a, &t), None);
        assert_eq!(against(&w.player, &glove_b, &t), None);
        // Amuleto compara com o que está vestido agora, mesmo sendo de outro tipo.
        assert_eq!(against(&w.player, &new_amulet, &t), Some(amulet));
    }

    #[test]
    fn x_only_marks_what_can_be_recycled_and_the_total_follows() {
        let mut w = world();
        let t = sample(&mut w);
        let mut choice = Choice::default();
        let mut cursor = 0;
        assert_eq!(total(&w, &t, &choice), "+22 fragmentos");
        choice.act(&mut cursor, &t, &mut w, MenuAction::Erase);
        assert!(choice.refused.is_empty(), "a primeira fica");
        choice.act(&mut cursor, &t, &mut w, MenuAction::Left);
        assert_eq!(cursor, 6);
        for _ in 0..4 {
            choice.act(&mut cursor, &t, &mut w, MenuAction::Right);
        }
        assert_eq!(cursor, 3);
        choice.act(&mut cursor, &t, &mut w, MenuAction::Erase);
        assert_eq!(choice.refused, [3]);
        assert_eq!(verdict(&w, &t, &choice, 3), "Reciclar +350");
        assert_eq!(total(&w, &t, &choice), "+372 fragmentos (350 reciclando)");
        choice.act(&mut cursor, &t, &mut w, MenuAction::Erase);
        assert!(choice.refused.is_empty());
        assert!(verdict(&w, &t, &choice, 5).starts_with("Fortuna!"));
    }

    #[test]
    fn a_chest_with_orbs_shows_them_beside_a_narrower_sheet() {
        let font = crate::font::for_tests();
        let w = world();
        let data = w.data.clone();
        assert!(NARROW.right() <= ORBS.x && ORBS.right() <= VIEW_W);
        // Cinco orbes diferentes é o máximo de um baú; aqui, todos os nomes.
        for orb in OrbKind::ALL {
            let end = ORBS.x + 14.0 + font.width(craft::short(orb)) as f32;
            assert!(end + 2.0 + font.width("x5") as f32 + 2.0 <= ORBS.right(), "{orb:?}");
        }
        assert!(orbs_height(5) <= ORBS.h);
        let max = (NARROW.w - 8.0) as u32;
        for (gear, old) in spoils::tests::every_piece(&data) {
            let set = gear.item.realm().map(|_| 3);
            let card = Card {
                gear: &gear,
                against: old.as_ref(),
                set,
                trade: spoils::tests::trade_of(&gear, old.as_ref()),
                worn: Default::default(),
                new: true,
                footer: &["Fortuna!   Guardar (a primeira fica)"],
                progress: None,
                page: 0,
            };
            let (pages, height) = spoils::every_page(&card, &data, &font, NARROW);
            assert!(NARROW.y + height <= VIEW_H - 11.0, "{gear:?} vs {old:?}: {height}");
            for row in pages.concat() {
                assert!(spoils::row_width(&font, &row) <= max, "{row:?} em {gear:?}");
            }
        }
        let got = [OrbKind::Curse, OrbKind::Void, OrbKind::Void];
        assert_eq!(orb_rows(&got), [(OrbKind::Void, 2), (OrbKind::Curse, 1)]);
    }

    #[test]
    fn every_chest_sheet_fits_above_the_hint() {
        let font = crate::font::for_tests();
        assert!(font.width(HINT) < VIEW_W as u32 - 4);
        let mut w = world();
        let data = w.data.clone();
        // A pior ficha: duas celestiais de níveis diferentes sem status em comum além do possível.
        for _ in 0..300 {
            let gear = w.roll_at(Item::Weapon(SwordId::Aticador), Rarity::Celestial, None, 28);
            let old = w.roll_at(Item::Weapon(SwordId::FioDaForja), Rarity::Celestial, None, 12);
            let card = Card {
                gear: &gear,
                against: Some(&old),
                set: None,
                trade: None,
                worn: Default::default(),
                new: true,
                footer: &["Fortuna!   Guardar (a primeira fica)"],
                progress: None,
                page: 0,
            };
            // Com a ficha em mais de uma página, o que se confere vale para todas juntas.
            let (pages, height) = spoils::every_page(&card, &data, &font, SHEET);
            let rows = pages.concat();
            assert!(rows.iter().any(|row| row.text.contains("Nv 28")), "{rows:?}");
            assert!(rows.iter().any(|row| row.tone == spoils::Tone::Rival && row.text.contains("Nv 12")), "{rows:?}");
            for tone in [spoils::Tone::Rival, spoils::Tone::Detail] {
                assert!(rows.iter().any(|row| row.tone == tone), "falta {tone:?}");
            }
            assert!(SHEET.y + height <= VIEW_H - 11.0, "{height}");
        }
        // Todas as vinte peças de armadura e anel e os nove amuletos cabem no baú.
        let max = (SHEET.w - 8.0) as u32;
        for (gear, old) in spoils::tests::every_piece(&data) {
            if gear.sword().is_some() {
                continue;
            }
            let set = gear.item.realm().map(|_| 3);
            let card = Card {
                gear: &gear,
                against: old.as_ref(),
                set,
                trade: spoils::tests::trade_of(&gear, old.as_ref()),
                worn: Default::default(),
                new: matches!(gear.item, Item::Amulet(_)),
                footer: &["Fortuna!   Guardar (a primeira fica)"],
                progress: None,
                page: 0,
            };
            let (pages, height) = spoils::every_page(&card, &data, &font, SHEET);
            let rows = pages.concat();
            assert!(SHEET.y + height <= VIEW_H - 11.0, "{gear:?} vs {old:?}: {height}");
            assert_eq!(
                rows.iter().any(|r| r.tone == spoils::Tone::Detail),
                gear.effect.is_some(),
                "{gear:?} vs {old:?} sem o texto do efeito"
            );
            for row in &rows {
                assert!(spoils::row_width(&font, row) <= max, "{:?} em {gear:?}", row);
                let all = format!("{}{}{}", row.text, row.value, spoils::mark(row));
                for c in all.chars() {
                    assert!(font.has(c), "falta '{c}' em {all}");
                }
            }
        }
    }
}
