//! Os 16 status de defesa e recursos medidos na luta: vida, escudo, mana, fôlego, guarda,
//! recuperação por acerto e por queda, cura, resistências, ritmo, esquiva, passo e sorte.

mod common;

use common::*;
use laminas_core::boss::BossMove;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::flask::{DRINK_SPEED, FLASK_USES, FlaskKind, MANA_FLASK_SHARE};
use laminas_core::gear::{Affix, AffixKind, Effect, Family, GearId, Slot};
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::mana::{MANA_PER_LIGHT_S, MANA_PER_S};
use laminas_core::map::Marker;
use laminas_core::math::{TICK_RATE, vec2};
use laminas_core::player::{Action, DODGE_DISTANCE};
use laminas_core::save::{from_text, to_text};
use laminas_core::skill::SkillId;
use laminas_core::venom::Puddle;
use laminas_core::ward::{WARD_WAIT_S, WARD_YIELD};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

use AffixKind::*;

const PER_STEP_MANA: f32 = MANA_PER_S / TICK_RATE;
const DRINK_LIFE: Input = Input {
    flasks: [true, false],
    ..NONE
};
const DRINK_MANA: Input = Input {
    flasks: [false, true],
    ..NONE
};
const WALK_RIGHT: Input = Input {
    mv: vec2(1.0, 0.0),
    ..NONE
};

#[track_caller]
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} != {b}");
}

fn affix(kind: AffixKind, value: u32) -> Affix {
    Affix {
        kind,
        tier: 1,
        value,
    }
}

fn wear_item(slot: Slot, family: Family) -> Item {
    Item::Wear(slot, family)
}

fn give(
    w: &mut World,
    item: Item,
    rarity: Rarity,
    ethereal: bool,
    effect: Option<Effect>,
    stats: &[(AffixKind, u32)],
) -> GearId {
    let mut gear = w.roll_gear(item, rarity);
    gear.ethereal = ethereal;
    gear.effect = effect;
    gear.affixes = stats.iter().map(|&(k, v)| affix(k, v)).collect();
    let id = gear.id;
    w.collect_gear(gear, &mut Vec::new());
    id
}

fn don(
    w: &mut World,
    item: Item,
    rarity: Rarity,
    ethereal: bool,
    effect: Option<Effect>,
    stats: &[(AffixKind, u32)],
) -> GearId {
    let id = give(w, item, rarity, ethereal, effect, stats);
    if let Some(slot) = item.slot() {
        w.take_off(slot);
        assert!(w.wear(id));
    }
    id
}

fn arm(w: &mut World, slot: usize, sword: SwordId, stats: &[(AffixKind, u32)]) -> GearId {
    let id = give(w, Item::Weapon(sword), Rarity::Common, false, None, stats);
    assert!(w.player.equip_gear(slot, id));
    id
}

fn ethereal_body(w: &mut World, stats: &[(AffixKind, u32)]) -> GearId {
    don(
        w,
        Item::Amulet(CharmKind::Shell),
        Rarity::Mythic,
        false,
        Some(Effect::EtherealBody),
        stats,
    )
}

fn knight(sword: SwordId) -> World {
    arena_with(ClassId::Knight, sword)
}

fn skeleton_hit(w: &mut World) -> f32 {
    striking_skeleton(w, 1.0, 1);
    let before = w.player.pool();
    w.step(&NONE);
    w.enemies.clear();
    before - w.player.pool()
}

/// Coloca o jogador dentro da sala do chefe e força o golpe pedido.
fn enter_boss(place: Place, boss: EnemyKind) -> World {
    let mut w = inside(place, ClassId::Knight, 1);
    let marker = match boss {
        EnemyKind::Bragar => Marker::Arena,
        EnemyKind::Akane => Marker::Clearing,
        EnemyKind::Murasaki => Marker::Throne,
        _ => unreachable!(),
    };
    let center = w.map.first(marker).unwrap();
    w.player.pos = center + vec2(0.0, 24.0);
    w.step(&NONE);
    assert!(w.arena_locked && w.boss.is_some(), "arena de {boss:?} não fechou");
    w.player.max_hp = 2000.0;
    w.player.hp = 2000.0;
    w
}

/// Espera o próximo dano de um círculo que sobe embaixo do jogador e devolve quanto tirou.
fn wait_thorn_hit(w: &mut World, max_steps: u32) -> f32 {
    let before = w.player.pool();
    for _ in 0..max_steps {
        if let Some(thorn) = w.blood.thorns.first() {
            w.player.pos = thorn.pos;
        }
        let events = w.step(&NONE);
        if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
            return before - w.player.pool();
        }
    }
    panic!("nenhum círculo acertou");
}

// ---------------------------------------------------------------------------
// Confirmação na luta dos 8 status já ligados na Tarefa 1
// ---------------------------------------------------------------------------

#[test]
fn task_one_stats_act_in_real_fights() {
    // Life: aguenta mais golpes de esqueleto antes de cair.
    let hits_to_fall = |life_stat: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if life_stat > 0 {
            don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Life, life_stat)]);
        }
        w.player.hp = w.player.max_hp;
        let mut taken = 0;
        while w.player.alive() {
            striking_skeleton(&mut w, 1.0, 1);
            w.step(&NONE);
            w.enemies.clear();
            taken += 1;
            run(&mut w, NONE, 60);
        }
        taken
    };
    assert!(hits_to_fall(500) > hits_to_fall(0));

    // Breath: mais esquivas seguidas na luta.
    let dodges = |breath: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if breath > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(Breath, breath)]);
        }
        w.player.stamina = w.player.max_stamina;
        let mut n = 0;
        loop {
            let events = w.step(&DODGE_RIGHT);
            if !events.contains(&Event::Dodged) {
                break;
            }
            n += 1;
            run(&mut w, NONE, 22);
        }
        n
    };
    assert!(dodges(400) > dodges(0));

    // Guard (também vindo da arma na mão) e limite de 50%.
    let mut w = knight(SwordId::VentoRaso);
    arm(&mut w, 0, SwordId::VentoRaso, &[(Guard, 250)]);
    close(skeleton_hit(&mut w), 24.0 * 0.75);
    run(&mut w, NONE, 60);
    don(&mut w, wear_item(Slot::Helm, Family::Wanderer), Rarity::Common, false, None, &[(Guard, 500)]);
    close(skeleton_hit(&mut w), 24.0 * 0.50);

    // Thirst + Mend ao derrotar um inimigo na luta.
    let mut w = knight(SwordId::VentoRaso);
    arm(&mut w, 0, SwordId::VentoRaso, &[(Thirst, 50)]);
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(Mend, 500)]);
    w.player.max_hp = 200.0;
    w.player.hp = 100.0;
    let at = dummy(&mut w, vec2(14.0, 0.0));
    w.enemies[at].hp = 1.0;
    tap(&mut w, LIGHT, 30);
    // 5% de 200 = 10, com +50% de cura recebida = 15.
    close(w.player.hp, 115.0);

    // Rhythm: fôlego volta mais rápido depois de esquivar.
    let recovered = |rhythm: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if rhythm > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(Rhythm, rhythm)]);
        }
        w.step(&DODGE_RIGHT);
        let after = w.player.stamina;
        run(&mut w, NONE, 50);
        w.player.stamina - after
    };
    assert!(recovered(400) > recovered(0) * 1.3);

    // Light: esquiva mais barata, no teto de 60%.
    let mut w = knight(SwordId::VentoRaso);
    don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Light, 800)]);
    w.player.stamina = 50.0;
    w.step(&DODGE_RIGHT);
    close(w.player.stamina, 50.0 + 35.0 / 60.0 - 8.0);

    // Luck: aumenta quedas de peças ao derrotar inimigos.
    let drops_with = |luck: u32| {
        let mut total = 0;
        for seed in 1..=200 {
            let mut w = World::arena(data(), ClassId::Knight, SwordId::VentoRaso, seed);
            w.player.facing = laminas_core::math::Dir8::Right;
            if luck > 0 {
                don(&mut w, wear_item(Slot::Helm, Family::Wanderer), Rarity::Common, false, None, &[(Luck, luck)]);
            }
            let at = dummy_of(&mut w, EnemyKind::Skeleton, vec2(14.0, 0.0));
            w.enemies[at].hp = 1.0;
            tap(&mut w, LIGHT, 30);
            total += w.drops.iter().filter(|d| matches!(d.prize, Prize::Gear(_))).count();
        }
        total
    };
    let (plain, lucky) = (drops_with(0), drops_with(1000));
    assert!(lucky > plain + 20, "plain={plain} lucky={lucky}");
}

// ---------------------------------------------------------------------------
// Ward (Escudo máximo)
// ---------------------------------------------------------------------------

#[test]
fn ward_multiplies_ethereal_shield_and_does_nothing_without_ethereal() {
    let mut w = knight(SwordId::VentoRaso);
    w.player.max_hp = 200.0;
    w.player.hp = 200.0;
    // Sem peça etérea, o status Ward não cria escudo.
    let plain = don(
        &mut w,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        false,
        None,
        &[(Ward, 250)],
    );
    assert_eq!(w.player.max_ward, 0.0);
    assert!(w.take_off(Slot::Glove));
    let _ = plain;

    // Com peça etérea comum: 15% de 200 × 1.10 = 33. Com +25% Ward: 41.25.
    let glove = don(
        &mut w,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[(Ward, 250)],
    );
    let base_shield = 200.0 * 0.15 * WARD_YIELD[Rarity::Common as usize];
    close(w.player.max_ward, base_shield * 1.25);
    assert_eq!(w.player.ward, 0.0, "vestir nunca enche");

    // Na luta: o escudo ampliado segura mais dano de esqueleto antes de passar para a vida.
    w.player.ward = w.player.max_ward;
    let hp_before = w.player.hp;
    skeleton_hit(&mut w);
    assert_eq!(w.player.hp, hp_before);
    close(w.player.ward, base_shield * 1.25 - 24.0);

    // `trade_with` bate com o que acontece ao vestir e tirar.
    let gear = w.player.gear_by(glove).unwrap().clone();
    let shown = w.player.trade_with(&gear, &w.data.loot);
    assert!(w.take_off(Slot::Glove));
    let bare = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
    assert!(w.wear(glove));
    let worn = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
    close(shown.0, worn.0 - bare.0);
    close(shown.1, worn.1 - bare.1);
}

#[test]
fn ward_from_weapon_in_hand_updates_on_swap_without_filling() {
    let mut w = knight(SwordId::VentoRaso);
    w.player.max_hp = 200.0;
    w.player.hp = 200.0;
    don(
        &mut w,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[],
    );
    let base = w.player.max_ward;
    arm(&mut w, 0, SwordId::VentoRaso, &[(Ward, 200)]);
    arm(&mut w, 1, SwordId::Agulha, &[]);
    close(w.player.max_ward, base * 1.20);
    assert_eq!(w.player.ward, 0.0);

    w.player.ward = w.player.max_ward;
    w.step(&SWAP);
    close(w.player.max_ward, base);
    close(w.player.ward, base);
    w.step(&SWAP);
    close(w.player.max_ward, base * 1.20);
    close(w.player.ward, base);
}

// ---------------------------------------------------------------------------
// Mana (Mana máxima)
// ---------------------------------------------------------------------------

#[test]
fn mana_stat_raises_max_mana_from_pieces_and_weapon_and_scales_flask_and_save() {
    let mut w = knight(SwordId::VentoRaso);
    let base = w.player.max_mana; // 90
    don(&mut w, wear_item(Slot::Helm, Family::Wanderer), Rarity::Common, false, None, &[(Mana, 120)]);
    close(w.player.max_mana, base + 12.0);
    assert_eq!(w.player.mana, base, "vestir não enche mana");

    arm(&mut w, 0, SwordId::VentoRaso, &[(Mana, 200)]);
    arm(&mut w, 1, SwordId::Agulha, &[]);
    close(w.player.max_mana, base + 32.0);
    assert_eq!(w.player.mana, base);

    // Frasco de mana devolve 50% da nova mana máxima.
    w.player.mana = 10.0;
    dummy(&mut w, vec2(120.0, 0.0));
    let before = w.steps;
    let events = tap(&mut w, DRINK_MANA, 160);
    assert!(events.contains(&Event::FlaskDrank(FlaskKind::Mana)));
    let regen = (w.steps - before) as f32 * PER_STEP_MANA;
    close(w.player.mana, 10.0 + (base + 32.0) * MANA_FLASK_SHARE + regen);

    // No jogo salvo, a mana máxima volta igual.
    let mut g = game(ClassId::Knight, 3);
    don(&mut g, wear_item(Slot::Helm, Family::Wanderer), Rarity::Common, false, None, &[(Mana, 150)]);
    arm(&mut g, 0, SwordId::VentoRaso, &[(Mana, 200)]);
    let reopened = from_text(&to_text(&g), data(), all_lands()).unwrap();
    close(reopened.player.max_mana, 90.0 + 35.0);
    close(reopened.player.mana, reopened.player.max_mana);
}

// ---------------------------------------------------------------------------
// ManaHit (Mana por acerto)
// ---------------------------------------------------------------------------

#[test]
fn mana_hit_multiplies_weapon_mana_once_per_attack_and_not_skills() {
    let mut w = knight(SwordId::VentoRaso);
    let light_s = w.data.sword(SwordId::VentoRaso).light_s;
    don(&mut w, wear_item(Slot::Glove, Family::Wanderer), Rarity::Common, false, None, &[(ManaHit, 200)]);
    arm(&mut w, 0, SwordId::VentoRaso, &[(ManaHit, 300)]);
    // Três inimigos: devolve uma vez só, multiplicado por 1 + 0.50 = 1.50.
    for at in [vec2(16.0, 0.0), vec2(16.0, 2.0), vec2(16.0, -2.0)] {
        dummy(&mut w, at);
    }
    w.player.mana = 10.0;
    let before = w.steps;
    let events = tap(&mut w, LIGHT, 60);
    assert_eq!(hits(&events).len(), 3);
    let regen = (w.steps - before) as f32 * PER_STEP_MANA;
    close(w.player.mana - 10.0 - regen, MANA_PER_LIGHT_S * light_s * 1.50);

    // Skill não devolve nada.
    equip_skill(&mut w, SkillId::Roda);
    let cost = w.data.skill(SkillId::Roda).cost;
    w.player.mana = cost;
    let before = w.steps;
    let events = tap(&mut w, SKILL, 60);
    assert!(!hits(&events).is_empty());
    let regen = (w.steps - before) as f32 * PER_STEP_MANA;
    close(w.player.mana, regen);
}

// ---------------------------------------------------------------------------
// LifeHit (Vida por acerto)
// ---------------------------------------------------------------------------

#[test]
fn life_hit_heals_once_per_weapon_attack_with_mend_and_cap_and_never_on_skills_or_shield() {
    // 1) Ataque de arma em 3 inimigos cura uma vez só: max_hp × valor × light_s × (1 + Mend).
    let mut w = knight(SwordId::QuebraMuro);
    let light_s = w.data.sword(SwordId::QuebraMuro).light_s;
    don(&mut w, wear_item(Slot::Glove, Family::Wanderer), Rarity::Common, false, None, &[(LifeHit, 10)]);
    arm(&mut w, 0, SwordId::QuebraMuro, &[(LifeHit, 10)]); // total 2% (0.02)
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(Mend, 500)]); // +50%
    w.player.max_hp = 500.0;
    w.player.hp = 200.0;
    for at in [vec2(18.0, 0.0), vec2(18.0, 3.0), vec2(18.0, -3.0)] {
        dummy(&mut w, at);
    }
    let events = tap(&mut w, LIGHT, 60);
    assert_eq!(hits(&events).len(), 3);
    let expected = 500.0 * 0.02 * light_s * 1.50;
    close(w.player.hp, 200.0 + expected);

    // 2) Teto de 4%/s mesmo somando mais.
    let mut w = knight(SwordId::VentoRaso);
    let light_s = w.data.sword(SwordId::VentoRaso).light_s;
    arm(&mut w, 0, SwordId::VentoRaso, &[(LifeHit, 100)]); // 10%, teto é 4%
    w.player.max_hp = 500.0;
    w.player.hp = 200.0;
    dummy(&mut w, vec2(14.0, 0.0));
    tap(&mut w, LIGHT, 60);
    close(w.player.hp, 200.0 + 500.0 * 0.04 * light_s);

    // 3) Duas Irmãs (dois cortes) e adaga atirada (ida e volta) curam uma vez só por ataque.
    let mut w = knight(SwordId::DuasIrmas);
    let light_s = w.data.sword(SwordId::DuasIrmas).light_s;
    arm(&mut w, 0, SwordId::DuasIrmas, &[(LifeHit, 20)]); // 2%
    w.player.max_hp = 500.0;
    w.player.hp = 200.0;
    dummy(&mut w, vec2(12.0, 0.0));
    let events = tap(&mut w, LIGHT, 60);
    assert_eq!(hits(&events).len(), 2);
    close(w.player.hp, 200.0 + 500.0 * 0.02 * light_s);

    w.enemies.clear();
    w.player.hp = 200.0;
    dummy(&mut w, vec2(40.0, 0.0));
    let events = tap(&mut w, HEAVY, 90);
    assert_eq!(hits(&events).len(), 2);
    close(w.player.hp, 200.0 + 500.0 * 0.02 * light_s);

    // 4) Disparo de arma (arco) que atravessa dois inimigos cura uma vez só.
    let mut w = knight(SwordId::FimDeTarde);
    let light_s = w.data.sword(SwordId::FimDeTarde).light_s;
    arm(&mut w, 0, SwordId::FimDeTarde, &[(LifeHit, 20)]); // 2%
    w.player.max_hp = 500.0;
    w.player.hp = 200.0;
    dummy(&mut w, vec2(40.0, 0.0));
    dummy(&mut w, vec2(70.0, 0.0));
    let mut events = run(&mut w, HEAVY, 33);
    events.extend(run(&mut w, NONE, 60));
    assert_eq!(hits(&events).len(), 2);
    close(w.player.hp, 200.0 + 500.0 * 0.02 * light_s);

    // 5) Contra-ataque de katana em dois alvos cura uma vez só.
    let mut w = knight(SwordId::VentoRaso);
    let light_s = w.data.sword(SwordId::VentoRaso).light_s;
    arm(&mut w, 0, SwordId::VentoRaso, &[(LifeHit, 20)]); // 2%
    w.player.max_hp = 500.0;
    w.player.hp = 200.0;
    dummy(&mut w, vec2(20.0, 8.0));
    striking_skeleton(&mut w, 1.0, 3);
    let events = tap(&mut w, GUARD, 60);
    assert_eq!(hits(&events).len(), 2);
    close(w.player.hp, 200.0 + 500.0 * 0.02 * light_s);

    // 6) Skills nunca curam por LifeHit.
    for skill in [SkillId::Roda, SkillId::Risco, SkillId::BolaDeFogo] {
        let mut w = knight(SwordId::VentoRaso);
        arm(&mut w, 0, SwordId::VentoRaso, &[(LifeHit, 40)]);
        equip_skill(&mut w, skill);
        w.player.mana = w.player.max_mana;
        w.player.max_hp = 500.0;
        w.player.hp = 200.0;
        dummy(&mut w, vec2(16.0, 0.0));
        let events = tap(&mut w, SKILL, 90);
        assert!(!hits(&events).is_empty(), "{skill:?}");
        assert_eq!(w.player.hp, 200.0, "{skill:?} não deve curar por LifeHit");
    }

    // 7) Nunca enche o escudo.
    let mut w = knight(SwordId::VentoRaso);
    w.player.max_hp = 400.0;
    w.player.hp = 400.0;
    don(&mut w, wear_item(Slot::Glove, Family::Wanderer), Rarity::Common, true, None, &[]);
    arm(&mut w, 0, SwordId::VentoRaso, &[(LifeHit, 40)]);
    // Mantém a espera do escudo ativa para ele não regenerar sozinho.
    skeleton_hit(&mut w);
    run(&mut w, NONE, 60);
    w.player.ward = 0.0;
    w.player.hp = 100.0;
    dummy(&mut w, vec2(14.0, 0.0));
    tap(&mut w, LIGHT, 40);
    assert!(w.player.hp > 100.0);
    assert_eq!(w.player.ward, 0.0);
}

// ---------------------------------------------------------------------------
// Resistências: Fogo, Sangue, Veneno
// ---------------------------------------------------------------------------

#[test]
fn fire_res_reduces_bellows_and_bragar_fire_after_guard_capped_at_75_and_not_weapons() {
    // 1) Fole (linha de fogo: Burst::Fire).
    let bellows_fire = |guard: u32, fire_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        let mut stats = Vec::new();
        if guard > 0 {
            stats.push((Guard, guard));
        }
        if fire_res > 0 {
            stats.push((FireRes, fire_res));
        }
        if !stats.is_empty() {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &stats);
        }
        w.spawn(EnemyKind::Bellows, w.player.pos + vec2(30.0, 0.0));
        let def = w.data.enemy(EnemyKind::Bellows).clone();
        w.enemies[0].dir = vec2(-1.0, 0.0);
        w.enemies[0].show_trick(&def);
        wait_thorn_hit(&mut w, 200)
    };
    let base = bellows_fire(0, 0);
    assert!(base > 20.0, "Fole não acertou: {base}");
    close(bellows_fire(0, 400), base * 0.60);
    // Teto de 75%.
    close(bellows_fire(0, 950), base * 0.25);
    // Multiplica depois da Guarda: 1 - 0.50 = 0.50, depois × (1 - 0.75) = 0.125.
    close(bellows_fire(500, 950), base * 0.50 * 0.25);

    // 2) Bragar: Brasas (Embers) e Tremor da segunda fase (linhas de fogo).
    let bragar_fire = |mv: BossMove, fire_res: u32| {
        let mut w = enter_boss(Place::Forge, EnemyKind::Bragar);
        if fire_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(FireRes, fire_res)]);
        }
        let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar).unwrap();
        let boss = w.boss.as_mut().unwrap();
        boss.phase = 2;
        boss.begin(mv, body, &w.data);
        // Fica longe do tremor físico, e só entra no círculo de fogo depois que ele nasce.
        w.player.pos = body.pos + vec2(0.0, 120.0);
        for _ in 0..200 {
            w.step(&NONE);
            if !w.blood.thorns.is_empty() {
                break;
            }
        }
        assert!(!w.blood.thorns.is_empty(), "Bragar {mv:?} não marcou fogo");
        // Pega o círculo mais distante para ficar fora do tremor físico (58 px) do próprio Bragar.
        let spot = w.blood.thorns.last().unwrap().pos;
        w.player.pos = spot;
        let before = w.player.pool();
        for _ in 0..200 {
            let events = w.step(&NONE);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
                return before - w.player.pool();
            }
        }
        panic!("círculo de fogo de Bragar {mv:?} não acertou");
    };
    for mv in [BossMove::Embers, BossMove::Tremor] {
        let base = bragar_fire(mv, 0);
        assert!(base > 10.0 && base < 45.0, "{mv:?}: {base}");
        close(bragar_fire(mv, 500), base * 0.50);
    }

    // 3) Golpe de arma (Esqueleto) e tremor físico de Bragar não são reduzidos por FireRes.
    let mut w = knight(SwordId::VentoRaso);
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(FireRes, 750)]);
    close(skeleton_hit(&mut w), 24.0);

    let mut w = enter_boss(Place::Forge, EnemyKind::Bragar);
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(FireRes, 750)]);
    let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Bragar).unwrap();
    let pos = body.pos;
    w.boss.as_mut().unwrap().begin(BossMove::Tremor, body, &w.data);
    w.player.pos = pos + vec2(20.0, 0.0);
    let before = w.player.hp;
    for _ in 0..100 {
        let events = w.step(&NONE);
        if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
            break;
        }
    }
    close(before - w.player.hp, 48.0);
}

#[test]
fn blood_res_reduces_blood_circles_lances_and_dive_and_not_crescent_or_blade() {
    // 1) Lança de sangue do Acólito (ShotKind::Lance), inclusive bloqueada.
    let lance_hit = |guard: u32, blood_res: u32, block: bool| {
        let mut w = knight(SwordId::QuebraMuro);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        let mut stats = Vec::new();
        if guard > 0 {
            stats.push((Guard, guard));
        }
        if blood_res > 0 {
            stats.push((BloodRes, blood_res));
        }
        if !stats.is_empty() {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &stats);
        }
        w.spawn(EnemyKind::Acolyte, w.player.pos + vec2(50.0, 0.0));
        w.enemies[0].dir = vec2(-1.0, 0.0);
        w.enemies[0].state = EnemyState::Windup { left: 1 };
        let before = w.player.hp;
        let input = if block { GUARD } else { NONE };
        for _ in 0..80 {
            let events = w.step(&input);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. } | Event::Blocked)) {
                return before - w.player.hp;
            }
        }
        panic!("a lança não acertou");
    };
    let base = lance_hit(0, 0, false);
    assert!(base > 25.0);
    close(lance_hit(0, 400, false), base * 0.60);
    close(lance_hit(0, 950, false), base * 0.25);
    close(lance_hit(400, 500, false), base * 0.60 * 0.50);
    // Bloqueando com montante: reduz também o dano que atravessa o bloqueio.
    let blocked_base = lance_hit(0, 0, true);
    close(lance_hit(0, 500, true), blocked_base * 0.50);

    // 2) Círculos de Burst::Blood (Sumo Acólito e Jardineira).
    let blood_circle = |kind: EnemyKind, blood_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        if blood_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(BloodRes, blood_res)]);
        }
        w.spawn(kind, w.player.pos + vec2(60.0, 0.0));
        let def = w.data.enemy(kind).clone();
        w.enemies[0].show_trick(&def);
        wait_thorn_hit(&mut w, 200)
    };
    for kind in [EnemyKind::HighAcolyte, EnemyKind::Gardener] {
        let base = blood_circle(kind, 0);
        close(blood_circle(kind, 500), base * 0.50);
    }

    // 3) Mergulho de Akane (magia de sangue) reduz; Lâmina dela (golpe de arma) não reduz.
    let akane_move = |mv: BossMove, blood_res: u32| {
        let mut w = enter_boss(Place::Palace, EnemyKind::Akane);
        if blood_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(BloodRes, blood_res)]);
        }
        let body_pos = w.enemies.iter().find(|e| e.kind == EnemyKind::Akane).unwrap().pos;
        if mv == BossMove::Dive {
            w.blood.spill(body_pos);
            w.blood.spill(body_pos + vec2(40.0, 0.0));
            w.player.pos = body_pos + vec2(40.0, 0.0);
        } else {
            w.player.pos = body_pos + vec2(12.0, 0.0);
        }
        let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Akane).unwrap();
        let boss = w.boss.as_mut().unwrap();
        boss.phase = 2;
        boss.begin(mv, body, &w.data);
        let before = w.player.hp;
        for _ in 0..300 {
            let events = w.step(&NONE);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
                return before - w.player.hp;
            }
        }
        panic!("Akane {mv:?} não acertou");
    };
    let dive_base = akane_move(BossMove::Dive, 0);
    close(akane_move(BossMove::Dive, 500), dive_base * 0.50);
    let blade_base = akane_move(BossMove::Blade, 0);
    close(akane_move(BossMove::Blade, 750), blade_base);

    // 4) Crescente do Duelista (ShotKind::Crescent) não é sangue: BloodRes não reduz.
    let duelist_shot = |blood_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        if blood_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(BloodRes, blood_res)]);
        }
        w.spawn(EnemyKind::Duelist, w.player.pos + vec2(60.0, 0.0));
        let def = w.data.enemy(EnemyKind::Duelist).clone();
        w.enemies[0].dir = vec2(-1.0, 0.0);
        w.enemies[0].show_trick(&def);
        let before = w.player.hp;
        for _ in 0..160 {
            let events = w.step(&NONE);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
                return before - w.player.hp;
            }
        }
        panic!("crescente do duelista não acertou");
    };
    close(duelist_shot(750), duelist_shot(0));
}

#[test]
fn venom_res_slows_meter_reduces_sickness_and_venom_bursts_capped_at_75_and_not_physical_hits() {
    // 1) Medidor enche mais devagar na poça, no teto de 75%.
    let fill_in_puddle = |venom_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if venom_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, venom_res)]);
        }
        let pos = w.player.pos;
        w.venom.puddles.push(Puddle {
            pos,
            radius: 40.0,
            left: 1000,
        });
        run(&mut w, NONE, 60);
        w.player.venom
    };
    let base_fill = fill_in_puddle(0);
    close(fill_in_puddle(500), base_fill * 0.50);
    close(fill_in_puddle(950), base_fill * 0.25);

    // 2) Doença tira menos vida, no teto de 75%.
    let sickness_loss = |venom_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 400.0;
        w.player.hp = 400.0;
        if venom_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, venom_res)]);
        }
        (w.player.venom, w.player.sick) = (1.0, true);
        run(&mut w, NONE, 120);
        400.0 - w.player.hp
    };
    let base_drain = sickness_loss(0);
    close(sickness_loss(500), base_drain * 0.50);
    close(sickness_loss(950), base_drain * 0.25);

    // 3) Burst::Venom da Boticária: dano reduzido depois da Guarda (teto 75%) e medidor também.
    let apothecary_burst = |guard: u32, venom_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        let mut stats = Vec::new();
        if guard > 0 {
            stats.push((Guard, guard));
        }
        if venom_res > 0 {
            stats.push((VenomRes, venom_res));
        }
        if !stats.is_empty() {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &stats);
        }
        w.spawn(EnemyKind::Apothecary, w.player.pos + vec2(60.0, 0.0));
        w.enemies[0].state = EnemyState::Windup { left: 1 };
        let dmg = wait_thorn_hit(&mut w, 150);
        (dmg, w.player.venom)
    };
    let (base_dmg, base_venom) = apothecary_burst(0, 0);
    assert!(base_dmg > 20.0);
    assert!(base_venom > 0.30);
    let (res_dmg, res_venom) = apothecary_burst(400, 500);
    close(res_dmg, base_dmg * 0.60 * 0.50);
    close(res_venom, base_venom * 0.50);
    let (cap_dmg, cap_venom) = apothecary_burst(0, 950);
    close(cap_dmg, base_dmg * 0.25);
    close(cap_venom, base_venom * 0.25);

    // 4) Víbora: a mordida física não é reduzida por VenomRes, mas o veneno que ela põe sim.
    let viper_bite = |venom_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        if venom_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, venom_res)]);
        }
        w.spawn(EnemyKind::Viper, w.player.pos + vec2(9.0, 0.0));
        w.enemies[0].dir = vec2(-1.0, 0.0);
        w.enemies[0].submerged = false;
        w.enemies[0].state = EnemyState::Strike { left: 3 };
        let before = w.player.hp;
        w.step(&NONE);
        (before - w.player.hp, w.player.venom)
    };
    let (v_dmg0, v_ven0) = viper_bite(0);
    let (v_dmg1, v_ven1) = viper_bite(500);
    close(v_dmg1, v_dmg0);
    assert!(v_ven0 > 0.25);
    close(v_ven1, v_ven0 * 0.50);

    // 5) Sopro de Murasaki: dano e veneno reduzidos por VenomRes.
    let murasaki_breath = |venom_res: u32| {
        let mut w = enter_boss(Place::Nest, EnemyKind::Murasaki);
        if venom_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, venom_res)]);
        }
        let body_pos = w.enemies.iter().find(|e| e.kind == EnemyKind::Murasaki).unwrap().pos;
        w.player.pos = body_pos + vec2(60.0, 0.0);
        let body = w.enemies.iter_mut().find(|e| e.kind == EnemyKind::Murasaki).unwrap();
        body.dir = vec2(1.0, 0.0);
        let boss = w.boss.as_mut().unwrap();
        boss.begin(BossMove::Breath, body, &w.data);
        let before = w.player.hp;
        for _ in 0..300 {
            let events = w.step(&NONE);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
                return (before - w.player.hp, w.player.venom);
            }
        }
        panic!("sopro de Murasaki não acertou");
    };
    let (b_dmg0, b_ven0) = murasaki_breath(0);
    let (b_dmg1, b_ven1) = murasaki_breath(500);
    close(b_dmg1, b_dmg0 * 0.50);
    close(b_ven1, b_ven0 * 0.50);

    // 6) Especial e estouro final do Sapo de Esporos são reduzidos por VenomRes.
    let toad_spores = |venom_res: u32| {
        let mut w = knight(SwordId::VentoRaso);
        w.player.max_hp = 1000.0;
        w.player.hp = 1000.0;
        if venom_res > 0 {
            don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, venom_res)]);
        }
        w.spawn(EnemyKind::Toad, w.player.pos + vec2(15.0, 0.0));
        let def = w.data.enemy(EnemyKind::Toad).clone();
        w.enemies[0].show_trick(&def);
        let before = w.player.hp;
        for _ in 0..100 {
            let events = w.step(&NONE);
            if events.iter().any(|e| matches!(e, Event::PlayerHurt { .. })) {
                return before - w.player.hp;
            }
        }
        panic!("estouro do Sapo não acertou");
    };
    close(toad_spores(500), toad_spores(0) * 0.50);

    // 7) Golpe de arma de esqueleto não é reduzido por VenomRes.
    let mut w = knight(SwordId::VentoRaso);
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(VenomRes, 750)]);
    close(skeleton_hit(&mut w), 24.0);
}

// ---------------------------------------------------------------------------
// Stride (Velocidade de andar)
// ---------------------------------------------------------------------------

#[test]
fn stride_multiplies_only_walking_and_drinking_capped_at_25_not_dodge_or_lunges() {
    let walk_dist = |stride: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if stride > 0 {
            don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Stride, stride)]);
        }
        let start = w.player.pos.x;
        run(&mut w, WALK_RIGHT, 30);
        w.player.pos.x - start
    };
    let base_walk = walk_dist(0);
    close(base_walk, 40.0);
    close(walk_dist(150), base_walk * 1.15);
    // Teto de 25%.
    close(walk_dist(500), base_walk * 1.25);

    // Andando enquanto bebe um frasco.
    let drink_walk = |stride: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if stride > 0 {
            don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Stride, stride)]);
        }
        w.player.hp = 50.0;
        let start = w.player.pos.x;
        w.step(&DRINK_LIFE);
        run(&mut w, WALK_RIGHT, 20);
        assert!(matches!(w.player.action, Action::Drink { .. }));
        w.player.pos.x - start
    };
    close(drink_walk(0), 80.0 * DRINK_SPEED * (20.0 / TICK_RATE));
    close(drink_walk(200), drink_walk(0) * 1.20);

    // Esquiva: distância não muda.
    let dodge_dist = |stride: u32| {
        let mut w = knight(SwordId::VentoRaso);
        if stride > 0 {
            don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Stride, stride)]);
        }
        let start = w.player.pos.x;
        tap(&mut w, DODGE_RIGHT, 30);
        w.player.pos.x - start
    };
    close(dodge_dist(0), DODGE_DISTANCE);
    close(dodge_dist(250), DODGE_DISTANCE);

    // Avanços de golpe (leve de katana e pesado de rapieira): não mudam.
    let lunge_dist = |sword: SwordId, input: Input, stride: u32| {
        let mut w = knight(sword);
        if stride > 0 {
            don(&mut w, wear_item(Slot::Boot, Family::Wanderer), Rarity::Common, false, None, &[(Stride, stride)]);
        }
        let start = w.player.pos.x;
        tap(&mut w, input, 60);
        w.player.pos.x - start
    };
    close(lunge_dist(SwordId::VentoRaso, LIGHT, 250), lunge_dist(SwordId::VentoRaso, LIGHT, 0));
    close(lunge_dist(SwordId::Agulha, HEAVY, 250), lunge_dist(SwordId::Agulha, HEAVY, 0));
}

// ---------------------------------------------------------------------------
// Corpo Etéreo com Life, Ward, LifeHit e Mend
// ---------------------------------------------------------------------------

#[test]
fn ethereal_body_combinations_with_life_ward_life_hit_and_mend() {
    // 1) Corpo Etéreo + Life: vida continua 1, vida total cresce e escudo cresce junto.
    let mut w = knight(SwordId::VentoRaso);
    w.player.max_hp = 200.0;
    w.player.hp = 200.0;
    ethereal_body(&mut w, &[(Life, 200)]); // +20% Life
    assert_eq!((w.player.max_hp, w.player.hp), (1.0, 1.0));
    close(w.player.life_whole(), 240.0);
    close(w.player.max_ward, 240.0 * 1.30);

    // 2) Corpo Etéreo + Ward (e + Life): Ward multiplica o escudo da troca, vida fica 1.
    let glove = don(
        &mut w,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[(Ward, 250)], // +25% Ward
    );
    assert_eq!((w.player.max_hp, w.player.hp), (1.0, 1.0));
    let expected_ward = (240.0 * 0.15 * WARD_YIELD[0] + 240.0 * 0.85 * 1.30) * 1.25;
    close(w.player.max_ward, expected_ward);

    // `trade_with` continua batendo com Corpo Etéreo + Life + Ward.
    let gear = w.player.gear_by(glove).unwrap().clone();
    let shown = w.player.trade_with(&gear, &w.data.loot);
    assert!(w.take_off(Slot::Glove));
    let bare = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
    assert!(w.wear(glove));
    let worn = (w.player.life_whole() - w.player.max_hp, w.player.max_ward);
    close(shown.0, worn.0 - bare.0);
    close(shown.1, worn.1 - bare.1);

    // 3) Corpo Etéreo + LifeHit + Mend: acertar não enche o escudo nem passa de 1 de vida.
    don(&mut w, wear_item(Slot::Belt, Family::Wanderer), Rarity::Common, false, None, &[(Mend, 500)]);
    arm(&mut w, 0, SwordId::VentoRaso, &[(LifeHit, 40), (Thirst, 30)]);
    w.player.ward = w.player.max_ward;
    // Um golpe de esqueleto abre a espera do escudo.
    skeleton_hit(&mut w);
    run(&mut w, NONE, 60);
    let ward_after_hit = w.player.ward;
    assert!(ward_after_hit < w.player.max_ward);
    let at = dummy(&mut w, vec2(14.0, 0.0));
    w.enemies[at].hp = 1.0;
    let events = tap(&mut w, LIGHT, 40);
    assert!(!hits(&events).is_empty());
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, ward_after_hit);

    // 4) Corpo Etéreo + Mend: frasco de vida é recusado e gota de vida não enche escudo.
    let events = w.step(&DRINK_LIFE);
    assert!(events.contains(&Event::FlaskRefused(FlaskKind::Life)));
    assert_eq!(w.player.flasks[FlaskKind::Life.index()].uses, FLASK_USES);
    w.let_fall(Prize::Orb, w.player.pos);
    run(&mut w, NONE, 40);
    assert_eq!(w.player.hp, 1.0);
    close(w.player.ward, ward_after_hit);
    assert!((w.player.ward_waits() as f32) < WARD_WAIT_S * TICK_RATE);
}

// ---------------------------------------------------------------------------
// Trocar armas, vestir, tirar, melhorar na Forja e mudar no meio do golpe
// ---------------------------------------------------------------------------

#[test]
fn swapping_weapons_and_changing_or_upgrading_gear_never_creates_resources() {
    let mut w = knight(SwordId::VentoRaso);
    w.player.max_hp = 200.0;
    w.player.hp = 200.0;
    let helm = don(
        &mut w,
        wear_item(Slot::Helm, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[(Life, 100), (Ward, 200), (Mana, 150)],
    );
    let belt = don(
        &mut w,
        wear_item(Slot::Belt, Family::Wanderer),
        Rarity::Common,
        false,
        None,
        &[(Breath, 100)],
    );
    arm(&mut w, 0, SwordId::VentoRaso, &[(Mana, 300), (Ward, 200)]);
    arm(&mut w, 1, SwordId::Agulha, &[]);
    // Deixa os quatro recursos abaixo do máximo, com espera no escudo.
    w.player.ward = w.player.max_ward;
    skeleton_hit(&mut w);
    run(&mut w, NONE, 60);
    w.player.hp = 90.0;
    w.player.ward = 15.0;
    w.player.mana = 60.0;
    w.player.stamina = 40.0;
    let (hp0, ward0, mana0) = (w.player.hp, w.player.ward, w.player.mana);
    let max_mana_with = w.player.max_mana;
    let max_ward_with = w.player.max_ward;

    // Trocar de arma ida e volta 50 vezes nunca cria nada nem acumula erro.
    for _ in 0..50 {
        w.step(&SWAP);
        assert!(w.player.hp <= hp0);
        assert!(w.player.ward <= ward0);
        assert!(w.player.mana <= mana0 + 2.0); // tolera só a regeneração natural de passos
        assert!(w.player.stamina <= w.player.max_stamina);
    }
    close(w.player.max_mana, max_mana_with);
    close(w.player.max_ward, max_ward_with);
    close(w.player.hp, hp0);
    close(w.player.ward, ward0);

    // Com mana acima do máximo da outra arma: só corta no teto e nunca devolve ao voltar.
    w.player.mana = max_mana_with;
    let plain_max = max_mana_with - 30.0;
    w.step(&SWAP);
    close(w.player.max_mana, plain_max);
    close(w.player.mana, plain_max);
    w.step(&SWAP);
    close(w.player.max_mana, max_mana_with);
    close(w.player.mana, plain_max + PER_STEP_MANA);

    // Vestir e tirar peças nunca cria vida, escudo, mana nem fôlego.
    w.player.hp = 80.0;
    w.player.ward = 10.0;
    w.player.mana = 50.0;
    w.player.stamina = 40.0;
    for _ in 0..10 {
        assert!(w.take_off(Slot::Helm));
        assert!(w.take_off(Slot::Belt));
        assert!(w.wear(helm));
        assert!(w.wear(belt));
        assert!(w.player.hp <= 80.0);
        assert!(w.player.ward <= 10.0);
        assert!(w.player.mana <= 50.0);
        assert!(w.player.stamina <= 40.0);
    }

    // Melhorar peça vestida e arma na mão na Forja até Celestial nunca cria recursos.
    let weapon_id = w.player.gear_of(SwordId::VentoRaso).unwrap().id;
    w.player.workshop.fragments = 100_000;
    w.player.hp = 80.0;
    w.player.ward = 10.0;
    w.player.mana = 50.0;
    w.player.stamina = 40.0;
    let (before_hp_max, before_ward_max, before_mana_max, before_stam_max) = (
        w.player.max_hp,
        w.player.max_ward,
        w.player.max_mana,
        w.player.max_stamina,
    );
    for _ in 0..6 {
        assert!(w.upgrade(helm));
        assert!(w.upgrade(belt));
        assert!(w.upgrade(weapon_id));
        assert!(w.player.hp <= 80.0);
        assert!(w.player.ward <= 10.0);
        assert!(w.player.mana <= 50.0);
        assert!(w.player.stamina <= 40.0);
    }
    assert!(w.player.max_hp >= before_hp_max);
    assert!(w.player.max_ward > before_ward_max);
    assert!(w.player.max_mana >= before_mana_max);
    assert!(w.player.max_stamina >= before_stam_max);
}

#[test]
fn changing_a_piece_mid_attack_keeps_the_starting_strength_and_fills_nothing() {
    let mut w = knight(SwordId::QuebraMuro);
    let light_s = w.data.sword(SwordId::QuebraMuro).light_s;
    let glove = don(
        &mut w,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[(Edge, 200), (ManaHit, 300), (LifeHit, 20)],
    );
    let helm = don(
        &mut w,
        wear_item(Slot::Helm, Family::Wanderer),
        Rarity::Common,
        false,
        None,
        &[(Mana, 200), (Life, 100)],
    );
    w.player.strength = 1000;
    w.player.hp = 50.0;
    w.player.ward = 0.0;
    w.player.mana = 10.0;
    dummy(&mut w, vec2(18.0, 0.0));

    // Começa o golpe com a luva vestida; na preparação, tira a luva e veste o elmo de novo.
    w.step(&LIGHT);
    assert!(matches!(w.player.action, Action::Attack(_)));
    let (hp_mid, ward_mid, mana_mid) = (w.player.hp, w.player.ward, w.player.mana);
    assert!(w.take_off(Slot::Glove));
    assert!(w.take_off(Slot::Helm));
    assert!(w.wear(helm));
    assert!(w.player.hp <= hp_mid);
    assert!(w.player.ward <= ward_mid);
    assert!(w.player.mana <= mana_mid);

    let before = w.steps;
    let events = run(&mut w, NONE, 60);
    let dealt = hits(&events)[0];
    let regen = (w.steps - before) as f32 * PER_STEP_MANA;
    // O golpe terminou com o ManaHit (+30%) e LifeHit (2%) que tinha ao começar.
    close(w.player.mana - mana_mid - regen, MANA_PER_LIGHT_S * light_s * 1.30);
    close(w.player.hp - hp_mid, w.player.max_hp * 0.02 * light_s);

    // Conferência do dano com a luva vestida do começo ao fim.
    let mut w2 = knight(SwordId::QuebraMuro);
    don(
        &mut w2,
        wear_item(Slot::Glove, Family::Wanderer),
        Rarity::Common,
        true,
        None,
        &[(Edge, 200), (ManaHit, 300), (LifeHit, 20)],
    );
    w2.player.strength = 1000;
    dummy(&mut w2, vec2(18.0, 0.0));
    let expected_dealt = hits(&tap(&mut w2, LIGHT, 60))[0];
    assert_eq!(dealt, expected_dealt);
    let _ = glove;
}
