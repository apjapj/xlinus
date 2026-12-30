//! xLinus avatar maker. The penguinistas are drawn by the game's own code
//! (`../src/look.rs`): the same parts, colours and shuffled decks. Here they
//! become square avatars and animated GIFs. Compiled to WebAssembly for the
//! page in `web/`, with a plain C-style interface (no bindings generator).
//!
//! Copyright (C) 2026 Piotr Adamiak. GPL-2.0-or-later, like the game.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

// ------------------------------------------------------------ what look.rs needs

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Color {
        Color { r, g, b, a }
    }

    fn rgb8(self) -> [u8; 3] {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [c(self.r), c(self.g), c(self.b)]
    }

    fn from_hex(rgb: u32) -> Color {
        let c = |s: u32| ((rgb >> s) & 0xff) as f32 / 255.0;
        Color::new(c(16), c(8), c(0), 1.0)
    }

    fn hex(self) -> u32 {
        let [r, g, b] = self.rgb8();
        (r as u32) << 16 | (g as u32) << 8 | b as u32
    }
}

pub const WHITE: Color = Color::new(1.0, 1.0, 1.0, 1.0);

/// xorshift64*, seeded by the page (`seed`).
static RNG: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

pub fn gen_range(lo: usize, hi: usize) -> usize {
    let mut x = RNG.load(Ordering::Relaxed);
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    RNG.store(x, Ordering::Relaxed);
    let r = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as usize;
    if hi <= lo {
        lo
    } else {
        lo + r % (hi - lo)
    }
}

#[path = "../../src/look.rs"]
#[allow(dead_code)]
mod look;
use look::*;

#[path = "../../src/lines.rs"]
mod lines;
use lines::*;

/// The game's tune (`../src/tune.rs`) renders at this rate, as in the game.
pub const RATE: u32 = 22050;

#[path = "../../src/tune.rs"]
#[allow(dead_code)]
mod tune;

mod font;

// ------------------------------------------------------------ features

/// What the page can change, by number. Colour features also take any RGB.
pub const HAIR_STYLE: u32 = 0;
pub const HAIR_COLOUR: u32 = 1;
pub const SKIN: u32 = 2;
pub const GLASSES: u32 = 3;
pub const BEARD: u32 = 4;
pub const TOP: u32 = 5;
pub const SHIRT: u32 = 6;
pub const PRINT: u32 = 7;
pub const PRINT_COLOUR: u32 = 8;
pub const LEGS: u32 = 9;
pub const TROUSERS: u32 = 10;
pub const FEATURES: u32 = 11;

/// Print colours: the game's three for dark shirts, plus the dark ink it
/// uses on light ones.
const PRINT_INKS: [Color; 4] = [PRINT_COLS[0], PRINT_COLS[1], PRINT_COLS[2], Color::new(0.15, 0.15, 0.2, 1.0)];

fn palette(feature: u32) -> &'static [Color] {
    match feature {
        HAIR_COLOUR => &HAIR_COLS,
        SKIN => &SKINS,
        SHIRT => &SHIRTS,
        PRINT_COLOUR => &PRINT_INKS,
        TROUSERS => &PANTS,
        _ => &[],
    }
}

fn colour_mut(look: &mut Look, feature: u32) -> Option<&mut Color> {
    Some(match feature {
        HAIR_COLOUR => &mut look.hair,
        SKIN => &mut look.skin,
        SHIRT => &mut look.shirt,
        PRINT_COLOUR => &mut look.print_col,
        TROUSERS => &mut look.pants,
        _ => return None,
    })
}

/// How many choices a feature has (for a colour: its swatches).
fn count(feature: u32) -> u32 {
    match feature {
        HAIR_STYLE => HAIR.len() as u32,
        GLASSES | BEARD => 2,
        TOP => TOPS.len() as u32,
        PRINT => PRINTS.len() as u32 + 1,
        LEGS => 2,
        f => palette(f).len() as u32,
    }
}

/// A feature's current choice. A colour that isn't one of the swatches
/// (picked freely) reads as `count(feature)`.
fn get(look: &Look, feature: u32) -> u32 {
    match feature {
        HAIR_STYLE => look.hair_style as u32,
        GLASSES => look.glasses as u32,
        BEARD => look.beard as u32,
        TOP => look.top as u32,
        PRINT => look.print as u32,
        LEGS => look.shorts as u32,
        f => {
            let mut l = *look;
            let c = *colour_mut(&mut l, f).expect("a colour feature");
            palette(f).iter().position(|p| p.hex() == c.hex()).unwrap_or(palette(f).len()) as u32
        }
    }
}

fn set(look: &mut Look, feature: u32, v: u32) {
    if v >= count(feature) {
        return;
    }
    match feature {
        HAIR_STYLE => look.hair_style = v as u8,
        GLASSES => look.glasses = v == 1,
        BEARD => look.beard = v == 1,
        TOP => look.top = v as u8,
        PRINT => look.print = v as u8,
        LEGS => look.shorts = v == 1,
        f => {
            let c = palette(f)[v as usize];
            if let Some(slot) = colour_mut(look, f) {
                *slot = c;
            }
        }
    }
}

// ------------------------------------------------------------ frames

/// Standing, the other step of the walk, both eyes shut, one eye shut.
pub const STAND: u32 = 0;
pub const STEP: u32 = 1;
pub const BLINK: u32 = 2;
pub const WINK: u32 = 3;

/// The whole penguinista, or head and shoulders (better in a small circle).
pub const FULL: u32 = 0;
pub const BUST: u32 = 1;

fn rows(crop: u32) -> usize {
    if crop == BUST {
        16
    } else {
        21
    }
}

/// Shut one eye: the white and the pupil become a dark lid line. Behind
/// glasses the pupil goes and the lens shows only its glint: a dark lens
/// read as sunglasses, not a wink.
fn shut(g: &mut Grid, glasses: bool, right: bool) {
    let cols = match (glasses, right) {
        (true, false) => [3, 4],
        (true, true) => [9, 10],
        (false, false) => [4, 5],
        (false, true) => [8, 9],
    };
    for c in cols {
        g[5][c] = if glasses { b'g' } else { b'k' };
    }
}

/// The penguinista's grid for one frame.
fn frame_grid(look: &Look, frame: u32) -> Grid {
    let mut g = look.grid(frame == STEP);
    match frame {
        BLINK => {
            shut(&mut g, look.glasses, false);
            shut(&mut g, look.glasses, true);
        }
        WINK => {
            shut(&mut g, look.glasses, true);
            // A smirk: the smile slides over to the winking side. (Lifting
            // its corner a row read as a spot on the cheek.)
            if g[8][5] == b'm' {
                g[8][5] = b's';
                g[8][9] = b'm';
            }
        }
        _ => {}
    }
    g
}

// ------------------------------------------------------------ moves

/// The animations. Each step: a frame, its time (1/100 s), how many cells
/// the figure has moved sideways, and whether it faces the other way.
pub const ANIM_BLINK: u32 = 0;
pub const ANIM_WINK: u32 = 1;
pub const ANIM_WALK: u32 = 2;
pub const ANIM_DANCE: u32 = 3;
pub const ANIM_RAGE: u32 = 4;
pub const ANIMS: u32 = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Step {
    frame: u32,
    delay: u16,
    dx: i32,
    flip: bool,
    /// Raging at a EULA: how red, which fist is up, mouth open.
    rage: Option<(f32, bool, bool)>,
}

const fn st(frame: u32, delay: u16) -> Step {
    Step { frame, delay, dx: 0, flip: false, rage: None }
}

/// How far the dance goes each way, in cells.
const DANCE_REACH: i32 = 3;

fn animation(anim: u32) -> Vec<Step> {
    match anim {
        ANIM_WINK => vec![st(STAND, 160), st(WINK, 70)],
        ANIM_WALK => vec![st(STAND, 18), st(STEP, 18)],
        ANIM_DANCE => {
            // A shuffle to the right, a turn, a shuffle back: one cell a
            // step, the legs alternating, a short pause at each end. (A wink
            // at every turn got tiresome.)
            let mut v = vec![];
            let path: Vec<i32> = (-DANCE_REACH..DANCE_REACH).chain((-DANCE_REACH + 1..=DANCE_REACH).rev()).collect();
            for (k, &dx) in path.iter().enumerate() {
                let back = k >= path.len() / 2;
                let end = dx == DANCE_REACH || dx == -DANCE_REACH;
                let frame = if k % 2 == 0 { STAND } else { STEP };
                v.push(Step { frame, delay: if end { 22 } else { 14 }, dx, flip: back, rage: None });
            }
            v
        }
        ANIM_RAGE => {
            // The game's EULA rant: stomping, fists pumping, shouting, the
            // face flushing. Each changes at its own pace, as in the game.
            [(false, true, true, 0.8), (true, true, false, 0.6), (false, false, true, 0.75), (true, false, false, 0.55)]
                .iter()
                .map(|&(stomp, left_up, shout, flush)| Step {
                    rage: Some((flush, left_up, shout)),
                    ..st(if stomp { STEP } else { STAND }, 13)
                })
                .collect()
        }
        _ => vec![st(STAND, 240), st(BLINK, 15)],
    }
}

/// The grid and colours for one step.
fn step_grid(look: &Look, step: Step) -> (Grid, Look) {
    let mut g = frame_grid(look, step.frame);
    match step.rage {
        Some((flush, left_up, shout)) => {
            let raging = look.raging(&mut g, flush, left_up, shout);
            (g, raging)
        }
        None => (g, *look),
    }
}

/// Moves that happen below the waist need the full body in the frame.
fn needs_legs(anim: u32) -> bool {
    matches!(anim, ANIM_WALK | ANIM_DANCE)
}

// ------------------------------------------------------------ the picture

/// Space between the bubble and the top of the head, in text pixels.
const GAP: i32 = 2;

/// A speech bubble: up to three lines of `WRAP` characters.
const WRAP: usize = 15;
const BUBBLE_LINES: usize = 3;
/// The most a bubble takes; longer text is cut with "...".
pub const TEXT_MAX: usize = WRAP * BUBBLE_LINES;

const INK: [u8; 3] = [0x1a, 0x1c, 0x24];
const PAPER: [u8; 3] = [0xf6, 0xf6, 0xf2];

/// Word-wrap `text` into at most BUBBLE_LINES lines of WRAP characters.
fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        while word.len() > WRAP {
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
            let rest = word.split_off(WRAP);
            lines.push(word);
            word = rest;
        }
        if cur.is_empty() {
            cur = word;
        } else if cur.len() + 1 + word.len() <= WRAP {
            cur.push(' ');
            cur.push_str(&word);
        } else {
            lines.push(std::mem::replace(&mut cur, word));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > BUBBLE_LINES {
        lines.truncate(BUBBLE_LINES);
        let last = &mut lines[BUBBLE_LINES - 1];
        last.truncate(WRAP - 3);
        last.push_str("...");
    }
    lines
}

/// Printable ASCII only: the font has nothing else.
fn clean(text: &str) -> String {
    text.chars().map(|c| if (' '..='~').contains(&c) { c } else { '?' }).take(TEXT_MAX * 2).collect()
}

/// Where things go in a square of `size`.
#[derive(Debug, PartialEq)]
struct Layout {
    /// The figure: pixel size and top-left at rest.
    px: u32,
    x: i32,
    y: i32,
    /// The bubble, if any: text scale, box, and where its tail starts.
    bubble: Option<(u32, i32, i32, i32, i32)>,
}

fn layout(size: u32, crop: u32, lines: &[String], reach: i32) -> Layout {
    let h = rows(crop) as u32;
    let s = size as i32;
    if lines.is_empty() {
        // About 80% of the height, centred, in whole pixels.
        let mut px = (size * 8 / 10 / h).max(1);
        // A dance needs room each side.
        while px > 1 && (14 + 2 * reach as u32) * px > size * 94 / 100 {
            px -= 1;
        }
        let x = (s - 14 * px as i32) / 2;
        let y = (s - (h * px) as i32) / 2;
        return Layout { px, x, y, bubble: None };
    }
    let m = (size / 20) as i32;
    // A full line of text spans about 80% of the width.
    let u = ((size * 8 / 10) as usize / (WRAP * font::W + 6)).max(1) as i32;
    let widest = lines.iter().map(|l| l.len()).max().unwrap_or(1) as i32;
    let (padx, pady) = (4 * u, 3 * u);
    let bw = widest * font::W as i32 * u - u + 2 * padx;
    let bh = lines.len() as i32 * font::H as i32 * u + 2 * pady;
    let by = m;
    // The figure fills what's left under the bubble, bottom left.
    let mut px = (size * 72 / 100 / h).max(1);
    while px > 1 && (s - m - (h * px) as i32) < by + bh + GAP * u {
        px -= 1;
    }
    let p = px as i32;
    let x = (m + reach * p).max(m);
    let y = s - m - h as i32 * p;
    // The bubble starts just left of where the tail ends, beside the face,
    // and moves left if it would run off the edge.
    let bx = (tail_tip(x, y, p, u, false).0 - 3 * u).min(s - m - bw).max(m);
    Layout { px, x, y, bubble: Some((u as u32, bx, by, bw, bh)) }
}

/// Where a bubble's tail ends: just right of the head, level with the mouth
/// (and clear of a fist raised in rage).
fn tail_tip(fx: i32, y: i32, p: i32, u: i32, rage: bool) -> (i32, i32) {
    let clear = if rage { 14 } else { 13 };
    (fx + clear * p + u, y + 8 * p + p / 2)
}

/// The tail, one text pixel per row: from a base on the bubble's bottom edge
/// down to its tip, outlined. Row 0 sits on the bubble's outline and opens it.
fn tail_rows(bx: i32, bw: i32, bottom: i32, tip: (i32, i32), u: i32) -> Vec<(i32, i32, i32)> {
    const BASE: i32 = 7; // ink, five of paper, ink
    let lo = bx + 2 * u;
    let hi = (bx + bw - (BASE + 2) * u).max(lo);
    let left0 = (tip.0 + u).clamp(lo, hi);
    let right0 = left0 + BASE * u;
    // Rows start on the outline (bottom - u); the last lands within a row of the tip.
    let n = ((tip.1 - (bottom - u)) / u).max(1);
    let snap = |v: f32| bx + ((v - bx as f32) / u as f32).round() as i32 * u;
    (0..=n)
        .map(|r| {
            let t = r as f32 / n as f32;
            let l = snap(left0 as f32 + (tip.0 - left0) as f32 * t);
            let rt = snap(right0 as f32 + (tip.0 + u - right0) as f32 * t).max(l + u);
            (bottom - u + r * u, l, rt)
        })
        .collect()
}

/// A palette under construction; entry 0 is the background.
struct Pal(Vec<[u8; 3]>);

impl Pal {
    fn new(bg: u32) -> Pal {
        Pal(vec![if bg == TRANSPARENT { [0, 0, 0] } else { Color::from_hex(bg).rgb8() }])
    }

    fn idx(&mut self, rgb: [u8; 3]) -> u8 {
        match self.0.iter().skip(1).position(|p| *p == rgb) {
            Some(i) => i as u8 + 1,
            None if self.0.len() < 256 => {
                self.0.push(rgb);
                self.0.len() as u8 - 1
            }
            None => 1,
        }
    }
}

/// One square picture as palette indices.
struct Canvas {
    size: i32,
    px: Vec<u8>,
}

impl Canvas {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, i: u8) {
        // Clipped to the square on every side, so no rect can index past it.
        let x0 = x.clamp(0, self.size);
        let x1 = x.saturating_add(w).clamp(x0, self.size);
        let y0 = y.clamp(0, self.size);
        let y1 = y.saturating_add(h).clamp(y0, self.size);
        for yy in y0..y1 {
            let row = (yy * self.size) as usize;
            self.px[row + x0 as usize..row + x1 as usize].fill(i);
        }
    }
}

/// The picture for one step of an animation: the penguinista, and the
/// bubble if `lines` has any.
fn compose(pal: &mut Pal, look: &Look, crop: u32, size: u32, lines: &[String], anim: u32, step: Step) -> Vec<u8> {
    let reach = if anim == ANIM_DANCE { DANCE_REACH } else { 0 };
    let l = layout(size, crop, lines, reach);
    let mut c = Canvas { size: size as i32, px: vec![0; (size * size) as usize] };

    let (g, look) = step_grid(look, step);
    let look = &look;
    let p = l.px as i32;
    let fx = l.x + step.dx * p;
    for (r, row) in g.iter().take(rows(crop)).enumerate() {
        for (col, &ch) in row.iter().enumerate() {
            if let Some(colour) = look.color(ch) {
                let i = pal.idx(colour.rgb8());
                let cx = if step.flip { 13 - col } else { col } as i32;
                c.rect(fx + cx * p, l.y + r as i32 * p, p, p, i);
            }
        }
    }

    if let Some((u, bx, by, bw, bh)) = l.bubble {
        let u = u as i32;
        let (ink, paper) = (pal.idx(INK), pal.idx(PAPER));
        // A box with its corners knocked off, outlined.
        c.rect(bx + u, by, bw - 2 * u, bh, ink);
        c.rect(bx, by + u, bw, bh - 2 * u, ink);
        c.rect(bx + 2 * u, by + u, bw - 4 * u, bh - 2 * u, paper);
        c.rect(bx + u, by + 2 * u, bw - 2 * u, bh - 4 * u, paper);
        // The tail, down to the speaker's mouth; it follows him as he dances.
        for (y0, l0, r0) in tail_rows(bx, bw, by + bh, tail_tip(fx, l.y, p, u, step.rage.is_some()), u) {
            c.rect(l0, y0, r0 - l0, u, ink);
            if r0 - l0 > 2 * u {
                c.rect(l0 + u, y0, r0 - l0 - 2 * u, u, paper);
            }
        }
        // The words.
        let (padx, pady) = (4 * u, 3 * u);
        for (n, line) in lines.iter().enumerate() {
            for (k, ch) in line.bytes().enumerate() {
                let glyph = &font::GLYPHS[(ch.clamp(32, 126) - 32) as usize];
                let gx = bx + padx + (k * font::W) as i32 * u;
                let gy = by + pady + (n * font::H) as i32 * u;
                for (r, bits) in glyph.iter().enumerate() {
                    for col in 0..font::W {
                        if bits >> (font::W - 1 - col) & 1 == 1 {
                            c.rect(gx + col as i32 * u, gy + r as i32 * u, u, u, ink);
                        }
                    }
                }
            }
        }
    }
    c.px
}

/// RGBA for one step: what the preview shows and the PNG saves.
fn rgba(look: &Look, crop: u32, size: u32, lines: &[String], anim: u32, step: Step, bg: u32) -> Vec<u8> {
    let mut pal = Pal::new(bg);
    let idx = compose(&mut pal, look, crop, size, lines, anim, step);
    let mut out = Vec::with_capacity(idx.len() * 4);
    for i in idx {
        if i == 0 && bg == TRANSPARENT {
            out.extend([0, 0, 0, 0]);
        } else {
            out.extend(pal.0[i as usize]);
            out.push(255);
        }
    }
    out
}

// ------------------------------------------------------------ GIF

/// An animated GIF of `size` x `size`, looping forever. `bg` is 0xRRGGBB, or
/// `TRANSPARENT`.
pub const TRANSPARENT: u32 = 0xff00_0000;

fn gif(look: &Look, anim: u32, crop: u32, size: u32, bg: u32, lines: &[String]) -> Vec<u8> {
    let steps = animation(anim);
    let mut pal = Pal::new(bg);
    let frames: Vec<Vec<u8>> = steps.iter().map(|&st| compose(&mut pal, look, crop, size, lines, anim, st)).collect();
    let mut colours = pal.0;
    let bits = (1..=8).find(|b| 1usize << b >= colours.len()).unwrap_or(8);
    colours.resize(1 << bits, [0, 0, 0]);

    let mut out = Vec::new();
    out.extend(b"GIF89a");
    out.extend((size as u16).to_le_bytes());
    out.extend((size as u16).to_le_bytes());
    out.push(0x80 | ((bits as u8 - 1) << 4) | (bits as u8 - 1));
    out.extend([0, 0]);
    for p in &colours {
        out.extend(p);
    }
    // Loop forever.
    out.extend([0x21, 0xff, 0x0b]);
    out.extend(b"NETSCAPE2.0");
    out.extend([0x03, 0x01, 0x00, 0x00, 0x00]);

    for (img, st) in frames.iter().zip(&steps) {
        // Each frame is whole; "restore to background" between frames, so a
        // transparent background doesn't show the last frame through.
        let transparent = (bg == TRANSPARENT) as u8;
        out.extend([0x21, 0xf9, 0x04, (2 << 2) | transparent]);
        out.extend(st.delay.to_le_bytes());
        out.extend([0, 0]);
        out.push(0x2c);
        out.extend([0, 0, 0, 0]);
        out.extend((size as u16).to_le_bytes());
        out.extend((size as u16).to_le_bytes());
        out.push(0);
        let min = bits.max(2) as u8;
        out.push(min);
        for block in lzw(img, min).chunks(255) {
            out.push(block.len() as u8);
            out.extend(block);
        }
        out.push(0);
    }
    out.push(0x3b);
    out
}

/// GIF's variable-width LZW, codes packed least significant bit first.
fn lzw(data: &[u8], min: u8) -> Vec<u8> {
    let clear = 1u16 << min;
    let eoi = clear + 1;
    let n = 1usize << min;
    let mut dict = vec![0u16; 4096 * n];
    let mut out = Vec::new();
    let (mut acc, mut nacc) = (0u32, 0u32);
    let mut size = min as u32 + 1;
    let mut next = eoi + 1;
    let mut emit = |code: u16, size: u32, out: &mut Vec<u8>| {
        acc |= (code as u32) << nacc;
        nacc += size;
        while nacc >= 8 {
            out.push(acc as u8);
            acc >>= 8;
            nacc -= 8;
        }
    };
    emit(clear, size, &mut out);
    let Some((&first, rest)) = data.split_first() else {
        emit(eoi, size, &mut out);
        emit(0, 7, &mut out);
        return out;
    };
    let mut cur = first as u16;
    for &k in rest {
        let key = cur as usize * n + k as usize;
        if dict[key] != 0 {
            cur = dict[key];
            continue;
        }
        emit(cur, size, &mut out);
        if next < 4096 {
            // The decoder widens its codes one step behind us.
            if next >= 1 << size && size < 12 {
                size += 1;
            }
            dict[key] = next;
            next += 1;
        } else {
            emit(clear, size, &mut out);
            dict.fill(0);
            size = min as u32 + 1;
            next = eoi + 1;
        }
        cur = k as u16;
    }
    emit(cur, size, &mut out);
    if next >= 1 << size && size < 12 {
        size += 1;
    }
    emit(eoi, size, &mut out);
    emit(0, 7, &mut out); // flush the last partial byte
    out
}

// ------------------------------------------------------------ the page's interface

struct State {
    look: Look,
    /// The bubble's words; shown only when `bubble` is on.
    text: String,
    bubble: bool,
    /// The game's lines, dealt without repeats; rants for a raging avatar.
    said: Bag,
    rants: Bag,
    /// Where the page writes text for `set_text`.
    inbox: Vec<u8>,
    out: Vec<u8>,
}

fn all_lines() -> Vec<&'static str> {
    [SAY_SPRINTER, SAY_RUSHER, SAY_HOPPER, SAY_ARCHITECT, LAST_WORDS].concat()
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let st = s.get_or_insert_with(|| State {
        look: Look::random(),
        text: "Use Linux!".to_string(),
        bubble: false,
        said: Bag::new(all_lines().len()),
        rants: Bag::new(EULA_RANTS.len()),
        inbox: vec![0; 4 * TEXT_MAX],
        out: Vec::new(),
    });
    f(st)
}

impl State {
    fn lines(&self) -> Vec<String> {
        if self.bubble {
            wrap(&self.text)
        } else {
            vec![]
        }
    }
}

#[no_mangle]
pub extern "C" fn seed(lo: u32, hi: u32) {
    RNG.store(((hi as u64) << 32 | lo as u64) | 1, Ordering::Relaxed);
}

/// A new look, dealt from the game's decks: every option comes up once
/// before any repeats.
#[no_mangle]
pub extern "C" fn shuffle() {
    with(|s| s.look = Look::random());
}

#[no_mangle]
pub extern "C" fn option_count(feature: u32) -> u32 {
    count(feature)
}

/// A swatch's colour as 0xRRGGBB (colour features only).
#[no_mangle]
pub extern "C" fn option_rgb(feature: u32, i: u32) -> u32 {
    palette(feature).get(i as usize).map(|c| c.hex()).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn get_feature(feature: u32) -> u32 {
    with(|s| get(&s.look, feature))
}

#[no_mangle]
pub extern "C" fn set_feature(feature: u32, v: u32) {
    with(|s| set(&mut s.look, feature, v));
}

/// A colour feature's colour now, as 0xRRGGBB.
#[no_mangle]
pub extern "C" fn get_rgb(feature: u32) -> u32 {
    with(|s| colour_mut(&mut s.look, feature).map(|c| c.hex()).unwrap_or(0))
}

/// Any colour for a colour feature, as 0xRRGGBB.
#[no_mangle]
pub extern "C" fn set_rgb(feature: u32, rgb: u32) {
    with(|s| {
        if let Some(c) = colour_mut(&mut s.look, feature) {
            *c = Color::from_hex(rgb);
        }
    });
}

#[no_mangle]
pub extern "C" fn set_bubble(on: u32) {
    with(|s| s.bubble = on != 0);
}

#[no_mangle]
pub extern "C" fn get_bubble() -> u32 {
    with(|s| s.bubble as u32)
}

/// The next of the game's lines, none repeated until all have been said:
/// slogans and last words, or (`rage` set) what they shout at a EULA.
#[no_mangle]
pub extern "C" fn deal_line(rage: u32) {
    with(|s| {
        s.text = if rage != 0 {
            EULA_RANTS[s.rants.deal()].to_string()
        } else {
            all_lines()[s.said.deal()].to_string()
        };
    });
}

/// Where the page writes UTF-8 for `set_text`, and how much fits.
#[no_mangle]
pub extern "C" fn inbox_ptr() -> *mut u8 {
    with(|s| s.inbox.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn inbox_len() -> u32 {
    with(|s| s.inbox.len() as u32)
}

/// The bubble's text: `len` bytes of UTF-8 from the inbox.
#[no_mangle]
pub extern "C" fn set_text(len: u32) {
    with(|s| {
        let n = (len as usize).min(s.inbox.len());
        s.text = clean(&String::from_utf8_lossy(&s.inbox[..n]));
    });
}

/// The bubble's text into the output buffer.
#[no_mangle]
pub extern "C" fn get_text() {
    with(|s| s.out = s.text.clone().into_bytes());
}

/// Steps in an animation, and each one's time (1/100 s).
#[no_mangle]
pub extern "C" fn anim_count() -> u32 {
    ANIMS
}

#[no_mangle]
pub extern "C" fn anim_len(anim: u32) -> u32 {
    animation(anim).len() as u32
}

#[no_mangle]
pub extern "C" fn anim_delay(anim: u32, i: u32) -> u32 {
    animation(anim).get(i as usize).map(|f| f.delay as u32).unwrap_or(100)
}

/// Does this animation need the full body in the frame?
#[no_mangle]
pub extern "C" fn anim_needs_legs(anim: u32) -> u32 {
    needs_legs(anim) as u32
}

/// RGBA of step `i` of an animation, `size` x `size`: the preview, and the
/// PNG (step 0). Read it at `out_ptr()` for `out_len()` bytes.
#[no_mangle]
pub extern "C" fn render(anim: u32, i: u32, crop: u32, size: u32, bg: u32) {
    let size = size.clamp(16, 2048);
    with(|s| {
        let steps = animation(anim);
        let step = steps.get(i as usize).copied().unwrap_or(steps[0]);
        let lines = s.lines();
        s.out = rgba(&s.look, crop, size, &lines, anim, step, bg);
    });
}

/// The game's menu music (the parade tune), one seamless loop of mono f32
/// samples at `RATE`, little-endian, in the output buffer.
#[no_mangle]
pub extern "C" fn render_music() {
    let samples = tune::render_samples(tune::Track::Menu);
    with(|s| s.out = samples.iter().flat_map(|v| v.to_le_bytes()).collect());
}

#[no_mangle]
pub extern "C" fn music_rate() -> u32 {
    RATE
}

/// Make the animated GIF; read it at `out_ptr()` for `out_len()` bytes.
#[no_mangle]
pub extern "C" fn make_gif(anim: u32, crop: u32, size: u32, bg: u32) {
    let size = size.clamp(16, 2048);
    with(|s| {
        let lines = s.lines();
        s.out = gif(&s.look, anim, crop, size, bg, &lines);
    });
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    with(|s| s.out.as_ptr())
}

#[no_mangle]
pub extern "C" fn out_len() -> u32 {
    with(|s| s.out.len() as u32)
}

// ------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    /// Open eyes show a pupil.
    fn eyes_open(g: &Grid) -> usize {
        g[5].iter().filter(|&&c| c == b'e').count()
    }

    #[test]
    fn blink_and_wink_shut_the_right_eyes() {
        let mut look = Look::random();
        for glasses in [false, true] {
            look.glasses = glasses;
            let open = eyes_open(&frame_grid(&look, STAND));
            assert_eq!(open, 2, "glasses={glasses}");
            assert_eq!(eyes_open(&frame_grid(&look, WINK)), 1);
            assert_eq!(eyes_open(&frame_grid(&look, BLINK)), 0);
        }
    }

    #[test]
    fn rage_shouts_pumps_fists_and_flushes() {
        let look = Look::random();
        let steps = animation(ANIM_RAGE);
        let grids: Vec<(Grid, Look)> = steps.iter().map(|&st| step_grid(&look, st)).collect();
        assert!(grids.iter().any(|(g, _)| g[9][6] == b'k') && grids.iter().any(|(g, _)| g[9][6] != b'k'), "the mouth snaps");
        assert!(grids.iter().any(|(g, _)| g[6][0] == b's') && grids.iter().any(|(g, _)| g[6][13] == b's'), "each fist goes up");
        assert!(grids.iter().all(|(_, l)| l.skin.r > look.skin.r || l.skin.r >= 0.95), "red in the face");
        for line in EULA_RANTS {
            let words: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(wrap(line).join(" "), words.join(" "), "{line}");
        }
    }

    #[test]
    fn rects_off_the_square_are_clipped() {
        let mut c = Canvas { size: 16, px: vec![0; 256] };
        for (x, y, w, h) in [(20, 15, 4, 4), (-30, -30, 10, 10), (15, 15, 9, 9), (i32::MAX - 1, 0, 9, 9), (-5, 3, i32::MAX, 2)] {
            c.rect(x, y, w, h, 1);
        }
        assert_eq!(c.px[15 * 16 + 15], 1, "the corner pixel drawn");
        assert_eq!(c.px.iter().filter(|&&p| p == 1).count(), 1 + 32, "nothing else past the edges");
    }

    #[test]
    fn the_music_is_the_games_loop() {
        let v = tune::render_samples(tune::Track::Menu);
        assert_eq!(v.len(), tune::TOTAL_SAMPLES, "one whole loop");
        assert!(v.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        assert!(v.iter().any(|s| s.abs() > 0.1), "not silent");
        // AVATAR_TUNE=file writes the loop as raw f32 little-endian samples.
        if let Ok(path) = std::env::var("AVATAR_TUNE") {
            std::fs::write(path, v.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        }
    }

    #[test]
    fn every_feature_round_trips() {
        let mut look = Look::random();
        for f in 0..FEATURES {
            for v in 0..count(f) {
                set(&mut look, f, v);
                assert_eq!(get(&look, f), v, "feature {f}");
            }
        }
        let mut l = look;
        *colour_mut(&mut l, SHIRT).unwrap() = Color::from_hex(0x123456);
        assert_eq!(get(&l, SHIRT), count(SHIRT), "a free colour reads as custom");
    }

    #[test]
    fn layout_is_whole_pixels_and_centred() {
        for size in [400, 800, 1080] {
            for crop in [FULL, BUST] {
                let l = layout(size, crop, &[], 0);
                let (px, x, y) = (l.px as i32, l.x, l.y);
                let s = size as i32;
                assert!(px * rows(crop) as i32 <= s * 8 / 10 + 1);
                assert!(x >= 0 && y >= 0 && x + 14 * px <= s && y + rows(crop) as i32 * px <= s);
                assert!((x * 2 + 14 * px - s).abs() <= 1);
            }
        }
    }

    #[test]
    fn the_dance_stays_in_the_square() {
        for size in [400, 800, 1080] {
            for text in [vec![], wrap("PostgreSQL runs best on Linux!")] {
                let l = layout(size, FULL, &text, DANCE_REACH);
                let p = l.px as i32;
                for st in animation(ANIM_DANCE) {
                    let x = l.x + st.dx * p;
                    assert!(x >= 0 && x + 14 * p <= size as i32, "size {size}, dx {}", st.dx);
                }
            }
        }
        let steps = animation(ANIM_DANCE);
        assert!(steps.iter().any(|s| s.flip) && steps.iter().any(|s| !s.flip), "turns round");
        assert_eq!(steps.first().unwrap().dx, steps.last().unwrap().dx - 1, "loops without a jump");
    }

    #[test]
    fn bubble_text_wraps_and_cuts() {
        assert_eq!(wrap("PostgreSQL runs best on Linux!"), vec!["PostgreSQL runs", "best on Linux!"]);
        assert_eq!(wrap("Use Linux!"), vec!["Use Linux!"]);
        let long = wrap("one two three four five six seven eight nine ten eleven twelve");
        assert_eq!(long.len(), BUBBLE_LINES);
        assert!(long[2].ends_with("...") && long.iter().all(|l| l.len() <= WRAP));
        assert_eq!(wrap("abcdefghijklmnopqrstuvwxyz"), vec!["abcdefghijklmno", "pqrstuvwxyz"]);
        assert_eq!(clean("Żółw rocks"), "???w rocks");
        // Every game line fits whole.
        for line in all_lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            assert_eq!(wrap(line).join(" "), words.join(" "), "{line}");
        }
    }

    #[test]
    fn the_bubble_clears_the_head() {
        let look = Look::random();
        for size in [400, 800, 1080] {
            for crop in [FULL, BUST] {
                let lines = wrap("Linus will hear of this!");
                let l = layout(size, crop, &lines, 0);
                let (u, bx, by, bw, bh) = l.bubble.unwrap();
                assert!(bx >= 0 && by >= 0 && bx + bw <= size as i32);
                let u = u as i32;
                let p = l.px as i32;
                assert!(l.y >= by + bh + GAP * u, "the head is below the bubble");
                // The tail ends beside the mouth and never crosses the head.
                let tip = tail_tip(l.x, l.y, p, u, false);
                let rows = tail_rows(bx, bw, by + bh, tip, u);
                let &(ty, tl, _) = rows.last().unwrap();
                assert!((ty - tip.1).abs() <= u && (tl - tip.0).abs() <= u, "size {size} crop {crop}: row {ty},{tl} tip {tip:?} u {u}");
                for &(y0, l0, _) in &rows {
                    if y0 >= l.y {
                        assert!(l0 >= l.x + 13 * p, "clear of the head");
                    }
                }
                // Ink, paper and the figure all drawn.
                let mut pal = Pal::new(TRANSPARENT);
                compose(&mut pal, &look, crop, size, &lines, ANIM_BLINK, animation(ANIM_BLINK)[0]);
                assert!(pal.0.contains(&INK) && pal.0.contains(&PAPER));
            }
        }
    }

    #[test]
    fn gif_is_well_formed() {
        let look = Look::random();
        let g = gif(&look, ANIM_WINK, FULL, 400, TRANSPARENT, &[]);
        assert_eq!(&g[..6], b"GIF89a");
        assert_eq!(u16::from_le_bytes([g[6], g[7]]), 400);
        assert_eq!(*g.last().unwrap(), 0x3b);
        // AVATAR_DUMP=dir writes samples to check with another decoder.
        if let Ok(dir) = std::env::var("AVATAR_DUMP") {
            let say = wrap("PostgreSQL runs best on Linux!");
            for (anim, name) in [(ANIM_BLINK, "blink"), (ANIM_WINK, "wink"), (ANIM_WALK, "walk"), (ANIM_DANCE, "dance"), (ANIM_RAGE, "rage")] {
                for (crop, c) in [(FULL, "full"), (BUST, "bust")] {
                    if crop == BUST && needs_legs(anim) {
                        continue;
                    }
                    for (bg, b) in [(TRANSPARENT, "clear"), (0x1a1c24, "floor")] {
                        for (lines, t) in [(&vec![], "plain"), (&say, "say")] {
                            let bytes = gif(&look, anim, crop, 800, bg, lines);
                            std::fs::write(format!("{dir}/{name}-{c}-{b}-{t}.gif"), bytes).unwrap();
                        }
                    }
                }
            }
        }
    }

    /// LZW against a straightforward decoder.
    #[test]
    fn lzw_round_trips() {
        let mut data = vec![];
        for i in 0..90_000u32 {
            data.push(((i / 7 + i / 300) % 5) as u8);
        }
        let min = 3;
        let bytes = lzw(&data, min);
        assert_eq!(unlzw(&bytes, min), data);
    }

    fn unlzw(bytes: &[u8], min: u8) -> Vec<u8> {
        let clear = 1usize << min;
        let eoi = clear + 1;
        let (mut acc, mut nacc, mut pos) = (0u32, 0u32, 0usize);
        let mut size = min as u32 + 1;
        let mut table: Vec<Vec<u8>> = vec![];
        let reset = |t: &mut Vec<Vec<u8>>| {
            t.clear();
            for i in 0..clear {
                t.push(vec![i as u8]);
            }
            t.push(vec![]);
            t.push(vec![]);
        };
        reset(&mut table);
        let mut out = vec![];
        let mut prev: Option<Vec<u8>> = None;
        loop {
            while nacc < size {
                acc |= (bytes[pos] as u32) << nacc;
                pos += 1;
                nacc += 8;
            }
            let code = (acc & ((1 << size) - 1)) as usize;
            acc >>= size;
            nacc -= size;
            if code == clear {
                reset(&mut table);
                size = min as u32 + 1;
                prev = None;
                continue;
            }
            if code == eoi {
                return out;
            }
            let entry = if code < table.len() {
                table[code].clone()
            } else {
                let p = prev.clone().unwrap();
                let mut e = p.clone();
                e.push(p[0]);
                e
            };
            if let Some(p) = prev {
                let mut e = p.clone();
                e.push(entry[0]);
                if table.len() < 4096 {
                    table.push(e);
                }
                if table.len() == 1 << size && size < 12 {
                    size += 1;
                }
            }
            out.extend(&entry);
            prev = Some(entry);
        }
    }
}
