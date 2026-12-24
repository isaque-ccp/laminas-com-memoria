//! Provas de que os quadros antigos não mudam nem um pixel e os novos seguem o desenho.

use std::fs::File;
use std::path::Path;

use crate::ink::Sheet;
use crate::{foes, shots, skills, souls};

/// Impressão digital de 128 bits dos bytes RGBA de um quadro.
fn fingerprint(sheet: &Sheet, x0: usize, y0: usize, w: usize, h: usize) -> (u64, u64) {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x9e3779b97f4a7c15;
    let mut i: usize = 0;
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            for b in sheet.pixels[y * sheet.w + x] {
                h1 ^= u64::from(b);
                h1 = h1.wrapping_mul(0x100000001b3);
                h2 ^= u64::from(b).wrapping_add((i.wrapping_mul(31) & 0xff) as u64);
                h2 = h2.rotate_left(13);
                h2 = h2.wrapping_mul(0xbf58476d1ce4e5b9);
                i += 1;
            }
        }
    }
    (h1, h2)
}

fn read_png(path: &Path) -> Sheet {
    let file =
        File::open(path).unwrap_or_else(|e| panic!("falha ao abrir {}: {e}", path.display()));
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("cabeçalho PNG válido");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("tamanho do PNG")];
    let info = reader.next_frame(&mut buf).expect("dados do PNG");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let pixels = buf[..info.buffer_size()].as_chunks::<4>().0.to_vec();
    Sheet {
        w: info.width as usize,
        h: info.height as usize,
        pixels,
    }
}

fn frame_pixels(sheet: &Sheet, x0: usize, y0: usize, w: usize, h: usize) -> Vec<[u8; 4]> {
    let mut out = Vec::with_capacity(w * h);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            out.push(sheet.pixels[y * sheet.w + x]);
        }
    }
    out
}

/// Quadros 0..17 de `swords.png` antes desta tarefa.
const OLD_SWORDS: [(u64, u64); 17] = [
    (0x53247a84e28c2b7a, 0x5c0f8acd19362f26),
    (0x315765caca4ab3d2, 0xef8a4fb379cf8e09),
    (0xa2e0922c8d4a63fd, 0x372edd7ac624e5f5),
    (0x61fae0dec631352a, 0x00d4332bcbf9a20b),
    (0x8106a09c39b5066a, 0x91f2ea902a5a21fa),
    (0x66f84da914aef16a, 0xdeafbfeb8413ee22),
    (0x3fcda9635b8866fc, 0xedbac864afbfa77b),
    (0xc422d3bbfcbca89c, 0xf839c1cd5dfd94e3),
    (0x95d3a735ac5dda45, 0x55de0aeb4ab46aae),
    (0xa1054c544b4b7c20, 0xf7fe4f315d34aea0),
    (0xa8cc74862730e1f0, 0x0d1ca3e239d451af),
    (0x9f4d37d7250f2ece, 0xcb1aa11aa18ca9fc),
    (0x1ad859c7b38b489b, 0xc524fae44f10b0ce),
    (0x09d5a584afa81556, 0xf253442c5cedc061),
    (0x38f665c72ce62bae, 0x9796fda9635a5275),
    (0xffdd10b2b104b4cc, 0x51c2174450b1a105),
    (0xaf0b40e025100d5c, 0x37ea6494986f7762),
];

/// Quadros 0..14 (skills antigas) de `skills.png` antes desta tarefa.
const OLD_SKILLS: [(u64, u64); 14] = [
    (0x783760cc992bba49, 0xab6ea4f7690e311e),
    (0xfbd697a3f8e9c1b0, 0xc3c9ce70b2d2df1a),
    (0x58c5c619676f7671, 0xd4f59cf12bb06fb0),
    (0x132a5d708d6271fb, 0xba72127955244964),
    (0xe6d0bcdabb58be2c, 0x2f8396565e4b7ba3),
    (0xc50013b8d7fe552b, 0xfb06d0bd067a9a6f),
    (0xb6172439862a2567, 0x6b4744b28962b280),
    (0x100594ca21a5431e, 0xb1d44afbb966eb2f),
    (0x97a20645fabd1d98, 0x78d1eb013137f02d),
    (0xccea395bdc45e590, 0x99442ea49dff899a),
    (0xb36da7493bd29a6c, 0xad8e2b6523643a0c),
    (0x424fa72897273e70, 0x13e0957df6683729),
    (0xa82da43a9fb0f348, 0x312219c6a12fdf1d),
    (0x454d6ef5a08af30b, 0xfc55f81d969d20d0),
];

/// Quadros 14..20 (modificadores) de `skills.png` antes desta tarefa; agora ficam em 22..28.
const OLD_MODS: [(u64, u64); 6] = [
    (0xb261dedb17e13774, 0xb557abc68abdf0c8),
    (0x67c2a69ca8738f6c, 0x906fb130255ec197),
    (0x12d3021216737fdd, 0x58d931314a3eca66),
    (0x8c5505716041b2ac, 0xe8e8886a265c347e),
    (0x165a838612325adb, 0x9dffe2de6053d26c),
    (0xd63e9553e499d986, 0x3485963d68d48024),
];

/// Quadros 0..21 de `souls.png` antes desta tarefa.
const OLD_SOULS: [(u64, u64); 21] = [
    (0x3f8cb366d5e2b28d, 0x6a851b386835da03),
    (0x00b0e43779b5afb1, 0x87b3f712759a8edc),
    (0x93fcbe50b0f4d18d, 0x53a7930485d2a625),
    (0xf3ae29a6f5402dd9, 0x9147d1efb6342997),
    (0x40ee786afaec8808, 0x609e39928731486d),
    (0x9c983639de057f55, 0x8cd5f91bd40c0a4f),
    (0xf68020423980c92a, 0x2de58dde76dc1081),
    (0xf728d33c55924abe, 0x3ca6b3d1e2d9d11c),
    (0x76365f3f61d3d5cc, 0x6f75cc029a024469),
    (0xa96fc2f189bb64a8, 0x1a611b9f12327db8),
    (0x6a37c27e5f4f5010, 0x5aa138abdd365635),
    (0x88fdd435eee0a2b4, 0xf07490168f1540b9),
    (0xf2c5749aea793b42, 0x8e07820dcb670b8b),
    (0x7ca31d57ce58f26a, 0x00840defb4c55ddf),
    (0x2474176e8b0f0180, 0x9fb7dfe3da3633d7),
    (0x0020106b93b08e97, 0xb5aa5976dc849e0e),
    (0x63460d250df55fa1, 0x16b11174f756d56c),
    (0x3bf5a79efb556f90, 0x25a1191b9b22b0a0),
    (0xeb28b8461d043ad3, 0xc1e65ac8d83f7dac),
    (0xa5bd0d8dfb454b51, 0xdd1ea34238473d43),
    (0x85a83b460edfd864, 0xab15f6a1784ff184),
];

#[test]
fn old_swords_are_pixel_identical_and_twenty_new_frames_follow() {
    let sheet = foes::swords();
    assert_eq!((sheet.w, sheet.h), (80, 32 * 37));
    for (i, &want) in OLD_SWORDS.iter().enumerate() {
        assert_eq!(
            fingerprint(&sheet, 0, i * 32, 80, 32),
            want,
            "arma antiga {i} mudou"
        );
    }

    let mut seen = Vec::new();
    for i in 17..37 {
        let px = frame_pixels(&sheet, 0, i * 32, 80, 32);
        let painted = px.iter().filter(|p| p[3] > 0).count();
        assert!(painted >= 120, "arma nova {i} tem só {painted} pixels");
        assert!(
            px.iter().all(|p| p[3] == 0 || p[3] == 255),
            "arma nova {i} tem alpha parcial"
        );
        // Na borda do quadro só pode sobrar contorno: cor ali é desenho cortado.
        for (k, p) in px.iter().enumerate() {
            let (x, y) = (k % 80, k / 80);
            let edge = x == 0 || x == 79 || y == 0 || y == 31;
            assert!(
                !edge || p[3] == 0 || *p == crate::ink::hex(crate::ink::INK),
                "arma nova {i} foi cortada na borda em ({x}, {y})"
            );
        }
        for (prev, other) in seen.iter().enumerate() {
            assert_ne!(other, &px, "arma nova {i} repete a {}", 17 + prev);
        }
        seen.push(px);
    }

    // As quatro versões de cada arma mantêm a mesma silhueta básica (mesma arma em outro reino).
    for weapon in 0..5 {
        let base_idx = 17 + weapon * 4;
        let base_mask: Vec<bool> = frame_pixels(&sheet, 0, base_idx * 32, 80, 32)
            .into_iter()
            .map(|p| p[3] > 0)
            .collect();
        for realm in 1..4 {
            let cur_mask: Vec<bool> = frame_pixels(&sheet, 0, (base_idx + realm) * 32, 80, 32)
                .into_iter()
                .map(|p| p[3] > 0)
                .collect();
            let inter = base_mask
                .iter()
                .zip(cur_mask.iter())
                .filter(|&(&a, &b)| a && b)
                .count();
            let union = base_mask
                .iter()
                .zip(cur_mask.iter())
                .filter(|&(&a, &b)| a || b)
                .count()
                .max(1);
            let iou = inter as f32 / union as f32;
            assert!(
                iou >= 0.65,
                "arma {weapon} reino {realm} fugiu demais da silhueta do ferreiro (IoU {iou:.2})"
            );
        }
    }
}

#[test]
fn old_skills_and_moved_modifiers_are_pixel_identical() {
    let sheet = skills::skills();
    assert_eq!((sheet.w, sheet.h), (32 * 28, 32));
    for (i, &want) in OLD_SKILLS.iter().enumerate() {
        assert_eq!(
            fingerprint(&sheet, i * 32, 0, 32, 32),
            want,
            "skill antiga {i} mudou"
        );
    }
    for (m, &want) in OLD_MODS.iter().enumerate() {
        assert_eq!(
            fingerprint(&sheet, (22 + m) * 32, 0, 32, 32),
            want,
            "modificador {m} mudou ao ir para o fim"
        );
    }
}

#[test]
fn old_souls_are_pixel_identical_and_five_new_pairs_follow() {
    let sheet = souls::souls();
    assert_eq!((sheet.w, sheet.h), (32 * 31, 32));
    for (i, &want) in OLD_SOULS.iter().enumerate() {
        assert_eq!(
            fingerprint(&sheet, i * 32, 0, 32, 32),
            want,
            "marca antiga {i} em souls.png mudou"
        );
    }
    let mut seen = Vec::new();
    for i in 21..31 {
        let px = frame_pixels(&sheet, i * 32, 0, 32, 32);
        let painted = px.iter().filter(|p| p[3] > 0).count();
        assert!(painted >= 60, "marca nova {i} tem só {painted} pixels");
        assert!(
            px.iter().all(|p| p[3] == 0 || p[3] == 255),
            "marca nova {i} tem alpha parcial"
        );
        for (prev, other) in seen.iter().enumerate() {
            assert_ne!(other, &px, "marca nova {i} repete a {}", 21 + prev);
        }
        seen.push(px);
    }
}

#[test]
fn shots_sheet_has_twenty_five_distinct_crisp_frames() {
    let sheet = shots::shots();
    assert_eq!((sheet.w, sheet.h), (64 * 25, 64));
    let mut seen = Vec::new();
    for i in 0..25 {
        let px = frame_pixels(&sheet, i * 64, 0, 64, 64);
        let painted = px.iter().filter(|p| p[3] > 0).count();
        assert!(
            painted >= 60,
            "efeito {i} em shots.png tem só {painted} pixels"
        );
        assert!(
            px.iter().all(|p| p[3] == 0 || p[3] == 255),
            "efeito {i} em shots.png tem alpha parcial"
        );
        for y in 0..64 {
            for x in 0..64 {
                if px[y * 64 + x][3] > 0 {
                    assert!(
                        x > 0 && x < 63 && y > 0 && y < 63,
                        "efeito {i} encostou na borda em ({x}, {y})"
                    );
                }
            }
        }
        for (prev, other) in seen.iter().enumerate() {
            assert_ne!(other, &px, "efeito {i} repete o {prev}");
        }
        seen.push(px);
    }
}

#[test]
fn on_disk_sheets_match_generated_pixels() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sprites");
    for (name, generated) in [
        ("swords.png", foes::swords()),
        ("skills.png", skills::skills()),
        ("souls.png", souls::souls()),
        ("shots.png", shots::shots()),
    ] {
        let disk = read_png(&dir.join(name));
        assert_eq!(
            (disk.w, disk.h),
            (generated.w, generated.h),
            "tamanho em disco de {name} difere do gerador"
        );
        assert_eq!(
            disk.pixels, generated.pixels,
            "pixels em disco de {name} diferem do gerador"
        );
    }
}

/// O jogo põe a mão em (16, 16): ali tem de haver o cabo (ou o punho), não o vazio nem a corda.
#[test]
fn every_new_weapon_has_something_solid_in_the_hand() {
    let sheet = foes::swords();
    for i in 17..37 {
        let row = i * 32;
        let solid = frame_pixels(&sheet, 14, row + 14, 5, 5)
            .iter()
            .filter(|p| p[3] > 0)
            .count();
        assert!(solid >= 20, "arma {i} deixa a mão no vazio ({solid}/25)");
    }
    // No arco, a mão segura a empunhadura, mais grossa que a flecha e a corda.
    for i in 21..25 {
        let thick = (5..27).filter(|y| sheet.get(17, i * 32 + y)[3] > 0).count();
        assert!(thick >= 9, "arco {i} não tem empunhadura na mão ({thick})");
    }
}
