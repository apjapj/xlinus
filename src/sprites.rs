//! Pixel art: Tux, the props, and the kit hackers are built from.

use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::sync::atomic::{AtomicU32, Ordering};

/// Screen pixels per world unit, set from the camera each frame.
static PIXEL: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0

pub(crate) fn set_pixel_scale(s: f32) {
    if s.is_finite() && s > 0.0 {
        PIXEL.store(s.to_bits(), Ordering::Relaxed);
    }
}

/// Rounds a world position to the nearest screen pixel. Rounding to whole
/// world units instead moved figures in steps of 2-3 screen pixels in a big
/// window, and on a fast display (over 60 Hz) a slow walker stood still for
/// a frame or two and then jumped: jerky motion.
pub(crate) fn snap(v: f32) -> f32 {
    let s = f32::from_bits(PIXEL.load(Ordering::Relaxed));
    (v * s).round() / s
}

// The look of a hacker lives in look.rs, shared with the avatar maker.
#[path = "look.rs"]
mod look;
pub(crate) use look::*;

pub(crate) fn draw_pixels(g: &Grid, rows: std::ops::Range<usize>, x: f32, y: f32, px: f32, flip: bool, alpha: f32, look: &Look) {
    for r in rows.clone() {
        for c in 0..14 {
            if let Some(col) = look.color(g[r][c]) {
                let cx = if flip { 13 - c } else { c };
                let yy = y + (r - rows.start) as f32 * px;
                draw_rectangle(x + cx as f32 * px, yy, px, px, Color::new(col.r, col.g, col.b, alpha));
            }
        }
    }
}

pub(crate) const TUX: [&str; 9] = [
    "..kkkk..", ".kkkkkk.", ".kwkkwk.", ".kkookk.", "kkwwwwkk", "kwwwwwwk", "kwwwwwwk", ".kwwwwk.",
    ".oo..oo.",
];
// Small CRT Tux, winking with a smirk: the beak reaches over to one side. No
// fang at this size; one white pixel in the beak read as a gap, not a tooth.
pub(crate) const TUX_WINK: [&str; 9] = [
    "..kkkk..", ".kkkkkk.", ".kwkkkk.", ".kkoook.", "kkwwwwkk", "kwwwwwwk", "kwwwwwwk", ".kwwwwk.",
    ".oo..oo.",
];
// Big Tux for the level and game-over screens: a lopsided smirking beak, a wink
// frame, and two fangs (Linus says a penguin bit him once). The fangs are drawn
// as pointed triangles by `draw_big_tux`; square pixels made them look like bars.
const TUX_BIG: [&str; 19] = [
    ".....kkkkkk.....",
    "....kkkkkkkk....",
    "...kkkkkkkkkk...",
    "...kkwwkkwwkk...",
    "...kkwkkkkwkk...",
    "....kkoooooOk...",
    "....kkkOoooOk...",
    "....kkkkkkkkk...",
    "....kkkkkkkk....",
    "..kkkwwwwwwkkk..",
    ".kkkwwwwwwwwkkk.",
    ".kkwwwwwwwwwwkk.",
    "kkkwwwwwwwwwwkkk",
    "kkkwwwwwwwwwwkkk",
    ".kkwwwwwwwwwwkk.",
    ".kkkwwwwwwwwkkk.",
    "..kkkwwwwwwkkk..",
    ".ooooo....ooooo.",
    "oooooo....oooooo",
];
/// Fangs under the beak: (column, top row) in TUX_BIG cells, tip pointing down.
const TUX_BIG_FANGS: [(f32, f32); 2] = [(7.0, 6.6), (10.0, 7.0)];
/// The winking eye fully shut: no white left on that side.
const TUX_BIG_WINK_EYES: [&str; 2] = ["...kkwwkkkkkk...", "...kkwkkkkkkk..."];

/// Is a Tux winking at time `t`? Now and then, not like clockwork: time is cut
/// into slots of WINK_SLOT seconds, and in most slots he winks once, briefly,
/// at a random moment. `seed` keeps several Tuxes out of step.
pub(crate) fn winking(t: f32, seed: f32) -> bool {
    const WINK_SLOT: f32 = 6.5;
    const WINK_LEN: f32 = 0.3;
    let t = t + seed * 97.0;
    let slot = (t / WINK_SLOT).floor();
    // A cheap, steady hash of the slot number, two values in 0..1.
    let h = |k: f32| ((slot * 12.9898 + k * 78.233).sin() * 43758.547).fract().abs();
    if h(1.0) < 0.25 {
        return false; // he skips this one
    }
    let at = 1.0 + h(2.0) * (WINK_SLOT - 2.0 - WINK_LEN);
    let into = t - slot * WINK_SLOT;
    (at..at + WINK_LEN).contains(&into)
}

/// Big smirking Tux on a light disc, winking now and then.
pub(crate) fn draw_big_tux(cx: f32, cy: f32, px: f32, t: f32) {
    draw_circle(cx, cy, 10.0 * px, Color::new(0.62, 0.82, 0.97, 1.0));
    let mut rows = TUX_BIG;
    if winking(t, 0.0) {
        rows[3] = TUX_BIG_WINK_EYES[0];
        rows[4] = TUX_BIG_WINK_EYES[1];
    }
    sprite_c(&rows, cx, cy, px);
    let (x0, y0) = (snap(cx - 8.0 * px), snap(cy - TUX_BIG.len() as f32 * px / 2.0));
    for (col, row) in TUX_BIG_FANGS {
        let (x, y) = (x0 + col * px, y0 + row * px);
        draw_triangle(vec2(x, y), vec2(x + px, y), vec2(x + px / 2.0, y + px * 1.1), WHITE);
    }
}
// An original pointing hand (white glove, black outline), finger up. Drawn
// rotated to point at the last hacker of a wave.
const HAND: [&str; 15] = [
    "....kk......",
    "...kwwk.....",
    "...kwwk.....",
    "...kwwk.....",
    "...kwwkkk...",
    "...kwwkwwkk.",
    ".kkkwwkwwkwk",
    "kwwkwwwwwkwk",
    "kwwkwwwwwwwk",
    "kwwwwwwwwwwk",
    ".kwwwwwwwwwk",
    "..kwwwwwwwk.",
    "...kwwwwwwk.",
    "...kgggggk..",
    "...kkkkkkk..",
];

/// Which way the hand's finger points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Point {
    Up,
    Down,
    Left,
    Right,
}

/// The hand with its fingertip at (tip_x, tip_y).
pub(crate) fn draw_hand(tip_x: f32, tip_y: f32, px: f32, dir: Point) {
    let (h, w) = (HAND.len(), HAND[0].len());
    // The fingertip in the upright grid: row 0, column 4.5.
    let (tip_r, tip_c) = (0.0f32, 4.5f32);
    for (r, row) in HAND.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'k' => Color::new(0.04, 0.04, 0.05, 1.0),
                b'w' => Color::new(0.98, 0.98, 0.98, 1.0),
                b'g' => Color::new(0.78, 0.78, 0.81, 1.0),
                _ => continue,
            };
            // Offset of this pixel from the fingertip, in the upright grid
            // (dx right, dy down), turned so the finger points `dir`.
            let (dx, dy) = (c as f32 + 0.5 - tip_c, r as f32 + 0.5 - tip_r);
            let (rx, ry) = match dir {
                Point::Up => (dx, dy),
                Point::Down => (-dx, -dy),
                Point::Right => (-dy, dx),
                Point::Left => (dy, -dx),
            };
            let _ = (h, w);
            let x = snap(tip_x + (rx - 0.5) * px);
            let y = snap(tip_y + (ry - 0.5) * px);
            draw_rectangle(x, y, px, px, col);
        }
    }
}

// An original pixel elephant, in Postgres blue, facing right: big ear, eye,
// tusk, a trunk hanging down and a little tail.
const ELEPHANT: [&str; 13] = [
    "...........BBBBB....",
    "...BBBBBBBBbbbbbB...",
    "..BbbbbbbbbLLLbbbB..",
    ".BbbbbbbbbLLLLbkbbB.",
    "BBbbbbbbbbLLLLbbbbB.",
    ".BbbbbbbbbbLLLbbwbbB",
    ".BbbbbbbbbbbLbbbBBbB",
    ".BbbbbbbbbbbbbbB..bB",
    ".BbbbbbbbbbbbbB...bB",
    "..BbbbbbbbbbbbB..BbB",
    "..BbbBBBbbbBBbbB.BB.",
    "..Bbb...Bbb..Bbb....",
    "..BBB...BBB..BBB....",
];
/// The other step: legs swapped.
const ELEPHANT_LEGS: [&str; 2] = ["...Bbb.Bbb....Bbb...", "...BBB.BBB....BBB..."];
pub(crate) const ELEPHANT_W: f32 = 20.0;
pub(crate) const ELEPHANT_H: f32 = 13.0;

fn elephant_pal(ch: u8) -> Option<Color> {
    Some(match ch {
        b'b' => Color::new(0.20, 0.40, 0.57, 1.0),
        b'B' => Color::new(0.12, 0.24, 0.36, 1.0),
        b'L' => Color::new(0.36, 0.57, 0.75, 1.0),
        b'w' => WHITE,
        b'k' => Color::new(0.06, 0.06, 0.08, 1.0),
        _ => return None,
    })
}

/// The elephant with his feet centred on (cx, feet_y). Faces left when `flip`.
pub(crate) fn draw_elephant(cx: f32, feet_y: f32, px: f32, flip: bool, step: bool) {
    let mut rows = ELEPHANT;
    if step {
        rows[11] = ELEPHANT_LEGS[0];
        rows[12] = ELEPHANT_LEGS[1];
    }
    let x = snap(cx - ELEPHANT_W * px / 2.0);
    let y = snap(feet_y - ELEPHANT_H * px);
    draw_sprite(&rows, x, y, px, flip, &elephant_pal);
}

pub(crate) const DAEMON: [&str; 7] = ["r.....r", "rr...rr", ".rrrrr.", ".rwrwr.", ".rrrrr.", "..rrr..", ".r...r."];
pub(crate) const LEAF: [&str; 6] = ["....bb", "..bbbb", ".bbbb.", "bbbb..", "bbb...", "b....."];
pub(crate) const SUN: [&str; 5] = ["..y..", ".yyy.", "yyyyy", ".yyy.", "..y.."];
pub(crate) const ISO: [&str; 7] = ["..ggg..", ".gwwwg.", "gwwkwwg", "gwk.kwg", "gwwkwwg", ".gwwwg.", "..ggg.."];
pub(crate) const FLOPPY: [&str; 7] = ["ccssscc", "ccssscc", "ccccccc", "cwwwwwc", "cwwwwwc", "cwwwwwc", "ccccccc"];
/// A 9-track computer tape reel.
pub(crate) const REEL: [&str; 9] = [
    "...kkk...",
    "..kgggk..",
    ".kgkgkgk.",
    "kggkkkggk",
    "kgkkwkkgk",
    "kggkkkggk",
    ".kgkgkgk.",
    "..kgggk..",
    "...kkk...",
];
/// A 5.25" optical WORM cartridge: write once, read many. Blue caddy, metal
/// shutter, a yellow write-protect tab.
pub(crate) const WORM: [&str; 9] =
    ["kkkkkkkk", "kbbbbbbk", "kbsssssk", "kbsgggsk", "kbsgggsk", "kbsssssk", "kbbbbbbk", "kbbyybbk", "kkkkkkkk"];

/// Colours for REEL and WORM.
pub(crate) fn media_pal(ch: u8) -> Option<Color> {
    Some(match ch {
        b'k' => Color::new(0.06, 0.06, 0.08, 1.0),
        b'w' => WHITE,
        b'g' => Color::new(0.55, 0.56, 0.60, 1.0),
        b's' => Color::new(0.75, 0.76, 0.80, 1.0),
        b'b' => Color::new(0.16, 0.30, 0.58, 1.0),
        b'y' => Color::new(0.90, 0.75, 0.24, 1.0),
        _ => return None,
    })
}
/// A Santa hat for the holidays (season.rs), 14 wide like a figure: drawn
/// three pixels above the head, so the white brim sits on the hairline.
/// Faces right; the tip droops behind.
pub(crate) const SANTA_HAT: [&str; 5] = [
    "..w...........",
    "..rrrr........",
    "...rrrrrrR....",
    "..rrrrrrrrrR..",
    ".wwwwwwwwwwww.",
];
pub(crate) fn hat_pal(ch: u8) -> Option<Color> {
    Some(match ch {
        b'r' => Color::new(0.82, 0.10, 0.12, 1.0),
        b'R' => Color::new(0.58, 0.05, 0.08, 1.0),
        b'w' => Color::new(0.97, 0.97, 0.95, 1.0),
        _ => return None,
    })
}
pub(crate) const LAPTOP: [&str; 5] = ["kkkkkkkk", "kggggggk", "kggggggk", "kkkkkkkk", "ssssssss"];
/// The Mailing List Distractor's airmail envelope: striped border, grey flap.
pub(crate) const ENVELOPE: [&str; 8] = [
    "rrwbbwrrwbb",
    "bswwwwwwwsw",
    "wwswwwwwswr",
    "rwwswwwswwr",
    "rwwwssswwww",
    "wwwwwwwwwwb",
    "bwwwwwwwwwb",
    "bwrrwbbwrrw",
];

fn base_pal(ch: u8) -> Option<Color> {
    Some(match ch {
        b'k' => Color::new(0.06, 0.06, 0.08, 1.0),
        b'w' => WHITE,
        b's' => Color::new(0.75, 0.76, 0.80, 1.0),
        b'o' => TUX_ORANGE,
        b'O' => Color::new(0.70, 0.36, 0.04, 1.0),
        b'r' => Color::new(0.85, 0.12, 0.12, 1.0),
        b'b' => Color::new(0.25, 0.55, 1.0, 1.0),
        b'y' => Color::new(1.0, 0.80, 0.15, 1.0),
        b'g' => Color::new(0.55, 0.95, 1.0, 1.0),
        _ => return None,
    })
}

pub(crate) fn draw_sprite(rows: &[&str], x: f32, y: f32, px: f32, flip: bool, pal: &dyn Fn(u8) -> Option<Color>) {
    for (r, row) in rows.iter().enumerate() {
        let w = row.len();
        for (c, ch) in row.bytes().enumerate() {
            if let Some(col) = pal(ch) {
                let cx = if flip { w - 1 - c } else { c };
                draw_rectangle(x + cx as f32 * px, y + r as f32 * px, px, px, col);
            }
        }
    }
}

pub(crate) fn sprite_c(rows: &[&str], cx: f32, cy: f32, px: f32) {
    let w = rows[0].len() as f32 * px;
    let h = rows.len() as f32 * px;
    draw_sprite(rows, snap(cx - w / 2.0), snap(cy - h / 2.0), px, false, &base_pal);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_rounds_to_screen_pixels() {
        set_pixel_scale(2.4);
        // 10.3 world units = 24.72 screen px -> 25 px -> 10.4166 units
        assert!((snap(10.3) - 25.0 / 2.4).abs() < 1e-4);
        // Moving 0.42 units a frame (60 px/s at 144 Hz) changes the drawn
        // position on most frames, not one frame in two or three.
        let moved = (1..=24).filter(|&f| snap(f as f32 * 0.4167) != snap((f - 1) as f32 * 0.4167)).count();
        assert!(moved >= 20, "moved on {moved} of 24 frames");
        set_pixel_scale(1.0);
    }

    #[test]
    fn a_bag_deals_every_option_before_repeating() {
        let mut bag = Bag::new(7);
        let mut dealt = vec![];
        for _ in 0..70 {
            dealt.push(bag.deal());
        }
        for round in dealt.chunks(7) {
            let mut r = round.to_vec();
            r.sort();
            assert_eq!(r, (0..7).collect::<Vec<_>>());
        }
        assert!(dealt.windows(2).all(|w| w[0] != w[1]), "no back-to-back repeats across rounds");
    }

    #[test]
    fn seven_hackers_in_a_row_have_seven_hair_styles() {
        let fresh: Vec<u8> = Look::fresh(7).iter().map(|l| l.hair_style).collect();
        let mut sorted = fresh.clone();
        sorted.sort();
        assert_eq!(sorted, (0..7).collect::<Vec<u8>>(), "a fresh deck: all seven");
        // Any 7 in a row come from at most two rounds, so at least 4 differ.
        let mut deck = Deck::new();
        let looks: Vec<Look> = (0..40).map(|_| deck.deal()).collect();
        for w in looks.windows(7) {
            let mut styles: Vec<u8> = w.iter().map(|l| l.hair_style).collect();
            styles.sort();
            styles.dedup();
            assert!(styles.len() >= 4, "{styles:?}");
        }
    }
    #[test]
    fn every_look_builds_with_exactly_one_pair_of_eyes() {
        let mut look = Look::random();
        for hair in 0..HAIR.len() as u8 {
            for top in 0..TOPS.len() as u8 {
                for print in 0..=PRINTS.len() as u8 {
                    for bits in 0..8u8 {
                        for step in [false, true] {
                            look.hair_style = hair;
                            look.top = top;
                            look.print = print;
                            look.glasses = bits & 1 != 0;
                            look.beard = bits & 2 != 0;
                            look.shorts = bits & 4 != 0;
                            let g = look.grid(step);
                            // Pupils only on the eye row.
                            let pupils: usize = (0..21).map(|r| g[r].iter().filter(|&&c| c == b'e').count()).sum();
                            let eye_row = g[5].iter().filter(|&&c| c == b'e').count();
                            assert_eq!(pupils, eye_row);
                            assert!(eye_row == 2 || eye_row == 4, "one pair of eyes");
                            // No dark dots on the face below the eyes.
                            for r in 7..=10 {
                                assert!(!g[r].contains(&b'k') && !g[r].contains(&b'e'), "dark dot on face row {r}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn tux_sprites_are_rectangular() {
        for r in TUX_BIG.iter().chain(TUX_BIG_WINK_EYES.iter()) {
            assert_eq!(r.len(), 16, "{r}");
        }
        for r in TUX_WINK.iter() {
            assert_eq!(r.len(), 8, "{r}");
        }
    }

    #[test]
    fn tux_winks_now_and_then_not_like_clockwork() {
        let mut starts = vec![];
        let mut was = false;
        let mut t = 0.0f32;
        while t < 600.0 {
            let w = winking(t, 0.0);
            if w && !was {
                starts.push(t);
            }
            was = w;
            t += 0.01;
        }
        let gaps: Vec<f32> = starts.windows(2).map(|w| w[1] - w[0]).collect();
        let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
        let (lo, hi) = gaps.iter().fold((f32::MAX, 0.0f32), |(a, b), &g| (a.min(g), b.max(g)));
        assert!((6.0..11.0).contains(&mean), "mean gap {mean}");
        assert!(lo > 2.0, "no two winks close together: {lo}");
        assert!(hi - lo > 5.0, "gaps vary: {lo}..{hi}");
        assert!(!winking(0.5, 0.0), "not straight away");
    }

    #[test]
    fn rage_face_keeps_one_pair_of_eyes_and_shouts() {
        let mut look = Look::random();
        for glasses in [true, false] {
            look.glasses = glasses;
            look.hair_style = 0;
            for open in [false, true] {
                let mut g = look.grid(false);
                rage_face(&mut g, glasses, open);
                let pupils: usize = (0..21).map(|r| g[r].iter().filter(|&&c| c == b'e').count()).sum();
                assert_eq!(pupils, 2, "glasses={glasses}");
                assert_eq!(g[9][6] == b'k', open, "mouth opens and shuts");
                if std::env::var("XLINUS_DUMP").is_ok() {
                    println!("glasses={glasses} open={open}");
                    for r in &g[..12] {
                        println!("  {}", String::from_utf8_lossy(r));
                    }
                }
            }
        }
    }
}
