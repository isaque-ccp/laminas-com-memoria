mod common;

use common::*;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::modifier::{ModId, ModId::*, ModKind};
use laminas_core::save::{from_text, to_text};
use laminas_core::skill::{SkillId, SkillId::*};
use laminas_core::world::{Event, World};

#[test]
fn universals_hit_as_before_with_their_own_sword() {
    use SwordId::*;
    for (sword, round, real) in [
        (VentoRaso, 16, 10),
        (QuebraMuro, 30, 26),
        (Agulha, 4, 3),
        (LuaPartida, 15, 16),
        (EspinhoDaRainha, 14, 17),
        (Juramento, 40, 52),
        (UltimaGota, 14, 21),
        (Presa, 9, 11),
    ] {
        for (game_data, expected) in [(false, round), (true, real)] {
            let mut w = arena(sword);
            if game_data {
                w.data = data();
            }
            w.player.charges = 1;
            equip_skill(&mut w, SkillId::taught_by(sword));
            if sword == EspinhoDaRainha {
                striking_skeleton(&mut w, 1.0, 2);
            } else {
                dummy(&mut w, vec2(16.0, 0.0));
            }
            let amounts = hits(&tap(&mut w, SKILL, 50));
            assert_eq!(amounts.first(), Some(&expected), "{sword:?}");
        }
    }
}

#[test]
fn universals_hit_as_before_with_every_sword() {
    // Os danos do jogo de antes, com a arma que ensina a skill na mão.
    for (sword, amount) in [
        (SwordId::FioDaForja, 25),
        (SwordId::Aticador, 18),
        (SwordId::Podadeira, 44),
        (SwordId::Mandibula, 30),
    ] {
        let mut w = arena(sword);
        w.data = data();
        equip_sword_skill(&mut w);
        w.player.charges = 1;
        dummy(&mut w, vec2(30.0, 0.0));
        let first = hits(&tap(&mut w, SKILL, 40))[0];
        assert_eq!(first, amount, "{sword:?}");
    }
}

#[test]
fn a_charge_keeps_the_strength_of_the_weapon_that_filled_it() {
    let hit = |filler, caster| {
        let mut w = with_skill(Risco);
        w.player.charges = 0;
        w.player.equipped = [Some(filler), Some(caster)];
        dummy(&mut w, vec2(14.0, 0.0));
        while w.player.charges == 0 {
            w.step(&LIGHT);
        }
        run(&mut w, NONE, 60);
        w.enemies.clear();
        if filler != caster {
            tap(&mut w, SWAP, 60);
        }
        assert_eq!(w.player.sword(), Some(caster));
        dummy(&mut w, vec2(60.0, 0.0));
        hits(&tap(&mut w, SKILL, 40))[0]
    };
    use SwordId::{Agulha, QuebraMuro};
    // Encher com a rapieira e soltar com o montante não rende mais, nem o contrário rende menos.
    assert_eq!(hit(Agulha, QuebraMuro), hit(Agulha, Agulha));
    assert_eq!(hit(QuebraMuro, Agulha), hit(QuebraMuro, QuebraMuro));
    assert!(hit(QuebraMuro, Agulha) > hit(Agulha, QuebraMuro));
}

fn button(slot: usize) -> Input {
    Input {
        skills: std::array::from_fn(|i| i == slot),
        ..NONE
    }
}

#[test]
fn slots_open_at_1_6_and_14() {
    let mut w = arena(SwordId::Agulha);
    assert!(w.owes_build());
    assert!(!w.player.knows(MilPontos));
    assert_eq!(w.player.loadout.slots, [None; 3]);
    assert!(!w.start_build(Desafio, Brasa));
    assert!(!w.start_build(Roda, Leque));
    assert!(w.start_build(Roda, Pavio));
    assert!(!w.start_build(Risco, Brasa));
    assert!(!w.owes_build());
    assert_eq!(w.player.loadout.slots[0], Some(Roda));
    assert_eq!(w.player.loadout.fits[0].form, Some(Pavio));
    for (level, count) in [(1, 1), (3, 1), (4, 1), (5, 1), (6, 2), (13, 2), (14, 3)] {
        w.player.level = level;
        assert_eq!(w.player.knows(Risco), level >= 4);
        assert_eq!(w.player.open_slots(), count);
        assert!(!w.player.put_skill(count, Some(Roda)));
        assert!(w.player.put_skill(count - 1, Some(Roda)));
    }
    assert!(!w.player.knows(MilPontos));
    w.player.gain_sword_xp(SwordId::Agulha, 680);
    assert!(w.player.knows(MilPontos));
}

#[test]
fn each_button_casts_its_slot_with_any_weapon() {
    for sword in SwordId::ALL {
        let mut w = arena(sword);
        w.player.level = 14;
        w.player.charges = 3;
        assert!(w.step(&button(2)).is_empty());
        assert_eq!(w.player.charges, 3);
        w.player.loadout.taught.push(Tremor);
        for (slot, skill) in [Risco, Tremor, Roda].into_iter().enumerate() {
            assert!(w.player.put_skill(slot, Some(skill)));
            assert!(tap(&mut w, button(slot), 45).contains(&Event::Skill(skill)));
            assert_eq!(w.player.charges, 2 - slot as u8);
        }
        assert!(!w.step(&button(1)).contains(&Event::Skill(Tremor)));
    }
}

#[test]
fn swapping_weapons_keeps_the_skills() {
    let mut w = with_modifier(Risco, Leque);
    w.player.equipped[1] = Some(SwordId::QuebraMuro);
    let before = w.player.loadout.clone();
    w.step(&SWAP);
    assert_eq!(w.player.sword(), Some(SwordId::QuebraMuro));
    assert_eq!(before, w.player.loadout);
    assert!(w.step(&SKILL).contains(&Event::Skill(Risco)));
}

#[test]
fn passo_only_links_on_the_button_that_started_it() {
    for (slot, count) in [(0, 1), (1, 3), (2, 1)] {
        let mut w = with_skill(PassoCortante);
        w.player.level = 14;
        assert!(w.player.put_skill(1, Some(PassoCortante)));
        dummy(&mut w, vec2(34.0, 0.0));
        w.step(&button(1));
        let cuts = hits(&run(&mut w, button(slot), 80));
        assert_eq!(cuts.len(), count);
        if count == 3 {
            assert_eq!(cuts, [33, 34, 53]);
        }
        assert_eq!(w.player.charges, 0);
    }
}

#[test]
fn skills_never_fill_charges() {
    for skill in SkillId::ALL {
        let mut w = with_skill(skill);
        w.player.charge_hits = 5;
        if skill == Roseira {
            striking_skeleton(&mut w, 1.0, 3);
        } else {
            dummy(&mut w, vec2(16.0, 0.0));
        }
        let events = tap(&mut w, SKILL, 150);
        assert!(!hits(&events).is_empty(), "{skill:?}");
        assert_eq!(
            (w.player.charges, w.player.charge_hits),
            (0, 5),
            "{skill:?}"
        );
    }
}

#[test]
fn one_modifier_per_skill_and_two_on_the_main_after_bragar() {
    let mut w = with_modifier(Risco, Leque);
    w.player.level = 6;
    w.player.loadout.mods.extend([Brasa, Retorno, Pavio]);
    assert!(w.fit(0, Brasa));
    assert_eq!(w.player.loadout.fits[0].form, None);
    w.flags.bragar = true;
    assert!(w.fit(0, Leque));
    assert!(w.fit(0, Retorno));
    assert_eq!(w.player.loadout.fits[0].form, Some(Retorno));
    assert_eq!(w.player.loadout.fits[0].effect, Some(Brasa));
    assert!(w.player.put_skill(1, Some(Roda)));
    assert!(w.fit(1, Pavio));
    assert!(w.fit(1, Brasa));
    assert_eq!(w.player.loadout.fits[1].form, None);
    assert!(w.player.put_skill(0, Some(Roda)));
    assert_eq!(w.player.loadout.slots, [Some(Roda), Some(Risco), None]);
    // Cada skill leva os seus. Fora do principal cabe um só, e fica a forma.
    assert_eq!(w.player.loadout.fits[0].effect, Some(Brasa));
    assert_eq!(w.player.loadout.fits[1].form, Some(Retorno));
    assert!(w.fit(0, Pavio));
    assert!(w.player.put_skill(0, Some(Risco)));
    assert_eq!(w.player.loadout.fits[0].form, Some(Retorno));
    assert_eq!(w.player.loadout.fits[1].form, Some(Pavio));
    assert_eq!(w.player.loadout.fits[1].effect, None);
    assert!(w.player.put_skill(1, None));
    assert_eq!(w.player.loadout.fits[1].form, None);
    // Ir para um espaço vazio também leva o modificador.
    assert!(w.player.put_skill(1, Some(Risco)));
    assert_eq!(w.player.loadout.slots, [None, Some(Risco), None]);
    assert_eq!(w.player.loadout.fits[1].form, Some(Retorno));
    w.player.loadout.mods.push(Retorno);
    let text = to_text(&w);
    assert!(from_text(&text, data(), all_lands()).is_err(), "modificador repetido");
}

#[test]
fn a_modifier_lives_in_one_skill() {
    let mut w = with_modifier(Risco, Brasa);
    w.player.level = 6;
    assert!(!w.fit(1, Brasa));
    assert!(w.player.put_skill(1, Some(Roda)));
    assert!(!w.fit(1, Pavio));
    assert!(w.fit(1, Brasa));
    assert_eq!(w.player.loadout.fits[0].effect, None);
    assert_eq!(w.player.loadout.fits[1].effect, Some(Brasa));
    assert!(w.unfit(Brasa));
    assert!(!w.unfit(Brasa));
    assert!(w.player.loadout.mods.contains(&Brasa));
}

#[test]
fn modifiers_fit_only_their_skills() {
    let forms: [(ModId, &[SkillId]); 3] = [
        (
            Leque,
            &[Risco, LaminaRubra, Crescente, Kunai, TiroRecuado, BolaDeFogo, PalmaDeVento],
        ),
        (
            Retorno,
            &[Risco, LaminaRubra, MareRubra, Kunai, TiroRecuado, PalmaDeVento],
        ),
        (
            Pavio,
            &[Roda, Badalada, Desafio, Machadada, ChuvaDeFlechas, PrisaoDeGelo],
        ),
    ];
    for skill in SkillId::ALL {
        let mut w = with_skill(skill);
        w.player.loadout.mods = ModId::ALL.to_vec();
        for (id, accepted) in forms {
            assert_eq!(id.kind(), ModKind::Form);
            assert_eq!(id.fits(skill), accepted.contains(&skill));
            assert_eq!(w.fit(0, id), accepted.contains(&skill));
        }
        for id in [Brasa, Peconha, Sangria] {
            assert_eq!(id.kind(), ModKind::Effect);
            assert!(id.fits(skill) && w.fit(0, id));
        }
    }
}

#[test]
fn foreign_skills_cost_60_after_bragar() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.workshop.fragments = 60;
    assert!(!w.learn(Badalada));
    w.flags.bragar = true;
    assert!(!w.learn(Risco) && !w.learn(Tremor));
    assert_eq!(w.player.workshop.fragments, 60);
    w.player.workshop.fragments = 59;
    assert!(!w.learn(Badalada));
    w.player.workshop.fragments = 120;
    assert!(w.learn(Badalada));
    assert!(w.player.knows(Badalada));
    assert!(!w.learn(Badalada));
    assert_eq!(w.player.workshop.fragments, 60);
}

fn loot_den(w: &mut World, den: u8) {
    let before = w.owed_mods();
    w.enemies
        .iter_mut()
        .find(|e| e.den == Some(den))
        .unwrap()
        .hp = 0.0;
    w.step(&NONE);
    assert_eq!(w.owed_mods(), before);
    w.drops.clear();
    assert!(use_marker(w, Marker::Den(den)).contains(&Event::DenLooted));
}

#[test]
fn modifiers_are_owed_at_start_dens_and_bosses() {
    let mut w = game(ClassId::Ronin, 1);
    assert_eq!(w.owed_mods(), 1);
    assert!(w.start_build(Risco, Leque));
    assert!(!w.choose_mod(Brasa));
    for (place, expected) in [
        (Place::Forest, 1),
        (Place::Ruins, 1),
        (Place::Crimson, 3),
        (Place::Swamp, 5),
    ] {
        cross(&mut w, place);
        for den in 0..2 {
            loot_den(&mut w, den);
            assert_eq!(w.owed_mods(), expected);
        }
        match place {
            Place::Ruins => w.flags.bragar = true,
            Place::Crimson => w.flags.akane = true,
            _ => {}
        }
    }
    assert_eq!(w.flags.embers, [true; 3]);
    for id in [Brasa, Retorno, Pavio, Peconha, Sangria] {
        assert!(w.choose_mod(id));
        assert!(!w.choose_mod(id));
    }
    assert_eq!(w.owed_mods(), 0);
}

#[test]
fn loadout_and_embers_survive_a_save() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.start_build(Risco, Leque));
    w.flags.embers[0] = true;
    let loaded = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(loaded.player.loadout, w.player.loadout);
    assert_eq!(loaded.owed_mods(), 1);
    assert!(!loaded.owes_build());
}

#[test]
fn training_requires_a_safe_place() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.may_train());
    cross(&mut w, Place::Forest);
    let fire = w.map.first(Marker::Campfire(1)).unwrap();
    w.player.pos = fire + vec2(0.0, 16.0);
    assert!(!w.may_train());
    w.step(&INTERACT);
    w.player.pos = fire + vec2(0.0, 30.0);
    assert!(w.may_train());
    w.player.pos = fire + vec2(0.0, 70.0);
    assert!(!w.may_train());
    cross(&mut w, Place::Forge);
    w.player.pos = w.map.doorstep().unwrap();
    w.doorstep = Some(Place::Forge);
    assert!(w.may_train());
    w.arena_locked = true;
    assert!(!w.may_train());
}

#[test]
fn roda_hits_all_around() {
    let mut w = with_skill(Roda);
    for (x, y) in [(30., 0.), (-30., 0.), (0., 30.), (0., -30.), (48., 0.)] {
        dummy(&mut w, vec2(x, y));
    }
    let cuts = hits(&tap(&mut w, SKILL, 45));
    assert_eq!(cuts, [18; 4]);
    for e in &w.enemies[..4] {
        assert!((e.pos - w.player.pos).length() > 35.);
    }
    assert_eq!(w.enemies[4].hp, 100_000.);
}

#[test]
fn risco_pierces_a_line() {
    let mut w = with_skill(Risco);
    w.player.pos = vec2(40., 88.);
    for (x, y) in [(24., 0.), (86., 0.), (145., 0.), (50., 18.), (170., 0.)] {
        dummy(&mut w, vec2(x, y));
    }
    assert_eq!(hits(&tap(&mut w, SKILL, 60)).len(), 3);
    for (i, e) in w.enemies.iter().enumerate() {
        assert_eq!(e.hp < 100_000., i < 3);
    }
    let mut w = with_skill(Risco);
    w.player.pos = vec2(280., 88.);
    dummy(&mut w, vec2(50., 0.));
    assert!(hits(&tap(&mut w, SKILL, 60)).is_empty());
    assert!(w.waves.is_empty());
}

#[test]
fn saves_reject_impossible_slots_and_fits() {
    let mut w = game(ClassId::Ronin, 1);
    assert!(w.start_build(Risco, Leque));
    let illegal = |w: &World| from_text(&to_text(w), data(), all_lands()).is_err();
    w.player.loadout.slots[1] = Some(Risco);
    assert!(illegal(&w));
    w.player.loadout.slots[1] = None;
    w.player.loadout.fits[0].form = Some(Pavio);
    assert!(illegal(&w));
    w.player.loadout.fits[0].form = Some(Leque);
    w.player.loadout.mods.push(Brasa);
    w.player.loadout.fits[0].effect = Some(Brasa);
    assert!(illegal(&w));
}

#[test]
fn secondary_hits_keep_their_share_of_the_skill() {
    for sword in [
        SwordId::Juramento,
        SwordId::VentoRaso,
        SwordId::QuebraMuro,
        SwordId::Agulha,
    ] {
        let mut w = arena_with(ClassId::Knight, sword);
        w.player.charges = 1;
        equip_skill(&mut w, Investida);
        w.player.pos = vec2(240.0, 88.0);
        dummy(&mut w, vec2(30.0, 0.0));
        let hits_on_wall = hits(&tap(&mut w, SKILL, 40));
        let base = w.data.sword(sword).base;
        let whole = |power: f32| (base * power).round() as i32;
        assert_eq!(hits_on_wall, [whole(2.0), whole(1.5)], "{sword:?}");
        assert_eq!(w.player.charge_hits, 0);

        let mut w = arena_with(ClassId::Knight, sword);
        equip_skill(&mut w, Tremor);
        w.player.charges = 2;
        tap(&mut w, SKILL, 45);
        dummy(&mut w, vec2(84.0, 0.0));
        let shards = hits(&tap(&mut w, SKILL, 60));
        assert_eq!(shards.first(), Some(&whole(0.8)), "{sword:?}");
        assert_eq!(w.player.charge_hits, 0);
    }
}

#[test]
fn a_shot_keeps_the_damage_of_the_weapon_that_launched_it() {
    let mut w = with_skill(Risco);
    w.player.equipped[1] = Some(SwordId::Presa);
    dummy(&mut w, vec2(115.0, 0.0));
    tap(&mut w, SKILL, 10);
    assert_eq!(w.waves.len(), 1);
    let events = tap(&mut w, SWAP, 50);
    assert_eq!(w.player.sword(), Some(SwordId::Presa));
    assert_eq!(hits(&events), [36]);
}

#[test]
fn a_first_class_choice_keeps_an_existing_main_skill() {
    let mut w = game(ClassId::Ronin, 1);
    equip_skill(&mut w, PassoCortante);
    assert!(w.owes_build());
    assert!(w.start_build(Risco, Leque));
    assert!(w.player.knows(Risco));
    assert_eq!(w.player.loadout.slots[0], Some(PassoCortante));
    assert!(w.player.loadout.mods.contains(&Leque));
    assert_eq!(w.player.loadout.fits[0].form, None);
}
