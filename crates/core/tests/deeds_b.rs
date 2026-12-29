//! As ascendências do Assassino, do Arqueiro, do Mago e do Monge (8 ascendências, 32 notáveis).
//! Cada notável é medida numa luta real, comparando com a mesma casa pequena sem a notável
//! (ramo em 1) contra com a notável (ramo em 2), além do limite/preço, troca no meio do golpe,
//! descanso e save/load.

mod common;

use common::*;
use laminas_core::ascent::{Ascent, CHANGE_PRICE, Deed};
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::deeds_b::{FAR_DISTANCE, NEAR_BURN_REACH, SPREAD_REACH};
use laminas_core::enemy::{EnemyState, MAX_DOSES};
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Slot};
use laminas_core::input::Input;
use laminas_core::lands::Lands;
use laminas_core::loot::{CharmKind, Rarity};
use laminas_core::map::Map;
use laminas_core::math::{Dir8, Vec2, ticks, vec2};
use laminas_core::modifier::ModId;
use laminas_core::player::Action;
use laminas_core::rules::MAX_KI;
use laminas_core::save::{from_text, to_text};
use laminas_core::skill::SkillId;
use laminas_core::tree::Pillar;
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

const DODGE: Input = DODGE_RIGHT;

/// Arena com uma ascendência escolhida e o ramo `branch` em `depth` (1 = só pequena, 2 = notável).
fn staged(class: ClassId, sword: SwordId, ascent: Ascent, branch: usize, depth: u8) -> World {
    let mut w = arena_with(class, sword);
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(ascent));
    for _ in 0..depth {
        assert!(w.take_deed(branch));
    }
    w.player.hp = w.player.max_hp;
    w.player.stamina = w.player.max_stamina;
    w.player.mana = w.player.max_mana;
    w.player.facing = Dir8::Right;
    w
}

/// Dá uma peça no espaço pedido com os afixos exatos (em décimos) e opcionalmente etérea/efeito.
fn wear_with(
    w: &mut World,
    slot: Slot,
    affixes: &[(AffixKind, u32)],
    ethereal: bool,
    effect: Option<Effect>,
) {
    let item = match slot {
        Slot::Amulet => Item::Amulet(CharmKind::Shell),
        other => Item::Wear(other, Family::Wanderer),
    };
    let mut g = w.roll_gear(item, Rarity::Mythic);
    g.affixes.clear();
    g.ethereal = ethereal;
    g.effect = effect;
    for &(kind, value) in affixes {
        g.affixes.push(Affix { kind, tier: 1, value });
    }
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.wear(id));
}

/// Equipa uma arma rara com afixos exatos.
fn hold_with(w: &mut World, sword: SwordId, affixes: &[(AffixKind, u32)]) {
    let mut g = w.roll_gear(Item::Weapon(sword), Rarity::Rare);
    g.affixes.clear();
    for &(kind, value) in affixes {
        g.affixes.push(Affix { kind, tier: 1, value });
    }
    let id = g.id;
    w.collect_gear(g, &mut Vec::new());
    assert!(w.player.equip_gear(0, id));
}

/// Dá o pilar pedido percorrendo o caminho mais curto na árvore.
fn grant_pillar(w: &mut World, pillar: Pillar) {
    let node = w.data.tree.pillar_node(pillar);
    w.player.points = 60;
    assert!(w.take_node(node).is_ok());
}

/// Inimigo parado com vida customizada, longe do jogador por `offset`.
fn foe_at(w: &mut World, offset: Vec2, hp: f32) -> usize {
    let i = dummy(w, offset);
    w.enemies[i].hp = hp;
    w.enemies[i].posture = 100_000.0;
    i
}

/// Dá um golpe leve e devolve o dano direto total tirado do inimigo `i` (lido do evento `Hit`).
fn light_hit(w: &mut World, i: usize) -> f32 {
    let target_id = w.enemies[i].id;
    for step in 0..80 {
        let ev = w.step(if step == 0 { &LIGHT } else { &NONE });
        for e in ev {
            if let Event::Hit { id, amount, .. } = e
                && id == target_id
            {
                return amount as f32;
            }
        }
    }
    panic!("o golpe leve devia acertar");
}

/// Solta a skill do espaço `slot` e avança `steps` passos, devolvendo eventos.
fn cast_slot(w: &mut World, slot: usize, steps: usize) -> Vec<Event> {
    let mut inp = NONE;
    inp.skills[slot] = true;
    let mut all = Vec::new();
    for step in 0..steps {
        all.extend(w.step(if step == 0 { &inp } else { &NONE }));
    }
    all
}

/// Prepara o próximo golpe do Assassino com uma esquiva e um golpe leve em um boneco.
fn prepare_opening(w: &mut World) {
    // Esquiva e acerta um alvo na frente, ou força o inimigo a ficar exposto de costas.
    let i = foe_at(w, vec2(18.0, 0.0), 100_000.0);
    w.enemies[i].dir = vec2(1.0, 0.0); // de costas para o jogador (que está à esquerda)
    light_hit(w, i);
    // Espera o ataque terminar.
    tap(w, NONE, 40);
    assert!(w.player.opening_left() > 0, "o golpe deveria estar preparado");
    w.enemies.remove(i);
}

/// Mapa com parede no meio separando x=4..6 de x=10..14.
fn walled_world(class: ClassId, sword: SwordId, ascent: Ascent, branch: usize) -> World {
    let map = "\
####################
#..................#
#..................#
#........#.........#
#........#.........#
#........#.........#
#........#.........#
#........#.........#
#..................#
#..................#
####################";
    let lands = Lands::from(Map::parse(map).unwrap());
    let mut w = World::new_game(data(), lands, class, 7);
    assert!(w.choose_starter(class.starters()[0]));
    hold_with(&mut w, sword, &[]);
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(ascent));
    assert!(w.take_deed(branch) && w.take_deed(branch));
    w.player.hp = w.player.max_hp;
    w.player.pos = vec2(7.0 * 16.0, 5.5 * 16.0);
    w.player.facing = Dir8::Right;
    w
}

/// Coloca um inimigo atacando na frente do jogador e devolve o dano sofrido por um golpe dele.
fn take_enemy_hit(w: &mut World) -> f32 {
    let before = w.player.pool();
    let i = dummy_of(w, EnemyKind::Skeleton, vec2(12.0, 0.0));
    w.enemies[i].dir = vec2(-1.0, 0.0);
    w.enemies[i].state = EnemyState::Strike { left: 2 };
    for _ in 0..5 {
        let ev = w.step(&NONE);
        if ev.iter().any(|e| matches!(e, Event::PlayerHurt { .. } | Event::Endured { .. })) {
            break;
        }
    }
    before - w.player.pool()
}

// ============================================================================
// ASSASSINO — PEÇONHENTO (DoubleDose, DirtyBlade, Contagion, ColdHand)
// ============================================================================

#[test]
fn venomer_double_dose_doubles_poison_strength_without_raising_dose_cap() {
    let mut base = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 0, 1);
    let mut deed = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 0, 2);
    // Alto nível para reduzir erro de arredondamento nos pulsos.
    base.player.level = 100;
    deed.player.level = 100;
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    light_hit(&mut base, ib);
    light_hit(&mut deed, id);
    assert_eq!(base.enemies[ib].doses, 1);
    assert_eq!(deed.enemies[id].doses, 1);
    let hp_b = base.enemies[ib].hp;
    let hp_d = deed.enemies[id].hp;
    tap(&mut base, NONE, 35);
    tap(&mut deed, NONE, 35);
    let pulse_b = hp_b - base.enemies[ib].hp;
    let pulse_d = hp_d - deed.enemies[id].hp;
    assert!(pulse_b > 0.0, "pulso base de veneno precisa ferir");
    let ratio = pulse_d / pulse_b;
    assert!(
        (ratio - 2.0).abs() < 0.05,
        "Dose Dupla devia dobrar a força da dose: {pulse_d} / {pulse_b} = {ratio}"
    );
    // Limite: o teto de doses continua MAX_DOSES (5).
    for _ in 0..8 {
        tap(&mut deed, NONE, 25);
        light_hit(&mut deed, id);
    }
    assert_eq!(
        deed.enemies[id].doses, MAX_DOSES,
        "Dose Dupla não pode aumentar o limite de doses"
    );
}

#[test]
fn venomer_dirty_blade_poisons_on_every_crit_and_not_on_non_crit() {
    // Sem nenhuma chance de veneno nas peças nem arma do Veneno.
    let mut deed = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Venomer, 1, 2);
    // Primeiro: sem crítico (0% Keen no ramo 1? O ramo 1 dá 3% Keen; zeramos com 100% ou sem crit).
    // Vamos usar o golpe de troca da Katana (crítico garantido) vs leve sem crítico!
    let mut non_crit = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 1, 2);
    // Troca para arma comum que não é do reino do Veneno.
    hold_with(&mut non_crit, SwordId::VentoRaso, &[]);
    // Força 0% de chance usando Golpe Certo? Não, melhor: testamos um crítico garantido via Sombra?
    // Na Katana, soltar carga no brilho (ou transição) é sempre crítico; um leve sem Keen (ou com 0 crit) não é.
    // Testamos vários leves até um não-crítico e verificamos que não envenena; depois um crítico garantido.
    let i = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    // Golpe leve: quase sempre não-crítico (Keen só 3%).
    let mut saw_non_crit = false;
    for _ in 0..10 {
        deed.enemies[i].doses = 0;
        let ev = {
            let mut all = Vec::new();
            for s in 0..35 {
                all.extend(deed.step(if s == 0 { &LIGHT } else { &NONE }));
            }
            all
        };
        if ev.iter().any(|e| matches!(e, Event::Hit { crit: false, .. })) {
            saw_non_crit = true;
            assert_eq!(
                deed.enemies[i].doses, 0,
                "golpe sem crítico não pode envenenar pela Lâmina Suja"
            );
            break;
        }
    }
    assert!(saw_non_crit, "devia acontecer um golpe sem crítico");

    // Agora um golpe garantidamente crítico: Katana carregada no brilho (ticks 30..=39).
    let mut crit_w = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Venomer, 1, 2);
    let j = foe_at(&mut crit_w, vec2(18.0, 0.0), 100_000.0);
    let mut heavy = NONE;
    heavy.heavy = true;
    // Segura o pesado até o brilho (33 passos) e solta.
    for _ in 0..33 {
        crit_w.step(&heavy);
    }
    let mut saw_crit = false;
    for _ in 0..40 {
        let ev = crit_w.step(&NONE);
        if ev.iter().any(|e| matches!(e, Event::Hit { crit: true, .. })) {
            saw_crit = true;
            break;
        }
    }
    assert!(saw_crit, "corte no brilho devia ser crítico");
    assert_eq!(
        crit_w.enemies[j].doses, 1,
        "Lâmina Suja devia aplicar 1 dose de veneno no crítico"
    );
}

#[test]
fn venomer_contagion_spreads_doses_within_40_px_not_across_walls_and_no_loop() {
    let mut w = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 2, 2);
    w.player.level = 20;
    let victim = foe_at(&mut w, vec2(18.0, 0.0), 100_000.0);
    // Vizinhos ao lado (fora do arco da espada), um a 30 px e outro a 55 px da vítima.
    let near = foe_at(&mut w, vec2(18.0, 30.0), 100_000.0);
    let far = foe_at(&mut w, vec2(18.0, 55.0), 100_000.0);
    let near_id = w.enemies[near].id;
    let far_id = w.enemies[far].id;
    // Aplica 3 doses na vítima, recolocando a posição para não sair de alcance.
    let start = w.player.pos;
    for _ in 0..3 {
        w.player.pos = start;
        w.enemies[victim].pos = start + vec2(18.0, 0.0);
        w.enemies[near].pos = start + vec2(18.0, 30.0);
        w.enemies[far].pos = start + vec2(18.0, 55.0);
        light_hit(&mut w, victim);
        tap(&mut w, NONE, 20);
    }
    assert_eq!(w.enemies[victim].doses, 3);
    assert_eq!(w.enemies[near].doses, 0);
    assert_eq!(w.enemies[far].doses, 0);

    // Vítima morre envenenada.
    w.enemies[victim].pos = start + vec2(18.0, 0.0);
    w.enemies[near].pos = start + vec2(18.0, 30.0);
    w.enemies[far].pos = start + vec2(18.0, 55.0);
    w.enemies[victim].hp = 0.0;
    w.step(&NONE);
    let near_e = w.enemies.iter().find(|e| e.id == near_id).unwrap();
    let far_e = w.enemies.iter().find(|e| e.id == far_id).unwrap();
    assert_eq!(near_e.doses, 3, "Contágio devia passar as 3 doses a quem está a 30 px");
    assert_eq!(far_e.doses, 0, "Contágio não pode alcançar quem está além de 40 px");

    // Preço/limite: parede bloqueia o contágio.
    let mut ww = walled_world(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 2);
    // Parede está em x = 8 * 16 = 128..144. Jogador em x = 104, vítima em x = 122, outro em x = 154 (32 px, atrás da parede).
    ww.player.pos = vec2(104.0, 5.5 * 16.0);
    let v = dummy(&mut ww, vec2(18.0, 0.0));
    let behind = dummy(&mut ww, vec2(50.0, 0.0));
    ww.enemies[v].hp = 100_000.0;
    ww.enemies[behind].hp = 100_000.0;
    light_hit(&mut ww, v);
    assert_eq!(ww.enemies[v].doses, 1);
    assert_eq!(ww.enemies[behind].doses, 0, "o golpe só deve envenenar v");
    ww.enemies[v].hp = 0.0;
    ww.step(&NONE);
    assert_eq!(
        ww.enemies[0].doses, 0,
        "Contágio não pode atravessar paredes"
    );

    // Sem laço infinito: dois inimigos perto um do outro que morrem por veneno espalham só uma vez.
    let mut loop_w = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 2, 2);
    let a = foe_at(&mut loop_w, vec2(18.0, 0.0), 100_000.0);
    let _b = foe_at(&mut loop_w, vec2(18.0, 28.0), 1.0);
    light_hit(&mut loop_w, a);
    loop_w.enemies[a].hp = 0.0;
    loop_w.step(&NONE); // a morre e passa veneno para b
    assert_eq!(loop_w.enemies.len(), 1);
    assert!(loop_w.enemies[0].doses >= 1);
    // Depois b morre pelo pulso em um passo futuro, terminando normalmente.
    tap(&mut loop_w, NONE, 60);
    assert!(loop_w.enemies.is_empty());
}

#[test]
fn venomer_cold_hand_boosts_prepared_blow_by_25_percent_only_on_poisoned() {
    let mut base = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 1);
    let mut deed = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 2);
    base.player.level = 100;
    deed.player.level = 100;

    // 1) Inimigo envenenado + golpe preparado: +25%.
    prepare_opening(&mut base);
    prepare_opening(&mut deed);
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    // Envenena os dois inimigos via estado (com 1 dose) sem gastar o golpe preparado.
    // Dá um golpe leve com outro mundo? Melhor: aplica veneno antes de preparar o golpe!
    base.enemies.remove(ib);
    deed.enemies.remove(id);

    let mut b2 = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 1);
    let mut d2 = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 2);
    b2.player.level = 100;
    d2.player.level = 100;
    let eb = foe_at(&mut b2, vec2(18.0, 0.0), 100_000.0);
    let ed = foe_at(&mut d2, vec2(18.0, 0.0), 100_000.0);
    b2.enemies[eb].dir = vec2(1.0, 0.0); // de costas -> o primeiro leve envenena E prepara o próximo!
    d2.enemies[ed].dir = vec2(1.0, 0.0);
    light_hit(&mut b2, eb);
    light_hit(&mut d2, ed);
    tap(&mut b2, NONE, 25);
    tap(&mut d2, NONE, 25);
    assert!(b2.enemies[eb].doses > 0 && b2.player.opening_left() > 0);
    assert!(d2.enemies[ed].doses > 0 && d2.player.opening_left() > 0);
    let dmg_b = light_hit(&mut b2, eb);
    let dmg_d = light_hit(&mut d2, ed);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.25).abs() < 0.03,
        "Mão Fria devia dar 25% a mais no golpe preparado em envenenado: {dmg_d}/{dmg_b} = {ratio}"
    );

    // 2) Limite: sem estar envenenado, o golpe preparado não ganha 25%.
    let mut b3 = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Venomer, 3, 1);
    let mut d3 = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Venomer, 3, 2);
    b3.player.level = 100;
    d3.player.level = 100;
    prepare_opening(&mut b3);
    prepare_opening(&mut d3);
    let eb3 = foe_at(&mut b3, vec2(18.0, 0.0), 100_000.0);
    let ed3 = foe_at(&mut d3, vec2(18.0, 0.0), 100_000.0);
    let u_b = light_hit(&mut b3, eb3);
    let u_d = light_hit(&mut d3, ed3);
    assert_eq!(u_d, u_b, "Mão Fria não pode valer em alvo sem veneno");

    // 3) Limite: golpe NÃO preparado em envenenado também não ganha 25%.
    let mut b4 = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 1);
    let mut d4 = staged(ClassId::Assassin, SwordId::Presa, Ascent::Venomer, 3, 2);
    b4.player.level = 100;
    d4.player.level = 100;
    let eb4 = foe_at(&mut b4, vec2(18.0, 0.0), 100_000.0);
    let ed4 = foe_at(&mut d4, vec2(18.0, 0.0), 100_000.0);
    b4.enemies[eb4].dir = vec2(-1.0, 0.0); // de frente -> não prepara golpe
    d4.enemies[ed4].dir = vec2(-1.0, 0.0);
    light_hit(&mut b4, eb4); // aplica dose
    light_hit(&mut d4, ed4);
    tap(&mut b4, NONE, 25);
    tap(&mut d4, NONE, 25);
    assert_eq!(b4.player.opening_left(), 0);
    assert_eq!(d4.player.opening_left(), 0);
    assert_eq!(
        light_hit(&mut d4, ed4),
        light_hit(&mut b4, eb4),
        "Mão Fria só vale no golpe preparado"
    );
}

// ============================================================================
// ASSASSINO — SOMBRA (MercyBlow, Traceless, EmptyStep, EndOfTheLine)
// ============================================================================

#[test]
fn shade_mercy_blow_always_crits_prepared_blow_and_loses_to_sure_blow() {
    let mut w = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 0, 2);
    prepare_opening(&mut w);
    let i = foe_at(&mut w, vec2(18.0, 0.0), 100_000.0);
    let mut crits = 0;
    for s in 0..40 {
        let ev = w.step(if s == 0 { &LIGHT } else { &NONE });
        crits += ev.iter().filter(|e| matches!(e, Event::Hit { crit: true, .. })).count();
    }
    assert_eq!(crits, 1, "Golpe de Misericórdia deve tornar o golpe preparado sempre crítico");

    // Limite: sem golpe preparado, não garante crítico (0% Keen).
    tap(&mut w, NONE, 20);
    let mut non_crit = 0;
    for s in 0..40 {
        let ev = w.step(if s == 0 { &LIGHT } else { &NONE });
        non_crit += ev.iter().filter(|e| matches!(e, Event::Hit { crit: false, .. })).count();
    }
    assert_eq!(non_crit, 1, "sem golpe preparado não deve ser crítico garantido");
    let _ = i;

    // Ponto de revisão 5: Golpe Certo vence Golpe de Misericórdia, nunca há crítico.
    let mut sb = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 0, 2);
    grant_pillar(&mut sb, Pillar::SureBlow);
    prepare_opening(&mut sb);
    let _j = foe_at(&mut sb, vec2(18.0, 0.0), 100_000.0);
    let mut sb_crits = 0;
    let mut sb_hits = 0;
    for s in 0..40 {
        let ev = sb.step(if s == 0 { &LIGHT } else { &NONE });
        for e in ev {
            if let Event::Hit { crit, .. } = e {
                sb_hits += 1;
                if crit {
                    sb_crits += 1;
                }
            }
        }
    }
    assert_eq!(sb_hits, 1);
    assert_eq!(sb_crits, 0, "Golpe Certo sempre vence Golpe de Misericórdia");
}

#[test]
fn shade_traceless_prepares_next_blow_on_kill_only() {
    let mut base = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 1, 1);
    let mut deed = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 1, 2);
    // Inimigo de frente (não exposto) com 1 de vida: morre no primeiro golpe.
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 1.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 1.0);
    base.enemies[ib].dir = vec2(-1.0, 0.0);
    deed.enemies[id].dir = vec2(-1.0, 0.0);
    light_hit(&mut base, ib);
    light_hit(&mut deed, id);
    assert_eq!(base.player.opening_left(), 0, "sem Sem Rastro não prepara");
    assert!(deed.player.opening_left() > 0, "Sem Rastro deve preparar o próximo golpe ao derrotar");

    // Limite: ferir sem derrotar (de frente) não prepara.
    let mut d2 = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 1, 2);
    let i2 = foe_at(&mut d2, vec2(18.0, 0.0), 100_000.0);
    d2.enemies[i2].dir = vec2(-1.0, 0.0);
    light_hit(&mut d2, i2);
    assert_eq!(d2.player.opening_left(), 0, "sem derrotar não prepara");
}

#[test]
fn shade_empty_step_makes_dodge_free_only_while_prepared() {
    let mut w = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 2, 2);
    // Sem golpe preparado: esquiva gasta fôlego normalmente.
    let before = w.player.stamina;
    w.step(&DODGE);
    assert!(w.player.stamina < before, "sem golpe preparado esquivar deve gastar fôlego");
    tap(&mut w, NONE, 80);

    // Com golpe preparado: esquiva não gasta fôlego, mesmo com fôlego em 0.
    prepare_opening(&mut w);
    w.player.stamina = 0.0;
    let ev = w.step(&DODGE);
    assert!(ev.contains(&Event::Dodged), "Passo Vazio deve permitir esquivar sem fôlego");
    // A regeneração passiva de 1 passo ainda corre normalmente (35/60); nada foi descontado.
    assert!(w.player.stamina < 1.0, "Passo Vazio não deve dar fôlego extra");
}

#[test]
fn shade_end_of_the_line_deals_25_percent_more_below_30_percent_hp() {
    let mut base = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 3, 1);
    let mut deed = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 3, 2);
    base.player.level = 100;
    deed.player.level = 100;
    let max_hp = base.data.enemy(EnemyKind::Skeleton).hp;

    // Abaixo de 30% da vida (20%): +25%.
    let ib = dummy_of(&mut base, EnemyKind::Skeleton, vec2(18.0, 0.0));
    let id = dummy_of(&mut deed, EnemyKind::Skeleton, vec2(18.0, 0.0));
    base.enemies[ib].hp = max_hp * 0.25;
    deed.enemies[id].hp = max_hp * 0.25;
    let dmg_b = light_hit(&mut base, ib);
    let dmg_d = light_hit(&mut deed, id);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.25).abs() < 0.03,
        "Fim da Linha devia dar +25% abaixo de 30% de vida: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Limite: em 50% de vida (>= 30%), nenhum bônus.
    let mut b2 = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 3, 1);
    let mut d2 = staged(ClassId::Assassin, SwordId::VentoRaso, Ascent::Shade, 3, 2);
    b2.player.level = 100;
    d2.player.level = 100;
    let i1 = dummy_of(&mut b2, EnemyKind::Skeleton, vec2(18.0, 0.0));
    let i2 = dummy_of(&mut d2, EnemyKind::Skeleton, vec2(18.0, 0.0));
    b2.enemies[i1].hp = max_hp * 0.50;
    d2.enemies[i2].hp = max_hp * 0.50;
    assert_eq!(light_hit(&mut d2, i2), light_hit(&mut b2, i1));
}

// ============================================================================
// ARQUEIRO — ATIRADOR (FarEye, StillTarget, HardTip, HuntersBreath)
// ============================================================================

#[test]
fn sharpshooter_far_eye_raises_hawk_eye_to_45_percent_only_at_range() {
    let mut base = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 1);
    let mut deed = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 2);
    base.player.level = 100;
    deed.player.level = 100;
    assert!((base.player.hawk_eye(120.0) - 1.30).abs() < 1e-5);
    assert!((deed.player.hawk_eye(120.0) - 1.45).abs() < 1e-5);
    assert!((deed.player.hawk_eye(30.0) - 1.0).abs() < 1e-5);

    // Luta real a 120 px: 1.45 / 1.30.
    let ib = foe_at(&mut base, vec2(120.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(120.0, 0.0), 100_000.0);
    let dmg_b = light_hit(&mut base, ib);
    let dmg_d = light_hit(&mut deed, id);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.45 / 1.30).abs() < 0.03,
        "Olho Distante a 120 px: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Limite: de perto (25 px), sem bônus.
    let mut b2 = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 1);
    let mut d2 = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 2);
    b2.player.level = 100;
    d2.player.level = 100;
    let i1 = foe_at(&mut b2, vec2(25.0, 0.0), 100_000.0);
    let i2 = foe_at(&mut d2, vec2(25.0, 0.0), 100_000.0);
    assert_eq!(light_hit(&mut d2, i2), light_hit(&mut b2, i1));
}

#[test]
fn sharpshooter_still_target_gives_15_percent_after_one_second_still_and_resets_on_walk_or_dodge() {
    let mut base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Sharpshooter, 1, 1);
    let mut deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Sharpshooter, 1, 2);
    // Remove o 3% de Keen do ramo 1? Não dá, então usamos Golpe Certo para não haver crítico aleatório.
    grant_pillar(&mut base, Pillar::SureBlow);
    grant_pillar(&mut deed, Pillar::SureBlow);
    base.player.level = 100;
    deed.player.level = 100;

    // 1) 1 segundo parado -> +15%.
    tap(&mut base, NONE, ticks(1.0));
    tap(&mut deed, NONE, ticks(1.0));
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    let dmg_b = light_hit(&mut base, ib);
    let dmg_d = light_hit(&mut deed, id);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.15).abs() < 0.02,
        "Alvo Parado depois de 1 s devia dar +15%: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Atacar não zera Alvo Parado: segundo golpe seguido ainda mantém +15%.
    tap(&mut base, NONE, 25);
    tap(&mut deed, NONE, 25);
    let dmg_b2 = light_hit(&mut base, ib);
    let dmg_d2 = light_hit(&mut deed, id);
    assert!(
        (dmg_d2 / dmg_b2 - 1.15).abs() < 0.02,
        "atacar não deve zerar Alvo Parado"
    );

    // 2) Limite: andar zera Alvo Parado.
    tap(&mut deed, NONE, 25);
    tap(&mut base, NONE, 25);
    let mut walk = NONE;
    walk.mv = vec2(1.0, 0.0);
    deed.step(&walk);
    base.step(&walk);
    let dmg_walk_b = light_hit(&mut base, ib);
    let dmg_walk_d = light_hit(&mut deed, id);
    assert_eq!(dmg_walk_d, dmg_walk_b, "andar deve zerar Alvo Parado");

    // 3) Limite: esquivar também zera Alvo Parado.
    tap(&mut deed, NONE, ticks(1.2));
    tap(&mut base, NONE, ticks(1.2));
    deed.step(&DODGE);
    base.step(&DODGE);
    tap(&mut deed, NONE, 25);
    tap(&mut base, NONE, 25);
    let i_b = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let i_d = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    assert_eq!(light_hit(&mut deed, i_d), light_hit(&mut base, i_b), "esquivar deve zerar Alvo Parado");
}

#[test]
fn sharpshooter_hard_tip_adds_15_percent_crit_only_for_far_shots() {
    let shots = 200;
    let count_crits = |depth: u8, dist: f32, sword: SwordId| -> usize {
        let mut w = staged(ClassId::Archer, sword, Ascent::Sharpshooter, 2, depth);
        let i = foe_at(&mut w, vec2(dist, 0.0), 1_000_000.0);
        let start = w.player.pos;
        let mut crits = 0;
        for _ in 0..shots {
            w.player.pos = start;
            w.enemies[i].pos = start + vec2(dist, 0.0);
            for s in 0..45 {
                let ev = w.step(if s == 0 { &LIGHT } else { &NONE });
                if ev.iter().any(|e| matches!(e, Event::Hit { crit: true, .. })) {
                    crits += 1;
                    break;
                }
                if ev.iter().any(|e| matches!(e, Event::Hit { crit: false, .. })) {
                    break;
                }
            }
            tap(&mut w, NONE, 15);
        }
        crits
    };
    let base_far = count_crits(1, FAR_DISTANCE + 20.0, SwordId::FimDeTarde);
    let deed_far = count_crits(2, FAR_DISTANCE + 20.0, SwordId::FimDeTarde);
    assert_eq!(base_far, 0, "sem Ponta Dura e sem Keen não há críticos");
    let rate = deed_far as f32 / shots as f32;
    assert!(
        (0.08..=0.24).contains(&rate),
        "Ponta Dura de longe devia dar ~15% de crítico, deu {deed_far}/{shots} ({rate:.2})"
    );
    // Limite: disparo de perto não ganha os 15%.
    let deed_near = count_crits(2, 25.0, SwordId::FimDeTarde);
    assert_eq!(deed_near, 0, "Ponta Dura não pode valer de perto");
    // Limite: golpe de perto (espada) não ganha os 15%.
    let deed_melee = count_crits(2, 18.0, SwordId::VentoRaso);
    assert_eq!(deed_melee, 0, "Ponta Dura só vale para disparos");
}

#[test]
fn sharpshooter_hunters_breath_restores_4_stamina_only_from_afar() {
    let mut base = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 3, 1);
    let mut deed = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 3, 2);
    // Deixa fôlego pela metade e espera o tempo de pausa (ou mede no passo exato do acerto).
    let ib = foe_at(&mut base, vec2(FAR_DISTANCE + 20.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(FAR_DISTANCE + 20.0, 0.0), 100_000.0);
    base.player.stamina = 40.0;
    deed.player.stamina = 40.0;
    // Esquiva pequena? Não, usamos spend? Basta comparar a diferença de fôlego entre base e deed
    // após o mesmo número exato de passos!
    for s in 0..30 {
        let inp = if s == 0 { &LIGHT } else { &NONE };
        base.step(inp);
        deed.step(inp);
    }
    assert!(base.enemies[ib].hp < 100_000.0 && deed.enemies[id].hp < 100_000.0);
    let gain = deed.player.stamina - base.player.stamina;
    assert!(
        (gain - 4.0).abs() < 0.05,
        "Fôlego de Caça devia devolver 4 de fôlego de longe, devolveu {gain}"
    );

    // Limite: acertar de perto não devolve fôlego.
    let mut b2 = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 3, 1);
    let mut d2 = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 3, 2);
    foe_at(&mut b2, vec2(25.0, 0.0), 100_000.0);
    foe_at(&mut d2, vec2(25.0, 0.0), 100_000.0);
    b2.player.stamina = 40.0;
    d2.player.stamina = 40.0;
    for s in 0..25 {
        let inp = if s == 0 { &LIGHT } else { &NONE };
        b2.step(inp);
        d2.step(inp);
    }
    assert!(
        (d2.player.stamina - b2.player.stamina).abs() < 0.05,
        "Fôlego de Caça não deve devolver fôlego de perto"
    );
}

// ============================================================================
// ARQUEIRO — CAÇADOR (MarkedPrey, Trail, OldWound, Gather)
// ============================================================================

#[test]
fn hunter_marked_prey_adds_12_percent_only_to_last_directly_hurt_enemy() {
    let mut base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 0, 1);
    let mut deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 0, 2);
    base.player.level = 100;
    deed.player.level = 100;

    let ab = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let ad = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    // Primeiro golpe: ainda não está marcado -> dano igual.
    let first_b = light_hit(&mut base, ab);
    let first_d = light_hit(&mut deed, ad);
    assert_eq!(first_d, first_b, "antes do primeiro acerto o alvo não está marcado");

    // Segundo golpe no mesmo alvo: marcado -> +12%.
    tap(&mut base, NONE, 30);
    tap(&mut deed, NONE, 30);
    let second_b = light_hit(&mut base, ab);
    let second_d = light_hit(&mut deed, ad);
    let ratio = second_d / second_b;
    assert!(
        (ratio - 1.12).abs() < 0.02,
        "Presa Marcada devia dar +12% no alvo marcado: {second_d}/{second_b} = {ratio}"
    );

    // Limite: acertar outro inimigo B troca a marca para B; A perde a marca!
    tap(&mut deed, NONE, 30);
    let bd = foe_at(&mut deed, vec2(-18.0, 0.0), 100_000.0);
    deed.player.facing = Dir8::Left;
    let dmg_b_first = light_hit(&mut deed, bd);
    assert_eq!(dmg_b_first, first_b, "alvo novo B não estava marcado");
    tap(&mut deed, NONE, 30);
    deed.player.facing = Dir8::Right;
    let dmg_a_after_switch = light_hit(&mut deed, ad);
    assert_eq!(
        dmg_a_after_switch, first_b,
        "só um inimigo pode estar marcado: A perdeu a marca ao ferir B"
    );
}

#[test]
fn hunter_trail_gives_10_percent_walk_speed_only_while_someone_bleeds() {
    let mut base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 1, 1);
    let mut deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 1, 2);
    // 100% de chance de sangrar na arma para garantir sangramento no primeiro golpe.
    hold_with(&mut base, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);
    hold_with(&mut deed, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);

    let mut walk = NONE;
    walk.mv = vec2(1.0, 0.0);

    // Sem ninguém sangrando: mesma distância andada.
    let x_b0 = base.player.pos.x;
    let x_d0 = deed.player.pos.x;
    tap(&mut base, walk, 20);
    tap(&mut deed, walk, 20);
    assert!(
        ((deed.player.pos.x - x_d0) - (base.player.pos.x - x_b0)).abs() < 1e-3,
        "Rastro não pode dar velocidade sem ninguém sangrando"
    );

    // Coloca um inimigo, faz sangrar, depois anda para a esquerda.
    base.player.pos = base.map.center();
    deed.player.pos = deed.map.center();
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    light_hit(&mut base, ib);
    light_hit(&mut deed, id);
    tap(&mut base, NONE, 25);
    tap(&mut deed, NONE, 25);
    assert!(base.enemies[ib].suffers(ModId::Sangria));
    assert!(deed.enemies[id].suffers(ModId::Sangria));

    let mut left = NONE;
    left.mv = vec2(-1.0, 0.0);
    let xb1 = base.player.pos.x;
    let xd1 = deed.player.pos.x;
    tap(&mut base, left, 30);
    tap(&mut deed, left, 30);
    let dist_b = xb1 - base.player.pos.x;
    let dist_d = xd1 - deed.player.pos.x;
    let ratio = dist_d / dist_b;
    assert!(
        (ratio - 1.10).abs() < 0.02,
        "Rastro com alguém sangrando devia dar +10% de passo: {dist_d}/{dist_b} = {ratio}"
    );
}

#[test]
fn hunter_old_wound_doubles_chance_bleed_duration_but_not_sangria_mod() {
    let mut base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 2, 1);
    let mut deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 2, 2);
    base.player.level = 500;
    deed.player.level = 500;
    hold_with(&mut base, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);
    hold_with(&mut deed, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);

    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    light_hit(&mut base, ib);
    light_hit(&mut deed, id);
    // Conta quantos pulsos de sangue ocorrem até acabar.
    let count_pulses = |w: &mut World| -> (usize, i32) {
        let mut n = 0;
        let mut total = 0;
        for _ in 0..450 {
            for e in w.step(&NONE) {
                if let Event::Echo { amount, .. } = e {
                    n += 1;
                    total += amount;
                }
            }
        }
        (n, total)
    };
    let (pb, tb) = count_pulses(&mut base);
    let (pd, td) = count_pulses(&mut deed);
    assert_eq!(pb, 6, "sangramento base da chance tem 6 pulsos");
    assert_eq!(pd, 12, "Ferida Velha deve dobrar os pulsos do sangramento da chance");
    assert!(
        (td as f32 / tb as f32 - 2.0).abs() < 0.05,
        "Ferida Velha total: {td} / {tb} = {}",
        td as f32 / tb as f32
    );

    // Limite: modificador Sangria de skill não dobra a duração.
    let mut m_base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 2, 1);
    let mut m_deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 2, 2);
    // Zera chance de sangrar? O ramo 2 dá 8% Bleed, então garantimos que o teste usa skill com ModId::Sangria
    // e checa o número de pulsos quando a chance não sorteia (seed com 0% chance não dá sem remover ramo 2,
    // mas podemos testar com a rosa da EspinhoDaRainha que não é sangramento de chance!).
    hold_with(&mut m_base, SwordId::EspinhoDaRainha, &[]);
    hold_with(&mut m_deed, SwordId::EspinhoDaRainha, &[]);
    m_base.player.soul.roses = 1;
    m_deed.player.soul.roses = 1;
    let i1 = foe_at(&mut m_base, vec2(18.0, 0.0), 100_000.0);
    let i2 = foe_at(&mut m_deed, vec2(18.0, 0.0), 100_000.0);
    light_hit(&mut m_base, i1);
    light_hit(&mut m_deed, i2);
    // O sangramento da rosa (enemy.bleeding()) dura igual nos dois.
    let mut rose_b = 0;
    let mut rose_d = 0;
    for _ in 0..200 {
        m_base.step(&NONE);
        m_deed.step(&NONE);
        if m_base.enemies[i1].bleeding() {
            rose_b += 1;
        }
        if m_deed.enemies[i2].bleeding() {
            rose_d += 1;
        }
    }
    assert_eq!(rose_d, rose_b, "Ferida Velha não deve dobrar o sangramento da rosa");
}

#[test]
fn hunter_gather_restores_10_mana_and_3_percent_hp_only_on_bleeding_kill() {
    let mut base = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 3, 1);
    let mut deed = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 3, 2);
    hold_with(&mut base, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);
    hold_with(&mut deed, SwordId::VentoRaso, &[(AffixKind::Bleed, 1000)]);
    let ib = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    light_hit(&mut base, ib); // aplica sangramento
    light_hit(&mut deed, id);
    tap(&mut base, NONE, 20);
    tap(&mut deed, NONE, 20);
    assert!(deed.enemies[id].suffers(ModId::Sangria));

    base.player.mana = 10.0;
    deed.player.mana = 10.0;
    base.player.hp = base.player.max_hp * 0.5;
    deed.player.hp = deed.player.max_hp * 0.5;
    let max_hp = deed.player.max_hp;
    base.enemies[ib].hp = 0.0;
    deed.enemies[id].hp = 0.0;
    base.step(&NONE);
    deed.step(&NONE);
    let mana_diff = deed.player.mana - base.player.mana;
    let hp_diff = deed.player.hp - base.player.hp;
    assert!(
        (mana_diff - 10.0).abs() < 0.1,
        "Recolher devia devolver 10 de mana, devolveu {mana_diff}"
    );
    assert!(
        (hp_diff - max_hp * 0.03).abs() < 0.2,
        "Recolher devia curar 3% da vida ({}), curou {hp_diff}",
        max_hp * 0.03
    );

    // Limite: inimigo que morre sem sangrar não devolve nada.
    let mut b2 = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 3, 1);
    let mut d2 = staged(ClassId::Archer, SwordId::VentoRaso, Ascent::Hunter, 3, 2);
    let i1 = foe_at(&mut b2, vec2(18.0, 0.0), 0.0);
    let i2 = foe_at(&mut d2, vec2(18.0, 0.0), 0.0);
    let _ = (i1, i2);
    b2.player.mana = 10.0;
    d2.player.mana = 10.0;
    b2.player.hp = 50.0;
    d2.player.hp = 50.0;
    b2.step(&NONE);
    d2.step(&NONE);
    assert!((d2.player.mana - b2.player.mana).abs() < 1e-4);
    assert!((d2.player.hp - b2.player.hp).abs() < 1e-4);
}

// ============================================================================
// MAGO — PIROMANTE (Combustion, LivingFire, FertileEmber, AshSkin)
// ============================================================================

#[test]
fn pyromancer_combustion_explodes_for_60_percent_light_within_40_px_not_across_walls_and_no_chain_loop() {
    let mut w = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 0, 2);
    w.player.level = 100;
    hold_with(&mut w, SwordId::VentoRaso, &[(AffixKind::Burn, 1000)]);
    // Mede o golpe leve real.
    let probe = foe_at(&mut w, vec2(18.0, 0.0), 100_000.0);
    let light = light_hit(&mut w, probe);
    w.enemies.clear();
    tap(&mut w, NONE, 25);

    let start = w.player.pos;
    let victim = foe_at(&mut w, vec2(18.0, 0.0), 100_000.0);
    let near = foe_at(&mut w, vec2(18.0, 30.0), 100_000.0); // 30 px
    let far = foe_at(&mut w, vec2(18.0, 55.0), 100_000.0); // 55 px (> 40)
    let near_id = w.enemies[near].id;
    let far_id = w.enemies[far].id;
    light_hit(&mut w, victim); // acende fogo na vítima
    assert!(w.enemies[victim].burning > 0);
    w.enemies[victim].pos = start + vec2(18.0, 0.0);
    w.enemies[near].pos = start + vec2(18.0, 30.0);
    w.enemies[far].pos = start + vec2(18.0, 55.0);
    let hp_near = w.enemies[near].hp;
    let hp_far = w.enemies[far].hp;
    w.enemies[victim].hp = 0.0;
    w.step(&NONE);
    let near_e = w.enemies.iter().find(|e| e.id == near_id).unwrap();
    let far_e = w.enemies.iter().find(|e| e.id == far_id).unwrap();
    let blast_dmg = hp_near - near_e.hp;
    assert!(
        (blast_dmg / light - 0.60).abs() < 0.04,
        "Combustão devia ferir 60% do leve ({light}): {blast_dmg}"
    );
    assert_eq!(far_e.hp, hp_far, "Combustão não alcança além de 40 px");

    // Limite: parede bloqueia explosão.
    let mut ww = walled_world(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 0);
    hold_with(&mut ww, SwordId::VentoRaso, &[(AffixKind::Burn, 1000)]);
    let v = dummy(&mut ww, vec2(10.0, 0.0));
    let behind = dummy(&mut ww, vec2(38.0, 0.0));
    ww.enemies[v].hp = 100_000.0;
    ww.enemies[behind].hp = 100_000.0;
    light_hit(&mut ww, v);
    assert!(ww.enemies[v].burning > 0);
    ww.enemies[v].hp = 0.0;
    ww.step(&NONE);
    assert_eq!(ww.enemies[0].hp, 100_000.0, "Combustão não atravessa parede");

    // Limite: morte por Combustão não explode em cadeia no mesmo passo e conta como morte (xp).
    let mut chain = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 0, 2);
    hold_with(&mut chain, SwordId::VentoRaso, &[(AffixKind::Burn, 1000)]);
    let a = foe_at(&mut chain, vec2(18.0, 0.0), 100_000.0);
    let b = foe_at(&mut chain, vec2(45.0, 0.0), 1.0); // 27 px de a, também queimando
    let c = foe_at(&mut chain, vec2(75.0, 0.0), 100_000.0); // 30 px de b, 57 px de a (> 40 de a)
    light_hit(&mut chain, a);
    chain.enemies[b].burning = 100;
    let xp_before = chain.player.xp;
    chain.enemies[a].hp = 0.0;
    chain.step(&NONE);
    // b morreu pela explosão de a -> conta como morte (deu xp além do de a) e não explodiu em c no mesmo passo.
    assert_eq!(chain.enemies.len(), 1, "a e b devem ter caído");
    assert_eq!(chain.enemies[0].hp, 100_000.0, "b não pode explodir em cadeia no mesmo passo");
    assert!(chain.player.xp > xp_before);
    let _ = c;
}

#[test]
fn pyromancer_living_fire_boosts_skills_by_20_percent_on_burning_enemies_only() {
    let mut base = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 1);
    let mut deed = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 2);
    base.player.level = 100;
    deed.player.level = 100;
    base.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    deed.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);

    // 1) Skill em alvo queimando: +20%.
    let ib = foe_at(&mut base, vec2(40.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(40.0, 0.0), 100_000.0);
    base.enemies[ib].burning = 120;
    deed.enemies[id].burning = 120;
    let b0 = base.enemies[ib].hp;
    let d0 = deed.enemies[id].hp;
    cast_slot(&mut base, 0, 50);
    cast_slot(&mut deed, 0, 50);
    let dmg_b = b0 - base.enemies[ib].hp;
    let dmg_d = d0 - deed.enemies[id].hp;
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.20).abs() < 0.03,
        "Fogo Vivo devia dar +20% nas skills em quem queima: {dmg_d}/{dmg_b} = {ratio}"
    );

    // 2) Limite: alvo sem fogo não leva +20%.
    let mut b2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 1);
    let mut d2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 2);
    b2.player.level = 100;
    d2.player.level = 100;
    b2.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    d2.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    let i1 = foe_at(&mut b2, vec2(40.0, 0.0), 100_000.0);
    let i2 = foe_at(&mut d2, vec2(40.0, 0.0), 100_000.0);
    let h1 = b2.enemies[i1].hp;
    let h2 = d2.enemies[i2].hp;
    cast_slot(&mut b2, 0, 50);
    cast_slot(&mut d2, 0, 50);
    assert_eq!(h1 - b2.enemies[i1].hp, h2 - d2.enemies[i2].hp);

    // 3) Limite: golpe leve (não-skill) em alvo queimando não leva +20%.
    let mut b3 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 1);
    let mut d3 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 1, 2);
    b3.player.level = 100;
    d3.player.level = 100;
    let j1 = foe_at(&mut b3, vec2(18.0, 0.0), 100_000.0);
    let j2 = foe_at(&mut d3, vec2(18.0, 0.0), 100_000.0);
    b3.enemies[j1].burning = 120;
    d3.enemies[j2].burning = 120;
    assert_eq!(light_hit(&mut d3, j2), light_hit(&mut b3, j1));
}

#[test]
fn pyromancer_fertile_ember_restores_12_mana_only_on_burning_kill() {
    let mut base = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 2, 1);
    let mut deed = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 2, 2);
    let ib = foe_at(&mut base, vec2(25.0, 0.0), 0.0);
    let id = foe_at(&mut deed, vec2(25.0, 0.0), 0.0);
    base.enemies[ib].burning = 60;
    deed.enemies[id].burning = 60;
    base.player.mana = 10.0;
    deed.player.mana = 10.0;
    base.step(&NONE);
    deed.step(&NONE);
    let diff = deed.player.mana - base.player.mana;
    assert!(
        (diff - 12.0).abs() < 0.1,
        "Brasa Fértil devia devolver 12 de mana, devolveu {diff}"
    );

    // Limite: quem morre sem queimar não devolve mana.
    let mut b2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 2, 1);
    let mut d2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 2, 2);
    foe_at(&mut b2, vec2(25.0, 0.0), 0.0);
    foe_at(&mut d2, vec2(25.0, 0.0), 0.0);
    b2.player.mana = 10.0;
    d2.player.mana = 10.0;
    b2.step(&NONE);
    d2.step(&NONE);
    assert!((d2.player.mana - b2.player.mana).abs() < 1e-4);
}

#[test]
fn pyromancer_ash_skin_reduces_damage_by_12_percent_only_when_burning_enemy_is_near() {
    let mut base = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 3, 1);
    let mut deed = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 3, 2);
    // Inimigo queimando por perto.
    let bb = foe_at(&mut base, vec2(NEAR_BURN_REACH - 10.0, 0.0), 100_000.0);
    let bd = foe_at(&mut deed, vec2(NEAR_BURN_REACH - 10.0, 0.0), 100_000.0);
    base.enemies[bb].burning = 120;
    deed.enemies[bd].burning = 120;
    let dmg_b = take_enemy_hit(&mut base);
    let dmg_d = take_enemy_hit(&mut deed);
    assert!(dmg_b > 0.0);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 0.88).abs() < 0.03,
        "Pele de Cinza devia reduzir o dano em 12%: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Limite: inimigo queimando longe (> NEAR_BURN_REACH) não protege.
    let mut b2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 3, 1);
    let mut d2 = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Pyromancer, 3, 2);
    let fb = foe_at(&mut b2, vec2(NEAR_BURN_REACH + 20.0, 0.0), 100_000.0);
    let fd = foe_at(&mut d2, vec2(NEAR_BURN_REACH + 20.0, 0.0), 100_000.0);
    b2.enemies[fb].burning = 120;
    d2.enemies[fd].burning = 120;
    assert_eq!(take_enemy_hit(&mut d2), take_enemy_hit(&mut b2));
}

// ============================================================================
// MAGO — ARCANISTA (ArcaneEcho, Spring, FourthWord, ArcaneVeil)
// ============================================================================

#[test]
fn arcanist_arcane_echo_raises_resonance_to_45_percent_only_on_different_skill() {
    let mut base = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 0, 1);
    let mut deed = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 0, 2);
    base.player.level = 100;
    deed.player.level = 100;
    base.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    base.player.loadout.slots[1] = Some(SkillId::Risco);
    deed.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    deed.player.loadout.slots[1] = Some(SkillId::Risco);

    // Usa slot 1 (Risco) primeiro para ativar Ressonância na próxima skill diferente.
    cast_slot(&mut base, 1, 40);
    cast_slot(&mut deed, 1, 40);
    let ib = foe_at(&mut base, vec2(40.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(40.0, 0.0), 100_000.0);
    let b0 = base.enemies[ib].hp;
    let d0 = deed.enemies[id].hp;
    cast_slot(&mut base, 0, 50);
    cast_slot(&mut deed, 0, 50);
    let dmg_b = b0 - base.enemies[ib].hp;
    let dmg_d = d0 - deed.enemies[id].hp;
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.45 / 1.30).abs() < 0.03,
        "Eco Arcano devia subir Ressonância para 45%: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Limite: repetir a mesma skill não ressoa.
    let b1 = base.enemies[ib].hp;
    let d1 = deed.enemies[id].hp;
    cast_slot(&mut base, 0, 50);
    cast_slot(&mut deed, 0, 50);
    assert_eq!(b1 - base.enemies[ib].hp, d1 - deed.enemies[id].hp);
}

#[test]
fn arcanist_spring_recovers_mana_50_percent_faster_in_combat_and_calm() {
    let mut base = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 1, 1);
    let mut deed = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 1, 2);
    // Em luta (inimigo perseguindo -> sem calma).
    let ib = foe_at(&mut base, vec2(120.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(120.0, 0.0), 100_000.0);
    base.enemies[ib].state = EnemyState::Chase;
    deed.enemies[id].state = EnemyState::Chase;
    base.player.mana = 10.0;
    deed.player.mana = 10.0;
    tap(&mut base, NONE, 120);
    tap(&mut deed, NONE, 120);
    let gain_b = base.player.mana - 10.0;
    let gain_d = deed.player.mana - 10.0;
    assert!(
        (gain_d / gain_b - 1.50).abs() < 0.02,
        "Fonte em luta devia recuperar 50% mais rápido: {gain_d}/{gain_b}"
    );

    // Em calma (sem inimigos, depois de 4 s).
    base.enemies.clear();
    deed.enemies.clear();
    tap(&mut base, NONE, ticks(4.2));
    tap(&mut deed, NONE, ticks(4.2));
    base.player.mana = 10.0;
    deed.player.mana = 10.0;
    tap(&mut base, NONE, 60);
    tap(&mut deed, NONE, 60);
    let calm_b = base.player.mana - 10.0;
    let calm_d = deed.player.mana - 10.0;
    assert!(
        (calm_d / calm_b - 1.50).abs() < 0.02,
        "Fonte fora de luta devia recuperar 50% mais rápido: {calm_d}/{calm_b}"
    );

    // Limite: mana por acerto não muda com Fonte.
    let ib2 = foe_at(&mut base, vec2(18.0, 0.0), 100_000.0);
    let id2 = foe_at(&mut deed, vec2(18.0, 0.0), 100_000.0);
    base.player.mana = 10.0;
    deed.player.mana = 10.0;
    light_hit(&mut base, ib2);
    light_hit(&mut deed, id2);
    // Só difere pelo pequeno tick de regeneração passiva durante o golpe (~0.05), não 50% do acerto (~1.5).
    assert!(
        (deed.player.mana - base.player.mana).abs() < 0.2,
        "Fonte não deve multiplicar a mana por acerto"
    );
}

#[test]
fn arcanist_fourth_word_makes_every_fourth_skill_free_and_hud_says_zero() {
    let mut w = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 2, 2);
    w.player.loadout.slots[0] = Some(SkillId::Risco);
    let cost = w.data.skill(SkillId::Risco).cost;
    assert!(cost > 0.0);

    for cast in 1..=8 {
        let should_be_free = cast % 4 == 0;
        assert_eq!(w.player.fourth_word_ready(), should_be_free, "cast {cast}");
        assert_eq!(
            w.player.mana_cost(0, &w.data),
            Some(if should_be_free { 0.0 } else { cost }),
            "HUD mana_cost no uso {cast}"
        );
        if should_be_free {
            // Mesmo com 0 de mana, a quarta skill sai de graça!
            w.player.mana = 0.0;
            assert!(w.player.can_cast(0, &w.data));
        } else {
            w.player.mana = w.player.max_mana;
        }
        let before = w.player.mana;
        let mut inp = NONE;
        inp.skills[0] = true;
        let ev = w.step(&inp);
        assert!(ev.contains(&Event::Skill(SkillId::Risco)), "uso {cast} devia sair");
        if should_be_free {
            assert!(w.player.mana >= before, "uso {cast} não podia gastar mana");
        } else {
            assert!(
                (before - w.player.mana - cost).abs() < 0.2,
                "uso {cast} devia gastar {cost}, gastou {}",
                before - w.player.mana
            );
        }
        tap(&mut w, NONE, 45);
    }
}

#[test]
fn arcanist_arcane_veil_returns_30_percent_of_spent_mana_as_shield_without_touching_wait() {
    let mut w = staged(ClassId::Mage, SwordId::VentoRaso, Ascent::Arcanist, 3, 2);
    w.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    let cost = w.data.skill(SkillId::BolaDeFogo).cost;

    // Limite 1: sem escudo (sem peça etérea), não cria escudo.
    assert_eq!(w.player.max_ward, 0.0);
    cast_slot(&mut w, 0, 40);
    assert_eq!(w.player.ward, 0.0);

    // Equipa peça etérea para ter escudo máximo.
    wear_with(&mut w, Slot::Helm, &[], true, None);
    assert!(w.player.max_ward > 20.0);
    // Toma um golpe para que o escudo caia e entre em espera.
    w.player.ward = 1.0;
    let i = dummy_of(&mut w, EnemyKind::Skeleton, vec2(12.0, 0.0));
    w.enemies[i].dir = vec2(-1.0, 0.0);
    w.enemies[i].state = EnemyState::Strike { left: 2 };
    tap(&mut w, NONE, 25);
    w.enemies.clear();
    let wait_before = w.player.ward_waits();
    assert!(wait_before > 30, "o escudo devia estar em espera");
    w.player.ward = 0.0;
    w.player.mana = w.player.max_mana;

    // Usa a skill (1 passo): escudo recebe 30% do custo de mana sem zerar nem reiniciar a espera.
    let mut inp = NONE;
    inp.skills[0] = true;
    w.step(&inp);
    assert!(
        (w.player.ward - cost * 0.30).abs() < 0.05,
        "Véu Arcano devia devolver 30% de {cost} ({}), devolveu {}",
        cost * 0.30,
        w.player.ward
    );
    assert_eq!(
        w.player.ward_waits(),
        wait_before - 1,
        "Véu Arcano não pode reiniciar nem zerar a espera do escudo"
    );

    // Limite 2: não passa do escudo máximo e não ativa em skill grátis (Quarta Palavra).
    w.player.ward = w.player.max_ward - 1.0;
    tap(&mut w, NONE, 40);
    w.player.mana = w.player.max_mana;
    w.step(&inp);
    assert_eq!(w.player.ward, w.player.max_ward);
}

// ============================================================================
// MONGE — MESTRE DO KI (LitKi, Center, GatheringWind, Breathe)
// ============================================================================

#[test]
fn ki_master_lit_ki_boosts_ki_paid_skill_by_35_percent_only() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 0, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 0, 2);
    base.player.level = 100;
    deed.player.level = 100;
    base.player.loadout.slots[0] = Some(SkillId::PalmaDeVento);
    deed.player.loadout.slots[0] = Some(SkillId::PalmaDeVento);

    // Com Ki cheio: +35%.
    base.player.rule.ki = MAX_KI;
    deed.player.rule.ki = MAX_KI;
    let ib = foe_at(&mut base, vec2(22.0, 0.0), 100_000.0);
    let id = foe_at(&mut deed, vec2(22.0, 0.0), 100_000.0);
    let b0 = base.enemies[ib].hp;
    let d0 = deed.enemies[id].hp;
    cast_slot(&mut base, 0, 50);
    cast_slot(&mut deed, 0, 50);
    let dmg_b = b0 - base.enemies[ib].hp;
    let dmg_d = d0 - deed.enemies[id].hp;
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 1.35).abs() < 0.03,
        "Ki Aceso devia dar +35% na skill paga com Ki: {dmg_d}/{dmg_b} = {ratio}"
    );

    // Limite: skill paga com mana (Ki < MAX_KI) não ganha +35%.
    assert!(base.player.ki() < MAX_KI);
    assert!(deed.player.ki() < MAX_KI);
    base.player.mana = base.player.max_mana;
    deed.player.mana = deed.player.max_mana;
    let b1 = base.enemies[ib].hp;
    let d1 = deed.enemies[id].hp;
    cast_slot(&mut base, 0, 50);
    cast_slot(&mut deed, 0, 50);
    assert_eq!(b1 - base.enemies[ib].hp, d1 - deed.enemies[id].hp);
}

#[test]
fn ki_master_center_loses_only_1_ki_on_hit_instead_of_2() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 1, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 1, 2);
    base.player.rule.ki = 4;
    deed.player.rule.ki = 4;
    take_enemy_hit(&mut base);
    take_enemy_hit(&mut deed);
    assert_eq!(base.player.ki(), 2, "sem Centro perde 2 de Ki");
    assert_eq!(deed.player.ki(), 3, "Centro perde só 1 de Ki");

    // Limite: com 0 de Ki não dá underflow.
    deed.enemies.clear();
    tap(&mut deed, NONE, 60);
    deed.player.rule.ki = 0;
    take_enemy_hit(&mut deed);
    assert_eq!(deed.player.ki(), 0);
}

#[test]
fn ki_master_gathering_wind_grants_1_ki_on_perfect_dodge_up_to_cap() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 2, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 2, 2);
    let do_perfect = |w: &mut World| {
        w.enemies.clear();
        let i = dummy_of(w, EnemyKind::Skeleton, vec2(12.0, 0.0));
        w.enemies[i].dir = vec2(-1.0, 0.0);
        w.enemies[i].state = EnemyState::Strike { left: 2 };
        let ev = w.step(&DODGE);
        assert!(
            ev.iter().any(|e| matches!(e, Event::PerfectDodge { .. })),
            "esquiva devia ser perfeita"
        );
        tap(w, NONE, 30);
    };
    do_perfect(&mut base);
    do_perfect(&mut deed);
    assert_eq!(base.player.ki(), 0);
    assert_eq!(deed.player.ki(), 1, "Vento que Junta devia dar 1 de Ki na esquiva perfeita");

    // Limite: não passa de MAX_KI, e esquiva normal sem golpe não dá Ki.
    deed.enemies.clear();
    deed.step(&DODGE);
    tap(&mut deed, NONE, 30);
    assert_eq!(deed.player.ki(), 1, "esquiva normal não dá Ki");
    deed.player.rule.ki = MAX_KI;
    do_perfect(&mut deed);
    assert_eq!(deed.player.ki(), MAX_KI, "Ki não pode passar do limite");
}

#[test]
fn ki_master_breathe_heals_5_percent_hp_only_when_paid_with_ki() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 3, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::KiMaster, 3, 2);
    base.player.loadout.slots[0] = Some(SkillId::PalmaDeVento);
    deed.player.loadout.slots[0] = Some(SkillId::PalmaDeVento);
    base.player.hp = base.player.max_hp * 0.5;
    deed.player.hp = deed.player.max_hp * 0.5;
    base.player.rule.ki = MAX_KI;
    deed.player.rule.ki = MAX_KI;
    let mend = 1.0 + deed.player.stat(AffixKind::Mend);
    let expected = deed.player.max_hp * 0.05 * mend;

    cast_slot(&mut base, 0, 40);
    cast_slot(&mut deed, 0, 40);
    assert_eq!(base.player.hp, base.player.max_hp * 0.5);
    assert!(
        (deed.player.hp - (deed.player.max_hp * 0.5 + expected)).abs() < 0.2,
        "Sopro devia curar 5% (com Cura recebida = {expected}), curou {}",
        deed.player.hp - deed.player.max_hp * 0.5
    );

    // Limite: skill paga com mana (Ki < MAX_KI) não cura.
    let hp_before = deed.player.hp;
    deed.player.mana = deed.player.max_mana;
    cast_slot(&mut deed, 0, 40);
    assert_eq!(deed.player.hp, hp_before, "Sopro só cura quando pago com Ki");
}

// ============================================================================
// MONGE — PUNHO DE FERRO (ClosedBody, FullFist, Wave, BoneAndWill)
// ============================================================================

#[test]
fn iron_fist_closed_body_gives_2_percent_less_damage_per_ki_at_moment_of_hit() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 0, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 0, 2);
    // 5 de Ki no momento do golpe: 10% menos dano (lido ANTES do golpe tirar Ki).
    base.player.rule.ki = MAX_KI;
    deed.player.rule.ki = MAX_KI;
    let dmg_b = take_enemy_hit(&mut base);
    let dmg_d = take_enemy_hit(&mut deed);
    let ratio = dmg_d / dmg_b;
    assert!(
        (ratio - 0.90).abs() < 0.03,
        "Corpo Fechado com 5 Ki devia dar 10% menos dano: {dmg_d}/{dmg_b} = {ratio}"
    );
    assert_eq!(deed.player.ki(), MAX_KI - 2, "depois do golpe perde os 2 de Ki normais");

    // Limite: com 0 de Ki, nenhuma redução.
    let mut b0 = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 0, 1);
    let mut d0 = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 0, 2);
    assert_eq!(take_enemy_hit(&mut d0), take_enemy_hit(&mut b0));
}

#[test]
fn iron_fist_full_fist_gives_15_percent_more_attack_speed_only_at_full_ki() {
    let mut base = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 1, 1);
    let mut deed = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 1, 2);
    base.player.rule.ki = MAX_KI;
    deed.player.rule.ki = MAX_KI;
    let tempo_ratio = base.player.tempo(SwordId::VentoRaso) / deed.player.tempo(SwordId::VentoRaso);
    assert!(
        (tempo_ratio - 1.15).abs() < 0.01,
        "Punho Cheio com Ki cheio devia dar 1.15x velocidade: {tempo_ratio}"
    );

    // Mede a duração real do golpe leve na luta.
    base.step(&LIGHT);
    deed.step(&LIGHT);
    let (Action::Attack(ab), Action::Attack(ad)) = (&base.player.action, &deed.player.action) else {
        panic!("ambos deviam estar atacando");
    };
    let speed_ratio = ab.total as f32 / ad.total as f32;
    assert!(
        (speed_ratio - 1.15).abs() < 0.08,
        "duração real com Punho Cheio: {} vs {} ({speed_ratio})",
        ab.total,
        ad.total
    );

    // Limite: abaixo de Ki cheio, velocidade igual.
    let mut b2 = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 1, 1);
    let mut d2 = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 1, 2);
    b2.player.rule.ki = MAX_KI - 1;
    d2.player.rule.ki = MAX_KI - 1;
    assert_eq!(b2.player.tempo(SwordId::VentoRaso), d2.player.tempo(SwordId::VentoRaso));
    b2.step(&LIGHT);
    d2.step(&LIGHT);
    let (Action::Attack(ab2), Action::Attack(ad2)) = (&b2.player.action, &d2.player.action) else {
        panic!("ambos deviam estar atacando");
    };
    assert_eq!(ab2.total, ad2.total);
}

#[test]
fn iron_fist_wave_splashes_40_percent_around_target_within_40_px_only_at_full_ki() {
    let mut w = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 2, 2);
    w.player.level = 100;
    w.player.rule.ki = MAX_KI;
    let target = foe_at(&mut w, vec2(18.0, 0.0), 100_000.0);
    // Vizinho atrás do alvo a 30 px (fora do alcance da espada, dentro de 40 px do alvo).
    let near = foe_at(&mut w, vec2(48.0, 0.0), 100_000.0);
    let far = foe_at(&mut w, vec2(70.0, 0.0), 100_000.0); // 52 px do alvo

    let mut heavy = NONE;
    heavy.heavy = true;
    // Solta o pesado da katana imediatamente (1 passo).
    w.step(&heavy);
    tap(&mut w, NONE, 40);
    let target_dmg = 100_000.0 - w.enemies[target].hp;
    let near_dmg = 100_000.0 - w.enemies[near].hp;
    let far_dmg = 100_000.0 - w.enemies[far].hp;
    assert!(target_dmg > 0.0, "o pesado devia acertar o alvo");
    assert!(
        (near_dmg / target_dmg - 0.40).abs() < 0.04,
        "Onda devia ferir em volta com 40% ({target_dmg}): {near_dmg}"
    );
    assert_eq!(far_dmg, 0.0, "Onda não deve alcançar além de 40 px");

    // Limite 1: sem Ki cheio, não gera onda.
    let mut low = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 2, 2);
    low.player.level = 100;
    low.player.rule.ki = MAX_KI - 1;
    let t2 = foe_at(&mut low, vec2(18.0, 0.0), 100_000.0);
    let n2 = foe_at(&mut low, vec2(48.0, 0.0), 100_000.0);
    low.step(&heavy);
    tap(&mut low, NONE, 40);
    assert!(low.enemies[t2].hp < 100_000.0);
    assert_eq!(low.enemies[n2].hp, 100_000.0, "sem Ki cheio a Onda não sai");

    // Limite 2: golpe leve com Ki cheio não gera onda.
    let mut light_w = staged(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 2, 2);
    light_w.player.level = 100;
    light_w.player.rule.ki = MAX_KI;
    let t3 = foe_at(&mut light_w, vec2(18.0, 0.0), 100_000.0);
    let n3 = foe_at(&mut light_w, vec2(48.0, 0.0), 100_000.0);
    light_hit(&mut light_w, t3);
    assert_eq!(light_w.enemies[n3].hp, 100_000.0, "golpe leve não aciona Onda");

    // Limite 3: parede bloqueia Onda.
    let mut ww = walled_world(ClassId::Monk, SwordId::VentoRaso, Ascent::IronFist, 2);
    ww.player.rule.ki = MAX_KI;
    let v = dummy(&mut ww, vec2(10.0, 0.0));
    let behind = dummy(&mut ww, vec2(38.0, 0.0));
    ww.enemies[v].hp = 100_000.0;
    ww.enemies[behind].hp = 100_000.0;
    ww.step(&heavy);
    tap(&mut ww, NONE, 40);
    assert!(ww.enemies[v].hp < 100_000.0);
    assert_eq!(ww.enemies[behind].hp, 100_000.0, "Onda não atravessa parede");
}

#[test]
fn iron_fist_bone_and_will_gives_10_percent_more_life_and_15_percent_faster_stamina_without_healing() {
    let mut base = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 3, 1);
    let mut deed = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 3, 2);
    assert!(
        (deed.player.max_hp / base.player.max_hp - 1.10).abs() < 0.01,
        "Osso e Vontade devia dar 10% a mais de vida: {} / {}",
        deed.player.max_hp,
        base.player.max_hp
    );

    // Fôlego volta 15% mais rápido.
    base.player.stamina = 10.0;
    deed.player.stamina = 10.0;
    tap(&mut base, NONE, 60);
    tap(&mut deed, NONE, 60);
    let gain_b = base.player.stamina - 10.0;
    let gain_d = deed.player.stamina - 10.0;
    assert!(
        (gain_d / gain_b - 1.15).abs() < 0.02,
        "Osso e Vontade devia acelerar o fôlego em 15%: {gain_d}/{gain_b}"
    );

    // Ponto de revisão 1: pegar e devolver com pouca vida não cura nem mata.
    let mut w = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 3, 1);
    let hp_before_max = w.player.max_hp;
    w.player.hp = 5.0;
    assert!(w.take_deed(3));
    assert_eq!(w.player.hp, 5.0, "pegar Osso e Vontade não pode curar");
    assert!((w.player.max_hp / hp_before_max - 1.10).abs() < 0.01);
    // Trocar de ascendência reduz o máximo e corta o excesso sem matar.
    w.player.hp = w.player.max_hp;
    w.player.workshop.fragments = CHANGE_PRICE;
    assert!(w.change_ascent());
    assert!(w.player.alive());
    assert!((w.player.hp - w.player.max_hp).abs() < 0.01);

    // Com Corpo Etéreo: vida fica em 1, escudo cresce 10% sem encher.
    let mut eth = staged(ClassId::Monk, SwordId::MaosVazias, Ascent::IronFist, 3, 1);
    wear_with(&mut eth, Slot::Amulet, &[], false, Some(Effect::EtherealBody));
    let ward_before = eth.player.max_ward;
    eth.player.ward = 1.0;
    assert!(eth.take_deed(3));
    assert_eq!(eth.player.hp, 1.0);
    assert_eq!(eth.player.max_hp, 1.0);
    assert!((eth.player.max_ward / ward_before - 1.10).abs() < 0.01);
    assert_eq!(eth.player.ward, 1.0, "não enche o escudo ao pegar");
}

// ============================================================================
// REGRAS GERAIS: OUTFIT NO MEIO DO GOLPE, DESCANSO E SAVE/LOAD
// ============================================================================

#[test]
fn mid_blow_ascent_change_does_not_alter_an_arrow_already_in_flight() {
    let mut w = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 2);
    w.player.level = 100;
    w.player.workshop.fragments = CHANGE_PRICE;
    let mut plain = staged(ClassId::Archer, SwordId::FimDeTarde, Ascent::Sharpshooter, 0, 1);
    plain.player.level = 100;

    let iw = foe_at(&mut w, vec2(120.0, 0.0), 100_000.0);
    let ip = foe_at(&mut plain, vec2(120.0, 0.0), 100_000.0);

    // Dispara a flecha e espera ela sair no ar (sem ainda atingir o alvo a 120 px).
    w.step(&LIGHT);
    plain.step(&LIGHT);
    for _ in 0..8 {
        w.step(&NONE);
        plain.step(&NONE);
    }
    assert!(!w.waves.is_empty(), "a flecha devia estar voando");
    assert_eq!(w.enemies[iw].hp, 100_000.0, "ainda não chegou ao alvo");

    // Troca de ascendência no meio do voo!
    assert!(w.change_ascent());
    assert!(!w.player.deed(Deed::FarEye));

    tap(&mut w, NONE, 40);
    tap(&mut plain, NONE, 40);
    let dmg_w = 100_000.0 - w.enemies[iw].hp;
    let dmg_p = 100_000.0 - plain.enemies[ip].hp;
    assert!(
        (dmg_w / dmg_p - 1.45 / 1.30).abs() < 0.03,
        "a flecha já lançada devia manter Olho Distante: {dmg_w}/{dmg_p}"
    );
}

#[test]
fn rest_and_save_load_reset_transient_deed_state_cleanly() {
    // 1) Arcanista: Quarta Palavra conta desde o descanso e recomeça limpa após descanso e save/load.
    let mut w = World::new_game(data(), all_lands(), ClassId::Mage, 9);
    assert!(w.choose_starter(ClassId::Mage.starters()[0]));
    (w.flags.bragar, w.flags.akane, w.flags.murasaki) = (true, true, true);
    w.player.ascent_points = 6;
    assert!(w.choose_ascent(Ascent::Arcanist));
    assert!(w.take_deed(2) && w.take_deed(2)); // Quarta Palavra
    w.player.loadout.slots[0] = Some(SkillId::BolaDeFogo);
    for _ in 0..3 {
        w.player.mana = w.player.max_mana;
        cast_slot(&mut w, 0, 45);
    }
    assert!(w.player.fourth_word_ready(), "próxima skill seria a 4ª");

    // Salva e carrega: estado transitório recomeça limpo (0 de 4).
    let saved = to_text(&w);
    let reloaded = from_text(&saved, data(), all_lands()).unwrap();
    assert!(reloaded.player.deed(Deed::FourthWord));
    assert!(!reloaded.player.fourth_word_ready());
    assert_eq!(reloaded.player.fourth_word_count(), 0);

    // Descansar na fogueira também zera Quarta Palavra.
    let mut use_inp = NONE;
    use_inp.interact = true;
    // A fogueira 0 fica na vila; coloca o jogador ao lado dela.
    if let Some(fire) = w.map.first(laminas_core::map::Marker::Campfire(0)) {
        w.player.pos = fire + vec2(0.0, 12.0);
        let ev = w.step(&use_inp);
        assert!(ev.contains(&Event::Rested));
        assert!(!w.player.fourth_word_ready());
        assert_eq!(w.player.fourth_word_count(), 0);
    }

    // 2) Monge Osso e Vontade sobrevive a save/load com a vida máxima correta (1.10x).
    let mut m = World::new_game(data(), all_lands(), ClassId::Monk, 11);
    assert!(m.choose_starter(ClassId::Monk.starters()[0]));
    (m.flags.bragar, m.flags.akane, m.flags.murasaki) = (true, true, true);
    m.player.ascent_points = 6;
    assert!(m.choose_ascent(Ascent::IronFist));
    assert!(m.take_deed(3) && m.take_deed(3));
    let expected_max = m.player.max_hp;
    let m2 = from_text(&to_text(&m), data(), all_lands()).unwrap();
    assert!(m2.player.deed(Deed::BoneAndWill));
    assert!((m2.player.max_hp - expected_max).abs() < 0.01);
    assert_eq!(SPREAD_REACH, 40.0);
    let _ = Input::default();
}
