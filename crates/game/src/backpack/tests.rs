use laminas_core::blades::Blade;
use laminas_core::data::{ClassId, SwordId};
use laminas_core::gear::{Effect, Gear};
use laminas_core::loot::{Charm, CharmKind};
use laminas_core::math::vec2;
use laminas_core::world::World;

use super::*;
use crate::spoils::{Card, row_width};

#[test]
fn pieces_go_from_best_to_worst_and_one_of_each_weapon_is_never_marked() {
    let data=crate::load_data(&crate::root()).unwrap();
    let mut world=World::arena(data,ClassId::Ronin,SwordId::VentoRaso,1);
    world.player.pos=vec2(0.0,0.0);
    // Uma arma fora das mãos, com duas cópias.
    for (id,rarity) in [
        (SwordId::VentoRaso,Rarity::Common),
        (SwordId::Agulha,Rarity::Common),
        (SwordId::QuebraMuro,Rarity::Rare),
        (SwordId::QuebraMuro,Rarity::Epic),
    ] {
        world.collect_blade(Blade{id,rarity},&mut Vec::new());
    }
    let p=&world.player;
    let list=List::new(p,0);
    let grades:Vec<_>=(0..list.len).map(|i|look(p,list.get(i).unwrap()).unwrap().1).collect();
    assert_eq!(grades,[Rarity::Epic,Rarity::Rare,Rarity::Common,Rarity::Common]);

    let mut bag=Backpack::default();
    mark(&mut bag,&mut world);
    assert_eq!(bag.marked.len(),1);
    bag.press(&mut world,MenuAction::Back);
    bag.press(&mut world,MenuAction::Right);
    mark(&mut bag,&mut world);
    assert_eq!(bag.marked.len(),1);
    assert_eq!(bag.note,"Uma cópia de cada arma sempre fica");
}

#[test]
fn a_marked_piece_leaves_the_selection_when_it_becomes_protected() {
    use MenuAction::*;
    let copies=[(SwordId::VentoRaso,Rarity::Common),(SwordId::VentoRaso,Rarity::Rare)];
    // Pôr na mão e proteger: as duas ações tiram a marca.
    for steps in [&[Up,Up,Confirm][..],&[Down,Confirm][..]] {
        let mut world=arena(&copies);
        let mut bag=Backpack::default();
        mark(&mut bag,&mut world);
        assert_eq!(bag.marked.len(),1);
        if bag.actions.is_none() {bag.press(&mut world,Confirm);bag.press(&mut world,Down);bag.press(&mut world,Down);}
        for &a in steps {bag.press(&mut world,a);}
        assert!(bag.marked.is_empty(),"{steps:?}");
        assert_eq!(world.player.gear().len(),2);
    }
}

/// Abre as ações da peça sob o cursor e escolhe "Marcar".
fn mark(bag:&mut Backpack,world:&mut World) {
    use MenuAction::*;
    for a in [Confirm,Down,Down,Confirm] {bag.press(world,a);}
}

fn arena(blades:&[(SwordId,Rarity)])->World {
    let data=crate::load_data(&crate::root()).unwrap();
    let mut world=World::arena(data,ClassId::Ronin,SwordId::VentoRaso,1);
    for &(id,rarity) in blades {
        world.collect_blade(Blade{id,rarity},&mut Vec::new());
    }
    world
}

fn pieces(bag:&Backpack,p:&Player)->Vec<Piece> {
    let list=bag.list(p);
    (0..list.len).map(|i|list.get(i).unwrap()).collect()
}

#[test]
fn what_cannot_be_done_is_faded_and_says_why() {
    use MenuAction::*;
    let mut world=arena(&[(SwordId::VentoRaso,Rarity::Common)]);
    let mut bag=Backpack::default();
    let piece=bag.list(&world.player).get(0).unwrap();
    let all=choices(&world.player,&[],piece);
    let labels:Vec<_>=all.iter().map(|c|c.label).collect();
    assert_eq!(labels,["Mão 1","Mão 2","Marcar","Proteger"]);
    assert!(all[0].blocked.is_some() && all[1].blocked.is_none());
    for a in [Confirm,Confirm] {assert!(!bag.press(&mut world,a));}
    assert_eq!(bag.note,"Já está nesta mão");
    assert!(bag.actions.is_some(),"a lista continua aberta");
    // Esc fecha só a lista.
    bag.press(&mut world,Back);
    assert!(bag.actions.is_none());
}

#[test]
fn an_amulet_offers_wear_mark_and_protect() {
    use MenuAction::*;
    let mut world=arena(&[]);
    let amulet=Charm{kind:CharmKind::Shell,rarity:Rarity::Epic};
    world.collect(amulet,&mut Vec::new());
    world.collect(amulet,&mut Vec::new());
    let mut bag=Backpack{filter:3,..Default::default()};
    let labels=|world:&World,bag:&Backpack|{
        let piece=bag.list(&world.player).get(bag.index).unwrap();
        choices(&world.player,&bag.marked,piece).iter().map(|c|c.label).collect::<Vec<_>>()
    };
    let id=bag.list(&world.player).get(0).unwrap();
    let worn=world.player.wears(id);
    assert_eq!(labels(&world,&bag)[0],if worn {"Tirar"}else{"Vestir"});
    bag.press(&mut world,Confirm);
    assert!(bag.press(&mut world,Confirm));
    assert_eq!(world.player.wears(id),!worn);
    // A segunda cópia é sobra: dá para marcar, e proteger a peça tira a marca.
    for a in [Right,Confirm,Down,Confirm] {bag.press(&mut world,a);}
    assert_eq!(bag.marked.len(),1);
    assert_eq!(labels(&world,&bag),[if worn {"Vestir"}else{"Tirar"},"Desmarcar","Proteger"]);
    for a in [Confirm,Down,Down,Confirm] {bag.press(&mut world,a);}
    assert!(bag.marked.is_empty());
    assert_eq!(labels(&world,&bag)[2],"Liberar");
}

#[test]
fn favorites_and_pieces_in_use_come_first_and_the_cursor_follows() {
    use MenuAction::*;
    let mut world=arena(&[
        (SwordId::VentoRaso,Rarity::Rare),
        (SwordId::VentoRaso,Rarity::Rare),
        (SwordId::VentoRaso,Rarity::Rare),
    ]);
    let mut bag=Backpack::default();
    let before=pieces(&bag,&world.player);
    // A primeira que veio é a em uso; as outras seguem na ordem de chegada.
    bag.index=2;
    let chosen=before[2];
    // Proteger sobe a peça para junto da em uso, e o cursor vai junto.
    for a in [Confirm,Down,Down,Down] {bag.press(&mut world,a);}
    assert!(bag.press(&mut world,Confirm));
    assert!(world.player.favorite(chosen));
    assert_eq!(pieces(&bag,&world.player),[before[0],chosen,before[1]]);
    assert_eq!(bag.index,1);
    // Trocada a peça em uso, a nova passa à frente e a antiga vai para o fim.
    let id=before[1];
    assert!(world.player.equip_gear(0,id));
    assert_eq!(pieces(&bag,&world.player),[before[1],chosen,before[0]]);
}

#[test]
fn a_weapon_in_the_other_hand_swaps_hands() {
    use MenuAction::*;
    let mut world=arena(&[
        (SwordId::Agulha,Rarity::Common),
        (SwordId::VentoRaso,Rarity::Epic),
    ]);
    assert_eq!(world.player.equipped,[Some(SwordId::VentoRaso),Some(SwordId::Agulha)]);
    let mut bag=Backpack::default();
    let epic=bag.list(&world.player).get(0).unwrap();
    for a in [Confirm,Down] {bag.press(&mut world,a);}
    assert!(bag.press(&mut world,Confirm));
    assert_eq!(world.player.equipped,[Some(SwordId::Agulha),Some(SwordId::VentoRaso)]);
    assert_eq!(world.player.gear_of(SwordId::VentoRaso).unwrap().id,epic);
}

#[test]
fn after_recycling_the_cursor_stays_or_goes_to_the_neighbor() {
    let mut world=arena(&[(SwordId::Agulha,Rarity::Common);6]);
    let mut bag=Backpack::of_weapon(SwordId::Agulha);
    let before=pieces(&bag,&world.player);
    bag.index=4;
    bag.marked=vec![before[1],before[2]];
    assert!(bag.recycle(&mut world.player).is_some());
    assert_eq!(bag.list(&world.player).get(bag.index),Some(before[4]));
    assert!(bag.marked.is_empty());
    // A peça do cursor se foi: fica a seguinte.
    bag.index=1;
    let now=pieces(&bag,&world.player);
    bag.marked=vec![now[1]];
    bag.recycle(&mut world.player).unwrap();
    assert_eq!(bag.list(&world.player).get(bag.index),Some(now[2]));
}

#[test]
fn a_weapon_filter_shows_only_its_pieces() {
    let world=arena(&[
        (SwordId::Agulha,Rarity::Common),
        (SwordId::Agulha,Rarity::Epic),
    ]);
    let p=&world.player;
    let mut bag=Backpack::of_weapon(SwordId::Agulha);
    assert_eq!(pieces(&bag,p).len(),2);
    assert!(pieces(&bag,p).iter().all(|&x|look(p,x).unwrap().0==Item::Weapon(SwordId::Agulha)));
    // F sai do filtro da arma, e a tela de origem continua lembrada.
    bag.navigate(p,MenuAction::Filter);
    assert_eq!((bag.filter,bag.from),(0,Some(SwordId::Agulha)));
}

#[test]
fn two_thousand_pieces_are_listed_in_under_5_ms() {
    let mut world=arena(&[]);
    for n in 0..2000 {
        let blade=Blade{id:SwordId::ALL[n%17],rarity:Rarity::ALL[n%7]};
        world.collect_blade(blade,&mut Vec::new());
    }
    let p=&world.player;
    for filter in 0..FILTERS.len() {
        // A melhor de três medidas, para uma máquina ocupada não reprovar.
        let time=(0..3).map(|_|{
            let start=std::time::Instant::now();
            std::hint::black_box(List::new(p,filter));
            start.elapsed()
        }).min().unwrap();
        assert!(time.as_millis()<5,"filtro {filter}: {time:?}");
    }
    // A lista dos recicláveis segue a mesma regra de proteção do resto do jogo.
    let free=List::new(p,4).len;
    let expected=p.gear().iter().filter(|g|!p.protected(g.id)).count();
    assert_eq!(free,expected);
}

#[test]
fn filters_cover_weapons_armor_rings_amulets_and_recyclables_and_wear_uses_vestir() {
    use MenuAction::*;
    use laminas_core::gear::{Family, Slot};
    assert_eq!(
        FILTERS.as_slice(),
        ["Tudo", "Armas", "Armadura", "Anéis e amuletos", "Recicláveis"]
    );
    let mut world = arena(&[(SwordId::Agulha, Rarity::Common)]);
    let helm = world.roll_gear(Item::Wear(Slot::Helm, Family::Forge), Rarity::Rare);
    let glove = world.roll_gear(Item::Wear(Slot::Glove, Family::Blood), Rarity::Epic);
    let ring = world.roll_gear(Item::Wear(Slot::Ring, Family::Venom), Rarity::Epic);
    let amulet = world.roll_gear(Item::Amulet(CharmKind::Fang), Rarity::Rare);
    for mut g in [helm.clone(), glove.clone(), ring.clone(), amulet.clone()] {
        // A etérea não se veste sozinha, e aqui o que conta é o menu.
        g.ethereal = false;
        world.collect_gear(g, &mut Vec::new());
    }
    let p = &world.player;
    assert_eq!(List::new(p, 0).len, p.gear().len());
    assert!(
        (0..List::new(p, 1).len)
            .all(|i| matches!(look(p, List::new(p, 1).get(i).unwrap()), Some((Item::Weapon(_), _))))
    );
    let armor = List::new(p, 2);
    assert_eq!(armor.len, 2);
    assert!((0..armor.len).all(|i| matches!(
        look(p, armor.get(i).unwrap()),
        Some((Item::Wear(Slot::Helm | Slot::Glove | Slot::Belt | Slot::Boot, _), _))
    )));
    let jewels = List::new(p, 3);
    assert_eq!(jewels.len, 2);
    assert!((0..jewels.len).all(|i| matches!(
        look(p, jewels.get(i).unwrap()),
        Some((Item::Wear(Slot::Ring, _) | Item::Amulet(_), _))
    )));
    let free = List::new(p, 4);
    assert_eq!(
        free.len,
        p.gear().iter().filter(|g| !p.protected(g.id)).count()
    );
    // O capacete foi vestido automaticamente; tirar e vestir pela mochila usa Tirar/Vestir.
    assert!(status(p, &[], helm.id).starts_with("Vestido"));
    let labels = |p: &Player, id: Piece| {
        choices(p, &[], id).into_iter().map(|c| c.label).collect::<Vec<_>>()
    };
    assert_eq!(labels(p, helm.id), ["Tirar", "Marcar", "Proteger"]);
    let mut bag = Backpack {
        filter: 2,
        ..Default::default()
    };
    // No filtro Armadura: luva épica vem antes do capacete raro.
    assert_eq!(bag.list(&world.player).get(0), Some(glove.id));
    bag.press(&mut world, Confirm);
    assert!(bag.press(&mut world, Confirm));
    assert!(!world.player.wears(glove.id));
    assert_eq!(labels(&world.player, glove.id), ["Vestir", "Marcar", "Proteger"]);
    bag.press(&mut world, Confirm);
    assert!(bag.press(&mut world, Confirm));
    assert!(world.player.wears(glove.id));

    // Mesmo grau: a peça de maior nível vem antes, mesmo quando a menor está vestida.
    let mut low_boot = world.roll_at(Item::Wear(Slot::Boot, Family::Forge), Rarity::Rare, None, 10);
    low_boot.ethereal = false;
    let mut high_boot = world.roll_at(Item::Wear(Slot::Boot, Family::Wanderer), Rarity::Rare, None, 26);
    high_boot.ethereal = false;
    let (low_id, high_id) = (low_boot.id, high_boot.id);
    world.collect_gear(low_boot, &mut Vec::new());
    world.collect_gear(high_boot, &mut Vec::new());
    let armor = List::new(&world.player, 2);
    assert!(armor.position(high_id).unwrap() < armor.position(low_id).unwrap());
}

#[test]
fn every_label_fits() {
    let font=crate::font::for_tests();
    let data=crate::load_data(&crate::root()).unwrap();
    for name in FILTERS {
        let label=format!("F  {name}  (2000)");
        assert!(64+font.width(&label)<=313-font.width("9999999 fragmentos")-4,"{label}");
    }
    for id in SwordId::ALL {
        let label=format!("F  {}  (2000)",data.sword(id).name);
        assert!(64+font.width(&label)<=313-font.width("9999999 fragmentos")-4,"{label}");
    }
    for text in [HINT,MENU_HINT] {assert!(font.width(text)<=316,"{text}");}
    for why in REASONS {assert!(font.width(why)<=316,"{why}");}
    // A ficha mais cheia, contra uma peça de status diferentes, cabe na metade direita.
    let max=(SHEET.w-8.0) as u32;
    let footer=["Única cópia  /  vale 1000 frag."];
    assert!(font.width(footer[0])<=max);
    let (own,theirs)=crate::spoils::tests::widest(&data,laminas_core::gear::Spot::Weapon);
    let name_of=|id:SwordId|font.width(&data.sword(id).name);
    let longest=SwordId::ALL.into_iter().max_by_key(|&id|name_of(id)).unwrap();
    for (sword, origin) in [(longest, None), (SwordId::FimDeTarde, Some(laminas_core::lands::Realm::Venom))] {
        for rarity in Rarity::ALL {
            let effects: Vec<Option<Effect>> = if rarity >= Rarity::Mythic {
                Effect::of(Item::Weapon(sword)).iter().copied().map(Some).collect()
            } else {
                vec![None]
            };
            for effect in effects {
                let mut gear=Gear::plain(1,Item::Weapon(sword),rarity);
                gear.origin=origin;
                gear.level=28;
                gear.affixes=own.clone();
                gear.effect=effect;
                let mut other=Gear::plain(2,Item::Weapon(sword),rarity);
                other.origin=origin;
                other.level=12;
                other.affixes=theirs.clone();
                let card=Card{gear:&gear,against:Some(&other),set:None,trade:None,worn: Default::default(), new:false,footer:&footer,progress:None,page:0};
                let (pages,height)=crate::spoils::every_page(&card,&data,&font,SHEET);
                let rows=pages.concat();
                assert!(height<=SHEET.h,"{rarity:?} {effect:?}: {height}");
                for row in &rows {assert!(row_width(&font,row)<=max,"{}",row.text);}
            }
        }
    }
    // Todas as vinte peças de armadura e anel e os nove amuletos cabem na ficha da mochila.
    for (gear,against) in crate::spoils::tests::every_piece(&data) {
        if gear.sword().is_some() {continue;}
        let set=gear.item.realm().map(|_|3);
        let trade=crate::spoils::tests::trade_of(&gear,against.as_ref());
        let card=Card{gear:&gear,against:against.as_ref(),set,trade,worn: Default::default(), new:false,footer:&footer,progress:None,page:0};
        let (pages,height)=crate::spoils::every_page(&card,&data,&font,SHEET);
        let rows=pages.concat();
        assert!(height<=SHEET.h,"{gear:?} vs {against:?}: {height}");
        for row in &rows {
            assert!(row_width(&font,row)<=max,"{:?} em {gear:?}",row);
            let all=format!("{}{}{}",row.text,row.value,crate::spoils::mark(row));
            for c in all.chars() {
                assert!(font.has(c),"falta '{c}' em {all}");
            }
        }
    }
}
