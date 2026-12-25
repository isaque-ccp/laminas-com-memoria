mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::Effect;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::modifier::{ModId, ModId::*};
use laminas_core::player::{Action, Move};
use laminas_core::skill::{SkillId, SkillId::*};
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

fn combine(skill: SkillId, form: ModId, effect: ModId) -> World {
    let mut w = with_modifier(skill, form);
    w.flags.bragar = true;
    w.player.loadout.mods.push(effect);
    assert!(w.fit(0, effect));
    w
}

fn fire_damage(events: &[Event]) -> i32 {
    lingering(events, Echo::Ember)
}

/// Quanto um efeito tirou depois do golpe.
fn lingering(events: &[Event], kind: Echo) -> i32 {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Echo { echo, amount, .. } if *echo == kind => Some(amount),
            _ => None,
        })
        .sum()
}

#[test]
fn leque_sends_three_and_hits_each_foe_once() {
    let mut w = with_modifier(Risco, Leque);
    w.player.pos = vec2(45., 88.);
    for (x, y) in [(12., 0.), (82., 25.), (82., -25.), (98., 0.), (118., 0.)] {
        dummy(&mut w, vec2(x, y));
    }
    let mut events = tap(&mut w, SKILL, 8);
    assert_eq!(w.waves.len(), 3);
    events.extend(run(&mut w, NONE, 60));
    assert_eq!(hits(&events), [27; 4]);
    assert_eq!(w.enemies[4].hp, 100_000.);
    let mut w = with_modifier(Crescente, Leque);
    dummy(&mut w, vec2(15., 0.));
    // Uma vez por passagem: a lua acerta na ida e na volta.
    assert_eq!(hits(&tap(&mut w, SKILL, 90)), [11, 11]);
}

#[test]
fn retorno_comes_back_to_the_hand() {
    let mut w = with_modifier(Risco, Retorno);
    w.player.pos = vec2(40., 55.);
    dummy(&mut w, vec2(45., 0.));
    dummy(&mut w, vec2(122., 0.));
    let mut events = tap(&mut w, SKILL, 27);
    assert_eq!(w.waves.len(), 1);
    assert_eq!(w.waves[0].pos.x, 145.);
    events.extend(run(&mut w, NONE, 50));
    assert_eq!(hits(&events), [18, 18]);
    assert!(w.waves.is_empty());

    w = with_modifier(Risco, Retorno);
    w.player.pos = vec2(40., 55.);
    dummy(&mut w, vec2(52., 32.));
    assert!(hits(&tap(&mut w, SKILL, 27)).is_empty());
    w.player.pos.y += 64.;
    assert_eq!(hits(&run(&mut w, NONE, 50)), [18]);
    assert!(w.waves.is_empty());
}

#[test]
fn retorno_keeps_one_tide_healing_limit() {
    let mut w = with_modifier(MareRubra, Retorno);
    w.player.hp = 40.;
    for x in [18., 36., 54.] {
        for y in [-15., 15.] {
            dummy(&mut w, vec2(x, y));
        }
    }
    let events = tap(&mut w, SKILL, 80);
    assert_eq!(hits(&events).len(), 12);
    assert!((w.player.hp - 55.).abs() < 0.001);
}

#[test]
fn pavio_waits_for_a_heavy_or_three_seconds() {
    let mut w = with_modifier(Roda, Pavio);
    dummy(&mut w, vec2(-21., 0.));
    assert!(hits(&tap(&mut w, SKILL, 7)).is_empty());
    assert!(matches!(w.player.action, Action::Attack(_)));
    w.player.pos.x += 90.;
    let mut timed = w.clone();
    assert!(hits(&run(&mut timed, NONE, 179)).is_empty());
    assert_eq!(hits(&timed.step(&NONE)), [23]);
    assert!(hits(&run(&mut w, NONE, 20)).is_empty());
    assert!(hits(&run(&mut w, HEAVY, 10)).is_empty());
    assert_eq!(hits(&w.step(&NONE)), [23]);
    assert!(matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Heavy));
}

#[test]
fn only_one_pavio_at_a_time() {
    let mut w = with_modifier(Roda, Pavio);
    mana_for(&mut w, 2);
    dummy(&mut w, vec2(0., 18.));
    let mut events = tap(&mut w, SKILL, 30);
    w.player.pos.x += 80.;
    dummy(&mut w, vec2(0., -18.));
    events.extend(tap(&mut w, SKILL, 200));
    assert_eq!(hits(&events), [23]);
    assert_eq!(w.enemies[0].hp, 100_000.);
    assert_eq!(w.enemies[1].hp, 99_977.);
}

#[test]
fn effects_add_their_share_of_the_skill() {
    // Roda 18 e Mil Pontos 8 × 5, com a Vento Raso: o efeito é uma parte disso.
    for (effect, echo, direct, share, steps) in [
        (Brasa, Echo::Ember, 0.7, 0.40, 160),
        (Peconha, Echo::Venom, 0.7, 0.45, 310),
        (Sangria, Echo::Blood, 1.0, 0.20, 190),
    ] {
        for (skill, whole, count) in [(Roda, 18., 1), (MilPontos, 40., 8)] {
            let mut w = with_modifier(skill, effect);
            w.player.class = ClassId::Knight;
            dummy(&mut w, vec2(16., 0.));
            let mut events = tap(&mut w, SKILL, 45);
            assert!(w.enemies[0].suffers(effect), "{effect:?}");
            events.extend(run(&mut w, NONE, steps));
            assert!(!w.enemies[0].suffers(effect), "{effect:?} acaba");
            let cuts = hits(&events);
            assert_eq!(cuts.len(), count);
            let sum = cuts.iter().sum::<i32>() as f32;
            assert!((sum - whole * direct).abs() <= count as f32 / 2., "{skill:?} {effect:?}: {sum}");
            let after = lingering(&events, echo) as f32;
            assert!((after - whole * share).abs() <= 1., "{skill:?} {effect:?}: {after}");
        }
    }
}

#[test]
fn an_effect_survives_the_weapon_and_another_use() {
    // O fogo da arma da Forja não apaga o da Brasa, e um uso novo soma ao que faltava.
    let mut w = with_modifier(Risco, Brasa);
    w.player.equipped[0] = Some(SwordId::FioDaForja);
    mana_for(&mut w, 2);
    dummy(&mut w, vec2(18., 0.));
    let mut events = tap(&mut w, SKILL, 45);
    events.extend(tap(&mut w, LIGHT, 20));
    assert!(w.enemies[0].suffers(Brasa));
    events.extend(tap(&mut w, SKILL, 200));
    let cuts = hits(&events);
    let burnt = fire_damage(&events);
    let plain = {
        let mut w = arena(SwordId::FioDaForja);
        dummy(&mut w, vec2(18., 0.));
        fire_damage(&tap(&mut w, LIGHT, 200))
    };
    let whole = (cuts[0] + cuts[2]) as f32 / 0.7 * 0.40;
    assert!(burnt as f32 >= whole + plain as f32 - 3., "{burnt}: {whole} + {plain}");
}

#[test]
fn sangria_costs_five_percent() {
    let mut w = with_modifier(MilPontos, Sangria);
    w.player.hp = 50.;
    dummy(&mut w, vec2(16., 0.));
    w.step(&SKILL);
    assert_eq!(w.player.hp, 50.);
    assert_eq!(hits(&run(&mut w, NONE, 60)).len(), 8);
    assert_eq!(w.player.hp, 45.);
}

#[test]
fn form_and_effect_work_together() {
    let mut w = combine(Risco, Retorno, Peconha);
    dummy(&mut w, vec2(54., 0.));
    w.step(&SKILL);
    assert!(w.unfit(Retorno) && w.unfit(Peconha));
    assert_eq!(hits(&run(&mut w, NONE, 70)), [13, 13]);
    assert!(w.enemies[0].suffers(Peconha));

    let mut w = combine(Risco, Leque, Brasa);
    dummy(&mut w, vec2(14., 0.));
    let events = tap(&mut w, SKILL, 180);
    assert_eq!(hits(&events), [19]);
    assert_eq!(fire_damage(&events), 11);
}

#[test]
fn a_pavio_never_fires_twice() {
    let mut w = combine(Roda, Pavio, Sangria);
    w.player.equipped[1] = Some(SwordId::Presa);
    dummy(&mut w, vec2(-18., 0.));
    let mut events = tap(&mut w, SKILL, 30);
    w.player.pos.x += 76.;
    assert!(w.unfit(Pavio) && w.unfit(Sangria));
    events.extend(tap(&mut w, SWAP, 30));
    assert_eq!(w.player.sword(), Some(SwordId::Presa));
    striking_skeleton(&mut w, 1., 1);
    assert_eq!(hurts(&w.step(&NONE)), 1);
    w.enemies.truncate(1);
    events.extend(run(&mut w, NONE, 16));
    assert_eq!(w.player.action, Action::Free);
    events.extend(tap(&mut w, HEAVY, 60));
    assert!(w.enemies[0].suffers(Sangria));
    events.extend(tap(&mut w, HEAVY, 220));
    assert_eq!(hits(&events), [23]);
    // Só o Pavio acertou: nada voltou além do tempo.
    mana_is(&w, regen(w.steps));
}

#[test]
fn blood_prices_never_kill_nor_wake_charms() {
    for effect in [Effect::SecondChance, Effect::ThickHide] {
        let mut w = with_modifier(LaminaRubra, Sangria);
        let mut gear = w.roll_gear(Item::Amulet(CharmKind::Scale), Rarity::Mythic);
        gear.affixes.clear();
        gear.effect = Some(effect);
        let id = gear.id;
        w.collect_gear(gear, &mut Vec::new());
        assert!(w.wear(id));
        let mut paying = w.clone();
        paying.player.hp = 3.;
        tap(&mut paying, SKILL, 45);
        assert_eq!(paying.player.hp, 1.);
        w.player.hp = 1.;
        w.player.streak = 3;
        w.player.impacts = 2;
        let events = tap(&mut w, SKILL, 45);
        assert_eq!(w.player.hp, 1.);
        assert!(w.player.alive());
        assert_eq!((w.player.streak, w.player.impacts), (3, 2));
        assert_eq!(hurts(&events), 0);
        assert!(events.contains(&Event::Swung(Move::Skill(LaminaRubra))));
        assert!(!events.iter().any(|e| matches!(e, Event::Relic { .. })));
        w.player.hp = if effect == Effect::ThickHide {
            100.
        } else {
            1.
        };
        striking_skeleton(&mut w, 1., 1);
        let events = w.step(&NONE);
        if effect == Effect::ThickHide {
            assert_eq!(w.player.hp, 76.);
        } else {
            assert!(events.iter().any(|e| matches!(
                e,
                Event::Relic {
                    effect: Effect::SecondChance,
                    ..
                }
            )));
        }
    }
}

#[test]
fn every_allowed_pair_changes_the_hit() {
    for skill in SkillId::ALL {
        for modifier in ModId::ALL.into_iter().filter(|m| m.fits(skill)) {
            let mut w = with_modifier(skill, modifier);
            if skill == Roseira {
                striking_skeleton(&mut w, 1., 3);
                w.enemies[0].hp = 100_000.;
            } else {
                // De perto a Kunai some no primeiro passo, antes de contarmos o Leque.
                let far = matches!(skill, MareRubra | Kunai);
                dummy(&mut w, vec2(if far { 36. } else { 16. }, 0.));
            }
            w.step(&SKILL);
            let mut shots = 0;
            let mut fired = false;
            let mut lowest_hp = w.player.hp;
            let mut cuts = Vec::new();
            let steps = match (modifier, skill) {
                (Pavio, ChuvaDeFlechas) => 270,
                (Pavio, _) => 210,
                _ => 75,
            };
            for _ in 0..steps {
                let events = w.step(&NONE);
                lowest_hp = lowest_hp.min(w.player.hp);
                fired |= events
                    .iter()
                    .any(|e| matches!(e, Event::FuseFired(mark) if mark.skill == skill));
                cuts.extend(hits(&events));
                shots = shots.max(w.waves.len());
            }
            assert!(!cuts.is_empty(), "{skill:?} {modifier:?}");
            let enemy = &w.enemies[0];
            let changed = match modifier {
                Leque => shots == 3 && cuts.len() == if skill == Crescente { 2 } else { 1 },
                Retorno => shots == 1 && cuts.len() == 2,
                Pavio => fired && cuts.len() == if skill == ChuvaDeFlechas { 5 } else { 1 },
                Brasa | Peconha => enemy.suffers(modifier),
                Sangria => enemy.suffers(modifier) && lowest_hp <= 95.,
            };
            assert!(changed, "{skill:?} {modifier:?}");
        }
    }
}

#[test]
fn thorns_links_smashes_and_shards_keep_the_use_that_made_them() {
    let mut w = with_modifier(Roseira, Peconha);
    striking_skeleton(&mut w, 1., 2);
    w.enemies[0].hp = 100_000.;
    w.step(&SKILL);
    assert!(w.unfit(Peconha));
    assert_eq!(hits(&w.step(&NONE)).len(), 1);
    w.enemies[0].state = laminas_core::enemy::EnemyState::Windup { left: 1 };
    w.step(&NONE);
    assert_eq!(hits(&w.step(&NONE)).len(), 1);
    assert!(w.enemies[0].suffers(Peconha));

    let mut w = with_modifier(PassoCortante, Peconha);
    dummy(&mut w, vec2(34., 0.));
    assert_eq!(hits(&run(&mut w, SKILL, 80)).len(), 3);
    assert!(w.enemies[0].suffers(Peconha));

    let mut w = with_modifier(Investida, Peconha);
    w.player.class = ClassId::Knight;
    w.player.pos = vec2(240., 88.);
    dummy(&mut w, vec2(30., 0.));
    assert_eq!(hits(&tap(&mut w, SKILL, 40)), [14, 11]);
    assert!(w.enemies[0].suffers(Peconha));

    let mut w = with_modifier(Tremor, Peconha);
    mana_for(&mut w, 2);
    dummy(&mut w, vec2(24., 0.));
    tap(&mut w, SKILL, 45);
    assert!(w.enemies[0].suffers(Peconha));
    w.enemies[0].pos = w.player.pos + vec2(65., 0.);
    dummy(&mut w, vec2(96., 0.));
    assert!(w.unfit(Peconha));
    assert!(hits(&tap(&mut w, SKILL, 60)).len() >= 2);
    assert!(w.enemies.iter().all(|e| e.suffers(Peconha)));
}

#[test]
fn presa_can_burst_the_venom_even_after_a_swap() {
    let mut w = with_modifier(Risco, Peconha);
    w.player.equipped[1] = Some(SwordId::Presa);
    dummy(&mut w, vec2(74., 0.));
    tap(&mut w, SKILL, 9);
    assert!(w.unfit(Peconha));
    assert_eq!(hits(&tap(&mut w, SWAP, 45)), [25]);
    assert!(w.enemies[0].suffers(Peconha));
    w.enemies[0].pos = w.player.pos + vec2(14., 0.);
    let events = tap(&mut w, HEAVY, 50);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::VenomBurst { doses: 1, .. }))
    );
    assert!(!w.enemies[0].suffers(Peconha));
}

#[test]
fn sangria_costs_once_even_when_it_misses_or_links() {
    let mut w = with_modifier(PassoCortante, Sangria);
    dummy(&mut w, vec2(34., 0.));
    assert_eq!(hits(&run(&mut w, SKILL, 80)).len(), 3);
    assert_eq!(w.player.hp, 95.);
    for skill in [Roda, Roseira, Risco] {
        let mut w = with_modifier(skill, Sangria);
        tap(&mut w, SKILL, 100);
        assert_eq!(w.player.hp, 95., "{skill:?}");
    }
    let mut w = with_modifier(Roda, Sangria);
    striking_skeleton(&mut w, 1., 2);
    let events = tap(&mut w, SKILL, 30);
    assert!(!events.contains(&Event::Swung(Move::Skill(Roda))));
    assert_eq!(w.player.hp, 76.);
}

#[test]
fn a_fuse_vanishes_on_rest_travel_or_death() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.start_build(Roda, Pavio));
    mana_for(&mut w, 1);
    let start = w.player.pos;
    let events = tap(&mut w, SKILL, 30);
    let mark = events
        .iter()
        .find_map(|event| match event {
            Event::FuseArmed(mark) => Some(*mark),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        (mark.pos, mark.dir, mark.skill),
        (start, w.player.facing.vec(), Roda)
    );
    for cause in ["rest", "travel", "death"] {
        let mut copy = w.clone();
        let mut events = match cause {
            "rest" => use_marker(&mut copy, Marker::Campfire(0)),
            "travel" => {
                let mut events = Vec::new();
                copy.travel(Place::Forest, &mut events);
                events
            }
            _ => {
                copy.player.hp = 1.;
                striking_skeleton(&mut copy, 1., 1);
                copy.step(&NONE)
            }
        };
        assert!(events.contains(&Event::FuseVanished(mark)), "{cause}");
        events.extend(run(&mut copy, NONE, 200));
        assert!(!events.contains(&Event::FuseFired(mark)), "{cause}");
    }
}

#[test]
fn releasing_a_combo_branch_fires_the_fuse_at_its_original_mark() {
    let mut w = with_modifier(Roda, Pavio);
    let events = tap(&mut w, SKILL, 30);
    let mark = events
        .iter()
        .find_map(|e| match e {
            Event::FuseArmed(mark) => Some(*mark),
            _ => None,
        })
        .unwrap();
    w.player.pos.x += 70.;
    tap(&mut w, LIGHT, 9);
    let events = tap(&mut w, HEAVY, 20);
    assert!(events.contains(&Event::FuseFired(mark)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Swung(Move::Branch(_))))
    );
    assert!(!run(&mut w, NONE, 200).contains(&Event::FuseFired(mark)));
}

#[test]
fn a_new_fuse_replaces_one_due_on_the_same_step() {
    let mut w = with_modifier(Roda, Pavio);
    mana_for(&mut w, 2);
    tap(&mut w, SKILL, 7);
    let old = w.fuse_mark().unwrap();
    w.player.pos.x += 64.;
    run(&mut w, NONE, 172);
    let events = tap(&mut w, SKILL, 7);
    assert!(events.contains(&Event::FuseVanished(old)));
    assert!(!events.contains(&Event::FuseFired(old)));
    let new = w.fuse_mark().unwrap();
    assert_ne!(old.pos, new.pos);
    assert!(events.contains(&Event::FuseArmed(new)));
    assert!(run(&mut w, NONE, 180).contains(&Event::FuseFired(new)));
}

#[test]
fn a_pavio_uses_the_edge_of_a_dodge_only_when_it_fires() {
    let total = |focus: u32| {
        let mut w = with_modifier(Roda, Pavio);
        w.player.focus = focus;
        dummy(&mut w, vec2(16., 0.));
        let mut events = tap(&mut w, SKILL, 30);
        events.extend(tap(&mut w, LIGHT, 200));
        hits(&events)
    };
    let (plain, sharp) = (total(0), total(200));
    // O golpe leve gastou o fio; a marca sai com a força de sempre.
    assert!(sharp[0] > plain[0]);
    assert_eq!(sharp[1], plain[1]);
}

#[test]
fn a_return_from_a_close_wall_still_cuts() {
    let mut w = with_modifier(Risco, Retorno);
    w.player.pos = vec2(290., 88.);
    dummy(&mut w, vec2(8., 0.));
    assert_eq!(hits(&tap(&mut w, SKILL, 60)).len(), 2);
}

#[test]
fn an_armed_area_acts_from_its_mark() {
    // Desafio puxa para a marca, a Machadada cai nela, e a Badalada abala o que estiver à frente dela.
    for (skill, foe) in [(Desafio, vec2(60., 0.)), (Machadada, vec2(44., 20.)), (Badalada, vec2(30., 0.))] {
        let mut w = with_modifier(skill, Pavio);
        let start = w.player.pos;
        dummy(&mut w, foe);
        assert!(hits(&tap(&mut w, SKILL, 40)).is_empty(), "{skill:?}");
        let mark = w.fuse_mark().unwrap();
        w.player.pos = start + vec2(0., 70.);
        let events = run(&mut w, NONE, 180);
        assert_eq!(hits(&events).len(), 1, "{skill:?}");
        assert!(events.contains(&laminas_core::world::Event::FuseFired(mark)));
        assert_eq!(w.player.impacts, u8::from(skill == Desafio));
    }
}
