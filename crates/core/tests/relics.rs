//! Os efeitos das míticas e celestiais, valendo na luta.
mod common;

use common::*;
use laminas_core::boon::Boon;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind, Effect, Gear};
use laminas_core::loot::{Charm, CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

/// Guarda uma peça desta arma com este efeito e devolve o número dela.
fn keep(w: &mut World, sword: SwordId, effect: Option<Effect>) -> u32 {
    let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Common);
    gear.affixes.clear();
    gear.effect = effect;
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    id
}

fn arm(w: &mut World, slot: usize, sword: SwordId, effect: Option<Effect>) {
    let id = keep(w, sword, effect);
    assert!(w.player.equip_gear(slot, id));
}

/// Um Cavaleiro, que não muda de dano a cada acerto, com força para os arredondamentos sumirem.
fn knight(sword: SwordId, effect: Option<Effect>) -> World {
    let mut w = arena_with(ClassId::Knight, sword);
    arm(&mut w, 0, sword, effect);
    w.player.level = 5001;
    w
}

/// O dano dos efeitos: quem levou e quanto.
fn wounds(events: &[Event]) -> Vec<(u32, i32)> {
    let found = events.iter().filter_map(|e| match e {
        Event::Echo {
            id,
            amount,
            echo: Echo::Relic,
            ..
        } => Some((*id, *amount)),
        _ => None,
    });
    found.collect()
}

fn told(events: &[Event], effect: Effect) -> bool {
    let mut events = events.iter();
    events.any(|e| matches!(e, Event::Relic { effect: it, .. } if *it == effect))
}

/// Um golpe leve, depois do qual todos voltam ao lugar.
fn swing(w: &mut World) -> Vec<Event> {
    let from = w.player.pos;
    let places: Vec<_> = w.enemies.iter().map(|e| e.pos).collect();
    let events = tap(w, LIGHT, 40);
    w.player.pos = from;
    for (enemy, place) in w.enemies.iter_mut().zip(places) {
        enemy.pos = place;
    }
    events
}

/// O dano de um golpe leve desta arma sem efeito nenhum.
fn light(sword: SwordId) -> i32 {
    let mut w = knight(sword, None);
    dummy(&mut w, vec2(14.0, 0.0));
    hits(&swing(&mut w))[0]
}

fn about(amount: i32, expected: f32) {
    assert!(
        (amount as f32 - expected).abs() <= 1.0,
        "{amount} {expected}"
    );
}

fn ratio(amount: i32, plain: i32, expected: f32) {
    let found = amount as f32 / plain as f32;
    assert!((found - expected).abs() < 0.001, "{found} {expected}");
}

#[test]
fn ghost_cut_wounds_around_a_perfect_dodge() {
    let mut w = knight(SwordId::VentoRaso, Some(Effect::GhostCut));
    let near = dummy(&mut w, vec2(0.0, 30.0));
    let far = dummy(&mut w, vec2(0.0, -40.0));
    let under = dummy(&mut w, vec2(0.0, 10.0));
    w.enemies[under].submerged = true;
    let near = w.enemies[near].id;
    let (far, under) = (w.enemies[far].id, w.enemies[under].id);
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&DODGE_RIGHT);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::PerfectDodge { .. }))
    );
    assert!(told(&events, Effect::GhostCut));
    let found = wounds(&events);
    let cut = found.iter().find(|(id, _)| *id == near).expect("de perto");
    about(cut.1, light(SwordId::VentoRaso) as f32 * 0.8);
    assert!(found.iter().all(|(id, _)| *id != far && *id != under));
    assert!(w.player.focus > 0, "o corte não gasta o fio da esquiva");
}

#[test]
fn echo_repeats_the_fifth_light_attack_that_lands() {
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Echo));
    // Golpes no vazio não contam.
    swing(&mut w);
    let a = dummy(&mut w, vec2(14.0, 0.0));
    let b = dummy(&mut w, vec2(14.0, 4.0));
    let ids = [w.enemies[a].id, w.enemies[b].id];
    for n in 1..=4 {
        let events = swing(&mut w);
        assert_eq!(hits(&events).len(), 2);
        assert!(wounds(&events).is_empty(), "golpe {n}");
        assert_eq!(w.player.relic.lights, n);
    }
    let events = swing(&mut w);
    let half = (light(SwordId::VentoRaso) as f32 / 2.0).round() as i32;
    let found = wounds(&events);
    assert_eq!(found.len(), 2);
    for id in ids {
        assert!(found.iter().any(|w| w.0 == id && (w.1 - half).abs() <= 1));
    }
    assert!(told(&events, Effect::Echo));
    assert_eq!(w.player.relic.lights, 0);
    assert!(wounds(&swing(&mut w)).is_empty());
}

#[test]
fn ruin_wounds_the_others_when_posture_breaks() {
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Ruin));
    dummy(&mut w, vec2(14.0, 0.0));
    w.player.bonus.sheet.add(AffixKind::Weight, 100_000.0);
    let beside = dummy(&mut w, vec2(14.0, 36.0));
    let beyond = dummy(&mut w, vec2(14.0, 60.0));
    let (beside_id, beyond_id) = (w.enemies[beside].id, w.enemies[beyond].id);
    let events = swing(&mut w);
    let found = wounds(&events);
    assert_eq!(found.len(), 1, "{found:?} {beyond_id}");
    assert_eq!(found[0].0, beside_id);
    about(found[0].1, light(SwordId::VentoRaso) as f32);
    assert!(told(&events, Effect::Ruin));
}

/// Derruba um alvo com um golpe e para no passo em que ele cai.
fn reap(w: &mut World) -> Vec<Event> {
    run(w, NONE, 40);
    let at = dummy(w, vec2(14.0, 0.0));
    w.enemies[at].hp = 1.0;
    let mut events = w.step(&LIGHT);
    while !w.enemies.is_empty() {
        events.extend(w.step(&NONE));
    }
    events
}

#[test]
fn harvest_sharpens_for_four_seconds_after_a_defeat() {
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Harvest));
    let events = reap(&mut w);
    let events = [events, run(&mut w, NONE, 30)].concat();
    assert!(told(&events, Effect::Harvest));
    assert!(w.player.relic.harvest > 0);
    dummy(&mut w, vec2(14.0, 0.0));
    // O nível e o domínio sobem com a queda: o golpe de referência é o de depois.
    let strong = hits(&swing(&mut w))[0];
    run(&mut w, NONE, 240);
    assert_eq!(w.player.relic.harvest, 0);
    let plain = hits(&swing(&mut w))[0];
    ratio(strong, plain, 1.10);
}

#[test]
fn the_last_thread_sharpens_a_dying_blade() {
    let hit = |part: f32| {
        let mut w = knight(SwordId::VentoRaso, Some(Effect::LastThread));
        dummy(&mut w, vec2(14.0, 0.0));
        w.player.hp = w.player.max_hp * part;
        hits(&swing(&mut w))[0]
    };
    let plain = light(SwordId::VentoRaso);
    ratio(hit(0.29), plain, 1.10);
    ratio(hit(0.31), plain, 1.0);

    // Avisa no golpe que o deixa por um fio.
    let mut w = knight(SwordId::VentoRaso, Some(Effect::LastThread));
    w.player.hp = w.player.max_hp * 0.31;
    striking_skeleton(&mut w, 1.0, 1);
    assert!(told(&w.step(&NONE), Effect::LastThread));
    assert!(!told(&run(&mut w, NONE, 30), Effect::LastThread));

    // O veneno também avisa, e quem caiu não fica com o efeito aceso.
    let mut w = knight(SwordId::VentoRaso, Some(Effect::LastThread));
    w.player.hp = w.player.max_hp * 0.3001;
    (w.player.venom, w.player.sick) = (1.0, true);
    assert!(told(&run(&mut w, NONE, 30), Effect::LastThread));
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, NONE, 2);
    assert!(!w.player.alive() && w.player.relic_lit().is_none());
}

/// Segura um golpe de esqueleto com a defesa desta arma e limpa a arena.
fn defend(w: &mut World) -> Vec<Event> {
    striking_skeleton(w, 1.0, 1);
    let events = tap(w, GUARD, 0);
    w.enemies.clear();
    w.player.hp = w.player.max_hp;
    let events = [events, run(w, NONE, 90)].concat();
    w.player.pos = w.map.center();
    w.player.facing = laminas_core::math::Dir8::Right;
    events
}

#[test]
fn bastion_strengthens_the_next_attack_that_lands() {
    let sword = SwordId::QuebraMuro;
    let plain = light(sword);
    let mut w = knight(sword, Some(Effect::Bastion));
    let events = defend(&mut w);
    assert!(events.contains(&Event::Blocked));
    assert!(told(&events, Effect::Bastion));
    // Um golpe no vazio não o gasta.
    swing(&mut w);
    assert!(w.player.relic.bastion > 0);
    dummy(&mut w, vec2(14.0, 0.0));
    dummy(&mut w, vec2(14.0, 5.0));
    let found = hits(&swing(&mut w));
    assert_eq!(found.len(), 2);
    for amount in found {
        ratio(amount, plain, 1.40);
    }
    assert_eq!(w.player.relic.bastion, 0);
    ratio(hits(&swing(&mut w))[0], plain, 1.0);

    // E passa em quatro segundos.
    let mut w = knight(sword, Some(Effect::Bastion));
    defend(&mut w);
    run(&mut w, NONE, 150);
    assert_eq!(w.player.relic.bastion, 0);
    dummy(&mut w, vec2(14.0, 0.0));
    ratio(hits(&swing(&mut w))[0], plain, 1.0);
}

#[test]
fn one_bastion_never_strengthens_two_attacks() {
    // Um corte que voa e um golpe dado antes de ele acertar: só o primeiro acerto leva o bônus.
    let sword = SwordId::LuaPartida;
    let fight = |effect, bastion| {
        let mut w = knight(sword, effect);
        w.player.relic.bastion = bastion;
        equip_sword_skill(&mut w);
        mana_for(&mut w, 1);
        dummy(&mut w, vec2(60.0, 0.0));
        let mut events = w.step(&SKILL);
        while w.waves.is_empty() {
            events.extend(w.step(&NONE));
        }
        assert!(hits(&events).is_empty());
        dummy(&mut w, vec2(14.0, 0.0));
        w.player.action = laminas_core::player::Action::Free;
        let near = w.enemies[1].id;
        let mut found = [Vec::new(), Vec::new()];
        for step in 0..90 {
            let input = if step == 0 { LIGHT } else { NONE };
            for event in w.step(&input) {
                if let Event::Hit { id, amount, .. } = event {
                    found[usize::from(id == near)].push(amount);
                }
            }
        }
        assert!(found.iter().all(|of| !of.is_empty()), "{found:?}");
        (found, w.player.relic.bastion)
    };
    let (plain, _) = fight(None, 0);
    let (braced, left) = fight(Some(Effect::Bastion), 240);
    assert_eq!(left, 0);
    // O leve é o mais fraco de todos; os outros acertos são do corte, na ida e na volta.
    let weakest = |found: &[Vec<i32>; 2]| *found.concat().iter().min().unwrap();
    assert_eq!(weakest(&braced), weakest(&plain), "{braced:?} contra {plain:?}");
    for (with, without) in braced[0].iter().zip(&plain[0]) {
        ratio(*with, *without, 1.40);
    }

    // Os estilhaços do muro não levam o Bastião de quando ele subiu.
    let shards = |bastion| {
        let mut w = knight(SwordId::QuebraMuro, Some(Effect::Bastion));
        w.player.relic.bastion = bastion;
        equip_sword_skill(&mut w);
        mana_for(&mut w, 1);
        tap(&mut w, SKILL, 60);
        assert!(w.rampart.is_some());
        w.player.relic.bastion = 0;
        dummy(&mut w, vec2(60.0, 0.0));
        let events = [run(&mut w, HEAVY, 10), run(&mut w, NONE, 90)].concat();
        assert!(w.rampart.is_none());
        hits(&events)
    };
    let plain = shards(0);
    assert!(!plain.is_empty());
    assert_eq!(shards(240), plain);
}

#[test]
fn bastion_comes_from_parries_and_counters() {
    let mut w = knight(SwordId::Agulha, Some(Effect::Bastion));
    assert!(defend(&mut w).contains(&Event::Parried));
    assert!(w.player.relic.bastion > 0);

    // O contra-ataque que o concede não o gasta nem leva o bônus.
    let counter = |effect| {
        let mut w = knight(SwordId::VentoRaso, effect);
        striking_skeleton(&mut w, 1.0, 1);
        w.enemies[0].hp = 100_000.0;
        let events = tap(&mut w, GUARD, 40);
        (hits(&events)[0], w.player.relic.bastion)
    };
    let (plain, none) = counter(None);
    let (braced, left) = counter(Some(Effect::Bastion));
    assert_eq!(none, 0);
    assert_eq!(plain, braced);
    assert!(left > 0);
}

#[test]
fn an_effect_never_sets_off_itself_or_another() {
    // O dano de um efeito não abala a postura, e por isso a Ruína não se repete.
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Ruin));
    w.player.bonus.sheet.add(AffixKind::Weight, 100_000.0);
    dummy(&mut w, vec2(14.0, 0.0));
    let beside = dummy(&mut w, vec2(14.0, 36.0));
    let before = w.enemies[beside].posture;
    let events = swing(&mut w);
    assert_eq!(wounds(&events).len(), 1);
    assert_eq!(w.enemies[beside].posture, before);
    assert!(!w.enemies[beside].stunned());

    // O eco não conta como golpe leve.
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Echo));
    dummy(&mut w, vec2(14.0, 0.0));
    let events: Vec<_> = (0..5).flat_map(|_| swing(&mut w)).collect();
    assert_eq!((hits(&events).len(), wounds(&events).len()), (5, 1));
    assert_eq!(w.player.relic.lights, 0);

    // Quem cai pelo efeito ainda é uma queda para o jogo.
    let mut w = knight(SwordId::VentoRaso, Some(Effect::GhostCut));
    // Do primeiro nível, para as quedas ainda renderem um: o esqueleto também cai.
    w.player.level = 1;
    let at = dummy(&mut w, vec2(0.0, 30.0));
    w.enemies[at].hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    w.enemies.last_mut().unwrap().hp = 1.0;
    let events = w.step(&DODGE_RIGHT);
    let defeated = |e: &Event| matches!(e, Event::EnemyDefeated { .. });
    assert!(events.iter().any(defeated));
    // Experiência para o jogador e para a espada.
    assert!(events.contains(&Event::LevelUp(2)));
    assert!(w.player.memory(SwordId::VentoRaso).level > 1);
}

#[test]
fn bonuses_restart_instead_of_stacking() {
    let mut w = knight(SwordId::VentoRaso, Some(Effect::Harvest));
    reap(&mut w);
    run(&mut w, NONE, 100);
    reap(&mut w);
    assert_eq!(w.player.relic.harvest, 240);

    let sword = SwordId::QuebraMuro;
    let mut w = knight(sword, Some(Effect::Bastion));
    defend(&mut w);
    defend(&mut w);
    assert!(w.player.relic.bastion > 100 && w.player.relic.bastion <= 240);
    dummy(&mut w, vec2(14.0, 0.0));
    ratio(hits(&swing(&mut w))[0], light(sword), 1.40);
}

#[test]
fn changing_weapons_ends_them() {
    let harvest = || {
        let mut w = knight(SwordId::VentoRaso, Some(Effect::Harvest));
        arm(&mut w, 1, SwordId::Agulha, None);
        reap(&mut w);
        run(&mut w, NONE, 40);
        assert!(w.player.relic.harvest > 0);
        w
    };
    let mut w = harvest();
    w.step(&SWAP);
    assert_eq!(w.player.relic.harvest, 0, "troca");

    let mut w = harvest();
    assert!(w.player.equip(0, SwordId::Agulha));
    assert_eq!(w.player.relic.harvest, 0, "tela das armas");

    let mut w = harvest();
    let other = keep(&mut w, SwordId::VentoRaso, Some(Effect::Harvest));
    assert!(w.player.equip_gear(0, other));
    assert_eq!(w.player.relic.harvest, 0, "outra peça da mesma arma");

    // Mexer na outra mão não encerra.
    let mut w = harvest();
    let spare = keep(&mut w, SwordId::Agulha, None);
    assert!(w.player.equip_gear(1, spare));
    assert!(w.player.relic.harvest > 0);

    let mut w = harvest();
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    w.step(&NONE);
    assert!(!w.player.alive());
    assert_eq!(w.player.relic.harvest, 0, "queda");

    let mut w = game(ClassId::Knight, 1);
    arm(&mut w, 0, SwordId::VentoRaso, Some(Effect::Harvest));
    w.player.relic.harvest = 100;
    w.player.relic.lights = 3;
    use_marker(&mut w, Marker::Campfire(0));
    let relic = &w.player.relic;
    assert_eq!((relic.harvest, relic.lights), (0, 0), "descanso");
}

#[test]
fn the_best_gear_stays_near_todays_ceiling() {
    let sword = SwordId::VentoRaso;
    // O dano médio de muitos golpes, com os críticos que a Precisão sorteia.
    let average = |w: &mut World, ready: fn(&mut World)| {
        dummy(w, vec2(14.0, 0.0));
        let mut total = 0.0;
        for _ in 0..5_000 {
            ready(w);
            // Cinco mil golpes duram mais que a paciência do alvo.
            w.enemies[0].hp = 100_000_000.0;
            w.enemies[0].state = EnemyState::Recover { left: 100_000 };
            total += hits(&swing(w))[0] as f64;
        }
        total / 5_000.0
    };
    let best = |effect| {
        let mut w = knight(sword, None);
        let mut gear = Gear::plain(900, Item::Weapon(sword), Rarity::Celestial);
        gear.level = 30;
        for (kind, value) in [(AffixKind::Edge, 150), (AffixKind::Keen, 90)] {
            gear.affixes.push(Affix {
                kind,
                tier: 5,
                value,
            });
        }
        gear.effect = Some(effect);
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.player.equip_gear(0, 900));
        for kind in [CharmKind::Fang, CharmKind::Thirst] {
            let rarity = Rarity::Celestial;
            w.collect(Charm { kind, rarity }, &mut Vec::new());
        }
        w.flags.bragar = true;
        assert!(w.choose_boon(Boon::AnvilArm));
        w
    };
    let mut base = knight(sword, None);
    let mut plain = Gear::plain(900, Item::Weapon(sword), Rarity::Common);
    plain.level = 30;
    base.collect_gear(plain, &mut Vec::new());
    assert!(base.player.equip_gear(0, 900));
    let bare = average(&mut base, |_| {});
    let harvest = average(&mut best(Effect::Harvest), |w| w.player.relic.harvest = 240);
    let thread = average(&mut best(Effect::LastThread), |w| {
        w.player.hp = w.player.max_hp * 0.2;
    });
    for found in [harvest / bare, thread / bare] {
        assert!(found > 2.0, "o melhor equipamento não valeu: {found}");
        assert!(found <= 1.10 * 1.55 * 1.33, "{found}");
    }
}
