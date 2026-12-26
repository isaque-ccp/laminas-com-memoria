//! A silhueta no chão e a ficha de saque usam o mesmo item e o mesmo grau.
use std::f32::consts::{PI,TAU};
use laminas_core::data::GameData;
use laminas_core::gear::{AffixKind, Effect, Gear, Slot, compare};
use laminas_core::ground::{Focus, RECYCLE_HOLD};
use laminas_core::lands::Realm;
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::TILE;
use laminas_core::player::Player;
use laminas_core::workshop::Item;
use laminas_core::world::World;
use macroquad::prelude::*;
use crate::gauges::{self, Trade, WARD};
use crate::naming::{self, full_name, gear_name, piece_name};
use crate::art;
use crate::aura;
use crate::camera::{VIEW_H, VIEW_W, corner};
use crate::font::Font;
use crate::hud::{self, BREATH, DARK, EMPTY, FADED, GOLD, LIFE, ORANGE, PAPER};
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

fn label(session:&Session,item:Item,origin:Option<Realm>,ethereal:bool,rarity:Rarity)->(String,&'static str){
    (full_name(item,origin,ethereal,&session.world.data),hud::full_grade(item,rarity,ethereal))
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
        let origin=match &d.prize {Prize::Gear(g)=>g.origin,Prize::Orb|Prize::Craft(_)=>None};
        let ethereal=matches!(&d.prize,Prize::Gear(g) if g.ethereal);
        let (name,grade)=label(s,item,origin,ethereal,r);
        let text=format!("{name}  /  {grade}");
        let w=font.width(&text) as f32+9.0;
        let x=(d.pos.x-w/2.0).clamp(view.x+1.0,view.x+view.w-w-1.0);
        let y=(d.pos.y-42.0).max(view.y+1.0);
        draw_rectangle(x,y,w,13.0,alpha(DARK,0.93));
        naming::centered(font,&s.world.data,&text,x+w/2.0,y,hud::rarity_color(r));
    }
}

pub fn cards(s:&Session,sprites:&Sprites,font:&Font){
    for (i,r) in s.reveals.iter().rev().take(2).enumerate(){
        let (name,grade)=label(s,r.item,r.origin,r.ethereal,r.rarity);
        let c=hud::rarity_color(r.rarity);
        let slide=(1.0-(r.age as f32/9.0).min(1.0)).powi(2);
        let edge=r.age.saturating_sub(125) as f32/17.0;
        // O cartão cresce para a esquerda quando o nome com o reino pede.
        let w=137.0_f32.max(font.width(&name) as f32+39.0);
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
        font.draw(grade,x+35.0,y+15.0,c);
        let state=if r.new {"Nova!"}else if r.collected {"Guardado"}else{"No chão"};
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
    Set,
    Rival,
    Stat,
    Effect,
    /// O texto do efeito, que só entra se couber.
    Detail,
    /// A vida que a peça troca e o escudo que entra no lugar.
    Trade,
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
    pub tone: Tone,
}

fn line(tone: Tone, text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        value: String::new(),
        delta: None,
        tenths: false,
        unit: "",
        lost: None,
        tone,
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

/// O nome do status que cabe na ficha estreita.
pub(crate) fn short_name(kind: AffixKind) -> &'static str {
    match kind {
        AffixKind::Edge => "Dano",
        AffixKind::Fire => "Dano de fogo",
        AffixKind::Venom => "Dano de veneno",
        AffixKind::Blood => "Dano de sangue",
        AffixKind::Skill => "Dano de skill",
        AffixKind::Weight => "Postura",
        AffixKind::Life => "Vida máxima",
        AffixKind::Ward => "Escudo máx.",
        AffixKind::Mana => "Mana máx.",
        AffixKind::Breath => "Fôlego",
        AffixKind::Guard => "Menos dano",
        AffixKind::Keen => "Crítico",
        AffixKind::Cruel => "Dano crítico",
        AffixKind::Haste => "Vel. ataque",
        AffixKind::Burn => "Queimar",
        AffixKind::Poison => "Envenenar",
        AffixKind::Bleed => "Sangrar",
        AffixKind::Linger => "Duração",
        AffixKind::Area => "Área",
        AffixKind::ManaHit => "Mana/acerto",
        AffixKind::LifeHit => "Vida/acerto",
        AffixKind::Thirst => "Vida ao matar",
        AffixKind::Mend => "Cura",
        AffixKind::FireRes => "Res. fogo",
        AffixKind::BloodRes => "Res. sangue",
        AffixKind::VenomRes => "Res. veneno",
        AffixKind::Rhythm => "Volta fôlego",
        AffixKind::Light => "Esquiva",
        AffixKind::Stride => "Andar",
        AffixKind::Luck => "Sorte",
    }
}

/// Um valor em décimos, com vírgula só quando precisa: 130 é "13" e 2 é "0,2".
fn decimal(tenths: u32) -> String {
    match tenths % 10 {
        0 => (tenths / 10).to_string(),
        rest => format!("{},{rest}", tenths / 10),
    }
}

/// Uma linha por status de uma das duas peças: o valor na nova e o que muda contra a comparada.
fn stat_lines(all: &mut Vec<Line>, rows: &[(AffixKind, u32, u32)], compared: bool) {
    for &(kind, new, old) in rows {
        let unit = if kind.flat() { "" } else { "%" };
        let value = if new > 0 {
            format!("+{}{unit}", decimal(new))
        } else {
            "–".into()
        };
        let change = new as i32 - old as i32;
        let tenths = change % 10 != 0;
        let change = if tenths { change } else { change / 10 };
        all.push(Line {
            value,
            delta: compared.then_some(change),
            tenths,
            unit,
            ..line(Tone::Stat, short_name(kind))
        });
    }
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
    worn: f32,
) -> Vec<Line> {
    let grade = hud::full_grade(gear.item, gear.rarity, gear.ethereal);
    let mut all = vec![
        line(Tone::Name, gear_name(gear, data)),
        line(Tone::Grade, grade),
    ];
    match gear.item {
        Item::Weapon(_) => weapon_lines(&mut all, gear, against, data, worn),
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
    }
    for def in mine {
        all.push(line(Tone::Detail, def.text.as_str()));
    }
    all
}

fn weapon_lines(
    all: &mut Vec<Line>,
    gear: &Gear,
    against: Option<&Gear>,
    data: &GameData,
    worn: f32,
) {
    let change = compare(gear, against, data, worn);
    if let Some(old) = against {
        let grade = hud::blade_rarity(old.rarity);
        let whose = if old.item != gear.item {
            format!("contra {}", piece_name(old.item, old.origin, data))
        } else if old.origin != gear.origin {
            // A mesma arma do viajante, nascida em outro lugar, é outra força.
            let from = old.origin.map_or(" do ferreiro", naming::suffix);
            format!("contra a{from}, {grade}")
        } else {
            format!("contra a sua, {grade}")
        };
        all.push(line(Tone::Rival, whose));
        all.push(Line {
            delta: Some(change.pace),
            unit: "%",
            ..line(Tone::Stat, "Dano por segundo")
        });
    }
    stat_lines(all, &change.rows, against.is_some());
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
        let whose = if same_kind(gear.item, old.item) {
            format!("contra a sua, {}", hud::blade_rarity(old.rarity))
        } else {
            format!("contra {}", gear_name(old, data))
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
    stat_lines(all, &change.rows, against.is_some());
}

/// As duas linhas da troca, com o que muda contra a comparada: ficar com mais vida é ganho.
fn trade_lines(trade: Trade) -> [Line; 2] {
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
pub struct Card<'a> {
    pub gear: &'a Gear,
    pub against: Option<&'a Gear>,
    /// Quantas peças deste reino o jogador teria vestidas com esta peça.
    pub set: Option<usize>,
    /// A vida e o escudo que esta peça e a comparada trocam.
    pub trade: Option<Trade>,
    /// O dano do que o jogador veste, que se soma ao da espada.
    pub damage: f32,
    /// Mostra "Nova!" ao lado do grau.
    pub new: bool,
    pub footer: &'a [&'a str],
    /// Quanto da barra de baixo está cheio.
    pub progress: Option<f32>,
}

pub(crate) fn mark(line: &Line) -> String {
    let unit = line.unit;
    if let Some(lost) = &line.lost {
        return format!("↓ {lost}");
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

/// A largura que uma linha toma, para conferir nos testes que nada sai da ficha.
pub(crate) fn row_width(font: &Font, line: &Line) -> u32 {
    let mut width = font.width(&line.text);
    if !line.value.is_empty() {
        // O valor começa na coluna dele, ou depois de um nome mais largo que ela.
        width = width.max(VALUE_AT as u32 - 4) + 4 + font.width(&line.value);
    }
    if line.delta.is_some() || line.lost.is_some() {
        let gap = if width > 0 { 4 } else { 0 };
        width += gap + font.width(&mark(line));
    }
    width
}

/// As linhas já quebradas na largura de `area`, e a altura que a ficha ocupa.
pub(crate) fn layout(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Line>, f32) {
    let max = (area.w - 2.0 * SIDE) as u32;
    let wrap = |from: Line| -> Vec<Line> {
        if !from.value.is_empty() {
            return vec![from];
        }
        if from.delta.is_some() || from.lost.is_some() {
            if row_width(font, &from) <= max {
                return vec![from];
            }
            if from.lost.is_some() {
                let first = Line {
                    lost: None,
                    ..from.clone()
                };
                let second = Line {
                    lost: from.lost,
                    ..line(from.tone, "")
                };
                return vec![first, second];
            }
            let mark_w = font.width(&mark(&from));
            let room = max.saturating_sub(mark_w + 4);
            let mut parts = font.wrap(&from.text, max);
            if parts.len() == 1 || parts.last().is_some_and(|p| font.width(p) > room) {
                parts = font.wrap(&from.text, room.max(1));
            }
            let last = parts.pop().unwrap_or_default();
            let mut out: Vec<Line> = parts.into_iter().map(|p| line(from.tone, p)).collect();
            out.push(Line {
                text: last,
                ..from
            });
            return out;
        }
        let parts = font.wrap(&from.text, max);
        parts.into_iter().map(|p| line(from.tone, p)).collect()
    };
    let (detail, mut main): (Vec<_>, Vec<_>) = lines(card.gear, card.against, card.set, data, card.damage)
        .into_iter()
        .partition(|l| l.tone == Tone::Detail);
    if let Some(trade) = card.trade {
        // Antes do efeito, que é sempre o último e tem o texto embaixo.
        let at = main.iter().position(|l| l.tone == Tone::Effect).unwrap_or(main.len());
        main.splice(at..at, trade_lines(trade));
    }
    let rows: Vec<Line> = main.into_iter().flat_map(wrap).collect();
    let footer: usize = card.footer.iter().map(|f| font.wrap(f, max).len()).sum();
    let tall = |n: usize| ((n + footer) as f32 * STEP + PAD).ceil();
    let detail: Vec<Line> = detail.into_iter().flat_map(wrap).collect();
    // Conjunto sai primeiro, depois o grau; contra outra peça diferente, o nome dela nunca sai.
    let same = card
        .against
        .is_some_and(|old| same_kind(card.gear.item, old.item));
    let spare: &[Tone] = if same {
        &[Tone::Set, Tone::Grade, Tone::Rival]
    } else {
        &[Tone::Set, Tone::Grade]
    };
    for cut in 0..=spare.len() {
        // O efeito é sempre o último, então o texto fica embaixo do nome dele.
        let kept = rows.iter().filter(|row| !spare[..cut].contains(&row.tone));
        let whole: Vec<Line> = kept.chain(&detail).cloned().collect();
        let height = tall(whole.len());
        if height <= area.h {
            return (whole, height);
        }
    }
    // Com muitos status, ou com a troca de vida por escudo, a ficha cresce: antes de calar o
    // efeito, saem um a um os status que só a comparada tem, e por último as linhas se juntam.
    let kept = rows.iter().filter(|row| !spare.contains(&row.tone));
    let mut whole: Vec<Line> = kept.chain(&detail).cloned().collect();
    while let Some(at) = whole.iter().rposition(|l| l.tone == Tone::Stat && l.value == "–") {
        whole.remove(at);
        let height = tall(whole.len());
        if height <= area.h {
            return (whole, height);
        }
    }
    let snug = |n: usize| ((n + footer) as f32 * TIGHT + PAD).ceil();
    let height = snug(whole.len());
    if height <= area.h {
        return (whole, height);
    }
    // Sem o texto do efeito. Os status da peça vêm antes dos que só a comparada tem.
    for cut in 0..=spare.len() {
        let kept: Vec<Line> = rows
            .iter()
            .filter(|row| !spare[..cut].contains(&row.tone))
            .filter(|row| row.tone != Tone::Stat || row.value != "–")
            .cloned()
            .collect();
        let height = tall(kept.len());
        if height <= area.h {
            return (kept, height);
        }
        let height = snug(kept.len());
        if height <= area.h || cut == spare.len() {
            return (kept, height);
        }
    }
    unreachable!()
}

/// Desenha a ficha de uma peça no alto de `area`. Devolve a altura usada.
pub fn sheet(card: &Card, data: &GameData, font: &Font, area: Rect) -> f32 {
    let (rows, height) = layout(card, data, font, area);
    let max = (area.w - 2.0 * SIDE) as u32;
    let footer: usize = card.footer.iter().map(|f| font.wrap(f, max).len()).sum();
    // Só uma ficha apertada sai mais baixa que as suas linhas no passo de sempre.
    let loose = ((rows.len() + footer) as f32 * STEP + PAD).ceil();
    let step = if height < loose { TIGHT } else { STEP };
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
    let mut y = area.y + 1.0;
    for row in &rows {
        let color = match row.tone {
            Tone::Effect if row.text == "Sem efeito" => FADED,
            Tone::Name | Tone::Grade | Tone::Effect => grade,
            Tone::Set => set_color,
            Tone::Rival | Tone::Detail => FADED,
            Tone::Stat => PAPER,
            Tone::Trade => WARD,
        };
        if !row.text.is_empty() {
            naming::draw(font, data, &row.text, x, y, color);
        }
        if !row.value.is_empty() {
            // Depois de um nome mais largo que a coluna, o valor anda junto.
            let at = VALUE_AT.max(font.width(&row.text) as f32 + 4.0);
            font.draw(&row.value, x + at, y, PAPER);
        }
        // Seta e cor juntas: a diferença se lê mesmo sem distinguir as cores.
        let change = match row.delta {
            Some(d) if d > 0 => BREATH,
            Some(d) if d < 0 => LIFE,
            None if row.lost.is_some() => LIFE,
            _ => FADED,
        };
        right(&mark(row), y, change);
        // Sem a linha do grau, o aviso vai para a do nome.
        if row.tone == badge && card.new {
            right(new_label, y, GOLD);
        }
        y += step;
    }
    draw_rectangle(x, y + 0.5, w, 0.5, EMPTY);
    for text in card.footer {
        y = font.wrap(text, w as u32).iter().fold(y, |y, part| {
            font.draw(part, x, y + 0.5, PAPER);
            y + step
        });
    }
    if let Some(part) = card.progress {
        hud::bar(x, area.y + height - 5.0, w, 4.0, part, GOLD);
    }
    height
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
        damage: world.player.bonus.sheet.get(AffixKind::Edge),
        new: never_owned(&world.player, &gear),
        footer: match (can_scrap, area.x < VIEW_W / 2.0) {
            (false, _) => &["E  pegar"],
            (true, true) => &[&short],
            (true, false) => &["E  pegar", &scrap],
        },
        progress: held.map(|h| h as f32 / RECYCLE_HOLD as f32),
    };
    let height = layout(&card, &world.data, font, area).1;
    let low = Rect::new(area.x, area.bottom() - height, area.w, height);
    sheet(&card, &world.data, font, low);
    Some(low)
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
        assert_eq!(row("Crítico"), ("+3%".into(), Some(3)));
        assert_eq!(row("Volta fôlego"), ("–".into(), Some(-6)));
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
        let mend = rows.iter().find(|l| l.text == "Cura").expect(&text);
        assert_eq!((mend.value.as_str(), mark(mend).as_str()), ("+6,5%", "↑ 6,5%"));
        let guard = rows.iter().find(|l| l.text == "Menos dano").expect(&text);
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
        let mana = ring_rows.iter().find(|l| l.text == "Mana máx.").unwrap();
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
        let breath = diff_rows.iter().find(|l| l.text == "Fôlego").expect(&diff_text);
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
                            new.affixes = own_aff.clone();
                            new.effect = own_eff;
                            let mut old = Gear::plain(1, Item::Wear(slot, Family::Forge), Rarity::Common);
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
                            new.affixes = own_aff.clone();
                            new.effect = own_eff;
                            let mut old = Gear::plain(1, Item::Amulet(other), Rarity::Celestial);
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
        all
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
                let is_new = !matches!(gear.item, Item::Wear(..));
                let card = Card {
                    gear,
                    against: against.as_ref(),
                    set,
                    trade: trade_of(gear, against.as_ref()),
                    damage: 0.0,
                    new: is_new,
                    footer: if area.x < 160.0 { &one } else { &two },
                    progress: Some(0.5),
                };
                let (rows, height) = layout(&card, &data, &font, area);
                assert!(height <= area.h, "{gear:?} vs {against:?}: {height} > {} rows={rows:?}", area.h);
                let told = rows.iter().any(|row| row.tone == Tone::Detail);
                assert_eq!(told, gear.effect.is_some(), "{gear:?} vs {against:?} sem o texto do efeito (area={area:?}, height={height}, rows={rows:#?})");
                // Contra outra peça diferente, a ficha sempre diz qual.
                let other = against
                    .as_ref()
                    .is_some_and(|old| !same_kind(gear.item, old.item));
                let named = rows.iter().any(|row| row.tone == Tone::Rival);
                assert!(named || !other, "{gear:?} vs {against:?} sem dizer contra o quê");
                let max = area.w - 2.0 * SIDE;
                let graded = rows.iter().any(|r| r.tone == Tone::Grade);
                let badge = if graded { Tone::Grade } else { Tone::Name };
                for row in rows {
                    let mut used = row_width(&font, &row);
                    if row.tone == badge && is_new {
                        used += 4 + font.width("Nova!");
                    }
                    assert!(used as f32 <= max, "{used} > {max}: {:?} in {gear:?}", row);
                    let all = format!("{}{}{}", row.text, row.value, mark(&row));
                    for c in all.chars() {
                        assert!(font.has(c), "falta '{c}' em {all}");
                    }
                }
            }
        }
    }

    #[test]
    fn set_is_dropped_before_grade_when_space_is_short() {
        use laminas_core::gear::{Family, Slot};
        let (data, font) = (data(), for_tests());
        let (own_aff, _) = widest(&data, Spot::Slot(Slot::Ring));
        let mut gear = Gear::plain(1, Item::Wear(Slot::Ring, Family::Forge), Rarity::Mythic);
        gear.affixes = own_aff;
        gear.effect = Some(Effect::RedDrop);
        let footer = ["E  pegar"];
        let card = Card {
            gear: &gear,
            against: None,
            set: Some(3),
            trade: None,
            damage: 0.0,
            new: false,
            footer: &footer,
            progress: None,
        };
        let (full, full_h) = layout(&card, &data, &font, Rect::new(0.0, 0.0, 136.0, 180.0));
        assert!(full.iter().any(|r| r.tone == Tone::Set));
        assert!(full.iter().any(|r| r.tone == Tone::Grade));
        // Uma linha a menos: sai o conjunto, fica o grau.
        let (no_set, _) = layout(&card, &data, &font, Rect::new(0.0, 0.0, 136.0, full_h - 1.0));
        assert!(!no_set.iter().any(|r| r.tone == Tone::Set));
        assert!(no_set.iter().any(|r| r.tone == Tone::Grade));
        // Duas linhas a menos: sai o grau também, fica o texto do efeito.
        let (no_grade, _) = layout(&card, &data, &font, Rect::new(0.0, 0.0, 136.0, full_h - 11.0));
        assert!(!no_grade.iter().any(|r| r.tone == Tone::Grade));
        assert!(no_grade.iter().any(|r| r.tone == Tone::Detail));
    }

    #[test]
    fn the_effect_text_shows_when_there_is_room() {
        let (data, font) = (data(), for_tests());
        let mut gear = weapon(1, SwordId::Agulha, Rarity::Mythic, &[]);
        gear.effect = Some(Effect::Bastion);
        let footer = ["E  pegar"];
        let card = Card {
            gear: &gear,
            against: None,
            set: None,
            trade: None,
            damage: 0.0,
            new: false,
            footer: &footer,
            progress: None,
        };
        let detail = |height: f32| {
            let area = Rect::new(0.0, 0.0, 136.0, height);
            let (rows, _) = layout(&card, &data, &font, area);
            rows.iter().any(|r| r.tone == Tone::Detail)
        };
        assert!(detail(152.0));
        assert!(!detail(40.0));
    }
}
