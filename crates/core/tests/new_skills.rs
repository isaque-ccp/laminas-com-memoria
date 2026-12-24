mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::Effect;
use laminas_core::input::Input;
use laminas_core::lands::Lands;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Map;
use laminas_core::math::{Dir8, vec2};
use laminas_core::progress::MAX_IMPACTS;
use laminas_core::skill::{SkillId, SkillId::*};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

/// Sala com uma parede vertical no meio, deixando o jogador à esquerda dela.
fn walled_arena(class: ClassId, sword: SwordId) -> World {
    let text = "\
####################
#..................#
#..................#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#.........#........#
#..................#
#..................#
####################";
    let map = Map::parse(text).unwrap();
    let mut w = World::new_game(data(), Lands::from(map), class, 1);
    assert!(w.choose_starter(sword));
    w.player.facing = Dir8::Right;
    w
}

/// Equipa um amuleto com o efeito pedido.
fn wear_amulet(w: &mut World, effect: Effect) {
    let mut gear = w.roll_gear(Item::Amulet(CharmKind::Scale), Rarity::Mythic);
    gear.affixes.clear();
    gear.effect = Some(effect);
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    assert!(w.wear(id));
}

#[test]
fn badalada_breaks_posture_in_a_cone() {
    let mut w = with_skill(Badalada);
    // Dentro do cone: à frente e a 45° para o lado.
    let front = dummy_of(&mut w, EnemyKind::Leech, vec2(40.0, 0.0));
    let angled = dummy_of(&mut w, EnemyKind::Leech, vec2(28.0, 28.0));
    // Fora do cone: aberto demais (~76°), atrás e longe demais.
    let wide = dummy_of(&mut w, EnemyKind::Leech, vec2(8.0, 32.0));
    let behind = dummy_of(&mut w, EnemyKind::Leech, vec2(-20.0, 0.0));
    let far = dummy_of(&mut w, EnemyKind::Leech, vec2(60.0, 0.0));
    for i in [front, angled, wide, behind, far] {
        w.enemies[i].posture = 55.0;
    }

    let events = tap(&mut w, SKILL, 50);

    assert!(w.enemies[front].hp < 100_000.0, "alvo à frente leva golpe");
    assert!(w.enemies[front].stunned(), "postura à frente quebra");
    assert!(w.enemies[angled].hp < 100_000.0, "alvo a 45° leva golpe");
    assert!(w.enemies[angled].stunned(), "postura a 45° quebra");
    assert_eq!(w.enemies[wide].hp, 100_000.0, "fora de 60° escapa");
    assert_eq!(w.enemies[behind].hp, 100_000.0, "atrás escapa");
    assert_eq!(w.enemies[far].hp, 100_000.0, "além do alcance escapa");
    assert!(w.rampart.is_none(), "Badalada não ergue muro");
    let broken = events
        .iter()
        .filter(|e| matches!(e, Event::PostureBroken { .. }))
        .count();
    assert_eq!(broken, 2);

    // Tira cerca de 60 pontos de postura e dá menos dano que o Tremor.
    let mut w = with_skill(Badalada);
    let idx = dummy(&mut w, vec2(30.0, 0.0));
    w.enemies[idx].posture = 100.0;
    let badalada_dmg = hits(&tap(&mut w, SKILL, 50))[0];
    assert!(
        (w.enemies[idx].posture - 40.0).abs() < 0.01,
        "esperava 60 de postura, sobrou {}",
        w.enemies[idx].posture
    );

    let mut t = with_skill(Tremor);
    dummy(&mut t, vec2(30.0, 0.0));
    let tremor_dmg = hits(&tap(&mut t, SKILL, 50))[0];
    assert!(
        badalada_dmg < tremor_dmg,
        "Badalada ({badalada_dmg}) deve dar menos dano que Tremor ({tremor_dmg})"
    );
}

#[test]
fn desafio_pulls_common_foes_and_gives_one_impact() {
    // Puxa inimigos comuns de até 80 px (inclusive atrás e ao lado) e dá 1 impacto por uso.
    let mut w = with_skill(Desafio);
    let ahead = dummy(&mut w, vec2(72.0, 0.0));
    let side = dummy(&mut w, vec2(0.0, 68.0));
    let behind = dummy(&mut w, vec2(-64.0, 0.0));
    let too_far = dummy(&mut w, vec2(96.0, 0.0));

    let events = tap(&mut w, SKILL, 50);

    let spot = w.player.pos + vec2(18.0, 0.0);
    for (label, idx) in [("frente", ahead), ("lado", side), ("atrás", behind)] {
        assert!(w.enemies[idx].hp < 100_000.0, "{label} deveria levar golpe");
        assert!(
            (w.enemies[idx].pos - spot).length() < 16.0,
            "{label} não ficou na frente: {:?} vs {:?}",
            w.enemies[idx].pos,
            spot
        );
    }
    assert_eq!(w.enemies[too_far].hp, 100_000.0, "além de 80 px não apanha");
    assert!(
        (w.enemies[too_far].pos - (w.player.pos + vec2(96.0, 0.0))).length() < 1.0,
        "além de 80 px não é puxado"
    );
    let pulled = events
        .iter()
        .filter(|e| matches!(e, Event::Pulled { .. }))
        .count();
    assert_eq!(pulled, 3);
    // Mesmo sendo Ronin e acertando 3 inimigos, ganha exatamente 1 impacto.
    assert_eq!(w.player.impacts, 1);

    // Errar não dá impacto.
    let mut empty = with_skill(Desafio);
    tap(&mut empty, SKILL, 50);
    assert_eq!(empty.player.impacts, 0);

    // No Cavaleiro, o impacto fortalece o próximo golpe pesado e respeita o limite.
    let mut k = arena_with(ClassId::Knight, SwordId::QuebraMuro);
    equip_skill(&mut k, Desafio);
    dummy(&mut k, vec2(40.0, 0.0));
    let plain_heavy = hits(&tap(&mut k, HEAVY, 60))[0];
    k.player.charges = 3;
    for expected in 1..=MAX_IMPACTS {
        tap(&mut k, SKILL, 50);
        assert_eq!(k.player.impacts, expected);
    }
    k.player.charges = 1;
    tap(&mut k, SKILL, 50);
    assert_eq!(k.player.impacts, MAX_IMPACTS);
    let boosted_heavy = hits(&tap(&mut k, HEAVY, 60))[0];
    assert!(
        boosted_heavy > plain_heavy,
        "pesado com impactos ({boosted_heavy}) deveria superar o comum ({plain_heavy})"
    );
    assert_eq!(k.player.impacts, 0);

    // Não puxa inimigo através de parede.
    let mut walled = walled_arena(ClassId::Knight, SwordId::VentoRaso);
    equip_skill(&mut walled, Desafio);
    walled.player.charges = 1;
    walled.player.pos = vec2(136.0, 88.0);
    let wall_x = 160.0;
    let behind_wall = dummy(&mut walled, vec2(48.0, 0.0));
    let before = walled.enemies[behind_wall].pos;
    assert!(before.x > wall_x);
    tap(&mut walled, SKILL, 50);
    assert!(
        walled.enemies[behind_wall].pos.x > wall_x,
        "atravessou a parede: {:?}",
        walled.enemies[behind_wall].pos
    );
    assert_eq!(walled.enemies[behind_wall].pos, before);
}

#[test]
fn desafio_does_not_move_bosses_or_vassals() {
    let mut elites: Vec<(EnemyKind, bool)> = vec![
        (EnemyKind::Bragar, false),
        (EnemyKind::Akane, false),
        (EnemyKind::Murasaki, false),
        (EnemyKind::Duelist, false),
        (EnemyKind::Gardener, false),
        (EnemyKind::Slime, true),
    ];
    elites.extend(EnemyKind::VASSALS.into_iter().map(|k| (k, false)));

    for (kind, champion) in elites {
        // Na frente: leva o golpe sem sair do lugar e ainda rende 1 impacto.
        let mut w = with_skill(Desafio);
        let idx = dummy_of(&mut w, kind, vec2(24.0, 0.0));
        if champion {
            w.enemies[idx].den = Some(0);
        }
        let before = w.enemies[idx].pos;
        let events = tap(&mut w, SKILL, 50);
        assert_eq!(
            w.enemies[idx].pos, before,
            "{kind:?} (campeão={champion}) não deve se mover"
        );
        assert!(
            w.enemies[idx].hp < 100_000.0,
            "{kind:?} (campeão={champion}) deve levar o golpe"
        );
        assert!(
            !events.iter().any(|e| matches!(e, Event::Pulled { .. })),
            "{kind:?} não deve gerar evento de puxão"
        );
        assert_eq!(w.player.impacts, 1);

        // Atrás (fora do arco, mas dentro dos 80 px): não é puxado nem ferido.
        let mut far = with_skill(Desafio);
        let idx = dummy_of(&mut far, kind, vec2(-65.0, 0.0));
        if champion {
            far.enemies[idx].den = Some(0);
        }
        let before = far.enemies[idx].pos;
        tap(&mut far, SKILL, 50);
        assert_eq!(far.enemies[idx].pos, before, "{kind:?} não deve ser puxado");
        assert_eq!(far.enemies[idx].hp, 100_000.0, "{kind:?} fora do arco escapa");
    }
}

#[test]
fn machadada_leaps_and_lands_around() {
    let mut w = with_skill(Machadada);
    let start = w.player.pos;
    let landing = start + vec2(44.0, 0.0);
    // Quatro em volta da queda, dentro de 38 px.
    let around = [
        dummy(&mut w, (landing + vec2(30.0, 0.0)) - start),
        dummy(&mut w, (landing + vec2(-30.0, 0.0)) - start),
        dummy(&mut w, (landing + vec2(0.0, 30.0)) - start),
        dummy(&mut w, (landing + vec2(0.0, -30.0)) - start),
    ];
    // Fora do círculo da queda (um perto da saída, outro muito à frente).
    let behind_start = dummy(&mut w, vec2(-14.0, 0.0));
    let too_far = dummy(&mut w, (landing + vec2(55.0, 0.0)) - start);

    let events = tap(&mut w, SKILL, 50);

    assert!(
        (w.player.pos - landing).length() < 1.0,
        "esperava cair perto de {landing:?}, caiu em {:?}",
        w.player.pos
    );
    assert!(
        events.iter().any(|e| matches!(e, Event::Landed { pos, radius }
            if (*pos - landing).length() < 1.0 && *radius >= 35.0)),
        "deveria emitir Event::Landed na queda: {events:?}"
    );
    for idx in around {
        assert!(w.enemies[idx].hp < 100_000.0, "alvo em volta da queda apanha");
    }
    assert_eq!(w.enemies[behind_start].hp, 100_000.0, "alvo atrás da saída escapa");
    assert_eq!(w.enemies[too_far].hp, 100_000.0, "alvo longe da queda escapa");

    // Não atravessa parede.
    let mut walled = walled_arena(ClassId::Berserker, SwordId::VentoRaso);
    equip_skill(&mut walled, Machadada);
    walled.player.charges = 1;
    walled.player.pos = vec2(138.0, 88.0);
    let wall_x = 160.0;
    let events = tap(&mut walled, SKILL, 50);
    assert!(
        walled.player.pos.x < wall_x,
        "atravessou a parede: {:?}",
        walled.player.pos
    );
    assert!(events.iter().any(|e| matches!(e, Event::Landed { .. })));

    // Não é invulnerável no ar: um golpe interrompe o salto e impede a queda.
    let mut interrupted = with_skill(Machadada);
    striking_skeleton(&mut interrupted, 1.0, 4);
    let events = tap(&mut interrupted, SKILL, 50);
    assert!(
        events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })),
        "golpe no ar deveria ferir o jogador"
    );
    assert!(
        !events.iter().any(|e| matches!(e, Event::Landed { .. })),
        "interrompida no ar, a Machadada não deveria cair"
    );
    assert!(hits(&events).is_empty(), "interrompida, não deveria bater");
}

#[test]
fn lamina_rubra_costs_six_percent_and_never_kills() {
    // Gasta 6% da vida quando a lâmina sai, atravessa a fila e para na parede.
    let mut w = with_skill(LaminaRubra);
    w.player.pos = vec2(40.0, 88.0);
    let max_hp = w.player.max_hp;
    for x in [24.0, 74.0, 124.0] {
        dummy(&mut w, vec2(x, 0.0));
    }
    let first_step = w.step(&SKILL);
    assert!(first_step.contains(&Event::Skill(LaminaRubra)));
    assert_eq!(
        w.player.hp, max_hp,
        "vida só sai quando a lâmina deixa a mão"
    );
    let events = run(&mut w, NONE, 80);
    assert!(
        (w.player.hp - max_hp * 0.94).abs() < 0.01,
        "esperava 94% da vida, ficou {}",
        w.player.hp
    );
    assert_eq!(hits(&events).len(), 3, "deveria atravessar os três alvos");

    // Mais larga e mais lenta que o Risco.
    let mut wide = with_skill(LaminaRubra);
    dummy(&mut wide, vec2(50.0, 14.0));
    assert_eq!(hits(&tap(&mut wide, SKILL, 80)).len(), 1);
    let mut narrow = with_skill(Risco);
    dummy(&mut narrow, vec2(50.0, 14.0));
    assert!(hits(&tap(&mut narrow, SKILL, 80)).is_empty());

    let mut slow = with_skill(LaminaRubra);
    let mut fast = with_skill(Risco);
    let start = slow.player.pos;
    tap(&mut slow, SKILL, 20);
    tap(&mut fast, SKILL, 20);
    let slow_dist = (slow.waves[0].pos - start).length();
    let fast_dist = (fast.waves[0].pos - start).length();
    assert!(
        slow_dist < fast_dist,
        "Lâmina Rubra ({slow_dist}) deveria ser mais lenta que Risco ({fast_dist})"
    );

    // Para na parede e não acerta quem está atrás dela.
    let mut walled = walled_arena(ClassId::Berserker, SwordId::VentoRaso);
    equip_skill(&mut walled, LaminaRubra);
    walled.player.charges = 1;
    walled.player.pos = vec2(128.0, 88.0);
    dummy(&mut walled, vec2(56.0, 0.0));
    assert!(hits(&tap(&mut walled, SKILL, 80)).is_empty());
    assert!(walled.waves.is_empty());

    // Nunca mata, nem a 4 nem a 1 de vida, e não conta como golpe levado.
    for (hp, amulet) in [
        (4.0, None),
        (1.0, Some(Effect::SecondChance)),
        (1.0, Some(Effect::ThickHide)),
    ] {
        let mut w = with_skill(LaminaRubra);
        if let Some(effect) = amulet {
            wear_amulet(&mut w, effect);
        }
        w.player.hp = hp;
        w.player.streak = 5;
        dummy(&mut w, vec2(40.0, 0.0));
        let events = tap(&mut w, SKILL, 80);
        assert!(w.player.alive(), "nunca mata (hp inicial {hp})");
        assert_eq!(w.player.hp, 1.0, "nunca cai abaixo de 1");
        assert_eq!(hits(&events).len(), 1, "a lâmina ainda sai e acerta");
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::PlayerHurt { .. } | Event::Died | Event::Relic { .. })),
            "custo de sangue não conta como golpe levado: {events:?}"
        );
        assert!(w.player.streak >= 5, "não zera a sequência do Ronin");
        if amulet == Some(Effect::SecondChance) {
            // A Segunda Chance continua intacta para um golpe de verdade.
            striking_skeleton(&mut w, 1.0, 1);
            let saved = run(&mut w, NONE, 5);
            assert!(saved.iter().any(|e| matches!(
                e,
                Event::Relic {
                    effect: Effect::SecondChance,
                    ..
                }
            )));
            assert!(w.player.alive());
        }
    }
}

#[test]
fn every_skill_works_with_every_weapon() {
    let game_data = data();
    for sword in SwordId::ALL {
        for skill in SkillId::ALL {
            let mut w = World::arena(game_data.clone(), ClassId::Ronin, sword, 1);
            w.player.facing = Dir8::Right;
            equip_skill(&mut w, skill);
            w.player.charges = 1;
            if skill == Roseira {
                striking_skeleton(&mut w, 1.0, 3);
            } else {
                dummy(&mut w, vec2(16.0, 0.0));
            }
            let events = tap(&mut w, SKILL, 150);
            assert!(
                events.contains(&Event::Skill(skill)),
                "{skill:?} não saiu com {sword:?}"
            );
            assert_eq!(w.player.charges, 0, "{skill:?} com {sword:?}");
            assert!(
                !hits(&events).is_empty(),
                "{skill:?} não acertou com {sword:?}"
            );
            assert_eq!(w.player.charge_hits, 0, "{skill:?} encheu carga com {sword:?}");
        }
    }
}

#[test]
fn machadada_respects_aimed_direction() {
    let mut w = with_skill(Machadada);
    let start = w.player.pos;
    let cast_up = Input {
        mv: vec2(0.0, -1.0),
        ..SKILL
    };
    tap(&mut w, cast_up, 50);
    let moved = w.player.pos - start;
    assert!(moved.y < -40.0 && moved.x.abs() < 1.0, "pulou para {moved:?}");
}
