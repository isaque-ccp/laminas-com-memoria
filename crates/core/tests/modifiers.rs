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
    events
        .iter()
        .filter_map(|event| match event {
            Event::Echo {
                echo: Echo::Ember,
                amount,
                ..
            } => Some(amount),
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
    assert_eq!(hits(&events), [19; 4]);
    assert_eq!(w.enemies[4].hp, 100_000.);
    let mut w = with_modifier(Crescente, Leque);
    dummy(&mut w, vec2(15., 0.));
    assert_eq!(hits(&tap(&mut w, SKILL, 90)), [11]);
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
    assert_eq!(hits(&events), [14, 14]);
    assert!(w.waves.is_empty());

    w = with_modifier(Risco, Retorno);
    w.player.pos = vec2(40., 55.);
    dummy(&mut w, vec2(52., 32.));
    assert!(hits(&tap(&mut w, SKILL, 27)).is_empty());
    w.player.pos.y += 64.;
    assert_eq!(hits(&run(&mut w, NONE, 50)), [14]);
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
    assert_eq!(hits(&timed.step(&NONE)), [18]);
    assert!(hits(&run(&mut w, NONE, 20)).is_empty());
    assert!(hits(&run(&mut w, HEAVY, 10)).is_empty());
    assert_eq!(hits(&w.step(&NONE)), [18]);
    assert!(matches!(&w.player.action, Action::Attack(a) if a.mv == Move::Heavy));
}

#[test]
fn only_one_pavio_at_a_time() {
    let mut w = with_modifier(Roda, Pavio);
    w.player.charges = 2;
    dummy(&mut w, vec2(0., 18.));
    let mut events = tap(&mut w, SKILL, 30);
    w.player.pos.x += 80.;
    dummy(&mut w, vec2(0., -18.));
    events.extend(tap(&mut w, SKILL, 200));
    assert_eq!(hits(&events), [18]);
    assert_eq!(w.enemies[0].hp, 100_000.);
    assert_eq!(w.enemies[1].hp, 99_982.);
}

#[test]
fn brasa_burns_for_half() {
    let mut w = with_modifier(Roda, Brasa);
    dummy(&mut w, vec2(16., 0.));
    assert_eq!(hits(&tap(&mut w, SKILL, 7)), [10]);
    assert_eq!(w.enemies[0].burning, 149);
    assert_eq!(fire_damage(&run(&mut w, NONE, 149)), 7);
    assert_eq!(w.enemies[0].burning, 0);

    let mut w = with_modifier(MilPontos, Brasa);
    w.player.class = ClassId::Knight;
    dummy(&mut w, vec2(16., 0.));
    let events = tap(&mut w, SKILL, 220);
    assert_eq!(hits(&events), [4; 8]);
    // Metade de oito estocadas de 5.
    assert_eq!(fire_damage(&events), 20);
}

#[test]
fn peconha_leaves_two_doses_once_per_use() {
    for skill in [MilPontos, Crescente, Risco] {
        let mut w = with_modifier(skill, Peconha);
        w.player.charges = 2;
        dummy(&mut w, vec2(15., 0.));
        dummy(&mut w, vec2(29., 0.));
        for doses in [2, 4] {
            let events = tap(&mut w, SKILL, 80);
            assert!(hits(&events).len() >= if skill == MilPontos { 8 } else { 2 });
            for enemy in &mut w.enemies {
                assert_eq!(enemy.doses, doses, "{skill:?}");
                enemy.pos = w.player.pos + vec2(12. * enemy.id as f32 + 6., 0.);
            }
        }
    }
}

#[test]
fn sangria_bleeds_and_costs_five_percent() {
    let mut w = with_modifier(MilPontos, Sangria);
    w.player.hp = 50.;
    dummy(&mut w, vec2(16., 0.));
    w.step(&SKILL);
    assert_eq!(w.player.hp, 50.);
    let events = run(&mut w, NONE, 60);
    assert_eq!(hits(&events).len(), 8);
    assert_eq!(w.player.hp, 45.);
    assert!(w.enemies[0].bleeding());
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Echo {
            echo: Echo::Blood,
            ..
        }
    )));
}

#[test]
fn form_and_effect_work_together() {
    let mut w = combine(Risco, Retorno, Peconha);
    dummy(&mut w, vec2(54., 0.));
    w.step(&SKILL);
    assert!(w.unfit(Retorno) && w.unfit(Peconha));
    assert_eq!(hits(&run(&mut w, NONE, 70)), [10, 10]);
    assert_eq!(w.enemies[0].doses, 2);

    let mut w = combine(Risco, Leque, Brasa);
    dummy(&mut w, vec2(14., 0.));
    let events = tap(&mut w, SKILL, 180);
    assert_eq!(hits(&events), [13]);
    assert_eq!(fire_damage(&events), 10);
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
    assert!(w.enemies[0].bleeding());
    events.extend(tap(&mut w, HEAVY, 220));
    assert_eq!(hits(&events), [18]);
    assert_eq!(w.player.charge_hits, 0);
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
                dummy(&mut w, vec2(if skill == MareRubra { 36. } else { 16. }, 0.));
            }
            w.step(&SKILL);
            let mut shots = 0;
            let mut fired = false;
            let mut lowest_hp = w.player.hp;
            let mut cuts = Vec::new();
            for _ in 0..if modifier == Pavio { 210 } else { 75 } {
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
                Leque => shots == 3 && cuts.len() == 1,
                Retorno => shots == 1 && cuts.len() == 2,
                Pavio => fired && cuts.len() == 1,
                Brasa => enemy.burning > 0,
                Peconha => enemy.doses >= 2,
                Sangria => enemy.bleeding() && lowest_hp <= 95.,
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
    assert_eq!(w.enemies[0].doses, 2);

    let mut w = with_modifier(PassoCortante, Peconha);
    dummy(&mut w, vec2(34., 0.));
    assert_eq!(hits(&run(&mut w, SKILL, 80)).len(), 3);
    assert_eq!(w.enemies[0].doses, 2);

    let mut w = with_modifier(Investida, Peconha);
    w.player.class = ClassId::Knight;
    w.player.pos = vec2(240., 88.);
    dummy(&mut w, vec2(30., 0.));
    assert_eq!(hits(&tap(&mut w, SKILL, 40)), [14, 11]);
    assert_eq!(w.enemies[0].doses, 2);

    let mut w = with_modifier(Tremor, Peconha);
    w.player.charges = 2;
    dummy(&mut w, vec2(24., 0.));
    tap(&mut w, SKILL, 45);
    assert_eq!(w.enemies[0].doses, 2);
    w.enemies[0].pos = w.player.pos + vec2(65., 0.);
    dummy(&mut w, vec2(96., 0.));
    assert!(w.unfit(Peconha));
    assert!(hits(&tap(&mut w, SKILL, 60)).len() >= 2);
    assert_eq!((w.enemies[0].doses, w.enemies[1].doses), (2, 2));
}

#[test]
fn presa_can_burst_the_two_doses_even_after_a_swap() {
    let mut w = with_modifier(Risco, Peconha);
    w.player.equipped[1] = Some(SwordId::Presa);
    dummy(&mut w, vec2(74., 0.));
    tap(&mut w, SKILL, 9);
    assert!(w.unfit(Peconha));
    assert_eq!(hits(&tap(&mut w, SWAP, 45)), [18]);
    assert_eq!(w.enemies[0].doses, 2);
    w.enemies[0].pos = w.player.pos + vec2(14., 0.);
    let events = tap(&mut w, HEAVY, 50);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::VenomBurst { doses: 2, .. }))
    );
    assert_eq!(w.enemies[0].doses, 0);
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
    w.player.charges = 1;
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
    w.player.charges = 2;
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
fn modifier_pulses_follow_the_speed_of_the_casting_sword() {
    for (modifier, echo, amount) in [(Peconha, Echo::Venom, 2), (Sangria, Echo::Blood, 4)] {
        for sword in [SwordId::Agulha, SwordId::QuebraMuro, SwordId::VentoRaso] {
            let mut w = with_modifier(Risco, modifier);
            w.player.equipped[0] = Some(sword);
            dummy(&mut w, vec2(42., 0.));
            let events = tap(&mut w, SKILL, 60);
            let first = events.iter().find_map(|e| match e {
                Event::Echo {
                    echo: kind, amount, ..
                } if *kind == echo => Some(*amount),
                _ => None,
            });
            assert_eq!(first, Some(amount), "{modifier:?} {sword:?}");
        }
    }
}

#[test]
fn overlapping_returns_do_not_forget_earlier_doses() {
    let mut w = combine(Risco, Retorno, Peconha);
    w.player.charges = 2;
    dummy(&mut w, vec2(18., 0.));
    let events = run(&mut w, SKILL, 90);
    assert_eq!(hits(&events).len(), 4);
    assert_eq!(w.enemies[0].doses, 4);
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
