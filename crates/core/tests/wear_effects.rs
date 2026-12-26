//! Os efeitos do anel e do amuleto, o conjunto do Sangue nos chefes e os limites de poder.
mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::input::Input;
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Gear, GearId, Slot};
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::{Action, Move};
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const RING: Item = Item::Wear(Slot::Ring, Family::Wanderer);
const AMULET: Item = Item::Amulet(CharmKind::Scale);

/// Veste uma peça mítica sem status, com este efeito.
fn don(w: &mut World, item: Item, effect: Option<Effect>) -> GearId {
    let mut gear = w.roll_gear(item, Rarity::Mythic);
    gear.affixes.clear();
    gear.effect = effect;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(id));
    id
}

/// Uma peça desta arma, com este efeito, na mão indicada.
fn arm(w: &mut World, slot: usize, sword: SwordId, effect: Option<Effect>) {
    let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Common);
    gear.affixes.clear();
    gear.effect = effect;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(slot, id));
}

/// Um Cavaleiro, que não muda de dano a cada acerto, com força para os arredondamentos sumirem.
fn knight(sword: SwordId) -> World {
    let mut w = arena_with(ClassId::Knight, sword);
    arm(&mut w, 0, sword, None);
    w.player.strength = 10_000;
    w
}

/// Um golpe leve inteiro, devolvendo tudo para o lugar.
fn swing(w: &mut World) -> Vec<Event> {
    swing_by(w, tap)
}

fn crit_swing(w: &mut World) -> Vec<Event> {
    swing_by(w, crit_tap)
}

fn swing_by(w: &mut World, light: fn(&mut World, Input, u32) -> Vec<Event>) -> Vec<Event> {
    w.player.pos = w.map.center();
    w.player.facing = Dir8::Right;
    let places: Vec<_> = w.enemies.iter().map(|e| e.pos).collect();
    let events = light(w, LIGHT, 40);
    w.player.pos = w.map.center();
    for (enemy, place) in w.enemies.iter_mut().zip(places) {
        enemy.pos = place;
    }
    events
}

fn told(events: &[Event], effect: Effect) -> usize {
    let found = events
        .iter()
        .filter(|e| matches!(e, Event::Relic { effect: of, .. } if *of == effect));
    found.count()
}

/// Um golpe de esqueleto (24 de dano) agora, depois de passada a proteção do anterior. Devolve a
/// vida que ele tirou.
fn blow(w: &mut World) -> f32 {
    w.enemies.clear();
    run(w, NONE, 60);
    w.player.pos = w.map.center();
    w.player.facing = Dir8::Right;
    striking_skeleton(w, 1.0, 1);
    let before = w.player.hp;
    w.step(&NONE);
    w.enemies.clear();
    before - w.player.hp
}

fn about(found: f32, expected: f32) {
    assert!((found - expected).abs() < 0.001, "{found} {expected}");
}

/// Quem tem o anel da Gota Rubra, todo golpe crítico e meia vida.
fn red_drop(sword: SwordId) -> World {
    let mut w = knight(sword);
    don(&mut w, RING, Some(Effect::RedDrop));
    w.player.hp = w.player.max_hp / 2.0;
    w
}

/// Começa o ataque e o torna crítico: com o teto de 60%, não há mais chance certa.
fn crit_tap(w: &mut World, input: Input, rest: u32) -> Vec<Event> {
    let mut events = w.step(&input);
    if let Action::Attack(attack) = &mut w.player.action {
        attack.crit = true;
    }
    events.extend(run(w, NONE, rest));
    events
}

#[test]
fn red_drop_heals_on_a_crit_once_every_three_seconds() {
    let mut w = red_drop(SwordId::VentoRaso);
    let half = w.player.hp;
    let part = w.player.max_hp * 0.02;
    // No vazio não há cura.
    crit_swing(&mut w);
    assert_eq!(w.player.hp, half);
    dummy(&mut w, vec2(14.0, 0.0));
    dummy(&mut w, vec2(14.0, 4.0));
    let events = crit_swing(&mut w);
    assert_eq!((hits(&events).len(), told(&events, Effect::RedDrop)), (2, 1));
    about(w.player.hp, half + part);
    assert_eq!(told(&crit_swing(&mut w), Effect::RedDrop), 0);
    run(&mut w, NONE, 180);
    assert_eq!(told(&crit_swing(&mut w), Effect::RedDrop), 1);
    about(w.player.hp, half + part * 2.0);

    // Sem crítico não há cura.
    let mut w = red_drop(SwordId::VentoRaso);
    w.player.bonus.sheet = Default::default();
    dummy(&mut w, vec2(14.0, 0.0));
    assert_eq!(told(&swing(&mut w), Effect::RedDrop), 0);
}

#[test]
fn red_drop_answers_a_wave_in_flight() {
    let mut w = red_drop(SwordId::LuaPartida);
    equip_sword_skill(&mut w);
    mana_for(&mut w, 1);
    dummy(&mut w, vec2(60.0, 0.0));
    let half = w.player.hp;
    let events = crit_tap(&mut w, SKILL, 90);
    assert!(hits(&events).len() > 1, "o crescente vai e volta");
    assert_eq!(told(&events, Effect::RedDrop), 1);
    about(w.player.hp, half + w.player.max_hp * 0.02);
}

#[test]
fn sharp_swap_strengthens_only_the_transition() {
    let fight = |effect| {
        let mut w = knight(SwordId::VentoRaso);
        arm(&mut w, 1, SwordId::Agulha, None);
        don(&mut w, RING, effect);
        dummy(&mut w, vec2(14.0, 0.0));
        let light = hits(&tap(&mut w, LIGHT, 12))[0];
        let swapped = w.step(&SWAP);
        let Action::Attack(attack) = &w.player.action else {
            panic!("a transição não saiu");
        };
        assert_eq!(attack.mv, Move::Transition);
        let events = [swapped, run(&mut w, NONE, 40)].concat();
        (light, hits(&events)[0], told(&events, Effect::SharpSwap))
    };
    let (light, plain, none) = fight(None);
    let (same, sharp, once) = fight(Some(Effect::SharpSwap));
    assert_eq!((light, none, once), (same, 0, 1));
    let ratio = sharp as f32 / plain as f32;
    assert!((ratio - 1.5).abs() < 0.001, "{ratio}");
}

/// O fôlego depois de segurar um golpe de esqueleto com esta espada.
fn breath(w: &mut World) -> (f32, Vec<Event>) {
    w.enemies.clear();
    run(w, NONE, 60);
    w.player.pos = w.map.center();
    w.player.facing = Dir8::Right;
    w.player.stamina = 50.0;
    striking_skeleton(w, 1.0, 1);
    let events = w.step(&GUARD);
    w.enemies.clear();
    (w.player.stamina, events)
}

#[test]
fn steel_breath_answers_every_kind_of_defense() {
    // Bloqueio, aparo e contra-ataque.
    for sword in [SwordId::QuebraMuro, SwordId::Agulha, SwordId::VentoRaso] {
        let mut plain = knight(sword);
        don(&mut plain, RING, None);
        let (without, _) = breath(&mut plain);
        let mut w = knight(sword);
        don(&mut w, RING, Some(Effect::SteelBreath));
        let (with, events) = breath(&mut w);
        about(with - without, 20.0);
        assert_eq!(told(&events, Effect::SteelBreath), 1, "{sword:?}");
        // Só de novo depois de três segundos.
        let (again, events) = breath(&mut w);
        about(again, without);
        assert_eq!(told(&events, Effect::SteelBreath), 0);
        run(&mut w, NONE, 180);
        about(breath(&mut w).0, with);
    }
}

#[test]
fn steel_breath_already_helps_against_a_second_blow_in_the_same_step() {
    let mut w = knight(SwordId::QuebraMuro);
    don(&mut w, RING, Some(Effect::SteelBreath));
    w.player.stamina = 15.0;
    striking_skeleton(&mut w, 1.0, 1);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&GUARD);
    let blocks = events.iter().filter(|e| **e == Event::Blocked).count();
    assert_eq!(blocks, 2);
}

#[test]
fn live_step_heals_on_a_perfect_dodge_once_every_three_seconds() {
    let mut w = knight(SwordId::VentoRaso);
    don(&mut w, AMULET, Some(Effect::LiveStep));
    w.player.hp = w.player.max_hp / 2.0;
    let half = w.player.hp;
    let part = w.player.max_hp * 0.03;
    let dodge = |w: &mut World| {
        w.enemies.clear();
        run(w, NONE, 60);
        w.player.pos = w.map.center();
        w.player.stamina = w.player.max_stamina;
        striking_skeleton(w, 1.0, 1);
        let events = w.step(&DODGE_RIGHT);
        let perfect = |e: &Event| matches!(e, Event::PerfectDodge { .. });
        assert!(events.iter().any(perfect));
        w.enemies.clear();
        told(&events, Effect::LiveStep)
    };
    assert_eq!(dodge(&mut w), 1);
    about(w.player.hp, half + part);
    assert_eq!(dodge(&mut w), 0);
    // Tirar e vestir de novo não zera a espera.
    assert!(w.take_off(Slot::Amulet));
    don(&mut w, AMULET, Some(Effect::LiveStep));
    assert_eq!(dodge(&mut w), 0);
    run(&mut w, NONE, 180);
    assert_eq!(dodge(&mut w), 1);
    about(w.player.hp, half + part * 2.0);
}

#[test]
fn thick_hide_softens_the_blow_after_a_blow() {
    let mut w = knight(SwordId::VentoRaso);
    w.player.facing = Dir8::Left;
    let id = don(&mut w, AMULET, Some(Effect::ThickHide));
    about(blow(&mut w), 24.0);
    about(blow(&mut w), 24.0 * 0.7);
    // Ela acaba no golpe que amaciou.
    about(blow(&mut w), 24.0);
    // Ainda vale aos três segundos completos.
    w.player.hp = w.player.max_hp;
    run(&mut w, NONE, 119);
    about(blow(&mut w), 24.0 * 0.7);
    about(blow(&mut w), 24.0);
    w.player.hp = w.player.max_hp;
    // E depois passa.
    run(&mut w, NONE, 180);
    about(blow(&mut w), 24.0);
    // Tirar o amuleto encerra, mesmo vestindo de novo.
    assert!(w.take_off(Slot::Amulet));
    assert!(w.wear(id));
    about(blow(&mut w), 24.0);
    // O limite é do que vale sempre; a Casca tira do que sobra.
    w.player.bonus.sheet.add(AffixKind::Guard, 0.9);
    w.player.hp = w.player.max_hp;
    about(blow(&mut w), 24.0 * 0.5 * 0.7);
}

#[test]
fn a_blow_through_the_guard_arms_thick_hide() {
    let mut w = knight(SwordId::QuebraMuro);
    don(&mut w, AMULET, Some(Effect::ThickHide));
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&GUARD);
    assert!(events.contains(&Event::Blocked));
    assert!(w.player.hp < w.player.max_hp);
    about(blow(&mut w), 24.0 * 0.7);
}

/// Quem veste a Segunda Chance, com esta vida.
fn hanging(sword: SwordId, hp: f32) -> World {
    let mut w = knight(sword);
    don(&mut w, AMULET, Some(Effect::SecondChance));
    w.player.hp = hp;
    w
}

#[test]
fn second_chance_saves_once() {
    // Dois golpes no mesmo passo.
    let mut w = hanging(SwordId::VentoRaso, 10.0);
    w.player.facing = Dir8::Left;
    striking_skeleton(&mut w, 1.0, 1);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&NONE);
    assert!(w.player.alive());
    assert_eq!((w.player.hp, told(&events, Effect::SecondChance)), (1.0, 1));
    // Usada, o próximo derruba, mesmo tirando e vestindo de novo.
    assert!(w.take_off(Slot::Amulet));
    don(&mut w, AMULET, Some(Effect::SecondChance));
    blow(&mut w);
    assert!(!w.player.alive());

    // Com o escudo, e com dano de sobra passando pelo bloqueio.
    let mut w = hanging(SwordId::QuebraMuro, 1.5);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&GUARD);
    assert!(events.contains(&Event::Blocked));
    assert_eq!((w.player.hp, told(&events, Effect::SecondChance)), (1.0, 1));

    // Dois golpes no escudo no mesmo passo: o segundo não é salvo de novo.
    let mut w = hanging(SwordId::QuebraMuro, 1.5);
    striking_skeleton(&mut w, 1.0, 1);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&GUARD);
    assert_eq!(told(&events, Effect::SecondChance), 1);
    assert!(!w.player.alive());
}

#[test]
fn venom_and_spent_blood_leave_second_chance_alone() {
    let mut w = hanging(SwordId::VentoRaso, 2.0);
    (w.player.venom, w.player.sick) = (1.0, true);
    let events = run(&mut w, NONE, 120);
    assert_eq!((w.player.hp, told(&events, Effect::SecondChance)), (1.0, 0));
    // Ainda está inteira para o golpe.
    w.player.facing = Dir8::Left;
    striking_skeleton(&mut w, 1.0, 1);
    assert_eq!(told(&w.step(&NONE), Effect::SecondChance), 1);
    assert!(w.player.alive());

    let mut w = hanging(SwordId::UltimaGota, 3.0);
    let events = tap(&mut w, HEAVY, 60);
    assert_eq!((w.player.hp, told(&events, Effect::SecondChance)), (3.0, 0));
}

/// Gasta a Segunda Chance de quem está em uma partida.
fn spend(w: &mut World) -> usize {
    w.enemies.clear();
    w.player.hp = 1.0;
    w.player.facing = Dir8::Left;
    run(w, NONE, 60);
    striking_skeleton(w, 1.0, 1);
    let events = w.step(&NONE);
    w.enemies.clear();
    told(&events, Effect::SecondChance)
}

#[test]
fn resting_and_waking_up_restore_second_chance_and_the_save_keeps_it() {
    let mut w = game(ClassId::Knight, 1);
    don(&mut w, AMULET, Some(Effect::SecondChance));
    assert_eq!(spend(&mut w), 1);
    run(&mut w, NONE, 60);
    let events = use_marker(&mut w, Marker::Campfire(0));
    assert!(events.contains(&Event::Rested));
    assert_eq!(spend(&mut w), 1);

    // Fechar e abrir o jogo não devolve.
    let text = to_text(&w);
    let mut back = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(spend(&mut back), 0);
    assert!(!back.player.alive());
    // Quem fecha o jogo caído acorda com ela de volta.
    let text = to_text(&back);
    let mut woken = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(spend(&mut woken), 1);

    // Acordar depois de cair também devolve.
    run(&mut back, NONE, 200);
    assert!(back.player.alive());
    assert_eq!(spend(&mut back), 1);

    // Um save sem o campo abre com ela inteira.
    let text = to_text(&w);
    let old: String = text
        .lines()
        .filter(|line| !line.contains("second_chance_used"))
        .collect();
    assert!(old.len() < text.len());
    let mut back = from_text(&old, data(), all_lands()).unwrap();
    assert_eq!(spend(&mut back), 1);
}

#[test]
fn three_effects_work_together_and_none_sets_off_another() {
    let mut w = knight(SwordId::VentoRaso);
    arm(&mut w, 0, SwordId::VentoRaso, Some(Effect::GhostCut));
    don(&mut w, RING, Some(Effect::RedDrop));
    don(&mut w, AMULET, Some(Effect::LiveStep));
    w.player.hp = w.player.max_hp / 2.0;
    let half = w.player.hp;
    dummy(&mut w, vec2(0.0, 30.0));
    striking_skeleton(&mut w, 1.0, 1);
    w.enemies[1].hp = 100_000.0;
    let since = drain(&mut w);
    let events = w.step(&DODGE_RIGHT);
    assert_eq!(told(&events, Effect::GhostCut), 1);
    assert_eq!(told(&events, Effect::LiveStep), 1);
    // O corte do efeito não é um ataque crítico.
    assert_eq!(told(&events, Effect::RedDrop), 0);
    about(w.player.hp, half + w.player.max_hp * 0.03);
    assert_eq!(paid(&w, since), 0.0);

    // O golpe de verdade é respondido pelo anel.
    w.enemies.clear();
    run(&mut w, NONE, 60);
    w.player.pos = w.map.center();
    dummy(&mut w, vec2(14.0, 0.0));
    let events = crit_swing(&mut w);
    assert_eq!(told(&events, Effect::RedDrop), 1);
    assert_eq!(told(&events, Effect::LiveStep), 0);
}

/// Veste quatro peças do Sangue.
fn feast(w: &mut World) {
    for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot] {
        don(w, Item::Wear(slot, Family::Blood), None);
    }
    assert!(w.player.bonus.feast);
    // Ferido, o jogador apanharia a gota antes de ela ser contada.
    w.player.hp = w.player.max_hp;
}

fn orbs(w: &World) -> usize {
    w.drops.iter().filter(|d| d.prize == Prize::Orb).count()
}

#[test]
fn the_blood_set_drops_an_orb_when_a_boss_breaks() {
    let broken = |kind, four: bool| {
        let mut w = knight(SwordId::VentoRaso);
        if four {
            feast(&mut w);
        }
        w.player.bonus.sheet.add(AffixKind::Weight, 100_000.0);
        dummy_of(&mut w, kind, vec2(16.0, 0.0));
        swing(&mut w);
        assert!(w.enemies[0].stunned());
        let first = orbs(&w);
        // Com a postura já quebrada, não solta outra.
        swing(&mut w);
        assert_eq!(orbs(&w), first);
        first
    };
    assert_eq!(broken(EnemyKind::Bragar, true), 1);
    assert_eq!(broken(EnemyKind::Bragar, false), 0);
    assert_eq!(broken(EnemyKind::Slime, true), 0);
}

#[test]
fn keen_adds_up_from_ring_and_amulet() {
    let mut w = knight(SwordId::VentoRaso);
    for (item, value) in [(RING, 20), (AMULET, 10)] {
        let mut gear = w.roll_gear(item, Rarity::Celestial);
        gear.affixes = vec![Affix {
            kind: AffixKind::Keen,
            tier: 1,
            value,
        }];
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
    }
    let power = w.player.worn(Slot::Ring).unwrap().power(&w.data.loot);
    about(w.player.stat(AffixKind::Keen), power + 0.03);
}

#[test]
fn damage_taken_and_dodge_cost_stop_at_their_limits() {
    let mut w = knight(SwordId::VentoRaso);
    let mut gear = Gear::plain(900, Item::Weapon(SwordId::VentoRaso), Rarity::Common);
    gear.affixes = [(AffixKind::Guard, 300), (AffixKind::Light, 300)]
        .map(|(kind, value)| Affix {
            kind,
            tier: 1,
            value,
        })
        .to_vec();
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, 900));
    w.player.bonus.sheet.add(AffixKind::Guard, 0.4);
    w.player.bonus.sheet.add(AffixKind::Light, 0.5);
    w.player.facing = Dir8::Left;
    about(blow(&mut w), 12.0);

    run(&mut w, NONE, 120);
    w.player.stamina = 50.0;
    w.step(&DODGE_RIGHT);
    // 40% de 20, mais o que o fôlego recupera em um passo.
    about(w.player.stamina, 50.0 + 35.0 / 60.0 - 8.0);
}
