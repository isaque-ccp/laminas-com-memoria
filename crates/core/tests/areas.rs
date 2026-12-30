use std::time::{Duration, Instant};

use laminas_core::areas::Pieces;
use laminas_core::data::EnemyKind;
use laminas_core::lands::Place;
use laminas_core::map::{Map, Marker, Tile, TILE, tile_of};
use laminas_core::math::{Vec2, vec2};

fn pieces() -> Pieces {
    Pieces::parse(include_str!("../../../data/pieces.txt")).unwrap()
}

// Uma só busca por mapa, mesmo quando há dezenas de inimigos.
fn visit(map: &Map, start: Vec2, avoid: Option<Vec2>) -> Vec<bool> {
    let mut seen = vec![false; map.w * map.h];
    let mut stack = vec![tile_of(start)];
    while let Some((x, y)) = stack.pop() {
        if map.solid(x, y) { continue; }
        if let Some(p) = avoid {
            let (cx, cy) = tile_of(p);
            if (cx - x).abs() <= 9 && (cy - y).abs() <= 2 { continue; }
        }
        let i = y as usize * map.w + x as usize;
        if seen[i] { continue; }
        seen[i] = true;
        stack.extend([(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
    }
    seen
}

fn check(mut map: Map) {
    use Marker::*;
    let place = map.place();
    let fire = place.fires().unwrap().map(|n| map.first(Campfire(n)).unwrap());
    let mut safe = fire.to_vec();
    for &dest in place.doors() {
        let row = map.find(Exit(dest));
        assert!((3..=4).contains(&row.len()));
        assert!(row.windows(2).all(|p| p[1] - p[0] == vec2(TILE, 0.0)));
        let mid = row[row.len() / 2];
        let above = mid - vec2(0.0, TILE);
        let arrival = if map.solid_at(above) { mid + vec2(0.0, TILE) } else { above };
        assert!(!map.solid_at(arrival));
        if dest == place.doors()[0] || (place == Place::Outskirts && dest == Place::Heart) {
            assert!((arrival - fire[0]).length() < 3.0 * TILE && map.clear(arrival, fire[0]));
        }
        safe.push(arrival);
    }
    let start = safe[2];
    if !place.optional() {
        let end = *safe.last().unwrap();
        assert!((end - start).length() > 150.0 * TILE);
        assert!((fire[1] - (start + end) * 0.5).length() < 45.0 * TILE);
    }
    if place == Place::Heart {
        let boss = map.first(Champion(EnemyKind::Stag)).unwrap();
        let seen = visit(&map, start, None);
        let reached = |p| {
            let (x, y) = tile_of(p);
            seen[y as usize * map.w + x as usize]
        };
        assert!(reached(boss));
        for p in map.find(Exit(Place::Outskirts)) {
            assert!(map.veiled(p) && !reached(p));
        }
    }
    map.open_all();
    if place == Place::Heart {
        let bypass = visit(&map, start, map.first(Champion(EnemyKind::Stag)));
        let (x, y) = tile_of(map.first(Exit(Place::Outskirts)).unwrap());
        assert!(!bypass[y as usize * map.w + x as usize], "atalho por fora da clareira");
    }
    let seen = visit(&map, start, None);
    for marker in place.must() {
        assert!(map.first(marker).is_some(), "{place:?} sem {marker:?}");
    }
    for n in 0..if place == Place::Foundry { 4 } else { 3 } {
        let p = map.first(Horde(n)).unwrap();
        let (x, y) = tile_of(p);
        for dy in -16..=16 {
            for dx in -16..=16 {
                let d = dx * dx + dy * dy;
                if d <= 36 { assert!(!map.solid(x + dx, y + dy)); }
                if d < 256 { assert_ne!(map.tile(x + dx, y + dy), Tile::Path, "{place:?} {} {x},{y} + {dx},{dy}", map.seed()); }
            }
        }
        assert!(safe.iter().all(|q| (*q - p).length() > 16.0 * TILE));
    }
    use EnemyKind::*;
    let kinds: &[_] = match place {
        Place::Edge => &[Slime, Boar], Place::Thicket | Place::Grove => &[Slime, Wolf, Boar],
        Place::Howling => &[Wolf], Place::Heart => &[Wolf, Skeleton, Boar],
        Place::Outskirts => &[Skeleton, BoneArcher], Place::Graveyard => &[Skeleton, Duelist, BoneArcher],
        Place::Road => &[Guard, Skeleton, BoneArcher, Lantern], Place::Foundry => &[Guard, Lantern],
        _ => unreachable!(),
    };
    for &kind in kinds { assert!(map.first(Spawn(kind)).is_some()); }
    for &(marker, p) in map.markers() {
        if let Spawn(kind) = marker { assert!(kinds.contains(&kind)); }
        let (x, y) = tile_of(p);
        let i = y as usize * map.w + x as usize;
        let reached = match marker {
            Sign(_) | Campfire(_) | Shrine(_) | Chest(_) | Den(_) | Stone =>
                seen[i - 1] || seen[i + 1] || seen[i - map.w] || seen[i + map.w],
            _ => seen[i],
        };
        assert!(reached, "{place:?} {} {marker:?} em {x},{y}", map.seed());
        if let Champion(_) = marker { assert_eq!(map.den_near(p), Some(0)); }
        if matches!(marker, Spawn(_) | Champion(_)) {
            assert!(safe.iter().all(|q| (*q - p).length() > 12.0 * TILE), "{place:?} {} {marker:?} {x},{y}", map.seed());
        }
    }
}

#[test]
fn thousand_maps_per_area() {
    let pieces = pieces();
    let mut total = Duration::ZERO;
    let mut worst = (Duration::ZERO, Place::Edge, 0);
    let mut confirmed = Duration::ZERO;
    for place in Place::AREAS {
        for seed in 1..=1000 {
            let now = Instant::now();
            let map = pieces.draw(place, seed);
            let elapsed = now.elapsed();
            total += elapsed;
            if elapsed > worst.0 { worst = (elapsed, place, seed); }
            // Se a máquina estiver ocupada, meça de novo a mesma semente.
            // O pior tempo bruto continua no relatório, mesmo se o pico não se repetir.
            let mut best = elapsed;
            if elapsed >= Duration::from_millis(5) {
                for _ in 0..2 {
                    let now = Instant::now();
                    let repeat = pieces.draw(place, seed);
                    best = best.min(now.elapsed());
                    assert_eq!(map.markers(), repeat.markers());
                }
            }
            confirmed = confirmed.max(best);
            assert_eq!((map.place(), map.seed()), (place, seed));
            check(map);
        }
    }
    println!("9 mil mapas: média {:?}, pior {:?}, após repetir os picos {confirmed:?}", total / 9000, worst);
    assert!(confirmed < Duration::from_millis(50));
}

#[test]
fn same_seed_same_map() {
    let pieces = pieces();
    for place in Place::AREAS {
        let a = pieces.draw(place, 42);
        let b = pieces.draw(place, 42);
        let c = pieces.draw(place, 43);
        assert_eq!(a.markers(), b.markers());
        assert_ne!(a.markers(), c.markers());
        for y in 0..a.h as i32 {
            for x in 0..a.w as i32 {
                assert_eq!(a.tile(x, y), b.tile(x, y));
                if x.min(y) < 3 || x >= a.w as i32 - 3 || y >= a.h as i32 - 3 {
                    assert!(a.solid(x, y));
                }
            }
        }
    }
}

#[test]
#[ignore]
fn print_map() {
    let pieces = pieces();
    let seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(42);
    for place in Place::AREAS {
        let map = pieces.draw(place, seed);
        println!("{place:?} {seed}");
        let mut cells: Vec<_> = (0..map.w * map.h).map(|i| {
            match map.tile((i % map.w) as i32, (i / map.w) as i32) {
                Tile::Grass => '.', Tile::Floor => '_', Tile::Path => ':', Tile::Tree => 'T',
                Tile::Wall => '#', Tile::Water => '~', Tile::Lantern => 'i', Tile::Grave => 'x',
                Tile::Fence => 'f', Tile::Post => 'I', Tile::Torii => '^', Tile::Bridge => '=',
                _ => '?',
            }
        }).collect();
        for &(m, p) in map.markers() {
            let (x, y) = tile_of(p);
            cells[y as usize * map.w + x as usize] = match m {
                Marker::Exit(_) => '!', Marker::Horde(_) => 'H', Marker::Champion(_) => 'C',
                Marker::Spawn(_) => 's', Marker::Campfire(_) => 'A', Marker::Den(_) => 'D',
                Marker::Sign(_) => '3', Marker::Shrine(_) => 'm', Marker::Chest(_) => 'b',
                Marker::Stone => 'P', _ => '?',
            };
        }
        for row in cells.chunks(map.w) { println!("{}", row.iter().collect::<String>()); }
    }
}
