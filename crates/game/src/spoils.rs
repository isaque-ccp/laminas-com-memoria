//! A silhueta no chão e a ficha de saque usam o mesmo item e o mesmo grau.
use std::f32::consts::{PI,TAU};
use laminas_core::data::GameData;
use laminas_core::gear::{AffixKind, Effect, Gear, compare};
use laminas_core::ground::{Focus, RECYCLE_HOLD};
use laminas_core::loot::{CharmKind, Prize, Rarity};
use laminas_core::map::TILE;
use laminas_core::player::Player;
use laminas_core::workshop::Item;
use laminas_core::world::World;
use macroquad::prelude::*;
use crate::camera::{VIEW_H, VIEW_W, corner};
use crate::font::Font;
use crate::hud::{self, BREATH, DARK, EMPTY, FADED, GOLD, LIFE, PAPER};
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
        Item::Wear(..)=>return,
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
        Item::Wear(..)=>("Equipamento",hud::rarity_name(rarity)),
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
    // A peça em foco já tem a ficha.
    if let Some((d,item,r))=nearest.filter(|(d,..)|in_focus(&s.world)!=Some(d.id)) {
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
            Item::Wear(..)=>{}
            Item::Weapon(id)=>hud::sword_icon(sprites,id as u32,x+16.0,y+15.0,0.86),
            Item::Amulet(k)=>hud::charm_icon(sprites,k,(x+16.0,y+15.0),1.42,WHITE),
        }
        font.draw(name,x+35.0,y+2.0,PAPER);
        font.draw(grade,x+35.0,y+15.0,c);
        let state=if r.new {"Nova!"}else if r.collected {"Guardado"}else{"No chão"};
        font.draw(state,x+w-4.0-font.width(state) as f32,y+15.0,if r.new {GOLD}else{FADED});
    }
}

/// Passo entre as linhas da ficha: um pouco menor que o da fonte, para a ficha mais cheia caber.
const STEP: f32 = 9.5;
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
    New,
    Rival,
    Stat,
    Effect,
    /// O texto do efeito, que só entra se couber.
    Detail,
}

/// Uma linha da ficha. `delta` é o ganho (ou a perda) em relação à peça comparada.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub value: String,
    pub delta: Option<i32>,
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
        unit: "",
        lost: None,
        tone,
    }
}

fn name_of(item: Item, data: &GameData) -> &str {
    match item {
        Item::Wear(..) => "Equipamento",
        Item::Weapon(id) => &data.sword(id).name,
        Item::Amulet(kind) => &data.loot.charm(kind).name,
    }
}

/// O que a ficha diz de uma peça, comparada com `against`.
pub fn lines(gear: &Gear, against: Option<&Gear>, data: &GameData) -> Vec<Line> {
    let grade = match gear.item {
        Item::Wear(..) => hud::rarity_name(gear.rarity),
        Item::Weapon(_) => hud::blade_rarity(gear.rarity),
        Item::Amulet(_) => hud::rarity_name(gear.rarity),
    };
    let mut all = vec![
        line(Tone::Name, name_of(gear.item, data)),
        line(Tone::Grade, grade),
    ];
    match gear.item {
        Item::Wear(..) => {}
        Item::Weapon(_) => weapon_lines(&mut all, gear, against, data),
        Item::Amulet(kind) => amulet_lines(&mut all, kind, gear.rarity, against, data),
    }
    let of = |effect: Effect| data.loot.effects.iter().find(|e| e.kind == effect);
    let mine = gear.effect.and_then(of);
    // O efeito que se perde na troca também pesa na escolha.
    let theirs = against.and_then(|old| old.effect);
    let lost = theirs.filter(|e| gear.effect != Some(*e)).and_then(of);
    if mine.is_some() || lost.is_some() {
        all.push(Line {
            lost: lost.map(|def| def.name.clone()),
            ..line(Tone::Effect, mine.map_or("Sem efeito", |def| &def.name))
        });
    }
    if let Some(def) = mine {
        all.push(line(Tone::Detail, def.text.as_str()));
    }
    all
}

fn weapon_lines(all: &mut Vec<Line>, gear: &Gear, against: Option<&Gear>, data: &GameData) {
    let change = compare(gear, against, data);
    if let Some(old) = against {
        let whose = if old.item == gear.item {
            format!("contra a sua, {}", hud::blade_rarity(old.rarity))
        } else {
            format!("contra {}", name_of(old.item, data))
        };
        all.push(line(Tone::Rival, whose));
        all.push(Line {
            delta: Some(change.pace),
            unit: "%",
            ..line(Tone::Stat, "Dano por segundo")
        });
    }
    for (kind, new, old) in change.rows {
        // A Sede é em vida; o resto, em porcentagem.
        let unit = if kind == AffixKind::Thirst { "" } else { "%" };
        let value = if new > 0 {
            format!("+{new}{unit}")
        } else {
            "–".into()
        };
        all.push(Line {
            value,
            delta: against.map(|_| new as i32 - old as i32),
            unit,
            ..line(Tone::Stat, data.loot.affixes[kind as usize].name.as_str())
        });
    }
}

fn amulet_lines(
    all: &mut Vec<Line>,
    kind: CharmKind,
    rarity: Rarity,
    against: Option<&Gear>,
    data: &GameData,
) {
    let def = data.loot.charm(kind);
    let power = def.powers[rarity as usize];
    all.push(line(Tone::Stat, power_text(kind, power)));
    let Some(old) = against else {
        let male = matches!(kind, CharmKind::Heart | CharmKind::Thirst);
        all.push(line(Tone::New, if male { "Novo!" } else { "Nova!" }));
        return;
    };
    let best = def.powers[old.rarity as usize];
    // Vida e fôlego são contados em pontos; os outros poderes, em frações.
    let (scale, unit) = match kind {
        CharmKind::Heart | CharmKind::Wind | CharmKind::Thirst => (1.0, ""),
        _ => (100.0, "%"),
    };
    all.push(line(
        Tone::Rival,
        format!("o seu: {}", power_text(kind, best)),
    ));
    all.push(Line {
        delta: Some(((power - best) * scale).round() as i32),
        unit,
        ..line(Tone::Stat, "diferença")
    });
}

/// Com o que comparar uma peça: a mesma arma, se está em uma das mãos, ou a arma ativa. Um
/// amuleto, com o melhor daquele tipo.
pub fn rival(player: &Player, gear: &Gear) -> Option<Gear> {
    match gear.item {
        Item::Wear(..) => None,
        Item::Weapon(id) => {
            let held = player.equipped.contains(&Some(id));
            let sword = if held { Some(id) } else { player.sword() };
            sword.and_then(|sword| player.gear_of(sword)).cloned()
        }
        Item::Amulet(kind) => {
            let best = player.bag.best(kind);
            best.map(|rarity| Gear::plain(0, gear.item, rarity))
        }
    }
}

/// Se a peça é de uma arma que o jogador nunca teve. Nos amuletos, quem avisa é `lines`.
pub fn never_owned(player: &Player, gear: &Gear) -> bool {
    gear.sword().is_some_and(|id| !player.owned.contains(&id))
}

/// Uma ficha a desenhar. O rodapé e a barra são de quem chama.
pub struct Card<'a> {
    pub gear: &'a Gear,
    pub against: Option<&'a Gear>,
    /// Mostra "Nova!" ao lado do grau.
    pub new: bool,
    pub footer: &'a [&'a str],
    /// Quanto da barra de baixo está cheio.
    pub progress: Option<f32>,
}

fn mark(line: &Line) -> String {
    let unit = line.unit;
    if let Some(lost) = &line.lost {
        return format!("↓ {lost}");
    }
    match line.delta {
        None => String::new(),
        Some(0) => "igual".into(),
        Some(d) if d > 0 => format!("↑ {d}{unit}"),
        Some(d) => format!("↓ {}{unit}", -d),
    }
}

/// A largura que uma linha toma, para conferir nos testes que nada sai da ficha.
#[cfg(test)]
pub(crate) fn row_width(font: &Font, line: &Line) -> u32 {
    let mut width = font.width(&line.text);
    if !line.value.is_empty() {
        // O valor começa na coluna dele, ou depois de um nome mais largo que ela.
        width = width.max(VALUE_AT as u32 - 4) + 4 + font.width(&line.value);
    }
    if line.delta.is_some() || line.lost.is_some() {
        width += 4 + font.width(&mark(line));
    }
    width
}

/// As linhas já quebradas na largura de `area`, e a altura que a ficha ocupa.
pub(crate) fn layout(card: &Card, data: &GameData, font: &Font, area: Rect) -> (Vec<Line>, f32) {
    let max = (area.w - 2.0 * SIDE) as u32;
    let wrap = |from: Line| -> Vec<Line> {
        // Linhas com valor ou diferença são curtas e ficam inteiras.
        if from.delta.is_some() || from.lost.is_some() || !from.value.is_empty() {
            return vec![from];
        }
        let parts = font.wrap(&from.text, max);
        parts.into_iter().map(|p| line(from.tone, p)).collect()
    };
    let (detail, main): (Vec<_>, Vec<_>) = lines(card.gear, card.against, data)
        .into_iter()
        .partition(|l| l.tone == Tone::Detail);
    let rows: Vec<Line> = main.into_iter().flat_map(wrap).collect();
    let footer: usize = card.footer.iter().map(|f| font.wrap(f, max).len()).sum();
    let tall = |n: usize| ((n + footer) as f32 * STEP + PAD).ceil();
    let detail: Vec<Line> = detail.into_iter().flat_map(wrap).collect();
    // O texto do efeito vale mais que o grau, que a cor já mostra, e que dizer que a comparação é
    // com a mesma arma. Contra outra arma, a ficha sempre diz qual.
    let same = card.against.is_some_and(|old| old.item == card.gear.item);
    let spare: &[Tone] = if same {
        &[Tone::Rival, Tone::Grade]
    } else {
        &[Tone::Grade]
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
    let height = tall(rows.len());
    (rows, height)
}

/// Desenha a ficha de uma peça no alto de `area`. Devolve a altura usada.
pub fn sheet(card: &Card, data: &GameData, font: &Font, area: Rect) -> f32 {
    let (rows, height) = layout(card, data, font, area);
    let grade = hud::rarity_color(card.gear.rarity);
    let (x, w) = (area.x + SIDE, area.w - 2.0 * SIDE);
    draw_rectangle(area.x, area.y, area.w, height, alpha(DARK, 0.93));
    draw_rectangle(area.x, area.y, 1.5, height, grade);
    let right = |text: &str, y: f32, color: Color| {
        font.draw(text, x + w - font.width(text) as f32, y, color);
    };
    let mut y = area.y + 1.0;
    for row in &rows {
        let color = match row.tone {
            Tone::Effect if row.text == "Sem efeito" => FADED,
            Tone::Name | Tone::Grade | Tone::Effect => grade,
            Tone::New => GOLD,
            Tone::Rival | Tone::Detail => FADED,
            Tone::Stat => PAPER,
        };
        font.draw(&row.text, x, y, color);
        if !row.value.is_empty() {
            font.draw(&row.value, x + VALUE_AT, y, PAPER);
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
        let graded = rows.iter().any(|row| row.tone == Tone::Grade);
        let badge = if graded { Tone::Grade } else { Tone::Name };
        if row.tone == badge && card.new {
            right("Nova!", y, GOLD);
        }
        y += STEP;
    }
    draw_rectangle(x, y + 0.5, w, 0.5, EMPTY);
    for text in card.footer {
        y = font.wrap(text, w as u32).iter().fold(y, |y, part| {
            font.draw(part, x, y + 0.5, PAPER);
            y + STEP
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
    let right = Rect::new(VIEW_W - 138.0, 2.0, 136.0, VIEW_H - 4.0);
    if player.x + 14.0 < right.x {
        right
    } else {
        Rect::new(2.0, 36.0, 136.0, VIEW_H - 38.0)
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
        Prize::Blade(gear) => gear.clone(),
        Prize::Charm(c) => Gear::plain(0, Item::Amulet(c.kind), c.rarity),
        Prize::Orb => return None,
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
mod tests {
    use laminas_core::data::{ClassId, GameData, SwordId};
    use laminas_core::gear::{Affix, AffixKind, Effect, Gear};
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
        assert!(texts_of(&lines(&new, Some(&against), &world.data)).contains("contra a sua, comum"));

        // Fora das mãos, mesmo sendo do jogador, a comparação é com a arma ativa.
        world.player.equipped = [Some(SwordId::VentoRaso), None];
        let against = rival(&world.player, &new).unwrap();
        assert_eq!(against.sword(), Some(SwordId::VentoRaso));
        let text = texts_of(&lines(&new, Some(&against), &world.data));
        assert!(text.contains("contra Vento Raso"), "{text}");
        assert!(!never_owned(&world.player, &new));
        assert!(never_owned(
            &world.player,
            &weapon(10, SwordId::Presa, Rarity::Common, &[])
        ));

        world.player.equipped = [None, None];
        assert_eq!(rival(&world.player, &new), None);
        let alone = lines(&new, None, &world.data);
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
            &[(AffixKind::Edge, 4), (AffixKind::Rhythm, 6)],
        );
        let new = weapon(
            2,
            SwordId::Agulha,
            Rarity::Epic,
            &[(AffixKind::Edge, 7), (AffixKind::Keen, 3)],
        );
        let lines = lines(&new, Some(&old), &data);
        let row = |name: &str| {
            let found = lines.iter().find(|l| l.text == name);
            let line = found.unwrap_or_else(|| panic!("falta {name}"));
            (line.value.clone(), line.delta)
        };
        assert_eq!(row("Fio"), ("+7%".into(), Some(3)));
        assert_eq!(row("Precisão"), ("+3%".into(), Some(3)));
        assert_eq!(row("Ritmo"), ("–".into(), Some(-6)));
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
            let found = lines(&with(new), Some(&with(old)), &data);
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
    fn an_amulet_is_compared_with_the_best_of_its_kind() {
        let data = data();
        let charm = |kind, rarity| Gear::plain(0, Item::Amulet(kind), rarity);
        let new = charm(CharmKind::Fang, Rarity::Rare);
        let old = charm(CharmKind::Fang, Rarity::Common);
        let compared = lines(&new, Some(&old), &data);
        assert_eq!(compared.iter().find_map(|l| l.delta), Some(5));
        assert!(texts_of(&compared).contains("o seu: +5% de dano"));
        assert!(texts_of(&lines(&new, None, &data)).contains("Nova!"));
        let heart = charm(CharmKind::Heart, Rarity::Common);
        assert!(texts_of(&lines(&heart, None, &data)).contains("Novo!"));
    }

    /// Todas as peças que a ficha pode receber, com os status mais largos.
    fn every_piece(data: &GameData) -> Vec<(Gear, Option<Gear>)> {
        let wide = |kinds: &[AffixKind]| -> Vec<(AffixKind, u32)> {
            let top = |kind| data.loot.affixes[kind as usize].tiers[4].1;
            kinds.iter().map(|&k| (k, top(k))).collect()
        };
        let mine = wide(&AffixKind::SWORD[..4]);
        let theirs = wide(&AffixKind::SWORD[3..]);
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
        for kind in CharmKind::ALL {
            for rarity in Rarity::ALL {
                let new = Gear::plain(0, Item::Amulet(kind), rarity);
                let old = Gear::plain(0, Item::Amulet(kind), Rarity::Celestial);
                all.push((new.clone(), Some(old)));
                all.push((new, None));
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
                let card = Card {
                    gear,
                    against: against.as_ref(),
                    new: false,
                    footer: if area.x < 160.0 { &one } else { &two },
                    progress: Some(0.5),
                };
                let (rows, height) = layout(&card, &data, &font, area);
                assert!(height <= area.h, "{gear:?}: {height} > {}", area.h);
                let told = rows.iter().any(|row| row.tone == Tone::Detail);
                assert_eq!(told, gear.effect.is_some(), "{gear:?} sem o texto do efeito");
                // Contra outra arma, a ficha sempre diz qual.
                let other = against.as_ref().is_some_and(|old| old.item != gear.item);
                let named = rows.iter().any(|row| row.tone == Tone::Rival);
                assert!(named || !other, "{gear:?} sem dizer contra o quê");
                for row in rows {
                    let used = row_width(&font, &row);
                    assert!(used as f32 <= area.w - 2.0 * SIDE, "{used}: {}", row.text);
                    let all = format!("{}{}{}", row.text, row.value, mark(&row));
                    for c in all.chars() {
                        assert!(font.has(c), "falta '{c}' em {all}");
                    }
                }
            }
        }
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
