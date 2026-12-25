//! O escudo de energia: a troca das peças etéreas, quem apanha primeiro, a volta e o que o enche.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Effect, Family, GearId, Slot};
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::modifier::ModId;
use laminas_core::progress::Stat;
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::skill::{LAMINA_RUBRA_COST, SkillId};
use laminas_core::venom::Puddle;
use laminas_core::ward::{WARD_REFILL, WARD_TRADE, WARD_WAIT_S, WARD_YIELD};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// Deixa uma skill pronta para sair.
fn charge(w: &mut World) {
    w.player.mana = w.player.max_mana;
}

/// Uma peça sem status, já vestida.
fn don(w: &mut World, item: Item, rarity: Rarity, ethereal: bool, effect: Option<Effect>) -> GearId {
    let mut gear = w.roll_gear(item, rarity);
    gear.affixes.clear();
    gear.ethereal = ethereal;
    gear.effect = effect;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(id));
    id
}

/// Uma peça etérea do viajante.
fn ethereal(w: &mut World, slot: Slot, rarity: Rarity) -> GearId {
    don(w, Item::Wear(slot, Family::Wanderer), rarity, true, None)
}

fn body(w: &mut World) -> GearId {
    let item = Item::Amulet(CharmKind::Shell);
    don(w, item, Rarity::Mythic, false, Some(Effect::EtherealBody))
}

/// Cavaleiro ou Ronin com 100 de vida antes das trocas. A luva não soma vida: comum, ela tira 15 e põe
/// 16,5 de escudo.
fn gloved(class: ClassId) -> World {
    let mut w = arena_with(class, SwordId::VentoRaso);
    w.player.max_hp = 100.0;
    w.player.hp = 100.0;
    ethereal(&mut w, Slot::Glove, Rarity::Common);
    w.player.ward = w.player.max_ward;
    w
}

/// Um golpe de esqueleto, de 24 de dano, agora.
#[track_caller]
fn hit(w: &mut World) -> Vec<Event> {
    striking_skeleton(w, 1.0, 1);
    let events = w.step(&NONE);
    w.enemies.clear();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PlayerHurt { .. })),
        "o golpe não acertou"
    );
    events
}

/// Um escudo de `shield`, cheio, com a espera de um golpe já correndo: sem ela, ele voltaria no passo
/// seguinte e mudaria as contas.
fn hold(w: &mut World, shield: f32) {
    hit(w);
    catch_breath(w);
    w.player.max_ward = shield;
    w.player.ward = shield;
}

/// Espera a proteção de quem acabou de apanhar passar.
fn catch_breath(w: &mut World) {
    run(w, NONE, 60);
}

#[track_caller]
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.01, "{a} != {b}");
}

fn count(events: &[Event], wanted: &Event) -> usize {
    events.iter().filter(|e| *e == wanted).count()
}

const ARMOUR: [Slot; 4] = [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot];

#[test]
fn four_epic_pieces_give_160_life_and_305_shield() {
    let mut w = arena(SwordId::VentoRaso);
    // O elmo épico soma 23 de vida: com ele, são 400 antes das trocas.
    w.player.max_hp = 377.0;
    w.player.hp = 377.0;
    for slot in ARMOUR {
        ethereal(&mut w, slot, Rarity::Epic);
    }
    close(w.player.life_whole(), 400.0);
    close(w.player.max_hp, 160.0);
    assert!((w.player.max_ward - 305.0).abs() < 1.0, "{}", w.player.max_ward);
    close(w.player.max_pool(), w.player.max_hp + w.player.max_ward);
}

#[test]
fn the_numbers_of_the_design() {
    assert_eq!(WARD_TRADE, 0.15);
    assert_eq!(WARD_YIELD, [1.10, 1.15, 1.20, 1.27, 1.35, 1.45, 1.55]);
    for (rarity, part) in Rarity::ALL.into_iter().zip(WARD_YIELD) {
        let mut w = arena(SwordId::VentoRaso);
        let id = ethereal(&mut w, Slot::Glove, rarity);
        let gear = w.player.gear_by(id).unwrap();
        let (out, shield) = gear.ward_trade(400.0).unwrap();
        close(out, 60.0);
        close(shield, 60.0 * part);
        close(w.player.max_hp, 85.0);
        close(w.player.max_ward, 15.0 * part);
    }
    let mut w = arena(SwordId::VentoRaso);
    let item = Item::Wear(Slot::Glove, Family::Wanderer);
    let id = don(&mut w, item, Rarity::Epic, false, None);
    assert_eq!(w.player.gear_by(id).unwrap().ward_trade(400.0), None);
}

#[test]
fn an_ethereal_piece_keeps_its_power_stats_and_set() {
    let dressed = |ethereal: bool| {
        let mut w = arena(SwordId::VentoRaso);
        for slot in ARMOUR {
            let item = Item::Wear(slot, Family::Forge);
            don(&mut w, item, Rarity::Epic, ethereal, None);
        }
        w
    };
    let (plain, ghost) = (dressed(false), dressed(true));
    assert_eq!(ghost.player.bonus, plain.player.bonus);
    assert_eq!(ghost.player.set(laminas_core::lands::Realm::Forge), 4);
    assert!(ghost.player.bonus.sparks);
    close(ghost.player.max_stamina, plain.player.max_stamina);
    close(ghost.player.life_whole(), plain.player.max_hp);
    close(ghost.player.max_hp, plain.player.max_hp * 0.4);
}

#[test]
fn without_ethereal_pieces_nothing_changes() {
    let mut w = arena(SwordId::VentoRaso);
    for slot in ARMOUR {
        let item = Item::Wear(slot, Family::Wanderer);
        don(&mut w, item, Rarity::Epic, false, None);
    }
    assert_eq!((w.player.max_hp, w.player.hp), (123.0, 100.0));
    assert_eq!((w.player.ward, w.player.max_ward), (0.0, 0.0));
    assert_eq!(w.player.pool(), w.player.hp);
    assert_eq!(w.player.max_pool(), w.player.max_hp);
    assert_eq!(w.player.life_whole(), w.player.max_hp);
    let events = hit(&mut w);
    // O cinto e o elmo não têm status aqui: os 24 vêm inteiros.
    assert_eq!(w.player.hp, 76.0);
    let mut all = events;
    all.extend(run(&mut w, NONE, 400));
    for event in [Event::WardBroken, Event::WardRising, Event::WardFull] {
        assert_eq!(count(&all, &event), 0, "{event:?}");
    }
    assert_eq!(w.player.hp, 76.0);
}

#[test]
fn the_shield_takes_the_blow_and_only_the_rest_takes_life() {
    let mut w = gloved(ClassId::Knight);
    w.player.max_ward = 30.0;
    w.player.ward = 30.0;
    let life = w.player.hp;
    let events = hit(&mut w);
    assert_eq!((w.player.ward, w.player.hp), (6.0, life));
    assert_eq!(count(&events, &Event::WardBroken), 0);
    catch_breath(&mut w);
    let events = hit(&mut w);
    assert_eq!((w.player.ward, w.player.hp), (0.0, life - 18.0));
    assert_eq!(count(&events, &Event::WardBroken), 1);
    // Já quebrado, não quebra de novo.
    catch_breath(&mut w);
    let events = hit(&mut w);
    assert_eq!(w.player.hp, life - 42.0);
    assert_eq!(count(&events, &Event::WardBroken), 0);
}

#[test]
fn it_comes_back_four_seconds_after_the_last_blow() {
    let mut w = gloved(ClassId::Knight);
    w.player.max_ward = 120.0;
    w.player.ward = 120.0;
    let wait = (WARD_WAIT_S * 60.0).round() as u32;
    let per_step = 120.0 * WARD_REFILL / 60.0;
    hit(&mut w);
    assert_eq!((w.player.ward, w.player.ward_waits()), (96.0, wait));
    w.player.ward = 50.0;
    assert_eq!((w.player.ward, w.player.ward_waits()), (50.0, wait));
    let events = run(&mut w, NONE, wait - 1);
    assert_eq!((w.player.ward, w.player.ward_waits()), (50.0, 1));
    assert_eq!(count(&events, &Event::WardRising), 0);
    let events = w.step(&NONE);
    assert_eq!(w.player.ward_waits(), 0);
    assert_eq!(count(&events, &Event::WardRising), 1);
    close(w.player.ward, 50.0 + per_step);
    let events = run(&mut w, NONE, 59);
    // 15% de 120 em um segundo.
    close(w.player.ward, 50.0 + 120.0 * WARD_REFILL);
    assert_eq!(count(&events, &Event::WardRising), 0);
    // Outro golpe interrompe e recomeça a espera.
    hit(&mut w);
    // No passo do golpe ele ainda subiu, antes de apanhar.
    close(w.player.ward, 50.0 + 120.0 * WARD_REFILL + per_step - 24.0);
    assert_eq!(w.player.ward_waits(), wait);
    let events = run(&mut w, NONE, wait + 450);
    assert_eq!(w.player.ward, 120.0);
    assert_eq!(count(&events, &Event::WardRising), 1);
    assert_eq!(count(&events, &Event::WardFull), 1);
}

#[test]
fn from_empty_it_fills_in_four_seconds() {
    let mut w = gloved(ClassId::Knight);
    w.player.ward = 0.0;
    let fill = (60.0 / WARD_REFILL).ceil() as u32;
    let events = run(&mut w, NONE, fill - 1);
    assert!(w.player.ward < w.player.max_ward);
    assert_eq!(count(&events, &Event::WardFull), 0);
    let events = w.step(&NONE);
    assert_eq!(w.player.ward, w.player.max_ward);
    assert_eq!(count(&events, &Event::WardFull), 1);
}

/// Deixa o escudo vazio e a espera de um golpe correndo.
fn emptied(class: ClassId, sword: SwordId) -> World {
    let mut w = arena_with(class, sword);
    w.player.max_hp = 100.0;
    w.player.hp = 100.0;
    ethereal(&mut w, Slot::Glove, Rarity::Common);
    w.player.ward = 0.0;
    hit(&mut w);
    catch_breath(&mut w);
    w.player.hp = 40.0;
    w
}

#[test]
fn orbs_stolen_life_and_finishers_heal_only_life() {
    // A gota de vida.
    let mut w = emptied(ClassId::Knight, SwordId::VentoRaso);
    w.let_fall(Prize::Orb, w.player.pos + vec2(12.0, 0.0));
    run(&mut w, NONE, 60);
    assert!(w.player.hp > 40.0);
    assert_eq!(w.player.ward, 0.0);

    // A vida roubada pelas gotas da Última Gota.
    let mut w = emptied(ClassId::Knight, SwordId::UltimaGota);
    dummy(&mut w, vec2(16.0, 0.0));
    tap(&mut w, HEAVY, 40);
    let spent = w.player.hp;
    tap(&mut w, LIGHT, 30);
    assert!(w.player.hp > spent, "{} {spent}", w.player.hp);
    assert_eq!(w.player.ward, 0.0);

    // O golpe final do Juramento.
    let mut w = emptied(ClassId::Knight, SwordId::Juramento);
    let n = dummy(&mut w, vec2(30.0, 0.0));
    w.enemies[n].state = EnemyState::Stunned { left: 500 };
    let events = tap(&mut w, HEAVY, 60);
    assert!(events.iter().any(|e| matches!(e, Event::Finished { .. })));
    assert!(w.player.hp > 40.0);
    assert_eq!(w.player.ward, 0.0);
}

#[test]
fn venom_goes_through_a_full_shield() {
    let mut w = gloved(ClassId::Knight);
    let pos = w.player.pos;
    w.venom.puddles.push(Puddle {
        pos,
        radius: 40.0,
        left: 1000,
    });
    run(&mut w, NONE, 300);
    assert!(w.player.sick);
    assert!(w.player.hp < w.player.max_hp);
    assert_eq!(w.player.ward, w.player.max_ward);
}

#[test]
fn a_bite_the_shield_holds_still_poisons() {
    let mut w = gloved(ClassId::Knight);
    w.player.max_ward = 500.0;
    w.player.ward = 500.0;
    w.spawn(EnemyKind::Viper, w.player.pos + vec2(9.0, 0.0));
    let e = w.enemies.last_mut().unwrap();
    e.dir = vec2(-1.0, 0.0);
    e.submerged = false;
    e.state = EnemyState::Strike { left: 3 };
    let life = w.player.hp;
    w.step(&NONE);
    assert_eq!(w.player.hp, life);
    assert!(w.player.ward < 500.0, "a víbora não acertou");
    assert!(w.player.venom > 0.2, "{}", w.player.venom);
}

#[test]
fn putting_on_and_taking_off_neither_heals_nor_fills() {
    let mut w = arena(SwordId::VentoRaso);
    let glove = ethereal(&mut w, Slot::Glove, Rarity::Common);
    assert_eq!(w.player.ward, 0.0);
    close(w.player.hp, 85.0);
    close(w.player.max_hp, 85.0);
    assert!(w.take_off(Slot::Glove));
    assert_eq!((w.player.max_hp, w.player.max_ward), (100.0, 0.0));
    close(w.player.hp, 85.0);
    assert!(w.wear(glove));
    assert_eq!(w.player.ward, 0.0);
    close(w.player.hp, 85.0);
    // Tirar com o escudo cheio e vestir de novo o deixa vazio.
    w.player.ward = w.player.max_ward;
    assert!(w.take_off(Slot::Glove));
    assert!(w.wear(glove));
    assert_eq!(w.player.ward, 0.0);
}

#[test]
fn changing_gear_while_it_comes_back_pays_nothing_twice() {
    let mut w = arena(SwordId::VentoRaso);
    wield(&mut w, SwordId::Agulha, Rarity::Common);
    assert!(w.player.equip(1, SwordId::VentoRaso));
    let glove = ethereal(&mut w, Slot::Glove, Rarity::Common);
    ethereal(&mut w, Slot::Belt, Rarity::Common);
    w.player.ward = 20.0;
    hit(&mut w);
    let (ward, wait) = (w.player.ward, w.player.ward_waits());
    // Trocar de arma e mexer nas peças não encurta nem recomeça a espera.
    run(&mut w, SWAP, 1);
    assert!(w.take_off(Slot::Glove));
    assert!(w.wear(glove));
    assert_eq!(w.player.ward_waits(), wait - 1);
    close(w.player.ward, ward.min(w.player.max_ward));
    let life = w.player.hp;
    run(&mut w, NONE, (WARD_WAIT_S * 60.0).round() as u32 + 59);
    let before = w.player.ward;
    assert!(before < w.player.max_ward);
    // No meio da volta, a troca de arma não dá um passo a mais nem a menos.
    w.step(&SWAP);
    close(w.player.ward, before + w.player.max_ward * WARD_REFILL / 60.0);
    close(w.player.hp, life);
}

#[test]
fn changing_gear_in_the_middle_of_a_skill_charges_its_life_once() {
    let mut w = arena_with(ClassId::Berserker, SwordId::VentoRaso);
    w.player.max_hp = 100.0;
    let glove = ethereal(&mut w, Slot::Glove, Rarity::Common);
    equip_skill(&mut w, SkillId::LaminaRubra);
    charge(&mut w);
    w.player.hp = 80.0;
    w.step(&SKILL);
    assert!(w.take_off(Slot::Glove));
    assert!(w.wear(glove));
    let cost = w.player.max_pool() * LAMINA_RUBRA_COST;
    run(&mut w, NONE, 90);
    close(w.player.hp, 80.0 - cost);
}

#[test]
fn levelling_up_fills_life_and_shield() {
    let mut w = gloved(ClassId::Knight);
    w.player.hp = 3.0;
    w.player.ward = 0.0;
    assert!(w.player.gain_xp(60) > 0);
    close(w.player.life_whole(), 110.0);
    close(w.player.max_hp, 93.5);
    close(w.player.max_ward, 18.15);
    assert_eq!(w.player.hp, w.player.max_hp);
    assert_eq!(w.player.ward, w.player.max_ward);
}

#[test]
fn a_point_of_vigor_fills_only_what_it_adds() {
    let mut w = gloved(ClassId::Knight);
    w.player.points = 1;
    w.player.hp = 3.0;
    w.player.ward = 0.0;
    assert!(w.player.spend_point(Stat::Vigor));
    close(w.player.life_whole(), 108.0);
    close(w.player.hp, 3.0 + 8.0 * 0.85);
    close(w.player.ward, 8.0 * 0.15 * 1.10);
}

#[test]
fn resting_fills_both() {
    let mut w = game(ClassId::Knight, 1);
    ethereal(&mut w, Slot::Glove, Rarity::Common);
    w.player.hp = 3.0;
    w.player.ward = 0.0;
    let events = use_marker(&mut w, Marker::Campfire(0));
    assert!(events.contains(&Event::Rested));
    assert_eq!(w.player.hp, w.player.max_hp);
    assert_eq!(w.player.ward, w.player.max_ward);
    assert!(w.player.max_ward > 0.0);
}

#[test]
fn lamina_rubra_counts_both_and_stops_at_one_life() {
    let cast = |life: f32| {
        let mut w = gloved(ClassId::Berserker);
        equip_skill(&mut w, SkillId::LaminaRubra);
        charge(&mut w);
        hold(&mut w, 200.0);
        w.player.hp = life;
        let cost = w.player.max_pool() * LAMINA_RUBRA_COST;
        tap(&mut w, SKILL, 90);
        (w, cost)
    };
    let (w, cost) = cast(80.0);
    close(w.player.hp, 80.0 - cost);
    assert_eq!(w.player.ward, 200.0);
    let (w, cost) = cast(4.0);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, 200.0 - (cost - 3.0));
    let (w, cost) = cast(1.0);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, 200.0 - cost);
    assert!(w.player.alive());
}

#[test]
fn sangria_counts_both_and_stops_at_one_life() {
    let mut w = gloved(ClassId::Knight);
    equip_skill(&mut w, SkillId::MilPontos);
    w.player.loadout.mods.push(ModId::Sangria);
    assert!(w.fit(0, ModId::Sangria));
    charge(&mut w);
    hold(&mut w, 200.0);
    w.player.hp = 1.0;
    let cost = w.player.max_pool() * 0.05;
    dummy(&mut w, vec2(16.0, 0.0));
    tap(&mut w, SKILL, 60);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, 200.0 - cost);
}

#[test]
fn the_last_drop_counts_both_and_stops_at_one_life() {
    let heavy = |life: f32, ward: f32| {
        let mut w = arena_with(ClassId::Knight, SwordId::UltimaGota);
        w.player.max_hp = 100.0;
        ethereal(&mut w, Slot::Glove, Rarity::Common);
        w.player.ward = w.player.max_ward;
        hold(&mut w, 115.0);
        w.player.ward = ward;
        w.player.hp = life;
        tap(&mut w, HEAVY, 60);
        w
    };
    // 8% de 85 de vida e 115 de escudo: 16.
    let w = heavy(1.0, 115.0);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, 99.0);
    close(w.player.soul.owed, 16.0 + 85.0 * 0.04);
    let w = heavy(5.0, 115.0);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, 103.0);
    // Sem o bastante na soma, o pesado sai sem gastar nada.
    let w = heavy(1.0, 12.0);
    assert_eq!((w.player.hp, w.player.ward), (1.0, 12.0));
    assert_eq!(w.player.soul.drops, 0);
}

#[test]
fn fury_and_the_last_thread_look_at_life_and_shield_together() {
    let mut w = gloved(ClassId::Berserker);
    w.player.max_ward = 100.0;
    w.player.ward = 100.0;
    w.player.hp = 1.0;
    let pool = w.player.pool() / w.player.max_pool();
    close(w.player.class_mult(false), 1.0 + 0.6 * (1.0 - pool) / 0.8);
    w.player.ward = 0.0;
    w.player.hp = w.player.max_hp;
    let pool = w.player.hp / w.player.max_pool();
    close(w.player.class_mult(false), 1.0 + 0.6 * (1.0 - pool) / 0.8);

    let mut gear = w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Common);
    gear.effect = Some(Effect::LastThread);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
    w.player.hp = 1.0;
    w.player.ward = 100.0;
    assert_eq!(w.player.relic_lit(), None);
    w.player.ward = 0.0;
    assert_eq!(w.player.relic_lit(), Some(Effect::LastThread));
}

#[test]
fn the_ethereal_body_leaves_one_life_and_turns_the_rest_into_shield() {
    let mut w = arena(SwordId::VentoRaso);
    let amulet = body(&mut w);
    assert_eq!((w.player.max_hp, w.player.hp), (1.0, 1.0));
    close(w.player.max_ward, 130.0);
    close(w.player.life_whole(), 100.0);
    assert!(Effect::of(Item::Amulet(CharmKind::Shell)).contains(&Effect::EtherealBody));
    assert!(!Effect::of(Item::Weapon(SwordId::VentoRaso)).contains(&Effect::EtherealBody));
    assert!(!Effect::of(Item::Wear(Slot::Ring, Family::Wanderer)).contains(&Effect::EtherealBody));
    // As peças tiram a parte delas do total, e o corpo leva o que sobra.
    ethereal(&mut w, Slot::Glove, Rarity::Common);
    assert_eq!(w.player.max_hp, 1.0);
    close(w.player.max_ward, 16.5 + 85.0 * 1.3);
    assert!(w.take_off(Slot::Glove));
    assert!(w.take_off(Slot::Amulet));
    assert_eq!((w.player.max_hp, w.player.max_ward), (100.0, 0.0));
    close(w.player.hp, 1.0);
    assert!(w.wear(amulet));
    assert_eq!(w.player.ward, 0.0);
}

#[test]
fn the_life_under_the_ethereal_body_is_exactly_one() {
    for whole in 60..900 {
        let whole = whole as f32;
        let mut w = arena(SwordId::VentoRaso);
        w.player.max_hp = whole;
        for slot in ARMOUR {
            ethereal(&mut w, slot, Rarity::Rare);
        }
        body(&mut w);
        assert_eq!((w.player.max_hp, w.player.hp), (1.0, 1.0), "{whole}");
    }
}

#[test]
fn the_ethereal_body_ignores_venom() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.venom = 1.0;
    w.player.sick = true;
    body(&mut w);
    assert_eq!((w.player.venom, w.player.sick), (0.0, false));
    let pos = w.player.pos;
    w.venom.puddles.push(Puddle {
        pos,
        radius: 40.0,
        left: 1000,
    });
    let events = run(&mut w, NONE, 400);
    assert_eq!((w.player.venom, w.player.sick), (0.0, false));
    assert!(!events.contains(&Event::Poisoned));
    assert_eq!(w.player.hp, 1.0);
    assert_eq!(w.player.ward, w.player.max_ward);
}

#[test]
fn paying_life_with_the_ethereal_body_costs_the_shield() {
    let mut w = arena_with(ClassId::Berserker, SwordId::VentoRaso);
    body(&mut w);
    equip_skill(&mut w, SkillId::LaminaRubra);
    charge(&mut w);
    w.player.ward = w.player.max_ward;
    let shield = w.player.max_ward;
    hold(&mut w, shield);
    let cost = w.player.max_pool() * LAMINA_RUBRA_COST;
    tap(&mut w, SKILL, 90);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, w.player.max_ward - cost);
}

/// Com a luva etérea e o amuleto pedido, prontos para apanhar.
fn warded(effect: Effect) -> World {
    let mut w = gloved(ClassId::Knight);
    let item = Item::Amulet(CharmKind::Thirst);
    don(&mut w, item, Rarity::Mythic, false, Some(effect));
    w.player.max_ward = 10.0;
    w.player.ward = 10.0;
    w
}

#[test]
fn the_rest_of_a_blow_reaches_life_only_once() {
    // Segunda Chance: o que sobra do escudo é o que derrubaria.
    let mut w = warded(Effect::SecondChance);
    w.player.hp = 5.0;
    let events = hit(&mut w);
    assert_eq!((w.player.hp, w.player.ward), (1.0, 0.0));
    let chance = |e: &&Event| {
        matches!(
            e,
            Event::Relic {
                effect: Effect::SecondChance,
                ..
            }
        )
    };
    assert_eq!(events.iter().filter(chance).count(), 1);
    // Com o escudo segurando tudo, ela não é gasta.
    let mut w = warded(Effect::SecondChance);
    w.player.max_ward = 100.0;
    w.player.ward = 100.0;
    w.player.hp = 5.0;
    let events = hit(&mut w);
    assert_eq!((w.player.hp, w.player.ward), (5.0, 76.0));
    assert_eq!(events.iter().filter(chance).count(), 0);

    // Casca Grossa: amacia antes de o escudo apanhar.
    let mut w = warded(Effect::ThickHide);
    hit(&mut w);
    close(w.player.hp, w.player.max_hp - 14.0);
    catch_breath(&mut w);
    w.player.ward = 10.0;
    w.player.hp = 50.0;
    hit(&mut w);
    assert_eq!(w.player.ward, 0.0);
    close(w.player.hp, 50.0 - (24.0 * 0.7 - 10.0));

    // Veneno agindo: ele tira da vida, e o golpe, do escudo e depois da vida.
    let mut w = warded(Effect::SecondChance);
    w.player.venom = 1.0;
    w.player.sick = true;
    w.player.hp = 60.0;
    hit(&mut w);
    let drain = w.player.life_whole() * 0.01 / 60.0;
    let left = 60.0 - (24.0 - w.player.max_ward) - drain;
    assert!((w.player.hp - left).abs() < 0.001, "{} {left}", w.player.hp);
    assert_eq!(w.player.ward, 0.0);
}

#[test]
fn one_armour_piece_in_three_is_born_ethereal() {
    let mut w = arena(SwordId::VentoRaso);
    let mut born = |item: Item| {
        (0..3000)
            .filter(|_| w.roll_gear(item, Rarity::Rare).ethereal)
            .count()
    };
    for slot in ARMOUR {
        for family in Family::ALL {
            let n = born(Item::Wear(slot, family));
            assert!((900..1100).contains(&n), "{slot:?} {family:?}: {n}");
        }
    }
    assert_eq!(born(Item::Wear(Slot::Ring, Family::Wanderer)), 0);
    assert_eq!(born(Item::Amulet(CharmKind::Fang)), 0);
    assert_eq!(born(Item::Weapon(SwordId::VentoRaso)), 0);
}

#[test]
fn upgrading_keeps_a_piece_as_it_was_born() {
    let mut w = arena(SwordId::VentoRaso);
    let glove = ethereal(&mut w, Slot::Glove, Rarity::Common);
    let item = Item::Wear(Slot::Belt, Family::Wanderer);
    let belt = don(&mut w, item, Rarity::Common, false, None);
    w.player.workshop.fragments = 10_000;
    for _ in 0..6 {
        assert!(w.upgrade(glove));
        assert!(w.upgrade(belt));
    }
    assert!(w.player.gear_by(glove).unwrap().ethereal);
    assert!(!w.player.gear_by(belt).unwrap().ethereal);
    // Vestida, o grau novo já vale.
    close(w.player.max_ward, w.player.life_whole() * 0.15 * 1.55);
}

fn load(text: &str) -> Result<World, SaveError> {
    from_text(text, data(), all_lands())
}

#[test]
fn ethereal_pieces_survive_closing_the_game() {
    let mut w = game(ClassId::Knight, 3);
    let glove = ethereal(&mut w, Slot::Glove, Rarity::Rare);
    w.player.ward = 1.0;
    let text = to_text(&w);
    assert!(text.contains("ethereal: true"), "{text}");
    let again = load(&text).unwrap();
    assert!(again.player.gear_by(glove).unwrap().ethereal);
    assert_eq!(again.player.max_ward, w.player.max_ward);
    assert_eq!(again.player.ward, again.player.max_ward);
    close(again.player.max_hp, w.player.max_hp);
    assert_eq!(again.player.hp, again.player.max_hp);
    // Em um anel, o jogo nunca a gravaria.
    assert!(w.take_off(Slot::Glove));
    let ring = to_text(&w).replacen("Wear(Glove", "Wear(Ring", 1);
    assert!(matches!(load(&ring), Err(SaveError::Unreadable(_))));
    assert!(load(&ring.replace("ethereal: true", "ethereal: false")).is_ok());
}

#[test]
fn old_saves_open_without_any_ethereal_piece() {
    for old in [
        include_str!("saves/v5_level2.ron"),
        include_str!("saves/v5_pinned.ron"),
        include_str!("saves/v5_two.ron"),
        include_str!("saves/v5_unarmed.ron"),
    ] {
        let w = load(old).unwrap();
        assert!(w.player.gear().iter().all(|g| !g.ethereal));
        assert_eq!((w.player.ward, w.player.max_ward), (0.0, 0.0));
        assert!(!to_text(&w).contains("ethereal"));
    }
}

#[test]
fn what_the_shield_pays_only_comes_back_after_the_wait() {
    let mut w = arena_with(ClassId::Berserker, SwordId::VentoRaso);
    body(&mut w);
    equip_skill(&mut w, SkillId::LaminaRubra);
    charge(&mut w);
    // Ninguém bateu há tempos.
    w.player.ward = w.player.max_ward;
    let cost = w.player.max_pool() * LAMINA_RUBRA_COST;
    tap(&mut w, SKILL, 120);
    close(w.player.ward, w.player.max_ward - cost);
    run(&mut w, NONE, (WARD_WAIT_S * 60.0).round() as u32 + 400);
    assert_eq!(w.player.ward, w.player.max_ward);
}

#[test]
fn venom_takes_the_same_life_with_or_without_the_shield() {
    let lost = |shielded: bool| {
        let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
        w.player.max_hp = 200.0;
        if shielded {
            for slot in [Slot::Glove, Slot::Boot] {
                ethereal(&mut w, slot, Rarity::Common);
            }
        }
        w.player.hp = w.player.max_hp;
        (w.player.venom, w.player.sick) = (1.0, true);
        run(&mut w, NONE, 60);
        w.player.max_hp - w.player.hp
    };
    assert!(lost(true) > 0.0);
    close(lost(true), lost(false));
}

#[test]
fn an_ethereal_piece_waits_in_the_bag_until_chosen() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    for ethereal in [true, false] {
        let item = Item::Wear(Slot::Glove, Family::Wanderer);
        let mut gear = w.roll_gear(item, Rarity::Common);
        gear.ethereal = ethereal;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert_eq!(w.player.wears(id), !ethereal);
    }
}

/// O que a ficha promete é o que acontece ao vestir, com qualquer peça e qualquer roupa.
#[test]
fn the_trade_shown_is_the_one_that_happens() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    w.player.max_hp = 300.0;
    let heart = |w: &mut World, effect| {
        don(w, Item::Amulet(CharmKind::Heart), Rarity::Celestial, false, effect)
    };
    for amulet in [None, Some(Effect::EtherealBody)] {
        for slot in ARMOUR {
            w.take_off(slot);
        }
        w.take_off(Slot::Amulet);
        ethereal(&mut w, Slot::Glove, Rarity::Rare);
        let mut pieces = vec![
            ethereal(&mut w, Slot::Helm, Rarity::Celestial),
            don(&mut w, Item::Wear(Slot::Helm, Family::Forge), Rarity::Epic, false, None),
        ];
        let body = heart(&mut w, amulet);
        pieces.push(body);
        for id in pieces {
            let gear = w.player.gear_by(id).unwrap().clone();
            let slot = gear.item.slot().unwrap();
            let shown = w.player.trade_with(&gear, &w.data.loot);
            w.take_off(slot);
            let bare = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
            assert!(w.wear(id));
            let worn = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
            close(shown.0, worn.0 - bare.0);
            close(shown.1, worn.1 - bare.1);
        }
    }
}

#[test]
fn a_shield_broken_by_paying_life_says_so() {
    let mut w = arena_with(ClassId::Berserker, SwordId::VentoRaso);
    body(&mut w);
    equip_skill(&mut w, SkillId::LaminaRubra);
    charge(&mut w);
    hit(&mut w);
    w.player.ward = 2.0;
    w.player.action = laminas_core::player::Action::Free;
    let events = tap(&mut w, SKILL, 60);
    assert_eq!(w.player.ward, 0.0);
    assert_eq!(count(&events, &Event::WardBroken), 1);
}

#[test]
fn the_last_drop_refuses_what_it_cannot_take() {
    let mut w = arena_with(ClassId::Knight, SwordId::UltimaGota);
    body(&mut w);
    hit(&mut w);
    w.player.action = laminas_core::player::Action::Free;
    // Sobra 1 de vida sempre: o escudo sozinho não paga os 8%.
    let cost = w.player.max_pool() * 0.08;
    w.player.ward = cost - 0.5;
    tap(&mut w, HEAVY, 30);
    close(w.player.ward, cost - 0.5);
    assert_eq!(w.player.soul.owed, 0.0);
}

#[test]
fn a_point_of_vigor_does_not_raise_the_dead() {
    let mut w = gloved(ClassId::Knight);
    w.player.points = 1;
    (w.player.hp, w.player.ward) = (0.0, 0.0);
    w.player.action = laminas_core::player::Action::Dead;
    assert!(w.player.spend_point(Stat::Vigor));
    assert_eq!((w.player.hp, w.player.ward), (0.0, 0.0));
}
