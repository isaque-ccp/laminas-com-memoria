//! As regras das quatro classes novas: Abertura, Olho de Falcão, Ressonância e Ki.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::input::Input;
use laminas_core::lands::Realm;
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::{Dir8, Vec2, ticks, vec2};
use laminas_core::modifier::ModId;
use laminas_core::rules::{MAX_KI, Rule, Strike};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const NEAR: Vec2 = vec2(16.0, 0.0);
/// Para onde o alvo olha: para o jogador, à esquerda dele, ou de costas.
const FRONT: Vec2 = vec2(-1.0, 0.0);
const BACK: Vec2 = vec2(1.0, 0.0);
const SKILL_2: Input = Input {
    skills: [false, true, false],
    ..NONE
};

fn hero(class: ClassId) -> World {
    hero_with(class, SwordId::VentoRaso)
}

fn hero_with(class: ClassId, sword: SwordId) -> World {
    let mut w = arena_with(class, sword);
    equip_skill(&mut w, SkillId::Roda);
    dummy(&mut w, NEAR);
    w
}

/// Põe o alvo de volta a `offset` do jogador, olhando para `dir`.
fn put(w: &mut World, offset: Vec2, dir: Vec2) {
    let at = w.player.pos + offset;
    let enemy = &mut w.enemies[0];
    (enemy.pos, enemy.dir) = (at, dir);
}

/// Um comando com o alvo no lugar. Devolve o dano do primeiro acerto, ou 0.
fn blow(w: &mut World, input: Input, offset: Vec2, dir: Vec2) -> i32 {
    w.player.stamina = w.player.max_stamina;
    put(w, offset, dir);
    let events = tap(w, input, 70);
    hits(&events).first().copied().unwrap_or(0)
}

fn front(w: &mut World, input: Input) -> i32 {
    blow(w, input, NEAR, FRONT)
}

fn cast(w: &mut World, input: Input) -> i32 {
    w.player.mana = w.player.max_mana;
    front(w, input)
}

fn close(amount: i32, base: i32, factor: f32) {
    let want = base as f32 * factor;
    assert!(
        (amount as f32 - want).abs() <= 1.0,
        "{amount} não é {base} × {factor}"
    );
}

// Assassino

#[test]
fn opening_comes_from_the_back_a_dodge_or_a_windup() {
    let base = front(&mut hero(ClassId::Assassin), LIGHT);

    // De frente, em um alvo parado, nada.
    let mut w = hero(ClassId::Assassin);
    front(&mut w, LIGHT);
    assert_eq!(w.player.opening_left(), 0);
    assert_eq!(front(&mut w, LIGHT), base);

    // Pelas costas.
    let mut w = hero(ClassId::Assassin);
    blow(&mut w, LIGHT, NEAR, BACK);
    assert!(w.player.opening_left() > 0);
    close(front(&mut w, LIGHT), base, 1.35);
    assert_eq!(front(&mut w, LIGHT), base);

    // No aviso de um ataque.
    let mut w = hero(ClassId::Assassin);
    w.enemies[0].state = EnemyState::Windup { left: 100_000 };
    front(&mut w, LIGHT);
    assert!(w.player.opening_left() > 0);

    // Até 0,6 s depois de uma esquiva, e não mais que isso.
    for (wait, opens) in [(0, true), (ticks(0.6), false)] {
        let mut w = hero(ClassId::Assassin);
        put(&mut w, vec2(200.0, 0.0), FRONT);
        tap(&mut w, DODGE_RIGHT, ticks(0.35) + wait);
        front(&mut w, LIGHT);
        assert_eq!(w.player.opening_left() > 0, opens, "esperando {wait}");
    }
}

#[test]
fn an_opened_blow_does_not_open_another() {
    let mut w = hero(ClassId::Assassin);
    let base = blow(&mut w, LIGHT, NEAR, BACK);
    close(blow(&mut w, LIGHT, NEAR, BACK), base, 1.35);
    assert_eq!(w.player.opening_left(), 0);
    assert_eq!(front(&mut w, LIGHT), base);

    // Gasta ao começar o golpe, mesmo errando.
    blow(&mut w, LIGHT, NEAR, BACK);
    blow(&mut w, LIGHT, vec2(200.0, 0.0), FRONT);
    assert_eq!(front(&mut w, LIGHT), base);

    // E uma skill também o gasta.
    blow(&mut w, LIGHT, NEAR, BACK);
    cast(&mut w, SKILL);
    assert_eq!(w.player.opening_left(), 0);

    // Espera no máximo 3 s.
    blow(&mut w, LIGHT, NEAR, BACK);
    run(&mut w, NONE, ticks(3.0));
    assert_eq!(w.player.opening_left(), 0);
    assert_eq!(front(&mut w, LIGHT), base);
}

#[test]
fn opening_strengthens_damage_posture_and_effects() {
    let measure = |opened: bool| {
        let mut w = hero(ClassId::Assassin);
        w.player.loadout.mods.push(ModId::Brasa);
        assert!(w.fit(0, ModId::Brasa));
        if opened {
            blow(&mut w, LIGHT, NEAR, BACK);
        }
        mana_for(&mut w, 1);
        put(&mut w, NEAR, FRONT);
        let posture = w.enemies[0].posture;
        let events = tap(&mut w, SKILL, 200);
        let lost = posture - w.enemies[0].posture;
        let ember = events.iter().find_map(|e| match e {
            Event::Echo { amount, .. } => Some(*amount),
            _ => None,
        });
        (hits(&events)[0], lost, ember.expect("a Brasa não queimou"))
    };
    let (damage, posture, ember) = measure(false);
    let (opened, opened_posture, opened_ember) = measure(true);
    close(opened, damage, 1.35);
    close(opened_ember, ember, 1.35);
    assert!(
        (opened_posture - posture * 1.35).abs() < 0.1,
        "{posture} {opened_posture}"
    );
}

// Arqueiro

#[test]
fn the_hawk_eye_grows_from_40_to_120_pixels() {
    let w = hero(ClassId::Archer);
    for (distance, factor) in [
        (0.0, 1.0),
        (40.0, 1.0),
        (80.0, 1.15),
        (120.0, 1.3),
        (200.0, 1.3),
    ] {
        assert!(
            (w.player.hawk_eye(distance) - factor).abs() < 1e-4,
            "{distance}"
        );
    }
    let shot = |distance: f32| {
        let mut w = hero_with(ClassId::Archer, SwordId::FimDeTarde);
        put(&mut w, vec2(distance, 0.0), FRONT);
        let posture = w.enemies[0].posture;
        let events = tap(&mut w, LIGHT, 90);
        (hits(&events)[0], posture - w.enemies[0].posture)
    };
    let (near, posture) = shot(30.0);
    let (far, far_posture) = shot(130.0);
    close(far, near, 1.3);
    // Só o dano cresce.
    assert_eq!(far_posture, posture);
}

// Mago

fn mage(sword: SwordId) -> World {
    let mut w = hero_with(ClassId::Mage, sword);
    w.player.loadout.taught.push(SkillId::Risco);
    assert!(w.player.put_skill(1, Some(SkillId::Risco)));
    w
}

#[test]
fn resonance_needs_a_different_skill_within_20_seconds() {
    let roda = cast(&mut mage(SwordId::VentoRaso), SKILL);
    let risco = cast(&mut mage(SwordId::VentoRaso), SKILL_2);

    let mut w = mage(SwordId::VentoRaso);
    assert_eq!(cast(&mut w, SKILL), roda);
    // A mesma não ressoa.
    assert_eq!(cast(&mut w, SKILL), roda);
    assert!(w.player.resonates(SkillId::Risco) && !w.player.resonates(SkillId::Roda));
    // Um golpe no meio não atrapalha.
    front(&mut w, LIGHT);
    close(cast(&mut w, SKILL_2), risco, 1.3);
    // A janela recomeça a cada skill.
    run(&mut w, NONE, ticks(18.0));
    close(cast(&mut w, SKILL), roda, 1.3);
    run(&mut w, NONE, ticks(18.0));
    assert!(w.player.resonance_left() > 0);
    close(cast(&mut w, SKILL_2), risco, 1.3);
    run(&mut w, NONE, ticks(20.0));
    assert_eq!(w.player.resonance_left(), 0);
    assert_eq!(cast(&mut w, SKILL), roda);

    // Vale mesmo que a anterior tenha errado.
    let mut w = mage(SwordId::VentoRaso);
    mana_for(&mut w, 1);
    blow(&mut w, SKILL, vec2(250.0, 0.0), FRONT);
    close(cast(&mut w, SKILL_2), risco, 1.3);
}

#[test]
fn an_armed_fuse_keeps_the_resonance_it_was_cast_with() {
    let fire = |resonate: bool| {
        let mut w = mage(SwordId::VentoRaso);
        w.player.loadout.mods.push(ModId::Pavio);
        assert!(w.fit(0, ModId::Pavio));
        if resonate {
            cast(&mut w, SKILL_2);
        }
        mana_for(&mut w, 1);
        put(&mut w, NEAR, FRONT);
        let mut events = tap(&mut w, SKILL, 60);
        for _ in 0..600 {
            put(&mut w, NEAR, FRONT);
            events.extend(w.step(&NONE));
        }
        hits(&events)[0]
    };
    close(fire(true), fire(false), 1.3);
}

// Monge

/// Alterna leve e pesado até encher o Ki. O primeiro pode repetir o tipo do último acerto.
fn fill_ki(w: &mut World) {
    for input in [LIGHT, HEAVY].into_iter().cycle().take(6) {
        if w.player.ki() < MAX_KI {
            front(w, input);
        }
    }
    assert_eq!(w.player.ki(), MAX_KI);
}

fn casts(events: &[Event]) -> usize {
    let skills = events.iter().filter(|e| matches!(e, Event::Skill(_)));
    skills.count()
}

#[test]
fn ki_grows_with_variety_and_pays_the_next_skill() {
    let mut w = hero(ClassId::Monk);
    front(&mut w, LIGHT);
    assert_eq!(w.player.ki(), 1);
    front(&mut w, LIGHT);
    assert_eq!(w.player.ki(), 1);
    front(&mut w, HEAVY);
    assert_eq!(w.player.ki(), 2);
    assert!(!w.player.rule_ready());

    let mut w = hero(ClassId::Monk);
    fill_ki(&mut w);
    assert!(w.player.rule_ready());
    front(&mut w, HEAVY);
    assert_eq!(w.player.ki(), MAX_KI);

    // Sem mana nenhuma.
    let since = drain(&mut w);
    put(&mut w, vec2(250.0, 0.0), FRONT);
    assert_eq!(casts(&tap(&mut w, SKILL, 70)), 1);
    assert_eq!(w.player.ki(), 0);
    mana_is(&w, regen(w.steps - since));

    // Com mana, ela fica.
    fill_ki(&mut w);
    w.player.mana = 50.0;
    put(&mut w, vec2(250.0, 0.0), FRONT);
    tap(&mut w, SKILL, 70);
    assert_eq!(w.player.ki(), 0);
    mana_is(&w, 50.0 + regen(71));

    // Levar um golpe tira 2.
    fill_ki(&mut w);
    put(&mut w, vec2(250.0, 0.0), FRONT);
    striking_skeleton(&mut w, 1.0, 1);
    assert_eq!(hurts(&run(&mut w, NONE, 3)), 1);
    assert_eq!(w.player.ki(), MAX_KI - 2);
    assert!(!w.player.rule_ready());
}

#[test]
fn ki_counts_once_per_attack_and_when_shots_land() {
    // Dois alvos no mesmo golpe.
    let mut w = hero(ClassId::Monk);
    dummy(&mut w, vec2(14.0, 6.0));
    let events = tap(&mut w, LIGHT, 40);
    assert_eq!((hits(&events).len(), w.player.ki()), (2, 1));

    // Um disparo que atravessa conta uma vez, mesmo com outro tipo de acerto no meio.
    let mut w = hero(ClassId::Monk);
    w.enemies.clear();
    dummy(&mut w, vec2(40.0, 0.0));
    dummy(&mut w, vec2(90.0, 0.0));
    equip_skill(&mut w, SkillId::Crescente);
    mana_for(&mut w, 1);
    let mut events = w.step(&SKILL);
    while hits(&events).is_empty() {
        events = w.step(&NONE);
    }
    assert_eq!(w.player.ki(), 1);
    w.player.rule.last_strike = Some(Strike::Light);
    assert_eq!(hits(&run(&mut w, NONE, 60))[..1].len(), 1);
    assert_eq!(w.player.ki(), 1);

    // A flecha só conta ao acertar.
    let mut w = hero_with(ClassId::Monk, SwordId::FimDeTarde);
    put(&mut w, vec2(120.0, 0.0), FRONT);
    let mut events = w.step(&LIGHT);
    while !events.iter().any(|e| matches!(e, Event::Swung(_))) {
        events = w.step(&NONE);
    }
    assert_eq!(w.player.ki(), 0);
    run(&mut w, NONE, 90);
    assert_eq!(w.player.ki(), 1);
}

#[test]
fn a_shot_sent_back_counts_as_a_counter() {
    let mut w = hero(ClassId::Monk);
    w.enemies.clear();
    dummy_of(&mut w, EnemyKind::Duelist, vec2(70.0, 0.0));
    // Solto, o duelista acaba lançando o crescente.
    w.enemies[0].state = EnemyState::Chase;
    let near = |w: &World| {
        w.shots
            .iter()
            .any(|s| (s.pos - w.player.pos).length() <= 16.0)
    };
    for _ in 0..3000 {
        if near(&w) {
            break;
        }
        w.player.hp = w.player.max_hp;
        w.step(&NONE);
    }
    assert!(near(&w), "o crescente não veio");
    assert_eq!(w.player.ki(), 0);
    let toward = (w.enemies[0].pos - w.player.pos).normalized();
    w.player.facing = Dir8::from_vec(toward).unwrap();
    run(&mut w, GUARD, 60);
    assert_eq!(w.player.rule.last_strike, Some(Strike::Counter));
    assert_eq!(w.player.ki(), 1);
}

#[test]
fn ki_pays_once_even_if_the_skill_misses() {
    let mut w = hero(ClassId::Monk);
    fill_ki(&mut w);
    w.player.mana = 0.0;
    put(&mut w, vec2(250.0, 0.0), FRONT);
    assert_eq!(casts(&tap(&mut w, SKILL, 90)), 1);
    assert_eq!(casts(&tap(&mut w, SKILL, 90)), 0);
    assert_eq!(w.player.ki(), 0);

    // Interrompida antes de cortar.
    fill_ki(&mut w);
    w.player.mana = 0.0;
    put(&mut w, vec2(250.0, 0.0), FRONT);
    assert_eq!(casts(&w.step(&SKILL)), 1);
    striking_skeleton(&mut w, 1.0, 1);
    assert_eq!(hurts(&run(&mut w, NONE, 90)), 1);
    assert_eq!(w.player.ki(), 0);
    assert_eq!(casts(&tap(&mut w, SKILL, 90)), 0);
}

#[test]
fn a_skill_paid_with_ki_is_as_strong_as_the_weapon_in_hand() {
    let free = |filled_with: SwordId| {
        let mut w = hero(ClassId::Monk);
        if filled_with != SwordId::VentoRaso {
            wield(&mut w, filled_with, Rarity::Common);
        }
        fill_ki(&mut w);
        w.player.equip(0, SwordId::VentoRaso);
        w.player.mana = 0.0;
        front(&mut w, SKILL)
    };
    // O Ki não guarda a arma que o encheu: o Quebra-Muro não deixa a Vento Raso mais forte.
    close(free(SwordId::QuebraMuro), free(SwordId::VentoRaso), 1.0);

    // E paga o mesmo que a mana.
    let mut w = hero(ClassId::Monk);
    w.player.rule.ki = MAX_KI;
    let paid = front(&mut w, SKILL);
    assert_eq!(paid, cast(&mut hero(ClassId::Monk), SKILL));
}

// Todas

#[test]
fn every_rule_works_with_every_weapon() {
    for sword in SwordId::ALL {
        let mut w = hero_with(ClassId::Assassin, sword);
        let base = blow(&mut w, LIGHT, NEAR, BACK);
        assert!(w.player.opening_left() > 0, "Abertura, {sword:?}");
        close(front(&mut w, LIGHT), base, 1.35);

        let shot = |distance: f32| {
            let mut w = hero_with(ClassId::Archer, sword);
            equip_skill(&mut w, SkillId::Crescente);
            mana_for(&mut w, 1);
            blow(&mut w, SKILL, vec2(distance, 0.0), FRONT)
        };
        close(shot(80.0), shot(20.0), 1.15);

        let alone = cast(&mut mage(sword), SKILL_2);
        let mut w = mage(sword);
        cast(&mut w, SKILL);
        close(cast(&mut w, SKILL_2), alone, 1.3);

        let mut w = hero_with(ClassId::Monk, sword);
        front(&mut w, LIGHT);
        assert_eq!(w.player.ki(), 1, "Ki, {sword:?}");
    }
}

#[test]
fn the_old_classes_are_untouched_by_the_rules() {
    for class in [ClassId::Ronin, ClassId::Knight, ClassId::Berserker] {
        // As mesmas ações, com e sem as condições que as regras novas premiam.
        let fight = |favoured: bool| {
            let mut w = hero(class);
            w.player.loadout.taught.push(SkillId::Risco);
            w.player.gain_xp(100_000);
            assert!(w.player.put_skill(1, Some(SkillId::Risco)));
            let (dir, far) = if favoured {
                (BACK, vec2(110.0, 0.0))
            } else {
                (FRONT, NEAR)
            };
            let mut dealt = vec![
                blow(&mut w, LIGHT, NEAR, dir),
                blow(&mut w, HEAVY, NEAR, dir),
            ];
            // Para as duas: a Roda e o Risco.
            w.player.mana = 50.0;
            dealt.push(blow(&mut w, SKILL, NEAR, dir));
            dealt.push(blow(&mut w, SKILL_2, far, dir));
            assert_eq!(w.player.rule, Rule::default());
            assert!(w.player.mana < 10.0, "{}", w.player.mana);
            assert!(!w.player.rule_ready());
            assert_eq!(w.player.hawk_eye(200.0), 1.0);
            dealt
        };
        assert_eq!(fight(true), fight(false), "{class:?}");
    }
}

#[test]
fn rules_reset_on_rest_and_death() {
    for class in [ClassId::Assassin, ClassId::Mage, ClassId::Monk] {
        let dirty = |w: &mut World| {
            w.player.facing = Dir8::Right;
            equip_skill(w, SkillId::Roda);
            w.enemies.clear();
            dummy(w, NEAR);
            blow(w, LIGHT, NEAR, BACK);
            cast(w, SKILL);
            blow(w, LIGHT, NEAR, BACK);
            assert_ne!(w.player.rule, Rule::default(), "{class:?}");
        };

        let mut w = game(ClassId::Ronin, 1);
        w.player.class = class;
        go_to(&mut w, Marker::Campfire(0));
        dirty(&mut w);
        use_marker(&mut w, Marker::Campfire(0));
        assert_eq!(w.player.rule, Rule::default(), "{class:?} descansando");

        let mut w = hero(class);
        dirty(&mut w);
        w.enemies.clear();
        w.player.hp = 1.0;
        striking_skeleton(&mut w, 1.0, 1);
        let events = run(&mut w, NONE, 400);
        assert!(events.contains(&Event::Respawned));
        assert_eq!(w.player.rule, Rule::default(), "{class:?} caindo");
    }
}

/// Uma peça comum da arma, nascida neste lugar, na mão.
fn born(w: &mut World, sword: SwordId, origin: Option<Realm>) {
    let mut gear = w.roll_gear(Item::Weapon(sword), Rarity::Common);
    gear.affixes.clear();
    gear.origin = origin;
    gear.level = gear.realm().map_or(1, |r| r.level());
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
}

#[test]
fn a_skill_takes_the_realm_of_the_weapon_in_hand() {
    let swamp = (SwordId::MaosVazias, Some(Realm::Venom));
    let plain = (SwordId::QuebraMuro, None);
    // Bate com uma, usa a skill com a outra.
    let skill = |class, filled: (SwordId, Option<Realm>), held: (SwordId, Option<Realm>)| {
        let mut w = hero(class);
        w.player.level = 20;
        born(&mut w, filled.0, filled.1);
        if class == ClassId::Monk {
            fill_ki(&mut w);
            w.player.mana = 0.0;
        } else {
            w.player.mana = 0.0;
            while w.player.mana < 25.0 {
                front(&mut w, LIGHT);
            }
        }
        born(&mut w, held.0, held.1);
        front(&mut w, SKILL)
    };
    for class in [ClassId::Assassin, ClassId::Monk] {
        for (filled, held) in [(swamp, plain), (plain, swamp)] {
            assert_eq!(
                skill(class, filled, held),
                skill(class, held, held),
                "{class:?} {filled:?} {held:?}"
            );
        }
    }
}
