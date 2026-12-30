//! A silhueta no chão e a ficha de saque usam o mesmo item e o mesmo grau.
use std::f32::consts::{PI,TAU};
use laminas_core::data::GameData;
use laminas_core::gear::{Affix, AffixKind, Effect, Family, Gear, Side, Slot, compare};
use laminas_core::ground::{Focus, RECYCLE_HOLD};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::TILE;
use laminas_core::player::Player;
use laminas_core::stats::Sheet as StatSheet;
use laminas_core::workshop::Item;
use laminas_core::world::World;
use macroquad::prelude::*;
use crate::gauges::{self, Trade, WARD};
use crate::naming::{self, full_name, gear_name, piece_name, short_name};
use crate::art;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W, corner};
use crate::font::Font;
use crate::hud::{self, BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PAPER, SKY};
use crate::menus::power_text;
use crate::session::Session;
use crate::sprites::{Look, Sheet, Sprites};

fn alpha(c:Color,a:f32)->Color {Color{a,..c}}
fn star(x:f32,y:f32,r:f32,c:Color){
    draw_rectangle(x-0.5,y-r,1.0,2.0*r,c);
    draw_rectangle(x-r*0.72,y-0.5,1.44*r,1.0,c);
    draw_rectangle(x-0.75,y-0.75,1.5,1.5,alpha(PAPER,c.a));
}

/// O desenho em volta da peça depende do grau. Cabe em uns 20 pixels, porque o baú do chefe o
/// usa entre os textos; o que se vê de longe é o `beacon`, só no chão.
pub fn aura(x:f32,y:f32,grade:Rarity,age:u32) {
    let c=hud::rarity_color(grade);
    // Até a rara, um brilho pequeno e parado. O que se mexe é da épica para cima.
    if grade<Rarity::Epic {
        let i=grade as usize;
        draw_circle(x,y,[6.0,7.0,8.0][i],alpha(c,[0.12,0.16,0.20][i]));
        if grade>=Rarity::Uncommon {draw_rectangle(x-8.0,y+3.0,1.0,1.0,c);}
        if grade==Rarity::Rare {star(x+7.0,y-6.0,2.0,c);}
        return;
    }
    let t=age as f32;
    let phase=t*0.085;
    let at=|a:f32,r:f32|vec2(x,y)+Vec2::from_angle(a)*r;
    let pulse=0.5+0.5*phase.sin();
    draw_circle(x,y,13.0+2.0*pulse,alpha(c,0.26));
    match grade {
        Rarity::Common|Rarity::Uncommon|Rarity::Rare=>{}
        Rarity::Epic=>{
            for i in 0..2 {
                let a=if i==0 {phase*0.55}else{-phase*0.55};
                let r=13.0+3.0*pulse+i as f32*3.0;
                draw_poly_lines(x,y,4,r,a.to_degrees(),1.5,c);
                for p in [at(a,r),at(a+PI,r)] {star(p.x,p.y,3.0,PAPER);}
            }
        }
        Rarity::Legendary=>{
            for i in 0..10{
                let a=phase*0.24+i as f32*TAU/10.0;
                let p=at(a,9.0);
                let q=at(a,if i%2==0 {15.0+4.0*pulse}else{12.0});
                draw_line(p.x,p.y,q.x,q.y,1.4,alpha(c,0.86));
                if i%2==0 {star(q.x,q.y,1.8,GOLD);}
            }
        }
        Rarity::Mythic=>{
            for i in 0..4 {
                let a=phase*0.7+i as f32*PI*0.5;
                let mut last=at(a,9.0);
                for j in 1..6 {
                    let q=at(a+j as f32*0.22,10.0+((age/3+j*5+i*7)%8) as f32);
                    draw_line(last.x,last.y,q.x,q.y,1.5,c);
                    last=q;
                }
                star(last.x,last.y,2.0,PAPER);
            }
        }
        Rarity::Celestial=>{
            draw_circle_lines(x,y,14.0+pulse,1.0,GOLD);
            for i in 0..8 {
                let a=phase*0.35+i as f32*PI/4.0;
                let p=at(a,15.0+2.0*(a*4.0+phase).sin());
                star(p.x,p.y,if i%2==0 {3.5}else{1.6},if i%2==0 {PAPER}else{GOLD});
            }
            for sign in [-1.0,1.0] {
                for j in 0..3 {
                    let h=j as f32*3.0;
                    draw_line(x+sign*10.0,y+h,x+sign*(22.0-h),y-6.0+h*2.0-pulse*3.0,1.6,GOLD);
                }
            }
        }
    }
}

/// Quanto o clarão sobe do chão. Até a rara, nada.
fn height(grade:Rarity)->f32 {
    [0.0,0.0,0.0,60.0,76.0,108.0,170.0][grade as usize]
}

/// O clarão no chão, da épica para cima. Cada grau soma algo ao anterior.
fn beacon(x:f32,base:f32,grade:Rarity,age:u32,bodies:&[Vec2]) {
    let c=hud::rarity_color(grade);
    if grade<Rarity::Epic {
        draw_ellipse_lines(x,base,5.0,2.0,0.0,1.0,alpha(c,0.6));
        return;
    }
    let t=age as f32;
    let rank=grade as usize-Rarity::Epic as usize;
    let pulse=0.5+0.5*(t*0.085).sin();
    let top=(t/8.0).min(1.0)*height(grade);
    // Três faixas, da mais larga e apagada ao fio claro do meio.
    let wide=[10.0,13.0,17.0,22.0][rank]+2.0*pulse;
    // Com alguém dentro do clarão, ele afina: o personagem e os avisos dos inimigos continuam à vista.
    let over=bodies.iter().any(|b|(b.x-x).abs()<30.0 && b.y<base+20.0 && b.y>base-top-8.0);
    let veil=if over {0.35}else{1.0};
    for (w,a) in [(wide,if rank==0 {0.3}else{0.2}),(wide*0.45,0.42),(1.0+(rank/2) as f32,0.9)]{
        draw_rectangle(x-w/2.0,base-top,w,top,alpha(c,a*veil));
    }
    // A sombra por baixo destaca a cor em qualquer chão.
    draw_ellipse(x,base,wide+3.0,wide*0.42,0.0,alpha(DARK,0.35));
    draw_ellipse(x,base,wide,wide*0.38,0.0,alpha(c,0.3));
    draw_ellipse_lines(x,base,9.0,3.5,0.0,1.0,c);
    // Ondas que se abrem no chão: a lendária tem uma; a mítica, duas; a celestial, três.
    for i in 0..rank {
        let p=(t/48.0+i as f32/rank as f32).fract();
        let r=9.0+p*(12.0+6.0*rank as f32);
        draw_ellipse_lines(x,base,r,r*0.4,0.0,1.0,alpha(c,1.0-p));
    }
    // Faíscas que sobem pelo clarão.
    for i in 0..[0,3,6,9][rank] {
        let p=(t/70.0+i as f32*0.37).fract();
        let side=(i as f32*2.3+t*0.04).sin()*wide*0.7;
        let spark=if i%3==0 {PAPER}else{c};
        draw_rectangle(x+side,base-p*top,1.0,2.0,alpha(spark,1.0-p));
    }
    if grade==Rarity::Celestial {
        for side in [-14.0,14.0] {
            draw_rectangle(x+side-1.0,base-top*0.55,2.0,top*0.55,alpha(c,0.25+0.2*pulse));
        }
    }
}

fn lift(age:u32,r:Rarity)->f32 {
    let a=age as f32;
    let p=(a/22.0).min(1.0);
    let h=[9.0,12.0,15.0,16.0,18.0,20.0,23.0][r as usize];
    10.0+h*(PI*p).sin()+1.8*(a*0.09).sin()
}

/// `ether` é a peça que troca vida por escudo: o contorno dela é azul.
fn show(sprites:&Sprites,(item,origin,ether):(Item,Option<Realm>,bool),grade:Rarity,age:u32,x:f32,base:f32,bodies:&[Vec2]){
    let y=base-lift(age,grade);
    beacon(x,base,grade,age,bodies);
    aura(x,y,grade,age);
    let p=1.0-(age as f32/22.0).min(1.0);
    let turn=p*p*match grade {
        Rarity::Common=>0.3,Rarity::Uncommon=>-0.9,Rarity::Rare=>PI,
        Rarity::Epic=>-TAU,Rarity::Legendary=>TAU,Rarity::Mythic=>-1.5*TAU,Rarity::Celestial=>2.0*TAU
    };
    let (sheet,id,corner,angle,scale)=match item{
        Item::Wear(slot,family)=>(Sheet::Wear,hud::wear_frame(slot,family),(x-8.0,y-8.0),turn,1.25),
        Item::Weapon(id)=>(Sheet::Swords,art::sword_frame(id,origin),(x-20.0,y-8.0),turn-PI*0.25,0.78),
        Item::Amulet(k)=>(Sheet::Loot,k as u32,(x-8.0,y-8.0),turn,1.25),
    };
    let look=Look{turn:angle,scale:scale*(1.0-0.42*p),..Look::default()};
    let lead=if sheet==Sheet::Swords {art::sword_lead(id)*look.scale} else {0.0};
    let corner=(corner.0+angle.cos()*lead,corner.1+angle.sin()*lead);
    // O azul fica junto da peça e o escuro por fora dele, para se ler em qualquer chão.
    // Os quatro lados primeiro; o contorno azul usa também os cantos, para não ter falhas.
    let around=[(1.0,0.0),(-1.0,0.0),(0.0,1.0),(0.0,-1.0),(0.7,0.7),(-0.7,0.7),(0.7,-0.7),(-0.7,-0.7)];
    let (sides,rims):(usize,&[(f32,Color)])=if ether {
        let pulse=0.5+0.5*(age as f32/18.0).sin();
        draw_circle(x,y,9.0+2.0*pulse,alpha(WARD,0.22+0.12*pulse));
        (8,&[(2.0,DARK),(1.0,WARD)])
    } else {
        (4,&[(1.0,DARK)])
    };
    for &(reach,tint) in rims {
        for (dx,dy) in &around[..sides] {
            sprites.draw(sheet,id,(corner.0+dx*reach,corner.1+dy*reach),Look{white:true,tint,..look});
        }
    }
    sprites.draw(sheet,id,corner,look);
}

fn label(data:&GameData,item:Item,origin:Option<Realm>,ethereal:bool,rarity:Rarity)->(String,&'static str){
    (full_name(item,origin,ethereal,data),hud::full_grade(item,rarity,ethereal))
}

/// O texto em cima da peça mais próxima no chão.
pub(crate) fn ground_label(
    data: &GameData,
    item: Item,
    origin: Option<Realm>,
    ethereal: bool,
    rarity: Rarity,
    level: u32,
) -> String {
    let (name, grade) = label(data, item, origin, ethereal, rarity);
    format!("{name}  /  {grade}  Nv {level}")
}

/// O que o cartão de anúncio escreve nas duas linhas, e a largura que ele toma.
pub(crate) fn reveal_card(
    data: &GameData,
    r: & crate::session::Reveal,
    font: &Font,
) -> (String, String, &'static str, f32) {
    let (name, grade) = label(data, r.item, r.origin, r.ethereal, r.rarity);
    let grade = format!("{grade}  Nv {}", r.level);
    let state = if r.new {
        "Nova!"
    } else if r.collected {
        "Guardado"
    } else {
        "No chão"
    };
    let wide = font.width(&name).max(font.width(&grade) + 8 + font.width(state));
    let w = 137.0_f32.max(wide as f32 + 39.0);
    (name, grade, state, w)
}

pub fn ground(s:&Session,sprites:&Sprites,font:&Font,view:Rect) {
    let around=s.world.enemies.iter().map(|e|e.pos).chain([s.world.player.pos]);
    let bodies:Vec<Vec2>=around.map(|p|vec2(p.x,p.y)).collect();
    let mut nearest=None;
    let mut dist=90.0;
    for d in &s.world.drops {
        let Some((item,r))=d.prize.equipment() else {continue};
        // O clarão de uma peça logo abaixo da tela ainda aparece nela.
        let reach=Rect::new(view.x-24.0,view.y,view.w+48.0,view.h+height(r));
        if !reach.contains(vec2(d.pos.x,d.pos.y)) {continue;}
        let origin=match &d.prize {Prize::Gear(g)=>g.origin,Prize::Orb|Prize::Craft(_)=>None};
        let ether=matches!(&d.prize,Prize::Gear(g) if g.trades_life());
        show(sprites,(item,origin,ether),r,d.age,d.pos.x,d.pos.y,&bodies);
        let gap=(d.pos-s.world.player.pos).length();
        if gap<dist && d.age>135 && view.contains(vec2(d.pos.x,d.pos.y)) {
            nearest=Some((d,item,r));dist=gap;
        }
    }
    // A peça em foco já tem a ficha.
    if let Some((d,item,r))=nearest.filter(|(d,..)|in_focus(&s.world)!=Some(d.id)) {
        let (origin,ethereal,level)=match &d.prize {
            Prize::Gear(g)=>(g.origin,g.ethereal,g.level),
            Prize::Orb|Prize::Craft(_)=>(None,false,1),
        };
        let text=ground_label(&s.world.data,item,origin,ethereal,r,level);
        let w=font.width(&text) as f32+9.0;
        let x=(d.pos.x-w/2.0).clamp(view.x+1.0,view.x+view.w-w-1.0);
        let y=(d.pos.y-42.0).max(view.y+1.0);
        draw_rectangle(x,y,w,13.0,alpha(DARK,0.93));
        naming::centered(font,&s.world.data,&text,x+w/2.0,y,hud::rarity_color(r));
    }
    // O orbe mais perto diz o nome, se nenhuma peça está dizendo o dela ali.
    let player=s.world.player.pos;
    let orbs=s.world.drops.iter().filter_map(|d| match d.prize {Prize::Craft(orb)=>Some((d,orb)),_=>None});
    let close=orbs.filter(|(d,_)| d.age>30 && (d.pos-player).length()<90.0 && view.contains(vec2(d.pos.x,d.pos.y)))
        .min_by(|a,b| (a.0.pos-player).length().total_cmp(&(b.0.pos-player).length()));
    if let Some((d,orb))=close.filter(|_| nearest.is_none()) {
        let text=s.world.data.orb(orb).name.as_str();
        let w=font.width(text) as f32+9.0;
        let x=(d.pos.x-w/2.0).clamp(view.x+1.0,view.x+view.w-w-1.0);
        let y=(d.pos.y-34.0).max(view.y+1.0);
        draw_rectangle(x,y,w,13.0,alpha(DARK,0.93));
        naming::centered(font,&s.world.data,text,x+w/2.0,y,hud::rarity_color(crate::craft::orb_grade(orb)));
    }
}

pub fn cards(s:&Session,sprites:&Sprites,font:&Font){
    for (i,r) in s.reveals.iter().rev().take(2).enumerate(){
        let (name,grade,state,w)=reveal_card(&s.world.data,r,font);
        let c=hud::rarity_color(r.rarity);
        let slide=(1.0-(r.age as f32/9.0).min(1.0)).powi(2);
        let edge=r.age.saturating_sub(125) as f32/17.0;
        let x=316.0-w+slide*20.0+edge.powi(2)*145.0;
        let y=4.0+i as f32*33.0;
        draw_rectangle(x+1.0,y+1.5,w,31.0,alpha(BLACK,0.45));
        draw_rectangle(x,y,w,31.0,alpha(DARK,0.96));
        draw_rectangle(x,y,31.0,31.0,alpha(c,0.16));
        draw_rectangle(x,y,2.0,31.0,c);
        draw_rectangle(x,y+30.0,w*(1.0-r.age as f32/142.0),1.0,c);
        if r.trades {
            gauges::ether_glow(sprites,r.item,(x+16.0,y+15.0),1.18,r.age);
        }
        match r.item{
            Item::Wear(..)=>hud::item_icon(sprites,(r.item,None),(x+16.0,y+15.0),1.18),
            Item::Weapon(id)=>hud::sword_icon(sprites,art::sword_frame(id,r.origin),x+16.0,y+15.0,0.86),
            Item::Amulet(k)=>hud::charm_icon(sprites,k,(x+16.0,y+15.0),1.42,WHITE),
        }
        naming::draw(font,&s.world.data,&name,x+35.0,y+2.0,PAPER);
        font.draw(&grade,x+35.0,y+15.0,c);
        font.draw(state,x+w-4.0-font.width(state) as f32,y+15.0,if r.new {GOLD}else{FADED});
    }
}

/// Passo entre as linhas da ficha: um pouco menor que o da fonte, para a ficha mais cheia caber.
const STEP: f32 = 9.5;
/// O passo de uma ficha com troca que não cabe de outro jeito.
const TIGHT: f32 = 8.5;
/// Margem da ficha nos lados.
const SIDE: f32 = 4.0;
/// Sobra em cima e embaixo, onde fica a barra de reciclar.
const PAD: f32 = 8.0;
/// Coluna dos valores dos status.
const VALUE_AT: f32 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Name,
    Grade,
    /// Etérea e amaldiçoada.
    State,
    Set,
    Rival,
    /// "FORÇA" e "JEITO".
    Heading,
    Stat,
    /// Um espaço em que ainda cabe um status.
    Empty,
    Effect,
    /// O texto do efeito, embaixo do nome dele.
    Detail,
    /// A vida que a peça troca e o escudo que entra no lugar.
    Trade,
    /// Em que página se está.
    More,
}

/// Uma linha da ficha. `delta` é o ganho (ou a perda) em relação à peça comparada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub value: String,
    pub delta: Option<i32>,
    /// Quando verdadeiro, `delta` está em décimos (ex.: 5 vira "0,5").
    pub tenths: bool,
    pub unit: &'static str,
    /// O efeito da peça comparada que esta não tem.
    pub lost: Option<String>,
    /// Na Forja, depois de um orbe: o que a linha era antes.
    pub was: Option<String>,
    pub tone: Tone,
    /// O status da linha, cujo nome pode encolher.
    pub kind: Option<AffixKind>,
    /// O tier do status, de 1 a 6.
    pub tier: Option<u8>,
    /// O status está selado: nenhum orbe mexe nele.
    pub sealed: bool,
    /// De que lado da peça é a linha.
    pub side: Option<Side>,
    /// As colunas juntas, para a linha caber inteira.
    pub tight: bool,
}

fn line(tone: Tone, text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        value: String::new(),
        delta: None,
        tenths: false,
        unit: "",
        lost: None,
        was: None,
        tone,
        kind: None,
        tier: None,
        sealed: false,
        side: None,
        tight: false,
    }
}

pub fn name_of(item: Item, data: &GameData) -> &str {
    match item {
        Item::Wear(slot, family) => &data.loot.wear.names[slot as usize][family as usize],
        Item::Weapon(id) => &data.sword(id).name,
        Item::Amulet(kind) => &data.loot.charm(kind).name,
    }
}

/// Quantas peças do conjunto deste reino o jogador teria vestidas com `gear`. Para em quatro, que já
/// completam o conjunto.
pub fn set_count(player: &Player, gear: &Gear) -> Option<usize> {
    let slot = gear.item.slot()?;
    let realm = gear.item.realm()?;
    let current = player.set(realm);
    let replaces = player
        .worn(slot)
        .is_some_and(|worn| worn.item.realm() == Some(realm));
    Some((current + usize::from(!replaces)).min(4))
}

fn realm_name(realm: Realm) -> &'static str {
    match realm {
        Realm::Forge => "Forja",
        Realm::Blood => "Sangue",
        Realm::Venom => "Veneno",
    }
}

fn realm_color(realm: Realm) -> Color {
    match realm {
        Realm::Forge => ORANGE,
        Realm::Blood => aura::CRIMSON,
        Realm::Venom => aura::VENOM,
    }
}

/// Um valor em décimos, com vírgula só quando precisa: 130 é "13" e 2 é "0,2".
pub(crate) fn decimal(tenths: u32) -> String {
    match tenths % 10 {
        0 => (tenths / 10).to_string(),
        rest => format!("{},{rest}", tenths / 10),
    }
}

pub(crate) fn roman(tier: u8) -> &'static str {
    ["I", "II", "III", "IV", "V", "VI"][usize::from(tier.clamp(1, 6)) - 1]
}

/// Quantos espaços vazios só este lado pode usar. Os que sobram servem a qualquer um dos dois.
fn only_of(gear: &Gear, side: Side) -> usize {
    let free = gear.rarity.spaces().saturating_sub(gear.affixes.len());
    let other = match side {
        Side::Force => Side::Way,
        Side::Way => Side::Force,
    };
    free.saturating_sub(gear.room(other))
}

fn empty(side: Option<Side>) -> Line {
    Line {
        side,
        ..line(Tone::Empty, "(vazio)")
    }
}

/// Os status da peça e os que só a comparada tem, separados em Força e Jeito, com o valor na nova e o
/// que muda. Depois, os espaços vazios.
fn stat_lines(all: &mut Vec<Line>, gear: &Gear, rows: &[(AffixKind, u32, u32)], data: &GameData, compared: bool) {
    let free = gear.rarity.spaces().saturating_sub(gear.affixes.len());
    let mut either = free;
    for (side, heading) in [(Side::Force, "FORÇA"), (Side::Way, "JEITO")] {
        let of_side = || rows.iter().filter(move |r| r.0.side() == side);
        let empties = only_of(gear, side);
        either = either.saturating_sub(empties);
        if of_side().next().is_none() && empties == 0 {
            continue;
        }
        all.push(Line {
            side: Some(side),
            ..line(Tone::Heading, heading)
        });
        let row = |&(kind, new, old): &(AffixKind, u32, u32)| {
            let unit = if kind.flat() { "" } else { "%" };
            let value = if new > 0 {
                format!("+{}{unit}", decimal(new))
            } else {
                "–".into()
            };
            let change = new as i32 - old as i32;
            let tenths = change % 10 != 0;
            let change = if tenths { change } else { change / 10 };
            let own = gear.affixes.iter().find(|a| a.kind == kind);
            let name = data.loot.affixes[kind as usize].name.as_str();
            // Desfeito o éter, o status fica guardado na peça, sem agir.
            let asleep = kind == AffixKind::Ward && new > 0 && !gear.ethereal;
            Line {
                value,
                delta: compared.then_some(change),
                tenths,
                unit,
                kind: Some(kind),
                tier: own.map(|a| a.tier),
                sealed: own.is_some() && gear.sealed == Some(kind),
                side: Some(side),
                ..if asleep {
                    line(Tone::Empty, format!("{name} (parado)"))
                } else {
                    line(Tone::Stat, name)
                }
            }
        };
        all.extend(of_side().filter(|r| r.1 > 0).map(row));
        all.extend((0..empties).map(|_| empty(Some(side))));
        all.extend(of_side().filter(|r| r.1 == 0).map(row));
    }
    all.extend((0..either).map(|_| empty(None)));
}

pub(crate) fn percent_text(value: f32) -> String {
    let tenths = (value * 1000.0).round() as i32;
    if tenths % 10 == 0 {
        format!("{}%", tenths / 10)
    } else {
        format!("{},{}%", tenths / 10, (tenths % 10).abs())
    }
}

fn wear_power(item: Item, power: f32) -> String {
    match item {
        Item::Wear(Slot::Helm, _) => format!("+{} de vida", power.round() as i32),
        Item::Wear(Slot::Glove, _) => format!("+{} de dano", percent_text(power)),
        Item::Wear(Slot::Belt, _) => format!("+{} de fôlego", power.round() as i32),
        Item::Wear(Slot::Boot, _) => format!("-{} no fôlego da esquiva", percent_text(power)),
        Item::Wear(Slot::Ring, _) => format!("+{} de crítico", percent_text(power)),
        Item::Amulet(kind) => power_text(kind, power),
        Item::Weapon(_) | Item::Wear(Slot::Amulet, _) => String::new(),
    }
}

fn power_delta(item: Item, new: f32, old: f32) -> (i32, bool, &'static str) {
    let points = matches!(
        item,
        Item::Wear(Slot::Helm | Slot::Belt, _)
            | Item::Amulet(CharmKind::Heart | CharmKind::Wind | CharmKind::Thirst)
    );
    if points {
        ((new - old).round() as i32, false, "")
    } else {
        let tenths = ((new - old) * 1000.0).round() as i32;
        if tenths % 10 == 0 {
            (tenths / 10, false, "%")
        } else {
            (tenths, true, "%")
        }
    }
}

fn same_kind(a: Item, b: Item) -> bool {
    match (a, b) {
        (Item::Weapon(x), Item::Weapon(y)) => x == y,
        (Item::Amulet(x), Item::Amulet(y)) => x == y,
        (Item::Wear(x, _), Item::Wear(y, _)) => x == y,
        _ => false,
    }
}

/// O que a ficha diz de uma peça, comparada com `against`.
pub fn lines(
    gear: &Gear,
    against: Option<&Gear>,
    set: Option<usize>,
    data: &GameData,
    worn: impl Into<StatSheet>,
) -> Vec<Line> {
    let grade = hud::full_grade(gear.item, gear.rarity, gear.ethereal);
    let mut all = vec![
        line(Tone::Name, gear_name(gear, data)),
        line(Tone::Grade, format!("{grade}  Nv {}", gear.level)),
    ];
    for (has, state) in [(gear.ethereal, "Etérea"), (gear.cursed, "Amaldiçoada")] {
        if has {
            all.push(line(Tone::State, state));
        }
    }
    match gear.item {
        Item::Weapon(_) => weapon_lines(&mut all, gear, against, data, worn.into()),
        Item::Wear(..) | Item::Amulet(_) => wear_lines(&mut all, gear, against, set, data),
    }
    let of = |effect: Effect| data.loot.effects.iter().find(|e| e.kind == effect);
    let mine: Vec<_> = gear.effects().filter_map(of).collect();
    // O efeito que se perde na troca também pesa na escolha.
    let lost: Vec<_> = against
        .into_iter()
        .flat_map(Gear::effects)
        .filter(|&old| gear.effects().all(|new| new != old))
        .filter_map(of)
        .collect();
    for i in 0..mine.len().max(lost.len()) {
        let none = if i == 0 { "Sem efeito" } else { "" };
        all.push(Line {
            lost: lost.get(i).map(|def| def.name.clone()),
            ..line(Tone::Effect, mine.get(i).map_or(none, |def| &def.name))
        });
        if let Some(def) = mine.get(i) {
            all.push(line(Tone::Detail, def.text.as_str()));
        }
    }
    all
}

fn weapon_lines(
    all: &mut Vec<Line>,
    gear: &Gear,
    against: Option<&Gear>,
    data: &GameData,
    worn: StatSheet,
) {
    let change = compare(gear, against, data, worn);
    if let Some(old) = against {
        let grade = hud::blade_rarity(old.rarity);
        let base = if old.item != gear.item {
            format!("contra {}", piece_name(old.item, old.origin, data))
        } else if old.origin != gear.origin {
            // A mesma arma do viajante, nascida em outro lugar, tem outro tema.
            let from = old.origin.map_or(" do ferreiro", naming::suffix);
            format!("contra a{from}, {grade}")
        } else {
            format!("contra a sua, {grade}")
        };
        let whose = if old.level != gear.level {
            format!("{base}  Nv {}", old.level)
        } else {
            base
        };
        all.push(line(Tone::Rival, whose));
        all.push(Line {
            delta: Some(change.pace),
            unit: "%",
            ..line(Tone::Stat, "Dano por segundo")
        });
    }
    stat_lines(all, gear, &change.rows, data, against.is_some());
}

fn wear_lines(
    all: &mut Vec<Line>,
    gear: &Gear,
    against: Option<&Gear>,
    set: Option<usize>,
    data: &GameData,
) {
    if let Some((realm, count)) = gear.item.realm().zip(set) {
        all.push(line(Tone::Set, format!("{} {count}/4", realm_name(realm))));
    }
    if let Some(old) = against {
        let base = if same_kind(gear.item, old.item) {
            format!("contra a sua, {}", hud::blade_rarity(old.rarity))
        } else {
            format!("contra {}", gear_name(old, data))
        };
        let whose = if old.level != gear.level {
            format!("{base}  Nv {}", old.level)
        } else {
            base
        };
        all.push(line(Tone::Rival, whose));
    }
    let power = gear.power(&data.loot);
    let (delta, tenths, unit) = match against.filter(|old| same_kind(gear.item, old.item)) {
        Some(old) => {
            let (d, t, u) = power_delta(gear.item, power, old.power(&data.loot));
            (Some(d), t, u)
        }
        None => (None, false, ""),
    };
    all.push(Line {
        delta,
        tenths,
        unit,
        ..line(Tone::Stat, wear_power(gear.item, power))
    });
    let change = compare(gear, against, data, 0.0);
    stat_lines(all, gear, &change.rows, data, against.is_some());
}

/// As duas linhas da troca, com o que muda contra a comparada: ficar com mais vida é ganho.
pub(crate) fn trade_lines(trade: Trade) -> [Line; 2] {
    let signed = |v: f32| match v.round() as i32 {
        0 => "–".to_string(),
        n => format!("{n:+}"),
    };
    let row = |text: &str, value: f32, delta: Option<f32>| Line {
        value: signed(value),
        delta: delta.map(|d| d.round() as i32),
        ..line(Tone::Trade, text)
    };
    let (out, ward) = trade.new;
    [
        row("Vida que sai", -out, trade.old.map(|(old, _)| old.round() - out.round())),
        row("Escudo", ward, trade.old.map(|(_, old)| ward.round() - old.round())),
    ]
}

/// Com o que comparar uma peça: a mesma arma, se está em uma das mãos, ou a arma ativa. Qualquer
/// peça de vestir, com a que está vestida no mesmo espaço.
pub fn rival(player: &Player, gear: &Gear) -> Option<Gear> {
    if let Some(slot) = gear.item.slot() {
        return player.worn(slot).cloned();
    }
    let id = gear.sword()?;
    let held = player.equipped.contains(&Some(id));
    let sword = if held { Some(id) } else { player.sword() };
    sword.and_then(|sword| player.gear_of(sword)).cloned()
}

/// Se é a primeira arma ou o primeiro amuleto deste tipo.
pub fn never_owned(player: &Player, gear: &Gear) -> bool {
    match gear.item {
        Item::Weapon(id) => !player.owned.contains(&id),
        Item::Amulet(_) => player.current(gear.item).is_none(),
        Item::Wear(..) => false,
    }
}

/// Uma ficha a desenhar. O rodapé e a barra são de quem chama.
#[derive(Clone, Copy)]
pub struct Card<'a> {
    pub gear: &'a Gear,
    pub against: Option<&'a Gear>,
    /// Quantas peças deste reino o jogador teria vestidas com esta peça.
    pub set: Option<usize>,
    /// A vida e o escudo que esta peça e a comparada trocam.
    pub trade: Option<Trade>,
    /// Os status do que o jogador veste, que se somam aos da arma.
    pub worn: StatSheet,
    /// Mostra "Nova!" ao lado do grau.
    pub new: bool,
    pub footer: &'a [&'a str],
    /// Quanto da barra de baixo está cheio.
    pub progress: Option<f32>,
    /// A página à vista, quando a ficha não cabe em uma. Passa da última para a primeira.
    pub page: usize,
}

pub(crate) fn mark(line: &Line) -> String {
    let unit = line.unit;
    if let Some(lost) = &line.lost {
        return format!("↓ {lost}");
    }
    if let Some(was) = &line.was {
        return was.clone();
    }
    match line.delta {
        None => String::new(),
        Some(0) => "igual".into(),
        Some(d) => {
            let arrow = if d > 0 { "↑" } else { "↓" };
            let mag = d.abs();
            if line.tenths {
                format!("{arrow} {},{}{unit}", mag / 10, mag % 10)
            } else {
                format!("{arrow} {mag}{unit}")
            }
        }
    }
}

/// A largura do cadeado do status selado.
const SEAL_W: u32 = 7;

/// O espaço entre as colunas de uma linha.
fn gap(line: &Line) -> u32 {
    if line.tight { 2 } else { 4 }
}

/// Onde começam o valor, o tier e o cadeado de uma linha, e onde o último deles acaba.
fn columns(font: &Font, line: &Line) -> (u32, u32, u32, u32) {
    let mut end = font.width(&line.text);
    let mut value = end;
    if !line.value.is_empty() {
        // O valor começa na coluna dele, ou depois de um nome mais largo que ela.
        value = end.max(VALUE_AT as u32 - 4) + if line.tight { 3 } else { 4 };
        end = value + font.width(&line.value);
    }
    let mut tier = end;
    if let Some(n) = line.tier {
        tier = end + gap(line);
        end = tier + font.width(roman(n));
    }
    let mut seal = end;
    if line.sealed {
        seal = end + gap(line) - 1;
        end = seal + SEAL_W;
    }
    (value, tier, seal, end)
}

/// A largura que uma linha toma, para conferir nos testes que nada sai da ficha.
pub(crate) fn row_width(font: &Font, line: &Line) -> u32 {
    let mut width = columns(font, line).3;
    if line.delta.is_some() || line.lost.is_some() || line.was.is_some() {
        let gap = if width > 0 { gap(line) } else { 0 };
        width += gap + font.width(&mark(line));
    }
    width
}

/// Faz uma linha caber em `max`: as colunas juntas, o nome curto, o que muda na linha de baixo ou o
/// texto quebrado.
fn fit(font: &Font, mut from: Line, max: u32) -> Vec<Line> {
    if row_width(font, &from) <= max {
        return vec![from];
    }
    if let Some(kind) = from.kind {
        // O nome inteiro vale mais que a folga entre as colunas.
        for (name, tight) in [(None, true), (Some(short_name(kind)), false), (Some(short_name(kind)), true)] {
            let mut tried = from.clone();
            tried.tight = tight;
            if let Some(name) = name {
                tried.text = name.to_string();
            }
            if row_width(font, &tried) <= max {
                return vec![tried];
            }
        }
        from.text = short_name(kind).to_string();
    }
    if from.delta.is_some() || from.lost.is_some() || from.was.is_some() {
        let under = Line {
            delta: from.delta.take(),
            lost: from.lost.take(),
            was: from.was.take(),
            tenths: from.tenths,
            unit: from.unit,
            side: from.side,
            ..line(from.tone, "")
        };
        let mut all = fit(font, from, max);
        all.push(under);
        return all;
    }
    if !from.value.is_empty() {
        return vec![from];
    }
    let parts = font.wrap(&from.text, max);
    parts
        .into_iter()
        .map(|text| Line {
            text,
            ..from.clone()
        })
        .collect()
}

/// Linhas que não se separam na virada da página, e o título do lado delas.
struct Block {
    heading: Option<Line>,
    lines: Vec<Line>,
}

/// Todas as linhas da ficha, sem olhar a largura.
fn whole(card: &Card, data: &GameData) -> Vec<Line> {
    let mut all = lines(card.gear, card.against, card.set, data, card.worn);
    if let Some(trade) = card.trade {
        // Antes do efeito, que é sempre o último e tem o texto embaixo.
        let at = all.iter().position(|l| l.tone == Tone::Effect).unwrap_or(all.len());
        all.splice(at..at, trade_lines(trade));
    }
    all
}

/// As linhas já na largura de `area`, em blocos. O primeiro é o nome.
fn blocks(all: Vec<Line>, font: &Font, area: Rect) -> Vec<Block> {
    let max = (area.w - 2.0 * SIDE) as u32;
    let mut blocks: Vec<Block> = Vec::new();
    let mut heading: Option<Line> = None;
    let mut before = None;
    for one in all {
        let tone = one.tone;
        if one.side.is_none() {
            heading = None;
        }
        // O título fica com o primeiro status dele, o efeito com o começo do texto e as duas linhas
        // da troca juntas.
        let joined = matches!(
            (before, tone),
            (Some(Tone::Heading), _) | (Some(Tone::Trade), Tone::Trade) | (Some(Tone::Effect), Tone::Detail)
        );
        let rows = fit(font, one, max);
        if tone == Tone::Heading {
            heading = rows.first().cloned();
        }
        match blocks.last_mut() {
            Some(block) if joined => block.lines.extend(rows),
            _ => blocks.push(Block {
                heading: heading.clone().filter(|_| tone != Tone::Heading),
                lines: rows,
            }),
        }
        before = Some(tone);
    }
    blocks
}

fn footer_rows(card: &Card, font: &Font, area: Rect) -> usize {
    let max = (area.w - 2.0 * SIDE) as u32;
    card.footer.iter().map(|f| font.wrap(f, max).len()).sum()
}

fn pages(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Vec<Line>>, f32) {
    paginate(whole(card, data), card, font, area)
}

/// As páginas da ficha e o passo das linhas. Quase toda ficha cabe em uma, no passo de sempre ou mais
/// junto; o resto vira a página, sem calar nada.
pub(crate) fn paginate(all: Vec<Line>, card: &Card, font: &Font, area: Rect) -> (Vec<Vec<Line>>, f32) {
    let blocks = blocks(all, font, area);
    let footer = footer_rows(card, font, area);
    let whole: Vec<Line> = blocks.iter().flat_map(|b| b.lines.iter().cloned()).collect();
    for step in [STEP, TIGHT] {
        if ((whole.len() + footer) as f32 * step + PAD).ceil() <= area.h {
            return (vec![whole], step);
        }
    }
    let fits = ((area.h - PAD) / STEP) as usize;
    let mut blocks = blocks.into_iter();
    // O nome se repete em toda página, e a última linha diz em qual se está.
    let head = blocks.next().map_or_else(Vec::new, |b| b.lines);
    let room = fits.saturating_sub(footer + head.len() + 1).max(1);
    let mut bodies: Vec<Vec<Line>> = vec![Vec::new()];
    for block in blocks {
        let body = bodies.last_mut().expect("sempre há uma página");
        if body.len() + block.lines.len() > room && !body.is_empty() {
            bodies.push(Vec::new());
        }
        let body = bodies.last_mut().expect("sempre há uma página");
        // Na página nova, o lado diz de novo o nome dele.
        if body.is_empty() {
            body.extend(block.heading);
        }
        body.extend(block.lines);
    }
    let count = bodies.len();
    let pages = bodies
        .into_iter()
        .enumerate()
        .map(|(n, body)| {
            let more = line(Tone::More, format!("V mais {}/{count}", n + 1));
            head.iter().cloned().chain(body).chain([more]).collect()
        })
        .collect();
    (pages, STEP)
}

/// A altura da ficha: a da página mais cheia, para ela não pular na virada.
pub(crate) fn tall(pages: &[Vec<Line>], step: f32, card: &Card, font: &Font, area: Rect) -> f32 {
    let longest = pages.iter().map(Vec::len).max().unwrap_or(0);
    ((longest + footer_rows(card, font, area)) as f32 * step + PAD).ceil()
}

/// Todas as páginas de uma vez, com a altura da ficha.
#[cfg(test)]
pub(crate) fn every_page(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Vec<Line>>, f32) {
    let (pages, step) = pages(card, data, font, area);
    let height = tall(&pages, step, card, font, area);
    (pages, height)
}

/// A página à vista, o passo das linhas e a altura da ficha, a mesma em todas as páginas.
fn page(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Line>, f32, f32) {
    let (mut pages, step) = pages(card, data, font, area);
    let height = tall(&pages, step, card, font, area);
    let at = card.page % pages.len();
    (pages.swap_remove(at), step, height)
}

/// As linhas da página à vista, e a altura que a ficha ocupa.
#[cfg(test)]
pub(crate) fn layout(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Line>, f32) {
    let (rows, _, height) = page(card, data, font, area);
    (rows, height)
}

/// O cadeado de um status selado.
fn padlock(x: f32, y: f32, color: Color) {
    draw_rectangle_lines(x + 1.5, y, 4.0, 5.0, 1.4, color);
    draw_rectangle(x, y + 3.0, SEAL_W as f32, 5.0, color);
    draw_rectangle(x + 3.0, y + 4.5, 1.0, 2.0, DARK);
}

/// Desenha a ficha de uma peça no alto de `area`. Devolve a altura usada.
pub fn sheet(card: &Card, data: &GameData, font: &Font, area: Rect) -> f32 {
    let (rows, step, height) = page(card, data, font, area);
    paint(&rows, step, height, false, card, data, font, area);
    height
}

/// Se o aviso de peça nova cabe na linha do nome. Na do grau, ele cabe sempre.
fn badge_fits(font: &Font, row: &Line, max: u32) -> bool {
    row.tone == Tone::Grade || row_width(font, row) + 4 + font.width("Nova!") <= max
}

/// Desenha as linhas de uma página. `lit` acende as que um orbe acabou de mudar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint(rows: &[Line], step: f32, height: f32, lit: bool, card: &Card, data: &GameData, font: &Font, area: Rect) {
    let max = (area.w - 2.0 * SIDE) as u32;
    let grade = hud::rarity_color(card.gear.rarity);
    let set_color = card.gear.item.realm().map_or(FADED, realm_color);
    let (x, w) = (area.x + SIDE, area.w - 2.0 * SIDE);
    draw_rectangle(area.x, area.y, area.w, height, alpha(DARK, 0.93));
    draw_rectangle(area.x, area.y, 1.5, height, grade);
    let right = |text: &str, y: f32, color: Color| {
        font.draw(text, x + w - font.width(text) as f32, y, color);
    };
    let graded = rows.iter().any(|row| row.tone == Tone::Grade);
    let badge = if graded { Tone::Grade } else { Tone::Name };
    let new_label = if matches!(
        card.gear.item,
        Item::Amulet(CharmKind::Heart | CharmKind::Thirst)
    ) {
        "Novo!"
    } else {
        "Nova!"
    };
    let mut badged = false;
    let mut y = area.y + 1.0;
    for row in rows {
        let changed = row.was.is_some();
        let color = match row.tone {
            Tone::Effect if row.text == "Sem efeito" => FADED,
            Tone::Name | Tone::Grade | Tone::Effect => grade,
            Tone::State if row.text == "Etérea" => WARD,
            Tone::State => LIFE,
            Tone::Set => set_color,
            Tone::Rival | Tone::Detail => FADED,
            Tone::Heading => SKY,
            Tone::Stat => PAPER,
            Tone::Empty => alpha(FADED, 0.7),
            Tone::Trade => WARD,
            Tone::More => GOLD,
        };
        let color = if changed && lit { GOLD } else { color };
        let value_color = if changed && lit { GOLD } else { PAPER };
        if !row.text.is_empty() {
            naming::draw(font, data, &row.text, x, y, color);
        }
        let (value, tier, seal, _) = columns(font, row);
        if !row.value.is_empty() {
            font.draw(&row.value, x + value as f32, y, value_color);
        }
        if let Some(n) = row.tier {
            font.draw(roman(n), x + tier as f32, y, FADED);
        }
        if row.sealed {
            padlock(x + seal as f32, y + 2.0, GOLD);
        }
        // Seta e cor juntas: a diferença se lê mesmo sem distinguir as cores.
        let change = match row.delta {
            Some(d) if d > 0 => BREATH,
            Some(d) if d < 0 => LIFE,
            None if row.lost.is_some() => LIFE,
            _ if row.was.is_some() => SKY,
            _ => FADED,
        };
        right(&mark(row), y, change);
        // Sem a linha do grau, o aviso vai para a do nome, se couber: a primeira página já o mostra.
        if row.tone == badge && card.new && !badged && badge_fits(font, row, max) {
            right(new_label, y, GOLD);
            badged = true;
        }
        y += step;
    }
    let body = y;
    let mut y = area.y + height - PAD + 1.0 - footer_rows(card, font, area) as f32 * step;
    y = y.max(body);
    // Um pixel abaixo, para o fio não riscar a perna das letras da última linha.
    draw_rectangle(x, y + 1.5, w, 0.5, EMPTY);
    for text in card.footer {
        y = font.wrap(text, max).iter().fold(y, |y, part| {
            font.draw(part, x, y + 0.5, PAPER);
            y + step
        });
    }
    if let Some(part) = card.progress {
        hud::bar(x, area.y + height - 5.0, w, 4.0, part, GOLD);
    }
}

/// A pior ficha, para os testes e para as fotos: seis status dos nomes mais largos, efeito extra, selo,
/// etérea e amaldiçoada, contra outra peça etérea com seis diferentes.
pub(crate) fn worst(world: &mut World, font: &Font) -> (Gear, Gear) {
    let mut make = |family, skip: usize, effects: [Effect; 2]| {
        let item = Item::Wear(Slot::Glove, family);
        let mut gear = world.roll_gear(item, Rarity::Celestial);
        gear.affixes = [Side::Force, Side::Way]
            .into_iter()
            .flat_map(|side| {
                let defs = world.data.loot.affixes.iter();
                let mut defs: Vec<_> = defs.filter(|d| d.kind.side() == side).collect();
                defs.sort_by_key(|d| std::cmp::Reverse(font.width(&d.name)));
                defs.into_iter().skip(skip).take(3).map(|d| d.kind)
            })
            .map(|kind| Affix {
                kind,
                tier: 6,
                value: if kind.flat() { 180 } else { 300 },
            })
            .collect();
        (gear.effect, gear.extra) = (Some(effects[0]), Some(effects[1]));
        gear.ethereal = true;
        gear
    };
    let mut new = make(Family::Venom, 0, [Effect::LastThread, Effect::Harvest]);
    let old = make(Family::Blood, 3, [Effect::SteelBreath, Effect::SecondChance]);
    new.sealed = Some(new.affixes[0].kind);
    new.cursed = true;
    (new, old)
}

/// Onde a ficha de uma peça do chão pode ficar: à direita, ou à esquerda se o jogador, perto de
/// uma borda do mundo, estiver desse lado. Nunca cobre a barra de vida.
fn place(player: Vec2) -> Rect {
    let right = Rect::new(VIEW_W - 145.0, 2.0, 145.0, VIEW_H - 4.0);
    if player.x + 14.0 < right.x {
        right
    } else {
        Rect::new(1.0, 35.0, 145.0, VIEW_H - 37.0)
    }
}

/// A peça do chão que E alcança agora.
pub fn in_focus(world: &World) -> Option<u32> {
    if !world.player.alive() {
        return None;
    }
    match (world.picking, world.focus()) {
        (Some(picking), _) => Some(picking.drop),
        (None, Some(Focus::Drop(id))) => Some(id),
        _ => None,
    }
}

/// A ficha da peça do chão em foco, encostada embaixo. Devolve onde ela ficou.
pub fn focused(s: &Session, font: &Font) -> Option<Rect> {
    let world = &s.world;
    let found = in_focus(world).and_then(|id| world.drops.iter().find(|d| d.id == id));
    let drop = found?;
    let gear = match &drop.prize {
        Prize::Gear(gear) => gear.clone(),
        Prize::Orb | Prize::Craft(_) => return None,
    };
    let can_scrap = world.can_scrap(drop);
    let scrap = format!("segure E  reciclar +{}", gear.rarity.value());
    // À esquerda sobra menos altura, e o rodapé cabe em uma linha.
    let short = format!("E pegar   segure: +{}", gear.rarity.value());
    let against = rival(&world.player, &gear);
    let held = world.picking.filter(|_| can_scrap).map(|p| p.held);
    let at = world.player.pos;
    let size = (world.map.w as f32 * TILE, world.map.h as f32 * TILE);
    let (left, top) = corner((at.x, at.y), size);
    let area = place(vec2(at.x - left, at.y - top));
    let card = Card {
        gear: &gear,
        against: against.as_ref(),
        set: set_count(&world.player, &gear),
        trade: Trade::of(&world.player, &world.data.loot, &gear, against.as_ref()),
        worn: world.player.bonus.sheet,
        new: never_owned(&world.player, &gear),
        footer: match (can_scrap, area.x < VIEW_W / 2.0) {
            (false, _) => &["E  pegar"],
            (true, true) => &[&short],
            (true, false) => &["E  pegar", &scrap],
        },
        progress: held.map(|h| h as f32 / RECYCLE_HOLD as f32),
        page: s.sheet_page(drop.id),
    };
    let (pages, step) = paginate(brief(&card, &world.data), &card, font, area);
    let height = tall(&pages, step, &card, font, area);
    let low = Rect::new(area.x, area.bottom() - height, area.w, height);
    paint(&pages[0], step, height, false, &card, &world.data, font, low);
    Some(low)
}

/// O que se vê de uma peça no chão: o nome e o grau. Os status só aparecem depois de guardada.
fn brief(card: &Card, data: &GameData) -> Vec<Line> {
    let mut all = whole(card, data);
    all.retain(|l| matches!(l.tone, Tone::Name | Tone::Grade));
    all
}

#[cfg(test)]
pub(crate) mod tests {
    use laminas_core::data::{ClassId, GameData, SwordId};
    use laminas_core::gear::{Affix, AffixKind, Effect, Gear, Side, Spot};
    use laminas_core::loot::{CharmKind, Rarity};
    use laminas_core::workshop::Item;
    use laminas_core::world::World;

    use super::*;
    use crate::font::for_tests;

    fn data() -> GameData {
        crate::load_data(&crate::root()).unwrap()
    }

    fn world() -> World {
        let root = crate::root();
        World::new_game(data(), crate::load_lands(&root).unwrap(), ClassId::Ronin, 1)
    }

    fn weapon(id: u32, sword: SwordId, rarity: Rarity, affixes: &[(AffixKind, u32)]) -> Gear {
        let mut gear = Gear::plain(id, Item::Weapon(sword), rarity);
        gear.affixes = affixes
            .iter()
            .map(|&(kind, value)| Affix {
                kind,
                tier: 5,
                value,
            })
            .collect();
        gear
    }

    fn texts_of(lines: &[Line]) -> String {
        let texts: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
        texts.join("\n")
    }

    #[test]
    fn a_piece_on_the_ground_hides_its_stats() {
        let font = for_tests();
        let (new, old) = worst(&mut world(), &font);
        let card = Card {
            gear: &new,
            against: Some(&old),
            set: None,
            trade: None,
            worn: Default::default(),
            new: true,
            footer: &["E  pegar", "segure E  reciclar +1000"],
            progress: None,
            page: 0,
        };
        let shown = brief(&card, &data());
        assert!(shown.iter().any(|l| l.tone == Tone::Name));
        assert!(shown.iter().all(|l| l.value.is_empty() && l.tier.is_none() && l.kind.is_none()));
        assert_eq!(paginate(shown, &card, &font, place(vec2(10.0, 90.0))).0.len(), 1);
        // Na mochila, a mesma peça conta tudo.
        assert!(whole(&card, &data()).iter().any(|l| l.kind.is_some()));
    }

    #[test]
    fn the_sheet_compares_with_the_same_weapon_or_the_one_in_hand() {
        let mut world = world();
        let mut events = Vec::new();
        for (id, sword) in [(1, SwordId::VentoRaso), (2, SwordId::Agulha)] {
            world.collect_gear(weapon(id, sword, Rarity::Common, &[]), &mut events);
        }
        world.player.equipped = [Some(SwordId::VentoRaso), Some(SwordId::Agulha)];
        world.player.active = 0;
        let new = weapon(9, SwordId::Agulha, Rarity::Rare, &[]);
        let against = rival(&world.player, &new).unwrap();
        assert_eq!(against.sword(), Some(SwordId::Agulha));
        assert!(texts_of(&lines(&new, Some(&against), None, &world.data, 0.0)).contains("contra a sua, comum"));

        // Fora das mãos, mesmo sendo do jogador, a comparação é com a arma ativa.
        world.player.equipped = [Some(SwordId::VentoRaso), None];
        let against = rival(&world.player, &new).unwrap();
        assert_eq!(against.sword(), Some(SwordId::VentoRaso));
        let text = texts_of(&lines(&new, Some(&against), None, &world.data, 0.0));
        assert!(text.contains("contra Vento Raso"), "{text}");
        assert!(!never_owned(&world.player, &new));
        assert!(never_owned(
            &world.player,
            &weapon(10, SwordId::Presa, Rarity::Common, &[])
        ));

        world.player.equipped = [None, None];
        assert_eq!(rival(&world.player, &new), None);
        let alone = lines(&new, None, None, &world.data, 0.0);
        assert!(alone.iter().all(|l| l.delta.is_none()));
        assert!(!texts_of(&alone).contains("contra"));
    }

    #[test]
    fn gains_and_losses_have_the_right_sign() {
        let data = data();
        let old = weapon(
            1,
            SwordId::Agulha,
            Rarity::Rare,
            &[(AffixKind::Edge, 40), (AffixKind::Rhythm, 60)],
        );
        let new = weapon(
            2,
            SwordId::Agulha,
            Rarity::Epic,
            &[(AffixKind::Edge, 70), (AffixKind::Keen, 30)],
        );
        let lines = lines(&new, Some(&old), None, &data, 0.0);
        let row = |name: &str| {
            let found = lines.iter().find(|l| l.text == name);
            let line = found.unwrap_or_else(|| panic!("falta {name}"));
            (line.value.clone(), line.delta)
        };
        assert_eq!(row("Dano"), ("+7%".into(), Some(3)));
        assert_eq!(row("Chance de crítico"), ("+3%".into(), Some(3)));
        assert_eq!(row("Volta do fôlego"), ("–".into(), Some(-6)));
        assert!(row("Dano por segundo").1.unwrap() > 0);
    }

    #[test]
    fn an_effect_lost_in_the_trade_is_shown() {
        let data = data();
        let with = |effect| {
            let mut gear = weapon(1, SwordId::Agulha, Rarity::Mythic, &[]);
            gear.effect = effect;
            gear
        };
        let told = |new, old| {
            let found = lines(&with(new), Some(&with(old)), None, &data, 0.0);
            let row = found.into_iter().find(|l| l.tone == Tone::Effect);
            row.map(|l| (l.text, l.lost))
        };
        let (echo, ruin) = (Some(Effect::Echo), Some(Effect::Ruin));
        assert_eq!(told(echo, ruin), Some(("Eco".into(), Some("Ruína".into()))));
        assert_eq!(told(echo, echo), Some(("Eco".into(), None)));
        let gone = Some(("Sem efeito".into(), Some("Ruína".into())));
        assert_eq!(told(None, ruin), gone);
        assert_eq!(told(None, None), None);
    }

    #[test]
    fn the_sheet_compares_wear_with_the_same_slot() {
        use laminas_core::gear::{Family, Slot};
        let mut w = world();
        let data = w.data.clone();
        let make = |id, item, rarity, affixes: &[(AffixKind, u32)], effect| {
            let mut g = Gear::plain(id, item, rarity);
            g.affixes = affixes
                .iter()
                .map(|&(kind, value)| Affix {
                    kind,
                    tier: 5,
                    value,
                })
                .collect();
            g.effect = effect;
            g
        };

        // Capacete: poder fixo em pontos, status em pontos (Fôlego) e em % (os outros), conjunto.
        let old_helm = make(
            1,
            Item::Wear(Slot::Helm, Family::Forge),
            Rarity::Common,
            &[(AffixKind::Life, 40), (AffixKind::Guard, 20)],
            None,
        );
        let forge_belt = make(20, Item::Wear(Slot::Belt, Family::Forge), Rarity::Common, &[], None);
        let new_helm = make(
            2,
            Item::Wear(Slot::Helm, Family::Forge),
            Rarity::Rare,
            &[(AffixKind::Life, 100), (AffixKind::Mend, 65)],
            None,
        );
        w.collect_gear(old_helm.clone(), &mut Vec::new());
        w.collect_gear(forge_belt, &mut Vec::new());
        assert_eq!(rival(&w.player, &new_helm), Some(old_helm.clone()));
        // Trocar capacete da Forja por outro da Forja mantém 2/4; luva nova da Forja sobe para 3/4.
        assert_eq!(set_count(&w.player, &new_helm), Some(2));
        let glove_r = make(4, Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare, &[], None);
        assert_eq!(set_count(&w.player, &glove_r), Some(3));
        let glove_u = make(3, Item::Wear(Slot::Glove, Family::Wanderer), Rarity::Uncommon, &[], None);
        assert_eq!(set_count(&w.player, &glove_u), None);

        let rows = lines(&new_helm, Some(&old_helm), set_count(&w.player, &new_helm), &data, 0.0);
        let text = texts_of(&rows);
        assert!(text.contains("Elmo do Guarda"), "{text}");
        assert!(text.contains("raro"), "{text}");
        assert!(text.contains("Forja 2/4"), "{text}");
        assert!(text.contains("contra a sua, comum"), "{text}");
        let power = rows.iter().find(|l| l.text == "+17 de vida").expect(&text);
        assert_eq!((power.delta, power.unit), (Some(9), ""));
        let life = rows.iter().find(|l| l.text == "Vida máxima").expect(&text);
        assert_eq!((life.value.as_str(), life.delta, life.unit), ("+10%", Some(6), "%"));
        let mend = rows.iter().find(|l| l.text == "Cura recebida").expect(&text);
        assert_eq!((mend.value.as_str(), mark(mend).as_str()), ("+6,5%", "↑ 6,5%"));
        let guard = rows.iter().find(|l| l.text == "Menos dano recebido").expect(&text);
        assert_eq!((guard.value.as_str(), guard.delta, guard.unit), ("–", Some(-2), "%"));

        // Poderes fixos dos outros espaços, inclusive 1,5% e diferença 0,5% com vírgula.
        let wanderer_rows = lines(&glove_u, None, set_count(&w.player, &glove_u), &data, 0.0);
        assert!(texts_of(&wanderer_rows).contains("+1,5% de dano"));
        assert!(!wanderer_rows.iter().any(|l| l.tone == Tone::Set));
        let glove_rows = lines(&glove_r, Some(&glove_u), set_count(&w.player, &glove_r), &data, 0.0);
        assert!(texts_of(&glove_rows).contains("Forja 3/4"));
        let gpow = glove_rows.iter().find(|l| l.text == "+2% de dano").unwrap();
        assert_eq!(mark(gpow), "↑ 0,5%");

        let belt = make(5, Item::Wear(Slot::Belt, Family::Forge), Rarity::Rare, &[], None);
        assert!(texts_of(&lines(&belt, None, Some(2), &data, 0.0)).contains("+12 de fôlego"));
        let boot = make(6, Item::Wear(Slot::Boot, Family::Venom), Rarity::Legendary, &[], None);
        assert!(texts_of(&lines(&boot, None, Some(1), &data, 0.0)).contains("-4% no fôlego da esquiva"));
        let ring = make(
            7,
            Item::Wear(Slot::Ring, Family::Blood),
            Rarity::Mythic,
            &[(AffixKind::Mana, 30)],
            Some(Effect::RedDrop),
        );
        let old_ring = make(
            8,
            Item::Wear(Slot::Ring, Family::Forge),
            Rarity::Mythic,
            &[],
            Some(Effect::SteelBreath),
        );
        let ring_rows = lines(&ring, Some(&old_ring), Some(1), &data, 0.0);
        assert!(texts_of(&ring_rows).contains("+3% de crítico"));
        let mana = ring_rows.iter().find(|l| l.text == "Mana máxima").unwrap();
        assert_eq!((mana.value.as_str(), mana.unit), ("+3", ""));
        let effect = ring_rows.iter().find(|l| l.tone == Tone::Effect).unwrap();
        assert_eq!((effect.text.as_str(), effect.lost.as_deref()), ("Gota Rubra", Some("Fôlego de Aço")));
        let ring_c = make(9, Item::Wear(Slot::Ring, Family::Wanderer), Rarity::Common, &[], None);
        assert!(texts_of(&lines(&ring_c, None, None, &data, 0.0)).contains("+1% de crítico"));

        // Amuleto contra outro tipo nomeia o outro e não mostra diferença no poder fixo.
        let fang = make(
            10,
            Item::Amulet(CharmKind::Fang),
            Rarity::Mythic,
            &[(AffixKind::Breath, 90)],
            Some(Effect::SecondChance),
        );
        let shell = make(
            11,
            Item::Amulet(CharmKind::Shell),
            Rarity::Mythic,
            &[(AffixKind::Breath, 40)],
            Some(Effect::ThickHide),
        );
        assert!(never_owned(&w.player, &fang));
        assert!(!never_owned(&w.player, &new_helm));
        w.collect_gear(fang.clone(), &mut Vec::new());
        assert!(!never_owned(&w.player, &fang));
        assert!(never_owned(&w.player, &shell));
        assert_eq!(rival(&w.player, &shell), Some(fang.clone()));
        let diff_rows = lines(&shell, Some(&fang), set_count(&w.player, &shell), &data, 0.0);
        let diff_text = texts_of(&diff_rows);
        assert!(diff_text.contains("Forja 3/4"), "{diff_text}");
        assert!(diff_text.contains("contra Presa rubra"), "{diff_text}");
        let shell_power = diff_rows
            .iter()
            .find(|l| l.text == "-19% de dano recebido")
            .expect(&diff_text);
        assert_eq!(shell_power.delta, None);
        let breath = diff_rows.iter().find(|l| l.text == "Fôlego máximo").expect(&diff_text);
        assert_eq!((breath.value.as_str(), breath.delta, breath.unit), ("+4", Some(-5), ""));
        let eff = diff_rows.iter().find(|l| l.tone == Tone::Effect).expect(&diff_text);
        assert_eq!((eff.text.as_str(), eff.lost.as_deref()), ("Casca Grossa", Some("Segunda Chance")));
    }

    #[test]
    fn an_amulet_is_compared_with_the_worn_one() {
        let data = data();
        let charm = |kind, rarity| Gear::plain(0, Item::Amulet(kind), rarity);
        let new = charm(CharmKind::Fang, Rarity::Rare);
        let old = charm(CharmKind::Fang, Rarity::Common);
        let compared = lines(&new, Some(&old), Some(1), &data, 0.0);
        assert_eq!(compared.iter().find_map(|l| l.delta), Some(5));
        assert!(texts_of(&compared).contains("contra a sua, comum"));
        assert!(texts_of(&compared).contains("+10% de dano"));
        assert!(texts_of(&compared).contains("Sangue 1/4"));
        let alone = lines(&new, None, Some(1), &data, 0.0);
        assert!(alone.iter().all(|l| l.delta.is_none()));
        assert!(!texts_of(&alone).contains("contra"));
    }

    /// Os status de um lado que valem em um lugar, do nome mais largo ao mais curto.
    fn widest_side(data: &GameData, spot: Spot, side: Side) -> Vec<Affix> {
        let font = for_tests();
        let mut kinds: Vec<_> = data
            .loot
            .affixes
            .iter()
            .filter(|def| def.spots.contains(&spot) && def.kind.side() == side)
            .map(|def| (def.kind, def.tiers[4].1))
            .collect();
        kinds.sort_by_key(|&(kind, _)| std::cmp::Reverse(font.width(short_name(kind))));
        let affix = |(kind, top): (AffixKind, f32)| Affix {
            kind,
            tier: 5,
            value: (top * 10.0) as u32 * if spot == Spot::Weapon { 2 } else { 1 },
        };
        kinds.into_iter().map(affix).collect()
    }

    /// As duas fichas mais cheias de um lugar: seis status, três de cada lado, sem repetir entre
    /// elas quando o lugar tem status para isso.
    pub(crate) fn widest(data: &GameData, spot: Spot) -> (Vec<Affix>, Vec<Affix>) {
        let sides = [Side::Force, Side::Way].map(|side| widest_side(data, spot, side));
        let mine = sides.iter().flat_map(|s| s.iter().take(3).copied()).collect();
        let theirs = sides.iter().flat_map(|s| s.iter().rev().take(3).copied()).collect();
        (mine, theirs)
    }

    /// A troca como a ficha a mostraria, com números de três dígitos.
    pub(crate) fn trade_of(gear: &Gear, against: Option<&Gear>) -> Option<Trade> {
        let swap = |g: &Gear| g.ward_trade(2_000.0).unwrap_or_default();
        let trades = gear.trades_life() || against.is_some_and(Gear::trades_life);
        trades.then(|| Trade {
            new: swap(gear),
            old: against.map(swap),
        })
    }

    /// Todas as peças que a ficha pode receber, com os status mais largos.
    pub(crate) fn every_piece(data: &GameData) -> Vec<(Gear, Option<Gear>)> {
        use laminas_core::gear::Family;
        let pairs = |affixes: Vec<Affix>| -> Vec<(AffixKind, u32)> {
            affixes.into_iter().map(|a| (a.kind, a.value)).collect()
        };
        let (mine, theirs) = widest(data, Spot::Weapon);
        let (mine, theirs) = (pairs(mine), pairs(theirs));
        let mut all = Vec::new();
        for sword in SwordId::ALL {
            for rival in SwordId::ALL {
                for &effect in Effect::of(Item::Weapon(rival)) {
                    for rarity in [Rarity::Uncommon, Rarity::Celestial] {
                        let mut new = weapon(2, sword, rarity, &mine);
                        let mut old = weapon(1, rival, rarity, &theirs);
                        (new.level, old.level) = (28, 12);
                        if sword.traveler() {
                            new.origin = Some(Realm::Venom);
                        }
                        if rival.traveler() {
                            old.origin = Some(Realm::Blood);
                        }
                        old.effect = Some(effect);
                        let effects = Effect::of(new.item).iter().copied();
                        for own in effects.map(Some).chain([None]) {
                            new.effect = own;
                            all.push((new.clone(), Some(old.clone())));
                        }
                    }
                }
            }
        }
        // As vinte peças de armadura e anel, com os maiores valores de cada espaço.
        for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring] {
            let (own_aff, old_aff) = widest(data, Spot::Slot(slot));
            for family in Family::ALL {
                let item = Item::Wear(slot, family);
                let effects = Effect::of(item);
                let old_effects: Vec<Option<Effect>> = if effects.is_empty() {
                    vec![None]
                } else {
                    effects.iter().copied().map(Some).collect()
                };
                let own_effects: Vec<Option<Effect>> = if effects.is_empty() {
                    vec![None]
                } else {
                    effects.iter().copied().map(Some).chain([None]).collect()
                };
                for rarity in [Rarity::Uncommon, Rarity::Celestial] {
                    for &old_eff in &old_effects {
                        for &own_eff in &own_effects {
                            let mut new = Gear::plain(2, item, rarity);
                            new.level = 28;
                            new.affixes = own_aff.clone();
                            new.effect = own_eff;
                            let mut old = Gear::plain(1, Item::Wear(slot, Family::Forge), Rarity::Common);
                            old.level = 12;
                            old.affixes = old_aff.clone();
                            old.effect = old_eff;
                            all.push((new.clone(), Some(old.clone())));
                            all.push((new.clone(), None));
                            // Armadura etérea, contra uma comum e contra outra etérea.
                            if slot != Slot::Ring {
                                let mut ether = new.clone();
                                ether.ethereal = true;
                                all.push((ether.clone(), Some(old.clone())));
                                all.push((ether.clone(), None));
                                let mut worn = old.clone();
                                worn.ethereal = true;
                                all.push((ether, Some(worn.clone())));
                                all.push((new, Some(worn)));
                            }
                        }
                    }
                }
            }
        }
        // Os nove amuletos, contra o mesmo tipo e contra outros tipos, com os maiores status e efeitos.
        let (own_aff, old_aff) = widest(data, Spot::Slot(Slot::Amulet));
        for kind in CharmKind::ALL {
            let item = Item::Amulet(kind);
            let effects = Effect::of(item);
            for rarity in [Rarity::Common, Rarity::Celestial] {
                for other in [kind, CharmKind::Tear, CharmKind::Heart] {
                    for &old_eff in effects {
                        for own_eff in effects.iter().copied().map(Some).chain([None]) {
                            let mut new = Gear::plain(2, item, rarity);
                            new.level = 28;
                            new.affixes = own_aff.clone();
                            new.effect = own_eff;
                            let mut old = Gear::plain(1, Item::Amulet(other), Rarity::Celestial);
                            old.level = 12;
                            old.affixes = old_aff.clone();
                            old.effect = Some(old_eff);
                            all.push((new.clone(), Some(old)));
                            if other == kind && old_eff == effects[0] {
                                all.push((new, None));
                            }
                        }
                    }
                }
            }
        }
        // Nomes mais longos em todos os graus, com nível de dois dígitos e comparação entre níveis diferentes.
        for rarity in Rarity::ALL {
            for (sword, origin) in [
                (SwordId::EspinhoDaRainha, None),
                (SwordId::FimDeTarde, Some(Realm::Venom)),
            ] {
                let mut new = weapon(2, sword, rarity, &mine);
                new.origin = origin;
                new.level = 28;
                new.effect = (rarity >= Rarity::Mythic).then_some(Effect::LastThread);
                let mut old = weapon(1, SwordId::FimDeTarde, rarity, &theirs);
                old.origin = Some(Realm::Blood);
                old.level = 12;
                all.push((new.clone(), Some(old)));
                all.push((new, None));
            }
            for ethereal in [false, true] {
                let item = Item::Wear(Slot::Helm, Family::Wanderer);
                let (own_aff, old_aff) = widest(data, Spot::Slot(Slot::Helm));
                let mut new = Gear::plain(2, item, rarity);
                new.level = 28;
                new.ethereal = ethereal;
                new.affixes = own_aff;
                let mut old = Gear::plain(1, item, rarity);
                old.level = 12;
                old.ethereal = ethereal;
                old.affixes = old_aff;
                all.push((new.clone(), Some(old)));
                all.push((new, None));
            }
            let (own_aff, old_aff) = widest(data, Spot::Slot(Slot::Amulet));
            let mut new = Gear::plain(2, Item::Amulet(CharmKind::Scale), rarity);
            new.level = 28;
            new.affixes = own_aff;
            new.effect = (rarity >= Rarity::Mythic).then_some(Effect::SecondChance);
            let mut old = Gear::plain(1, Item::Amulet(CharmKind::Ember), rarity);
            old.level = 12;
            old.affixes = old_aff;
            all.push((new.clone(), Some(old)));
            all.push((new, None));
        }
        all
    }

    /// Tudo o que uma ficha tem a dizer, para conferir que nenhuma página o calou.
    fn told(rows: &[Line]) -> String {
        let all: Vec<String> = rows
            .iter()
            .map(|r| format!("{} {} {}", r.text, r.value, mark(r)))
            .collect();
        all.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Cada página cabe em `area`, e juntas dizem tudo o que a ficha tem. Devolve quantas são.
    fn check_pages(card: &Card, data: &GameData, font: &Font, area: Rect) -> usize {
        let (all, height) = every_page(card, data, font, area);
        let count = all.len();
        let mut shown = Vec::new();
        for (page, rows) in all.into_iter().enumerate() {
            assert!(height <= area.h, "{:?}: {height} > {} {rows:#?}", card.gear, area.h);
            let max = area.w - 2.0 * SIDE;
            let graded = rows.iter().any(|r| r.tone == Tone::Grade);
            let badge = if graded { Tone::Grade } else { Tone::Name };
            for row in &rows {
                let mut used = row_width(font, row);
                if row.tone == badge && card.new && badge_fits(font, row, max as u32) {
                    used += 4 + font.width("Nova!");
                }
                assert!(used as f32 <= max, "{used} > {max}: {row:?} em {:?}", card.gear);
                let all = format!("{}{}{}", row.text, row.value, mark(row));
                for c in all.chars() {
                    assert!(font.has(c), "falta '{c}' em {all}");
                }
            }
            // Toda página diz de que peça é.
            assert_eq!(rows[0].tone, Tone::Name, "{rows:?}");
            if count > 1 {
                let more = rows.last().expect("a página tem linhas");
                assert_eq!(more.text, format!("V mais {}/{count}", page + 1));
            }
            shown.extend(rows);
        }
        let whole = lines(card.gear, card.against, card.set, data, card.worn);
        let rows = |tone| shown.iter().filter(move |r| r.tone == tone);
        let words = told(&shown);
        for line in &whole {
            match line.tone {
                Tone::Stat => {
                    let found = rows(Tone::Stat).any(|r| {
                        let name = r.kind == line.kind && (line.kind.is_some() || r.text == line.text);
                        name && r.value == line.value && r.tier == line.tier && r.sealed == line.sealed
                    });
                    assert!(found, "falta {line:?} em {shown:#?}");
                    let mark = mark(line);
                    assert!(words.contains(&mark), "falta {mark} de {line:?}");
                }
                Tone::Effect => {
                    assert!(words.contains(&line.text), "falta o efeito {}", line.text);
                    if let Some(lost) = &line.lost {
                        assert!(words.contains(lost.as_str()), "falta o perdido {lost}");
                    }
                }
                Tone::Empty => {
                    let all = whole.iter().filter(|l| l.tone == Tone::Empty).count();
                    let found = rows(Tone::Empty).count();
                    assert_eq!(found, all, "{shown:#?}");
                }
                Tone::Name | Tone::Heading | Tone::More => {}
                Tone::Grade | Tone::State | Tone::Set | Tone::Rival | Tone::Detail | Tone::Trade => {
                    for word in line.text.split_whitespace() {
                        assert!(words.contains(word), "falta \"{word}\" de {line:?}");
                    }
                }
            }
        }
        if let Some(trade) = card.trade {
            assert_eq!(rows(Tone::Trade).count(), trade_lines(trade).len());
        }
        count
    }

    #[test]
    fn every_possible_sheet_fits() {
        let (data, font) = (data(), for_tests());
        let two = ["E  pegar", "segure E  reciclar +1000"];
        let one = ["E pegar   segure: +1000"];
        let pieces = every_piece(&data);
        // Com o jogador no meio e encostado nas bordas do mundo.
        for player in [
            vec2(160.0, 90.0),
            vec2(8.0, 8.0),
            vec2(312.0, 172.0),
            vec2(200.0, 90.0),
        ] {
            let area = place(player);
            let screen = Rect::new(0.0, 0.0, VIEW_W, VIEW_H);
            assert!(area.x >= screen.x && area.right() <= screen.w);
            assert!(area.y >= screen.y && area.bottom() <= screen.h);
            let body = Rect::new(player.x - 14.0, player.y - 24.0, 28.0, 32.0);
            assert!(!area.overlaps(&body), "{area:?} cobre o jogador em {player}");
            // A barra de vida vai até 163 pixels da borda e até a linha 34.
            assert!(!area.overlaps(&Rect::new(0.0, 0.0, 163.0, 34.0)));
            for (gear, against) in &pieces {
                let set = gear.item.realm().filter(|_| gear.item.slot().is_some()).map(|_| 3);
                let card = Card {
                    gear,
                    against: against.as_ref(),
                    set,
                    trade: trade_of(gear, against.as_ref()),
                    worn: Default::default(),
                    new: !matches!(gear.item, Item::Wear(..)),
                    footer: if area.x < 160.0 { &one } else { &two },
                    progress: Some(0.5),
                    page: 0,
                };
                check_pages(&card, &data, &font, area);
            }
        }
    }

    #[test]
    fn the_worst_sheet_fits_every_screen_and_says_everything() {
        let (data, font) = (data(), for_tests());
        let (new, old) = worst(&mut world(), &font);
        let two = ["E  pegar", "segure E  reciclar +1000"];
        let one = ["← 2000/2000 →   Última usada"];
        let areas = [
            place(vec2(160.0, 90.0)),
            place(vec2(312.0, 90.0)),
            crate::backpack::SHEET,
            crate::outfit::SLOT_SHEET,
            crate::outfit::LIST_SHEET,
            crate::forge::SHEET,
            crate::menus::STATUS,
            crate::chest::SHEET,
        ];
        for area in areas {
            for against in [Some(&old), None] {
                let card = Card {
                    gear: &new,
                    against,
                    set: Some(4),
                    trade: trade_of(&new, against),
                    worn: Default::default(),
                    new: true,
                    footer: if area.x > 160.0 && area.w == 145.0 { &two } else { &one },
                    progress: Some(0.5),
                    page: 0,
                };
                let count = check_pages(&card, &data, &font, area);
                assert!(count <= 4, "{area:?}: {count} páginas");
                // Depois da última página vem a primeira.
                let again = Card { page: count, ..card };
                assert_eq!(layout(&again, &data, &font, area), layout(&card, &data, &font, area));
            }
        }
        let text = told(&lines(&new, Some(&old), Some(4), &data, 0.0));
        for word in ["Etérea", "Amaldiçoada", "FORÇA", "JEITO", "Último Fio", "Colheita"] {
            assert!(text.contains(word), "{word}: {text}");
        }
    }

    #[test]
    fn a_row_tightens_before_it_breaks_in_two() {
        let (data, font) = (data(), for_tests());
        let venom = |value| [(AffixKind::Venom, value)];
        let old = weapon(1, SwordId::Agulha, Rarity::Common, &[]);
        let mut new = weapon(2, SwordId::Agulha, Rarity::Rare, &venom(300));
        // O VI é o tier mais largo.
        new.affixes[0].tier = 6;
        let card = Card {
            gear: &new,
            against: Some(&old),
            set: None,
            trade: None,
            worn: Default::default(),
            new: false,
            footer: &["Livre / vale 100 frag."],
            progress: None,
            page: 0,
        };
        let area = crate::backpack::SHEET;
        let (rows, _) = layout(&card, &data, &font, area);
        let row = rows.iter().find(|r| r.text == "Dano de veneno").expect("o status na linha dele");
        assert_eq!((row.value.as_str(), row.delta), ("+30%", Some(30)));
        assert!(row_width(&font, row) as f32 <= area.w - 2.0 * SIDE);
    }

    #[test]
    fn a_sheet_that_fits_has_one_page_and_no_notice() {
        let (data, font) = (data(), for_tests());
        let gear = weapon(1, SwordId::Agulha, Rarity::Common, &[(AffixKind::Edge, 40)]);
        let card = Card {
            gear: &gear,
            against: None,
            set: None,
            trade: None,
            worn: Default::default(),
            new: false,
            footer: &["E  pegar"],
            progress: None,
            page: 3,
        };
        let area = crate::forge::SHEET;
        assert_eq!(every_page(&card, &data, &font, area).0.len(), 1);
        let (rows, _) = layout(&card, &data, &font, area);
        assert!(rows.iter().all(|r| r.tone != Tone::More));
        let names: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(names, ["Agulha", "comum  Nv 1", "FORÇA", "Dano"]);
    }

    #[test]
    fn level_appears_on_card_ground_reveal_and_differs_in_comparison() {
        use crate::session::Reveal;
        let (data, font) = (data(), for_tests());
        let mut w = world();

        // Ficha no chão e na mochila mostram o nível, e a comparação mostra os dois quando diferem.
        let mut new = w.roll_at(Item::Weapon(SwordId::FimDeTarde), Rarity::Epic, Some(Realm::Venom), 24);
        let mut old = w.roll_at(Item::Weapon(SwordId::FimDeTarde), Rarity::Rare, Some(Realm::Venom), 24);
        let same = lines(&new, Some(&old), None, &data, 0.0);
        assert_eq!(same[1].text, "épica  Nv 24");
        let rival_line = same.iter().find(|l| l.tone == Tone::Rival).unwrap();
        assert_eq!(rival_line.text, "contra a sua, rara");

        old.level = 12;
        let diff = lines(&new, Some(&old), None, &data, 0.0);
        assert_eq!(diff[1].text, "épica  Nv 24");
        let rival_line = diff.iter().find(|l| l.tone == Tone::Rival).unwrap();
        assert_eq!(rival_line.text, "contra a sua, rara  Nv 12");

        // Arma diferente e armadura/amuleto também mostram os dois níveis quando diferem.
        let other = w.roll_at(Item::Weapon(SwordId::EspinhoDaRainha), Rarity::Rare, None, 15);
        let diff_other = lines(&new, Some(&other), None, &data, 0.0);
        assert!(texts_of(&diff_other).contains("contra Espinho da Rainha  Nv 15"));
        new.origin = Some(Realm::Forge);
        let diff_origin = lines(&new, Some(&old), None, &data, 0.0);
        assert!(texts_of(&diff_origin).contains("contra a do Pântano, rara  Nv 12"));

        let wear_new = w.roll_at(Item::Wear(Slot::Glove, Family::Blood), Rarity::Legendary, None, 26);
        let wear_old = w.roll_at(Item::Wear(Slot::Glove, Family::Forge), Rarity::Rare, None, 11);
        let wear_diff = lines(&wear_new, Some(&wear_old), Some(2), &data, 0.0);
        assert_eq!(wear_diff[1].text, "lendárias  Nv 26");
        assert!(texts_of(&wear_diff).contains("contra a sua, rara  Nv 11"));

        let charm_new = w.roll_at(Item::Amulet(CharmKind::Scale), Rarity::Mythic, None, 30);
        let charm_old = w.roll_at(Item::Amulet(CharmKind::Fang), Rarity::Epic, None, 18);
        let charm_diff = lines(&charm_new, Some(&charm_old), Some(1), &data, 0.0);
        assert_eq!(charm_diff[1].text, "mítica  Nv 30");
        assert!(texts_of(&charm_diff).contains("contra Presa rubra  Nv 18"));

        // Rótulo no chão e cartão Reveal cabem sem cortar nem sobrepor em todos os itens e graus.
        let mut items: Vec<(Item, Option<Realm>, bool)> = Vec::new();
        for id in SwordId::ALL {
            items.push((Item::Weapon(id), None, false));
            if id.traveler() {
                for realm in Realm::ALL {
                    items.push((Item::Weapon(id), Some(realm), false));
                }
            }
        }
        for slot in [Slot::Helm, Slot::Glove, Slot::Belt, Slot::Boot, Slot::Ring] {
            for family in Family::ALL {
                items.push((Item::Wear(slot, family), None, false));
                if slot != Slot::Ring {
                    items.push((Item::Wear(slot, family), None, true));
                }
            }
        }
        for kind in CharmKind::ALL {
            items.push((Item::Amulet(kind), None, false));
        }
        for (item, origin, ethereal) in items {
            for rarity in Rarity::ALL {
                for level in [12, 28, 99] {
                    let floor = ground_label(&data, item, origin, ethereal, rarity, level);
                    assert!(floor.contains(&format!("Nv {level}")), "{floor}");
                    assert!(font.width(&floor) as f32 + 9.0 <= VIEW_W - 2.0, "{floor}");
                    for c in floor.chars() {
                        assert!(font.has(c), "falta '{c}' em {floor}");
                    }
                    for (collected, is_new) in [(false, false), (true, false), (true, true)] {
                        let r = Reveal {
                            item,
                            rarity,
                            level,
                            age: 0,
                            origin,
                            ethereal,
                            trades: ethereal,
                            collected,
                            new: is_new,
                        };
                        let (name, grade, state, width) = reveal_card(&data, &r, &font);
                        assert!(grade.contains(&format!("Nv {level}")), "{grade}");
                        assert!(35.0 + font.width(&name) as f32 + 4.0 <= width, "{name}");
                        let bottom = 35.0 + (font.width(&grade) + 8 + font.width(state)) as f32 + 4.0;
                        assert!(bottom <= width, "{grade} + {state} > {width}");
                        assert!(316.0 - width >= 0.0, "{name}: {width}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sides_are_apart_with_tiers_empties_and_the_seal() {
        let data = data();
        let affix = |kind, tier| Affix {
            kind,
            tier,
            value: 50,
        };
        let sheet = |rarity, affixes: Vec<Affix>| {
            let mut gear = Gear::plain(1, Item::Weapon(SwordId::Agulha), rarity);
            gear.affixes = affixes;
            gear.sealed = Some(AffixKind::Keen);
            lines(&gear, None, None, &data, 0.0)
        };
        let shape = |rows: &[Line]| -> Vec<String> {
            let body = rows.iter().skip(2);
            body.map(|r| r.text.clone()).take_while(|t| t != "Sem efeito").collect()
        };
        // Três espaços, um em cada lado: o último serve a qualquer um deles.
        let rows = sheet(
            Rarity::Rare,
            vec![affix(AffixKind::Edge, 1), affix(AffixKind::Keen, 6)],
        );
        let expected = ["FORÇA", "Dano", "JEITO", "Chance de crítico", "(vazio)"];
        assert_eq!(shape(&rows), expected);
        assert_eq!(rows.iter().filter_map(|r| r.tier).collect::<Vec<_>>(), [1, 6]);
        let sealed: Vec<bool> = rows.iter().filter(|r| r.tier.is_some()).map(|r| r.sealed).collect();
        assert_eq!(sealed, [false, true]);
        let numerals: Vec<&str> = (1..=6).map(roman).collect();
        assert_eq!(numerals, ["I", "II", "III", "IV", "V", "VI"]);
        // Seis espaços e um lado já cheio: os três que faltam são do outro.
        let force = [AffixKind::Edge, AffixKind::Fire, AffixKind::Venom].map(|k| affix(k, 2));
        let rows = sheet(Rarity::Celestial, force.to_vec());
        let expected = [
            "FORÇA",
            "Dano",
            "Dano de fogo",
            "Dano de veneno",
            "JEITO",
            "(vazio)",
            "(vazio)",
            "(vazio)",
        ];
        assert_eq!(shape(&rows), expected);
        // Sem nada: um de cada lado é certo, e o que sobra fica sozinho.
        let rows = sheet(Rarity::Rare, Vec::new());
        assert_eq!(shape(&rows), ["FORÇA", "(vazio)", "JEITO", "(vazio)", "(vazio)"]);
        assert_eq!(rows.iter().filter(|r| r.side.is_none() && r.tone == Tone::Empty).count(), 1);
    }

    #[test]
    fn each_effect_comes_with_its_text_and_the_states_are_named() {
        let data = data();
        let (new, old) = worst(&mut world(), &for_tests());
        let rows = lines(&new, Some(&old), None, &data, 0.0);
        let states: Vec<&str> = rows.iter().filter(|r| r.tone == Tone::State).map(|r| r.text.as_str()).collect();
        assert_eq!(states, ["Etérea", "Amaldiçoada"]);
        let at = rows.iter().position(|r| r.tone == Tone::Effect).unwrap();
        let tail: Vec<(Tone, &str)> = rows[at..].iter().map(|r| (r.tone, r.text.as_str())).collect();
        let text = |e: Effect| data.loot.effects.iter().find(|d| d.kind == e).unwrap().text.as_str();
        assert_eq!(
            tail,
            [
                (Tone::Effect, "Último Fio"),
                (Tone::Detail, text(Effect::LastThread)),
                (Tone::Effect, "Colheita"),
                (Tone::Detail, text(Effect::Harvest)),
            ]
        );
        assert_eq!(rows[at].lost.as_deref(), Some("Fôlego de Aço"));
        // Os status que só a comparada tem também entram, do lado deles.
        for affix in &old.affixes {
            let gone = rows.iter().find(|r| r.kind == Some(affix.kind)).unwrap();
            assert_eq!(gone.value, "–");
            assert_eq!(gone.side, Some(affix.kind.side()));
        }
    }
}
