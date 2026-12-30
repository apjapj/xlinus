//! What a hacker looks like: the parts (hair, eyes, mouth, top, legs), the
//! colours, the shuffled decks looks are dealt from, and the 14 x 21 pixel
//! grid they make. No drawing here and no macroquad: the game compiles this
//! file inside `sprites`, and the avatar maker (`avatars/`) compiles it too,
//! each supplying `Color`, `WHITE` and `gen_range` from its parent module.

use super::{gen_range, Color, WHITE};
use std::sync::Mutex;

pub(crate) const TUX_ORANGE: Color = Color::new(1.0, 0.68, 0.10, 1.0);

// Mini-Linus fanatics are built from parts: hair, face, top and legs, each in
// several styles, plus random colours. 14 x 21 pixels.
pub(crate) const HACKER_W: f32 = 14.0;
pub(crate) const HACKER_H: f32 = 21.0;
pub(crate) type Grid = [[u8; 14]; 21];

pub(crate) const HAIR: [[&str; 4]; 7] = [
    // messy
    [".h..hh.hh.h...", "..hhhhhhhhhh..", ".hhhhhhhhhhhh.", ".hhssssssssh.."],
    // short
    ["..............", "...hhhhhhhh...", "..hhhhhhhhhh..", "..hssssssssh.."],
    // long (sides added below)
    ["....hhhhhh....", "..hhhhhhhhhh..", ".hhhhhhhhhhhh.", ".hhsssssssshh."],
    // curly
    [".hhhhhhhhhhhh.", "hhhhhhhhhhhhhh", "hhhhhhhhhhhhhh", "hhsssssssssshh"],
    // bald with side tufts
    ["..............", "....ssssss....", "..ssssssssss..", ".hssssssssssh."],
    // dev top-knot: a bun on top, tied in, the rest pulled back
    ["....hhhhhh....", "....shhhhs....", "..hhhhhhhhhh..", "..hssssssssh.."],
    // fully bald, with a shine on the dome
    ["..............", "....sSssss....", "..sSssssssss..", "..ssssssssss.."],
];
// Eyes: with glasses (pupils behind the lenses) or bare (a white and a pupil).
// One pair either way.
pub(crate) const EYES_GLASSES: [&str; 3] = ["..kkkksskkkk..", "..kgeksskgek..", "..kkkksskkkk.."];
pub(crate) const EYES_BARE: [&str; 3] = ["..ssssssssss..", "..sswesswess..", "..ssssssssss.."];
/// Share of hackers in glasses. Not all Linux hackers wear them.
pub(crate) const GLASSES_IN: (u32, u32) = (2, 5);
// Mouth: a plain smile line, no dark corners.
pub(crate) const MOUTH: [&str; 4] = ["..ssssssssss..", "..sssmmmmsss..", "...ssssssss...", "....ssssss...."];
pub(crate) const MOUTH_BEARD: [&str; 4] = ["..hssssssssh..", "..hhsmmmmshh..", "...hhhhhhhh...", "....hhhhhh...."];
pub(crate) const TOPS: [[&str; 7]; 3] = [
    // T-shirt with short sleeves
    [
        "..cccccccccc..",
        ".cccccccccccc.",
        "cccccPPPPccccc",
        "sccccPPPPcccss",
        "s.cccccccccc.s",
        "...cccccccc...",
        "...dddddddd...",
    ],
    // hoodie with drawstrings
    [
        ".cccccccccccc.",
        "cccccwccwccccc",
        "cccccPPPPccccc",
        "cccccPPPPccccc",
        "ss.cccccccc.ss",
        "...cccccccc...",
        "...dddddddd...",
    ],
    // flannel shirt (plaid added below), long sleeves
    [
        "..cccwccwccc..",
        ".ccccccbccccc.",
        "cccccccbcccccc",
        "cccccccbcccccc",
        "ss.ccccbccc.ss",
        "...cccccccc...",
        "...dddddddd...",
    ],
];
pub(crate) const LEGS_JEANS: [[&str; 3]; 2] = [
    ["...ddd..ddd...", "...ddd..ddd...", "..kkkk..kkkk.."],
    ["...ddd...ddd..", "..ddd....ddd..", ".kkkk....kkkk."],
];
// Cargo shorts, white socks, sandals.
pub(crate) const LEGS_SHORTS: [[&str; 3]; 2] = [
    ["...ddd..ddd...", "....s....s....", "...wwk..wwk..."],
    ["...ddd...ddd..", "...s......s...", "..wwk.....wwk."],
];
// 4 x 2 shirt prints: penguin face, stripe, block logo.
pub(crate) const PRINTS: [[&str; 2]; 3] = [["kwwk", "kook"], ["pppp", "cccc"], ["pppp", "pppp"]];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Look {
    pub(crate) hair_style: u8,
    pub(crate) top: u8,
    pub(crate) print: u8, // 0 none, else PRINTS[print - 1]
    pub(crate) glasses: bool,
    pub(crate) beard: bool,
    pub(crate) shorts: bool,
    pub(crate) hair: Color,
    pub(crate) skin: Color,
    pub(crate) shirt: Color,
    pub(crate) print_col: Color,
    pub(crate) pants: Color,
}

pub(crate) fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}

pub(crate) const SHIRTS: [Color; 11] = [
    Color::new(0.12, 0.12, 0.14, 1.0), // black, the classic
    Color::new(0.85, 0.20, 0.18, 1.0),
    Color::new(0.20, 0.62, 0.30, 1.0),
    Color::new(0.22, 0.42, 0.85, 1.0),
    Color::new(0.95, 0.60, 0.15, 1.0),
    Color::new(0.55, 0.30, 0.70, 1.0),
    Color::new(0.15, 0.65, 0.65, 1.0),
    Color::new(0.90, 0.85, 0.30, 1.0),
    Color::new(0.55, 0.55, 0.58, 1.0),
    Color::new(0.45, 0.50, 0.25, 1.0),
    Color::new(0.90, 0.90, 0.92, 1.0),
];
pub(crate) const HAIR_COLS: [Color; 6] = [
    Color::new(0.90, 0.78, 0.45, 1.0),
    Color::new(0.50, 0.32, 0.18, 1.0),
    Color::new(0.14, 0.11, 0.10, 1.0),
    Color::new(0.80, 0.38, 0.15, 1.0),
    Color::new(0.62, 0.62, 0.66, 1.0),
    Color::new(0.35, 0.80, 0.45, 1.0),
];
pub(crate) const SKINS: [Color; 5] = [
    Color::new(0.98, 0.84, 0.70, 1.0),
    Color::new(0.90, 0.72, 0.56, 1.0),
    Color::new(0.74, 0.54, 0.38, 1.0),
    Color::new(0.52, 0.36, 0.24, 1.0),
    Color::new(0.38, 0.26, 0.18, 1.0),
];
// Black jeans are faded charcoal: true black vanishes into the floor.
pub(crate) const PANTS: [Color; 4] = [
    Color::new(0.22, 0.30, 0.55, 1.0),
    Color::new(0.32, 0.32, 0.36, 1.0),
    Color::new(0.65, 0.58, 0.40, 1.0),
    Color::new(0.35, 0.40, 0.25, 1.0),
];
pub(crate) const PRINT_COLS: [Color; 3] = [WHITE, TUX_ORANGE, Color::new(0.4, 1.0, 0.5, 1.0)];

/// A bag of the numbers 0..n, dealt in shuffled order and refilled when
/// empty: every option comes up once before any comes up twice, and the
/// first of a new round never repeats the last of the old one. Fair dice
/// clump: seven hackers with seven hair styles share one almost every time.
pub(crate) struct Bag {
    n: usize,
    left: Vec<usize>,
    last: Option<usize>,
}

impl Bag {
    pub(crate) const fn new(n: usize) -> Bag {
        Bag { n, left: Vec::new(), last: None }
    }

    pub(crate) fn deal(&mut self) -> usize {
        if self.left.is_empty() {
            self.left = (0..self.n).collect();
            for i in (1..self.n).rev() {
                self.left.swap(i, gen_range(0, i + 1));
            }
            // Dealt from the end: don't open a round with the last one dealt.
            if self.n > 1 && self.left.last() == self.last.as_ref() {
                let j = gen_range(0, self.n - 1);
                let end = self.n - 1;
                self.left.swap(j, end);
            }
        }
        let v = self.left.pop().expect("refilled");
        self.last = Some(v);
        v
    }
}

/// One bag per feature. Yes/no features deal from a bag of the right
/// proportions: glasses 2 in 5, beards 1 in 4, shorts 1 in 3.
pub(crate) struct Deck {
    hair_style: Bag,
    hair: Bag,
    skin: Bag,
    shirt: Bag,
    pants: Bag,
    top: Bag,
    print: Bag,
    print_col: Bag,
    glasses: Bag,
    beard: Bag,
    shorts: Bag,
}

impl Deck {
    pub(crate) const fn new() -> Deck {
        Deck {
            hair_style: Bag::new(HAIR.len()),
            hair: Bag::new(HAIR_COLS.len()),
            skin: Bag::new(SKINS.len()),
            shirt: Bag::new(SHIRTS.len()),
            pants: Bag::new(PANTS.len()),
            top: Bag::new(TOPS.len()),
            print: Bag::new(PRINTS.len() + 1),
            print_col: Bag::new(PRINT_COLS.len()),
            glasses: Bag::new(GLASSES_IN.1 as usize),
            beard: Bag::new(4),
            shorts: Bag::new(3),
        }
    }

    pub(crate) fn deal(&mut self) -> Look {
        let d = self;
        let shirt = SHIRTS[d.shirt.deal()];
        let light = shirt.r + shirt.g + shirt.b > 2.0;
        let print_col = PRINT_COLS[d.print_col.deal()];
        Look {
            hair_style: d.hair_style.deal() as u8,
            top: d.top.deal() as u8,
            print: d.print.deal() as u8,
            glasses: d.glasses.deal() < GLASSES_IN.0 as usize,
            beard: d.beard.deal() == 0,
            shorts: d.shorts.deal() == 0,
            hair: HAIR_COLS[d.hair.deal()],
            skin: SKINS[d.skin.deal()],
            shirt,
            print_col: if light { rgb(0.15, 0.15, 0.2) } else { print_col },
            pants: PANTS[d.pants.deal()],
        }
    }
}

/// The deck in-game hackers are dealt from.
pub(crate) static DECK: Mutex<Deck> = Mutex::new(Deck::new());

impl Look {
    /// The next hacker's look, dealt from the decks so looks vary as much as
    /// they can.
    pub(crate) fn random() -> Look {
        DECK.lock().unwrap_or_else(|e| e.into_inner()).deal()
    }

    /// `n` looks from a fresh deck: for the menu parade, up to seven hackers
    /// with seven different hair styles.
    pub(crate) fn fresh(n: usize) -> Vec<Look> {
        let mut deck = Deck::new();
        (0..n).map(|_| deck.deal()).collect()
    }

    pub(crate) fn grid(&self, step_b: bool) -> Grid {
        let mut g: Grid = [[b'.'; 14]; 21];
        let mut put = |r: usize, s: &str| g[r].copy_from_slice(s.as_bytes());
        for (i, row) in HAIR[self.hair_style as usize].iter().enumerate() {
            put(i, row);
        }
        let eyes = if self.glasses { &EYES_GLASSES } else { &EYES_BARE };
        for (i, row) in eyes.iter().enumerate() {
            put(4 + i, row);
        }
        let mouth = if self.beard { &MOUTH_BEARD } else { &MOUTH };
        for (i, row) in mouth.iter().enumerate() {
            put(7 + i, row);
        }
        for (i, row) in TOPS[self.top as usize].iter().enumerate() {
            put(11 + i, row);
        }
        let legs = if self.shorts { &LEGS_SHORTS } else { &LEGS_JEANS };
        for (i, row) in legs[step_b as usize].iter().enumerate() {
            put(18 + i, row);
        }
        if self.hair_style == 2 {
            // Long hair falls past the shoulders.
            for r in 4..=10 {
                g[r][1] = b'h';
                g[r][12] = b'h';
            }
        }
        // Shirt print.
        for r in 0..2 {
            for c in 0..4 {
                let ch = if self.print == 0 { b'c' } else { PRINTS[self.print as usize - 1][r].as_bytes()[c] };
                g[13 + r][5 + c] = ch;
            }
        }
        if self.top == 2 {
            // Plaid.
            for r in 11..=16 {
                for c in 0..14 {
                    if g[r][c] == b'c' && (c % 3 == 0 || r % 3 == 0) {
                        g[r][c] = b'C';
                    }
                }
            }
        }
        g
    }

    pub(crate) fn color(&self, ch: u8) -> Option<Color> {
        let dim = |c: Color, f: f32| Color::new(c.r * f, c.g * f, c.b * f, 1.0);
        Some(match ch {
            b'h' => self.hair,
            b's' => self.skin,
            // Shine on a bald head: the skin, lighter.
            b'S' => Color::new((self.skin.r * 1.12 + 0.05).min(1.0), (self.skin.g * 1.12 + 0.05).min(1.0), (self.skin.b * 1.12 + 0.05).min(1.0), 1.0),
            b'k' => rgb(0.08, 0.08, 0.10),
            b'g' => rgb(0.78, 0.92, 1.0),
            b'e' => rgb(0.10, 0.10, 0.14),
            b'm' => rgb(0.55, 0.16, 0.16),
            b'c' => self.shirt,
            b'C' => dim(self.shirt, 0.6),
            b'b' => dim(self.shirt, 0.5),
            b'p' => self.print_col,
            b'd' => self.pants,
            b'w' => WHITE,
            b'o' => TUX_ORANGE,
            _ => return None,
        })
    }
}

/// Angry face for a hacker ranting at a EULA: brows slanting down to the nose,
/// and a shouting mouth that snaps open and shut.
pub(crate) fn rage_face(g: &mut Grid, glasses: bool, mouth_open: bool) {
    // Brow tips high at the outside...
    g[3][3] = b'k';
    g[3][10] = b'k';
    if glasses {
        // ...and the lids drop over the inner half of each lens.
        g[5][4] = b'k';
        g[5][9] = b'k';
        g[5][3] = b'e';
        g[5][10] = b'e';
    } else {
        // ...sloping down towards the nose.
        for c in [4, 5, 8, 9] {
            g[4][c] = b'k';
        }
    }
    for c in 5..=8 {
        g[8][c] = if mouth_open { b'k' } else { b'm' };
        g[9][c] = if g[9][c] == b'h' { b'h' } else { b's' };
    }
    if mouth_open {
        for c in 5..=8 {
            g[9][c] = b'k';
        }
        g[8][5] = b'w';
        g[8][8] = b'w';
    }
}

impl Look {
    /// Reading a EULA: red in the face (`flush`, 0 to 1), one fist high and
    /// one lower (`left_up` says which), shouting when `mouth_open`. Changes
    /// `g` and returns the look with the flushed skin.
    pub(crate) fn raging(&self, g: &mut Grid, flush: f32, left_up: bool, mouth_open: bool) -> Look {
        let mut look = *self;
        let f = flush;
        look.skin = Color::new(
            look.skin.r + (0.95 - look.skin.r) * f,
            look.skin.g * (1.0 - f) + 0.15 * f,
            look.skin.b * (1.0 - f) + 0.12 * f,
            1.0,
        );
        // Arms off the sides...
        for r in 13..=15 {
            for c in [0usize, 1, 12, 13] {
                if matches!(g[r][c], b's' | b'c' | b'C') {
                    g[r][c] = b'.';
                }
            }
        }
        rage_face(g, look.glasses, mouth_open);
        // ...and up in the air, fists first.
        let (high, low) = if left_up { (0usize, 13usize) } else { (13usize, 0usize) };
        for (col, top) in [(high, 6usize), (low, 8usize)] {
            g[top][col] = b's';
            g[top + 1][col] = b's';
            for r in top + 2..=12 {
                g[r][col] = b'c';
            }
        }
        look
    }
}
