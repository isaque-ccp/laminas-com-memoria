//! A mochila mostra cada cópia. O cursor e a seleção só existem enquanto o mundo está parado.
use laminas_core::loot::Rarity;
use laminas_core::player::Player;
use laminas_core::workshop::{Item,Piece};

/// O que é esta peça e de que grau.
pub fn look(p:&Player,piece:Piece)->Option<(Item,Rarity)> {
    match piece {
        Piece::Gear(id)=>p.gear_by(id).map(|g|(g.item,g.rarity)),
        Piece::Charm{kind,rarity,..}=>Some((Item::Amulet(kind),rarity)),
    }
}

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
                match item {
                    Item::Weapon(id) if filter!=2 => {
                        let mine=p.gear().iter().filter(|g|g.sword()==Some(id)&&g.rarity==rarity);
                        for gear in mine {
                            let piece=Piece::Gear(gear.id);
                            if filter==3 && p.protected(piece) {continue;}
                            list.len+=1;
                            list.runs.push((piece,list.len));
                        }
                    }
                    Item::Amulet(kind) if filter!=1 => {
                        let count=p.bag.count(kind,rarity);
                        let n=if filter==3 {p.surplus(kind)[rarity as usize]} else {count};
                        if n>0 {
                            list.len+=n as usize;
                            list.runs.push((Piece::Charm{kind,rarity,index:count-n},list.len));
                        }
                    }
                    _=>{}
                }
            }
        }
        list
    }

    pub fn get(&self,index:usize)->Option<Piece> {
        let i=self.runs.partition_point(|&(_,end)|end<=index);
        let (mut piece,_)=*self.runs.get(i)?;
        let start=if i==0 {0}else{self.runs[i-1].1};
        if let Piece::Charm{index:first,..}=&mut piece {*first+=(index-start) as u32;}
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
                    self.note=if p.favorite(piece) {"Favorito protegido na Forja"}
                        else {match piece {
                            Piece::Gear(id) if p.in_hand(id)=>"A peça na mão fica protegida",
                            Piece::Gear(_)=>"A única cópia fica protegida",
                            Piece::Charm{..}=>"A melhor cópia fica protegida",
                        }}.into();
                }else if let Some(mark)=self.marked.iter().position(|&m|m==piece) {
                    self.marked.swap_remove(mark);
                }else{
                    self.marked.push(piece);
                    // Marcar todas as cópias de uma arma não dá: uma sempre fica.
                    if p.preview_pieces(&self.marked).is_none() {
                        self.marked.pop();
                        self.note="Uma cópia de cada arma sempre fica".into();
                    }
                }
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
    use laminas_core::math::vec2;
    use laminas_core::world::World;

    use super::*;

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
        bag.navigate(p,MenuAction::Confirm);
        assert_eq!(bag.marked.len(),1);
        bag.navigate(p,MenuAction::Right);
        bag.navigate(p,MenuAction::Confirm);
        assert_eq!(bag.marked.len(),1);
        assert_eq!(bag.note,"Uma cópia de cada arma sempre fica");
    }
}
