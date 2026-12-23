//! Efeitos sonoros simples, feitos de tons e ruído.

use std::f32::consts::TAU;

pub const RATE: u32 = 22_050;
/// Volume máximo, com folga para vários sons juntos.
pub const PEAK: f32 = 0.7;

/// Ruído que se repete a cada geração.
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
}

/// Monta um som de `seconds`. `wave` recebe o tempo, de 0 a 1, e um ruído.
fn render(seconds: f32, mut wave: impl FnMut(f32, f32, &mut Noise) -> f32) -> Vec<i16> {
    let total = (seconds * RATE as f32) as usize;
    let mut noise = Noise(0x5eed);
    let raw: Vec<f32> = (0..total)
        .map(|i| {
            let part = i as f32 / total as f32;
            // Começo e fim suaves, para não estalar.
            let edge = (i as f32 / 40.0).min((total - i) as f32 / 200.0).min(1.0);
            wave(i as f32 / RATE as f32, part, &mut noise) * edge
        })
        .collect();
    let loudest = raw.iter().fold(0.001_f32, |m, v| m.max(v.abs()));
    raw.iter()
        .map(|v| (v / loudest * PEAK * f32::from(i16::MAX)) as i16)
        .collect()
}

/// Tom que desliza de `from` a `to` hertz. Guarda a fase entre as amostras.
fn sweep(from: f32, to: f32) -> impl FnMut(f32) -> f32 {
    let mut phase = 0.0;
    move |part| {
        phase = (phase + (from + (to - from) * part) / RATE as f32) % 1.0;
        (phase * TAU).sin()
    }
}

fn swing() -> Vec<i16> {
    let mut low = 0.0;
    render(0.16, move |_, p, n| {
        // Vento: ruído que fica mais agudo e some.
        low += (n.next() - low) * (0.15 + 0.5 * p);
        low * (p * std::f32::consts::PI).sin()
    })
}

fn hit() -> Vec<i16> {
    let mut thump = sweep(190.0, 55.0);
    render(0.18, move |_, p, n| {
        thump(p) * (1.0 - p).powi(2) + n.next() * 0.6 * (1.0 - p).powi(8)
    })
}

fn block() -> Vec<i16> {
    render(0.28, |t, p, n| {
        let ring: f32 = [1240.0, 1873.0, 2710.0]
            .iter()
            .map(|f| (t * f * TAU).sin())
            .sum();
        ring * 0.3 * (1.0 - p).powi(3) + n.next() * 0.4 * (1.0 - p).powi(20)
    })
}

fn dodge() -> Vec<i16> {
    let mut low = 0.0;
    render(0.22, move |_, p, n| {
        low += (n.next() - low) * (0.30 - 0.22 * p);
        low * (1.0 - p)
    })
}

fn hurt() -> Vec<i16> {
    let mut tone = sweep(310.0, 90.0);
    render(0.26, move |_, p, n| {
        (tone(p).signum() * 0.4 + n.next() * 0.3) * (1.0 - p).powf(1.5)
    })
}

/// Notas em sequência, cada uma sumindo devagar.
fn tune(notes: &[f32], each: f32, tail: f32) -> Vec<i16> {
    render(each * notes.len() as f32 + tail, |t, _, _| {
        notes
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let since = t - i as f32 * each;
                if since < 0.0 {
                    return 0.0;
                }
                let tone = (since * f * TAU).sin() + 0.35 * (since * f * 2.0 * TAU).sin();
                tone * (-since * 7.0).exp()
            })
            .sum()
    })
}

/// Todos os sons, com o nome do arquivo sem extensão.
pub fn all() -> Vec<(&'static str, Vec<i16>)> {
    vec![
        ("swing", swing()),
        ("hit", hit()),
        ("block", block()),
        ("dodge", dodge()),
        ("hurt", hurt()),
        ("level_up", tune(&[523.3, 659.3, 784.0, 1046.5], 0.09, 0.40)),
        ("sword_found", tune(&[392.0, 587.3, 784.0], 0.14, 0.50)),
    ]
}

/// Um arquivo WAV de 16 bits, com um canal.
pub fn wav(samples: &[i16]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16_u32.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2_u16.to_le_bytes());
    out.extend(16_u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seven_sounds_are_short_audible_and_never_clip() {
        let names: Vec<_> = all().iter().map(|(name, _)| *name).collect();
        let expected = [
            "swing",
            "hit",
            "block",
            "dodge",
            "hurt",
            "level_up",
            "sword_found",
        ];
        assert_eq!(names, expected);
        for (name, samples) in all() {
            assert!(samples.len() < RATE as usize, "{name} dura mais de 1 s");
            let loudest = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
            assert!(loudest > 15_000, "{name} quase não se ouve");
            assert!(loudest < 25_000, "{name} alto demais");
            let ends = [samples[0], samples[samples.len() - 1]];
            assert!(ends.iter().all(|s| s.abs() < 1_500), "{name} estala");
        }
    }

    #[test]
    fn a_wav_has_a_correct_header_and_size() {
        let file = wav(&[1, -1, 300]);
        assert_eq!(file.len(), 44 + 6);
        assert_eq!((&file[0..4], &file[8..12]), (&b"RIFF"[..], &b"WAVE"[..]));
        let number = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
        assert_eq!((number(4), number(24), number(40)), (42, 22_050, 6));
        assert_eq!(&file[44..], [1, 0, 255, 255, 44, 1]);
    }
}
