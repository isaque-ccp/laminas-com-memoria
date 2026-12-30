//! Os doze pilares da árvore medidos em luta: o que cada um dá, o que cobra, as combinações, o
//! momento em que um golpe começa, descanso e save.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::{EnemyState, MAX_DOSES};
use laminas_core::flask::{DRINK_STEPS, FlaskKind, LIFE_FLASK_SHARE, MANA_FLASK_SHARE, SIP_STEPS};
use laminas_core::gear::{Affix, AffixKind, Effect, Family, GearId, Slot};
use laminas_core::input::Input;
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::mana::{MANA_PER_LIGHT_S, MANA_PER_S};
use laminas_core::map::{Map, Marker, TILE};
use laminas_core::math::{Dir8, TICK_RATE, Vec2, ticks, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::Action;
use laminas_core::rules::MAX_KI;
use laminas_core::save::{from_text, to_text};
use laminas_core::skill::SkillId;
use laminas_core::stats::cap;
use laminas_core::tree::{NodeId, Pillar};
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

use AffixKind::*;
use Pillar::*;

/// Nível alto para arredondamento de dano não esconder porcentagens.
const HIGH_LEVEL: u32 = 501;

const DRINK_LIFE: Input = Input {
    flasks: [true, false],
    ..NONE
};
const DRINK_MANA: Input = Input {
    flasks: [false, true],
    ..NONE
};
const WALK_RIGHT: Input = Input {
    mv: vec2(1.0, 0.0),
    ..NONE
};

#[track_caller]
fn ratio(got: f32, want: f32, tol: f32, why: &str) {
    assert!(
        (got - want).abs() <= tol,
        "{why}: deu {got:.4}, esperado {want:.4} (±{tol})"
    );
}

fn give(
    w: &mut World,
    item: Item,
    rarity: Rarity,
    ethereal: bool,
    effect: Option<Effect>,
    stats: &[(AffixKind, u32)],
) -> GearId {
    let mut gear = w.roll_gear(item, rarity);
    gear.ethereal = ethereal;
    gear.effect = effect;
    gear.extra = None;
    gear.affixes = stats
        .iter()
        .map(|&(kind, value)| Affix {
            kind,
            tier: 1,
            value,
        })
        .collect();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    id
}

fn don(
    w: &mut World,
    item: Item,
    rarity: Rarity,
    ethereal: bool,
    effect: Option<Effect>,
    stats: &[(AffixKind, u32)],
) -> GearId {
    let id = give(w, item, rarity, ethereal, effect, stats);
    if let Some(slot) = item.slot() {
        w.take_off(slot);
        assert!(w.wear(id));
    }
    id
}

fn arm_with(w: &mut World, sword: SwordId, realm: Option<Realm>, stats: &[(AffixKind, u32)]) -> GearId {
    let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Common);
    gear.origin = realm;
    gear.level = gear.realm().map_or(1, |r| r.level());
    gear.ethereal = false;
    gear.effect = None;
    gear.extra = None;
    gear.affixes = stats
        .iter()
        .map(|&(kind, value)| Affix {
            kind,
            tier: 1,
            value,
        })
        .collect();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
    id
}

fn arena_high(class: ClassId, sword: SwordId) -> World {
    let mut w = World::arena(data(), class, sword, 7);
    w.player.facing = Dir8::Right;
    w.player.level = HIGH_LEVEL;
    w.player.points = 200;
    w.player.workshop.fragments = 10_000;
    w
}

/// Pega o caminho até o pilar: com `take_pillar = false`, para na casa logo antes dele para isolar
/// o efeito do pilar dos status das casas do caminho.
fn reach_pillar(w: &mut World, pillar: Pillar, take_pillar: bool) -> NodeId {
    let node = w.data.tree.pillar_node(pillar);
    let path = w.path_to(node).expect("caminho até o pilar");
    let end = if take_pillar {
        node
    } else {
        path[path.len() - 2]
    };
    assert!(w.take_node(end).is_ok());
    node
}

fn pinned_step(w: &mut World, input: Input, steps: u32) -> Vec<Event> {
    let player_at = w.player.pos;
    let spots: Vec<(u32, Vec2)> = w.enemies.iter().map(|e| (e.id, e.pos)).collect();
    let mut events = Vec::new();
    for _ in 0..steps {
        events.extend(w.step(&input));
        w.player.pos = player_at;
        for enemy in &mut w.enemies {
            if let Some(&(_, at)) = spots.iter().find(|&&(id, _)| id == enemy.id) {
                enemy.pos = at;
            }
        }
    }
    events
}

fn press_pinned(w: &mut World, input: Input, rest: u32) -> Vec<Event> {
    let mut events = pinned_step(w, input, 1);
    events.extend(pinned_step(w, NONE, rest));
    events
}

fn first_hit(events: &[Event]) -> (i32, bool) {
    events
        .iter()
        .find_map(|e| match *e {
            Event::Hit { amount, crit, .. } => Some((amount, crit)),
            _ => None,
        })
        .expect("era esperado um acerto")
}

fn echo_pulses(events: &[Event], kind: Echo) -> Vec<i32> {
    events
        .iter()
        .filter_map(|e| match *e {
            Event::Echo { amount, echo, .. } if echo == kind => Some(amount),
            _ => None,
        })
        .collect()
}

/// Prepara um inimigo prestes a acertar o jogador no próximo passo.
fn swinging_foe(w: &mut World, kind: EnemyKind) -> usize {
    let pos = w.player.pos + vec2(12.0, 0.0);
    let id = w.spawn(kind, pos);
    let i = w.enemies.iter().position(|e| e.id == id).unwrap();
    w.enemies[i].dir = vec2(-1.0, 0.0);
    w.enemies[i].state = EnemyState::Strike { left: 3 };
    i
}

/// Faz uma esquiva perfeita contra um golpe iminente e devolve os eventos.
fn perfect_dodge(w: &mut World) -> Vec<Event> {
    let i = swinging_foe(w, EnemyKind::Skeleton);
    let mut events = w.step(&DODGE_RIGHT);
    events.extend(run(w, NONE, 30));
    assert!(
        events.iter().any(|e| matches!(e, Event::PerfectDodge { .. })),
        "esquiva perfeita não aconteceu"
    );
    w.enemies.remove(i);
    // Sai do tempo lento e garante que o jogador volte a estar livre.
    w.slow = 0;
    w.player.action = Action::Free;
    w.player.facing = Dir8::Right;
    events
}

#[test]
fn all_or_nothing_raises_crit_damage_by_60_percent_and_cuts_non_crit_by_20_percent() {
    // Crítico garantido: brilho do corte carregado da katana.
    let crit_hit = |take: bool| {
        let mut w = arena_high(ClassId::Ronin, SwordId::VentoRaso);
        reach_pillar(&mut w, AllOrNothing, take);
        let cruel = w.player.stat(Cruel);
        dummy(&mut w, vec2(18.0, 0.0));
        let hold = ticks(0.55);
        let mut events = pinned_step(&mut w, HEAVY, hold);
        events.extend(pinned_step(&mut w, NONE, 60));
        (first_hit(&events), cruel)
    };
    let ((base_crit, was_crit), base_cruel) = crit_hit(false);
    let ((pillar_crit, pillar_was_crit), pillar_cruel) = crit_hit(true);
    assert!(was_crit && pillar_was_crit);
    assert!((pillar_cruel - base_cruel - 0.60).abs() < 0.001);
    let expected = (2.0 + pillar_cruel) / (2.0 + base_cruel);
    ratio(
        pillar_crit as f32 / base_crit as f32,
        expected,
        0.02,
        "Tudo ou Nada crítico",
    );

    // Sem crítico: golpe leve (0% de chance no caminho do meio de Crítico... exceto Carrasco +1,5%,
    // então conferimos que os dois golpes não foram críticos).
    let non_crit = |take: bool| {
        let mut w = arena_high(ClassId::Ronin, SwordId::VentoRaso);
        reach_pillar(&mut w, AllOrNothing, take);
        dummy(&mut w, vec2(16.0, 0.0));
        let events = press_pinned(&mut w, LIGHT, 40);
        first_hit(&events)
    };
    let (base_hit, base_c) = non_crit(false);
    let (pillar_hit, pillar_c) = non_crit(true);
    assert!(!base_c && !pillar_c);
    ratio(
        pillar_hit as f32 / base_hit as f32,
        0.80,
        0.02,
        "Tudo ou Nada sem crítico",
    );

    // Pulso de fogo não perde 20% por não dar crítico.
    let burn_pulse = |take: bool| {
        let mut w = arena_high(ClassId::Ronin, SwordId::FioDaForja);
        arm_with(&mut w, SwordId::FioDaForja, Some(Realm::Forge), &[]);
        reach_pillar(&mut w, AllOrNothing, take);
        dummy(&mut w, vec2(18.0, 0.0));
        let mut events = press_pinned(&mut w, LIGHT, 30);
        events.extend(pinned_step(&mut w, NONE, 60));
        echo_pulses(&events, Echo::Ember)[0]
    };
    assert_eq!(burn_pulse(true), burn_pulse(false));

    // Fontes de Dano do crítico somam o mesmo que stat_raw (incluindo +60% da Árvore).
    let mut w = arena_high(ClassId::Ronin, SwordId::VentoRaso);
    reach_pillar(&mut w, AllOrNothing, true);
    let sum: f32 = w.player.sources(Cruel, &w.data).iter().map(|s| s.1).sum();
    ratio(sum, w.player.stat_raw(Cruel), 0.001, "Tudo ou Nada sources == stat_raw");
}

#[test]
fn wind_step_halves_dodge_cost_and_disables_block_parry_and_counter() {
    let dodge_cost = |take: bool| {
        let mut w = arena_high(ClassId::Assassin, SwordId::VentoRaso);
        reach_pillar(&mut w, WindStep, take);
        w.player.stamina = w.player.max_stamina;
        let before = w.player.stamina;
        w.step(&DODGE_RIGHT);
        before - w.player.stamina
    };
    let (base, half) = (dodge_cost(false), dodge_cost(true));
    ratio(half / base, 0.50, 0.01, "Passo de Vento custo da esquiva");

    // Bloqueio (Quebra-Muro), aparo (Agulha) e contra-ataque (Vento Raso) deixam de valer.
    for sword in [SwordId::QuebraMuro, SwordId::Agulha, SwordId::VentoRaso] {
        let defend = |take: bool| {
            let mut w = arena_high(ClassId::Assassin, sword);
            reach_pillar(&mut w, WindStep, take);
            swinging_foe(&mut w, EnemyKind::Skeleton);
            let before = w.player.hp;
            let events = run(&mut w, GUARD, 6);
            let hurt = before - w.player.hp;
            let blocked_or_parried = events
                .iter()
                .any(|e| matches!(e, Event::Blocked | Event::Parried | Event::Hit { .. }));
            (hurt, blocked_or_parried)
        };
        let (base_hurt, base_def) = defend(false);
        let (pillar_hurt, pillar_def) = defend(true);
        assert!(base_def, "{sword:?} deveria defender sem Passo de Vento");
        assert!(!pillar_def, "{sword:?} não pode bloquear/aparar com Passo de Vento");
        assert!(pillar_hurt > base_hurt, "{sword:?} deveria receber o dano inteiro");
    }
}

#[test]
fn plague_doubles_poison_dose_cap_and_cuts_direct_hits_by_25_percent() {
    let run_poison = |take: bool| {
        let mut w = arena_high(ClassId::Assassin, SwordId::Presa);
        reach_pillar(&mut w, Plague, take);
        dummy(&mut w, vec2(16.0, 0.0));
        let mut direct = 0;
        for _ in 0..12 {
            let events = press_pinned(&mut w, LIGHT, 25);
            if direct == 0 {
                direct = first_hit(&events).0;
            }
        }
        let doses = w.enemies[0].doses;
        let pulses = echo_pulses(&pinned_step(&mut w, NONE, 40), Echo::Venom);
        (direct, doses, pulses[0])
    };
    let (base_hit, base_doses, base_pulse) = run_poison(false);
    let (plague_hit, plague_doses, plague_pulse) = run_poison(true);

    assert_eq!(base_doses, MAX_DOSES);
    assert_eq!(plague_doses, MAX_DOSES * 2);
    ratio(
        plague_hit as f32 / base_hit as f32,
        0.75,
        0.02,
        "Praga golpe direto",
    );
    // Com o dobro de doses e cada pulso intacto, o pulso dobra.
    ratio(
        plague_pulse as f32 / base_pulse as f32,
        2.0,
        0.03,
        "Praga dano das 10 doses",
    );
}

#[test]
fn burning_heart_boosts_burn_spreads_within_40_px_and_forbids_poison_and_bleed() {
    // Queimadura 40% mais forte (arma da Forja).
    let burn_of = |take: bool| {
        let mut w = arena_high(ClassId::Mage, SwordId::FioDaForja);
        arm_with(&mut w, SwordId::FioDaForja, Some(Realm::Forge), &[]);
        reach_pillar(&mut w, BurningHeart, take);
        dummy(&mut w, vec2(18.0, 0.0));
        let mut events = press_pinned(&mut w, LIGHT, 25);
        events.extend(pinned_step(&mut w, NONE, 40));
        echo_pulses(&events, Echo::Ember)[0]
    };
    ratio(
        burn_of(true) as f32 / burn_of(false) as f32,
        1.40,
        0.03,
        "Coração em Chamas força da queimadura",
    );

    // Queimadura da Brasa também 40% mais forte.
    let brasa_of = |take: bool| {
        let mut w = arena_high(ClassId::Mage, SwordId::VentoRaso);
        equip_skill(&mut w, SkillId::Risco);
        w.player.loadout.mods.push(ModId::Brasa);
        assert!(w.fit(0, ModId::Brasa));
        reach_pillar(&mut w, BurningHeart, take);
        dummy(&mut w, vec2(24.0, 0.0));
        let mut events = press_pinned(&mut w, SKILL, 35);
        events.extend(pinned_step(&mut w, NONE, 40));
        echo_pulses(&events, Echo::Ember)[0]
    };
    ratio(
        brasa_of(true) as f32 / brasa_of(false) as f32,
        1.40,
        0.03,
        "Coração em Chamas Brasa",
    );

    // Espalha em 40 px sem cruzar parede, com o tempo e a força que faltavam.
    let mut rows = vec!["####################".to_string()];
    for _ in 1..10 {
        rows.push("#..........#.......#".to_string());
    }
    rows.push("####################".to_string());
    let map = Map::parse(&rows.join("\n")).unwrap();
    let mid_x = 11;
    let mut w = World::new_game(data(), map, ClassId::Mage, 7);
    w.player.level = HIGH_LEVEL;
    w.player.points = 200;
    w.player.pos = vec2((mid_x as f32 - 2.0) * TILE, 5.5 * TILE);
    w.player.facing = Dir8::Right;
    arm_with(&mut w, SwordId::FioDaForja, Some(Realm::Forge), &[]);
    reach_pillar(&mut w, BurningHeart, true);

    let a_pos = w.player.pos + vec2(18.0, 0.0);
    let near_pos = a_pos + vec2(0.0, 35.0);
    let far_pos = a_pos + vec2(0.0, -46.0);
    // Atrás da parede, a menos de 40 px de A.
    let walled_pos = vec2((mid_x as f32 + 1.2) * TILE, a_pos.y);
    assert!((walled_pos - a_pos).length() < 40.0);
    assert!(!w.map.clear(a_pos, walled_pos));

    let a_id = w.spawn(EnemyKind::Slime, a_pos);
    let near_id = w.spawn(EnemyKind::Slime, near_pos);
    let far_id = w.spawn(EnemyKind::Slime, far_pos);
    let wall_id = w.spawn(EnemyKind::Slime, walled_pos);
    for e in &mut w.enemies {
        e.hp = 100_000.0;
    }

    // Incendeia só A, deixa passar 60 passos (dois pulsos) e então mata A.
    let events = press_pinned(&mut w, LIGHT, 25);
    assert!(!hits(&events).is_empty());
    let first_burn = echo_pulses(&pinned_step(&mut w, NONE, 60), Echo::Ember);
    let burn_strength = first_burn[0];
    let remaining_before = w.enemies.iter().find(|e| e.id == a_id).unwrap().burning;
    assert!(remaining_before > 30 && remaining_before < 120);
    // Deixa A com pouca vida e mata com um golpe leve.
    w.enemies.iter_mut().find(|e| e.id == a_id).unwrap().hp = 1.0;
    let kill_events = press_pinned(&mut w, LIGHT, 25);
    assert!(kill_events.iter().any(|e| matches!(e, Event::EnemyDefeated { .. })));

    let near = w.enemies.iter().find(|e| e.id == near_id).unwrap();
    let far = w.enemies.iter().find(|e| e.id == far_id).unwrap();
    let walled = w.enemies.iter().find(|e| e.id == wall_id).unwrap();
    assert!(near.burning > 0, "vizinho em 35 px deve pegar fogo");
    assert!(
        near.burning <= remaining_before,
        "tempo restante {} não pode passar de {}",
        near.burning,
        remaining_before
    );
    assert_eq!(far.burning, 0, "inimigo além de 40 px não pega fogo");
    assert_eq!(walled.burning, 0, "inimigo atrás da parede não pega fogo");
    let spread_pulses = echo_pulses(&pinned_step(&mut w, NONE, 40), Echo::Ember);
    assert_eq!(spread_pulses[0], burn_strength, "mesma força do fogo");

    // Preço: não envenena nem sangra por arma, chance nem modificador.
    let mut w = arena_high(ClassId::Mage, SwordId::Presa);
    arm_with(
        &mut w,
        SwordId::Presa,
        Some(Realm::Venom),
        &[(Poison, 1000), (Bleed, 1000)],
    );
    equip_skill(&mut w, SkillId::Risco);
    w.player.loadout.mods.push(ModId::Peconha);
    assert!(w.fit(0, ModId::Peconha));
    reach_pillar(&mut w, BurningHeart, true);
    dummy(&mut w, vec2(16.0, 0.0));
    press_pinned(&mut w, LIGHT, 30);
    press_pinned(&mut w, SKILL, 35);
    assert_eq!(w.enemies[0].doses, 0);
    assert!(!w.enemies[0].bleeding());
    assert!(!w.enemies[0].suffers(ModId::Peconha));
    assert!(!w.enemies[0].suffers(ModId::Sangria));
    // Nem a Sangria sangra.
    w.player.loadout.mods.push(ModId::Sangria);
    assert!(w.fit(0, ModId::Sangria));
    press_pinned(&mut w, SKILL, 35);
    assert!(!w.enemies[0].suffers(ModId::Sangria));

    // Nem a Espinho da Rainha sangra, nem a Serpente Viva envenena.
    let mut w = arena_high(ClassId::Mage, SwordId::EspinhoDaRainha);
    equip_skill(&mut w, SkillId::SerpenteViva);
    reach_pillar(&mut w, BurningHeart, true);
    w.player.soul.roses = 3;
    dummy(&mut w, vec2(20.0, 0.0));
    press_pinned(&mut w, LIGHT, 35);
    assert!(!w.enemies[0].bleeding(), "Espinho da Rainha não sangra com Coração em Chamas");
    press_pinned(&mut w, SKILL, 60);
    assert_eq!(w.enemies[0].doses, 0, "Serpente Viva não envenena com Coração em Chamas");

    // Inimigo morto por fogo espalhado conta como queda (XP e frascos) e não gera cadeia sem fim.
    let mut w = arena_high(ClassId::Mage, SwordId::FioDaForja);
    w.player.level = 5;
    w.player.xp = 0;
    w.player.flasks[FlaskKind::Life.index()].uses = 0;
    w.player.flasks[FlaskKind::Life.index()].quarters = 0;
    arm_with(&mut w, SwordId::FioDaForja, Some(Realm::Forge), &[]);
    reach_pillar(&mut w, BurningHeart, true);
    let p = w.player.pos;
    let a = w.spawn(EnemyKind::Slime, p + vec2(18.0, 0.0));
    let b = w.spawn(EnemyKind::Slime, p + vec2(18.0, 32.0));
    let c = w.spawn(EnemyKind::Slime, p + vec2(18.0, 64.0));
    for e in &mut w.enemies {
        e.hp = 10_000.0;
    }
    press_pinned(&mut w, LIGHT, 25);
    let a_burn = w.enemies.iter().find(|e| e.id == a).unwrap().burning;
    w.enemies.iter_mut().find(|e| e.id == a).unwrap().hp = 1.0;
    w.enemies.iter_mut().find(|e| e.id == b).unwrap().hp = 1.0;
    // Só os passos até o golpe matar A, antes de o primeiro pulso de fogo matar B.
    press_pinned(&mut w, LIGHT, 7);
    assert!(w.enemies.iter().any(|e| e.id == b && e.burning > 0 && e.burning <= a_burn));
    let xp_after_a = w.player.xp;
    // B morre no próximo pulso de fogo, dá XP, e passa o que sobrou para C.
    let ev = pinned_step(&mut w, NONE, 40);
    assert!(ev.iter().any(|e| matches!(e, Event::EnemyDefeated { .. })));
    assert!(!w.enemies.iter().any(|e| e.id == b));
    assert!(w.player.xp > xp_after_a, "queda por fogo espalhado dá XP");
    let c_left = w.enemies.iter().find(|e| e.id == c).unwrap().burning;
    assert!(c_left > 0 && c_left < a_burn, "tempo diminui ao espalhar adiante");
}

#[test]
fn blood_magic_boosts_skills_zeroes_mana_and_pays_with_life_or_shield() {
    // Skills 25% mais fortes.
    let skill_hit = |take: bool| {
        let mut w = arena_high(ClassId::Monk, SwordId::VentoRaso);
        equip_skill(&mut w, SkillId::Risco);
        reach_pillar(&mut w, BloodMagic, take);
        w.player.hp = w.player.max_hp;
        dummy(&mut w, vec2(24.0, 0.0));
        let events = press_pinned(&mut w, SKILL, 40);
        first_hit(&events).0
    };
    ratio(
        skill_hit(true) as f32 / skill_hit(false) as f32,
        1.25,
        0.02,
        "Magia de Sangue dano de skill",
    );

    // Mana máxima vai a 0; frasco de mana e mana por acerto não fazem nada; devolver recompõe sem encher.
    let mut w = arena_high(ClassId::Ronin, SwordId::VentoRaso);
    equip_skill(&mut w, SkillId::Risco);
    let orig_max_mana = w.player.max_mana;
    assert!(orig_max_mana > 0.0);
    // Elmo etéreo para conferir que pagar vida não dispara espera do escudo nem quebra sequência.
    don(&mut w, Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare, true, None, &[]);
    w.player.hp = w.player.max_hp;
    w.player.ward = w.player.max_ward;
    let pillar_node = reach_pillar(&mut w, BloodMagic, true);
    w.player.ward = w.player.max_ward;
    assert_eq!(w.player.max_mana, 0.0);
    assert_eq!(w.player.mana, 0.0);

    // Frasco de mana é recusado e não gasta uso.
    let uses_before = w.player.flasks[FlaskKind::Mana.index()].uses;
    let drink_events = w.step(&DRINK_MANA);
    assert!(drink_events.contains(&Event::FlaskRefused(FlaskKind::Mana)));
    assert_eq!(w.player.flasks[FlaskKind::Mana.index()].uses, uses_before);

    // Acertar inimigo não dá mana e sobe sequência; usar skill gasta vida sem quebrar sequência nem
    // acionar espera do escudo.
    dummy(&mut w, vec2(16.0, 0.0));
    press_pinned(&mut w, LIGHT, 30);
    assert_eq!(w.player.mana, 0.0);
    assert!(w.player.streak >= 1);
    let streak_before = w.player.streak;
    let hp_before = w.player.hp;
    let ward_before = w.player.ward;
    let cost = w.player.mana_cost(0, &w.data).unwrap();
    assert!(cost > 0.0);
    assert!(w.player.can_cast(0, &w.data));
    let events = press_pinned(&mut w, SKILL, 35);
    assert!(events.iter().any(|e| matches!(e, Event::Skill(SkillId::Risco))));
    assert!((w.player.hp - (hp_before - cost)).abs() < 0.01);
    assert_eq!(w.player.ward, ward_before, "não tira do escudo sem Corpo Etéreo");
    assert_eq!(w.player.ward_waits(), 0, "não inicia espera do escudo");
    // A skill acertou o alvo e somou à sequência anterior (sem zerar ao pagar com vida).
    assert_eq!(w.player.streak, streak_before + 1, "não quebra sequência");

    // Recusada se a vida chegaria a 0.
    w.player.hp = cost;
    assert!(!w.player.can_cast(0, &w.data));
    let refused = press_pinned(&mut w, SKILL, 5);
    assert!(!refused.iter().any(|e| matches!(e, Event::Skill(_))));
    assert_eq!(w.player.hp, cost);

    // Devolver Magia de Sangue recompõe mana máxima sem encher.
    assert!(w.return_node(pillar_node).is_ok());
    assert!(w.player.max_mana >= orig_max_mana);
    assert_eq!(w.player.mana, 0.0);

    // Ki cheio continua pagando de graça mesmo com 1 de vida.
    let mut monk = arena_high(ClassId::Monk, SwordId::VentoRaso);
    equip_skill(&mut monk, SkillId::Risco);
    reach_pillar(&mut monk, BloodMagic, true);
    monk.player.hp = 1.0;
    monk.player.rule.ki = MAX_KI;
    assert_eq!(monk.player.mana_cost(0, &monk.data), Some(0.0));
    assert!(monk.player.can_cast(0, &monk.data));
    let events = run(&mut monk, SKILL, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Skill(SkillId::Risco))));
    assert_eq!(monk.player.hp, 1.0);
    assert_eq!(monk.player.ki(), 0);

    // Com Corpo Etéreo (1 de vida), o custo sai do escudo.
    let mut body = arena_high(ClassId::Mage, SwordId::VentoRaso);
    equip_skill(&mut body, SkillId::Risco);
    don(
        &mut body,
        Item::Amulet(CharmKind::Shell),
        Rarity::Mythic,
        false,
        Some(Effect::EtherealBody),
        &[],
    );
    reach_pillar(&mut body, BloodMagic, true);
    body.player.ward = body.player.max_ward;
    assert_eq!(body.player.max_hp, 1.0);
    let cost = body.player.mana_cost(0, &body.data).unwrap();
    let ward_before = body.player.ward;
    assert!(body.player.can_cast(0, &body.data));
    let events = run(&mut body, SKILL, 1);
    assert!(events.iter().any(|e| matches!(e, Event::Skill(SkillId::Risco))));
    assert_eq!(body.player.hp, 1.0);
    assert!((body.player.ward - (ward_before - cost)).abs() < 0.01);

    // Sem escudo suficiente, recusa.
    body.player.action = Action::Free;
    body.player.ward = cost - 1.0;
    assert!(!body.player.can_cast(0, &body.data));

    // Com escudo exato igual ao custo: permite, zera o escudo, avisa WardBroken e mantém 1 de vida.
    body.player.ward = cost;
    assert!(body.player.can_cast(0, &body.data));
    let ev = run(&mut body, SKILL, 1);
    assert!(ev.iter().any(|e| matches!(e, Event::Skill(SkillId::Risco))));
    assert!(ev.contains(&Event::WardBroken));
    assert_eq!((body.player.hp, body.player.ward), (1.0, 0.0));
}

#[test]
fn rampart_raises_guard_and_cap_slows_walk_and_raises_dodge_cost() {
    let mut w = arena_high(ClassId::Knight, SwordId::VentoRaso);
    // Peças que já passam dos 50% normais.
    don(&mut w, Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare, false, None, &[(Guard, 300)]);
    don(&mut w, Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare, false, None, &[(Guard, 300)]);
    assert_eq!(w.player.cap(Guard), Some(0.50));
    assert_eq!(cap(Guard), Some(0.50));
    ratio(w.player.stat(Guard), 0.50, 0.001, "limite normal de guarda");

    let hit_taken = |take: bool| {
        let mut w = arena_high(ClassId::Knight, SwordId::VentoRaso);
        don(&mut w, Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare, false, None, &[(Guard, 300)]);
        don(&mut w, Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare, false, None, &[(Guard, 300)]);
        reach_pillar(&mut w, Rampart, take);
        if take {
            assert_eq!(w.player.cap(Guard), Some(0.65));
            ratio(w.player.stat(Guard), 0.65, 0.001, "Muralha guarda no limite");
        }
        w.player.hp = w.player.max_hp;
        swinging_foe(&mut w, EnemyKind::Warden);
        let before = w.player.hp;
        run(&mut w, NONE, 5);
        before - w.player.hp
    };
    let (base_dmg, rampart_dmg) = (hit_taken(false), hit_taken(true));
    // 35% passa com Muralha contra 50% sem ela.
    ratio(rampart_dmg / base_dmg, 0.35 / 0.50, 0.03, "Muralha redução de dano");

    // Preço 1: anda 10% mais devagar.
    let walked = |take: bool| {
        let mut w = arena_high(ClassId::Knight, SwordId::VentoRaso);
        reach_pillar(&mut w, Rampart, take);
        let start = w.player.pos.x;
        run(&mut w, WALK_RIGHT, 30);
        w.player.pos.x - start
    };
    ratio(walked(true) / walked(false), 0.90, 0.01, "Muralha passo");

    // Preço 2: esquiva custa 50% a mais (e multiplica com Passo de Vento).
    let dodge = |rampart: bool, wind: bool| {
        let mut w = arena_high(ClassId::Knight, SwordId::VentoRaso);
        reach_pillar(&mut w, Rampart, rampart);
        reach_pillar(&mut w, WindStep, wind);
        w.player.stamina = w.player.max_stamina;
        let before = w.player.stamina;
        w.step(&DODGE_RIGHT);
        before - w.player.stamina
    };
    let plain = dodge(false, false);
    ratio(dodge(true, false) / plain, 1.50, 0.01, "Muralha esquiva");
    ratio(
        dodge(true, true) / plain,
        0.75,
        0.01,
        "Muralha + Passo de Vento esquiva",
    );

    // Fontes de Guarda somam o mesmo que stat_raw (incluindo +15% da Árvore).
    let mut w = arena_high(ClassId::Knight, SwordId::VentoRaso);
    reach_pillar(&mut w, Rampart, true);
    let sum: f32 = w.player.sources(Guard, &w.data).iter().map(|s| s.1).sum();
    ratio(sum, w.player.stat_raw(Guard), 0.001, "Muralha sources == stat_raw");
}

#[test]
fn sure_blow_boosts_damage_and_posture_by_20_percent_and_wins_against_all_crits() {
    let measure = |take: bool| {
        let mut w = arena_high(ClassId::Berserker, SwordId::VentoRaso);
        reach_pillar(&mut w, SureBlow, take);
        dummy(&mut w, vec2(16.0, 0.0));
        w.enemies[0].posture = 10_000.0;
        let p_before = w.enemies[0].posture;
        let events = press_pinned(&mut w, LIGHT, 35);
        let (dmg, crit) = first_hit(&events);
        let posture_dmg = p_before - w.enemies[0].posture;
        (dmg, posture_dmg, crit)
    };
    let (base_d, base_p, _) = measure(false);
    let (sure_d, sure_p, sure_c) = measure(true);
    assert!(!sure_c);
    ratio(sure_d as f32 / base_d as f32, 1.20, 0.02, "Golpe Certo vida");
    ratio(sure_p / base_p, 1.20, 0.02, "Golpe Certo postura");

    // Ponto de revisão 5: Golpe Certo vence contra Precisão 60%, brilho da katana, Lâmina Fantasma
    // e Tudo ou Nada.
    let mut w = arena_high(ClassId::Berserker, SwordId::VentoRaso);
    arm_with(&mut w, SwordId::VentoRaso, None, &[(Keen, 600)]);
    reach_pillar(&mut w, SureBlow, true);
    reach_pillar(&mut w, PhantomBlade, true);
    reach_pillar(&mut w, AllOrNothing, true);

    // Esquiva perfeita (armaria Lâmina Fantasma) + brilho da katana: ainda assim nunca dá crítico.
    perfect_dodge(&mut w);
    dummy(&mut w, vec2(18.0, 0.0));
    let mut events = pinned_step(&mut w, HEAVY, ticks(0.55));
    events.extend(pinned_step(&mut w, NONE, 50));
    assert!(!first_hit(&events).1, "Golpe Certo vence Lâmina Fantasma e brilho");

    // 30 golpes leves com 60% de chance de crítico: nenhum crítico.
    for _ in 0..30 {
        let events = press_pinned(&mut w, LIGHT, 28);
        assert!(!first_hit(&events).1, "Golpe Certo nunca dá crítico");
    }

    // Golpe Certo + Tudo ou Nada multiplicam: 1,20 * 0,80 = 0,96.
    let hit_with = |sure: bool, all: bool| {
        let mut w = arena_high(ClassId::Berserker, SwordId::VentoRaso);
        reach_pillar(&mut w, SureBlow, sure);
        reach_pillar(&mut w, AllOrNothing, all);
        dummy(&mut w, vec2(16.0, 0.0));
        let events = press_pinned(&mut w, LIGHT, 35);
        first_hit(&events)
    };
    let (base, c0) = hit_with(false, false);
    let (both, c1) = hit_with(true, true);
    assert!(!c0 && !c1);
    ratio(both as f32 / base as f32, 0.96, 0.02, "Golpe Certo + Tudo ou Nada");

    // Lua Partida (lua cheia) e Fim de Tarde (brilho do arco) também nunca dão crítico com Golpe Certo.
    let mut moon = arena_high(ClassId::Berserker, SwordId::LuaPartida);
    reach_pillar(&mut moon, SureBlow, true);
    moon.player.soul.moon = laminas_core::soul::FULL_MOON;
    dummy(&mut moon, vec2(22.0, 0.0));
    let ev = press_pinned(&mut moon, HEAVY, 45);
    assert!(!first_hit(&ev).1, "Golpe Certo vence Lua Cheia");

    let mut bow = arena_high(ClassId::Archer, SwordId::FimDeTarde);
    reach_pillar(&mut bow, SureBlow, true);
    dummy(&mut bow, vec2(40.0, 0.0));
    let mut ev = pinned_step(&mut bow, HEAVY, ticks(0.55));
    ev.extend(pinned_step(&mut bow, NONE, 40));
    assert!(!first_hit(&ev).1, "Golpe Certo vence brilho do arco");
}

#[test]
fn red_pact_doubles_life_per_hit_and_its_cap_and_halves_life_flask() {
    let heal_on_hit = |take: bool, gear_life_hit: u32| {
        let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
        don(
            &mut w,
            Item::Wear(Slot::Glove, Family::Blood),
            Rarity::Rare,
            false,
            None,
            &[(LifeHit, gear_life_hit)],
        );
        reach_pillar(&mut w, RedPact, take);
        if take {
            assert_eq!(w.player.cap(LifeHit), Some(0.08));
        } else {
            assert_eq!(w.player.cap(LifeHit), Some(0.04));
        }
        w.player.hp = w.player.max_hp * 0.2;
        let before = w.player.hp;
        dummy(&mut w, vec2(16.0, 0.0));
        press_pinned(&mut w, LIGHT, 35);
        w.player.hp - before
    };
    // Abaixo do limite: 2% dobra para 4%.
    ratio(
        heal_on_hit(true, 20) / heal_on_hit(false, 20),
        2.0,
        0.02,
        "Pacto Rubro dobra vida por acerto",
    );
    // Acima do limite normal: 5% para em 4% sem o pilar, e dobra para 10% parando em 8% com ele.
    ratio(
        heal_on_hit(true, 50) / heal_on_hit(false, 50),
        2.0,
        0.02,
        "Pacto Rubro dobra o limite (8%)",
    );

    // Preço: frasco de vida cura metade.
    let flask_heal = |take: bool| {
        let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
        reach_pillar(&mut w, RedPact, take);
        w.player.hp = 1.0;
        run(&mut w, DRINK_LIFE, 1);
        run(&mut w, NONE, DRINK_STEPS + SIP_STEPS + 5);
        w.player.hp - 1.0
    };
    ratio(
        flask_heal(true) / flask_heal(false),
        0.50,
        0.02,
        "Pacto Rubro frasco de vida pela metade",
    );

    // Vida por acerto na arma também dobra e `sources` soma igual a `stat_raw`.
    let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
    arm_with(&mut w, SwordId::VentoRaso, None, &[(LifeHit, 20)]);
    let before_raw = w.player.stat_raw(LifeHit);
    reach_pillar(&mut w, RedPact, true);
    let sum: f32 = w.player.sources(LifeHit, &w.data).iter().map(|s| s.1).sum();
    ratio(sum, w.player.stat_raw(LifeHit), 0.0001, "Pacto Rubro sources == stat_raw");
    assert!(w.player.stat_raw(LifeHit) >= before_raw * 2.0 - 0.0001);
}

#[test]
fn phantom_blade_crits_after_perfect_dodge_and_cuts_max_life_by_20_percent() {
    // Preço: 20% a menos de vida máxima, sem curar ao devolver.
    let mut w = arena_high(ClassId::Ronin, SwordId::VentoRaso);
    let node = reach_pillar(&mut w, PhantomBlade, false);
    let max_before = w.player.max_hp;
    w.player.hp = max_before;
    assert!(w.take_node(node).is_ok());
    ratio(w.player.max_hp / max_before, 0.80, 0.005, "Lâmina Fantasma vida máxima");
    assert_eq!(w.player.hp, w.player.max_hp, "vida excedente some");
    w.player.hp = 10.0;
    assert!(w.return_node(node).is_ok());
    ratio(w.player.max_hp / max_before, 1.0, 0.005, "devolver recompõe vida máxima");
    assert_eq!(w.player.hp, 10.0, "devolver nunca cura");

    // Dom: depois de uma esquiva perfeita, o próximo golpe é crítico, e o seguinte não é.
    let after_dodge = |take: bool| {
        let mut w = arena_high(ClassId::Assassin, SwordId::VentoRaso);
        // Sem Chance de crítico na arma; pega pelo lado do Assassino para não ter Keen.
        reach_pillar(&mut w, PhantomBlade, take);
        perfect_dodge(&mut w);
        dummy(&mut w, vec2(16.0, 0.0));
        let first = first_hit(&press_pinned(&mut w, LIGHT, 35));
        let second = first_hit(&press_pinned(&mut w, LIGHT, 35));
        (first, second)
    };
    let ((base_d, base_c), _) = after_dodge(false);
    let ((ph_d, ph_c), (_, second_c)) = after_dodge(true);
    assert!(!base_c, "sem Lâmina Fantasma não crava crítico");
    assert!(ph_c, "com Lâmina Fantasma o próximo golpe é crítico");
    assert!(!second_c, "só o primeiro golpe depois da esquiva ganha crítico");
    // O caminho da fronteira soma Instinto (+8% dano do crítico -> 2,08x).
    ratio(ph_d as f32 / base_d as f32, 2.08, 0.03, "Lâmina Fantasma dano do crítico");

    // Descansar e salvar/abrir limpam o estado com segurança.
    let mut g = World::new_game(data(), all_lands(), ClassId::Assassin, 3);
    while g.player.level < 30 {
        g.player.gain_xp(200);
    }
    assert!(g.choose_starter(SwordId::DuasIrmas));
    reach_pillar(&mut g, PhantomBlade, true);
    let fire = g.map.first(Marker::Campfire(0)).unwrap();
    g.player.pos = fire + vec2(0.0, 10.0);
    perfect_dodge(&mut g);
    assert!(g.player.pillars.phantom_crit);
    // Salva e abre: vida máxima já vem 20% menor e estado recomeça limpo.
    let saved = to_text(&g);
    let opened = from_text(&saved, data(), all_lands()).unwrap();
    assert!(!opened.player.pillars.phantom_crit);
    ratio(opened.player.max_hp / g.player.max_hp, 1.0, 0.01, "save preserva vida máxima");
    // Descansa na fogueira: limpa o estado.
    g.player.pos = fire + vec2(0.0, 10.0);
    run(&mut g, INTERACT, 1);
    assert!(!g.player.pillars.phantom_crit);

    // Devolver Lâmina Fantasma limpa o crítico pendente.
    let mut ret = arena_high(ClassId::Assassin, SwordId::VentoRaso);
    let node = reach_pillar(&mut ret, PhantomBlade, true);
    perfect_dodge(&mut ret);
    assert!(ret.player.pillars.phantom_crit);
    assert!(ret.return_node(node).is_ok());
    assert!(!ret.player.pillars.phantom_crit);
}

#[test]
fn fever_boosts_pulses_by_50_percent_when_burning_and_poisoned_and_cuts_direct_hits() {
    // Golpe direto 15% menor.
    let direct_of = |take: bool| {
        let mut w = arena_high(ClassId::Mage, SwordId::VentoRaso);
        reach_pillar(&mut w, Fever, take);
        dummy(&mut w, vec2(16.0, 0.0));
        first_hit(&press_pinned(&mut w, LIGHT, 35)).0
    };
    ratio(
        direct_of(true) as f32 / direct_of(false) as f32,
        0.85,
        0.02,
        "Febre golpe direto",
    );

    // Só queimando ou só envenenado: pulso igual. Os dois juntos: pulsos 50% mais fortes.
    let measure_pulses = |take: bool, add_poison: bool, add_fire: bool| {
        let mut w = arena_high(ClassId::Mage, SwordId::FioDaForja);
        let forge = arm_with(&mut w, SwordId::FioDaForja, Some(Realm::Forge), &[]);
        let venom = give(&mut w, Item::Weapon(SwordId::Presa), Rarity::Common, false, None, &[]);
        assert!(w.player.equip_gear(1, venom));
        assert!(w.player.equip_gear(0, forge));
        reach_pillar(&mut w, Fever, take);
        dummy(&mut w, vec2(16.0, 0.0));
        if add_fire {
            press_pinned(&mut w, LIGHT, 25);
        }
        if add_poison {
            w.player.active = 1;
            press_pinned(&mut w, LIGHT, 25);
        }
        let events = pinned_step(&mut w, NONE, 40);
        (echo_pulses(&events, Echo::Ember), echo_pulses(&events, Echo::Venom))
    };
    let (only_fire_base, _) = measure_pulses(false, false, true);
    let (only_fire_fever, _) = measure_pulses(true, false, true);
    assert_eq!(only_fire_fever[0], only_fire_base[0], "só fogo não aciona Febre");

    let (_, only_venom_base) = measure_pulses(false, true, false);
    let (_, only_venom_fever) = measure_pulses(true, true, false);
    assert_eq!(only_venom_fever[0], only_venom_base[0], "só veneno não aciona Febre");

    let (both_fire_base, both_venom_base) = measure_pulses(false, true, true);
    let (both_fire_fever, both_venom_fever) = measure_pulses(true, true, true);
    ratio(
        both_fire_fever[0] as f32 / both_fire_base[0] as f32,
        1.50,
        0.03,
        "Febre pulso de fogo",
    );
    ratio(
        both_venom_fever[0] as f32 / both_venom_base[0] as f32,
        1.50,
        0.03,
        "Febre pulso de veneno",
    );
}

#[test]
fn mind_over_flesh_redirects_30_percent_to_mana_and_halves_mana_recovery() {
    // 30% do dano que chegaria à vida sai da mana (depois de reduções e escudo).
    let take_hit = |take: bool, start_mana: f32, with_ward: f32| {
        let mut w = arena_high(ClassId::Monk, SwordId::VentoRaso);
        if with_ward > 0.0 {
            don(&mut w, Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare, true, None, &[]);
        }
        reach_pillar(&mut w, MindOverFlesh, take);
        w.player.hp = w.player.max_hp;
        w.player.ward = with_ward.min(w.player.max_ward);
        w.player.mana = start_mana.min(w.player.max_mana);
        let before = (w.player.hp, w.player.ward, w.player.mana);
        swinging_foe(&mut w, EnemyKind::Warden);
        run(&mut w, NONE, 4);
        (
            before.0 - w.player.hp,
            before.1 - w.player.ward,
            before.2 - w.player.mana,
        )
    };
    let (base_hp, _, _) = take_hit(false, 100.0, 0.0);
    let (mof_hp, _, mof_mana) = take_hit(true, 100.0, 0.0);
    assert!(base_hp > 20.0);
    ratio(mof_mana / base_hp, 0.30, 0.02, "Mente sobre Carne sai da mana");
    ratio(mof_hp / base_hp, 0.70, 0.02, "Mente sobre Carne chega à vida");

    // Com escudo que segura parte do golpe: 30% só do que sobrou para a vida.
    let (w_hp, w_ward, w_mana) = take_hit(true, 100.0, base_hp * 0.5);
    let past_ward = base_hp - w_ward;
    ratio(w_mana / past_ward, 0.30, 0.02, "Mente sobre Carne depois do escudo");
    ratio(w_hp / past_ward, 0.70, 0.02, "Mente sobre Carne vida depois do escudo");

    // Pouca mana: só sai o que há, e o resto vai para a vida.
    let (low_hp, _, low_mana) = take_hit(true, 2.0, 0.0);
    assert!((1.9..=2.01).contains(&low_mana));
    ratio(low_hp, base_hp - 2.0, 0.5, "Mente sobre Carne só enquanto há mana");

    // Preço: mana por acerto, mana passiva e frasco de mana caem à metade.
    let mana_hit = |take: bool| {
        let mut w = arena_high(ClassId::Monk, SwordId::VentoRaso);
        reach_pillar(&mut w, MindOverFlesh, take);
        w.player.mana = 0.0;
        let start_step = w.steps;
        dummy(&mut w, vec2(16.0, 0.0));
        press_pinned(&mut w, LIGHT, 30);
        let regen = (w.steps - start_step) as f32 * MANA_PER_S / TICK_RATE
            * if take { 0.5 } else { 1.0 };
        w.player.mana - regen
    };
    let light_s = data().sword(SwordId::VentoRaso).light_s;
    assert!(mana_hit(false) >= MANA_PER_LIGHT_S * light_s);
    ratio(
        mana_hit(true) / mana_hit(false),
        0.50,
        0.02,
        "Mente sobre Carne mana por acerto pela metade",
    );

    let mana_flask = |take: bool| {
        let mut w = arena_high(ClassId::Monk, SwordId::VentoRaso);
        reach_pillar(&mut w, MindOverFlesh, take);
        w.player.mana = 0.0;
        // Mantém um inimigo acordado (mas preso longe) para não acionar a volta rápida fora de luta.
        dummy(&mut w, vec2(80.0, 0.0));
        w.enemies[0].state = EnemyState::Chase;
        let start = w.steps;
        pinned_step(&mut w, DRINK_MANA, 1);
        pinned_step(&mut w, NONE, DRINK_STEPS + SIP_STEPS + 5);
        let passive = (w.steps - start) as f32 * MANA_PER_S / TICK_RATE
            * if take { 0.5 } else { 1.0 };
        (w.player.mana - passive, w.player.max_mana * MANA_FLASK_SHARE)
    };
    let (plain_gain, full_share) = mana_flask(false);
    let (mof_gain, _) = mana_flask(true);
    ratio(plain_gain / full_share, 1.0, 0.02, "frasco de mana normal");
    ratio(
        mof_gain / plain_gain,
        0.50,
        0.02,
        "Mente sobre Carne frasco de mana pela metade",
    );
}

#[test]
fn pain_is_power_scales_damage_by_missing_life_and_cuts_healing_by_30_percent() {
    let hit_at = |take: bool, life_share: f32| {
        let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
        reach_pillar(&mut w, PainIsPower, take);
        w.player.hp = w.player.max_hp * life_share;
        dummy(&mut w, vec2(16.0, 0.0));
        first_hit(&press_pinned(&mut w, LIGHT, 35)).0
    };
    let full_base = hit_at(false, 1.0);
    let full_pip = hit_at(true, 1.0);
    let half_pip = hit_at(true, 0.5);
    let low_pip = hit_at(true, 0.1);
    ratio(full_pip as f32 / full_base as f32, 1.00, 0.01, "Dor é Força vida cheia");
    ratio(half_pip as f32 / full_base as f32, 1.20, 0.02, "Dor é Força meia vida");
    ratio(low_pip as f32 / full_base as f32, 1.36, 0.02, "Dor é Força 10% de vida");

    // Preço: cura recebida 30% menor (frasco e gota de vida).
    let flask_heal = |take: bool| {
        let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
        reach_pillar(&mut w, PainIsPower, take);
        w.player.hp = 1.0;
        run(&mut w, DRINK_LIFE, 1);
        run(&mut w, NONE, DRINK_STEPS + SIP_STEPS + 5);
        w.player.hp - 1.0
    };
    let plain_flask = flask_heal(false);
    ratio(
        flask_heal(true) / plain_flask,
        0.70,
        0.02,
        "Dor é Força frasco de vida",
    );
    assert!(plain_flask > LIFE_FLASK_SHARE * 100.0 * 0.5);

    // Gota de vida (passa por Player::heal).
    let orb_heal = |take: bool| {
        let mut w = arena_high(ClassId::Archer, SwordId::VentoRaso);
        reach_pillar(&mut w, PainIsPower, take);
        w.player.hp = 1.0;
        let at = w.player.pos;
        w.drops.push(laminas_core::loot::Drop {
            id: 1,
            pos: at,
            prize: Prize::Orb,
            age: 100,
            kept: false,
        });
        run(&mut w, NONE, 2);
        w.player.hp - 1.0
    };
    ratio(
        orb_heal(true) / orb_heal(false),
        0.70,
        0.02,
        "Dor é Força gota de vida",
    );
}

#[test]
fn two_direct_damage_pillars_multiply_and_a_blow_keeps_its_starting_pillars() {
    // Praga (0,75) * Febre (0,85) = 0,6375.
    let direct = |plague: bool, fever: bool| {
        let mut w = arena_high(ClassId::Mage, SwordId::VentoRaso);
        reach_pillar(&mut w, Plague, plague);
        reach_pillar(&mut w, Fever, fever);
        dummy(&mut w, vec2(16.0, 0.0));
        first_hit(&press_pinned(&mut w, LIGHT, 35)).0
    };
    let base = direct(false, false);
    let both = direct(true, true);
    ratio(both as f32 / base as f32, 0.75 * 0.85, 0.02, "Praga * Febre");

    // Pegar um pilar com o golpe já começado não muda o dano daquele golpe.
    let hit = |when: u8| {
        let mut w = arena_high(ClassId::Berserker, SwordId::VentoRaso);
        let node = reach_pillar(&mut w, SureBlow, false);
        dummy(&mut w, vec2(16.0, 0.0));
        if when == 1 {
            assert!(w.take_node(node).is_ok());
        }
        let mut events = pinned_step(&mut w, LIGHT, 1);
        assert!(matches!(w.player.action, Action::Attack(_)));
        if when == 2 {
            assert!(w.take_node(node).is_ok());
        }
        events.extend(pinned_step(&mut w, NONE, 35));
        first_hit(&events).0
    };
    assert!(hit(1) > hit(0));
    assert_eq!(hit(2), hit(0), "golpe em curso mantém os pilares do começo");
}

#[test]
fn taking_and_returning_pillars_recomputes_maxima_at_once_without_healing() {
    let mut w = arena_high(ClassId::Mage, SwordId::VentoRaso);
    don(
        &mut w,
        Item::Amulet(CharmKind::Shell),
        Rarity::Mythic,
        false,
        Some(Effect::EtherealBody),
        &[],
    );
    w.player.mana = w.player.max_mana * 0.5;
    let max_mana_before = w.player.max_mana;

    // Lâmina Fantasma com Corpo Etéreo: vida continua 1 (nunca morre), escudo máximo cai 20%, não cura.
    // Chega até a casa anterior primeiro para isolar o pilar das casas do caminho.
    let pb = reach_pillar(&mut w, PhantomBlade, false);
    w.player.ward = w.player.max_ward * 0.5;
    let ward_before = w.player.ward;
    let max_ward_before = w.player.max_ward;
    assert!(w.take_node(pb).is_ok());
    assert_eq!(w.player.hp, 1.0);
    assert_eq!(w.player.max_hp, 1.0);
    ratio(w.player.max_ward / max_ward_before, 0.80, 0.01, "Corpo Etéreo + Lâmina Fantasma");
    assert!(w.player.ward <= ward_before);
    assert!(w.return_node(pb).is_ok());
    ratio(w.player.max_ward / max_ward_before, 1.0, 0.01, "devolver Lâmina Fantasma");
    assert!(w.player.ward <= ward_before, "devolver nunca enche o escudo");

    // Magia de Sangue: mana máxima zera e volta ao devolver, sem encher.
    let bm = reach_pillar(&mut w, BloodMagic, true);
    assert_eq!((w.player.max_mana, w.player.mana), (0.0, 0.0));
    assert!(w.return_node(bm).is_ok());
    assert!(w.player.max_mana >= max_mana_before);
    assert_eq!(w.player.mana, 0.0, "devolver nunca enche mana");

    // Save/load com Magia de Sangue e Muralha em uma partida real.
    let mut g = World::new_game(data(), all_lands(), ClassId::Knight, 11);
    while g.player.level < 30 {
        g.player.gain_xp(200);
    }
    assert!(g.choose_starter(SwordId::QuebraMuro));
    reach_pillar(&mut g, Rampart, true);
    reach_pillar(&mut g, BloodMagic, true);
    let saved = to_text(&g);
    let opened = from_text(&saved, data(), all_lands()).unwrap();
    assert_eq!(opened.player.cap(Guard), Some(0.65));
    assert_eq!(opened.player.max_mana, 0.0);
    assert_eq!(opened.player.mana, 0.0);
    assert_eq!(opened.place, Place::Village);
}
