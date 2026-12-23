/// Tamanho interno da tela, em pixels do jogo.
pub const VIEW_W: f32 = 320.0;
pub const VIEW_H: f32 = 180.0;

/// Ampliação e canto da imagem na janela. A ampliação é sempre um número inteiro.
pub fn fit(window_w: f32, window_h: f32) -> (f32, f32, f32) {
    let scale = (window_w / VIEW_W).min(window_h / VIEW_H).floor().max(1.0);
    let margin = |window: f32, view: f32| ((window - view * scale) / 2.0).floor();
    (scale, margin(window_w, VIEW_W), margin(window_h, VIEW_H))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_grows_only_in_whole_multiples_and_stays_centered() {
        assert_eq!(fit(1280.0, 720.0), (4.0, 0.0, 0.0));
        assert_eq!(fit(1300.0, 800.0), (4.0, 10.0, 40.0));
        assert_eq!(fit(959.0, 2000.0), (2.0, 159.0, 820.0));
        assert_eq!(
            fit(200.0, 100.0).0,
            1.0,
            "janela minúscula não some com o jogo"
        );
    }
}
