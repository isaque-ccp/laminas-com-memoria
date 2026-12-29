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
            found.push((Reverse(g.rarity),Reverse(g.level),!special,at,g.id));
        }
        found.sort_unstable();
        let len=found.len();
        let mut pieces:Vec<_>=found.into_iter().map(|(..,id)|id).collect();
        if filter==1 {
            let mut by_id:Vec<(Piece,f32)>=p.gear().iter()
                .filter(|g|g.sword().is_some())
                .map(|g|(g.id,g.strength()))
                .collect();
            by_id.sort_unstable_by_key(|x|x.0);
            let strength=|id:Piece|by_id.binary_search_by_key(&id,|x|x.0).map_or(0.0,|at|by_id[at].1);
            pieces.sort_by(|&a,&b|strength(b).total_cmp(&strength(a)));
        } else {
            crate::forge::strongest_first(p,&mut pieces);
        }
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
mod tests;
