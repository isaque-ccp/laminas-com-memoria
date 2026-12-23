//! Todas as folhas do jogo, com o nome do arquivo sem extensão.

use crate::ink::Sheet;
use crate::{figure, foes, font, gleam, land, scenes, souls};

pub fn all() -> Vec<(&'static str, Sheet)> {
    vec![
        ("player", figure::player()),
        ("people", figure::people()),
        ("slime", foes::slime()),
        ("wolf", foes::wolf()),
        ("skeleton", foes::skeleton()),
        ("duelist", foes::duelist()),
        ("bragar", foes::bragar()),
        ("swords", foes::swords()),
        ("ground", land::ground()),
        ("water", land::water()),
        ("walls", land::walls()),
        ("house", land::house()),
        ("trees", land::trees()),
        ("decor", land::decor()),
        ("props", land::props()),
        ("torii", land::torii()),
        ("fx", gleam::fx()),
        ("hit", gleam::hit()),
        ("slash", gleam::slash()),
        ("thrust", gleam::thrust()),
        ("quake", gleam::quake()),
        ("digits", gleam::digits()),
        ("light", gleam::light()),
        ("haze", gleam::haze()),
        ("ui", gleam::ui()),
        ("souls", souls::souls()),
        ("works", souls::works()),
        ("title", scenes::title()),
        ("portraits", scenes::portraits()),
        ("font", font::font()),
    ]
}
