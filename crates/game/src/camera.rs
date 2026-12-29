use crate::sprites::DENSITY;

/// Tamanho interno da tela, em pixels do jogo. A imagem tem o dobro disso de cada lado.
pub const VIEW_W: f32 = 320.0;
pub const VIEW_H: f32 = 180.0;

/// Ampliação e canto da imagem na janela. Ela cresce até encostar em dois lados, para a tela cheia
/// não ter moldura em volta; `sharp` cuida das ampliações quebradas.
pub fn fit(window_w: f32, window_h: f32) -> (f32, f32, f32) {
    let (w, h) = (VIEW_W * DENSITY, VIEW_H * DENSITY);
    let scale = (window_w / w).min(window_h / h).max(0.1);
    let margin = |window: f32, view: f32| ((window - view * scale) / 2.0).floor();
    (scale, margin(window_w, w), margin(window_h, h))
}

/// Em quantas vezes ampliar antes de ajustar ao tamanho da janela. Uma ampliação quebrada direta
/// deixaria uns pixels mais largos que os outros. `None` quando ela já é inteira.
pub fn sharp(scale: f32) -> Option<f32> {
    const MOST: f32 = 8.0;
    ((scale - scale.round()).abs() > 0.001).then(|| scale.ceil().min(MOST))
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
    fn the_picture_touches_two_sides_of_any_window_and_stays_centered() {
        assert_eq!(fit(1280.0, 720.0), (2.0, 0.0, 0.0));
        // Um MacBook Air em tela cheia: a largura toda, com faixas só em cima e embaixo.
        let (scale, x, y) = fit(2940.0, 1912.0);
        assert_eq!((scale * 640.0).round(), 2940.0);
        assert_eq!((x, y), (0.0, 129.0));
        // Em uma tela larga demais, as faixas vão para os lados.
        assert_eq!(fit(3440.0, 1440.0), (4.0, 440.0, 0.0));
        assert!(fit(0.0, 0.0).0 > 0.0, "janela minimizada não quebra a conta");
    }

    #[test]
    fn only_a_broken_scale_needs_the_sharp_step() {
        assert_eq!(sharp(4.0), None);
        assert_eq!(sharp(4.59), Some(5.0));
        assert_eq!(sharp(0.5), Some(1.0));
        assert_eq!(sharp(11.3), Some(8.0), "nem em telas enormes a cópia passa de oito vezes");
    }
}
