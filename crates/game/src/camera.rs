use crate::sprites::DENSITY;

/// Tamanho interno da tela, em pixels do jogo. A imagem tem o dobro disso de cada lado.
pub const VIEW_W: f32 = 320.0;
pub const VIEW_H: f32 = 180.0;

/// Ampliação e canto da imagem na janela. A ampliação é sempre um número inteiro.
pub fn fit(window_w: f32, window_h: f32) -> (f32, f32, f32) {
    let (w, h) = (VIEW_W * DENSITY, VIEW_H * DENSITY);
    let scale = (window_w / w).min(window_h / h).floor().max(1.0);
    let margin = |window: f32, view: f32| ((window - view * scale) / 2.0).floor();
    (scale, margin(window_w, w), margin(window_h, h))
}

/// Canto da vista, em pixels inteiros, com o jogador no meio e sem passar das bordas do mundo.
pub fn corner(player: (f32, f32), world: (f32, f32)) -> (f32, f32) {
    let along = |at: f32, view: f32, size: f32| {
        (at.round() - view / 2.0)
            .clamp(0.0, (size - view).max(0.0))
            .round()
    };
    (
        along(player.0, VIEW_W, world.0),
        along(player.1, VIEW_H, world.1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_follows_the_player_and_stops_at_the_edges() {
        let world = (2560.0, 1920.0);
        assert_eq!(corner((1000.4, 900.0), world), (840.0, 810.0));
        assert_eq!(corner((10.0, 20.0), world), (0.0, 0.0));
        assert_eq!(corner((2550.0, 1910.0), world), (2240.0, 1740.0));
        assert_eq!(corner((50.0, 50.0), (100.0, 100.0)), (0.0, 0.0));
    }

    #[test]
    fn the_picture_grows_only_in_whole_multiples_and_stays_centered() {
        assert_eq!(fit(1280.0, 720.0), (2.0, 0.0, 0.0));
        assert_eq!(fit(1300.0, 800.0), (2.0, 10.0, 40.0));
        assert_eq!(fit(959.0, 2000.0), (1.0, 159.0, 820.0));
        assert_eq!(
            fit(200.0, 100.0).0,
            1.0,
            "janela minúscula não some com o jogo"
        );
    }
}
