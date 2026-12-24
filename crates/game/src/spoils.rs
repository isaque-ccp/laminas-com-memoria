//! A silhueta no chão e a ficha de saque usam o mesmo item e o mesmo grau.
use std::f32::consts::{PI,TAU};
use laminas_core::loot::Rarity;
use laminas_core::workshop::Item;
use macroquad::prelude::*;
use crate::font::Font;
use crate::hud::{self, DARK,PAPER,GOLD,FADED};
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

fn show(sprites:&Sprites,item:Item,grade:Rarity,age:u32,x:f32,base:f32,bodies:&[Vec2]){
    let y=base-lift(age,grade);
    beacon(x,base,grade,age,bodies);
    aura(x,y,grade,age);
    let p=1.0-(age as f32/22.0).min(1.0);
    let turn=p*p*match grade {
        Rarity::Common=>0.3,Rarity::Uncommon=>-0.9,Rarity::Rare=>PI,
        Rarity::Epic=>-TAU,Rarity::Legendary=>TAU,Rarity::Mythic=>-1.5*TAU,Rarity::Celestial=>2.0*TAU
    };
    let (sheet,id,corner,angle,scale)=match item{
        Item::Weapon(id)=>(Sheet::Swords,id as u32,(x-20.0,y-8.0),turn-PI*0.25,0.78),
        Item::Amulet(k)=>(Sheet::Loot,k as u32,(x-8.0,y-8.0),turn,1.25),
    };
    let look=Look{turn:angle,scale:scale*(1.0-0.42*p),..Look::default()};
    for (dx,dy) in [(1.0,0.0),(-1.0,0.0),(0.0,1.0),(0.0,-1.0)] {
        sprites.draw(sheet,id,(corner.0+dx,corner.1+dy),Look{white:true,tint:DARK,..look});
    }
    sprites.draw(sheet,id,corner,look);
}

fn label(session:&Session,item:Item,rarity:Rarity)->(&str,&'static str){
    match item {
        Item::Weapon(id)=>(&session.world.data.sword(id).name,hud::blade_rarity(rarity)),
        Item::Amulet(k)=>(&session.world.data.loot.charm(k).name,hud::rarity_name(rarity)),
    }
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
        show(sprites,item,r,d.age,d.pos.x,d.pos.y,&bodies);
        let gap=(d.pos-s.world.player.pos).length();
        if gap<dist && d.age>135 && view.contains(vec2(d.pos.x,d.pos.y)) {
            nearest=Some((d,item,r));dist=gap;
        }
    }
    for r in s.reveals.iter().filter(|r|r.automatic && r.age<68) {
        let dir=if matches!(r.item,Item::Weapon(_)){1.0}else{-1.0};
        let x=r.pos.x+dir*16.0*(r.age as f32/15.0).min(1.0);
        show(sprites,r.item,r.rarity,r.age,x,r.pos.y-(r.age.saturating_sub(55) as f32)*1.5,&bodies);
    }
    if let Some((d,item,r))=nearest {
        let (name,grade)=label(s,item,r);
        let text=format!("{name}  /  {grade}");
        let w=font.width(&text) as f32+9.0;
        let x=(d.pos.x-w/2.0).clamp(view.x+1.0,view.x+view.w-w-1.0);
        let y=(d.pos.y-42.0).max(view.y+1.0);
        draw_rectangle(x,y,w,13.0,alpha(DARK,0.93));
        font.centered(&text,x+w/2.0,y,hud::rarity_color(r));
    }
}

pub fn cards(s:&Session,sprites:&Sprites,font:&Font){
    for (i,r) in s.reveals.iter().rev().take(2).enumerate(){
        let (name,grade)=label(s,r.item,r.rarity);
        let c=hud::rarity_color(r.rarity);
        let slide=(1.0-(r.age as f32/9.0).min(1.0)).powi(2);
        let edge=r.age.saturating_sub(125) as f32/17.0;
        let x=179.0+slide*20.0+edge.powi(2)*145.0;
        let y=4.0+i as f32*33.0;
        let w=137.0;
        draw_rectangle(x+1.0,y+1.5,w,31.0,alpha(BLACK,0.45));
        draw_rectangle(x,y,w,31.0,alpha(DARK,0.96));
        draw_rectangle(x,y,31.0,31.0,alpha(c,0.16));
        draw_rectangle(x,y,2.0,31.0,c);
        draw_rectangle(x,y+30.0,w*(1.0-r.age as f32/142.0),1.0,c);
        match r.item{
            Item::Weapon(id)=>hud::sword_icon(sprites,id as u32,x+16.0,y+15.0,0.86),
            Item::Amulet(k)=>hud::charm_icon(sprites,k,(x+16.0,y+15.0),1.42,WHITE),
        }
        font.draw(name,x+35.0,y+2.0,PAPER);
        font.draw(grade,x+35.0,y+15.0,c);
        let state=if r.new {"Nova!"}else if r.collected {"Guardado"}else{"No chão"};
        font.draw(state,x+w-4.0-font.width(state) as f32,y+15.0,if r.new {GOLD}else{FADED});
    }
}
