//! A mochila mostra cada cópia. O cursor e a seleção só existem enquanto o mundo está parado.
use std::cmp::Reverse;

use laminas_core::data::SwordId;
use laminas_core::gear::{Gear,GearId,Slot};
use laminas_core::loot::Rarity;
use laminas_core::player::Player;
use laminas_core::workshop::{Item,Piece,Salvage};
use laminas_core::world::World;
use macroquad::math::Rect;

/// O que é esta peça e de que grau.
pub fn look(p:&Player,piece:Piece)->Option<(Item,Rarity)> {
    p.gear_by(piece).map(|g|(g.item,g.rarity))
}

use crate::screens::MenuAction;

pub const COLS:usize=6;
pub const PAGE:usize=COLS*4;
pub const FILTERS:[&str;5]=["Tudo","Armas","Armadura","Anéis e amuletos","Recicláveis"];
/// O filtro fora da roda do F: só as peças da arma que veio da tela das armas.
pub const WEAPON_FILTER:usize=FILTERS.len();
/// A metade direita, onde a ficha da peça é desenhada.
pub const SHEET:Rect=Rect{x:176.0,y:14.0,w:141.0,h:133.0};
pub const HINT:&str="E ações    X reciclar seleção    Esc sair";
pub const MENU_HINT:&str="↑ ↓ escolher    E confirmar    Esc fechar";

const SAME_HAND:&str="Já está nesta mão";
const WORN:&str="A peça em uso fica protegida";
const FAVORITE:&str="Favorito protegido: libere antes de marcar";
const IN_HAND:&str="A peça na mão fica protegida";
const ONLY_COPY:&str="A única cópia fica protegida";
const ONE_AMULET:&str="Um amuleto de cada tipo sempre fica";
const ONE_STAYS:&str="Uma cópia de cada arma sempre fica";
/// Os motivos de uma ação apagada, para conferir nos testes que todos cabem.
#[cfg(test)]
pub const REASONS:[&str;7]=[SAME_HAND,WORN,FAVORITE,IN_HAND,ONLY_COPY,ONE_AMULET,ONE_STAYS];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Act {Hand(usize),Wear,Mark,Protect}

/// Uma linha da lista de ações. Com `blocked`, aparece apagada e diz o motivo.
pub struct Choice {
    pub act:Act,
    pub label:&'static str,
    pub blocked:Option<&'static str>,
}

/// A lista aberta sobre a grade.
pub struct Actions {
    pub piece:Piece,
    pub cursor:usize,
}

#[derive(Default)]
pub struct Backpack {
    pub index:usize,
    pub filter:usize,
    pub marked:Vec<Piece>,
    pub note:String,
    pub actions:Option<Actions>,
    /// A arma de onde se veio: Esc volta para ela na tela das armas.
    pub from:Option<SwordId>,
}

fn why_protected(p:&Player,piece:Piece)->&'static str {
    if p.favorite(piece) {return FAVORITE;}
    if p.in_hand(piece) {IN_HAND} else if p.wears(piece) {WORN} else {ONLY_COPY}
}

/// Por que esta peça não pode ser marcada agora, se não pode.
fn unmarkable(p:&Player,marked:&[Piece],piece:Piece)->Option<&'static str> {
    if marked.contains(&piece) {return None;}
    if p.protected(piece) {return Some(why_protected(p,piece));}
    // Marcar todas as cópias de uma arma ou amuleto não dá: uma sempre fica.
    let all:Vec<Piece>=marked.iter().copied().chain([piece]).collect();
    let last=if matches!(look(p,piece),Some((Item::Amulet(_),_))) {ONE_AMULET}else{ONE_STAYS};
    p.preview_pieces(&all).is_none().then_some(last)
}

/// O que dá para fazer com uma peça, na ordem em que aparece.
pub fn choices(p:&Player,marked:&[Piece],piece:Piece)->Vec<Choice> {
    let choice=|act,label,blocked|Choice{act,label,blocked};
    let mut all=Vec::new();
    if let Some(sword)=p.gear_by(piece).and_then(Gear::sword) {
        let used=p.gear_of(sword).is_some_and(|g|g.id==piece);
        for (slot,label) in [(0,"Mão 1"),(1,"Mão 2")] {
            let there=used&&p.equipped[slot]==Some(sword);
            all.push(choice(Act::Hand(slot),label,there.then_some(SAME_HAND)));
        }
    } else {
        all.push(choice(Act::Wear,if p.wears(piece) {"Tirar"}else{"Vestir"},None));
    }
    let mark=if marked.contains(&piece) {"Desmarcar"}else{"Marcar"};
    all.push(choice(Act::Mark,mark,unmarkable(p,marked,piece)));
    let guard=if p.favorite(piece) {"Liberar"}else{"Proteger"};
    all.push(choice(Act::Protect,guard,None));
    all
}

/// A linha de baixo da ficha: onde a peça está e quanto rende se for reciclada.
pub fn status(p:&Player,marked:&[Piece],piece:Piece)->String {
    let rarity=look(p,piece).map_or(Rarity::Common,|(_,r)|r);
    let place:String=match piece {
        id if p.in_hand(id)=>{
            let sword=p.gear_by(id).and_then(Gear::sword);
            let hand=p.equipped.iter().position(|&s|s==sword).unwrap_or(0);
            format!("Na mão {}",hand+1)
        }
        _ if p.favorite(piece)=>"Protegida".into(),
        _ if marked.contains(&piece)=>"Marcada".into(),
        _ if p.wears(piece)=>"Vestido".into(),
        _ if p.protected(piece)=>"Única cópia".into(),
        id if p.gear_by(id).and_then(Gear::sword).and_then(|s|p.gear_of(s)).is_some_and(|g|g.id==id)=>"Última usada".into(),
        _=>"Livre".into(),
    };
    format!("{place}  /  vale {} frag.",rarity.value())
}

pub struct List {
    pieces:Vec<Piece>,
    pub len:usize,
}

impl List {
    #[cfg(test)]
    pub fn new(p:&Player,filter:usize)->Self {Self::build(p,filter,None)}

    /// Do melhor grau ao pior; no mesmo grau, favoritos e peças em uso primeiro.
    fn build(p:&Player,filter:usize,weapon:Option<SwordId>)->Self {
        let mut used:[Option<GearId>;SwordId::ALL.len()]=[None;SwordId::ALL.len()];
        let mut order=[usize::MAX;SwordId::ALL.len()];
        for (at,&sword) in p.owned.iter().enumerate() {
            order[sword as usize]=at;
            used[sword as usize]=p.gear_of(sword).map(|g|g.id);
        }
        let mut copies=std::collections::HashMap::new();
        if filter==4 {
            for g in p.gear() {*copies.entry(g.item).or_insert(0usize)+=1;}
        }
        let mut found=Vec::new();
        for g in p.gear() {
            let sword=g.sword();
            let armor=matches!(g.item,Item::Wear(Slot::Helm|Slot::Glove|Slot::Belt|Slot::Boot,_));
            let jewel=matches!(g.item,Item::Wear(Slot::Ring,_)|Item::Amulet(_));
            if (filter==1&&sword.is_none()) || (filter==2&&!armor) || (filter==3&&!jewel)
                || (filter==WEAPON_FILTER&&sword!=weapon) {continue;}
            let current=sword.is_some_and(|s|used[s as usize]==Some(g.id));
            let worn=p.wears(g.id);
            let special=current||worn||g.favorite;
            if filter==4 {
                let held=current&&p.equipped.contains(&sword);
                if held||worn||g.favorite||(!matches!(g.item,Item::Wear(..))&&copies[&g.item]==1) {continue;}
            }
            let at=match g.item {
                Item::Weapon(id)=>order[id as usize],
                Item::Wear(slot,family)=>p.owned.len()+slot as usize*4+family as usize,
                Item::Amulet(kind)=>p.owned.len()+20+kind as usize,
            };
            found.push((Reverse(g.rarity),!special,at,g.id));
        }
        found.sort_unstable();
        let len=found.len();
        let mut pieces:Vec<_>=found.into_iter().map(|(..,id)|id).collect();
        crate::forge::strongest_first(p,&mut pieces);
        Self{len,pieces}
    }

    pub fn get(&self,index:usize)->Option<Piece> {self.pieces.get(index).copied()}

    pub fn position(&self,piece:Piece)->Option<usize> {self.pieces.iter().position(|&id|id==piece)}
}

impl Backpack {
    pub fn of_weapon(sword:SwordId)->Self {
        Self{filter:WEAPON_FILTER,from:Some(sword),..Self::default()}
    }

    pub fn list(&self,p:&Player)->List {List::build(p,self.filter,self.from)}

    /// Um comando na grade ou na lista de ações. Devolve se o jogo mudou e precisa ser salvo.
    pub fn press(&mut self,world:&mut World,a:MenuAction)->bool {
        use MenuAction::*;
        let Some(open)=&mut self.actions else {
            self.navigate(&world.player,a);
            return false;
        };
        let piece=open.piece;
        let all=choices(&world.player,&self.marked,piece);
        match a {
            Up=>open.cursor=(open.cursor+all.len()-1)%all.len(),
            Down=>open.cursor=(open.cursor+1)%all.len(),
            Back=>self.actions=None,
            Confirm=>{
                let choice=&all[open.cursor];
                if let Some(why)=choice.blocked {
                    self.note=why.into();
                    return false;
                }
                let act=choice.act;
                self.actions=None;
                return self.apply(world,piece,act);
            }
            _=>return false,
        }
        self.note.clear();
        false
    }

    fn apply(&mut self,world:&mut World,piece:Piece,act:Act)->bool {
        self.note.clear();
        let changed=match act {
            Act::Hand(slot)=>world.player.equip_gear(slot,piece),
            Act::Wear=>if world.player.wears(piece) {
                look(&world.player,piece).and_then(|(item,_)|item.slot()).is_some_and(|slot|world.take_off(slot))
            } else {world.wear(piece)},
            Act::Protect=>{
                world.player.toggle_favorite(piece);
                true
            }
            Act::Mark=>{
                if let Some(mark)=self.marked.iter().position(|&m|m==piece) {
                    self.marked.swap_remove(mark);
                }else{
                    self.marked.push(piece);
                }
                false
            }
        };
        let p=&world.player;
        // Quem passou a ficar protegido sai da seleção.
        self.marked.retain(|&m|!p.protected(m));
        // A ordem pode ter mudado: o cursor acompanha a peça.
        let list=self.list(p);
        self.index=list.position(piece).unwrap_or(self.index.min(list.len.saturating_sub(1)));
        changed
    }

    /// Recicla as marcadas. O cursor fica na mesma peça ou na vizinha.
    pub fn recycle(&mut self,p:&mut Player)->Option<Salvage> {
        let list=self.list(p);
        let before=self.marked.iter()
            .filter(|&&m|list.position(m).is_some_and(|at|at<self.index))
            .count();
        let result=p.recycle_pieces(&self.marked)?;
        self.marked.clear();
        let len=self.list(p).len;
        self.index=(self.index-before).min(len.saturating_sub(1));
        Some(result)
    }

    pub fn navigate(&mut self,p:&Player,a:MenuAction) {
        use MenuAction::*;
        self.note.clear();
        if a==Filter {
            self.filter=if self.filter==WEAPON_FILTER {0}else{(self.filter+1)%FILTERS.len()};
            self.index=0;
            return;
        }
        let list=self.list(p);
        let n=list.len;
        if n==0 {return;}
        let i=self.index.min(n-1);
        let pages=n.div_ceil(PAGE);
        let page=|k:usize| ((k%pages)*PAGE+i%PAGE).min(n-1);
        self.index=match a {
            Left=>(i+n-1)%n,
            Right=>(i+1)%n,
            Up if i<COLS => i+(n-1-i)/COLS*COLS,
            Up=>i-COLS,
            Down if i/COLS==(n-1)/COLS=>i%COLS,
            Down=>(i+COLS).min(n-1),
            Previous=>page(i/PAGE+pages-1),
            Next=>page(i/PAGE+1),
            Confirm=>{
                let piece=list.get(i).unwrap();
                self.actions=Some(Actions{piece,cursor:0});
                i
            }
            _=>i,
        };
    }
}

#[cfg(test)]
mod tests {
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
        for &effect in Effect::of(Item::Weapon(longest)) {
            let mut gear=Gear::plain(1,Item::Weapon(longest),Rarity::Celestial);
            gear.affixes=own.clone();
            gear.effect=Some(effect);
            let mut other=Gear::plain(2,Item::Weapon(longest),Rarity::Celestial);
            other.affixes=theirs.clone();
            let card=Card{gear:&gear,against:Some(&other),set:None,trade:None,worn: Default::default(), new:false,footer:&footer,progress:None,page:0};
            let (pages,height)=crate::spoils::every_page(&card,&data,&font,SHEET);
            let rows=pages.concat();
            assert!(height<=SHEET.h,"{effect:?}: {height}");
            for row in &rows {assert!(row_width(&font,row)<=max,"{}",row.text);}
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
}
