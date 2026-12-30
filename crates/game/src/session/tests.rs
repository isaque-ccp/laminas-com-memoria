use laminas_core::data::ClassId;
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::Action;

use super::*;

fn session() -> (Session, Texts) {
    let root = crate::root();
    let data = crate::load_data(&root).unwrap();
    let mut world = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
    world.player.facing = Dir8::Right;
    let pos = world.player.pos + vec2(18.0, 0.0);
    world.spawn(EnemyKind::Slime, pos);
    world.enemies[0].state = EnemyState::Recover { left: 1000 };
    (Session::new(world), crate::load_texts(&root).unwrap())
}

#[test]
fn class_fx_pavio_ice_waits_for_the_fuse_even_with_sound() {
    let (mut s, texts) = session();
    let p = &mut s.world.player;
    p.loadout.taught.push(SkillId::PrisaoDeGelo);
    p.put_skill(0, Some(SkillId::PrisaoDeGelo));
    p.mana = p.max_mana;
    p.loadout.mods.push(ModId::Pavio);
    assert!(s.world.fit(0, ModId::Pavio));
    let mut latch = Latch::default();
    latch.read(Input { skills: [true, false, false], ..Input::default() });
    for _ in 0..20 { s.tick(&mut latch, &texts); }
    assert!(s.world.fuse_mark().is_some());
    assert!(!s.fx.iter().any(|f| matches!(f.kind, FxKind::Blast { .. })));
    assert!(!s.sounds.contains(&Sfx::Shatter));
    for _ in 0..175 { s.tick(&mut latch, &texts); }
    assert!(s.fx.iter().any(|f| matches!(f.kind, FxKind::Blast { skill: SkillId::PrisaoDeGelo, .. })));
    assert!(s.sounds.contains(&Sfx::Shatter));
}

/// Uma peça com Área, vestida. Devolve quanto a skill passa a alcançar.
fn widened(s: &mut Session) -> f32 {
    use laminas_core::gear::{Affix, AffixKind};
    let item = Item::Amulet(laminas_core::loot::CharmKind::Fang);
    let mut gear = s.world.roll_gear(item, Rarity::Legendary);
    gear.affixes = vec![Affix { kind: AffixKind::Area, tier: 5, value: 150 }];
    gear.effect = None;
    let id = gear.id;
    s.world.collect_gear(gear, &mut Vec::new());
    assert!(s.world.wear(id) || s.world.player.wears(id));
    1.0 + s.world.player.stat(AffixKind::Area)
}

fn cast(s: &mut Session, texts: &Texts, skill: SkillId, pavio: bool, steps: u32) {
    let p = &mut s.world.player;
    p.loadout.taught.push(skill);
    p.put_skill(0, Some(skill));
    p.mana = p.max_mana;
    if pavio {
        p.loadout.mods.push(ModId::Pavio);
        assert!(s.world.fit(0, ModId::Pavio));
    }
    let mut latch = Latch::default();
    latch.read(Input { skills: [true, false, false], ..Input::default() });
    for _ in 0..steps {
        s.tick(&mut latch, texts);
    }
}

#[test]
fn the_drawings_of_area_skills_grow_with_area() {
    use laminas_core::skill::{CHUVA_RADIUS, TREMOR_RADIUS};
    let (mut s, texts) = session();
    let grow = widened(&mut s);
    assert!(grow > 1.1);
    cast(&mut s, &texts, SkillId::Tremor, false, 1);
    let quake = |f: &Fx| match f.kind {
        FxKind::Quake { radius } => Some(radius),
        _ => None,
    };
    let mut seen = None;
    for _ in 0..120 {
        seen = seen.or_else(|| s.fx.iter().find_map(quake));
        s.tick(&mut Latch::default(), &texts);
    }
    assert_eq!(seen, Some(TREMOR_RADIUS * grow));

    for pavio in [false, true] {
        let (mut s, texts) = session();
        let grow = widened(&mut s);
        cast(&mut s, &texts, SkillId::PrisaoDeGelo, pavio, 1);
        let mut seen = None;
        for _ in 0..220 {
            if let Some(mark) = s.world.fuse_mark() {
                assert_eq!(mark.grow, grow, "a marca do Pavio");
            }
            seen = seen.or_else(|| {
                s.fx.iter().find_map(|f| match f.kind {
                    FxKind::Blast { grow, .. } => Some(grow),
                    _ => None,
                })
            });
            s.tick(&mut Latch::default(), &texts);
        }
        assert_eq!(seen, Some(grow), "pavio {pavio}");
    }

    let (mut s, texts) = session();
    let grow = widened(&mut s);
    let mut radii = Vec::new();
    cast(&mut s, &texts, SkillId::ChuvaDeFlechas, true, 1);
    for _ in 0..260 {
        s.tick(&mut Latch::default(), &texts);
        radii.extend(s.fx.iter().filter_map(|f| match f.kind {
            FxKind::Class(Flash::Rain(radius, _)) => Some(radius),
            _ => None,
        }));
    }
    assert!(!radii.is_empty());
    assert!(radii.iter().all(|&r| (r - CHUVA_RADIUS * grow).abs() < 0.01), "{radii:?}");
}

#[test]
fn an_orb_on_the_floor_comes_to_the_player_with_its_name_and_sound() {
    use laminas_core::orb::OrbKind;
    let (mut s, texts) = session();
    s.world.enemies.clear();
    let near = s.world.player.pos + vec2(0.0, 30.0);
    s.world.let_fall(Prize::Craft(OrbKind::Curse), near);
    let mut latch = Latch::default();
    for _ in 0..120 {
        s.tick(&mut latch, &texts);
    }
    assert_eq!(s.world.player.orbs.count(OrbKind::Curse), 1);
    assert!(s.save_due);
    let toasts: Vec<&str> = s.toasts.iter().map(|(t, _)| t.as_str()).collect();
    assert!(toasts.contains(&"Orbe Maldito (x1)"), "{toasts:?}");
    assert!(s.sounds.contains(&Sfx::DropMythic), "{:?}", s.sounds);
}

fn light() -> Input {
    Input {
        light: true,
        ..Input::default()
    }
}

#[test]
fn a_hit_freezes_three_steps_without_losing_the_next_command() {
    let (mut s, texts) = session();
    let mut latch = Latch::default();
    latch.read(light());
    while s.world.enemies[0].hp == 30.0 {
        s.tick(&mut latch, &texts);
        latch.read(Input::default());
    }
    assert_eq!(s.sounds, [Sfx::Swing, Sfx::Hit]);
    let Action::Attack(at_hit) = s.world.player.action.clone() else {
        panic!("sem golpe")
    };
    latch.read(light());
    latch.read(Input::default());
    for _ in 0..3 {
        s.tick(&mut latch, &texts);
        assert_eq!(s.world.player.action, Action::Attack(at_hit.clone()));
    }
    for _ in 0..18 {
        s.tick(&mut latch, &texts);
    }
    let Action::Attack(next) = &s.world.player.action else {
        panic!("perdeu o comando")
    };
    assert_eq!(next.mv, Move::Light(2));
}

#[test]
fn toasts_and_cards_say_where_a_traveler_weapon_was_born() {
    use laminas_core::lands::Realm;
    let (mut s, texts) = session();
    let item = Item::Weapon(SwordId::FimDeTarde);
    let gear = s.world.roll_at(item, Rarity::Epic, Some(Realm::Venom), 24);
    s.world.let_fall(Prize::Gear(gear), s.world.player.pos + vec2(0.0, 60.0));
    s.tick(&mut Latch::default(), &texts);
    let dropped = s.reveals.last().unwrap();
    assert_eq!((dropped.origin, dropped.level, dropped.collected), (Some(Realm::Venom), 24, false));
    let gear = s.world.roll_at(item, Rarity::Rare, Some(Realm::Forge), 14);
    let mut events = Vec::new();
    s.world.collect_gear(gear, &mut events);
    for event in events {
        s.react(event, &texts);
    }
    let picked = s.reveals.last().unwrap();
    assert_eq!((picked.origin, picked.level, picked.collected), (Some(Realm::Forge), 14, true));
    s.react(Event::SwordFound(SwordId::FimDeTarde), &texts);
    let toast = &s.toasts.last().unwrap().0;
    assert_eq!(toast, "Você encontrou Fim de Tarde da Forja");
}

/// Duas cópias da mesma arma no chão: pegar a de um tema não marca o cartão da outra.
#[test]
fn picking_one_theme_leaves_the_card_of_the_other_alone() {
    use laminas_core::lands::Realm;
    let (mut s, texts) = session();
    let item = Item::Weapon(SwordId::FimDeTarde);
    let mut gear = s.world.roll_at(item, Rarity::Rare, Some(Realm::Venom), 14);
    gear.ethereal = false;
    s.world.let_fall(Prize::Gear(gear), s.world.player.pos + vec2(0.0, 60.0));
    s.tick(&mut Latch::default(), &texts);
    let mut gear = s.world.roll_at(item, Rarity::Rare, Some(Realm::Forge), 14);
    gear.ethereal = false;
    let mut events = Vec::new();
    s.world.collect_gear(gear, &mut events);
    for event in events {
        s.react(event, &texts);
    }
    let cards: Vec<_> = s.reveals.iter().map(|r| (r.origin, r.collected)).collect();
    assert_eq!(cards, [(Some(Realm::Venom), false), (Some(Realm::Forge), true)]);
}

#[test]
fn an_ethereal_piece_picked_into_an_empty_slot_says_it_waits_in_the_bag() {
    use laminas_core::gear::{Family, Slot};
    let (mut s, texts) = session();
    let pick = |s: &mut Session, family, ethereal| {
        let mut gear = s.world.roll_gear(Item::Wear(Slot::Glove, family), Rarity::Epic);
        gear.ethereal = ethereal;
        let mut events = Vec::new();
        s.world.collect_gear(gear, &mut events);
        s.toasts.clear();
        for event in events {
            s.react(event, &texts);
        }
    };
    pick(&mut s, Family::Blood, true);
    assert_eq!(s.toasts.len(), 1, "{:?}", s.toasts);
    assert_eq!(s.toasts[0].0, "Luva etérea do Jardim espera na mochila");
    let card = s.reveals.last().unwrap();
    assert!(card.ethereal && card.trades);
    // Com o espaço ocupado, a peça vai para a mochila como qualquer outra.
    pick(&mut s, Family::Forge, false);
    pick(&mut s, Family::Venom, true);
    assert!(s.toasts.is_empty(), "{:?}", s.toasts);
}

#[test]
fn the_shield_has_its_effect_on_screen() {
    let (mut s, texts) = session();
    let events = [
        (Event::WardBroken, WardFx::Broke),
        (Event::WardRising, WardFx::Rising),
        (Event::WardFull, WardFx::Full),
    ];
    for (event, effect) in events {
        s.react(event, &texts);
        assert_eq!(s.fx.last().map(|f| f.kind), Some(FxKind::Ward(effect)));
    }
}

#[test]
fn pieces_that_fall_together_ring_once() {
    use laminas_core::loot::{Prize, CharmKind, Rarity};
    let (mut s, texts) = session();
    let at = s.world.player.pos + vec2(0.0, 60.0);
    let grades = [Rarity::Rare, Rarity::Legendary, Rarity::Common, Rarity::Epic];
    for rarity in grades {
        let gear = s.world.roll_gear(Item::Amulet(CharmKind::Heart), rarity);
        s.world.let_fall(Prize::Gear(gear), at);
    }
    for _ in 0..60 {
        s.tick(&mut Latch::default(), &texts);
    }
    assert_eq!(s.sounds, [Sfx::DropLegendary]);
}

#[test]
fn only_heavy_hits_shake_the_screen() {
    for (heavy, shakes) in [(false, false), (true, true)] {
        let (mut s, texts) = session();
        let hit = Event::Hit {
            id: 0,
            pos: Vec2::ZERO,
            amount: 5,
            heavy,
            crit: false,
        };
        s.react(hit, &texts);
        assert_eq!(s.shake > 0, shakes);
    }
}

#[test]
fn doors_and_new_phases_do_not_shake_the_screen() {
    let (mut s, texts) = session();
    s.react(Event::ArenaLocked, &texts);
    assert!(s.save_due, "entrar na luta salva sozinho");
    for event in [Event::ArenaLocked, Event::BossPhase(2)] {
        let (mut s, texts) = session();
        s.react(event, &texts);
        assert_eq!(s.shake, 0);
    }
}

#[test]
fn important_moments_ask_to_be_saved() {
    for event in [
        Event::Rested,
        Event::LevelUp(2),
        Event::Prayed(true),
        Event::SwordFound(SwordId::LuaPartida),
        Event::BossDefeated,
        Event::AkaneDefeated,
        Event::MurasakiDefeated,
        Event::Checkpoint,
        Event::FireLit(4),
        Event::Rode(0),
        Event::SealBroken {
            kind: EnemyKind::Warden,
        },
        Event::Entered(Place::Swamp),
        Event::Entered(Place::Nest),
    ] {
        let (mut s, texts) = session();
        s.react(event.clone(), &texts);
        assert!(s.save_due, "{event:?}");
    }
}

#[test]
fn a_kept_piece_and_a_scrapped_one_ask_to_be_saved() {
    let dropped = |kept| Event::Dropped {
        item: Item::Weapon(SwordId::VentoRaso),
        rarity: laminas_core::loot::Rarity::Rare,
        pos: Vec2::ZERO,
        kept,
    };
    let (mut s, texts) = session();
    s.react(dropped(false), &texts);
    assert!(!s.save_due);
    s.react(dropped(true), &texts);
    assert!(s.save_due);

    let (mut s, texts) = session();
    let scrapped = Event::Scrapped {
        fragments: 10,
        pos: Vec2::ZERO,
    };
    s.react(scrapped, &texts);
    assert!(s.save_due);
    assert_eq!(s.toasts[0].0, "Reciclada: +10 fragmentos");
}

#[test]
fn beating_bragar_leads_to_the_final_screen() {
    let (mut s, texts) = session();
    s.react(Event::BossDefeated, &texts);
    for _ in 0..VICTORY_WAIT {
        assert_eq!(s.moment, None);
        s.tick(&mut Latch::default(), &texts);
    }
    assert_eq!(s.moment, Some(Moment::Victory));
}

#[test]
fn beating_akane_keeps_the_game_going() {
    let (mut s, texts) = session();
    s.react(Event::AkaneDefeated, &texts);
    assert_eq!(s.toasts.len(), 2);
    for _ in 0..VICTORY_WAIT * 2 {
        s.tick(&mut Latch::default(), &texts);
        assert_eq!(s.moment, None);
    }
}

#[test]
fn beating_murasaki_offers_her_boons_and_never_ends_the_game() {
    let (mut s, texts) = session();
    s.world.flags.murasaki = true;
    s.react(Event::MurasakiDefeated, &texts);
    for _ in 0..VICTORY_WAIT * 2 {
        s.tick(&mut Latch::default(), &texts);
        assert_eq!(s.moment, None);
    }
    assert_eq!(s.offer(), Some(EnemyKind::Murasaki));
}

#[test]
fn the_lotus_is_taught_only_once() {
    let (mut s, texts) = session();
    for _ in 0..3 {
        s.react(Event::Poisoned, &texts);
    }
    assert_eq!(s.toasts.len(), 1);
}

#[test]
fn the_boons_come_only_after_a_breath() {
    let (mut s, texts) = session();
    s.world.flags.akane = true;
    s.react(Event::AkaneDefeated, &texts);
    for _ in 0..VICTORY_WAIT {
        assert_eq!(s.offer(), None);
        s.tick(&mut Latch::default(), &texts);
    }
    assert_eq!(s.offer(), Some(EnemyKind::Akane));
}

#[test]
fn every_closed_gate_says_who_holds_it() {
    let (mut s, texts) = session();
    for (n, kind) in EnemyKind::VASSALS.into_iter().enumerate() {
        s.react(Event::SealTouched(n as u8), &texts);
        let Some(Moment::Say(text)) = s.moment.take() else {
            panic!("sem texto")
        };
        assert!(text.contains(&s.world.data.enemy(kind).name), "{text}");
    }
    for (to, boss) in [(Place::Crimson, "Bragar"), (Place::Swamp, "Akane")] {
        s.react(Event::PortalSealed(to), &texts);
        let Some(Moment::Say(text)) = s.moment.take() else {
            panic!("sem texto")
        };
        assert!(
            text.contains(place_name(to)) && text.contains(boss),
            "{text}"
        );
        assert!(!text.contains("NIVEL") && !text.contains("CHEFE"), "{text}");
    }
    s.react(Event::PortalSealed(Place::Outskirts), &texts);
    let Some(Moment::Say(text)) = s.moment.take() else {
        panic!("sem texto das Ruínas de Fora")
    };
    assert_eq!(
        text,
        "Falta vencer Galhada, o Cervo Antigo, no Coração da Floresta."
    );
    let font = crate::font::for_tests();
    assert!(font.wrap(&text, 276).len() <= 3, "{text}");
}

#[test]
fn entering_areas_and_opening_ways_show_names_and_levels() {
    let (mut s, texts) = session();
    let font = crate::font::for_tests();
    for (place, expected) in [
        (Place::Edge, "Beira da Mata – nível 1"),
        (Place::Thicket, "Mata Fechada – nível 2"),
        (Place::Howling, "Campina dos Uivos – nível 3"),
        (Place::Grove, "Bosque do Santuário – nível 4"),
        (Place::Heart, "Coração da Floresta – nível 5"),
        (Place::Outskirts, "Ruínas de Fora – nível 6"),
        (Place::Graveyard, "Cemitério – nível 7"),
        (Place::Road, "Estrada da Forja – nível 8"),
        (Place::Foundry, "Fundição Velha – nível 9"),
        (Place::Village, "Vila do ferreiro"),
        (Place::Forge, "Fortaleza da Forja"),
    ] {
        s.toasts.clear();
        s.react(Event::Entered(place), &texts);
        assert_eq!(s.toasts[0].0, expected);
        assert!(font.width(expected) <= 290, "{expected}");
    }
    s.toasts.clear();
    s.react(Event::Rode(13), &texts);
    assert_eq!(s.toasts[0].0, "Mata Fechada – nível 2");

    s.toasts.clear();
    s.save_due = false;
    s.react(Event::WayOpened(Place::Outskirts), &texts);
    assert_eq!(s.toasts[0].0, "Caminho aberto para Ruínas de Fora");
    assert!(s.save_due);
}

#[test]
fn the_smith_offers_a_sword_only_to_who_has_none() {
    let (mut s, texts) = session();
    s.react(Event::Talk(0), &texts);
    assert_eq!(s.moment, Some(Moment::Workshop));
    assert!(!s.smith_tip(&texts).is_empty());
    s.world.player.owned.clear();
    s.react(Event::Talk(0), &texts);
    assert_eq!(s.moment, Some(Moment::Offer));
}

#[test]
fn words_that_arrive_together_do_not_overlap() {
    let (mut s, texts) = session();
    let pos = s.world.player.pos;
    let sword = SwordId::VentoRaso;
    s.react(Event::Finished { pos, sword }, &texts);
    s.react(Event::SoulReady(sword), &texts);
    let words = s.fx.iter().filter(|f| matches!(f.kind, FxKind::Word(_)));
    let heights: Vec<f32> = words.map(|f| f.pos.y).collect();
    assert_eq!(heights.len(), 2);
    assert!((heights[0] - heights[1]).abs() >= 11.0);
}

/// Uma luta que acabou de começar, com o chefe já na arena.
fn facing(castle: Place, kind: EnemyKind) -> (Session, Texts) {
    let root = crate::root();
    let (data, lands) = (
        crate::load_data(&root).unwrap(),
        crate::load_lands(&root).unwrap(),
    );
    let mut world = World::new_game(data, lands, ClassId::Knight, 1);
    world.choose_starter(SwordId::VentoRaso);
    world.flags.vassals = [true; EnemyKind::VASSALS.len()];
    world.travel(castle, &mut Vec::new());
    let boss = world.enemies.iter().find(|e| e.kind == kind).unwrap();
    world.player.pos = boss.pos + vec2(0.0, 40.0);
    let mut s = Session::new(world);
    let texts = crate::load_texts(&root).unwrap();
    s.tick(&mut Latch::default(), &texts);
    assert_eq!(s.world.boss.as_ref().unwrap().kind, kind);
    s.world.enemies.retain(|e| e.kind == kind);
    (s, texts)
}

fn defeat(s: &mut Session, texts: &Texts) {
    s.save_due = false;
    s.world.enemies[0].hp = 0.0;
    s.tick(&mut Latch::default(), texts);
}

const BOSSES: [(Place, EnemyKind); 3] = [
    (Place::Forge, EnemyKind::Bragar),
    (Place::Palace, EnemyKind::Akane),
    (Place::Nest, EnemyKind::Murasaki),
];

#[test]
fn every_boss_falls_in_a_scene_before_the_prize_is_told() {
    for (castle, kind) in BOSSES {
        let (mut s, texts) = facing(castle, kind);
        defeat(&mut s, &texts);
        // O prêmio já vale e já pede para salvar, mas a tela espera.
        let realm = castle.realm();
        let mut mine = s.world.player.owned.iter().copied();
        let sword = mine.find(|id| id.realm() == realm).unwrap();
        assert!(s.save_due && s.world.player.rarity(sword) >= laminas_core::loot::Rarity::Rare);
        let farewell = s.farewell.as_ref().unwrap();
        assert_eq!((farewell.kind, farewell.age), (kind, 0));
        let life = farewell.life();
        assert!((180..=300).contains(&life), "de 3 a 5 segundos");
        for _ in 0..life + farewell::STOP - 1 {
            s.tick(&mut Latch::default(), &texts);
            assert!(s.toasts.is_empty(), "{kind:?}: {:?}", s.toasts);
            assert_eq!(s.offer(), None);
        }
        s.tick(&mut Latch::default(), &texts);
        assert!(s.farewell.as_ref().unwrap().over());
        // A arma é contada pelo baú, sem cartão no canto.
        let chest = s.moment.take();
        assert!(matches!(chest, Some(Moment::Chest(t)) if t.boss == kind
            && t.rewards[0].item == Item::Weapon(sword) && t.rewards[0].rarity >= Rarity::Rare));
        assert!(s.reveals.is_empty());
        for _ in 0..VICTORY_WAIT {
            s.tick(&mut Latch::default(), &texts);
        }
        if kind == EnemyKind::Bragar {
            assert_eq!(s.moment, Some(Moment::Victory));
        }
        assert_eq!(s.offer(), Some(kind));
    }
}

#[test]
fn each_boss_falls_with_its_own_sounds() {
    let scenes = BOSSES.map(|(castle, kind)| {
        let (mut s, texts) = facing(castle, kind);
        defeat(&mut s, &texts);
        let mut farewell = s.farewell.take().unwrap();
        let mut heard = Vec::new();
        while !farewell.over() {
            farewell.age += 1;
            heard.extend(farewell.cue().map(|(sfx, _)| (farewell.age, sfx)));
        }
        assert!(heard.len() >= 4);
        heard
    });
    assert!(scenes[0] != scenes[1] && scenes[1] != scenes[2] && scenes[0] != scenes[2]);
}

#[test]
fn leaving_in_the_middle_of_a_fall_still_tells_the_prize() {
    let (mut s, texts) = facing(Place::Palace, EnemyKind::Akane);
    defeat(&mut s, &texts);
    s.world.player.pos = s.world.map.first(Marker::Exit(Place::Crimson)).unwrap();
    for _ in 0..farewell::STOP + 2 {
        s.tick(&mut Latch::default(), &texts);
    }
    assert_eq!(s.world.place, Place::Crimson);
    assert!(s.farewell.is_none() && s.held.is_empty());
    assert!(!s.toasts.is_empty());
}

#[test]
fn pressing_an_unready_skill_gives_a_short_hud_hint() {
    let root = crate::root();
    let data = crate::load_data(&root).unwrap();
    let texts = crate::load_texts(&root).unwrap();
    let mut world = World::arena(data, ClassId::Ronin, SwordId::VentoRaso, 1);
    world.player.loadout.taught.push(SkillId::Roda);
    world.player.put_skill(0, Some(SkillId::Roda));
    world.player.mana = 0.0;
    let mut s = Session::new(world);

    let press = |s: &mut Session, slot: usize| {
        let mut input = laminas_core::input::Input::default();
        input.skills[slot] = true;
        let mut latch = Latch::default();
        latch.read(input);
        s.tick(&mut latch, &texts);
    };

    // Sem mana no espaço 1.
    press(&mut s, 0);
    let hint = s.skill_hint.as_ref().expect("aviso sem mana");
    assert_eq!(hint.0, 0);
    assert!(hint.1.contains("Sem mana"), "{}", hint.1);

    // Espaço 2 fechado no nível 1.
    press(&mut s, 1);
    let hint = s.skill_hint.as_ref().expect("aviso espaço fechado");
    assert_eq!(hint.0, 1);
    assert!(hint.1.contains('6'), "{}", hint.1);

    // No nível 6, o espaço 2 abre mas está vazio.
    s.world.player.level = 6;
    press(&mut s, 1);
    let hint = s.skill_hint.as_ref().expect("aviso espaço vazio");
    assert_eq!(hint.0, 1);
    assert!(hint.1.contains("vazio"), "{}", hint.1);

    // Com mana e skill equipada, lança normalmente e limpa o aviso.
    s.world.player.mana = s.world.player.max_mana;
    s.skill_hint = None;
    press(&mut s, 0);
    assert!(s.skill_hint.is_none(), "{:?}", s.skill_hint);
}
