mod common;
use common::*;
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::{Affix, AffixKind, Family, Gear, GearId, Slot};
use laminas_core::lands::{Place, Realm};
use laminas_core::loot::{CharmKind, Prize, Rarity, Reward, Treasure};
use laminas_core::save::{SaveError, from_text, to_text};
use laminas_core::workshop::Item;
use laminas_core::world::{Event, World};

fn item(slot: Slot, family: Family) -> Item {
    if slot == Slot::Amulet {
        Item::Amulet(CharmKind::of(family.realm().unwrap()).next().unwrap())
    } else {
        Item::Wear(slot, family)
    }
}

fn give(w: &mut World, item: Item, r: Rarity) -> GearId {
    let mut gear = w.roll_gear(item, r);
    // As etéreas têm os testes delas em `ward.rs`.
    gear.ethereal = false;
    let id = gear.id;
    w.collect_gear(gear, &mut vec![]);
    id
}

#[test]
fn wearing_never_heals() {
    let mut w = game(ClassId::Knight, 1);
    let [small, big] = [Rarity::Common, Rarity::Celestial]
        .map(|r| [Slot::Helm, Slot::Belt].map(|s| give(&mut w, item(s, Family::Forge), r)));
    let minimum = (w.player.max_hp, w.player.max_stamina);
    for factor in [1., 0.5, 0.] {
        for id in big {
            assert!(w.wear(id));
        }
        w.player.hp = (w.player.max_hp * factor).max(1.);
        w.player.stamina = (w.player.max_stamina * factor).max(1.);
        let expected = (w.player.hp.min(minimum.0), w.player.stamina.min(minimum.1));
        for ids in [small, big].into_iter().cycle().take(200) {
            for id in ids {
                assert!(w.wear(id));
            }
            assert_eq!((w.player.hp, w.player.stamina), expected);
        }
    }
}

#[test]
fn each_slot_takes_only_its_kind() {
    let mut w = game(ClassId::Knight, 1);
    assert!(!w.wear(w.player.gear()[0].id));
    assert!(!w.wear(999));
    for slot in Slot::ALL {
        assert!(w.player.worn(slot).is_none());
        let id = give(&mut w, item(slot, Family::Forge), Rarity::Common);
        assert_eq!(w.player.worn(slot).unwrap().id, id);
        assert!(!w.player.equip_gear(0, id));
    }
    assert_eq!(w.player.set(Realm::Forge), 6);
}

#[test]
fn an_empty_slot_is_filled_on_pickup_and_a_full_one_is_not() {
    let mut w = game(ClassId::Knight, 1);
    for slot in Slot::ALL {
        let [a, b] =
            [Rarity::Common, Rarity::Celestial].map(|r| give(&mut w, item(slot, Family::Forge), r));
        assert!(w.player.wears(a) && !w.player.wears(b));
        assert!(w.take_off(slot) && !w.take_off(slot));
        assert!(w.wear(b) && w.player.wears(b));
    }
}

#[test]
fn worn_affixes_always_count_and_sword_affixes_only_in_hand() {
    let mut w = arena(SwordId::Agulha);
    for (id, kind, value) in [
        (1, item(Slot::Glove, Family::Forge), 10),
        (2, Item::Weapon(SwordId::Agulha), 50),
        (3, Item::Weapon(SwordId::VentoRaso), 70),
    ] {
        let mut g = Gear::plain(id, kind, Rarity::Common);
        g.affixes.push(Affix {
            kind: AffixKind::Edge,
            tier: 1,
            value,
        });
        w.collect_gear(g, &mut vec![]);
    }
    for (id, edge) in [(2, 0.05), (3, 0.07)] {
        assert!(w.player.equip_gear(0, id));
        assert!((w.player.stat(AffixKind::Edge) - 0.02 - edge).abs() < 1e-6);
        assert_eq!(w.player.bonus.sheet.get(AffixKind::Edge), 0.02);
    }
}

#[test]
fn sets_count_six_slots() {
    for realm in Realm::ALL {
        let mut w = game(ClassId::Knight, 1);
        let other = if realm == Realm::Forge {
            Realm::Blood
        } else {
            Realm::Forge
        };
        for (i, s) in Slot::ALL.into_iter().enumerate() {
            let r = if i < 4 { realm } else { other };
            w.collect_gear(
                Gear::plain(10 + i as u32, item(s, Family::of(Some(r))), Rarity::Common),
                &mut vec![],
            );
            assert_eq!(w.player.set(realm), (i + 1).min(4));
            let b = w.player.bonus;
            assert_eq!(
                (b.sparks, b.feast, b.venom),
                (
                    i >= 3 && realm == Realm::Forge,
                    i >= 3 && realm == Realm::Blood,
                    i >= 3 && realm == Realm::Venom
                )
            );
            if i == 1 {
                let pair = match realm {
                    Realm::Forge => b.sheet.get(AffixKind::Guard),
                    Realm::Blood => b.sheet.get(AffixKind::Edge) - 0.01,
                    Realm::Venom => b.sheet.get(AffixKind::Breath),
                };
                assert!(
                    (pair
                        - match realm {
                            Realm::Forge => 0.04,
                            Realm::Blood => 0.03,
                            Realm::Venom => 8.,
                        })
                    .abs()
                        < 1e-6
                );
            }
        }
        assert_eq!(w.player.set(other), 2);
    }
}

#[test]
fn worn_and_favorite_pieces_are_never_recycled() {
    let mut w = game(ClassId::Knight, 1);
    for slot in Slot::ALL {
        let [a, b, c] = [0; 3].map(|_| give(&mut w, item(slot, Family::Blood), Rarity::Common));
        w.player.toggle_favorite(b);
        for id in [a, b] {
            assert!(w.player.recycle_pieces(&[id]).is_none());
        }
        assert_eq!(w.player.leftovers(), [c]);
        assert_eq!(w.player.recycle().copies, 1);
        assert!(w.player.wears(a) && w.player.favorite(b));
    }
}

#[test]
fn the_last_amulet_of_a_kind_stays_and_armor_does_not_need_to() {
    let mut w = game(ClassId::Knight, 1);
    for slot in Slot::ALL {
        let id = give(&mut w, item(slot, Family::Blood), Rarity::Rare);
        assert!(w.take_off(slot));
        assert_eq!(
            w.player.recycle_pieces(&[id]).is_none(),
            slot == Slot::Amulet
        );
    }
}

#[test]
fn the_first_amulet_cannot_be_scrapped_or_refused() {
    let mut w = inside(Place::Forge, ClassId::Knight, 1);
    w.enemies.retain(|e| e.kind == EnemyKind::Bragar);
    w.enemies[0].hp = 0.;
    let t = w
        .step(&NONE)
        .into_iter()
        .find_map(|e| {
            if let Event::Treasure(t) = e {
                Some(t)
            } else {
                None
            }
        })
        .unwrap();
    let reward = t.rewards[1];
    assert!(matches!(reward.item, Item::Amulet(_)) && reward.first);
    let g = w.roll_gear(reward.item, Rarity::Rare);
    w.let_fall(Prize::Gear(g.clone()), w.player.pos);
    assert!(w.can_scrap(w.drops.last().unwrap()));
    let mut other = game(ClassId::Knight, 1);
    other.let_fall(Prize::Gear(g), other.player.pos);
    assert!(!other.can_scrap(&other.drops[0]));
    give(&mut w, reward.item, Rarity::Common);
    assert_eq!(w.refuse(&t, &[1]).copies, 0);
    assert!(w.player.gear_by(reward.piece).is_some());
}

#[test]
fn chest_pieces_are_worn_only_when_it_closes() {
    let mut w = inside(Place::Forge, ClassId::Knight, 1);
    let hands = w.player.equipped;
    w.enemies.retain(|e| e.kind == EnemyKind::Bragar);
    w.enemies[0].hp = 0.;
    let t = w
        .step(&NONE)
        .into_iter()
        .find_map(|e| {
            if let Event::Treasure(t) = e {
                Some(t)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(w.player.equipped, hands);
    assert!(w.player.worn(Slot::Amulet).is_none());
    let again = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert!(again.player.worn(Slot::Amulet).is_none());
    let best = t
        .rewards
        .iter()
        .filter(|r| matches!(r.item, Item::Amulet(_)))
        .map(|r| r.rarity)
        .max()
        .unwrap();
    w.refuse(&t, &[]);
    assert_eq!(w.player.worn(Slot::Amulet).unwrap().rarity, best);
    assert!(w.take_off(Slot::Amulet));
    assert_eq!(w.refuse(&t, &[0, 1, 2, 3, 4]).copies, 0);
    assert!(w.player.worn(Slot::Amulet).is_none());
}

/// As armas do baú disputam a mão vazia: fica a que bate mais. A força só compara cópias da mesma
/// arma, então aqui ela apontaria outra.
#[test]
fn an_empty_hand_takes_the_strongest_weapon_of_the_chest() {
    let mut w = game(ClassId::Ronin, 1);
    let free = w.player.equipped.iter().position(|h| h.is_none()).expect("sem mão livre");
    let held = w.player.equipped;
    let mut rewards = Vec::new();
    for (i, id) in SwordId::ALL.into_iter().filter(|id| !held.contains(&Some(*id))).enumerate() {
        let g = w.roll_at(Item::Weapon(id), Rarity::Rare, None, [20, 30, 10][i % 3]);
        rewards.push(Reward { piece: g.id, item: g.item, rarity: g.rarity, lucky: false, first: false });
        w.collect_gear(g, &mut Vec::new());
    }
    // Fora do baú, a primeira delas já teria ido para a mão.
    w.player.equipped = held;
    let top = |by: &dyn Fn(&Gear) -> f32| {
        let pieces = rewards.iter().map(|r| w.player.gear_by(r.piece).unwrap());
        pieces.max_by(|a, b| by(a).total_cmp(&by(b))).unwrap().sword()
    };
    let best = top(&|g| g.pace(&w.data, 0.0));
    assert_ne!(best, top(&|g| g.strength()));
    let t = Treasure { boss: EnemyKind::Bragar, rewards, orbs: Vec::new(), fragments: 0 };
    w.refuse(&t, &[]);
    assert_eq!(w.player.equipped[free], best);
}

#[test]
fn wearing_while_down_changes_nothing_vital() {
    let mut w = game(ClassId::Knight, 1);
    w.player.hp = 0.;
    w.player.action = laminas_core::player::Action::Dead;
    let id = give(&mut w, item(Slot::Helm, Family::Blood), Rarity::Rare);
    assert!(w.take_off(Slot::Helm) && w.wear(id));
    assert_eq!(w.player.hp, 0.);
    assert!(!w.player.alive());
    assert!(w.player.wears(id));
}

#[test]
fn everything_worn_survives_closing_the_game() {
    let mut w = game(ClassId::Knight, 1);
    for s in Slot::ALL {
        give(&mut w, item(s, Family::Venom), Rarity::Mythic);
    }
    let after = from_text(&to_text(&w), data(), all_lands()).unwrap();
    for s in Slot::ALL {
        assert_eq!(after.player.worn(s), w.player.worn(s));
    }
    assert_eq!(after.player.bonus, w.player.bonus);
}

#[test]
fn impossible_wear_is_refused() {
    let mut w = game(ClassId::Knight, 1);
    let mut helm = Gear::plain(42, item(Slot::Helm, Family::Blood), Rarity::Mythic);
    helm.affixes.push(Affix {
        kind: AffixKind::Life,
        tier: 1,
        value: 20,
    });
    w.collect_gear(helm, &mut vec![]);
    let text = to_text(&w);
    assert!(from_text(&text, data(), all_lands()).is_ok());
    for (old, new) in [
        ("Helm", "Belt"),
        ("Some(42)", "Some(99)"),
        ("kind: Life", "kind: Edge"),
        ("effect: None", "effect: Some(Echo)"),
        ("id: 42,", "id: 0,"),
    ] {
        let (start, piece) = text.split_at(text.find("id: 42,").unwrap());
        let broken = if old == "Some(42)" {
            text.replace(old, new)
        } else {
            format!("{start}{}", piece.replacen(old, new, 1))
        };
        assert_ne!(broken, text);
        assert!(
            matches!(
                from_text(&broken, data(), all_lands()),
                Err(SaveError::Unreadable(_))
            ),
            "{new}"
        );
    }
}

#[test]
fn changing_outfit_does_not_change_a_swing_in_progress() {
    let damage = |remove: bool| {
        let mut w = arena(SwordId::VentoRaso);
        w.collect_gear(
            Gear::plain(10, Item::Amulet(CharmKind::Fang), Rarity::Celestial),
            &mut vec![],
        );
        dummy(&mut w, laminas_core::math::vec2(15., 0.));
        w.step(&LIGHT);
        if remove {
            assert!(w.take_off(Slot::Amulet));
        }
        let first = hits(&run(&mut w, NONE, 60))[0];
        let next = hits(&tap(&mut w, LIGHT, 60))[0];
        (first, next)
    };
    let (held, removed) = (damage(false), damage(true));
    assert_eq!(held.0, removed.0);
    assert!(held.1 > removed.1);
}

#[test]
fn kept_rewards_fill_slots_by_grade_after_refusals() {
    let mut w = game(ClassId::Knight, 1);
    // Um anel nunca nasce etéreo, e a etérea do baú não é vestida sozinha.
    let ring = item(Slot::Ring, Family::Forge);
    let rewards = [Rarity::Common, Rarity::Rare, Rarity::Epic].map(|r| w.grant(ring, r, false));
    assert!(rewards.iter().all(|r| !r.first));
    let chest = laminas_core::loot::Treasure {
        orbs: vec![],
        boss: EnemyKind::Bragar,
        rewards: rewards.to_vec(),
        fragments: 0,
    };
    assert_eq!(w.refuse(&chest, &[2]).copies, 1);
    assert!(w.player.wears(rewards[1].piece));
    assert!(w.player.gear_by(rewards[2].piece).is_none());
    w.player.workshop.fragments = 100;
    let hp = w.player.hp;
    assert!(w.upgrade(rewards[1].piece));
    assert_eq!(w.player.worn(Slot::Ring).unwrap().rarity, Rarity::Epic);
    assert_eq!(w.player.hp, hp);
}

#[test]
fn powers_and_affixes_stack_in_points_or_fractions() {
    use AffixKind::*;
    let mut w = arena(SwordId::VentoRaso);
    for (slot, stats) in [
        (Slot::Helm, [(Life, 30), (Thirst, 10)]),
        (Slot::Glove, [(Edge, 10), (Weight, 20)]),
        (Slot::Belt, [(Breath, 20), (Guard, 10)]),
        (Slot::Boot, [(Light, 10), (Rhythm, 10)]),
        (Slot::Ring, [(Keen, 10), (Luck, 30)]),
        (Slot::Amulet, [(Mend, 20), (Life, 20)]),
    ] {
        let item = if slot == Slot::Amulet {
            Item::Amulet(CharmKind::Heart)
        } else {
            item(slot, Family::Wanderer)
        };
        let mut g = Gear::plain(slot as u32, item, Rarity::Uncommon);
        g.affixes.extend(stats.map(|(kind, value)| Affix {
            kind,
            tier: 1,
            value,
        }));
        w.collect_gear(g, &mut vec![]);
    }
    let b = w.player.bonus;
    // A vida fixa é a dos poderes; os dois status de vida somam 5%.
    assert_eq!(b.hp, 12. + w.data.loot.charm(CharmKind::Heart).powers[1]);
    assert_eq!(b.thirst, 0.);
    for (kind, expected) in [
        (Life, 0.05),
        (Thirst, 0.01),
        (Breath, 11.),
        (Edge, 0.025),
        (Weight, 0.02),
        (Guard, 0.01),
        (Light, 0.03),
        (Rhythm, 0.01),
        (Keen, 0.02),
        (Luck, 0.03),
        (Mend, 0.02),
    ] {
        let actual = w.player.stat(kind);
        assert!((actual - expected).abs() < 1e-6, "{kind:?} {actual} != {expected}");
    }
    w.player.stamina = 0.;
    run(&mut w, NONE, 30);
    let quick = w.player.stamina;
    w.take_off(Slot::Boot);
    w.player.stamina = 0.;
    run(&mut w, NONE, 30);
    assert!((quick - w.player.stamina * 1.01).abs() < 1e-4);
}

#[test]
fn sword_and_ring_share_one_critical_roll() {
    let mut w = arena(SwordId::VentoRaso);
    // Com o 1% do anel, 60%. Dois sorteios à parte dariam perto de 51%.
    for (id, item, value) in [
        (0, Item::Weapon(SwordId::VentoRaso), 290),
        (1, item(Slot::Ring, Family::Forge), 300),
    ] {
        let mut g = Gear::plain(id, item, Rarity::Common);
        g.affixes.push(Affix {
            kind: AffixKind::Keen,
            tier: 1,
            value,
        });
        w.collect_gear(g, &mut vec![]);
    }
    let mut crits = 0;
    for _ in 0..2_000 {
        w.step(&LIGHT);
        let laminas_core::player::Action::Attack(attack) = &w.player.action else {
            panic!()
        };
        crits += usize::from(attack.crit);
        run(&mut w, NONE, 60);
    }
    assert!((1140..=1260).contains(&crits), "{crits}");
}
