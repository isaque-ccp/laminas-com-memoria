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

/// Vento grave e longo, com um baque de pedra no fim.
fn swing_stone() -> Vec<i16> {
    let (mut low, mut thump) = (0.0, sweep(120.0, 46.0));
    render(0.30, move |_, p, n| {
        low += (n.next() - low) * (0.05 + 0.12 * p);
        let late = (p - 0.35).max(0.0) / 0.65;
        low * 1.6 * (p * std::f32::consts::PI).sin() + thump(p) * late * (1.0 - p) * 1.2
    })
}

/// Um zunido fino e curto.
fn swing_needle() -> Vec<i16> {
    let mut tone = sweep(1900.0, 3400.0);
    render(0.10, move |_, p, n| {
        tone(p) * 0.5 * (1.0 - p).powi(2) + n.next() * 0.3 * (1.0 - p).powi(4)
    })
}

/// Vento macio com um sino que fica.
fn swing_moon() -> Vec<i16> {
    let mut low = 0.0;
    render(0.34, move |t, p, n| {
        low += (n.next() - low) * (0.12 + 0.3 * p);
        let bell = (t * 1318.5 * TAU).sin() + 0.5 * (t * 1975.5 * TAU).sin();
        low * (p * std::f32::consts::PI).sin().powi(2) + bell * 0.16 * (1.0 - p).powi(2)
    })
}

/// Farfalhar de folhas com uma ponta seca.
fn swing_thorn() -> Vec<i16> {
    let mut tone = sweep(2500.0, 1500.0);
    render(0.14, move |t, p, n| {
        let rustle = n.next() * (t * 70.0 * TAU).sin().abs();
        (rustle * 0.6 + tone(p) * 0.35) * (1.0 - p).powi(2)
    })
}

/// Lâmina pesada em chamas.
fn swing_oath() -> Vec<i16> {
    let (mut low, mut roar) = (0.0, sweep(95.0, 150.0));
    render(0.34, move |t, p, n| {
        low += (n.next() - low) * 0.16;
        let crackle = if n.next() > 0.985 { 0.7 } else { 0.0 };
        let steel = (t * 740.0 * TAU).sin() * 0.12 * (1.0 - p).powi(2);
        (low * 1.3 + roar(p) * 0.45 + crackle) * (p * std::f32::consts::PI).sin() + steel
    })
}

/// Um degrau de força.
fn charge() -> Vec<i16> {
    let mut tone = sweep(150.0, 420.0);
    render(0.22, move |_, p, n| {
        (tone(p).signum() * 0.3 + tone(p) * 0.5 + n.next() * 0.08) * (1.0 - p)
    })
}

/// Vários estalos de linha, um atrás do outro.
fn burst() -> Vec<i16> {
    render(0.32, |t, p, n| {
        let snap = (t * 22.0).fract();
        let pluck = (t * (900.0 + (t * 22.0).floor() * 160.0) * TAU).sin();
        (n.next() * 0.6 + pluck * 0.7) * (1.0 - snap).powi(6) * (1.0 - p * 0.7)
    })
}

/// O chão se abrindo e a pedra subindo.
fn rise() -> Vec<i16> {
    let (mut low, mut deep) = (0.0, sweep(48.0, 92.0));
    render(0.55, move |t, p, n| {
        low += (n.next() - low) * 0.07;
        let grind = 0.6 + 0.4 * (t * 26.0 * TAU).sin();
        (low * 2.4 * grind + deep(p) * 0.7) * (1.0 - p).powf(0.8)
    })
}

/// Pedra partindo e pedaços caindo.
fn shatter() -> Vec<i16> {
    let mut thump = sweep(140.0, 40.0);
    let mut low = 0.0;
    render(0.50, move |t, p, n| {
        low += (n.next() - low) * 0.35;
        let falls = (1.0 - (t * 17.0).fract()).powi(4) * (1.0 - p);
        thump(p) * (1.0 - p).powi(3) + low * 1.4 * (1.0 - p).powi(6) + low * 0.8 * falls
    })
}

/// Raízes rangendo.
fn roots() -> Vec<i16> {
    let mut creak = sweep(180.0, 330.0);
    render(0.36, move |t, p, n| {
        let grip = (t * 31.0 * TAU).sin().max(0.0);
        (creak(p).signum() * 0.25 * grip + n.next() * 0.4 * grip) * (p * std::f32::consts::PI).sin()
    })
}

/// O ar prende a respiração e um sino responde.
fn perfect() -> Vec<i16> {
    let mut low = 0.0;
    render(0.60, move |t, p, n| {
        low += (n.next() - low) * 0.25;
        let breath = low * (1.0 - p * 3.0).max(0.0).powi(2);
        let bell = (t * 1046.5 * TAU).sin() + 0.6 * (t * 1568.0 * TAU).sin();
        let deep = (t * 130.8 * TAU).sin();
        breath + (bell * 0.35 + deep * 0.5) * (p * 8.0).min(1.0) * (1.0 - p).powi(2)
    })
}

/// Aço que atravessa e um baque fundo.
fn finish() -> Vec<i16> {
    let (mut thump, mut steel) = (sweep(170.0, 34.0), sweep(3200.0, 900.0));
    render(0.62, move |t, p, n| {
        let ring = (t * 987.8 * TAU).sin() * 0.22 * (1.0 - p).powi(2);
        let cut = (steel(p) * 0.35 + n.next() * 0.5) * (1.0 - p).powi(12);
        thump(p) * (1.0 - p).powi(3) + cut + ring
    })
}

/// Um rosnado curto, diferente dos golpes comuns.
fn trick() -> Vec<i16> {
    let mut tone = sweep(110.0, 240.0);
    render(0.26, move |t, p, n| {
        let shake = 0.6 + 0.4 * (t * 38.0 * TAU).sin();
        (tone(p).signum() * 0.35 * shake + n.next() * 0.2) * (p * std::f32::consts::PI).sin()
    })
}

/// O corte rebatido: metal claro que sobe.
fn give_back() -> Vec<i16> {
    let mut rise = sweep(620.0, 1500.0);
    render(0.34, move |t, p, n| {
        let ring = (t * 1760.0 * TAU).sin() + 0.5 * (t * 2637.0 * TAU).sin();
        (rise(p) * 0.4 + ring * 0.35) * (1.0 - p).powi(2) + n.next() * 0.4 * (1.0 - p).powi(18)
    })
}

/// O golpe da Última Gota: um corte molhado, com um pingo no fim.
fn swing_blood() -> Vec<i16> {
    let (mut low, mut drip) = (0.0, sweep(420.0, 980.0));
    render(0.28, move |_, p, n| {
        low += (n.next() - low) * (0.10 + 0.25 * (1.0 - p));
        let late = ((p - 0.55) / 0.45).max(0.0);
        low * 1.4 * (p * 1.6).min(1.0) * (1.0 - p)
            + drip(p) * 0.35 * (late * std::f32::consts::PI).sin()
    })
}

/// O golpe da Presa: uma estocada fina com um chiado no fim.
fn swing_fang() -> Vec<i16> {
    let (mut tone, mut low) = (sweep(1500.0, 2600.0), 0.0);
    render(0.20, move |t, p, n| {
        low += (n.next() - low) * 0.55;
        let hiss = low * (t * 52.0 * TAU).sin().abs() * (p * std::f32::consts::PI).sin();
        tone(p) * 0.35 * (1.0 - p).powi(4) + hiss * 0.8
    })
}

/// O golpe das armas dos reinos: um tom que vai de `from` a `to`, vento com `grit` de aspereza e um
/// tremor de `beat` por segundo.
fn cut(seconds: f32, (from, to): (f32, f32), grit: f32, beat: f32) -> Vec<i16> {
    let (mut tone, mut low) = (sweep(from, to), 0.0);
    render(seconds, move |t, p, n| {
        low += (n.next() - low) * (0.08 + grit * p);
        let shake = 0.6 + 0.4 * (t * beat * TAU).sin();
        let wind = low * 1.3 * (p * std::f32::consts::PI).sin();
        (wind + tone(p) * 0.34 * (1.0 - p).powi(2)) * shake
    })
}

/// O silvo da serpente, que cresce e corta.
fn hiss() -> Vec<i16> {
    let mut low = 0.0;
    render(0.62, move |t, p, n| {
        let raw = n.next();
        low += (raw - low) * 0.30;
        // Só o agudo do ruído, com um guizo por baixo.
        let rattle = 0.55 + 0.45 * (t * 31.0 * TAU).sin();
        (raw - low) * rattle * (p * 3.0).min(1.0) * (1.0 - p).powf(0.6)
    })
}

/// O veneno agindo: bolhas que sobem.
fn venom() -> Vec<i16> {
    render(0.46, |t, p, _| {
        let step = (t * 13.0).floor();
        let since = (t * 13.0).fract();
        let pitch = 260.0 + (step * 5.0 % 7.0) * 70.0 + since * 240.0;
        (t * pitch * TAU).sin() * (since * std::f32::consts::PI).sin() * (1.0 - p * 0.7)
    })
}

/// Escamas roçando na pedra: o corpo dela se fechando ou entrando no chão.
fn slither() -> Vec<i16> {
    let (mut low, mut deep) = (0.0, sweep(70.0, 44.0));
    render(0.66, move |t, p, n| {
        low += (n.next() - low) * 0.22;
        let scales = (t * 24.0 * TAU).sin().max(0.0).powi(2);
        (low * 1.5 * scales + deep(p) * 0.5) * (p * std::f32::consts::PI).sin()
    })
}

/// O coaxar do sapo que incha: grave, rachado e cada vez mais alto.
fn croak() -> Vec<i16> {
    let mut tone = sweep(92.0, 148.0);
    render(0.62, move |t, p, n| {
        let gulp = (t * 15.0 * TAU).sin().max(0.0).powf(0.6);
        (tone(p) * 0.9 + n.next() * 0.10) * gulp * (0.45 + p * 0.55) * (1.0 - p.powi(8))
    })
}

/// Cascos batendo na terra, quatro vezes depressa: o galope da investida.
fn hooves() -> Vec<i16> {
    render(0.40, |_, p, n| {
        let since = (p * 4.4).fract() * 0.4 / 4.4;
        let thud = (since * 95.0 * TAU).sin() * (-since * 38.0).exp();
        (thud + n.next() * 0.35 * (-since * 160.0).exp()) * (1.0 - p * 0.5)
    })
}

/// Pancada de chifre ou javali numa árvore: madeira que soa e folhas que caem.
fn tree_thud() -> Vec<i16> {
    let mut thump = sweep(150.0, 50.0);
    render(0.45, move |t, p, n| {
        let wood = ((t * 190.0 * TAU).sin() + 0.6 * (t * 437.0 * TAU).sin()) * (-t * 18.0).exp();
        let crack = n.next() * (-t * 60.0).exp();
        let leaves = n.next() * (t * 60.0 * TAU).sin().abs() * 0.25 * (p * std::f32::consts::PI).sin();
        thump(p) * (1.0 - p).powi(3) + wood * 0.6 + crack * 0.5 + leaves
    })
}

/// A corda do arco solta: um estalo e o zumbido que some.
fn bowstring() -> Vec<i16> {
    render(0.30, |t, _, n| {
        let f = 210.0 * (1.0 + 0.04 * (-t * 30.0).exp());
        let string = ((t * f * TAU).sin() + 0.5 * (t * f * 2.0 * TAU).sin()
            + 0.25 * (t * f * 3.0 * TAU).sin())
            * (-t * 14.0).exp();
        string + n.next() * 0.3 * (-t * 80.0).exp()
    })
}

/// O sopro de fogo da lanterna: um rugido abafado com estalos.
fn fire_breath() -> Vec<i16> {
    let (mut low, mut roar) = (0.0, sweep(70.0, 110.0));
    render(0.48, move |_, p, n| {
        low += (n.next() - low) * 0.22;
        let crackle = if n.next() > 0.98 { 0.8 } else { 0.0 };
        (low * 1.6 + roar(p) * 0.3 + crackle) * (p * 4.0).min(1.0) * (1.0 - p).powf(1.2)
    })
}

/// O bramido do Galhada: grave, rouco e descendo.
fn bellow() -> Vec<i16> {
    let mut phase = 0.0;
    render(0.85, move |t, p, n| {
        let hz = 150.0 - 55.0 * p + 4.0 * (t * 6.0 * TAU).sin();
        phase = (phase + hz / RATE as f32) % 1.0;
        let reed: f32 = (1..6).map(|k| (phase * k as f32 * TAU).sin() / k as f32).sum();
        let swell = (p * 5.0).min(1.0) * (1.0 - p).powf(0.7);
        (reed * 0.8 + n.next() * 0.12) * swell
    })
}

/// Sinos de saque. Cada ataque é uma nota percutida com uma cauda inarmônica.
/// `bed` são notas que ficam soando por baixo, no volume `swell`: só as peças da épica para cima têm.
fn chime(notes:&[f32], gap:f32, tail:f32, brass:f32, bed:&[f32], swell:f32) -> Vec<i16> {
    render(gap*(notes.len()-1) as f32 + tail, |t,part,noise| {
        let mut out=0.0;
        for (i,&hz) in notes.iter().enumerate() {
            let at=t-gap*i as f32;
            if at<0.0 {break;}
            let ring=at*hz*TAU;
            let envelope=(at*590.0).min(1.0)*(-4.8*at/tail).exp();
            let strike=0.10*noise.next()*(-175.0*at).exp();
            let bell=ring.sin()+0.24*(ring*2.01).sin()+brass*(ring*3.56).sin()*(-23.0*at).exp();
            out+=envelope*(bell+strike);
        }
        // O coro entra depois da primeira batida e treme de leve.
        let rise=(t*9.0).min(1.0)*(1.0-part).sqrt()*(0.85+0.15*(t*7.0*TAU).sin());
        let held:f32=bed.iter().map(|hz|(t*hz*TAU).sin()).sum();
        out+swell*rise*held
    })
}

/// Os três primeiros graus soam mais baixo que os outros sons do jogo.
fn soft(samples: Vec<i16>, level: f32) -> Vec<i16> {
    samples.iter().map(|&s| (f32::from(s) * level) as i16).collect()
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
        ("swing_stone", swing_stone()),
        ("swing_needle", swing_needle()),
        ("swing_moon", swing_moon()),
        ("swing_thorn", swing_thorn()),
        ("swing_oath", swing_oath()),
        ("charge", charge()),
        ("ready", tune(&[880.0, 1318.5], 0.07, 0.35)),
        ("burst", burst()),
        ("rise", rise()),
        ("shatter", shatter()),
        ("roots", roots()),
        ("perfect", perfect()),
        ("finish", finish()),
        ("trick", trick()),
        ("return", give_back()),
        ("swing_blood", swing_blood()),
        ("swing_fang", swing_fang()),
        ("hiss", hiss()),
        ("venom", venom()),
        ("slither", slither()),
        ("croak", croak()),
        ("hooves", hooves()),
        ("tree_thud", tree_thud()),
        ("bowstring", bowstring()),
        ("fire_breath", fire_breath()),
        ("bellow", bellow()),
        // Fio da Forja: um corte que chia ao esfriar.
        ("swing_edge", cut(0.22, (620.0, 1500.0), 0.20, 24.0)),
        // Atiçador: uma estocada com estalos de brasa.
        ("swing_poker", cut(0.14, (1300.0, 2100.0), 0.45, 90.0)),
        // Lança do Portão: ferro que raspa em ferro.
        ("swing_gate", cut(0.26, (300.0, 210.0), 0.12, 38.0)),
        // Podadeira: duas lâminas que se fecham.
        ("swing_shears", cut(0.32, (170.0, 760.0), 0.08, 11.0)),
        // Ferrão Rubro: um zumbido curto.
        ("swing_sting", cut(0.12, (240.0, 330.0), 0.30, 160.0)),
        // Haste Carmesim: vento longo e molhado.
        ("swing_shaft", cut(0.28, (520.0, 260.0), 0.10, 17.0)),
        // Língua Bífida: dois silvos quase juntos.
        ("swing_tongue", cut(0.20, (2400.0, 1700.0), 0.60, 14.0)),
        // Mandíbula: um estalo de osso, pesado.
        ("swing_jaw", cut(0.34, (130.0, 70.0), 0.14, 8.0)),
        // Cauda Longa: um chicote.
        ("swing_tail", cut(0.24, (700.0, 3100.0), 0.35, 6.0)),
        ("drop_common",soft(chime(&[880.0],0.0,0.11,0.1,&[],0.0),0.70)),
        ("drop_uncommon",soft(chime(&[659.25,880.0],0.045,0.14,0.1,&[],0.0),0.73)),
        ("drop_rare",soft(chime(&[659.25,987.77],0.06,0.21,0.14,&[],0.0),0.76)),
        ("drop_epic",chime(&[523.25,659.25,783.99,1046.50],0.075,0.34,0.15,&[261.63],0.35)),
        ("drop_legendary",chime(&[392.0,587.33,783.99,987.77,1567.98],0.085,0.40,0.32,&[196.0,293.66],0.45)),
        ("drop_mythic",chime(&[196.0,293.66,622.25,587.33,932.33,1174.66],0.09,0.41,0.46,&[98.0,146.83,155.56],0.6)),
        ("drop_celestial",chime(&[523.25,783.99,1046.50,1318.51,1567.98,2093.0,2637.02],0.08,0.49,0.08,&[261.63,329.63,392.0,523.25],0.6)),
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
    fn the_sounds_are_short_audible_and_never_clip() {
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
        assert_eq!(names[..7], expected);
        assert_eq!(names.len(), 49);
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
    fn epic_and_above_stand_out() {
        let sounds = all();
        let [common, uncommon, rare, epic, legendary, mythic, celestial] = [
            "common", "uncommon", "rare", "epic", "legendary", "mythic", "celestial",
        ]
        .map(|grade| {
            let name = format!("drop_{grade}");
            sounds.iter().find(|(n, _)| *n == name).unwrap().1.clone()
        });
        let peak = |s: &[i16]| s.iter().map(|v| v.unsigned_abs()).max().unwrap();
        let energy = |s: &[i16]| s.iter().map(|&v| f64::from(v).powi(2)).sum::<f64>();
        for quiet in [&common, &uncommon, &rare] {
            assert!(quiet.len() < (0.35 * RATE as f32) as usize);
            assert!(peak(quiet) < peak(&epic));
        }
        for pair in [&epic, &legendary, &mythic, &celestial].windows(2) {
            assert!(pair[1].len() > pair[0].len(), "cada grau dura mais");
            assert!(energy(pair[1]) > energy(pair[0]), "cada grau soa mais forte");
        }
        // Da rara para a épica o salto tem de ser claro.
        assert!(energy(&epic) > 2.0 * energy(&rare));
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
