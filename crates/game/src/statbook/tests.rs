use std::path::PathBuf;

use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, GearId, Slot};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::tree::NodeId;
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
    assert_eq!(ROWS, 30);
    assert_eq!(kind_at(0), Some(AffixKind::Edge));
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
    // Uma casa de vida da árvore, que aparece como "Árvore".
    let house = NodeId::arm_vit(0);
    w.player.points = w.path_to(house).unwrap().len() as u32;
    w.take_node(house).unwrap();
    let list = told(&w, AffixKind::Life);
    let helm = w.player.worn(Slot::Helm).unwrap().power(&data.loot);
    let base = data.class(ClassId::Ronin).base_hp;
    assert_eq!(list[0], ("Classe e nível".into(), format!("{base}")));
    let tree = w.player.stat(AffixKind::Life) - 0.08;
    assert!(tree > 0.0);
    let share = format!("+{}", percent_text(tree));
    assert!(list.contains(&("Árvore".into(), share)), "{list:?}");
    let name = crate::spoils::name_of(wear(Slot::Helm), &data).to_string();
    assert!(list.contains(&(name, format!("+{helm} +8%"))), "{list:?}");
    let boon = texts().boon(Boon::ThickBlood).name.clone();
    assert!(list.contains(&(boon, "+15".into())), "{list:?}");
    let total = (base + helm + 15.0) * (1.08 + tree);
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
    assert_eq!(visible(0)[0], Entry::Group("GOLPES"));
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
        Screen::Tree,
        Screen::Status,
        Screen::Playing,
    ];
    for page in pages {
        app.act(MenuAction::Inventory);
        assert_eq!(app.screen, page);
    }
    for leave in [MenuAction::Back, MenuAction::Pause] {
        for _ in 0..5 {
            app.act(MenuAction::Inventory);
        }
        assert_eq!(app.screen, Screen::Status);
        app.act(leave);
        assert_eq!(app.screen, Screen::Playing);
    }
}

#[test]
fn nothing_is_spent_here() {
    use MenuAction::*;
    let (_dir, mut app) = started("pontos");
    app.session.as_mut().unwrap().world.player.points = 4;
    for _ in 0..5 {
        app.act(Inventory);
    }
    assert_eq!((&app.screen, app.cursor), (&Screen::Status, 0));
    for action in [Confirm, Right, Confirm, Down, Confirm] {
        app.act(action);
    }
    let session = app.session.as_ref().unwrap();
    let p = &session.world.player;
    assert_eq!((p.points, p.tree_nodes().len()), (4, 0));
    assert_eq!(app.cursor, 1);
}

#[test]
fn the_arrows_reach_every_row_and_the_shoulders_jump_the_groups() {
    use MenuAction::*;
    let (_dir, mut app) = started("setas");
    for _ in 0..5 {
        app.act(Inventory);
    }
    let mut seen = vec![false; ROWS];
    for _ in 0..ROWS {
        seen[app.cursor] = true;
        app.act(Down);
    }
    assert!(seen.iter().all(|&s| s), "{seen:?}");
    assert_eq!(app.cursor, 0, "do último volta ao primeiro");
    app.act(Up);
    assert_eq!(kind_at(app.cursor), Some(AffixKind::Luck));
    app.cursor = 0;
    for (_, kinds) in GROUPS.iter().skip(1) {
        app.act(Next);
        assert_eq!(kind_at(app.cursor), Some(kinds[0]));
    }
    app.act(Previous);
    assert_eq!(kind_at(app.cursor), Some(GROUPS[3].1[0]));
}

#[test]
fn the_key_that_turns_the_page_keeps_the_cursor() {
    let (_dir, mut app) = started("pagina");
    for _ in 0..5 {
        app.act(MenuAction::Inventory);
    }
    app.act(MenuAction::Down);
    app.act(MenuAction::More);
    app.act(MenuAction::More);
    assert_eq!((app.cursor, app.page), (1, 2));
    app.act(MenuAction::Down);
    assert_eq!((app.cursor, app.page), (2, 0), "mudar de linha volta à primeira");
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
