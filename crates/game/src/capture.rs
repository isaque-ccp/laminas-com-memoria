//! Joga um roteiro gravado e salva fotos da tela, para conferir o jogo sem jogar.

use std::path::PathBuf;

use laminas_core::input::Input;

/// Uma linha do roteiro.
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// Repete os comandos por alguns passos. Toques valem só no primeiro.
    Steps(u32, Input),
    Photo(String),
}

/// Pasta das fotos e roteiro, vindos da linha de comando.
pub struct Capture {
    pub dir: PathBuf,
    pub cues: Vec<Cue>,
}

impl Capture {
    /// Lê `--captura <pasta> --roteiro <arquivo>`. Sem `--captura`, o jogo abre normalmente.
    pub fn from_args(args: &[String]) -> Result<Option<Capture>, String> {
        let value = |flag: &str| {
            let at = args.iter().position(|a| a == flag)?;
            args.get(at + 1).cloned()
        };
        let Some(dir) = value("--captura") else {
            return Ok(None);
        };
        let script = value("--roteiro").ok_or("--captura precisa de --roteiro <arquivo>")?;
        let text = std::fs::read_to_string(&script).map_err(|e| format!("{script}: {e}"))?;
        std::fs::create_dir_all(&dir).map_err(|e| format!("{dir}: {e}"))?;
        Ok(Some(Capture {
            dir: dir.into(),
            cues: parse(&text)?,
        }))
    }
}

pub fn parse(text: &str) -> Result<Vec<Cue>, String> {
    let mut cues = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut words = line.split('#').next().unwrap_or("").split_whitespace();
        let Some(first) = words.next() else { continue };
        let fail = |what: &str| format!("roteiro, linha {}: {what}", i + 1);
        if first == "foto" {
            cues.push(Cue::Photo(
                words
                    .next()
                    .ok_or_else(|| fail("falta o nome da foto"))?
                    .into(),
            ));
            continue;
        }
        let steps = first
            .parse()
            .map_err(|_| fail(&format!("\"{first}\" não é um número")))?;
        let mut input = Input::default();
        for word in words {
            match word {
                "direita" => input.mv.x = 1.0,
                "esquerda" => input.mv.x = -1.0,
                "baixo" => input.mv.y = 1.0,
                "cima" => input.mv.y = -1.0,
                "leve" => input.light = true,
                "pesado" => input.heavy = true,
                "esquiva" => input.dodge = true,
                _ => return Err(fail(&format!("não conheço \"{word}\""))),
            }
        }
        cues.push(Cue::Steps(steps, input));
    }
    Ok(cues)
}

#[cfg(test)]
mod tests {
    use laminas_core::math::vec2;

    use super::*;

    #[test]
    fn a_script_becomes_steps_and_photos() {
        let script = "# comentário\n2 direita baixo\n1 leve\nfoto golpe\n3\n";
        let actions = parse(script).unwrap();
        assert_eq!(actions.len(), 4);
        let Cue::Steps(2, walk) = &actions[0] else {
            panic!("{:?}", actions[0])
        };
        assert_eq!(walk.mv, vec2(1.0, 1.0));
        assert!(matches!(&actions[1], Cue::Steps(1, i) if i.light));
        assert_eq!(actions[2], Cue::Photo("golpe".into()));
        assert_eq!(actions[3], Cue::Steps(3, Default::default()));
    }

    #[test]
    fn an_unknown_word_is_reported_with_its_line() {
        let err = parse("1 leve\n4 pular\n").unwrap_err();
        assert!(err.contains("linha 2") && err.contains("pular"), "{err}");
    }
}
