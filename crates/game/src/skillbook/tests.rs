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
    let w = world(&mut app);
    w.travel(Place::Edge, &mut Vec::new());
    w.player.pos = w.map.first(laminas_core::map::Marker::Den(0)).unwrap();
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
    assert!(next_mod(w).contains("Beira da Mata"));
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
