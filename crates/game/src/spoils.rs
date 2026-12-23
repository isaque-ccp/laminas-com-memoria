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

/// O desenho em volta da peça depende do grau.
pub fn aura(x:f32,y:f32,grade:Rarity,age:u32) {
    let t=age as f32;
    let c=hud::rarity_color(grade);
    let phase=t*0.085;
    let at=|a:f32,r:f32|vec2(x,y)+Vec2::from_angle(a)*r;
    let pulse=0.5+0.5*phase.sin();
    draw_circle(x,y,12.0+pulse,alpha(c,0.10));
    match grade {
        Rarity::Common=>{
            let p=(t%55.0)/55.0;
            draw_ellipse_lines(x,y+8.0,5.0+p*6.0,2.5+p*2.0,0.0,1.0,alpha(c,1.0-p));
        }
        Rarity::Uncommon=>{
            for i in 0..5 {
                let p=((age+i*10)%50) as f32/50.0;
                let dx=(p*5.0+i as f32*2.4).sin()*10.0;
                draw_rectangle(x+dx,y+10.0-24.0*p,2.0,1.2,alpha(c,(p*PI).sin()));
            }
        }
        Rarity::Rare=>{
            for i in 0..2 {
                let a=phase+i as f32*PI;
                for j in 1..6 {
                    let p=at(a-j as f32*0.14,12.0);
                    draw_circle(p.x,p.y,1.3-j as f32*0.17,alpha(c,0.8));
                }
                let p=at(a,12.0); star(p.x,p.y,2.6,c);
            }
        }
        Rarity::Epic=>{
            for i in 0..2 {
                let a=if i==0 {phase*0.55}else{-phase*0.55};
                let r=10.0+3.0*pulse+i as f32*2.0;
                draw_poly_lines(x,y,4,r,a.to_degrees(),1.0,alpha(c,0.85));
                let p=at(a,r);star(p.x,p.y,2.5,PAPER);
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

fn lift(age:u32,r:Rarity)->f32 {
    let a=age as f32;
    let p=(a/22.0).min(1.0);
    let h=[9.0,12.0,15.0,16.0,18.0,20.0,23.0][r as usize];
    10.0+h*(PI*p).sin()+1.8*(a*0.09).sin()
}

fn show(sprites:&Sprites,item:Item,grade:Rarity,age:u32,x:f32,base:f32){
    let y=base-lift(age,grade);
    let c=hud::rarity_color(grade);
    let h=[11.0,18.0,27.0,36.0,45.0,55.0,68.0][grade as usize];
    let beam=(age as f32/8.0).min(1.0)*h;
    for (w,a) in [(10.0,0.15),(4.0,0.33),(1.0,0.7)]{
        draw_rectangle(x-w/2.0,base-beam,w,beam,alpha(c,a));
    }
    draw_ellipse_lines(x,base,8.0,3.0,0.0,1.0,c);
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
    let mut nearest=None;
    let mut dist=90.0;
    for d in &s.world.drops {
        let Some((item,r))=d.prize.equipment() else {continue};
        if !view.contains(vec2(d.pos.x,d.pos.y)) {continue;}
        show(sprites,item,r,d.age,d.pos.x,d.pos.y);
        let gap=(d.pos-s.world.player.pos).length();
        if gap<dist && d.age>135 {
            nearest=Some((d,item,r));dist=gap;
        }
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
    for r in s.reveals.iter().filter(|r|r.automatic && r.age<68) {
        let dir=if matches!(r.item,Item::Weapon(_)){1.0}else{-1.0};
        let x=r.pos.x+dir*16.0*(r.age as f32/15.0).min(1.0);
        show(sprites,r.item,r.rarity,r.age,x,r.pos.y-(r.age.saturating_sub(55) as f32)*1.5);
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
