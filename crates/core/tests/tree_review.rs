//! Revisão cruzada dos cinco pontos críticos de integração entre a árvore, os doze pilares e as
//! quatorze ascendências.

mod common;

use common::*;
use laminas_core::ascent::{Ascent, CHANGE_PRICE, Deed};
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::MAX_DOSES;
use laminas_core::flask::FlaskKind;
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Slot};
use laminas_core::input::Input;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::math::{Dir8, vec2};
use laminas_core::rules::MAX_KI;
use laminas_core::skill::SkillId;
use laminas_core::tree::Pillar;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

fn take_pillar(w: &mut World, pillar: Pillar) {
    let target = w.data.tree.pillar_node(pillar);
    let path = w.path_to(target).expect("caminho até o pilar");
    w.player.points += path.len() as u32;
    assert!(w.take_node(target).is_ok(), "pegar {pillar:?}");
    assert!(w.player.pillar(pillar));
}

fn take_deed(w: &mut World, ascent: Ascent, deed: Deed) {
    w.player.ascent_points = 6;
    if w.player.ascent != Some(ascent) {
        assert!(w.choose_ascent(ascent));
    }
    let idx = w
        .data
        .ascent(ascent)
        .branches
        .iter()
        .position(|b| b.deed == deed)
        .expect("ramo da notável");
    while !w.player.deed(deed) {
        assert!(w.take_deed(idx));
    }
}

fn wear_effect(w: &mut World, slot: Slot, effect: Effect) {
    let item = match slot {
        Slot::Amulet => Item::Amulet(CharmKind::Shell),
        other => Item::Wear(other, Family::Wanderer),
    };
    let mut g = w.roll_gear(item, Rarity::Mythic);
    g.affixes.clear();
    g.effect = Some(effect);
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.wear(id));
}

fn put_skill(w: &mut World, slot: usize, skill: SkillId) {
    if !w.player.loadout.taught.contains(&skill) {
        w.player.loadout.taught.push(skill);
    }
    w.player.loadout.slots[slot] = Some(skill);
}

#[test]
fn review_1_changing_life_and_ward_never_heals_fills_or_kills() {
    let mut w = arena_with(ClassId::Knight, SwordId::VentoRaso);
    w.player.hp = 12.0;
    let before_hp = w.player.hp;
    take_deed(&mut w, Ascent::Paladin, Deed::Mantle);
    assert!(w.player.max_ward > 0.0);
    assert_eq!(w.player.ward, 0.0, "Manto não enche escudo ao pegar");
    assert_eq!(w.player.hp, before_hp, "Manto não cura");

    // Trocar de ascendência com escudo cheio zera o excesso sem matar.
    w.player.ward = w.player.max_ward;
    w.player.hp = 1.0;
    w.player.workshop.fragments = CHANGE_PRICE;
    assert!(w.change_ascent());
    assert_eq!(w.player.max_ward, 0.0);
    assert_eq!(w.player.ward, 0.0);
    assert!(w.player.alive() && w.player.hp >= 1.0);

    // Lâmina Fantasma corta 20% da vida máxima: o excesso some e ninguém morre com 1 de vida.
    w.player.hp = w.player.max_hp;
    take_pillar(&mut w, Pillar::PhantomBlade);
    assert!((w.player.hp - w.player.max_hp).abs() < 0.01);
    w.player.hp = 1.0;
    let node = w.data.tree.pillar_node(Pillar::PhantomBlade);
    w.player.workshop.fragments = w.return_price();
    assert!(w.return_node(node).is_ok());
    assert_eq!(w.player.hp, 1.0, "devolver Lâmina Fantasma não cura");
    assert!(w.player.alive());
}

#[test]
fn review_3_burning_heart_and_combustion_never_chain_or_loop() {
    // Combustão + Coração em Chamas: o segundo inimigo atingido pelo estouro e pelo fogo não
    // dispara um segundo estouro no mesmo passo nem entra em ciclo.
    let mut w = arena_with(ClassId::Mage, SwordId::VentoRaso);
    w.player.level = 500;
    take_pillar(&mut w, Pillar::BurningHeart);
    take_deed(&mut w, Ascent::Pyromancer, Deed::Combustion);
    w.player.hp = w.player.max_hp;
    w.player.facing = Dir8::Right;

    w.enemies.clear();
    let p = w.player.pos;
    w.spawn(EnemyKind::Slime, p + vec2(22.0, 0.0));
    w.spawn(EnemyKind::Slime, p + vec2(52.0, 0.0)); // 30 px do primeiro
    w.spawn(EnemyKind::Slime, p + vec2(84.0, 0.0)); // 32 px do segundo, 62 px do primeiro
    w.enemies[0].hp = 1.0;
    w.enemies[0].burning = 120;
    w.enemies[1].hp = 1.0;
    w.enemies[1].burning = 120;
    let third_id = w.enemies[2].id;
    let third_hp = w.enemies[2].hp;

    // Um golpe leve mata o primeiro; o estouro de Combustão mata o segundo (que já queimava),
    // mas o segundo NÃO pode explodir em cadeia para ferir o terceiro.
    let mut blasts = 0usize;
    let mut hit_first = false;
    for t in 0..35 {
        let inp = if t == 0 { LIGHT } else { NONE };
        let evs = w.step(&inp);
        blasts += evs.iter().filter(|e| matches!(e, Event::Blast { .. })).count();
        if w.enemies.len() < 3 {
            hit_first = true;
        }
    }
    assert!(hit_first);
    assert_eq!(blasts, 1, "apenas o primeiro inimigo deve explodir");
    let third = w.enemies.iter().find(|e| e.id == third_id);
    assert!(
        third.is_some_and(|e| (e.hp - third_hp).abs() < 0.01),
        "o terceiro inimigo fora de 40px do primeiro não pode sofrer explosão em cadeia"
    );
}

#[test]
fn review_3_contagion_with_plague_spreads_up_to_ten_doses() {
    let mut w = arena_with(ClassId::Assassin, SwordId::Presa);
    take_pillar(&mut w, Pillar::Plague);
    take_deed(&mut w, Ascent::Venomer, Deed::Contagion);
    assert_eq!(w.player.max_doses(), MAX_DOSES * 2);
    w.player.facing = Dir8::Right;

    w.enemies.clear();
    let p = w.player.pos;
    let first_at = p + vec2(20.0, 0.0);
    let near_at = p + vec2(20.0, 32.0); // a 32 px do primeiro, fora do arco do leve
    w.spawn(EnemyKind::Skeleton, first_at);
    w.spawn(EnemyKind::Skeleton, near_at);
    let near_id = w.enemies[1].id;
    w.enemies[0].hp = 50_000.0;
    w.enemies[1].hp = 50_000.0;
    for _ in 0..7 {
        w.player.pos = p;
        w.enemies[0].pos = first_at;
        w.enemies[1].pos = near_at;
        w.step(&LIGHT);
        for _ in 0..30 {
            w.player.pos = p;
            w.enemies[0].pos = first_at;
            w.enemies[1].pos = near_at;
            w.step(&NONE);
        }
    }
    assert!(
        w.enemies[0].doses > MAX_DOSES,
        "Praga deve permitir mais de 5 doses (tinha {})",
        w.enemies[0].doses
    );
    assert_eq!(w.enemies[1].doses, 0, "vizinho começa limpo");
    let carried = w.enemies[0].doses;
    w.enemies[0].hp = 1.0;
    for t in 0..25 {
        w.player.pos = p;
        for e in &mut w.enemies {
            e.pos = if e.id == near_id { near_at } else { first_at };
        }
        w.step(if t == 0 { &LIGHT } else { &NONE });
    }
    let near = w.enemies.iter().find(|e| e.id == near_id).expect("vizinho vivo");
    assert!(
        near.doses >= carried && near.doses > MAX_DOSES && near.doses <= MAX_DOSES * 2,
        "Contágio com Praga deve conservar mais de 5 doses (tinha {}, espalhou {})",
        carried,
        near.doses
    );
}

#[test]
fn review_3_earthquake_and_echo_do_not_trigger_each_other() {
    let mut w = arena_with(ClassId::Berserker, SwordId::QuebraMuro);
    take_deed(&mut w, Ascent::Colossus, Deed::Earthquake);
    wear_effect(&mut w, Slot::Glove, Effect::Echo);
    w.player.hp = w.player.max_hp;
    w.player.stamina = w.player.max_stamina;
    w.player.facing = Dir8::Right;

    w.enemies.clear();
    let p = w.player.pos;
    w.spawn(EnemyKind::Slime, p + vec2(24.0, 0.0));
    w.spawn(EnemyKind::Slime, p + vec2(52.0, 0.0));
    w.enemies[0].hp = 50_000.0;
    w.enemies[1].hp = 50_000.0;
    let mut blasts = 0usize;
    let mut echoes = 0usize;
    for t in 0..70 {
        let inp = if t == 0 { HEAVY } else { NONE };
        let evs = w.step(&inp);
        blasts += evs.iter().filter(|e| matches!(e, Event::Blast { .. })).count();
        echoes += evs.iter().filter(|e| matches!(e, Event::Echo { .. })).count();
    }
    assert_eq!(blasts, 1, "Terremoto dispara uma única vez por pesado");
    assert_eq!(echoes, 1, "apenas o dano único do Terremoto, sem Eco adicional");
}

#[test]
fn review_4_blood_magic_with_ethereal_body_ki_fourth_word_and_mana_flask() {
    // 1) Magia de Sangue + Corpo Etéreo (1 de vida): paga do escudo, recusa quando escudo < custo,
    //    e frasco de mana é recusado pois max_mana == 0.
    let mut w = arena_with(ClassId::Mage, SwordId::VentoRaso);
    take_pillar(&mut w, Pillar::BloodMagic);
    take_deed(&mut w, Ascent::Arcanist, Deed::FourthWord);
    wear_effect(&mut w, Slot::Amulet, Effect::EtherealBody);
    put_skill(&mut w, 0, SkillId::BolaDeFogo);
    w.player.hp = w.player.max_hp;
    w.player.ward = w.player.max_ward;
    assert_eq!(w.player.max_mana, 0.0);
    assert_eq!(w.player.hp, 1.0);
    assert!(w.player.max_ward > 50.0);

    // Frasco de mana recusado com Magia de Sangue.
    let evs = w.step(&Input {
        flasks: [false, true],
        ..NONE
    });
    assert!(evs.contains(&Event::FlaskRefused(FlaskKind::Mana)));

    // 3 primeiras skills pagam do escudo; a 4ª (Quarta Palavra) custa 0 e sai mesmo com escudo 0 e 1 de vida!
    let cost = w.data.skill(SkillId::BolaDeFogo).cost;
    for cast_n in 0..3 {
        assert!(w.player.can_cast(0, &w.data));
        assert_eq!(w.player.mana_cost(0, &w.data), Some(cost));
        let ward_before = w.player.ward;
        let evs = w.step(&Input {
            skills: [true, false, false],
            ..NONE
        });
        assert!(evs.contains(&Event::Skill(SkillId::BolaDeFogo)), "cast {cast_n}");
        assert!((w.player.ward - (ward_before - cost)).abs() < 0.1);
        for _ in 0..45 {
            w.step(&NONE);
        }
    }
    // 4ª skill pronta: Quarta Palavra zera o custo mesmo sem escudo e com 1 de vida!
    w.player.ward = 0.0;
    assert_eq!(w.player.mana_cost(0, &w.data), Some(0.0));
    assert!(w.player.can_cast(0, &w.data));
    let evs = w.step(&Input {
        skills: [true, false, false],
        ..NONE
    });
    assert!(evs.contains(&Event::Skill(SkillId::BolaDeFogo)));
    assert_eq!(w.player.hp, 1.0);

    // 5ª skill sem escudo: can_cast é false e não lança.
    for _ in 0..45 {
        w.step(&NONE);
    }
    w.player.ward = 0.0;
    assert!(!w.player.can_cast(0, &w.data));
    let evs = w.step(&Input {
        skills: [true, false, false],
        ..NONE
    });
    assert!(!evs.contains(&Event::Skill(SkillId::BolaDeFogo)));

    // 2) Magia de Sangue + Ki cheio (Monge): custo é 0 e não tira vida!
    let mut m = arena_with(ClassId::Monk, SwordId::MaosVazias);
    take_pillar(&mut m, Pillar::BloodMagic);
    put_skill(&mut m, 0, SkillId::PalmaDeVento);
    m.player.hp = 5.0; // menor que o custo da skill
    m.player.rule.ki = MAX_KI;
    assert_eq!(m.player.mana_cost(0, &m.data), Some(0.0));
    assert!(m.player.can_cast(0, &m.data));
    let evs = m.step(&Input {
        skills: [true, false, false],
        ..NONE
    });
    assert!(evs.contains(&Event::Skill(SkillId::PalmaDeVento)));
    assert_eq!(m.player.hp, 5.0, "Ki cheio paga antes da Magia de Sangue");
}

#[test]
fn review_5_sure_blow_beats_all_crit_sources() {
    // 1) Ronin: Golpe Certo vence Tudo ou Nada + Lâmina Fantasma + Primeiro Corte + Precisão 100%.
    let mut r = arena_with(ClassId::Ronin, SwordId::VentoRaso);
    take_pillar(&mut r, Pillar::SureBlow);
    take_pillar(&mut r, Pillar::AllOrNothing);
    take_pillar(&mut r, Pillar::PhantomBlade);
    take_deed(&mut r, Ascent::Duelist, Deed::FirstCut);
    let mut ring = r.roll_at(Item::Wear(Slot::Ring, Family::Wanderer), Rarity::Mythic, None, 30);
    ring.affixes = vec![Affix {
        kind: AffixKind::Keen,
        tier: 5,
        value: 1000,
    }];
    let id = ring.id;
    r.collect_gear(ring, &mut Vec::new());
    assert!(r.wear(id));
    r.player.pillars.phantom_crit = true;
    r.player.facing = Dir8::Right;
    r.enemies.clear();
    r.spawn(EnemyKind::Slime, r.player.pos + vec2(22.0, 0.0));
    r.enemies[0].hp = 50_000.0;

    let mut landed = false;
    for t in 0..35 {
        let evs = r.step(if t == 0 { &LIGHT } else { &NONE });
        for e in evs {
            if let Event::Hit { crit, .. } = e {
                landed = true;
                assert!(
                    !crit,
                    "Golpe Certo deve vencer Tudo ou Nada, Fantasma, Primeiro Corte e Precisão"
                );
            }
        }
    }
    assert!(landed);

    // 2) Assassino: Golpe Certo vence Misericórdia com golpe preparado.
    let mut a = arena_with(ClassId::Assassin, SwordId::VentoRaso);
    take_pillar(&mut a, Pillar::SureBlow);
    take_deed(&mut a, Ascent::Shade, Deed::MercyBlow);
    a.player.rule.opening = 120;
    a.player.facing = Dir8::Right;
    a.enemies.clear();
    a.spawn(EnemyKind::Slime, a.player.pos + vec2(22.0, 0.0));
    a.enemies[0].hp = 50_000.0;

    let mut landed = false;
    for t in 0..35 {
        let evs = a.step(if t == 0 { &LIGHT } else { &NONE });
        for e in evs {
            if let Event::Hit { crit, .. } = e {
                landed = true;
                assert!(!crit, "Golpe Certo deve vencer Misericórdia");
            }
        }
    }
    assert!(landed);
}
