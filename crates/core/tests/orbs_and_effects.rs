//! Erros que a revisão dos status e dos orbes achou: cada um tem aqui a luta que o mostrava.

mod common;

use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::enemy::EnemyState;
use laminas_core::gear::{Affix, AffixKind, Family, Gear, Slot};
use laminas_core::loot::Rarity;
use laminas_core::math::{Dir8, vec2};
use laminas_core::modifier::ModId;
use laminas_core::orb::{OrbKind, OrbRefusal};
use laminas_core::skill::SkillId;
use laminas_core::workshop::Item;
use laminas_core::world::{Echo, Event, World};

#[test]
fn modifier_dots_do_not_crit() {
    for (mod_id, echo_kind) in [
        (ModId::Brasa, Echo::Ember),
        (ModId::Peconha, Echo::Venom),
        (ModId::Sangria, Echo::Blood),
    ] {
        let (mut dot_crit, mut dot_norm) = (None, None);
        for seed in 1..60u64 {
            let mut w = World::arena(data(), ClassId::Ronin, SwordId::VentoRaso, seed);
            w.player.facing = Dir8::Right;
            equip_skill(&mut w, SkillId::Roda);
            w.player.loadout.fits[0].effect = Some(mod_id);
            let mut ring = Gear::plain(99, Item::Wear(Slot::Ring, Family::Blood), Rarity::Mythic);
            ring.level = 30;
            ring.affixes.push(Affix { kind: AffixKind::Keen, tier: 5, value: 500 });
            ring.affixes.push(Affix { kind: AffixKind::Cruel, tier: 5, value: 300 });
            let mut ev = Vec::new();
            w.collect_gear(ring, &mut ev);
            let id = ev.iter().find_map(|e| match *e { Event::Taken { gear, .. } => Some(gear), _ => None }).unwrap();
            assert!(w.wear(id));

            let eid = w.spawn(EnemyKind::Bragar, w.player.pos + vec2(14.0, 0.0));
            let foe = w.enemies.iter_mut().find(|e| e.id == eid).unwrap();
            foe.hp = 10_000.0;
            foe.posture = 10_000.0;
            foe.state = EnemyState::Recover { left: 10_000 };

            let (mut was_crit, mut dot) = (false, 0);
            for step in 0..360 {
                for e in w.step(if step == 0 { &SKILL } else { &NONE }) {
                    match e {
                        Event::Hit { crit, .. } => was_crit = crit,
                        Event::Echo { amount, echo, .. } if echo == echo_kind => dot += amount,
                        _ => {}
                    }
                }
            }
            if was_crit { dot_crit = Some(dot); } else { dot_norm = Some(dot); }
            if dot_crit.is_some() && dot_norm.is_some() { break; }
        }
        assert_eq!(dot_crit, dot_norm, "{mod_id:?} DoT scaled with crit");
    }
}

#[test]
fn venom_doses_pulse_under_continuous_attacks() {
    let mut w = World::arena(data(), ClassId::Ronin, SwordId::Presa, 1);
    w.player.facing = Dir8::Right;
    let eid = w.spawn(EnemyKind::Bragar, w.player.pos + vec2(16.0, 0.0));
    let foe = w.enemies.iter_mut().find(|e| e.id == eid).unwrap();
    foe.hp = 10_000.0;
    foe.posture = 10_000.0;

    let mut venom_ticks = 0;
    for _ in 0..180 {
        if let Some(e) = w.enemies.iter_mut().find(|e| e.id == eid) {
            e.pos = w.player.pos + vec2(16.0, 0.0);
            e.state = EnemyState::Recover { left: 10_000 };
        }
        for ev in w.step(&LIGHT) {
            if matches!(ev, Event::Echo { echo: Echo::Venom, .. }) {
                venom_ticks += 1;
            }
        }
    }
    assert!(venom_ticks > 0, "got 0 poison ticks in 3s of continuous Presa attacks");
}

#[test]
fn curse_refused_on_armor_without_free_affixes() {
    let mut w = arena(SwordId::VentoRaso);
    let mut helm = Gear::plain(1, Item::Wear(Slot::Helm, Family::Forge), Rarity::Common);
    helm.affixes.push(Affix { kind: AffixKind::Life, tier: 1, value: 20 });
    helm.sealed = Some(AffixKind::Life);
    let mut ev = Vec::new();
    w.collect_gear(helm, &mut ev);
    let id = ev.iter().find_map(|e| match *e { Event::Taken { gear, .. } => Some(gear), _ => None }).unwrap();
    w.player.orbs.add(OrbKind::Curse, 1);

    assert_eq!(w.orb_fits(OrbKind::Curse, id, None), Err(OrbRefusal::NothingChanges));
}

#[test]
fn seal_none_refused_when_only_affix_already_sealed_and_cursed_has_no_choices() {
    let mut w = arena(SwordId::VentoRaso);
    let mut ring = Gear::plain(1, Item::Wear(Slot::Ring, Family::Blood), Rarity::Common);
    ring.affixes.push(Affix { kind: AffixKind::Keen, tier: 1, value: 10 });
    ring.sealed = Some(AffixKind::Keen);
    let mut ev = Vec::new();
    w.collect_gear(ring, &mut ev);
    let id = ev.iter().find_map(|e| match *e { Event::Taken { gear, .. } => Some(gear), _ => None }).unwrap();
    w.player.orbs.add(OrbKind::Seal, 1);

    assert_eq!(w.orb_fits(OrbKind::Seal, id, None), Err(OrbRefusal::NothingChanges));
    assert_eq!(w.orb_would_fit(OrbKind::Seal, id, None), Err(OrbRefusal::NothingChanges));
}

#[test]
fn den_champion_triggers_thirst_heal() {
    let mut w = arena(SwordId::VentoRaso);
    w.player.level = 30;
    let mut helm = Gear::plain(1, Item::Wear(Slot::Helm, Family::Forge), Rarity::Mythic);
    helm.level = 30;
    helm.affixes.push(Affix { kind: AffixKind::Thirst, tier: 5, value: 30 });
    let mut ev = Vec::new();
    w.collect_gear(helm, &mut ev);
    let id = ev.iter().find_map(|e| match *e { Event::Taken { gear, .. } => Some(gear), _ => None }).unwrap();
    assert!(w.wear(id));

    w.player.hp = w.player.max_hp * 0.5;
    w.spawn_champion(EnemyKind::Wolf, w.player.pos + vec2(30.0, 0.0), 0);
    w.enemies.last_mut().unwrap().hp = 0.0;
    let ev = w.step(&NONE);
    assert!(ev.iter().any(|e| matches!(e, Event::Healed { .. })), "events={ev:?}");
}
