mod common;

use common::*;
use laminas_core::data::ClassId;
use laminas_core::input::Input;
use laminas_core::lands::Place;
use laminas_core::map::{Marker, TILE};
use laminas_core::math::vec2;
use laminas_core::save::{from_text, to_text};
use laminas_core::world::World;

const FORTRESS: Marker = Marker::Exit(Place::Forge);

fn sees(w: &World, marker: Marker) -> bool {
    w.seen.at(w.map.first(marker).unwrap())
}

#[test]
fn a_new_game_only_knows_the_village() {
    let w = World::new_game(data(), all_lands(), ClassId::Ronin, 1);
    assert!(sees(&w, Marker::Start));
    assert!(!sees(&w, Marker::Exit(Place::Swamp)));
    assert!(w.seen.share() > 0.0 && w.seen.share() < 0.5);
    for place in Place::WORLDS {
        assert!(!w.visited(place), "{place:?}");
    }
}

#[test]
fn walking_reveals_what_the_screen_shows() {
    let mut w = game(ClassId::Ronin, 1);
    cross(&mut w, Place::Ruins);
    let stone = w.map.first(Marker::Stone).unwrap();
    w.player.pos = stone + vec2(0.0, TILE);
    for _ in 0..6 {
        w.step(&Input::default());
    }
    assert!(sees(&w, Marker::Stone));
    let from = w.player.pos;
    assert!(w.seen.at(from + vec2(8.0, 0.0) * TILE));
    assert!(!w.seen.at(from + vec2(13.0, 0.0) * TILE), "fora da tela");
    assert!(!w.seen.at(vec2(-5.0, -5.0)), "fora do mapa");
}

#[test]
fn what_was_seen_survives_the_save() {
    let mut w = game(ClassId::Knight, 3);
    cross(&mut w, Place::Ruins);
    let place = w.map.first(Marker::Stone).unwrap();
    w.seen.look(place);
    let mut after = from_text(&to_text(&w), data(), all_lands()).unwrap();
    cross(&mut after, Place::Ruins);
    assert!(sees(&after, Marker::Stone));
    assert!(!sees(&after, FORTRESS));
    cross(&mut after, Place::Village);
    // Abrir revela a volta da fogueira. Fora isso, nada muda de uma vez para a outra.
    let again = from_text(&to_text(&after), data(), all_lands()).unwrap();
    assert_eq!(again.seen, after.seen);
}

/// Tira do texto a lista do que foi visto, como nos jogos salvos antes do mapa.
fn before_the_map(text: &str) -> String {
    let start = text.find("    seen: [").unwrap();
    let end = start + text[start..].find("],\n").unwrap() + 3;
    format!("{}{}", &text[..start], &text[end..])
}

#[test]
fn strange_or_misfit_rows_never_break_a_save() {
    let w = game(ClassId::Knight, 3);
    let text = before_the_map(&to_text(&w));
    let rows = format!("[\"zz?f\", \"\", \"{}\"]", "f".repeat(500));
    let odd = text.trim_end().trim_end_matches(')').to_string() + &format!("    seen: {rows},\n)");
    let after = from_text(&odd, data(), all_lands()).unwrap();
    assert!(sees(&after, Marker::Campfire(0)), "a volta da fogueira");
}

#[test]
fn seeing_everything_is_one_hundred_percent() {
    let mut w = game(ClassId::Knight, 3);
    for y in (0..w.map.h).step_by(4) {
        for x in (0..w.map.w).step_by(4) {
            w.seen.look(vec2(x as f32, y as f32) * TILE);
        }
    }
    assert_eq!(w.seen.share(), 1.0);
}
