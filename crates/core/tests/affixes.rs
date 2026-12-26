//! Os status da arma na mão, valendo na luta.
mod common;

use common::*;
use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind, Gear};
use laminas_core::loot::Rarity;
use laminas_core::math::{Dir8, vec2};
use laminas_core::player::Action;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// Põe neste espaço uma peça comum com um status só, ou nenhum.
fn arm(w: &mut World, slot: usize, sword: SwordId, affix: Option<(AffixKind, u32)>) {
    let mut gear = Gear::plain(0, Item::Weapon(sword), Rarity::Common);
    let affix = affix.map(|(kind, value)| Affix {
        kind,
        tier: 1,
        value,
    });
    gear.affixes.extend(affix);
    let mut events = Vec::new();
    w.collect_gear(gear, &mut events);
    let id = events.iter().find_map(|e| match e {
        Event::Taken { gear, .. } => Some(*gear),
        _ => None,
    });
    assert!(w.player.equip_gear(slot, id.unwrap()));
}

fn armed_with(sword: SwordId, affix: Option<(AffixKind, u32)>) -> World {
    let mut w = arena(sword);
    arm(&mut w, 0, sword, affix);
    w
}

fn crits(events: &[Event]) -> Vec<bool> {
    let crit = events.iter().filter_map(|e| match e {
        Event::Hit { crit, .. } => Some(*crit),
        _ => None,
    });
    crit.collect()
}

#[test]
fn edge_adds_to_the_fang() {
    let damage = |affix| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        w.player.strength = 10_000;
        w.player.bonus.sheet.add(AffixKind::Edge, 0.2);
        dummy(&mut w, vec2(14.0, 0.0));
        hits(&tap(&mut w, LIGHT, 30))[0] as f32
    };
    let ratio = damage(Some((AffixKind::Edge, 100))) / damage(None);
    assert!((ratio - 1.30 / 1.20).abs() < 0.001, "{ratio}");
}

#[test]
fn weight_shakes_more() {
    let shaken = |affix| {
        let mut w = armed_with(SwordId::QuebraMuro, affix);
        w.player.bonus.sheet.add(AffixKind::Weight, 0.1);
        let at = dummy(&mut w, vec2(14.0, 0.0));
        let before = w.enemies[at].posture;
        tap(&mut w, LIGHT, 40);
        before - w.enemies[at].posture
    };
    let ratio = shaken(Some((AffixKind::Weight, 280))) / shaken(None);
    assert!((ratio - 1.38 / 1.10).abs() < 0.01, "{ratio}");
}

#[test]
fn guard_softens() {
    let taken = |affix, block: bool| {
        let sword = SwordId::QuebraMuro;
        let mut w = armed_with(sword, affix);
        w.player.bonus.sheet.add(AffixKind::Guard, 0.1);
        striking_skeleton(&mut w, 1.0, 1);
        let before = w.player.hp;
        run(&mut w, if block { GUARD } else { NONE }, 3);
        before - w.player.hp
    };
    // Vale no golpe inteiro e no que passa pelo bloqueio, como a Costela.
    for block in [false, true] {
        let ratio = taken(Some((AffixKind::Guard, 80)), block) / taken(None, block);
        assert!((ratio - 0.82 / 0.90).abs() < 0.001, "{block}: {ratio}");
    }
}

#[test]
fn light_dodges_cost_less() {
    let cost = |affix| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        w.player.bonus.sheet.add(AffixKind::Light, 0.08);
        w.step(&DODGE_RIGHT);
        w.player.max_stamina - w.player.stamina
    };
    assert!((cost(None) - 20.0 * 0.92).abs() < 0.001);
    assert!((cost(Some((AffixKind::Light, 150))) - 20.0 * 0.77).abs() < 0.001);
}

#[test]
fn thirst_heals_on_defeat() {
    let healed = |affix| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        w.player.bonus.thirst = 2.0;
        w.player.max_hp = 100.0;
        w.player.hp = 50.0;
        let at = dummy(&mut w, vec2(14.0, 0.0));
        w.enemies[at].hp = 1.0;
        tap(&mut w, LIGHT, 30)
            .iter()
            .find_map(|e| match e {
                Event::Healed { amount } => Some(*amount),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(healed(None), 2);
    // 3% da vida máxima, mais os 2 pontos.
    assert_eq!(healed(Some((AffixKind::Thirst, 30))), 5);
}

#[test]
fn rhythm_brings_breath_back_sooner() {
    let breath = |affix, steps| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        w.player.stamina = 0.0;
        run(&mut w, NONE, steps);
        w.player.stamina
    };
    let rhythm = Some((AffixKind::Rhythm, 280));
    let (plain, quick) = (breath(None, 128), breath(rhythm, 100));
    assert!((plain - quick).abs() < 0.01, "{plain} {quick}");

    // A espera depois de gastar continua a mesma.
    let wait = |affix| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        w.step(&DODGE_RIGHT);
        let spent = w.player.stamina;
        let steps = (1..200).find(|_| {
            w.step(&NONE);
            w.player.stamina > spent
        });
        steps.unwrap()
    };
    assert_eq!(wait(rhythm), wait(None));
}

/// Dá um golpe leve no vazio e diz se ele saiu crítico.
fn swing(w: &mut World) -> bool {
    w.step(&LIGHT);
    let Action::Attack(attack) = &w.player.action else {
        panic!("o golpe não saiu");
    };
    let crit = attack.crit;
    while w.player.action != Action::Free {
        w.step(&NONE);
    }
    crit
}

#[test]
fn keen_doubles_about_its_share_of_the_blows() {
    let mut w = armed_with(SwordId::VentoRaso, Some((AffixKind::Keen, 90)));
    let count = (0..5_000).filter(|_| swing(&mut w)).count();
    assert!((350..=550).contains(&count), "{count}");

    // Um crítico vale o dobro, e um golpe que já era crítico não dobra de novo.
    let hit_after = |skip: u32, affix, charged: bool| {
        let mut w = armed_with(SwordId::VentoRaso, affix);
        spend(&mut w, skip);
        w.player.strength = 10_000;
        dummy(&mut w, vec2(14.0, 0.0));
        let events = if charged {
            // Soltar no brilho já é crítico.
            run(&mut w, HEAVY, 34);
            run(&mut w, NONE, 60)
        } else {
            tap(&mut w, LIGHT, 30)
        };
        (hits(&events)[0] as f32, crits(&events)[0])
    };
    let hit = |affix, charged| hit_after(0, affix, charged);
    let (plain, keen) = (hit(None, false), lucky(|w| hit_after(w, SURE, false)));
    assert_eq!((plain.1, keen.1), (false, true));
    assert!((keen.0 / plain.0 - 2.0).abs() < 0.001);
    let (plain, keen) = (hit(None, true), hit(SURE, true));
    assert_eq!((plain.1, keen.1), (true, true));
    assert_eq!(keen.0, plain.0);
}

#[test]
fn a_blade_without_keen_draws_nothing() {
    let next = |swings| {
        let mut w = armed_with(SwordId::VentoRaso, None);
        (0..swings).for_each(|_| assert!(!swing(&mut w)));
        w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Celestial)
    };
    assert_eq!(next(20), next(0));
}

const SURE: Option<(AffixKind, u32)> = Some((AffixKind::Keen, 1000));

/// Gasta sorteios do jogador sem mexer na luta.
fn spend(w: &mut World, draws: u32) {
    for _ in 0..draws {
        w.roll_gear(Item::Weapon(SwordId::VentoRaso), Rarity::Common);
    }
}

/// O crítico para em 60%: repete a cena, gastando mais sorteios, até ela sair com sorte.
fn lucky<T>(scene: impl Fn(u32) -> (T, bool)) -> (T, bool) {
    let mut found = (0..60).map(scene);
    found.find(|result| result.1).expect("nenhum crítico")
}

#[test]
fn keen_reaches_counters_finishers_and_thorns() {
    lucky(|skip| {
        let mut w = armed_with(SwordId::VentoRaso, SURE);
        spend(&mut w, skip);
        striking_skeleton(&mut w, 1.0, 3);
        let events = tap(&mut w, GUARD, 4);
        ("contra-ataque", crits(&events).first() == Some(&true))
    });

    lucky(|skip| {
        let mut w = armed_with(SwordId::VentoRaso, SURE);
        spend(&mut w, skip);
        let at = dummy(&mut w, vec2(20.0, 0.0));
        w.enemies[at].state = EnemyState::Stunned { left: 500 };
        let events = tap(&mut w, HEAVY, 90);
        ("golpe final", crits(&events) == [true])
    });

    lucky(|skip| {
        let mut w = armed_with(SwordId::EspinhoDaRainha, SURE);
        spend(&mut w, skip);
        equip_sword_skill(&mut w);
        mana_for(&mut w, 1);
        w.step(&SKILL);
        assert!(matches!(w.player.action, Action::Thorns { .. }));
        striking_skeleton(&mut w, 1.0, 1);
        let events = run(&mut w, NONE, 3);
        ("espinho", crits(&events) == [true])
    });
}

#[test]
fn keen_reaches_the_returned_crescent() {
    let damage = |skip: u32, affix| {
        let mut w = armed_with(SwordId::Agulha, affix);
        spend(&mut w, skip);
        w.player.facing = Dir8::Right;
        w.spawn(EnemyKind::Duelist, w.player.pos + vec2(80.0, 0.0));
        // Espera o duelista começar o ataque especial, que é lançar o crescente.
        while !w.enemies[0].tricking() {
            w.player.hp = w.player.max_hp;
            w.player.pos = w.map.center();
            w.step(&NONE);
        }
        w.player.pos = w.map.center();
        w.enemies[0].pos = w.player.pos + vec2(80.0, 0.0);
        // Sem a proteção de quem acabou de apanhar.
        while w.player.recently_hurt() {
            w.enemies[0].state = EnemyState::Windup { left: 20 };
            w.step(&NONE);
        }
        w.enemies[0].pos = w.player.pos + vec2(80.0, 0.0);
        w.enemies[0].state = EnemyState::Windup { left: 20 };
        run(&mut w, NONE, 21);
        assert!(!w.shots.is_empty(), "o crescente não saiu");
        w.player.facing = Dir8::Right;
        w.enemies[0].state = EnemyState::Recover { left: 500 };
        while (w.shots[0].pos - w.player.pos).length() > 20.0 {
            w.step(&NONE);
        }
        let events = tap(&mut w, GUARD, 60);
        (hits(&events)[0], crits(&events)[0])
    };
    let (plain, keen) = (damage(0, None), lucky(|skip| damage(skip, SURE)));
    assert_eq!((plain.1, keen.1), (false, true));
    assert!((keen.0 - plain.0 * 2).abs() <= 1, "{plain:?} {keen:?}");
}

#[test]
fn only_the_weapon_in_hand_counts() {
    let mut w = arena(SwordId::VentoRaso);
    arm(&mut w, 0, SwordId::VentoRaso, Some((AffixKind::Edge, 100)));
    arm(&mut w, 1, SwordId::Agulha, Some((AffixKind::Thirst, 40)));
    let held = |w: &World| {
        (
            w.player.stat(AffixKind::Edge),
            w.player.stat(AffixKind::Thirst),
        )
    };
    let body = |w: &World| (w.player.hp, w.player.max_hp, w.player.max_stamina);
    let before = body(&w);
    assert_eq!(held(&w), (0.10, 0.0));
    w.step(&SWAP);
    assert_eq!(held(&w), (0.0, 0.04));
    assert_eq!(body(&w), before);
}

#[test]
fn a_transition_uses_the_keen_of_the_weapon_coming_in() {
    let crit = |skip: u32, leaving, coming| {
        let mut w = arena(SwordId::VentoRaso);
        spend(&mut w, skip);
        arm(&mut w, 0, SwordId::VentoRaso, leaving);
        arm(&mut w, 1, SwordId::Agulha, coming);
        // Um acerto da que sai abre a janela da troca.
        dummy(&mut w, vec2(14.0, 0.0));
        tap(&mut w, LIGHT, 12);
        w.step(&SWAP);
        let Action::Attack(attack) = &w.player.action else {
            panic!("a transição não saiu");
        };
        attack.crit
    };
    lucky(|skip| ((), crit(skip, None, SURE)));
    assert!((0..20).all(|skip| !crit(skip, SURE, None)));
}

#[test]
fn softening_and_cheaper_dodges_stop_at_their_limits() {
    let mut w = armed_with(SwordId::VentoRaso, Some((AffixKind::Guard, 900)));
    w.player.bonus.sheet.add(AffixKind::Guard, 0.9);
    w.player.hp = 50.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, NONE, 3);
    // Metade dos 24 do esqueleto.
    assert_eq!(w.player.hp, 38.0);

    let mut w = armed_with(SwordId::VentoRaso, Some((AffixKind::Light, 900)));
    w.player.bonus.sheet.add(AffixKind::Light, 0.9);
    w.player.stamina = 50.0;
    w.step(&DODGE_RIGHT);
    // 40% dos 20 da esquiva, mais o que o fôlego recupera em um passo.
    assert!((w.player.stamina - (50.0 + 35.0 / 60.0 - 8.0)).abs() < 0.001);
}
