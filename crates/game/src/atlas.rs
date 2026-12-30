//! O mapa do mundo, que só mostra por onde o jogador já passou.

use laminas_core::data::{EnemyKind, SwordId};
use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, TILE, Tile};
use laminas_core::math::{Vec2 as Pos, vec2 as pos};
use laminas_core::seen::{PATCH, Seen};
use laminas_core::world::World;
use macroquad::prelude::*;

use crate::font::Font;
use crate::hud::{DARK, FADED, GOLD, PANEL, PAPER};
use crate::menus::{hint, waves};
use crate::scenery::{Region, Scenery, scatter};
use crate::session::Session;
use crate::sprites::{Look, Sheet, Sprites};

/// Pixels de desenho por bloco.
const PX: i32 = 2;
/// Onde o mapa fica na tela, e o maior tamanho que ele pode ter.
const PLACE: Rect = Rect::new(6.0, 19.0, 208.0, 120.0);
const LEGEND: f32 = 220.0;
const FOG: Color = Color::new(0.13, 0.11, 0.25, 1.0);

/// Os sinais da folha `pins.png`, na ordem dela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pin {
    You,
    Campfire,
    Smith,
    Chest,
    Stone,
    Shrine,
    Boss,
    Beaten,
    Portal,
    Castle,
    Duel,
    Den,
}

impl Pin {
    /// O que a legenda explica, de cima para baixo.
    const LEGEND: [Pin; 12] = [
        Pin::You,
        Pin::Campfire,
        Pin::Smith,
        Pin::Chest,
        Pin::Stone,
        Pin::Duel,
        Pin::Den,
        Pin::Shrine,
        Pin::Portal,
        Pin::Castle,
        Pin::Boss,
        Pin::Beaten,
    ];

    fn name(self) -> &'static str {
        match self {
            Pin::You => "Você",
            Pin::Campfire => "Fogueira",
            Pin::Smith => "Ferreiro",
            Pin::Chest => "Baú",
            Pin::Stone => "Espada presa",
            Pin::Shrine => "Santuário",
            Pin::Portal => "Portal",
            Pin::Castle => "Castelo",
            Pin::Duel => "Duelista",
            Pin::Den => "Covil",
            Pin::Boss => "Chefe",
            Pin::Beaten => "Chefe vencido",
        }
    }
}

/// O próximo castelo da trilha, se ainda falta algum. Um chefe só abre o caminho até o seguinte.
fn next_castle(world: &World) -> Option<Place> {
    let flags = &world.flags;
    let road = [
        (flags.bragar, Place::Forge),
        (flags.akane, Place::Palace),
        (flags.murasaki, Place::Nest),
    ];
    road.into_iter()
        .find(|(beaten, _)| !beaten)
        .map(|(_, castle)| castle)
}

pub fn castle_name(castle: Place) -> &'static str {
    match castle {
        Place::Forge => "Fortaleza da Forja",
        Place::Palace => "Palácio Carmesim",
        _ => "Ninho de Escamas",
    }
}

/// Por onde se vai ao próximo castelo a partir deste lugar.
fn way(world: &World) -> Option<Marker> {
    let goal = next_castle(world)?;
    let way = match (world.place, goal) {
        (here, goal) if here == goal => return None,
        (here, _) if here.castle() => here.outside(),
        (here, goal) if here == goal.outside() => goal,
        (Place::Village, Place::Forge) if !world.flags.midway => Place::Edge,
        (Place::Village, goal) => goal.world(),
        (Place::Thicket, Place::Forge) => Place::Grove,
        (Place::Outskirts, Place::Forge) => Place::Road,
        (here, Place::Forge) if here.area_level().is_some() && !here.optional() => here.doors()[1],
        (here, _) if here.area_level().is_some() => here.doors()[0],
        _ => Place::Village,
    };
    Some(Marker::Exit(way))
}

/// O que aparece no mapa sem ninguém ter ido lá: o próximo castelo e o que os moradores contaram.
fn calls(world: &World, marker: Marker) -> bool {
    let told = &world.flags.told;
    match marker {
        Marker::Chest(_) => told[0],
        Marker::Stone | Marker::Spawn(EnemyKind::Duelist) => told[1],
        _ => way(world) == Some(marker),
    }
}

/// Os sinais que o jogador já descobriu. O que já foi recolhido sai do mapa.
fn pins(world: &World) -> Vec<(Pin, Pos)> {
    let flags = &world.flags;
    let known = world
        .map
        .markers()
        .iter()
        .filter(|(marker, at)| world.seen.at(*at) || calls(world, *marker));
    // Uma porta larga tem vários blocos, e só o do meio vira sinal.
    let doors = |to: Place| world.map.find(Marker::Exit(to));
    let pin = |marker: Marker, at: Pos| {
        Some(match marker {
            Marker::Campfire(_) => Pin::Campfire,
            Marker::Smith => Pin::Smith,
            Marker::Chest(n) if !flags.chests[usize::from(n)] => Pin::Chest,
            Marker::Stone if !flags.stone => Pin::Stone,
            Marker::Shrine(_) => Pin::Shrine,
            Marker::Den(_) => Pin::Den,
            Marker::Exit(to) if doors(to).get(doors(to).len() / 2) == Some(&at) => {
                if to.castle() {
                    Pin::Castle
                } else {
                    Pin::Portal
                }
            }
            Marker::Spawn(EnemyKind::Duelist)
                if !world.player.owned.contains(&SwordId::LuaPartida) =>
            {
                Pin::Duel
            }
            _ => match marker.boss()? {
                EnemyKind::Bragar if flags.bragar => Pin::Beaten,
                EnemyKind::Akane if flags.akane => Pin::Beaten,
                EnemyKind::Murasaki if flags.murasaki => Pin::Beaten,
                _ => Pin::Boss,
            },
        })
    };
    known
        .filter_map(|(m, at)| pin(*m, *at).map(|p| (p, *at)))
        .collect()
}

/// Se o jogador já sabe o que este sinal é, mesmo sem nenhum no mapa agora.
fn met(world: &World, pin: Pin) -> bool {
    let flags = &world.flags;
    match pin {
        Pin::You => true,
        Pin::Chest => flags.chests.contains(&true),
        Pin::Stone => flags.stone,
        Pin::Duel => world.player.owned.contains(&SwordId::LuaPartida),
        Pin::Boss => flags.bragar || flags.akane || flags.murasaki,
        _ => false,
    }
}

/// O nome do lugar onde o jogador está.
fn place(world: &World, region: Region) -> &'static str {
    let at = world.player.pos;
    let fires = world.map.markers().iter().filter_map(|(m, p)| match m {
        Marker::Campfire(n) => Some((*n, (*p - at).length())),
        _ => None,
    });
    let fire = fires.min_by(|a, b| a.1.total_cmp(&b.1)).map(|(n, _)| n);
    match region {
        _ if world.map.arena_of(at) == Some(EnemyKind::Akane) => "Trono de Akane",
        _ if world.map.arena_of(at) == Some(EnemyKind::Bragar) => "Trono de Bragar",
        _ if world.map.arena_of(at) == Some(EnemyKind::Murasaki) => "Trono de Murasaki",
        Region::Forge => "Fortaleza da Forja",
        Region::Palace => "Palácio Carmesim",
        Region::Nest => "Ninho de Escamas",
        Region::Swamp => "Pântano de Murasaki",
        Region::Garden if fire == Some(5) => "Bosque Rubro",
        Region::Garden => "Jardim Carmesim",
        Region::Forest if fire == Some(4) => "Campina dos Uivos",
        Region::Forest => "Floresta",
        Region::Village => "Vila do ferreiro",
        Region::Cemetery => "Cemitério",
        Region::Ruins => "Ruínas",
        Region::Arena => "Portões da Fortaleza",
    }
}

/// O mapa inteiro, pintado uma vez na abertura.
pub struct Atlas {
    texture: Texture2D,
    /// Unidades de tela por bloco.
    scale: f32,
}

impl Atlas {
    pub fn new(map: &Map, scenery: &Scenery) -> Self {
        let texture = Texture2D::from_image(&paint(map, scenery));
        texture.set_filter(FilterMode::Nearest);
        let scale = (PLACE.w / map.w as f32).min(PLACE.h / map.h as f32);
        Atlas { texture, scale }
    }

    pub fn draw(&self, session: &Session, scenery: &Scenery, font: &Font, sprites: &Sprites) {
        let world = &session.world;
        waves();
        font.draw("Mapa", 8.0, 1.0, GOLD);
        let share = format!("Explorado {}%", (world.seen.share() * 100.0).floor());
        font.draw(&share, 312.0 - font.width(&share) as f32, 1.0, FADED);
        sprites.frame(PANEL, Rect::new(1.0, 14.0, 218.0, 130.0), WHITE);
        sprites.frame(PANEL, Rect::new(LEGEND, 14.0, 99.0, 150.0), WHITE);
        sprites.frame(PANEL, Rect::new(1.0, 145.0, 218.0, 19.0), WHITE);

        let size = vec2(world.map.w as f32, world.map.h as f32) * self.scale;
        let corner = PLACE.point() + (PLACE.size() - size) / 2.0;
        draw_rectangle(PLACE.x, PLACE.y, PLACE.w, PLACE.h, FOG);
        let params = DrawTextureParams {
            dest_size: Some(size),
            ..Default::default()
        };
        draw_texture_ex(&self.texture, corner.x, corner.y, WHITE, params);
        fog(&world.seen, corner, self.scale * PATCH as f32);

        let on_map = |p: Pos| corner + vec2(p.x, p.y) / TILE * self.scale;
        let stamp = |pin: Pin, at: Vec2, tint: Color| {
            let look = Look {
                tint,
                ..Look::default()
            };
            sprites.draw(Sheet::Pins, pin as u32, (at.x - 4.0, at.y - 4.0), look);
        };
        let pins = pins(world);
        // O próximo castelo chama com um anel que abre e some.
        let goal = way(world).and_then(|marker| {
            let doors = world.map.find(marker);
            doors.get(doors.len() / 2).copied()
        });
        if let Some(at) = goal.map(on_map) {
            let t = (get_time() as f32 * 0.8).fract();
            let ring = Color { a: 1.0 - t, ..GOLD };
            draw_circle_lines(at.x, at.y, 4.0 + t * 7.0, 1.0, ring);
        }
        for (pin, at) in &pins {
            // A fogueira ainda apagada aparece escura.
            let dark = world.map.markers().iter().any(
                |(m, p)| matches!(m, Marker::Campfire(n) if !world.fire_lit(*n)) && p == at,
            );
            let tint = if dark { Color::new(0.45, 0.42, 0.55, 1.0) } else { WHITE };
            stamp(*pin, on_map(*at), tint);
        }
        // O jogador é uma seta que aponta para o lugar exato, e pula para chamar o olho.
        let at = on_map(world.player.pos);
        let hop = (get_time() as f32 * 5.0).sin().abs() * 2.0;
        draw_circle(at.x, at.y, 1.5, DARK);
        draw_circle(at.x, at.y, 1.0, WHITE);
        stamp(Pin::You, at - vec2(0.0, 5.0 + hop), WHITE);

        let region = scenery.region(world.player.pos.x, world.player.pos.y);
        let here = place(world, region);
        let goal = next_castle(world);
        let goal = goal.filter(|goal| *goal != world.place);
        if let Some(goal) = goal {
            font.draw(here, 7.0, 147.0, PAPER);
            let goal = format!("→ {}", castle_name(goal));
            font.draw(&goal, 213.0 - font.width(&goal) as f32, 147.0, GOLD);
        } else {
            font.centered(here, 110.0, 147.0, PAPER);
        }
        for (i, pin) in Pin::LEGEND.into_iter().enumerate() {
            let y = 17.0 + i as f32 * 12.1;
            let known = pins.iter().any(|(p, _)| *p == pin) || met(world, pin);
            let tint = if known {
                WHITE
            } else {
                Color::new(0.0, 0.0, 0.0, 0.5)
            };
            stamp(pin, vec2(LEGEND + 12.0, y + 7.0), tint);
            let (name, color) = if known {
                (pin.name(), PAPER)
            } else {
                ("???", FADED)
            };
            font.draw(name, LEGEND + 21.0, y, color);
        }
        hint(font, "M fechar");
    }
}

/// Cobre o que ainda não foi visto. Perto da borda, a névoa é mais fina.
fn fog(seen: &Seen, corner: Vec2, side: f32) {
    let (w, h) = seen.size();
    for row in 0..h as i32 {
        let y = corner.y + row as f32 * side;
        let mut col = 0;
        while col < w as i32 {
            let x = corner.x + col as f32 * side;
            if seen.patch(col, row) {
                let around = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                if !around.iter().all(|(dx, dy)| seen.patch(col + dx, row + dy)) {
                    draw_rectangle(x, y, side, side, Color { a: 0.5, ..FOG });
                }
                col += 1;
                continue;
            }
            let start = col;
            while col < w as i32 && !seen.patch(col, row) {
                col += 1;
            }
            draw_rectangle(x, y, (col - start) as f32 * side, side, FOG);
        }
    }
}

/// A cor de cada bloco, com um leve grão para não ficar chapado.
fn paint(map: &Map, scenery: &Scenery) -> Image {
    let (w, h) = (map.w as i32, map.h as i32);
    let mut image = Image::gen_image_color((w * PX) as u16, (h * PX) as u16, BLACK);
    for y in 0..h * PX {
        for x in 0..w * PX {
            let (col, row) = (x / PX, y / PX);
            let middle = pos(col as f32 + 0.5, row as f32 + 0.5) * TILE;
            let region = scenery.region(middle.x, middle.y);
            let grain = scatter(x, y) % 8;
            let rgb = tile_color(map.tile(col, row), region, grain);
            // A parte de cima de árvores e paredes pega a luz.
            let tall = matches!(map.tile(col, row), Tile::Tree | Tile::Wall | Tile::Roof);
            let light = if tall && y % PX == 0 { 1.12 } else { 1.0 };
            let part = |shift: u32| {
                let v = f32::from((rgb >> shift) as u8) * light * (0.97 + grain as f32 * 0.01);
                (v / 255.0).min(1.0)
            };
            let color = Color::new(part(16), part(8), part(0), 1.0);
            image.set_pixel(x as u32, y as u32, color);
        }
    }
    image
}

fn tile_color(tile: Tile, region: Region, grain: u32) -> u32 {
    let garden = region == Region::Garden;
    if let Region::Forge | Region::Palace = region {
        let forge = region == Region::Forge;
        return match tile {
            Tile::Path => {
                if forge {
                    0xb0483a
                } else {
                    0xc0304c
                }
            }
            Tile::Water if forge => 0xff9a36,
            Tile::Water => 0x7a1534,
            Tile::Floor | Tile::Grass if forge => 0x6e5c66,
            Tile::Floor | Tile::Grass => 0xb59fb0,
            Tile::Gate | Tile::Seal(_) => 0xffdf74,
            Tile::Lantern => 0xffdf74,
            _ if forge => 0x2a2030,
            _ => 0x46122c,
        };
    }
    if matches!(region, Region::Swamp | Region::Nest) {
        return match tile {
            Tile::Tree if grain == 0 => 0x9a68cf,
            Tile::Tree => 0x43246e,
            Tile::Grass => 0x3c6b58,
            Tile::Path | Tile::Bridge => 0x9a80b4,
            Tile::Floor => 0x645c92,
            Tile::Water => 0x4fc24a,
            Tile::Shallow => 0x3c9a52,
            Tile::Torii | Tile::Post => 0xe9dcbf,
            Tile::Lantern => 0xe8ffb0,
            Tile::Seal(_) => 0xffdf74,
            Tile::Veil(_) | Tile::Gate => 0xa678e2,
            _ => 0x2a1c4c,
        };
    }
    match tile {
        Tile::Grass if garden => 0x8a7698,
        Tile::Grass => match region {
            Region::Cemetery => 0x4f7a78,
            Region::Ruins | Region::Arena => 0x6d9a72,
            _ => 0x6fb558,
        },
        Tile::Tree if garden && grain == 0 => 0xe24a55,
        Tile::Tree if garden => 0xa3263a,
        Tile::Tree if grain == 0 => 0x4c9a50,
        Tile::Tree if region == Region::Cemetery => 0x24504f,
        Tile::Tree => 0x2a6b4a,
        Tile::Path | Tile::Torii if garden => 0xd8c4d4,
        Tile::Path | Tile::Torii => 0xe8cf98,
        Tile::Floor if garden => 0x73708f,
        Tile::Floor => 0xa9aebf,
        Tile::Bridge => 0xb87850,
        Tile::Shallow => 0x3c9a52,
        Tile::Seal(_) => 0xffdf74,
        Tile::Gate | Tile::Post => 0xd93a48,
        Tile::Veil(_) => 0x8459c4,
        Tile::Water if garden => 0x7a1534,
        Tile::Water => 0x3a78d0,
        Tile::Wall if garden => 0x7a2a48,
        Tile::Wall if region == Region::Arena => 0x3a2c3a,
        Tile::Wall => 0x5e6288,
        Tile::Roof => 0x3f5488,
        Tile::House | Tile::Door => 0xcf9a68,
        Tile::Grave => 0xc3c4da,
        Tile::Fence => 0xa66d4c,
        Tile::Lantern => 0xffdf74,
    }
}

#[cfg(test)]
mod tests {
    use laminas_core::data::ClassId;

    use super::*;

    fn world() -> World {
        let root = crate::root();
        let (data, lands) = (
            crate::load_data(&root).unwrap(),
            crate::load_lands(&root).unwrap(),
        );
        World::new_game(data, lands, ClassId::Ronin, 1)
    }

    fn has(world: &World, pin: Pin) -> bool {
        pins(world).iter().any(|(p, _)| *p == pin)
    }

    #[test]
    fn places_only_show_up_after_being_seen() {
        let mut world = world();
        world.travel(Place::Road, &mut Vec::new());
        for hidden in [Pin::Stone, Pin::Duel, Pin::Den, Pin::Castle, Pin::Shrine] {
            assert_eq!(has(&world, hidden), hidden == Pin::Castle, "{hidden:?}");
        }
        world.travel(Place::Graveyard, &mut Vec::new());
        assert!(!has(&world, Pin::Den));
        world.seen.look(world.map.first(Marker::Den(0)).unwrap());
        assert!(has(&world, Pin::Den));
        world.travel(Place::Outskirts, &mut Vec::new());
        assert!(!has(&world, Pin::Stone));
        world.seen.look(world.map.first(Marker::Stone).unwrap());
        assert!(has(&world, Pin::Stone));
        world.flags.stone = true;
        assert!(!has(&world, Pin::Stone));
        assert!(met(&world, Pin::Stone) && !met(&world, Pin::Chest));
        world.travel(Place::Forge, &mut Vec::new());
        assert!(!has(&world, Pin::Boss));
        world.seen.look(world.map.first(Marker::Arena).unwrap());
        assert!(has(&world, Pin::Boss));
        world.flags.bragar = true;
        assert!(has(&world, Pin::Beaten) && !has(&world, Pin::Boss));
    }

    #[test]
    fn what_the_villagers_tell_goes_to_the_map() {
        let mut world = world();
        world.flags.told[0] = true;
        assert!(!has(&world, Pin::Chest), "os baús ficam na Floresta");
        world.travel(Place::Thicket, &mut Vec::new());
        assert!(has(&world, Pin::Chest));
        world.travel(Place::Outskirts, &mut Vec::new());
        assert!(!has(&world, Pin::Stone) && !has(&world, Pin::Duel));
        world.flags.told[1] = true;
        assert!(has(&world, Pin::Stone));
        world.travel(Place::Graveyard, &mut Vec::new());
        assert!(has(&world, Pin::Duel));
    }

    #[test]
    fn the_map_leads_to_one_castle_at_a_time() {
        let mut world = world();
        let exit = |to| Some(Marker::Exit(to));
        assert_eq!(way(&world), exit(Place::Edge));
        world.flags.midway = true;
        assert_eq!(way(&world), exit(Place::Outskirts));
        for (here, to) in [
            (Place::Edge, Place::Thicket),
            (Place::Thicket, Place::Grove),
            (Place::Grove, Place::Heart),
            (Place::Heart, Place::Outskirts),
            (Place::Outskirts, Place::Road),
            (Place::Road, Place::Forge),
        ] {
            world.travel(here, &mut Vec::new());
            assert_eq!(way(&world), exit(to));
        }
        world.travel(Place::Forge, &mut Vec::new());
        assert_eq!(way(&world), None);
        world.flags.bragar = true;
        assert_eq!(way(&world), exit(Place::Road));
        world.travel(Place::Road, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Outskirts));
        world.travel(Place::Outskirts, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Village));
        world.travel(Place::Village, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Crimson));
        world.travel(Place::Crimson, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Palace));
        world.flags.akane = true;
        world.travel(Place::Village, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Swamp));
        world.travel(Place::Swamp, &mut Vec::new());
        assert_eq!(way(&world), exit(Place::Nest));
        // Com os três vencidos, o mapa não chama para lugar nenhum.
        world.flags.murasaki = true;
        assert_eq!(way(&world), None);
    }

    #[test]
    fn every_place_has_its_name() {
        let mut world = world();
        let font = crate::font::for_tests();
        for (land, marker, name) in [
            (Place::Village, Marker::Start, "Vila do ferreiro"),
            (Place::Thicket, Marker::Chest(0), "Floresta"),
            (Place::Outskirts, Marker::Stone, "Ruínas"),
            (
                Place::Road,
                Marker::Exit(Place::Forge),
                "Portões da Fortaleza",
            ),
            (Place::Crimson, Marker::Campfire(3), "Jardim Carmesim"),
            (Place::Howling, Marker::Campfire(4), "Campina dos Uivos"),
            (Place::Crimson, Marker::Campfire(5), "Bosque Rubro"),
            (Place::Graveyard, Marker::Spawn(EnemyKind::Duelist), "Cemitério"),
            (Place::Forge, Marker::Campfire(8), "Fortaleza da Forja"),
            (Place::Forge, Marker::Arena, "Trono de Bragar"),
            (Place::Palace, Marker::Campfire(9), "Palácio Carmesim"),
            (Place::Palace, Marker::Clearing, "Trono de Akane"),
            (Place::Nest, Marker::Throne, "Trono de Murasaki"),
        ] {
            world.travel(land, &mut Vec::new());
            let scenery = Scenery::new(&world.map);
            world.player.pos = world.map.first(marker).unwrap();
            let at = world.player.pos;
            assert_eq!(place(&world, scenery.region(at.x, at.y)), name);
            // Cabe ao lado do nome do próximo castelo.
            let goal = font.width("→ Fortaleza da Forja");
            assert!(font.width(name) + goal <= 200, "{name}");
        }
        for pin in Pin::LEGEND {
            assert!(font.width(pin.name()) <= 74, "{}", pin.name());
        }
    }
}
