//! Peças guardadas, economia e recompensas da Forja das Memórias.
mod common;
use common::*;
use laminas_core::blades::{Blade, EDGE};
use laminas_core::data::{ClassId, EnemyKind, SwordId};
use laminas_core::gear::GearId;
use laminas_core::lands::Place;
use laminas_core::lands::Realm;
use laminas_core::loot::{Charm, CharmKind, Rarity, Reward, Treasure};
use laminas_core::save::{from_text, to_text};
use laminas_core::workshop::{Item, Piece, Salvage, Upgrade, promotion_chance};
use laminas_core::world::{Event, World};

const SWORD: SwordId = SwordId::VentoRaso;
const HEART: CharmKind = CharmKind::Heart;

/// Guarda uma peça e devolve o número dela.
fn piece(w: &mut World, id: SwordId, rarity: Rarity) -> GearId {
    let mut events = Vec::new();
    w.collect_blade(Blade { id, rarity }, &mut events);
    events
        .iter()
        .find_map(|e| match e {
            Event::Armed { gear, .. } => Some(*gear),
            _ => None,
        })
        .unwrap()
}

/// Uma partida com as três espadas iniciais, uma peça comum de cada, e a primeira na mão.
fn three_swords() -> World {
    let mut w = game(ClassId::Ronin, 1);
    piece(&mut w, SwordId::Agulha, Rarity::Common);
    piece(&mut w, SwordId::QuebraMuro, Rarity::Common);
    w
}

fn charm_piece(rarity: Rarity, index: u32) -> Piece {
    Piece::Charm {
        kind: HEART,
        rarity,
        index,
    }
}

#[test]
fn the_piece_in_hand_counts_and_not_the_best_one() {
    let mut w = arena(SWORD);
    assert_eq!(w.player.gear_of(SWORD), None);
    assert_eq!(
        (w.player.edge(SWORD), w.player.rarity(SWORD)),
        (1.0, Rarity::Common)
    );
    let best = piece(&mut w, SWORD, Rarity::Celestial);
    let common = piece(&mut w, SWORD, Rarity::Common);
    assert_eq!(w.player.gear_of(SWORD).unwrap().id, best);
    assert!(w.player.equip_gear(0, common));
    assert_eq!(w.player.gear_of(SWORD).unwrap().id, common);
    assert_eq!(w.player.edge(SWORD), 1.0);
    assert!(!w.player.equip_gear(0, 999), "peça que não existe");
}

#[test]
fn a_new_copy_never_takes_the_place_of_the_one_in_use() {
    let mut w = three_swords();
    let first = w.player.gear_of(SWORD).unwrap().id;
    let better = piece(&mut w, SWORD, Rarity::Mythic);
    assert_ne!(first, better);
    assert_eq!(w.player.gear_of(SWORD).unwrap().id, first);
    assert_eq!(w.player.copies(SWORD, Rarity::Mythic), 1);
}

#[test]
fn a_weapon_remembers_its_last_piece() {
    let mut w = three_swords();
    let epic = piece(&mut w, SWORD, Rarity::Epic);
    let rare = piece(&mut w, SWORD, Rarity::Rare);
    assert!(w.player.equip_gear(0, rare));
    assert!(w.player.equip(0, SwordId::QuebraMuro));
    assert!(w.player.equip(0, SWORD));
    assert_eq!(w.player.gear_of(SWORD).unwrap().id, rare);
    // Sem ela na mão dá para reciclar a lembrada, e aí vale a de maior grau.
    assert!(w.player.equip(0, SwordId::QuebraMuro));
    assert!(w.player.recycle_pieces(&[Piece::Gear(rare)]).is_some());
    assert_eq!(w.player.gear_of(SWORD).unwrap().id, epic);
}

#[test]
fn the_last_copy_the_favorites_and_the_hands_stay() {
    let mut w = three_swords();
    let spare = SwordId::QuebraMuro;
    assert!(!w.player.equipped.contains(&Some(spare)));
    let only = Piece::Gear(w.player.gear_of(spare).unwrap().id);
    assert!(w.player.protected(only), "única cópia");
    assert!(w.player.preview_pieces(&[only]).is_none());
    let second = Piece::Gear(piece(&mut w, spare, Rarity::Common));
    assert!(!w.player.protected(only) && !w.player.protected(second));
    assert!(w.player.preview_pieces(&[only, second]).is_none(), "todas");
    assert!(w.player.preview_pieces(&[second, second]).is_none());
    assert_eq!(w.player.preview_pieces(&[second]).unwrap().copies, 1);

    w.player.toggle_favorite(second);
    assert!(w.player.favorite(second) && w.player.protected(second));
    assert!(w.player.preview_pieces(&[second]).is_none());
    w.player.toggle_favorite(second);

    let hand = Piece::Gear(w.player.gear_of(SWORD).unwrap().id);
    piece(&mut w, SWORD, Rarity::Common);
    assert!(w.player.protected(hand), "na mão");
    assert!(w.player.preview_pieces(&[hand]).is_none());

    // Lote recusado não desconta nada.
    assert!(w.player.recycle_pieces(&[second, hand]).is_none());
    assert_eq!(w.player.copies(spare, Rarity::Common), 2);
}

#[test]
fn a_full_wallet_still_recycles_and_stays_full() {
    let mut w = three_swords();
    let spare = Piece::Gear(piece(&mut w, SwordId::QuebraMuro, Rarity::Rare));
    w.player.workshop.fragments = u32::MAX;
    assert!(w.player.preview_pieces(&[spare]).is_some());
    assert!(w.player.recycle_pieces(&[spare]).is_some());
    assert_eq!(w.player.workshop.fragments, u32::MAX);
    assert_eq!(w.player.copies(SwordId::QuebraMuro, Rarity::Rare), 0);
}

#[test]
fn all_copies_of_an_amulet_never_go_together() {
    let mut w = game(ClassId::Ronin, 1);
    let heart = Charm {
        kind: HEART,
        rarity: Rarity::Common,
    };
    w.collect(heart, &mut vec![]);
    w.collect(heart, &mut vec![]);
    let all = [
        charm_piece(Rarity::Common, 0),
        charm_piece(Rarity::Common, 1),
    ];
    assert!(w.player.preview_pieces(&all).is_none());
    assert!(w.player.preview_pieces(&all[1..]).is_some());
    assert!(
        w.player
            .preview_pieces(&[charm_piece(Rarity::Common, 2)])
            .is_none()
    );
}

#[test]
fn leftovers_stop_at_rare() {
    let mut w = three_swords();
    let hand = w.player.gear_of(SWORD).unwrap().id;
    let uncommon = piece(&mut w, SWORD, Rarity::Uncommon);
    let rare = piece(&mut w, SWORD, Rarity::Rare);
    let kept = piece(&mut w, SWORD, Rarity::Common);
    w.player.toggle_favorite(Piece::Gear(kept));
    piece(&mut w, SWORD, Rarity::Epic);
    piece(&mut w, SWORD, Rarity::Celestial);
    // Fora das mãos, só com peças fracas: fica a de maior grau.
    let low = piece(&mut w, SwordId::QuebraMuro, Rarity::Rare);
    let weak = w.player.gear_of(SwordId::QuebraMuro).unwrap().id;
    let heart = Charm {
        kind: HEART,
        rarity: Rarity::Epic,
    };
    w.collect(heart, &mut vec![]);
    w.collect(heart, &mut vec![]);

    let left = w.player.leftovers();
    assert_eq!(left.len(), 3, "{left:?}");
    for id in [uncommon, rare, weak] {
        assert!(left.contains(&Piece::Gear(id)), "{id}");
    }
    assert!(!left.contains(&Piece::Gear(hand)) && !left.contains(&Piece::Gear(low)));
    // Os amuletos seguem a regra de antes: fica uma do melhor grau, seja qual for.
    let expected = Salvage {
        copies: 4,
        fragments: 3 + 10 + 1 + 30,
    };
    assert_eq!(w.player.salvage_preview(), expected);
    let before = w.player.gear().len();
    assert_eq!(w.player.recycle(), expected);
    assert_eq!(w.player.gear().len(), before - 3);
    assert!(left.iter().all(|p| match p {
        Piece::Gear(id) => w.player.gear_by(*id).is_none(),
        Piece::Charm { .. } => true,
    }));
    assert_eq!(w.player.bag.count(HEART, Rarity::Epic), 1);
    assert_eq!(w.player.recycle(), Salvage::default());
}

#[test]
fn salvage_keeps_favorites_mastery_and_bonuses() {
    let mut w = three_swords();
    w.player.gain_sword_xp(SWORD, 134);
    for rarity in Rarity::ALL {
        piece(&mut w, SWORD, rarity);
        w.collect(
            Charm {
                kind: HEART,
                rarity,
            },
            &mut vec![],
        );
    }
    let heart = charm_piece(Rarity::Celestial, 0);
    let p = &mut w.player;
    let before = (p.memory(SWORD), p.equipped, p.max_hp, p.bonus);
    p.toggle_favorite(heart);
    // As três peças fracas que não estão na mão; o amuleto favorito fica inteiro.
    let expected = Salvage {
        copies: 3,
        fragments: 1 + 3 + 10,
    };
    assert_eq!(p.salvage_preview(), expected);
    assert_eq!(p.recycle(), expected);
    assert_eq!(p.recycle(), Salvage::default());
    assert_eq!(p.stock(Item::Amulet(HEART)), [1; 7]);
    assert_eq!(p.stock(Item::Weapon(SWORD)), [1, 0, 0, 1, 1, 1, 1]);
    assert_eq!(before, (p.memory(SWORD), p.equipped, p.max_hp, p.bonus));
    p.workshop.fragments = 100;
    assert!(w.buy_fortune());
    let mut restored = from_text(&to_text(&w), data(), all_lands()).unwrap();
    assert_eq!(restored.player.workshop, w.player.workshop);
    assert_eq!(restored.player.workshop.fortune, 25);
    assert_eq!(restored.player.workshop.fragments, 75);
    restored.player.toggle_favorite(heart);
    assert_eq!(restored.player.recycle().copies, 6);
    assert_eq!(restored.player.bag.best(HEART), Some(Rarity::Celestial));
    assert!(restored.player.bag.wears(HEART));
}

#[test]
fn upgrading_a_piece_charges_once() {
    let mut w = three_swords();
    let id = w.player.gear_of(SWORD).unwrap().id;
    let target = Upgrade::Gear(id);
    let old = w.player.gear_by(id).unwrap().clone();
    assert_eq!(w.player.upgrade_price(target), Some((Rarity::Uncommon, 6)));
    w.player.workshop.fragments = 5;
    assert!(!w.upgrade(target));
    assert_eq!(w.player.workshop.fragments, 5);
    assert_eq!(w.player.gear_by(id), Some(&old));
    w.player.workshop.fragments = 6;
    assert!(w.upgrade(target));
    assert_eq!(w.player.workshop.fragments, 0);
    let new = w.player.gear_by(id).unwrap();
    assert_eq!((new.rarity, new.affixes.len()), (Rarity::Uncommon, 2));
    assert_eq!(new.affixes[0], old.affixes[0]);
    assert_eq!(w.player.edge(SWORD), EDGE[1]);

    w.player.workshop.fragments = 100_000;
    while w.upgrade(target) {}
    assert_eq!(w.player.gear_by(id).unwrap().rarity, Rarity::Celestial);
    assert_eq!(w.player.upgrade_price(target), None);
    assert!(!w.upgrade(Upgrade::Gear(999)));

    let heart = Upgrade::Charm(HEART);
    assert!(!w.upgrade(heart), "não tem o amuleto");
    let common = Charm {
        kind: HEART,
        rarity: Rarity::Common,
    };
    w.collect(common, &mut vec![]);
    let hp = w.player.max_hp;
    w.player.workshop.fragments = 6;
    assert!(w.upgrade(heart));
    assert!(w.player.max_hp > hp);
    assert_eq!(w.player.workshop.fragments, 0);
}

#[test]
fn a_crafted_copy_is_common_and_costs_five() {
    let mut w = three_swords();
    assert!(!w.craft_copy(SWORD));
    w.player.workshop.fragments = 9;
    assert!(!w.craft_copy(SwordId::Presa), "arma que não tem");
    let before = w.player.copies(SWORD, Rarity::Common);
    assert!(w.craft_copy(SWORD));
    assert!(!w.craft_copy(SWORD));
    assert_eq!(w.player.workshop.fragments, 4);
    assert_eq!(w.player.copies(SWORD, Rarity::Common), before + 1);
    let made = w.player.gear().last().unwrap();
    assert_eq!(made.affixes.len(), 1);
}

#[test]
fn fortune_caps_at_forty_percent_and_coin_is_optional() {
    assert_eq!(
        [0, 50, 100, 250, 500, 1000, 1300].map(promotion_chance),
        [0, 500, 1000, 2000, 3000, 4000, 4000]
    );
    let mut w = game(ClassId::Ronin, 1);
    assert_eq!(w.fortune(), 0);
    let kind = CharmKind::Luck;
    w.collect(
        Charm {
            kind,
            rarity: Rarity::Rare,
        },
        &mut vec![],
    );
    assert_eq!(w.fortune(), 100);
    assert_eq!(w.player.bonus.luck, 0.4);
    assert!(w.wear_charm(kind));
    assert_eq!(w.fortune(), 0);
    w.player.workshop.fragments = 100_000;
    for _ in 0..40 {
        assert!(w.buy_fortune());
    }
    assert!(!w.buy_fortune());
    assert_eq!(w.fortune(), 1000);
    w.player.workshop.fortune = 900;
    assert!(w.wear_charm(kind));
    let balance = w.player.workshop.fragments;
    assert!(!w.buy_fortune());
    assert_eq!(w.player.workshop.fragments, balance);
}

#[test]
fn each_miniboss_guarantees_a_weapon_and_boss_chests_are_already_saved() {
    for (index, (place, boss)) in [
        (Place::Forge, EnemyKind::Bragar),
        (Place::Palace, EnemyKind::Akane),
        (Place::Nest, EnemyKind::Murasaki),
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = inside(place, ClassId::Knight, 17);
        for guard in &EnemyKind::VASSALS[index * 2..index * 2 + 2] {
            w.enemies.iter_mut().find(|e| e.kind == *guard).unwrap().hp = 0.0;
            w.step(&NONE);
            let drops = armed(&pick_up(&mut w));
            assert_eq!(drops.len(), 1);
            assert!(drops[0].rarity >= Rarity::Rare);
            assert!(!drops[0].id.exclusive());
        }
        w.enemies.iter_mut().find(|e| e.kind == boss).unwrap().hp = 0.0;
        let events = w.step(&NONE);
        let chest = events
            .iter()
            .find_map(|e| {
                if let Event::Treasure(t) = e {
                    Some(t)
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(chest.boss, boss);
        assert!((3..=7).contains(&chest.rewards.len()));
        assert!((12..=25).contains(&chest.fragments));
        let mut restored = from_text(&to_text(&w), data(), all_lands()).unwrap();
        assert_eq!(restored.player.workshop.fragments, chest.fragments);
        for reward in &chest.rewards {
            let (item, r) = (reward.item, reward.rarity);
            assert!(restored.player.stock(item)[r as usize] > 0, "{item:?}");
            match item {
                Item::Wear(..) => assert_eq!(item.realm(), place.realm()),
                Item::Weapon(id) => {
                    assert_eq!(id.realm(), place.realm());
                    // Só a arma garantida do chefe pode ser a exclusiva.
                    assert!(!id.exclusive() || reward.piece == chest.rewards[0].piece);
                }
                // O amuleto garantido é o preferido do chefe, que pode ser de outro reino.
                Item::Amulet(k) if reward.piece != chest.rewards[1].piece => {
                    assert_eq!(Some(k.realm()), place.realm());
                }
                Item::Amulet(_) => {}
            }
        }
        assert!(restored.claim_rewards().is_empty());
        assert_eq!(restored.player.workshop.fragments, chest.fragments);
    }
}

/// Derruba o chefe do castelo e devolve o mundo e o que aconteceu no passo da vitória.
fn victory(place: Place, boss: EnemyKind, seed: u64) -> (World, Vec<Event>) {
    let mut w = inside(place, ClassId::Knight, seed);
    w.enemies.retain(|e| e.kind == boss);
    w.enemies[0].hp = 0.0;
    let events = w.step(&NONE);
    (w, events)
}

fn chest_of(events: &[Event]) -> Treasure {
    let found = events.iter().find_map(|e| match e {
        Event::Treasure(t) => Some(t.clone()),
        _ => None,
    });
    found.expect("um baú em cada vitória")
}

const BOSSES: [(Place, EnemyKind); 3] = [
    (Place::Forge, EnemyKind::Bragar),
    (Place::Palace, EnemyKind::Akane),
    (Place::Nest, EnemyKind::Murasaki),
];

#[test]
fn every_boss_prize_is_in_the_chest_and_already_saved() {
    for (place, boss) in BOSSES {
        for seed in 1..=12 {
            let (w, events) = victory(place, boss, seed);
            let chest = chest_of(&events);
            let loose = |e: &Event| {
                matches!(
                    e,
                    Event::Armed { .. }
                        | Event::Looted(_)
                        | Event::Dropped { .. }
                        | Event::Promoted(_)
                )
            };
            assert!(!events.iter().any(loose), "{boss:?}: {events:?}");
            assert!((3..=7).contains(&chest.rewards.len()), "{chest:?}");
            assert!(matches!(chest.rewards[0].item, Item::Weapon(_)));
            assert!(matches!(chest.rewards[1].item, Item::Amulet(_)));
            assert_eq!(w.player.workshop.fragments, chest.fragments);
            let restored = from_text(&to_text(&w), data(), all_lands()).unwrap();
            assert_eq!(restored.player.workshop.fragments, chest.fragments);
            for reward in &chest.rewards {
                match reward.piece {
                    Piece::Gear(id) => {
                        let gear = restored.player.gear_by(id).expect("a peça foi salva");
                        assert_eq!((gear.item, gear.rarity), (reward.item, reward.rarity));
                    }
                    Piece::Charm {
                        kind,
                        rarity,
                        index,
                    } => {
                        assert_eq!((Item::Amulet(kind), rarity), (reward.item, reward.rarity));
                        assert!(index < restored.player.bag.count(kind, rarity));
                    }
                }
            }
        }
    }
}

/// Guarda peças comuns e amuletos celestiais de tudo que este reino dá, para nada ser novo nem o
/// melhor que o jogador tem.
fn already_had(w: &mut World, realm: Realm) {
    for id in SwordId::of(realm) {
        piece(w, id, Rarity::Common);
    }
    for kind in CharmKind::of(realm) {
        let rarity = Rarity::Celestial;
        w.collect(Charm { kind, rarity }, &mut Vec::new());
    }
}

#[test]
fn refusing_pays_the_value_of_each_piece_once() {
    for (place, boss) in BOSSES {
        let mut w = inside(place, ClassId::Knight, 5);
        already_had(&mut w, place.realm().unwrap());
        w.enemies.retain(|e| e.kind == boss);
        w.enemies[0].hp = 0.0;
        let chest = chest_of(&w.step(&NONE));
        assert!(chest.rewards.iter().all(|r| !r.first), "{chest:?}");
        // Só a melhor cópia de um amuleto fica protegida; o resto volta a ser fragmento.
        let all: Vec<usize> = (0..chest.rewards.len()).collect();
        let kept = |r: &Reward| match r.piece {
            Piece::Charm { kind, rarity, .. } => {
                w.player.bag.best(kind) == Some(rarity) && w.player.bag.count(kind, rarity) == 1
            }
            Piece::Gear(id) => w.player.in_hand(id),
        };
        let worth: u32 = chest
            .rewards
            .iter()
            .filter(|r| !kept(r) && r.rarity < Rarity::Celestial)
            .map(|r| r.rarity.value())
            .sum();
        let before = w.player.workshop.fragments;
        let had = w.player.gear().len();
        let mut twice = all.clone();
        twice.extend(all.iter().copied());
        twice.push(99);
        let result = w.refuse(&chest, &twice);
        assert!(result.copies > 0);
        assert!(result.fragments >= worth, "{result:?} < {worth}");
        assert_eq!(w.player.workshop.fragments, before + result.fragments);
        assert!(w.player.gear().len() < had);
        assert_eq!(w.refuse(&chest, &all), Salvage::default());
        assert_eq!(w.player.workshop.fragments, before + result.fragments);
    }
}

#[test]
fn two_amulets_of_the_same_kind_and_grade_are_two_rewards() {
    let mut w = arena(SWORD);
    for _ in 0..3 {
        w.collect(
            Charm {
                kind: HEART,
                rarity: Rarity::Epic,
            },
            &mut Vec::new(),
        );
    }
    let reward = |index| Reward {
        piece: charm_piece(Rarity::Epic, index),
        item: Item::Amulet(HEART),
        rarity: Rarity::Epic,
        lucky: false,
        first: false,
    };
    let chest = Treasure {
        boss: EnemyKind::Bragar,
        rewards: vec![reward(1), reward(2)],
        fragments: 0,
    };
    let (hp, max) = (w.player.hp, w.player.max_hp);
    assert_eq!(w.refuse(&chest, &[0]).fragments, 30);
    assert_eq!(w.refuse(&chest, &[0]), Salvage::default());
    assert_eq!(w.refuse(&chest, &[1]).fragments, 30);
    assert_eq!(w.player.bag.count(HEART, Rarity::Epic), 1);
    assert_eq!((w.player.hp, w.player.max_hp), (hp, max));
}

#[test]
fn refusing_never_takes_a_protected_piece_and_the_wallet_stops_at_the_top() {
    let mut w = arena(SWORD);
    let in_hand = piece(&mut w, SWORD, Rarity::Rare);
    let favorite = piece(&mut w, SWORD, Rarity::Rare);
    let spare = piece(&mut w, SWORD, Rarity::Rare);
    let only = piece(&mut w, SwordId::Agulha, Rarity::Rare);
    w.player.toggle_favorite(Piece::Gear(favorite));
    let reward = |id, sword| Reward {
        piece: Piece::Gear(id),
        item: Item::Weapon(sword),
        rarity: Rarity::Rare,
        lucky: false,
        first: false,
    };
    let chest = Treasure {
        boss: EnemyKind::Bragar,
        rewards: vec![
            reward(in_hand, SWORD),
            reward(favorite, SWORD),
            reward(spare, SWORD),
            reward(only, SwordId::Agulha),
            reward(999, SWORD),
        ],
        fragments: 0,
    };
    w.player.workshop.fragments = u32::MAX - 1;
    let result = w.refuse(&chest, &[0, 1, 2, 3, 4]);
    assert_eq!((result.copies, result.fragments), (1, 10));
    assert_eq!(w.player.workshop.fragments, u32::MAX);
    assert!(w.player.gear_by(spare).is_none());
    assert!(w.player.gear_by(in_hand).is_some() && w.player.gear_by(only).is_some());
}

#[test]
fn the_first_copy_cannot_be_refused() {
    let mut new_weapons = 0;
    for (place, boss) in BOSSES {
        for seed in 1..=12 {
            let (mut w, events) = victory(place, boss, seed);
            let chest = chest_of(&events);
            // Cada arma ou tipo de amuleto é novo só na primeira vez que aparece.
            let mut seen = Vec::new();
            for reward in &chest.rewards {
                assert_eq!(reward.first, !seen.contains(&reward.item), "{chest:?}");
                seen.push(reward.item);
                new_weapons += u32::from(reward.first && matches!(reward.item, Item::Weapon(_)));
            }
            let firsts: Vec<usize> = (0..chest.rewards.len())
                .filter(|&i| chest.rewards[i].first)
                .collect();
            let gear = w.player.gear().len();
            assert_eq!(w.refuse(&chest, &firsts), Salvage::default());
            assert_eq!(w.player.gear().len(), gear);
        }
    }
    assert!(new_weapons > 0);
}
