//! A mochila mostra cada cópia. O cursor e a seleção só existem enquanto o mundo está parado.
use laminas_core::loot::Rarity;
use laminas_core::player::Player;
use laminas_core::workshop::{Item,Piece};

use crate::screens::MenuAction;

pub const COLS:usize=6;
pub const PAGE:usize=COLS*4;
pub const FILTERS:[&str;4]=["Tudo","Armas","Amuletos","Recicláveis"];

#[derive(Default)]
pub struct Backpack {
    pub index:usize,
    pub filter:usize,
    pub marked:Vec<Piece>,
    pub note:String,
}

/// Mantém só as faixas de índices. Mesmo um save com milhares de cópias custa uma página.
pub struct List {
    runs:Vec<(Piece,usize)>,
    pub len:usize,
}

impl List {
    pub fn new(p:&Player,filter:usize)->Self {
        let mut list=Self{runs:Vec::new(),len:0};
        let collection=p.collection();
        for rarity in Rarity::ALL.into_iter().rev() {
            for &item in &collection {
                if matches!((filter,item),(1,Item::Amulet(_))|(2,Item::Weapon(_))) {continue;}
                let count=p.stock(item)[rarity as usize];
                if count==0 {continue;}
                let n=if filter==3 {p.surplus(item)[rarity as usize]} else {count};
                if n>0 {
                    list.len+=n as usize;
                    list.runs.push((Piece{item,rarity,index:count-n},list.len));
                }
            }
        }
        list
    }

    pub fn get(&self,index:usize)->Option<Piece> {
        let i=self.runs.partition_point(|&(_,end)|end<=index);
        let (mut piece,_)=*self.runs.get(i)?;
        let start=if i==0 {0}else{self.runs[i-1].1};
        piece.index+=(index-start) as u32;
        Some(piece)
    }
}

impl Backpack {
    pub fn navigate(&mut self,p:&Player,a:MenuAction) {
        use MenuAction::*;
        self.note.clear();
        if a==Filter {self.filter=(self.filter+1)%FILTERS.len();self.index=0;return;}
        let list=List::new(p,self.filter);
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
                if p.protected(piece) {
                    self.note=if p.favorite(piece.item) {"Favorito protegido na Forja"} else {"A melhor cópia fica protegida"}.into();
                }else if let Some(mark)=self.marked.iter().position(|&m|m==piece) {
                    self.marked.swap_remove(mark);
                }else{
                    self.marked.push(piece);
                }
                i
            }
            _=>i,
        };
    }
}
