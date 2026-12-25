mod common;

use common::{
    DODGE_RIGHT, GUARD, LIGHT, NONE, SWAP, all_lands, arena, data, game, inside, run,
    striking_skeleton, tap, use_marker,
};
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::flask::{
    DRINK_SPEED, DRINK_STEPS, FLASK_USES, Flask, FlaskKind, LIFE_FLASK_SHARE, MANA_FLASK_SHARE,
    SIP_STEPS,
};
use laminas_core::gear::Slot;
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::Rarity;
use laminas_core::map::Marker;
use laminas_core::math::vec2;
use laminas_core::player::Action;
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::Event;

const DRINK_LIFE: Input = Input {
    flasks: [true, false],
    ..NONE
};
const DRINK_MANA: Input = Input {
    flasks: [false, true],
    ..NONE
};

#[test]
fn use_is_spent_only_at_the_end_of_the_gulp_and_player_walks_slowly() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = w.player.max_hp * 0.4;
    assert_eq!(w.player.flasks, [Flask::full(); 2]);

    // Mede um passo andando livre para comparar com os 45% durante o gole.
    let walk_right = Input {
        mv: vec2(1.0, 0.0),
        ..NONE
    };
    let start_x = w.player.pos.x;
    w.step(&walk_right);
    let normal_step = w.player.pos.x - start_x;
    assert!(normal_step > 1.0);

    // Começa a beber andando para a direita.
    let start_x = w.player.pos.x;
    let first = w.step(&Input {
        mv: vec2(1.0, 0.0),
        ..DRINK_LIFE
    });
    assert!(first.is_empty());
    assert_eq!(
        w.player.action,
        Action::Drink {
            t: 1,
            kind: FlaskKind::Life
        }
    );
    let drink_step = w.player.pos.x - start_x;
    assert!(
        (drink_step - normal_step * DRINK_SPEED).abs() < 1e-3,
        "passo no gole {drink_step} deveria ser 45% de {normal_step}"
    );
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);

    // Até o penúltimo passo, o uso ainda não foi gasto nem o efeito começou.
    let mid = run(&mut w, walk_right, DRINK_STEPS - 2);
    assert!(mid.is_empty());
    assert_eq!(
        w.player.action,
        Action::Drink {
            t: DRINK_STEPS - 1,
            kind: FlaskKind::Life
        }
    );
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);

    // No último passo, gasta 1 uso, termina o gole e começa o efeito.
    let last = w.step(&walk_right);
    assert!(last.contains(&Event::FlaskDrank(FlaskKind::Life)));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);
    assert_eq!(w.player.flasks[1].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), Some(1.0));
}

#[test]
fn life_and_mana_flasks_restore_exact_shares_over_120_steps() {
    let mut w = arena(SwordId::VentoRaso);
    // Alguém acordado por perto: fora de luta, a mana voltaria depressa.
    common::dummy(&mut w, vec2(100.0, 0.0));
    w.player.hp = w.player.max_hp * 0.2;
    w.player.mana = w.player.max_mana * 0.1;
    let start_hp = w.player.hp;
    let (start_mana, began) = (w.player.mana, w.steps);

    // Bebe vida.
    tap(&mut w, DRINK_LIFE, DRINK_STEPS - 1);
    assert_eq!(w.player.sipping(FlaskKind::Life), Some(1.0));
    assert!((w.player.hp - start_hp).abs() < 1e-4);

    // Na metade do efeito (60 passos), metade da cura já entrou.
    run(&mut w, NONE, SIP_STEPS / 2);
    assert!((w.player.sipping(FlaskKind::Life).unwrap() - 0.5).abs() < 1e-4);
    let expected_half = start_hp + w.player.max_hp * LIFE_FLASK_SHARE * 0.5;
    assert!((w.player.hp - expected_half).abs() < 1e-3);

    // Ao completar os 120 passos, entrou exatamente 35% da vida máxima.
    run(&mut w, NONE, SIP_STEPS / 2);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    let expected_hp = start_hp + w.player.max_hp * LIFE_FLASK_SHARE;
    assert!(
        (w.player.hp - expected_hp).abs() < 1e-3,
        "vida {} != {expected_hp}",
        w.player.hp
    );

    // Bebe mana: 50% da mana máxima em 120 passos.
    let events = tap(&mut w, DRINK_MANA, DRINK_STEPS - 1);
    assert!(events.contains(&Event::FlaskDrank(FlaskKind::Mana)));
    assert_eq!(w.player.flasks[1].uses, FLASK_USES - 1);
    assert_eq!(w.player.sipping(FlaskKind::Mana), Some(1.0));

    run(&mut w, NONE, SIP_STEPS);
    assert_eq!(w.player.sipping(FlaskKind::Mana), None);
    // A mana também volta sozinha enquanto isso.
    let expected_mana =
        start_mana + w.player.max_mana * MANA_FLASK_SHARE + common::regen(w.steps - began);
    assert!(
        (w.player.mana - expected_mana).abs() < 1e-2,
        "mana {} != {expected_mana}",
        w.player.mana
    );

    // Nunca passa do máximo.
    w.player.hp = w.player.max_hp - 5.0;
    tap(&mut w, DRINK_LIFE, DRINK_STEPS - 1);
    run(&mut w, NONE, SIP_STEPS);
    assert_eq!(w.player.hp, w.player.max_hp);
}

#[test]
fn getting_hit_during_gulp_breaks_gulp_without_spending_use() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = w.player.max_hp * 0.8;
    striking_skeleton(&mut w, 1.0, 10);

    let events = tap(&mut w, DRINK_LIFE, 15);
    assert!(events.contains(&Event::DrinkBroken(FlaskKind::Life)));
    assert!(!events.contains(&Event::FlaskDrank(FlaskKind::Life)));
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    w.enemies.clear();
    let after_hit = w.player.hp;
    run(&mut w, NONE, SIP_STEPS);
    assert_eq!(w.player.hp, after_hit, "nenhuma cura depois do gole quebrado");
}

#[test]
fn getting_hit_after_gulp_does_not_cut_the_effect() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = w.player.max_hp * 0.6;
    let before_sip = w.player.hp;

    tap(&mut w, DRINK_LIFE, DRINK_STEPS - 1);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);
    assert_eq!(w.player.sipping(FlaskKind::Life), Some(1.0));

    // Leva um golpe no meio dos 120 passos do efeito.
    run(&mut w, NONE, 20);
    striking_skeleton(&mut w, 1.0, 1);
    let hit_events = run(&mut w, NONE, 5);
    let taken: i32 = hit_events
        .iter()
        .filter_map(|e| match e {
            Event::PlayerHurt { amount } => Some(*amount),
            _ => None,
        })
        .sum();
    assert!(taken > 0, "o golpe precisava acertar");
    assert!(w.player.sipping(FlaskKind::Life).is_some());

    // O resto dos 120 passos completa a cura inteira.
    w.enemies.clear();
    run(&mut w, NONE, SIP_STEPS - 25);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    let expected = before_sip + w.player.max_hp * LIFE_FLASK_SHARE - taken as f32;
    assert!(
        (w.player.hp - expected).abs() < 1.0,
        "vida {} deveria ser ~{expected}",
        w.player.hp
    );
}

#[test]
fn full_bar_empty_flask_or_busy_hands_refuse_without_spending() {
    let mut w = arena(SwordId::VentoRaso);

    // Barra cheia.
    let e = w.step(&DRINK_LIFE);
    assert!(e.contains(&Event::FlaskRefused(FlaskKind::Life)));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);

    let e = w.step(&DRINK_MANA);
    assert!(e.contains(&Event::FlaskRefused(FlaskKind::Mana)));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[1].uses, FLASK_USES);

    // Sem usos.
    w.player.hp = 20.0;
    w.player.mana = 20.0;
    w.player.flasks[0].uses = 0;
    w.player.flasks[1].uses = 0;
    assert!(w.step(&DRINK_LIFE).contains(&Event::FlaskRefused(FlaskKind::Life)));
    assert_eq!(w.player.action, Action::Free);
    assert!(w.step(&DRINK_MANA).contains(&Event::FlaskRefused(FlaskKind::Mana)));
    assert_eq!(w.player.action, Action::Free);

    // Mãos ocupadas (atacando, esquivando, defendendo ou já bebendo).
    w.player.flasks = [Flask::full(); 2];
    w.step(&LIGHT);
    assert!(matches!(w.player.action, Action::Attack(_)));
    let e = w.step(&DRINK_LIFE);
    assert!(e.contains(&Event::FlaskRefused(FlaskKind::Life)));
    assert!(matches!(w.player.action, Action::Attack(_)));
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);

    run(&mut w, NONE, 40);
    w.step(&DODGE_RIGHT);
    assert!(matches!(w.player.action, Action::Dodge { .. }));
    assert!(w.step(&DRINK_LIFE).contains(&Event::FlaskRefused(FlaskKind::Life)));

    run(&mut w, NONE, 40);
    w.step(&GUARD);
    assert!(matches!(w.player.action, Action::Guard { .. }));
    assert!(w.step(&DRINK_MANA).contains(&Event::FlaskRefused(FlaskKind::Mana)));

    run(&mut w, NONE, 40);
    w.step(&DRINK_LIFE);
    assert!(matches!(w.player.action, Action::Drink { .. }));
    assert!(w.step(&DRINK_MANA).contains(&Event::FlaskRefused(FlaskKind::Mana)));
    assert_eq!(w.player.flasks, [Flask::full(); 2]);
}

#[test]
fn enemies_recharge_both_flasks_and_never_exceed_three() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.flasks = [
        Flask {
            uses: 1,
            quarters: 0,
        },
        Flask {
            uses: 0,
            quarters: 0,
        },
    ];

    let kill = |w: &mut laminas_core::world::World, kind: EnemyKind, den: Option<u8>| {
        w.spawn(kind, w.player.pos + vec2(40.0, 0.0));
        let e = w.enemies.last_mut().unwrap();
        e.den = den;
        e.hp = 0.0;
        w.step(&NONE)
    };

    // Quatro comuns devolvem 1 uso aos dois frascos.
    for q in 1..=3 {
        let events = kill(&mut w, EnemyKind::Slime, None);
        assert!(!events.contains(&Event::FlaskFilled(FlaskKind::Life)));
        assert_eq!(w.player.flasks[0], Flask { uses: 1, quarters: q });
        assert_eq!(w.player.flasks[1], Flask { uses: 0, quarters: q });
    }
    let fourth = kill(&mut w, EnemyKind::Wolf, None);
    assert!(fourth.contains(&Event::FlaskFilled(FlaskKind::Life)));
    assert!(fourth.contains(&Event::FlaskFilled(FlaskKind::Mana)));
    assert_eq!(w.player.flasks[0], Flask { uses: 2, quarters: 0 });
    assert_eq!(w.player.flasks[1], Flask { uses: 1, quarters: 0 });

    // Elite (Duelista), guarda de castelo (Warden) e campeão de covil devolvem 1 uso sozinhos.
    let e = kill(&mut w, EnemyKind::Duelist, None);
    assert!(e.contains(&Event::FlaskFilled(FlaskKind::Life)));
    assert!(e.contains(&Event::FlaskFilled(FlaskKind::Mana)));
    assert_eq!(w.player.flasks[0], Flask { uses: 3, quarters: 0 });
    assert_eq!(w.player.flasks[1], Flask { uses: 2, quarters: 0 });

    // Nunca passa de 3 e não guarda quartos quando cheio.
    let e = kill(&mut w, EnemyKind::Warden, None);
    assert!(!e.contains(&Event::FlaskFilled(FlaskKind::Life)));
    assert!(e.contains(&Event::FlaskFilled(FlaskKind::Mana)));
    assert_eq!(w.player.flasks[0], Flask { uses: 3, quarters: 0 });
    assert_eq!(w.player.flasks[1], Flask { uses: 3, quarters: 0 });

    // Campeão com frasco parcial: enche e zera os quartos sobrando.
    w.player.flasks[0] = Flask {
        uses: 2,
        quarters: 3,
    };
    let e = kill(&mut w, EnemyKind::Skeleton, Some(0));
    assert!(e.contains(&Event::FlaskFilled(FlaskKind::Life)));
    assert_eq!(w.player.flasks[0], Flask { uses: 3, quarters: 0 });

    // Inimigos chamados por outro (crias da Ama) não recarregam nada.
    let mut brood_world = arena(SwordId::VentoRaso);
    brood_world.spawn(EnemyKind::Matron, brood_world.player.pos + vec2(90.0, 0.0));
    brood_world.enemies[0].state = EnemyState::Chase;
    for _ in 0..3600 {
        brood_world.player.hp = brood_world.player.max_hp;
        brood_world.step(&NONE);
        if brood_world.enemies.iter().any(|e| e.kind == EnemyKind::Leech) {
            break;
        }
    }
    assert!(
        brood_world.enemies.iter().any(|e| e.kind == EnemyKind::Leech),
        "a Ama precisava chamar ao menos uma cria"
    );
    brood_world.player.flasks = [
        Flask {
            uses: 1,
            quarters: 2,
        },
        Flask {
            uses: 1,
            quarters: 2,
        },
    ];
    for foe in brood_world
        .enemies
        .iter_mut()
        .filter(|e| e.kind == EnemyKind::Leech)
    {
        foe.hp = 0.0;
    }
    let e = brood_world.step(&NONE);
    assert!(!e.contains(&Event::FlaskFilled(FlaskKind::Life)));
    assert_eq!(
        brood_world.player.flasks,
        [
            Flask {
                uses: 1,
                quarters: 2
            },
            Flask {
                uses: 1,
                quarters: 2
            }
        ]
    );

    // Durante uma luta de chefe, nada recarrega.
    let mut boss_world = inside(Place::Forge, ClassId::Ronin, 1);
    boss_world.player.flasks = [
        Flask {
            uses: 1,
            quarters: 0,
        },
        Flask {
            uses: 1,
            quarters: 0,
        },
    ];
    let center = boss_world.map.first(Marker::Arena).unwrap();
    boss_world.player.pos = center;
    boss_world.step(&NONE);
    assert!(boss_world.arena_locked && boss_world.boss.is_some());

    // Um inimigo comum morto dentro da luta de chefe não dá nada.
    boss_world.spawn(EnemyKind::Slime, center + vec2(30.0, 0.0));
    boss_world.enemies.last_mut().unwrap().hp = 0.0;
    boss_world.step(&NONE);
    assert_eq!(
        boss_world.player.flasks,
        [
            Flask {
                uses: 1,
                quarters: 0
            },
            Flask {
                uses: 1,
                quarters: 0
            }
        ]
    );

    // Nem o próprio chefe durante a luta.
    for foe in &mut boss_world.enemies {
        if foe.kind == EnemyKind::Bragar {
            foe.hp = 0.0;
        }
    }
    boss_world.step(&NONE);
    assert_eq!(
        boss_world.player.flasks,
        [
            Flask {
                uses: 1,
                quarters: 0
            },
            Flask {
                uses: 1,
                quarters: 0
            }
        ]
    );
}

#[test]
fn resting_and_waking_up_refill_both_flasks() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.flasks = [
        Flask {
            uses: 0,
            quarters: 2,
        },
        Flask {
            uses: 1,
            quarters: 3,
        },
    ];
    let events = use_marker(&mut w, Marker::Campfire(0));
    assert!(events.contains(&Event::Rested));
    assert_eq!(w.player.flasks, [Flask::full(); 2]);

    // Acordar depois de cair também enche os dois.
    w.player.flasks = [
        Flask {
            uses: 0,
            quarters: 1,
        },
        Flask {
            uses: 0,
            quarters: 0,
        },
    ];
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    run(&mut w, NONE, 160);
    assert!(w.player.alive());
    assert_eq!(w.player.flasks, [Flask::full(); 2]);
}

#[test]
fn save_and_load_keep_uses_and_quarters_and_old_saves_start_full() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.flasks = [
        Flask {
            uses: 1,
            quarters: 3,
        },
        Flask {
            uses: 2,
            quarters: 1,
        },
    ];

    let text = to_text(&w);
    let back = from_text(&text, data(), all_lands()).unwrap();
    assert_eq!(back.player.flasks, w.player.flasks);

    // Um save antigo sem o campo `flasks` abre cheio.
    let old = strip_flasks(&text);
    assert!(old.len() < text.len());
    let back = from_text(&old, data(), all_lands()).unwrap();
    assert_eq!(back.player.flasks, [Flask::full(); 2]);

    // Fechar o jogo caído acorda com os frascos cheios.
    w.player.action = Action::Dead;
    w.player.hp = 0.0;
    let dead_save = to_text(&w);
    let woken = from_text(&dead_save, data(), all_lands()).unwrap();
    assert_eq!(woken.player.flasks, [Flask::full(); 2]);

    // Valores impossíveis são recusados.
    let bad_uses = text.replace("uses: 1,", "uses: 4,");
    assert!(from_text(&bad_uses, data(), all_lands()).is_err());
    let bad_quarters = text.replace("quarters: 3,", "quarters: 4,");
    assert!(from_text(&bad_quarters, data(), all_lands()).is_err());
    let full_with_quarters = text.replacen("uses: 1,", "uses: 3,", 1);
    assert_ne!(full_with_quarters, text);
    assert!(from_text(&full_with_quarters, data(), all_lands()).is_err());
}

fn strip_flasks(text: &str) -> String {
    let start = text.find("    flasks:").expect("campo flasks no save");
    let rest = &text[start..];
    let mut depth = 0_i32;
    let mut end = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    let after = rest[i + 1..].strip_prefix(',').map_or(i + 1, |_| i + 2);
                    end = Some(after);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end.expect("fim da tupla flasks");
    format!("{}{}", &text[..start], &text[start + end..])
}

#[test]
fn traveling_mid_gulp_cancels_the_gulp_without_spending_use() {
    let mut w = game(ClassId::Ronin, 1);
    w.player.hp = w.player.max_hp * 0.5;
    w.step(&DRINK_LIFE);
    assert!(matches!(
        w.player.action,
        Action::Drink {
            kind: FlaskKind::Life,
            ..
        }
    ));

    let mut events = Vec::new();
    w.travel(Place::Forest, &mut events);
    assert!(events.contains(&Event::DrinkBroken(FlaskKind::Life)));
    assert!(events.contains(&Event::Entered(Place::Forest)));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
}

#[test]
fn swapping_weapon_or_gear_mid_gulp_or_sip_never_double_charges_or_fills() {
    // Trocar de arma com Q no meio do gole não interrompe nem cobra duas vezes.
    let mut w = arena(SwordId::VentoRaso);
    w.player.owned.push(SwordId::Agulha);
    w.player.equipped[1] = Some(SwordId::Agulha);
    w.player.hp = w.player.max_hp * 0.4;

    w.step(&DRINK_LIFE);
    w.step(&SWAP);
    assert_eq!(w.player.sword(), Some(SwordId::VentoRaso));
    run(&mut w, NONE, DRINK_STEPS - 2);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);

    // Trocar de espada pelo inventário (equip) no meio do gole cancela sem gastar uso.
    w.player.hp = w.player.max_hp * 0.4;
    w.step(&DRINK_LIFE);
    assert!(matches!(w.player.action, Action::Drink { .. }));
    assert!(w.player.equip(0, SwordId::Agulha));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);

    // Vestir e tirar um elmo de vida no meio do efeito não enche nada extra nem cobra de novo.
    let mut w = arena(SwordId::VentoRaso);
    let helm = w.grant(Item::Wear(Slot::Helm, laminas_core::gear::Family::Forge), Rarity::Epic, false).piece;
    let base_max = w.player.max_hp;
    w.player.hp = base_max * 0.2;
    let start_hp = w.player.hp;

    tap(&mut w, DRINK_LIFE, DRINK_STEPS - 1);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);

    // Veste o elmo no meio do efeito e tira de volta.
    run(&mut w, NONE, 30);
    assert!(w.wear(helm));
    assert!(w.player.max_hp > base_max);
    run(&mut w, NONE, 30);
    assert!(w.take_off(Slot::Helm));
    assert_eq!(w.player.max_hp, base_max);

    run(&mut w, NONE, SIP_STEPS - 60);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    let expected = start_hp + base_max * LIFE_FLASK_SHARE;
    assert!(
        (w.player.hp - expected).abs() < 1e-2,
        "vestir e tirar elmo não pode mudar a cura do gole: {} vs {expected}",
        w.player.hp
    );
    assert_eq!(w.player.flasks[0].uses, FLASK_USES - 1);
}

#[test]
fn same_step_drink_with_hit_death_or_travel() {
    // 1) Beber e apanhar no mesmo passo: perde o gole, não gasta uso.
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = w.player.max_hp * 0.8;
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&DRINK_LIFE);
    assert!(events.contains(&Event::DrinkBroken(FlaskKind::Life)));
    assert!(!events.contains(&Event::FlaskDrank(FlaskKind::Life)));
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);

    // 2) Beber e morrer no mesmo passo (no início do gole).
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = 1.0;
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&DRINK_LIFE);
    assert!(events.contains(&Event::DrinkBroken(FlaskKind::Life)));
    assert!(events.contains(&Event::Died));
    assert_eq!(w.player.action, Action::Dead);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    run(&mut w, NONE, 10);
    assert_eq!(w.player.hp, 0.0);

    // 3) Terminar o gole e morrer no mesmo passo: o efeito é limpo e o morto não cura.
    let mut w = arena(SwordId::VentoRaso);
    w.player.hp = 1.0;
    tap(&mut w, DRINK_LIFE, DRINK_STEPS - 2);
    assert_eq!(
        w.player.action,
        Action::Drink {
            t: DRINK_STEPS - 1,
            kind: FlaskKind::Life
        }
    );
    striking_skeleton(&mut w, 1.0, 1);
    let events = w.step(&NONE);
    assert!(events.contains(&Event::FlaskDrank(FlaskKind::Life)));
    assert!(events.contains(&Event::Died));
    assert_eq!(w.player.action, Action::Dead);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
    run(&mut w, NONE, 10);
    assert_eq!(w.player.hp, 0.0);

    // 4) Beber e atravessar uma porta no mesmo passo: cancela o gole sem gastar uso.
    let mut w = game(ClassId::Ronin, 1);
    w.player.hp = w.player.max_hp * 0.5;
    let exit = w.map.first(Marker::Exit(Place::Forest)).unwrap();
    w.player.pos = exit;
    let events = w.step(&DRINK_LIFE);
    assert!(events.contains(&Event::DrinkBroken(FlaskKind::Life)));
    assert!(events.contains(&Event::Entered(Place::Forest)));
    assert_eq!(w.player.action, Action::Free);
    assert_eq!(w.player.flasks[0].uses, FLASK_USES);
    assert_eq!(w.player.sipping(FlaskKind::Life), None);
}

#[test]
fn a_bar_that_fills_during_the_gulp_costs_no_use() {
    for (drink, i) in [(DRINK_LIFE, 0), (DRINK_MANA, 1)] {
        let mut w = arena(SwordId::VentoRaso);
        (w.player.hp, w.player.mana) = (10.0, 10.0);
        w.step(&drink);
        // Um inimigo caiu sangrando, e subir de nível encheu tudo.
        w.player.gain_xp(100_000);
        run(&mut w, NONE, DRINK_STEPS);
        assert_eq!(w.player.flasks[i].uses, FLASK_USES);
        assert_eq!(w.player.action, Action::Free);
    }
}

#[test]
fn both_flasks_at_once_drink_the_one_that_is_needed() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.mana = 10.0;
    w.step(&Input {
        flasks: [true, true],
        ..NONE
    });
    assert!(matches!(
        w.player.action,
        Action::Drink {
            kind: FlaskKind::Mana,
            ..
        }
    ));
}
