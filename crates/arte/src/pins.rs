//! Os sinais do mapa, em 16×16 pixels, desenhados ponto a ponto.

use crate::ink::{INK, Sheet};

fn color(c: char) -> Option<u32> {
    Some(match c {
        'w' => 0xffffff,
        'c' => 0xe9dcbf,
        'g' => 0x908eb0,
        'd' => 0x45405f,
        'y' => 0xffdf74,
        'o' => 0xff8b36,
        'r' => 0xd93a48,
        'm' => 0x7a1534,
        'b' => 0x6cc7ff,
        'n' => 0x7c4a40,
        'l' => 0xcf9a68,
        'k' => INK,
        _ => return None,
    })
}

fn pin(rows: &[&str]) -> Sheet {
    let mut s = Sheet::new(16, 16);
    let top = (16 - rows.len() as i32) / 2;
    for (y, row) in rows.iter().enumerate() {
        let left = (16 - row.len() as i32) / 2;
        for (x, c) in row.chars().enumerate() {
            if let Some(rgb) = color(c) {
                s.dot(left + x as i32, top + y as i32, rgb);
            }
        }
    }
    s.outlined(INK)
}

const YOU: [&str; 9] = [
    "rrrrrrrrr",
    "rwwwwwwwr",
    ".rwwwwwr.",
    ".rwwwwwr.",
    "..rwwwr..",
    "..rwwwr..",
    "...rwr...",
    "...rwr...",
    "....r....",
];
const FIRE: [&str; 11] = [
    ".....o.....",
    "....oo.....",
    "....ooo.o..",
    "..o.oyoooo.",
    "..oooyyooo.",
    ".oooyyyyoo.",
    ".ooyywyyoo.",
    "..oyywwyo..",
    "...oywyo...",
    ".nnlnnlnnn.",
    "nnnnlnnnlnn",
];
const HAMMER: [&str; 11] = [
    ".ggggggg...",
    "ggwwwwggg..",
    "gggggggggg.",
    ".ddddddd...",
    "....ll.....",
    "....ln.....",
    "....ln.....",
    "....ln.....",
    "....ln.....",
    "....ln.....",
    "....nn.....",
];
const CHEST: [&str; 10] = [
    ".llllllllll.",
    "llnnnnnnnnll",
    "lnnnnnnnnnnl",
    "lnnnnnnnnnnl",
    "yyyyyyyyyyyy",
    "lnnnywwynnnl",
    "lnnnywwynnnl",
    "lnnnnyynnnnl",
    "lnnnnnnnnnnl",
    "llllllllllll",
];
const STUCK: [&str; 12] = [
    ".....y.....",
    ".....m.....",
    ".....m.....",
    "...yyyyy...",
    ".....w.....",
    "....wwg....",
    "....wwg....",
    "....wwg....",
    "..gggwggg..",
    ".ggwggggdg.",
    ".gggggdddd.",
    "gggdddddddd",
];
const SHRINE: [&str; 11] = [
    "rrrrrrrrrrrr",
    ".rrrrrrrrrr.",
    "..rr....rr..",
    "..rrrrrrrr..",
    "..rr....rr..",
    "..rr.yy.rr..",
    "..rryooyrr..",
    "..rr.cc.rr..",
    "..rr.cc.rr..",
    "..rr.cc.rr..",
    "..mm.cc.mm..",
];
const SKULL: [&str; 11] = [
    "..wwwwwww..",
    ".wwwwwwwww.",
    "wwwwwwwwwww",
    "wkkkwwwkkkw",
    "wkrkwwwkrkw",
    "wkkkwkwkkkw",
    "wwwwkkkwwww",
    ".cwwwwwwwc.",
    "..wkwkwkw..",
    "..wkwkwkw..",
    "..ccccccc..",
];
const BEATEN: [&str; 11] = [
    "..ggggggg..",
    ".ggggggggg.",
    "ggggggggggg",
    "gkgkgggkgkg",
    "ggkgggggkgg",
    "gkgkgkgkgkg",
    "ggggkkkgggg",
    ".dgggggggd.",
    "..gkgkgkg..",
    "..gkgkgkg..",
    "..ddddddd..",
];
const PORTAL: [&str; 12] = [
    "...cccccc...",
    "..cmmmmmmc..",
    ".cmmrrrrmmc.",
    ".cmrrwwrrmc.",
    ".cmrwrrwrmc.",
    ".cmrwrwwrmc.",
    ".cmrwrrrrmc.",
    ".cmrrwwrrmc.",
    ".cmmrrrrmmc.",
    ".ccmmmmmmcc.",
    ".cc......cc.",
    ".cc......cc.",
];

const CASTLE: [&str; 12] = [
    "o.........o.",
    "oo...o...oo.",
    "d....oo...d.",
    "dgd..d...dgd",
    "dgd.dgd..dgd",
    "dggdgggddggd",
    "dggggggggggd",
    "dgygggggygd.",
    "dgyggddgygd.",
    "dggggdkdggd.",
    "dggggkkkggd.",
    "ddddkkkkddd.",
];
const DEN: [&str; 10] = [
    "....gggg....",
    "..gggddggg..",
    ".ggdkkkkdgg.",
    ".gdkkkkkkdg.",
    "ggkkrkkrkkgg",
    "gdkkrkkrkkdg",
    "gdkkkkkkkkdg",
    "gdkwkwwkwkdg",
    "gdkkkkkkkkdg",
    "dddddddddddd",
];
const DUEL: [&str; 11] = [
    "ww.......ww",
    "www.....www",
    ".www...www.",
    "..www.www..",
    "...wwwww...",
    "....www....",
    "y..wwwww..y",
    ".ywww.wwwy.",
    "..yy...yy..",
    ".myy...yym.",
    "mm..y.y..mm",
];

/// Na ordem de `Pin`, em `crates/game/src/atlas.rs`.
pub fn pins() -> Sheet {
    let frames = [
        pin(&YOU),
        pin(&FIRE),
        pin(&HAMMER),
        pin(&CHEST),
        pin(&STUCK),
        pin(&SHRINE),
        pin(&SKULL),
        pin(&BEATEN),
        pin(&PORTAL),
        pin(&CASTLE),
        pin(&DUEL),
        pin(&DEN),
    ];
    Sheet::grid(&frames, frames.len())
}
