//! Os status de ataque medidos em luta: o que somam, o que multiplicam, as chances de efeito, a
//! Duração, a Velocidade e a Área.
mod common;

use std::collections::BTreeMap;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, Gear, GearId, Slot};
use laminas_core::input::Input;
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Dir8, Vec2, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::{Action, AttackState, Move};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

use AffixKind::*;

/// Força alta, para os arredondamentos não esconderem os fatores.
/// Um nível alto, para os arredondamentos sumirem: o dano fica 41 vezes o do nível 1.
const LEVEL: u32 = 501;

/// Guarda uma peça com estes status. Os valores são em décimos: 500 é 50%.
fn give(w: &mut World, item: Item, stats: &[(AffixKind, u32)]) -> GearId {
    let mut gear = w.roll_gear(item, Rarity::Common);
    gear.affixes = stats
        .iter()
        .map(|&(kind, value)| Affix {
            kind,
            tier: 1,
            value,
        })
        .collect();
    gear.ethereal = false;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    id
}

fn arm(w: &mut World, sword: SwordId, stats: &[(AffixKind, u32)]) -> GearId {
    let id = give(w, Item::Weapon(sword), stats);
    assert!(w.player.equip_gear(0, id));
    id
}

/// Veste um amuleto com estes status.
fn charm(w: &mut World, stats: &[(AffixKind, u32)]) -> GearId {
    let id = give(w, Item::Amulet(CharmKind::Fang), stats);
    w.take_off(Slot::Amulet);
    assert!(w.wear(id));
    id
}

/// A arena vazia, com esta arma e estes status nela.
fn world(sword: SwordId, stats: &[(AffixKind, u32)]) -> World {
    let mut w = World::arena(data(), ClassId::Ronin, sword, 1);
    arm(&mut w, sword, stats);
    w.player.facing = Dir8::Right;
    w.player.level = LEVEL;
    w
}

fn facing_dummy(sword: SwordId, stats: &[(AffixKind, u32)]) -> World {
    let mut w = world(sword, stats);
    dummy(&mut w, vec2(16.0, 0.0));
    w
}

/// Anda o mundo com os alvos presos no lugar.
fn pinned(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let spots: Vec<Vec2> = w.enemies.iter().map(|e| e.pos).collect();
    let mut events = Vec::new();
    for _ in 0..steps {
        events.extend(w.step(&input));
        for (enemy, at) in w.enemies.iter_mut().zip(&spots) {
            enemy.pos = *at;
        }
    }
    events
}

fn press(w: &mut World, input: Input, rest: u32) -> Vec<Event> {
    let mut events = pinned(w, input, 1);
    events.extend(pinned(w, NONE, rest));
    events
}

/// A arena com a skill pronta para sair, com um alvo a `offset`.
fn caster(skill: SkillId, stats: &[(AffixKind, u32)], offset: Vec2) -> World {
    let mut w = world(SwordId::VentoRaso, stats);
    equip_skill(&mut w, skill);
    mana_for(&mut w, 1);
    dummy(&mut w, offset);
    w
}

fn fitted(skill: SkillId, id: ModId, stats: &[(AffixKind, u32)]) -> World {
    let mut w = caster(skill, stats, vec2(16.0, 0.0));
    w.player.loadout.mods.push(id);
    assert!(w.fit(0, id));
    w
}

fn echoes(events: &[Event], of: Echo) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Echo { amount, echo, .. } if *echo == of => Some(*amount),
            _ => None,
        })
        .collect()
}

fn first_hit(events: &[Event]) -> i32 {
    *hits(events).first().expect("o golpe não acertou")
}

fn total(amounts: &[i32]) -> i32 {
    amounts.iter().sum()
}

/// `got` é `base` vezes `times`, com a folga dos arredondamentos.
#[track_caller]
fn scaled(got: i32, base: i32, times: f32) {
    let want = base as f32 * times;
    assert!(
        (got as f32 - want).abs() <= 2.0 + want * 0.004,
        "{got}, e não {base} x {times} = {want}"
    );
}

fn light_hit(stats: &[(AffixKind, u32)]) -> i32 {
    let mut w = facing_dummy(SwordId::VentoRaso, stats);
    first_hit(&press(&mut w, LIGHT, 40))
}

fn skill_hit(skill: SkillId, stats: &[(AffixKind, u32)]) -> i32 {
    let mut w = caster(skill, stats, vec2(24.0, 0.0));
    first_hit(&press(&mut w, SKILL, 120))
}

#[test]
fn equal_stats_add_and_different_ones_multiply() {
    // Metade na arma e metade no amuleto vale o mesmo que tudo na arma.
    let split = |weapon: &[(AffixKind, u32)], worn: &[(AffixKind, u32)]| {
        let mut w = facing_dummy(SwordId::VentoRaso, weapon);
        charm(&mut w, worn);
        first_hit(&press(&mut w, LIGHT, 40))
    };
    let half = [(Edge, 200)];
    assert_eq!(split(&half, &half), split(&[(Edge, 400)], &[]));
    assert!(split(&half, &half) > split(&half, &[]));

    let roda = skill_hit(SkillId::Roda, &[]);
    scaled(skill_hit(SkillId::Roda, &[(Edge, 200), (Skill, 200)]), roda, 1.44);
}

#[test]
fn skill_damage_raises_skills_and_nothing_else() {
    assert_eq!(light_hit(&[(Skill, 500)]), light_hit(&[]));
    for skill in [SkillId::Roda, SkillId::Kunai, SkillId::BolaDeFogo] {
        scaled(skill_hit(skill, &[(Skill, 500)]), skill_hit(skill, &[]), 1.5);
    }
}

#[test]
fn a_theme_raises_the_direct_damage_of_its_skills_and_nothing_else() {
    use SkillId::*;
    let all = [(Fire, 500), (Venom, 500), (Blood, 500)];
    assert_eq!(light_hit(&all), light_hit(&[]));
    scaled(skill_hit(Roda, &all), skill_hit(Roda, &[]), 1.0);
    let cases = [
        (BolaDeFogo, Fire),
        (SerpenteViva, Venom),
        (LaminaRubra, Blood),
        (MareRubra, Blood),
    ];
    for (skill, theme) in cases {
        let plain = skill_hit(skill, &[]);
        for kind in [Fire, Venom, Blood] {
            let times = if kind == theme { 1.5 } else { 1.0 };
            scaled(skill_hit(skill, &[(kind, 500)]), plain, times);
        }
    }
}

/// O primeiro golpe e a soma dos pulsos de `echo` que ele deixa.
fn effect(mut w: World, input: Input, echo: Echo) -> (i32, i32) {
    let events = press(&mut w, input, 500);
    (first_hit(&events), total(&echoes(&events, echo)))
}

#[test]
fn a_theme_and_the_damage_reach_each_pulse_once() {
    // As armas dos reinos.
    for (sword, kind, echo) in [
        (SwordId::FioDaForja, Fire, Echo::Ember),
        (SwordId::LinguaBifida, Venom, Echo::Venom),
    ] {
        let (hit, pulses) = effect(facing_dummy(sword, &[]), LIGHT, echo);
        assert!(pulses > 0, "{sword:?} não deixou efeito");
        let up = facing_dummy(sword, &[(Edge, 200), (kind, 500)]);
        let (raised, more) = effect(up, LIGHT, echo);
        scaled(raised, hit, 1.2);
        scaled(more, pulses, 1.2 * 1.5);
    }
    // Os modificadores.
    for (skill, id, kind, echo, direct) in [
        (SkillId::Roda, ModId::Brasa, Fire, Echo::Ember, 1.0),
        (SkillId::Roda, ModId::Peconha, Venom, Echo::Venom, 1.0),
        (SkillId::MareRubra, ModId::Sangria, Blood, Echo::Blood, 1.5),
    ] {
        let (hit, pulses) = effect(fitted(skill, id, &[]), SKILL, echo);
        assert!(pulses > 0, "{id:?} não deixou efeito");
        let up = fitted(skill, id, &[(Edge, 200), (Skill, 200), (kind, 500)]);
        let (raised, more) = effect(up, SKILL, echo);
        scaled(raised, hit, 1.44 * direct);
        scaled(more, pulses, 1.44 * 1.5);
    }
    // A mordida da serpente deixa uma dose.
    let bite = |stats: &[(AffixKind, u32)]| {
        let w = caster(SkillId::SerpenteViva, stats, vec2(24.0, 0.0));
        pulses(w, SKILL, Echo::Venom)[0]
    };
    assert!(bite(&[]) > 0);
    scaled(bite(&[(Venom, 500)]), bite(&[]), 1.5);
}

#[test]
fn weight_shakes_the_posture_more() {
    let taken = |mut w: World, input| {
        let before = w.enemies[0].posture;
        press(&mut w, input, 40);
        before - w.enemies[0].posture
    };
    let light = |stats: &[(AffixKind, u32)]| taken(facing_dummy(SwordId::VentoRaso, stats), LIGHT);
    let roda = |stats: &[(AffixKind, u32)]| {
        taken(caster(SkillId::Roda, stats, vec2(16.0, 0.0)), SKILL)
    };
    let heavier: &[(AffixKind, u32)] = &[(Weight, 500)];
    for (plain, heavy) in [(light(&[]), light(heavier)), (roda(&[]), roda(heavier))] {
        assert!(plain > 0.0);
        assert!((heavy - plain * 1.5).abs() < 0.01, "{plain} -> {heavy}");
    }
}

/// O corte carregado solto no brilho, que é sempre crítico.
fn glint(w: &mut World) -> Vec<Event> {
    let mut events = pinned(w, HEAVY, 36);
    events.extend(pinned(w, NONE, 300));
    events
}

#[test]
fn cruel_raises_only_the_critical_damage() {
    let crit = |stats| first_hit(&glint(&mut facing_dummy(SwordId::VentoRaso, stats)));
    scaled(crit(&[(Cruel, 500)]), crit(&[]), 2.5 / 2.0);
    assert_eq!(light_hit(&[(Cruel, 500)]), light_hit(&[]));
}

const CHANCES: [(AffixKind, u32); 3] = [(Burn, 1000), (Poison, 1000), (Bleed, 1000)];

#[test]
fn effects_do_not_crit_and_keep_the_strength_of_the_design() {
    let plain = light_hit(&[]);
    let light_s = data().sword(SwordId::VentoRaso).light_s;
    let burn = (plain as f32 * 0.06 / light_s).round() as i32;
    let dose = (plain as f32 * 0.10 * 0.24 / light_s).round() as i32;

    let mut w = facing_dummy(SwordId::VentoRaso, &CHANCES);
    let events = press(&mut w, LIGHT, 500);
    for amount in echoes(&events, Echo::Ember) {
        scaled(amount, burn, 1.0);
    }
    for amount in echoes(&events, Echo::Venom) {
        scaled(amount, dose, 1.0);
    }
    // A Sangria: um quinto do golpe, em seis pulsos.
    let drip = echoes(&events, Echo::Blood);
    assert_eq!(drip.len(), 6, "{drip:?}");
    scaled(total(&drip), plain, 0.20);
    assert_eq!(echoes(&events, Echo::Ember).len(), 5);
    assert_eq!(echoes(&events, Echo::Venom).len(), 9);

    let mut w = facing_dummy(SwordId::VentoRaso, &CHANCES);
    let events = glint(&mut w);
    assert!(events.iter().any(|e| matches!(e, Event::Hit { crit: true, .. })));
    scaled(echoes(&events, Echo::Ember)[0], burn, 1.0);
    scaled(echoes(&events, Echo::Venom)[0], dose, 1.0);
    // O pesado fere mais que o leve, mas sem contar o crítico.
    let crit = first_hit(&events);
    scaled(total(&echoes(&events, Echo::Blood)), crit, 0.20 / 2.0);
}

/// O que ficou no alvo: fogo, doses e sangramento.
fn left_on(w: &World) -> (bool, bool, bool) {
    let foe = &w.enemies[0];
    (
        foe.burning > 0,
        foe.doses > 0,
        foe.suffers(ModId::Sangria),
    )
}

/// Ataca até ver o que ficou, guardando tudo que passou pelo alvo.
fn ever_left(w: &mut World, input: Input, steps: u32) -> (bool, bool, bool) {
    let mut seen = (false, false, false);
    let mut pressed = input;
    for _ in 0..steps {
        pinned(w, pressed, 1);
        pressed = NONE;
        let now = left_on(w);
        seen = (seen.0 || now.0, seen.1 || now.1, seen.2 || now.2);
    }
    seen
}

#[test]
fn chances_apply_to_every_weapon() {
    for sword in SwordId::ALL {
        let mut w = facing_dummy(sword, &CHANCES);
        let seen = ever_left(&mut w, LIGHT, 90);
        assert_eq!(seen, (true, true, true), "{sword:?}");
    }
}

#[test]
fn chances_apply_to_every_skill() {
    for skill in SkillId::ALL {
        let mut w = caster(skill, &CHANCES, vec2(24.0, 0.0));
        let seen = if skill == SkillId::Roseira {
            // Os espinhos só ferem quem ataca.
            striking_skeleton(&mut w, 1.0, 20);
            w.enemies.swap(0, 1);
            w.enemies[0].hp = 100_000.0;
            ever_left(&mut w, SKILL, 200)
        } else {
            ever_left(&mut w, SKILL, 200)
        };
        assert_eq!(seen, (true, true, true), "{skill:?}");
    }
}

#[test]
fn each_attack_rolls_once_for_each_enemy() {
    let poison = [(Poison, 1000)];
    let doses = |mut w: World, input| {
        // O Pavio demora a estourar; a dose ainda não acabou.
        press(&mut w, input, 250);
        w.enemies[0].doses
    };
    // Os dois cortes do leve das adagas.
    assert_eq!(doses(facing_dummy(SwordId::DuasIrmas, &poison), LIGHT), 1);
    for skill in [SkillId::CemPunhos, SkillId::MilPontos, SkillId::Kunai] {
        let w = caster(skill, &poison, vec2(16.0, 0.0));
        assert_eq!(doses(w, SKILL), 1, "{skill:?}");
    }
    for (skill, id) in [
        (SkillId::Kunai, ModId::Leque),
        (SkillId::Risco, ModId::Retorno),
        (SkillId::Roda, ModId::Pavio),
    ] {
        assert_eq!(doses(fitted(skill, id, &poison), SKILL), 1, "{id:?}");
    }
    // Cada ataque novo sorteia de novo, e dois alvos sorteiam cada um o seu.
    let mut w = facing_dummy(SwordId::VentoRaso, &poison);
    dummy(&mut w, vec2(16.0, 6.0));
    press(&mut w, LIGHT, 40);
    press(&mut w, LIGHT, 40);
    assert_eq!((w.enemies[0].doses, w.enemies[1].doses), (2, 2));
}

#[test]
fn a_chance_below_certain_hits_some_attacks_and_not_others() {
    let mut w = facing_dummy(SwordId::VentoRaso, &[(Poison, 500)]);
    let mut caught = 0;
    let home = w.player.pos;
    for _ in 0..200 {
        w.player.pos = home;
        w.enemies[0] = {
            let mut fresh = facing_dummy(SwordId::VentoRaso, &[]).enemies.remove(0);
            fresh.id = w.enemies[0].id;
            fresh
        };
        press(&mut w, LIGHT, 60);
        caught += u32::from(w.enemies[0].doses > 0);
    }
    assert!((70..=130).contains(&caught), "{caught} de 200");
}

#[test]
fn without_chances_the_piece_dice_stay_where_they_were() {
    let next = |fight: bool| {
        let mut w = facing_dummy(SwordId::VentoRaso, &[]);
        if fight {
            pinned(&mut w, LIGHT, 200);
        }
        format!("{:?}", w.roll_gear(Item::Weapon(SwordId::Agulha), Rarity::Rare).affixes)
    };
    assert_eq!(next(true), next(false));
}

/// Um golpe forte, e depois um fraco com a mesma peça.
fn strong_then_weak(sword: SwordId, stats: &[(AffixKind, u32)]) -> (World, Vec<Event>, u32) {
    let mut w = facing_dummy(sword, stats);
    press(&mut w, LIGHT, 45);
    w.player.level = 1;
    let burning = w.enemies[0].burning;
    let events = press(&mut w, LIGHT, 20);
    (w, events, burning)
}

#[test]
fn a_weak_chance_never_takes_the_place_of_a_stronger_effect() {
    let strong = {
        let mut w = facing_dummy(SwordId::VentoRaso, &CHANCES);
        press(&mut w, LIGHT, 500)
    };
    let (mut w, mut events, burning) = strong_then_weak(SwordId::VentoRaso, &CHANCES);
    // Nem o tempo recomeça.
    assert!(w.enemies[0].burning < burning);
    assert_eq!(w.enemies[0].doses, 1);
    events.extend(pinned(&mut w, NONE, 500));
    for echo in [Echo::Ember, Echo::Venom] {
        for amount in echoes(&events, echo) {
            assert_eq!(amount, echoes(&strong, echo)[0], "{echo:?}");
        }
    }
    // O fraco não soma nem troca o sangramento: sobra o que faltava do forte.
    let dripped = total(&echoes(&events, Echo::Blood));
    assert!(dripped < total(&echoes(&strong, Echo::Blood)));
}

#[test]
fn a_chance_as_strong_as_the_effect_refreshes_it() {
    let mut w = facing_dummy(SwordId::VentoRaso, &CHANCES);
    press(&mut w, LIGHT, 100);
    let burning = w.enemies[0].burning;
    press(&mut w, LIGHT, 20);
    assert!(w.enemies[0].burning > burning);
    assert_eq!(w.enemies[0].doses, 2);
}

#[test]
fn realm_weapons_keep_applying_their_effect_whatever_its_strength() {
    let (w, _, burning) = strong_then_weak(SwordId::FioDaForja, &[]);
    assert!(w.enemies[0].burning > burning);
}

/// Os pulsos de `echo` que um só golpe deixa.
fn pulses(mut w: World, input: Input, echo: Echo) -> Vec<i32> {
    echoes(&press(&mut w, input, 900), echo)
}

#[test]
fn linger_gives_more_pulses_of_the_same_strength() {
    let burn = |l| pulses(facing_dummy(SwordId::FioDaForja, &[(Linger, l)]), LIGHT, Echo::Ember);
    let (plain, double) = (burn(0), burn(1000));
    assert_eq!(double, vec![plain[0]; plain.len() * 2]);
    // Um status pequeno ainda dá a parte dele de um pulso.
    let little = burn(100);
    assert_eq!(little[..plain.len()], plain[..]);
    assert_eq!(little.len(), plain.len() + 1);
    scaled(little[plain.len()], plain[0], 0.5);

    let dose = |l| pulses(facing_dummy(SwordId::LinguaBifida, &[(Linger, l)]), LIGHT, Echo::Venom);
    let (plain, double) = (dose(0), dose(1000));
    assert!(double.len() >= plain.len() * 2, "{double:?}");
    assert!(double.iter().all(|&d| d == plain[0]), "{double:?}");
    assert!(total(&dose(40)) > total(&plain));

    for (skill, id, echo) in [
        (SkillId::Roda, ModId::Brasa, Echo::Ember),
        (SkillId::MareRubra, ModId::Sangria, Echo::Blood),
    ] {
        let wound = |l| pulses(fitted(skill, id, &[(Linger, l)]), SKILL, echo);
        let (plain, double) = (wound(0), wound(1000));
        assert_eq!(double.len(), plain.len() * 2, "{id:?}");
        scaled(total(&double), total(&plain), 2.0);
        assert!(total(&wound(40)) > total(&plain), "{id:?}");
    }

    let drip = |l| {
        let stats = [(Bleed, 1000), (Linger, l)];
        pulses(facing_dummy(SwordId::VentoRaso, &stats), LIGHT, Echo::Blood)
    };
    assert_eq!(drip(1000).len(), drip(0).len() * 2);

    let roses = |l| {
        let mut w = facing_dummy(SwordId::EspinhoDaRainha, &[(Linger, l)]);
        w.player.soul.roses = 3;
        pulses(w, LIGHT, Echo::Blood)
    };
    assert_eq!(roses(1000).len(), roses(0).len() * 2);
    assert_eq!(roses(1000)[0], roses(0)[0]);
}

/// Os ataques que começaram enquanto o comando ficou apertado.
fn started(w: &mut World, input: Input, steps: u32) -> (Vec<AttackState>, Vec<Event>) {
    let mut attacks = Vec::new();
    let mut events = Vec::new();
    let mut last: Option<(Move, u32)> = None;
    let home = w.player.pos;
    for _ in 0..steps {
        events.extend(pinned(w, input, 1));
        if let Action::Attack(a) = &w.player.action {
            if last.is_none_or(|(mv, t)| mv != a.mv || a.t < t) {
                attacks.push(a.clone());
                // Quem avança a cada golpe acabaria passando do alvo.
                w.player.pos = home;
            }
            last = Some((a.mv, a.t));
        } else {
            last = None;
        }
    }
    (attacks, events)
}

/// Se o golpe já passou do corte, que é quando a troca emenda.
fn recovering(w: &World) -> bool {
    use laminas_core::player::Phase;
    matches!(&w.player.action, Action::Attack(a) if a.phase() == Phase::Recovery)
}

fn wait_recovery(w: &mut World) {
    for _ in 0..80 {
        if recovering(w) {
            return;
        }
        pinned(w, NONE, 1);
    }
}

fn first_attack(mut w: World, input: Input) -> AttackState {
    let (attacks, _) = started(&mut w, input, 90);
    attacks.into_iter().next().expect("nenhum ataque")
}

fn hasted(total: u32) -> u32 {
    (total as f32 / 1.2).round() as u32
}

#[test]
fn haste_shortens_attacks_but_not_skills_dodge_or_parry() {
    let quick = [(Haste, 200)];
    for input in [LIGHT, HEAVY] {
        let of = |stats| first_attack(facing_dummy(SwordId::VentoRaso, stats), input);
        assert_eq!(of(&quick).total, hasted(of(&[]).total));
    }
    // Combo, golpe final e troca.
    let branch = |stats| {
        let mut w = facing_dummy(SwordId::VentoRaso, stats);
        press(&mut w, LIGHT, 0);
        pinned(&mut w, NONE, 8);
        pinned(&mut w, HEAVY, 1);
        let (attacks, _) = started(&mut w, NONE, 60);
        let found = attacks.into_iter().find(|a| matches!(a.mv, Move::Branch(_)));
        found.expect("sem combo").total
    };
    assert_eq!(branch(&quick), hasted(branch(&[])));
    let finisher = |stats| {
        let mut w = facing_dummy(SwordId::VentoRaso, stats);
        w.enemies[0].state = laminas_core::enemy::EnemyState::Stunned { left: 600 };
        first_attack(w, LIGHT).total
    };
    assert_eq!(finisher(&quick), hasted(finisher(&[])));
    let swap = |stats| {
        let mut w = facing_dummy(SwordId::VentoRaso, stats);
        let id = give(&mut w, Item::Weapon(SwordId::Agulha), stats);
        assert!(w.player.equip_gear(1, id));
        press(&mut w, LIGHT, 0);
        wait_recovery(&mut w);
        first_attack(w, SWAP)
    };
    assert_eq!(swap(&quick).mv, Move::Transition);
    assert_eq!(swap(&quick).total, hasted(swap(&[]).total));
    // O preparo do arco.
    let draw = |stats| {
        let mut w = facing_dummy(SwordId::FimDeTarde, stats);
        (1..90)
            .find(|_| {
                pinned(&mut w, HEAVY, 1);
                w.player.draw() == Some(1.0)
            })
            .expect("o arco não encheu")
    };
    assert_eq!(draw(&[(Haste, 500)]), 20);
    assert_eq!(draw(&[]), 30);

    let skill = |stats| {
        let w = caster(SkillId::Roda, stats, vec2(16.0, 0.0));
        first_attack(w, SKILL).total
    };
    assert_eq!(skill(&[(Haste, 500)]), skill(&[]));
    for input in [DODGE_RIGHT, GUARD] {
        let steps = |stats| {
            let mut w = facing_dummy(SwordId::VentoRaso, stats);
            (0..60)
                .map(|n| {
                    pinned(&mut w, if n == 0 { input } else { NONE }, 1);
                    format!("{:?}", w.player.action)
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(steps(&[(Haste, 500)]), steps(&[]));
    }
}

/// Os comandos que dão os golpes de uma arma.
#[derive(Clone, Copy, Debug)]
enum Play {
    Lights,
    Heavy,
    Combo(u32),
    Finisher,
    Swap,
}

/// Joga e devolve cada golpe, o que acertou ao todo e o maior número de passos de um golpe.
fn play(sword: SwordId, stats: &[(AffixKind, u32)], how: Play) -> (Vec<AttackState>, usize) {
    let mut w = facing_dummy(sword, stats);
    let (mut attacks, mut events) = (Vec::new(), Vec::new());
    let mut go = |w: &mut World, input, steps| {
        let (a, e) = started(w, input, steps);
        for attack in a {
            // `started` recomeça a conta a cada chamada.
            let running = attacks
                .last()
                .is_some_and(|b: &AttackState| b.mv == attack.mv && attack.t > b.t);
            if !running {
                attacks.push(attack);
            }
        }
        events.extend(e);
    };
    match how {
        Play::Lights => go(&mut w, LIGHT, 400),
        Play::Heavy => {
            go(&mut w, HEAVY, 1);
        }
        Play::Combo(lights) => {
            go(&mut w, LIGHT, 1);
            for _ in 1..lights {
                wait_cut(&mut w, &mut go);
                go(&mut w, LIGHT, 1);
            }
            wait_cut(&mut w, &mut go);
            go(&mut w, HEAVY, 1);
        }
        Play::Finisher => {
            w.enemies[0].state = laminas_core::enemy::EnemyState::Stunned { left: 100_000 };
            go(&mut w, LIGHT, 1);
        }
        Play::Swap => {
            let other = if sword == SwordId::Agulha {
                SwordId::VentoRaso
            } else {
                SwordId::Agulha
            };
            let id = give(&mut w, Item::Weapon(other), stats);
            assert!(w.player.equip_gear(1, id));
            go(&mut w, LIGHT, 1);
            for _ in 0..80 {
                if recovering(&w) {
                    break;
                }
                go(&mut w, NONE, 1);
            }
            go(&mut w, SWAP, 1);
        }
    }
    go(&mut w, NONE, 300);
    (attacks, hits(&events).len())
}

fn wait_cut(w: &mut World, go: &mut impl FnMut(&mut World, Input, u32)) {
    use laminas_core::player::Phase;
    for _ in 0..80 {
        if !matches!(&w.player.action, Action::Attack(a) if a.phase() == Phase::Windup) {
            break;
        }
        go(w, NONE, 1);
    }
}

#[test]
fn at_the_haste_cap_every_weapon_lands_each_hit_once_and_chains() {
    let cap = [(Haste, 1000)];
    for sword in SwordId::ALL {
        for how in [
            Play::Heavy,
            Play::Combo(1),
            Play::Combo(2),
            Play::Finisher,
            Play::Swap,
        ] {
            let (slow, slow_hits) = play(sword, &[], how);
            let (fast, fast_hits) = play(sword, &cap, how);
            let moves = |all: &[AttackState]| all.iter().map(|a| a.mv).collect::<Vec<_>>();
            assert_eq!(moves(&fast), moves(&slow), "{sword:?} {how:?}");
            if let Play::Swap = how {
                assert!(moves(&slow).contains(&Move::Transition), "{sword:?}");
            }
            assert_eq!(fast_hits, slow_hits, "{sword:?} {how:?}");
            for (a, b) in fast.iter().zip(&slow) {
                assert!(a.total < b.total, "{sword:?} {how:?} {:?}", a.mv);
                assert_eq!(a.strikes().len(), b.strikes().len(), "{sword:?} {how:?}");
                // A tela lê o tempo total: o corte inteiro cabe nele.
                let (windup, active) = a.steps();
                assert!(windup < active && active <= a.total);
                assert!(a.strikes().iter().all(|&t| t > windup && t <= active));
            }
        }
        // Segurando o leve, a memória da arma acelera por cima. Cada golpe dá os acertos dele.
        let mut each: BTreeMap<String, usize> = BTreeMap::new();
        let (slow, slow_hits) = play(sword, &[], Play::Lights);
        for attack in &slow {
            each.insert(format!("{:?}", attack.mv), attack.strikes().len());
        }
        let due = |all: &[AttackState]| {
            all.iter()
                .map(|a| each[&format!("{:?}", a.mv)])
                .sum::<usize>()
        };
        let (fast, fast_hits) = play(sword, &cap, Play::Lights);
        assert!(fast.len() > slow.len(), "{sword:?}");
        assert_eq!(
            fast_hits as i64 - due(&fast) as i64,
            slow_hits as i64 - due(&slow) as i64,
            "{sword:?}"
        );
    }
}

/// Se a skill fere um alvo posto em `at`, com um alvo que a segura em `bait` se houver.
fn reaches(skill: SkillId, area: u32, bait: Option<Vec2>, at: Vec2) -> bool {
    let mut w = world(SwordId::VentoRaso, &[(Area, area)]);
    equip_skill(&mut w, skill);
    mana_for(&mut w, 1);
    if let Some(bait) = bait {
        dummy(&mut w, bait);
    }
    dummy(&mut w, at);
    let id = w.enemies.last().unwrap().id;
    if skill == SkillId::Roseira {
        striking_skeleton(&mut w, 1.0, 20);
    }
    let events = press(&mut w, SKILL, 200);
    events
        .iter()
        .any(|e| matches!(e, Event::Hit { id: hit, .. } if *hit == id))
}

/// Até onde a skill alcança, andando de `bait` para `way`, de 2 em 2 pixels.
fn reach(skill: SkillId, area: u32, bait: Option<Vec2>, way: Vec2) -> i32 {
    let from = bait.unwrap_or(Vec2::ZERO);
    (1..90)
        .map(|n| n * 2)
        .rfind(|&d| reaches(skill, area, bait, from + way * d as f32))
        .unwrap_or(0)
}

#[test]
fn area_grows_what_the_area_skills_reach() {
    let ahead = vec2(1.0, 0.0);
    let aside = vec2(0.0, 1.0);
    let data = data();
    let tagged = SkillId::ALL
        .into_iter()
        .filter(|&s| data.skill(s).tags.contains(&laminas_core::skill::Tag::Area));
    for skill in tagged {
        // As que caem em um alvo se medem em volta dele.
        let (bait, way) = match skill {
            SkillId::BolaDeFogo | SkillId::ChuvaDeFlechas => (Some(vec2(60.0, 0.0)), aside),
            SkillId::PrisaoDeGelo => (Some(vec2(24.0, 0.0)), aside),
            _ => (None, ahead),
        };
        let (plain, grown) = (reach(skill, 0, bait, way), reach(skill, 600, bait, way));
        assert!(plain > 0, "{skill:?} não alcança nada");
        assert!(grown > plain, "{skill:?}: {plain} -> {grown}");
    }
}

#[test]
fn area_grows_the_width_of_the_wide_waves_and_the_reach_of_the_cuts() {
    for skill in [SkillId::MareRubra, SkillId::PalmaDeVento] {
        let bait = Some(vec2(40.0, 0.0));
        let width = |area| reach(skill, area, bait, vec2(0.0, 1.0));
        assert!(width(600) > width(0), "{skill:?}");
    }
    for skill in [SkillId::CemPunhos, SkillId::MilPontos, SkillId::PassoSombrio] {
        let long = |area| reach(skill, area, None, vec2(1.0, 0.0));
        assert!(long(600) > long(0), "{skill:?}");
    }
}

#[test]
fn area_leaves_the_range_of_plain_shots_alone() {
    use SkillId::*;
    for skill in [Risco, Kunai, TiroRecuado, Crescente, LaminaRubra, SerpenteViva] {
        let bait = None;
        for way in [vec2(1.0, 0.0), vec2(0.6, 0.8)] {
            assert_eq!(
                reach(skill, 600, bait, way),
                reach(skill, 0, bait, way),
                "{skill:?}"
            );
        }
    }
}

#[test]
fn the_area_drawn_by_the_events_is_the_area_that_hits() {
    let radius = |skill, area| {
        let mut w = caster(skill, &[(Area, area)], vec2(30.0, 0.0));
        press(&mut w, SKILL, 200)
            .into_iter()
            .find_map(|e| match e {
                Event::Blast { radius, .. }
                | Event::Landed { radius, .. }
                | Event::RainMarked { radius, .. } => Some(radius),
                _ => None,
            })
            .expect("sem desenho")
    };
    for skill in [
        SkillId::BolaDeFogo,
        SkillId::Machadada,
        SkillId::ChuvaDeFlechas,
    ] {
        let (plain, grown) = (radius(skill, 0), radius(skill, 600));
        assert!((grown - plain * 1.6).abs() < 0.01, "{skill:?} {grown}");
    }
}

/// Anda até o que voa sair da mão.
fn launched(w: &mut World, input: Input) -> Vec<Event> {
    let mut events = pinned(w, input, 1);
    for _ in 0..60 {
        if !w.waves.is_empty() {
            return events;
        }
        events.extend(pinned(w, NONE, 1));
    }
    panic!("nada saiu");
}

#[test]
fn what_already_left_keeps_the_stats_of_the_moment_it_started() {
    let stats = [(Edge, 500), (Fire, 500), (Burn, 1000), (Linger, 1000)];
    // A bola de fogo no ar: nem o amuleto tirado nem a arma trocada mexem nela.
    let cast = |change: bool| {
        let mut w = caster(SkillId::BolaDeFogo, &[], vec2(70.0, 0.0));
        charm(&mut w, &stats);
        arm(&mut w, SwordId::VentoRaso, &[(Edge, 500), (Cruel, 500)]);
        let mut events = launched(&mut w, SKILL);
        if change {
            w.take_off(Slot::Amulet);
            arm(&mut w, SwordId::VentoRaso, &[]);
        }
        events.extend(pinned(&mut w, NONE, 900));
        assert!(!echoes(&events, Echo::Ember).is_empty());
        (hits(&events), echoes(&events, Echo::Ember))
    };
    assert_eq!(cast(true), cast(false));

    // E no meio da preparação de um golpe.
    let swing = |change: bool| {
        let mut w = facing_dummy(SwordId::FioDaForja, &[(Edge, 500)]);
        charm(&mut w, &stats);
        let mut events = pinned(&mut w, LIGHT, 1);
        if change {
            w.take_off(Slot::Amulet);
        }
        events.extend(pinned(&mut w, NONE, 900));
        (hits(&events), echoes(&events, Echo::Ember))
    };
    assert_eq!(swing(true), swing(false));
}

#[test]
fn a_realm_piece_swapped_after_the_shot_left_does_not_change_it() {
    let mut w = world(SwordId::FimDeTarde, &[]);
    dummy(&mut w, vec2(70.0, 0.0));
    let forged = {
        let mut gear = w.roll_born(
            Item::Weapon(SwordId::FimDeTarde),
            Rarity::Common,
            Some(Realm::Forge),
        );
        gear.affixes.clear();
        gear.ethereal = false;
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        id
    };
    assert!(w.player.equip_gear(0, forged));
    // A flecha já no ar.
    launched(&mut w, LIGHT);
    arm(&mut w, SwordId::FimDeTarde, &[]);
    pinned(&mut w, NONE, 40);
    assert!(w.enemies[0].burning > 0);
}

/// O dano de dez segundos de golpes leves com uma Vento Raso destes status, e a peça.
fn ten_seconds(stats: &[(AffixKind, u32)]) -> (i32, Gear) {
    let mut w = World::arena(data(), ClassId::Ronin, SwordId::VentoRaso, 1);
    let mut gear = w.roll_at(Item::Weapon(SwordId::VentoRaso), Rarity::Rare, None, 10);
    (gear.effect, gear.extra) = (None, None);
    gear.affixes = stats.iter().map(|&(kind, value)| Affix { kind, tier: 3, value }).collect();
    w.collect_gear(gear.clone(), &mut Vec::new());
    assert!(w.player.equip_gear(0, gear.id));
    w.player.facing = Dir8::Right;
    dummy(&mut w, vec2(14.0, 0.0));
    let start = w.player.pos;
    let mut total = 0;
    for _ in 0..600 {
        (w.enemies[0].hp, w.enemies[0].posture) = (100_000.0, 100_000.0);
        w.enemies[0].pos = start + vec2(14.0, 0.0);
        w.player.pos = start;
        total += hits(&w.step(&LIGHT)).iter().sum::<i32>();
    }
    (total, gear)
}

#[test]
fn the_damage_per_second_shown_agrees_with_the_fight() {
    let (sharp, old) = ten_seconds(&[(AffixKind::Edge, 60)]);
    let (quick, new) = ten_seconds(&[(AffixKind::Haste, 200)]);
    let shown = laminas_core::gear::compare(&new, Some(&old), &data(), 0.0).pace as f32;
    let real = (quick as f32 / sharp as f32 - 1.0) * 100.0;
    assert!(real > 5.0 && (shown - real).abs() < 6.0, "mostra {shown}%, a luta faz {real}%");
}

#[test]
fn a_perfect_dodge_gives_back_only_what_it_cost() {
    for light in [0, 400] {
        let mut w = World::arena(data(), ClassId::Ronin, SwordId::VentoRaso, 1);
        let mut gear = w.roll_at(Item::Wear(Slot::Boot, Family::Venom), Rarity::Mythic, None, 30);
        gear.effect = None;
        gear.affixes = vec![Affix { kind: AffixKind::Light, tier: 5, value: light }];
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
        w.player.stamina = 60.0;
        striking_skeleton(&mut w, 1.0, 3);
        let mut input = NONE;
        input.dodge = true;
        w.step(&input);
        let events = run(&mut w, NONE, 6);
        assert!(events.iter().any(|e| matches!(e, Event::PerfectDodge { .. })), "{events:?}");
        assert!((w.player.stamina - 60.0).abs() < 1.5, "{light}: {}", w.player.stamina);
    }
}
