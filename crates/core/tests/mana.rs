//! A mana no lugar das cargas: a reserva, como volta, o que cada skill custa e a força que ela tem.

mod common;

use common::*;
use laminas_core::branch::Branch;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{AffixKind, Family, Slot};
use laminas_core::input::Input;
use laminas_core::loot::Rarity;
use laminas_core::mana::{MANA_PER_S, REF_LIGHT_S};
use laminas_core::map::Marker;
use laminas_core::math::{Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::{Action, Move, Phase};
use laminas_core::rules::MAX_KI;
use laminas_core::skill::{SkillId, SkillId::*};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// O que volta sozinho em um passo.
const PER_STEP: f32 = MANA_PER_S / 60.0;

const COSTS: [(SkillId, f32); 22] = [
    (Kunai, 28.0),
    (Roda, 22.0),
    (Risco, 25.0),
    (PassoCortante, 25.0),
    (PassoSombrio, 35.0),
    (PalmaDeVento, 40.0),
    (Badalada, 38.0),
    (Desafio, 45.0),
    (Crescente, 35.0),
    (Investida, 35.0),
    (TiroRecuado, 25.0),
    (BolaDeFogo, 30.0),
    (Roseira, 35.0),
    (MilPontos, 38.0),
    (Machadada, 60.0),
    (Tremor, 25.0),
    (MareRubra, 40.0),
    (SerpenteViva, 45.0),
    (ChuvaDeFlechas, 35.0),
    (CemPunhos, 55.0),
    (PrisaoDeGelo, 40.0),
    (LaminaRubra, 39.0),
];

fn close(got: f32, want: f32) {
    assert!((got - want).abs() < 0.01, "{got} não é {want}");
}

fn casts(events: &[Event]) -> usize {
    let skill = |e: &&Event| matches!(e, Event::Skill(_));
    events.iter().filter(skill).count()
}


/// Quanto de mana os golpes deram, descontada a que voltou sozinha. Parte de 10, longe do teto.
fn gained(w: &mut World, play: impl FnOnce(&mut World) -> Vec<Event>) -> (f32, Vec<Event>) {
    w.player.mana = 10.0;
    let before = w.steps;
    let events = play(w);
    let regen = (w.steps - before) as f32 * PER_STEP;
    (w.player.mana - 10.0 - regen, events)
}

fn knight(sword: SwordId) -> World {
    arena_with(ClassId::Knight, sword)
}

fn light_s(w: &World, sword: SwordId) -> f32 {
    w.data.sword(sword).light_s
}

#[test]
fn each_class_has_its_own_pool() {
    for (class, pool) in [
        (ClassId::Mage, 130.0),
        (ClassId::Monk, 115.0),
        (ClassId::Ronin, 100.0),
        (ClassId::Assassin, 100.0),
        (ClassId::Archer, 100.0),
        (ClassId::Knight, 90.0),
        (ClassId::Berserker, 90.0),
    ] {
        let w = arena_with(class, SwordId::VentoRaso);
        assert_eq!((w.player.mana, w.player.max_mana), (pool, pool), "{class:?}");
        let mut w = World::new_game(data(), all_lands(), class, 1);
        assert_eq!((w.player.mana, w.player.max_mana), (pool, pool), "{class:?}");
        // Subir de nível não a aumenta.
        w.player.gain_xp(100_000);
        assert_eq!(w.player.max_mana, pool);
    }
}

#[test]
fn mana_returns_slowly_in_a_fight() {
    let mut w = arena(SwordId::VentoRaso);
    // Alguém acordado por perto: a luta não acabou.
    dummy(&mut w, vec2(100.0, 0.0));
    w.player.mana = 10.0;
    run(&mut w, NONE, 600);
    close(w.player.mana, 10.0 + 10.0 * MANA_PER_S);
    run(&mut w, NONE, 60 * 450);
    assert_eq!(w.player.mana, w.player.max_mana);
}

#[test]
fn a_cut_gives_ten_times_its_light_time_once_however_many_it_hits() {
    for sword in [SwordId::VentoRaso, SwordId::QuebraMuro, SwordId::Agulha] {
        let mut w = knight(sword);
        for at in [vec2(16.0, 0.0), vec2(16.0, 1.0), vec2(16.0, -1.0)] {
            dummy(&mut w, at);
        }
        let (mana, events) = gained(&mut w, |w| tap(w, LIGHT, 60));
        assert_eq!(hits(&events).len(), 3, "{sword:?}");
        close(mana, 10.0 * light_s(&w, sword));
    }
    // Sem acertar, nada.
    let mut w = knight(SwordId::VentoRaso);
    close(gained(&mut w, |w| tap(w, LIGHT, 60)).0, 0.0);
}

#[test]
fn both_dagger_cuts_count_as_one_attack() {
    let mut w = knight(SwordId::DuasIrmas);
    dummy(&mut w, vec2(12.0, 0.0));
    let (mana, events) = gained(&mut w, |w| tap(w, LIGHT, 60));
    assert_eq!(hits(&events).len(), 2);
    close(mana, 10.0 * light_s(&w, SwordId::DuasIrmas));

    // A adaga atirada, na ida e na volta, também.
    let mut w = knight(SwordId::DuasIrmas);
    dummy(&mut w, vec2(40.0, 0.0));
    let (mana, events) = gained(&mut w, |w| tap(w, HEAVY, 90));
    assert_eq!(hits(&events).len(), 2);
    close(mana, 10.0 * light_s(&w, SwordId::DuasIrmas));
}

fn past_windup(w: &mut World, n: u8) {
    for _ in 0..90 {
        if matches!(&w.player.action, Action::Attack(a)
            if a.mv == Move::Light(n) && a.phase() != Phase::Windup)
        {
            return;
        }
        w.step(&NONE);
    }
    panic!("o leve {n} não saiu: {:?}", w.player.action);
}

/// O golpe do meio do combo depois de `lights` leves no vazio, contra alvos nestes lugares. Devolve a
/// mana que só ele deu e os acertos dele.
fn branch_gain(sword: SwordId, lights: u8, spots: &[Vec2]) -> (f32, usize, World) {
    let mut w = knight(sword);
    w.step(&LIGHT);
    for n in 1..lights {
        past_windup(&mut w, n);
        w.step(&LIGHT);
    }
    past_windup(&mut w, lights);
    // Os alvos só entram depois do corte do último leve.
    while matches!(&w.player.action, Action::Attack(a) if a.phase() == Phase::Active) {
        w.step(&NONE);
    }
    w.waves.clear();
    for &at in spots {
        dummy(&mut w, at);
    }
    let (mana, events) = gained(&mut w, |w| {
        let mut events = w.step(&HEAVY);
        events.extend(run(w, NONE, 120));
        events
    });
    (mana, hits(&events).len(), w)
}

#[test]
fn a_blow_that_hits_many_times_still_gives_once() {
    for (sword, branch) in [
        (SwordId::Agulha, Branch::Triple),
        (SwordId::MaosVazias, Branch::Flurry),
        (SwordId::CaminhoLongo, Branch::Windmill),
        (SwordId::DuasIrmas, Branch::Whirl),
        (SwordId::FimDeTarde, Branch::Fan),
        (SwordId::VelaDeOsso, Branch::Nova),
    ] {
        // Um alvo só leva uma das três flechas do leque: um em cada ponta dele.
        let spots = match branch {
            Branch::Fan => [vec2(60.0, 0.0), vec2(58.0, 13.0)],
            _ => [vec2(20.0, 0.0), vec2(20.0, 5.0)],
        };
        let (mana, landed, w) = branch_gain(sword, 2, &spots);
        assert!(landed >= 2, "{branch:?}: {landed}");
        close(mana, 10.0 * light_s(&w, sword));
    }
}

#[test]
fn a_shot_that_reaches_many_gives_once() {
    // A flecha perfeita atravessa a fila, e o orbe grande explode nos dois.
    for (sword, held, spots) in [
        (SwordId::FimDeTarde, 33, [vec2(40.0, 0.0), vec2(70.0, 0.0)]),
        (SwordId::VelaDeOsso, 45, [vec2(40.0, 0.0), vec2(46.0, 14.0)]),
    ] {
        let mut w = knight(sword);
        for at in spots {
            dummy(&mut w, at);
        }
        let (mana, events) = gained(&mut w, |w| {
            let mut events = run(w, HEAVY, held);
            events.extend(run(w, NONE, 60));
            events
        });
        assert_eq!(hits(&events).len(), 2, "{sword:?}");
        close(mana, 10.0 * light_s(&w, sword));
    }
}

#[test]
fn a_counter_gives_once_too() {
    let mut w = knight(SwordId::VentoRaso);
    dummy(&mut w, vec2(20.0, 8.0));
    striking_skeleton(&mut w, 1.0, 3);
    let (mana, events) = gained(&mut w, |w| tap(w, GUARD, 60));
    assert_eq!(hits(&events).len(), 2);
    close(mana, 10.0 * light_s(&w, SwordId::VentoRaso));
}

fn cast_of(w: &mut World, skill: SkillId) -> Vec<Event> {
    if skill == Roseira {
        striking_skeleton(w, 1.0, 3);
    } else {
        dummy(w, vec2(16.0, 0.0));
    }
    tap(w, SKILL, 150)
}

#[test]
fn every_skill_costs_exactly_what_the_table_says() {
    for (skill, cost) in COSTS {
        let mut w = with_skill(skill);
        assert_eq!(w.data.skill(skill).cost, cost, "{skill:?}");
        assert_eq!(w.player.mana_cost(0, &w.data), Some(cost), "{skill:?}");
        w.player.mana = w.player.max_mana;
        assert!(w.player.can_cast(0, &w.data), "{skill:?}");
        dummy(&mut w, vec2(16.0, 0.0));
        assert!(w.step(&SKILL).contains(&Event::Skill(skill)), "{skill:?}");
        assert_eq!(w.player.max_mana - w.player.mana, cost, "{skill:?}");
    }
    let w = with_skill(Roda);
    assert_eq!(w.player.mana_cost(1, &w.data), None, "espaço vazio");
    assert_eq!(w.player.mana_cost(7, &w.data), None);
    assert!(!w.player.can_cast(1, &w.data));
}

#[test]
fn skills_never_give_mana_back() {
    for (skill, cost) in COSTS {
        let mut w = with_skill(skill);
        let start = w.player.max_mana;
        w.player.mana = start;
        let before = w.steps;
        let events = cast_of(&mut w, skill);
        assert!(!hits(&events).is_empty(), "{skill:?}");
        close(w.player.mana, start - cost + (w.steps - before) as f32 * PER_STEP);
    }
}

#[test]
fn without_enough_mana_nothing_happens() {
    for (skill, cost) in COSTS {
        let mut w = with_modifier(skill, ModId::Sangria);
        w.player.mana = cost - 1.0;
        let hp = w.player.hp;
        assert!(!w.player.can_cast(0, &w.data));
        let events = w.step(&SKILL);
        assert!(events.is_empty(), "{skill:?}: {events:?}");
        assert_eq!(w.player.action, Action::Free, "{skill:?}");
        assert_eq!(w.player.hp, hp, "{skill:?}");
        close(w.player.mana, cost - 1.0 + PER_STEP);
    }
    // A Ressonância do Mago não lembra o que não saiu.
    let mut w = arena_with(ClassId::Mage, SwordId::VentoRaso);
    equip_skill(&mut w, Roda);
    w.player.mana = 0.0;
    w.step(&SKILL);
    assert_eq!(w.player.resonance_left(), 0);
}

#[test]
fn a_full_ki_pays_the_skill_with_no_mana_at_all() {
    let mut w = arena_with(ClassId::Monk, SwordId::VentoRaso);
    equip_skill(&mut w, Tremor);
    w.player.rule.ki = MAX_KI;
    w.player.mana = 0.0;
    assert_eq!(w.player.mana_cost(0, &w.data), Some(0.0));
    assert!(w.player.can_cast(0, &w.data));
    assert!(w.step(&SKILL).contains(&Event::Skill(Tremor)));
    assert_eq!(w.player.ki(), 0);
    close(w.player.mana, PER_STEP);
    // Com mana de sobra, o Ki paga e a mana fica.
    let mut w = arena_with(ClassId::Monk, SwordId::VentoRaso);
    equip_skill(&mut w, Tremor);
    w.player.rule.ki = MAX_KI;
    w.step(&SKILL);
    assert_eq!((w.player.ki(), w.player.mana), (0, w.player.max_mana));
}

#[test]
fn linked_steps_and_an_armed_fuse_do_not_charge_again() {
    let mut w = with_skill(PassoCortante);
    w.player.mana = 25.0;
    dummy(&mut w, vec2(34.0, 0.0));
    w.step(&SKILL);
    let events = run(&mut w, SKILL, 80);
    assert_eq!((casts(&events), hits(&events).len()), (2, 3));
    close(w.player.mana, 81.0 * PER_STEP);

    let mut w = with_modifier(Roda, ModId::Pavio);
    dummy(&mut w, vec2(16.0, 0.0));
    w.player.mana = 30.0;
    let events = tap(&mut w, SKILL, 30);
    assert!(w.fuse_mark().is_some() && hits(&events).is_empty());
    let events = run(&mut w, NONE, 200);
    assert!(!hits(&events).is_empty());
    close(w.player.mana, 30.0 - 22.0 + 231.0 * PER_STEP);
}

#[test]
fn lamina_rubra_costs_mana_and_life() {
    let mut w = with_skill(LaminaRubra);
    w.player.mana = 39.0;
    let max = w.player.max_hp;
    tap(&mut w, SKILL, 60);
    close(w.player.hp, max * 0.94);
    close(w.player.mana, 61.0 * PER_STEP);
}

#[test]
fn resting_waking_and_leveling_fill_it() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.mana = 3.0;
    let events = use_marker(&mut w, Marker::Campfire(0));
    assert!(events.contains(&Event::Rested));
    assert_eq!(w.player.mana, w.player.max_mana);

    w.player.mana = 3.0;
    w.player.hp = 0.0;
    w.player.action = Action::Dead;
    assert!(run(&mut w, NONE, 600).contains(&Event::Respawned));
    assert_eq!(w.player.mana, w.player.max_mana);

    w.player.mana = 3.0;
    assert!(w.player.gain_xp(1000) > 0);
    assert_eq!(w.player.mana, w.player.max_mana);
    // Experiência que não sobe nível não enche.
    w.player.mana = 3.0;
    assert_eq!(w.player.gain_xp(1), 0);
    assert_eq!(w.player.mana, 3.0);
}

/// Os números do jogo, com um montante que bate por segundo o mesmo que a Vento Raso.
fn even_swords() -> laminas_core::data::GameData {
    let swords = include_str!("../../../data/swords.ron");
    let even = swords.replace("base: 17, light_s: 0.60", "base: 13, light_s: 0.60");
    assert_ne!(swords, even);
    with_swords(&even)
}

/// O dano da skill com esta arma na mão, em um alvo à frente.
fn strength(skill: SkillId, sword: SwordId) -> f32 {
    let mut w = knight(sword);
    w.data = even_swords();
    w.player.level = 30;
    equip_skill(&mut w, skill);
    dummy(&mut w, vec2(16.0, 0.0));
    hits(&tap(&mut w, SKILL, 60))[0] as f32
}

#[test]
fn a_skill_is_as_strong_with_any_weapon_of_the_same_damage_per_second() {
    use SwordId::*;
    assert_eq!(data().sword(VentoRaso).light_s, REF_LIGHT_S);
    assert_eq!(data().sword(VentoRaso).skill_pace(), 1.0);
    for skill in [Roda, Risco] {
        let base = strength(skill, VentoRaso);
        for sword in [DuasIrmas, MaosVazias, CaminhoLongo, QuebraMuro] {
            let ratio = strength(skill, sword) / base;
            assert!((ratio - 1.0).abs() < 0.05, "{skill:?} {sword:?}: {ratio}");
        }
        // O arco e o cajado seguem perto de 70%.
        for sword in [FimDeTarde, VelaDeOsso] {
            let ratio = strength(skill, sword) / base;
            assert!((ratio - 0.7).abs() < 0.035, "{skill:?} {sword:?}: {ratio}");
        }
    }
}

#[test]
fn the_skill_takes_the_weapon_in_hand_when_it_is_used() {
    use SwordId::{FimDeTarde, VentoRaso};
    let hit = |filler, caster| {
        let mut w = with_skill(Risco);
        w.data = data();
        w.player.equipped = [Some(filler), Some(caster)];
        // Enche batendo com uma e solta com a outra.
        w.player.mana = 20.0;
        dummy(&mut w, vec2(14.0, 0.0));
        for _ in 0..8 {
            tap(&mut w, LIGHT, 60);
        }
        assert!(w.player.mana >= 30.0);
        w.enemies.clear();
        w.waves.clear();
        if filler != caster {
            tap(&mut w, SWAP, 60);
        }
        assert_eq!(w.player.sword(), Some(caster));
        dummy(&mut w, vec2(60.0, 0.0));
        hits(&tap(&mut w, SKILL, 60))[0]
    };
    assert_eq!(hit(FimDeTarde, VentoRaso), hit(VentoRaso, VentoRaso));
    assert_eq!(hit(VentoRaso, FimDeTarde), hit(FimDeTarde, FimDeTarde));
    assert!(hit(FimDeTarde, VentoRaso) > hit(VentoRaso, FimDeTarde));
}

#[test]
fn two_buttons_in_the_same_step_with_mana_for_one_cast_only_one() {
    let both = Input {
        skills: [true, true, false],
        ..NONE
    };
    for (slots, spent) in [([Roda, Desafio], 22.0), ([Desafio, Roda], 22.0), ([Roda, Risco], 22.0)] {
        let mut w = arena(SwordId::VentoRaso);
        w.player.level = 14;
        w.player.loadout.taught.extend(slots);
        for (slot, skill) in slots.into_iter().enumerate() {
            assert!(w.player.put_skill(slot, Some(skill)));
        }
        w.player.mana = 30.0;
        let events = run(&mut w, both, 90);
        assert_eq!(casts(&events), 1, "{slots:?}");
        assert!(events.contains(&Event::Skill(Roda)));
        close(w.player.mana, 30.0 - spent + 90.0 * PER_STEP);
    }
}

#[test]
fn swapping_weapon_or_piece_in_the_middle_of_a_skill_charges_nothing_twice() {
    for after in 1..40 {
        let mut w = with_skill(Roda);
        w.player.equipped[1] = Some(SwordId::QuebraMuro);
        w.player.mana = 50.0;
        dummy(&mut w, vec2(16.0, 0.0));
        let mut events = w.step(&SKILL);
        events.extend(run(&mut w, NONE, after));
        events.extend(w.step(&SWAP));
        events.extend(run(&mut w, NONE, 60));
        assert_eq!(casts(&events), 1);
        let gain = w.player.mana - 28.0 - (after + 62) as f32 * PER_STEP;
        // O golpe de troca que acerta é um ataque de arma e rende o dele; a skill, nada.
        assert!(gain.abs() < 0.01 || (gain - 6.0).abs() < 0.01, "{after}: {gain}");
    }
}

#[test]
fn changing_pieces_in_the_middle_of_a_skill_charges_nothing_twice() {
    for after in [1, 8, 15, 22] {
        let mut w = with_skill(Roda);
        let helm = w.roll_gear(Item::Wear(Slot::Helm, Family::Wanderer), Rarity::Celestial);
        let blade = w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Celestial);
        let (helm_id, blade_id) = (helm.id, blade.id);
        w.collect_gear(helm, &mut Vec::new());
        w.collect_gear(blade, &mut Vec::new());
        w.player.mana = 50.0;
        dummy(&mut w, vec2(16.0, 0.0));
        let mut events = w.step(&SKILL);
        events.extend(run(&mut w, NONE, after));
        assert!(w.wear(helm_id) && w.player.equip_gear(0, blade_id));
        events.extend(run(&mut w, NONE, 60));
        assert_eq!(casts(&events), 1);
        close(w.player.mana, 28.0 + (after + 61) as f32 * PER_STEP);
    }
}

#[test]
fn putting_on_and_taking_off_a_piece_fills_nothing() {
    let mut w = arena(SwordId::VentoRaso);
    let helm = Item::Wear(Slot::Helm, Family::Wanderer);
    let gear = w.roll_gear(helm, Rarity::Celestial);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    let blade = w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Celestial);
    let edge = blade.id;
    w.collect_gear(blade, &mut Vec::new());
    w.player.mana = 12.0;
    assert!(w.wear(id));
    assert!(w.player.equip_gear(0, edge));
    assert!(w.take_off(Slot::Helm));
    assert!(w.player.equip(1, SwordId::VentoRaso));
    let expected_max = 100.0 + w.player.stat(AffixKind::Mana);
    assert_eq!((w.player.mana, w.player.max_mana), (12.0, expected_max));
}

#[test]
fn a_free_link_costs_nothing_and_only_while_it_can_happen() {
    let mut w = with_skill(SkillId::PassoCortante);
    dummy(&mut w, vec2(20.0, 0.0));
    let cost = w.data.skill(SkillId::PassoCortante).cost;
    w.player.mana = cost;
    let mut free = false;
    for t in 0..60 {
        w.step(if t == 0 { &SKILL } else { &NONE });
        let hit = w.enemies[0].hp < 100_000.0;
        let now = w.player.mana_cost(0, &w.data).unwrap();
        let busy = !matches!(w.player.action, laminas_core::player::Action::Free);
        assert_eq!(now == 0.0, hit && busy, "passo {t}");
        assert_eq!(w.player.can_cast(0, &w.data), now == 0.0 || w.player.mana >= cost);
        free |= now == 0.0;
    }
    assert!(free);
    // Sem acertar ninguém não há emenda.
    let mut w = with_skill(SkillId::PassoCortante);
    w.player.mana = cost;
    for t in 0..20 {
        w.step(if t == 0 { &SKILL } else { &NONE });
        assert_eq!(w.player.mana_cost(0, &w.data), Some(cost));
    }
}

#[test]
fn away_from_a_fight_the_mana_comes_back_fast() {
    use laminas_core::enemy::EnemyState;
    let gained = |state: Option<EnemyState>| {
        let mut w = game(ClassId::Ronin, 1);
        w.enemies.clear();
        if let Some(state) = state {
            let far = w.player.pos + vec2(60.0, 0.0);
            w.spawn(laminas_core::data::EnemyKind::Slime, far);
            w.enemies[0].state = state;
        }
        run(&mut w, NONE, 250);
        w.player.mana = 0.0;
        w.step(&NONE);
        w.player.mana * 60.0
    };
    // Sem ninguém atrás do jogador, enche em uns doze segundos.
    assert!((gained(None) - 8.0).abs() < 0.01);
    let stunned = EnemyState::Stunned { left: 600 };
    assert!((gained(Some(stunned)) - MANA_PER_S).abs() < 0.01, "em luta volta devagar");
}
