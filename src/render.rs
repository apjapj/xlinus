//! Drawing the lab, the hackers, the tray and the menus.

use macroquad::prelude::*;

use crate::VERSION;
use crate::game::{
    ALERT, BAIT_COOLDOWN, BAIT_LEVEL, BUCKET, BaitKind, Carry, Drag, EULA_BOX, EULA_RADIUS,
    Game, H, HUD_H, Hacker, Item, ItemKind, Kind, MState, M_H, M_W, ELEPHANT_PX, Machine, Mode, OK_GREEN, PX,
    OsKind, PIZZA_BOX, PIZZA_FLOOR, PIZZA_SLICES, PURGE, PURGE_COOLDOWN, RANT_HEAD, RANT_LINES, Stall,
    TERM_GREEN, TRAY_Y, TRIVIA, W,
};
use crate::achievements;
use crate::scores;
use crate::sprites::{
    DAEMON, ELEPHANT_H, ELEPHANT_W, FLOPPY, HACKER_H, HACKER_W, ISO, LAPTOP, LEAF, REEL, ENVELOPE, SUN, TUX, TUX_ORANGE, WORM, media_pal, SANTA_HAT, hat_pal,
    TUX_WINK, Point, snap, draw_big_tux, draw_elephant, draw_hand, draw_pixels, draw_sprite, sprite_c, winking,
};

const BG: Color = Color::new(0.10, 0.11, 0.14, 1.0);
const TILE: Color = Color::new(0.15, 0.17, 0.21, 1.0);
const COAX: Color = Color::new(0.85, 0.72, 0.15, 1.0);

pub(crate) fn text_c(text: &str, cx: f32, y: f32, size: u16, color: Color) {
    let d = measure_text(text, None, size, 1.0);
    draw_text(text, snap(cx - d.width / 2.0), snap(y), size as f32, color);
}

/// An open pizza box seen from above: lid flipped up behind with the shop's
/// label, the pie in the base. `p` is the centre of the pie.
fn draw_pizza(p: Vec2, slices: u8, scale: f32, t: f32) {
    use std::f32::consts::TAU;
    let s = scale;
    let card = Color::new(0.82, 0.65, 0.42, 1.0);
    let card_dark = Color::new(0.58, 0.44, 0.27, 1.0);
    let card_in = Color::new(0.72, 0.55, 0.34, 1.0);
    let (bw, bh, lh) = (72.0 * s, 66.0 * s, 30.0 * s);
    let (bx, by) = (p.x - bw / 2.0, p.y - bh / 2.0);

    // Shadow, lid, base.
    draw_rectangle(bx + 3.0 * s, by - lh + 4.0 * s, bw, bh + lh, Color::new(0.0, 0.0, 0.0, 0.35));
    draw_rectangle(bx + 2.0 * s, by - lh, bw - 4.0 * s, lh, Color::new(0.88, 0.72, 0.48, 1.0));
    draw_rectangle_lines(bx + 2.0 * s, by - lh, bw - 4.0 * s, lh, 1.5, card_dark);
    let band = Color::new(0.78, 0.14, 0.12, 1.0);
    draw_rectangle(bx + 6.0 * s, by - lh + 5.0 * s, bw - 12.0 * s, lh - 10.0 * s, band);
    let size = (15.0 * s).max(9.0) as u16;
    for dx in [0.0, 1.0] {
        text_c("PIZZA", p.x + dx, by - lh / 2.0 + size as f32 * 0.35, size, WHITE);
    }
    draw_rectangle(bx, by, bw, bh, card);
    draw_rectangle(bx + 4.0 * s, by + 4.0 * s, bw - 8.0 * s, bh - 8.0 * s, card_in);
    draw_rectangle_lines(bx, by, bw, bh, 2.0, card_dark);

    // The pie: crust, sauce rim, cheese.
    let r = 28.0 * s;
    draw_circle(p.x, p.y, r + 1.5 * s, Color::new(0.55, 0.32, 0.12, 1.0));
    draw_circle(p.x, p.y, r, Color::new(0.88, 0.60, 0.26, 1.0));
    draw_circle(p.x, p.y, r - 4.0 * s, Color::new(0.80, 0.24, 0.14, 1.0));
    draw_circle(p.x, p.y, r - 5.5 * s, Color::new(1.0, 0.84, 0.38, 1.0));
    for (k, &(rr, a)) in [(0.35f32, 0.4f32), (0.6, 1.7), (0.5, 2.9), (0.7, 4.0), (0.3, 5.2), (0.65, 5.9)].iter().enumerate() {
        let c = p + vec2(a.cos(), a.sin()) * r * rr;
        draw_circle(c.x, c.y, (2.5 + k as f32 % 2.0) * s, Color::new(1.0, 0.93, 0.62, 1.0));
    }
    let n = PIZZA_SLICES as usize;
    for k in 0..n {
        let a = k as f32 / n as f32 * TAU;
        // Two slices of pepperoni and a basil leaf per slice.
        for (rr, da) in [(0.38, 0.55), (0.68, 0.40)] {
            let c = p + vec2((a + da).cos(), (a + da).sin()) * r * rr;
            draw_circle(c.x, c.y, 3.6 * s, Color::new(0.62, 0.10, 0.10, 1.0));
            draw_circle(c.x, c.y, 2.8 * s, Color::new(0.82, 0.20, 0.16, 1.0));
            draw_circle(c.x - 1.0 * s, c.y - 1.0 * s, 0.9 * s, Color::new(1.0, 0.55, 0.45, 1.0));
        }
        let c = p + vec2((a + 0.85).cos(), (a + 0.85).sin()) * r * 0.55;
        draw_rectangle(c.x - 1.0 * s, c.y - 1.0 * s, 2.5 * s, 2.0 * s, Color::new(0.20, 0.55, 0.20, 1.0));
        // Cut lines.
        let e = p + vec2(a.cos(), a.sin()) * (r - 1.0 * s);
        draw_line(p.x, p.y, e.x, e.y, (1.2 * s).max(1.0), Color::new(0.78, 0.55, 0.22, 1.0));
    }
    // Eaten slices leave greasy cardboard and crumbs.
    for k in slices as usize..n {
        let a0 = k as f32 / n as f32 * TAU;
        let steps = 5;
        for j in 0..steps {
            let u0 = a0 + j as f32 / steps as f32 * TAU / n as f32;
            let u1 = a0 + (j + 1) as f32 / steps as f32 * TAU / n as f32;
            let rr = r + 2.0 * s;
            draw_triangle(p, p + vec2(u0.cos(), u0.sin()) * rr, p + vec2(u1.cos(), u1.sin()) * rr, card_in);
        }
        let m = a0 + TAU / n as f32 / 2.0;
        let g = p + vec2(m.cos(), m.sin()) * r * 0.55;
        draw_circle(g.x, g.y, 5.0 * s, Color::new(0.62, 0.45, 0.24, 0.8));
        for (cr, ca) in [(0.3, -0.2), (0.8, 0.25), (0.6, 0.1)] {
            let c = p + vec2((m + ca).cos(), (m + ca).sin()) * r * cr;
            draw_rectangle(c.x, c.y, 1.8 * s, 1.8 * s, Color::new(0.88, 0.60, 0.26, 1.0));
        }
    }
    // Steam while there is pizza left.
    if slices > 0 && s >= 0.8 {
        for k in 0..3 {
            let ph = (t * 0.8 + k as f32 / 3.0).fract();
            let x = p.x + (k as f32 - 1.0) * 14.0 * s + (ph * 9.0 + k as f32).sin() * 3.0 * s;
            let y = p.y - 6.0 * s - ph * 30.0 * s;
            draw_circle(x, y, (2.0 + ph * 3.0) * s, Color::new(1.0, 1.0, 1.0, 0.35 * (1.0 - ph)));
        }
    }
}

fn draw_eula(p: Vec2, scale: f32) {
    let s = scale;
    let (w, h) = (52.0 * s, 60.0 * s);
    for k in (0..3).rev() {
        let o = k as f32 * 3.0 * s;
        draw_rectangle(p.x - w / 2.0 + o, p.y - h / 2.0 + o, w, h, Color::new(0.95, 0.95, 0.90, 1.0));
        draw_rectangle_lines(p.x - w / 2.0 + o, p.y - h / 2.0 + o, w, h, 1.0, GRAY);
    }
    // Big, bold, unmissable: the joke only works if you can read it.
    let size = (24.0 * s).max(14.0) as u16;
    let ink = Color::new(0.70, 0.08, 0.08, 1.0);
    let ty = p.y - h / 2.0 + size as f32 * 0.95;
    for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        text_c("EULA", p.x + dx, ty + dy, size, ink);
    }
    for k in 0..4 {
        draw_rectangle(p.x - w / 2.0 + 6.0 * s, ty + 6.0 * s + k as f32 * 6.0 * s, w - 12.0 * s, 1.5, GRAY);
    }
}

/// A scrolling news strip under the HUD (row 0) or just below that (row 1).
/// `left` is how long it has to run; it fades out over the last half second.
fn draw_ticker(news: &str, row: f32, left: f32, t: f32, bg: Color, edge: Color, ink: Color) {
    let a = left.min(0.5) / 0.5;
    let h = 22.0;
    let y = HUD_H + row * h;
    draw_rectangle(0.0, y, W, h, Color::new(bg.r, bg.g, bg.b, 0.92 * a));
    draw_line(0.0, y + h, W, y + h, 1.0, Color::new(edge.r, edge.g, edge.b, a));
    let size = 18u16;
    let span = measure_text(news, None, size, 1.0).width;
    let mut x = -((t * 150.0) % span);
    while x < W {
        draw_text(news, snap(x), y + 16.0, size as f32, Color::new(ink.r, ink.g, ink.b, a));
        x += span;
    }
}

/// Postgres-blue strip after the elephant runs VACUUM.
fn draw_vacuum_ticker(n: u32, row: f32, left: f32, t: f32) {
    let news = format!(
        "***  VACUUM FULL: {n} dead tuples removed  ***  autovacuum launcher started  ***  ANALYZE complete  \
         ***  0 rows locked, 0 penguins harmed  ***  PostgreSQL runs best on Linux  "
    );
    let (bg, edge, ink) = (Color::new(0.12, 0.26, 0.40, 1.0), Color::new(0.45, 0.68, 0.90, 1.0), Color::new(0.88, 0.95, 1.0, 1.0));
    draw_ticker(&news, row, left, t, bg, edge, ink);
}

/// Red strip for as long as the Slashdot traffic spike lasts: a fixed label
/// you can read mid-fight, counting down over its last seconds.
fn draw_slashdot_label(left: f32, count: Option<u32>) {
    let a = left.min(0.5) / 0.5;
    let (y, h) = (HUD_H, 22.0);
    draw_rectangle(0.0, y, W, h, Color::new(0.55, 0.06, 0.05, 0.92 * a));
    draw_line(0.0, y + h, W, y + h, 1.0, Color::new(1.0, 0.45, 0.35, a));
    let text = match count {
        Some(n) => format!("SLASHDOTTED!   {n}"),
        None => "SLASHDOTTED!".to_string(),
    };
    text_c(&text, W / 2.0, y + 17.0, 22, Color::new(1.0, 0.92, 0.6, a));
}

/// The Slashdot news, scrolling, once the dust has settled (level done).
fn draw_slashdot_ticker(left: f32, t: f32) {
    const NEWS: &str = "***  SLASHDOTTED!  ***  Your lab made the front page  ***  Here comes everyone  \
                        ***  Load average: 42.00  ***  First post!  ";
    let a = left.min(0.5) / 0.5; // fades out as the spike ends
    let (y, h) = (HUD_H, 22.0);
    draw_rectangle(0.0, y, W, h, Color::new(0.55, 0.06, 0.05, 0.92 * a));
    draw_line(0.0, y + h, W, y + h, 1.0, Color::new(1.0, 0.45, 0.35, a));
    let size = 18u16;
    let span = measure_text(NEWS, None, size, 1.0).width;
    let mut x = -((t * 150.0) % span);
    while x < W {
        draw_text(NEWS, snap(x), y + 16.0, size as f32, Color::new(1.0, 0.92, 0.6, a));
        x += span;
    }
}

/// A comic speech bubble whose tail points down at (x, y).
fn draw_bubble(text: &str, x: f32, y: f32, alpha: f32) {
    let size = 16u16;
    let d = measure_text(text, None, size, 1.0);
    let (w, h) = (d.width + 14.0, 22.0);
    let bx = (x - w / 2.0).clamp(4.0, W - w - 4.0);
    let by = (y - h - 8.0).max(HUD_H + 4.0);
    let ink = Color::new(0.08, 0.08, 0.1, alpha);
    let paper = Color::new(1.0, 1.0, 0.96, alpha);
    let tx = x.clamp(bx + 8.0, bx + w - 8.0);
    // Outline first, then paper, so the tail joins the box cleanly.
    draw_triangle(vec2(tx - 7.0, by + h - 1.0), vec2(tx + 7.0, by + h - 1.0), vec2(x, by + h + 9.0), ink);
    draw_rectangle(bx - 2.0, by - 2.0, w + 4.0, h + 4.0, ink);
    draw_rectangle(bx, by, w, h, paper);
    draw_triangle(vec2(tx - 4.5, by + h - 1.0), vec2(tx + 4.5, by + h - 1.0), vec2(x, by + h + 5.5), paper);
    draw_text(text, snap(bx + 7.0), snap(by + 16.0), size as f32, ink);
}

fn draw_hacker(h: &Hacker, t: f32) {
    let px = h.px();
    let alpha = if let Mode::Down(dt) = h.mode { (dt / 0.9).min(1.0) } else { 1.0 };
    let rage = matches!(h.mode, Mode::Stall(_, Stall::Read));
    let moving = !matches!(h.mode, Mode::Install(..) | Mode::Stall(..));
    let stomp = rage && ((t * 8.0) as i32) % 2 == 1;
    let mut look = h.look;
    let mut grid = look.grid((moving && (h.walk as i32) % 2 == 1) || stomp);
    if rage {
        // Red in the face, fists in the air, stomping on the spot.
        let flush = 0.55 + 0.25 * (t * 10.0).sin().abs();
        look = look.raging(&mut grid, flush, ((t * 6.0) as i32) % 2 == 0, ((t * 7.0) as i32) % 2 == 0);
    }
    let w = HACKER_W * px;
    let hh = HACKER_H * px;
    let x = snap(h.pos.x - w / 2.0);
    let bob = if rage { -snap((t * 16.0).sin().abs() * 4.0) } else { 0.0 };
    let y = snap(h.pos.y - hh) + bob;

    draw_rectangle(x + 4.0, h.pos.y - 2.0, w - 8.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.3 * alpha));

    if h.down() {
        // Squashed: only the head shows above the floor, seeing stars.
        draw_pixels(&grid, 0..11, x, h.pos.y - 11.0 * px, px, h.face_left, alpha, &h.look);
        let st = ["*  .", ". * ", " . *"][((t * 8.0) as usize) % 3];
        draw_text(st, x + 4.0, h.pos.y - 11.0 * px - 4.0, 22.0, Color::new(1.0, 0.9, 0.3, alpha));
        return;
    }

    if h.kind == Kind::Architect {
        // Rolling rack of 386s in front of him.
        let rx = if h.face_left { x - 50.0 } else { x + w + 6.0 };
        let ry = h.pos.y - 92.0;
        draw_rectangle(rx, ry, 44.0, 86.0, Color::new(0.20, 0.20, 0.22, 1.0));
        for k in 0..4 {
            let by = ry + 4.0 + k as f32 * 20.0;
            draw_rectangle(rx + 3.0, by, 38.0, 17.0, Color::new(0.86, 0.82, 0.70, 1.0));
            draw_text("386", rx + 7.0, by + 13.0, 14.0, Color::new(0.3, 0.3, 0.3, 1.0));
            let led = if ((t * 5.0) as i32 + k) % 2 == 0 { OK_GREEN } else { Color::new(0.2, 0.4, 0.2, 1.0) };
            draw_rectangle(rx + 33.0, by + 6.0, 4.0, 4.0, led);
        }
        draw_rectangle(rx + 4.0, ry + 86.0, 6.0, 6.0, BLACK);
        draw_rectangle(rx + 34.0, ry + 86.0, 6.0, 6.0, BLACK);
        for k in 0..3u8 {
            let c = if k < h.clicks { ALERT } else { Color::new(0.3, 0.3, 0.3, 1.0) };
            draw_rectangle(x + 6.0 + k as f32 * 16.0, y - 12.0, 12.0, 6.0, c);
        }
    }

    draw_pixels(&grid, 0..21, x, y, px, h.face_left, 1.0, &look);
    if crate::season::festive() {
        draw_sprite(&SANTA_HAT, x, y - 3.0 * px, px, h.face_left, &hat_pal);
    }

    // What he holds, at the front hand.
    let hand = if h.face_left { vec2(x - 6.0, y + 14.0 * px) } else { vec2(x + w - 12.0, y + 14.0 * px) };
    match (h.kind, h.carry) {
        (Kind::Hopper, Carry::Iso) => {
            // A fan of discs from his CD wallet: a new distro every week.
            for (k, rim) in [Color::new(1.0, 0.55, 0.1, 1.0), Color::new(0.85, 0.2, 0.25, 1.0), Color::new(0.55, 0.35, 0.9, 1.0)]
                .iter()
                .enumerate()
            {
                let c = vec2(hand.x + 2.0 + k as f32 * 7.0, hand.y + 4.0 + k as f32 * 3.0);
                draw_circle(c.x, c.y, 9.0, *rim);
                draw_circle(c.x, c.y, 7.0, Color::new(0.9, 0.92, 0.95, 1.0));
                draw_circle(c.x, c.y, 2.0, Color::new(0.2, 0.2, 0.25, 1.0));
            }
        }
        (_, Carry::Iso) => {
            let glow = 0.25 + 0.15 * (t * 6.0).sin();
            draw_circle(hand.x + 9.0, hand.y + 9.0, 15.0, Color::new(0.5, 0.95, 1.0, glow));
            sprite_c(&ISO, hand.x + 9.0, hand.y + 9.0, 2.5);
        }
        (_, Carry::OsDisk(_)) => {
            draw_sprite(&FLOPPY, hand.x, hand.y, 2.5, false, &|c| match c {
                b'c' => Some(Color::new(0.3, 0.3, 0.35, 1.0)),
                b's' => Some(Color::new(0.75, 0.75, 0.8, 1.0)),
                b'w' => Some(WHITE),
                _ => None,
            });
        }
        (Kind::Rusher, _) => {
            sprite_c(&LAPTOP, hand.x + 10.0, hand.y + 6.0, 3.0);
            let dir = if h.face_left { 1.0 } else { -1.0 };
            for k in 0..3 {
                let lx = h.pos.x + dir * (w / 2.0 + 6.0 + k as f32 * 7.0);
                let ly = y + 20.0 + k as f32 * 14.0;
                draw_line(lx, ly, lx + dir * 12.0, ly, 2.0, Color::new(1.0, 1.0, 1.0, 0.5));
            }
        }
        (Kind::Distractor, _) => sprite_c(&ENVELOPE, hand.x + 8.0, hand.y + 4.0, 2.5),
        _ => {}
    }
    match h.mode {
        Mode::Stall(_, Stall::Eat) => {
            let bob = snap((t * 6.0).sin() * 2.0);
            draw_text("nom", h.pos.x - 12.0, y - 6.0 + bob, 18.0, TUX_ORANGE);
        }
        Mode::Stall(_, Stall::Read) => {
            let curse = ["#@!%", "&*#!", "%@#&"][((t * 5.0) as usize) % 3];
            draw_text(curse, h.pos.x - 18.0, y - 8.0, 22.0, ALERT);
            // Stomp dust.
            if ((t * 8.0) as i32) % 2 == 1 {
                draw_rectangle(h.pos.x - 22.0, h.pos.y - 3.0, 5.0, 3.0, Color::new(0.6, 0.6, 0.6, 0.6));
                draw_rectangle(h.pos.x + 18.0, h.pos.y - 3.0, 5.0, 3.0, Color::new(0.6, 0.6, 0.6, 0.6));
            }
        }
        _ => {}
    }
    if h.buff > 0.0 {
        draw_text("!!", h.pos.x - 8.0, y - 4.0, 22.0, Color::new(1.0, 0.85, 0.3, 1.0));
    }
}

fn draw_os_badge(m: &Machine, c: Vec2) {
    match m.os {
        OsKind::FreeBsd => sprite_c(&DAEMON, c.x, c.y, 3.0),
        OsKind::Solaris => sprite_c(&SUN, c.x, c.y, 4.0),
        OsKind::Minix => {
            draw_text("minix", c.x - 18.0, c.y - 2.0, 14.0, TERM_GREEN);
            draw_text("$ _", c.x - 18.0, c.y + 10.0, 14.0, TERM_GREEN);
        }
        OsKind::HpUx => {
            let amber = Color::new(1.0, 0.70, 0.2, 1.0);
            draw_text(if m.alt { "AIX" } else { "HP-UX" }, c.x - 18.0, c.y - 2.0, 14.0, amber);
            draw_text("login:", c.x - 18.0, c.y + 10.0, 14.0, amber);
        }
        OsKind::Haiku => sprite_c(&LEAF, c.x, c.y, 4.0),
    }
}

fn draw_machine(m: &Machine, progress: Option<f32>, hl: bool, t: f32) {
    let x = m.pos.x - M_W / 2.0;
    let y = m.pos.y - M_H / 2.0;
    let dark = Color::new(0.08, 0.08, 0.10, 1.0);
    let (case, trim) = match m.os {
        OsKind::FreeBsd => (Color::new(0.62, 0.63, 0.66, 1.0), Color::new(0.40, 0.40, 0.44, 1.0)),
        OsKind::Solaris => (Color::new(0.40, 0.22, 0.52, 1.0), Color::new(0.90, 0.70, 0.20, 1.0)),
        OsKind::Minix => (Color::new(0.86, 0.82, 0.68, 1.0), Color::new(0.62, 0.58, 0.48, 1.0)),
        OsKind::HpUx => (Color::new(0.18, 0.20, 0.26, 1.0), Color::new(0.30, 0.45, 0.80, 1.0)),
        OsKind::Haiku => (Color::new(0.90, 0.88, 0.80, 1.0), Color::new(0.25, 0.55, 1.0, 1.0)),
    };
    draw_rectangle(x - 4.0, y + M_H - 4.0, M_W + 8.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.3));
    match m.os {
        OsKind::Solaris => {
            // Pizza-box workstation under the monitor.
            draw_rectangle(x - 4.0, y + 44.0, M_W + 8.0, 12.0, case);
            draw_rectangle(x - 4.0, y + 44.0, M_W + 8.0, 2.0, trim);
        }
        OsKind::HpUx => {
            // Chunky enterprise tower.
            draw_rectangle(x + M_W + 2.0, y - 6.0, 16.0, M_H + 4.0, case);
            draw_rectangle_lines(x + M_W + 2.0, y - 6.0, 16.0, M_H + 4.0, 2.0, trim);
            for k in 0..4 {
                let on = ((t * 3.0) as i32 + k) % 3 == 0;
                draw_rectangle(x + M_W + 8.0, y + k as f32 * 8.0, 4.0, 3.0, if on { OK_GREEN } else { dark });
            }
            draw_rectangle(x + 18.0, y + 44.0, 28.0, 12.0, case);
        }
        OsKind::FreeBsd => {
            draw_rectangle(x - 14.0, y + 10.0, 12.0, M_H - 10.0, case);
            draw_rectangle(x - 12.0, y + 16.0, 8.0, 2.0, dark);
            draw_rectangle(x + 22.0, y + 44.0, 20.0, 12.0, trim);
        }
        _ => draw_rectangle(x + 22.0, y + 44.0, 20.0, 12.0, trim),
    }
    // Monitor
    draw_rectangle(x, y, M_W, 44.0, case);
    draw_rectangle_lines(x, y, M_W, 44.0, 2.0, trim);
    let sc = Rect::new(x + 6.0, y + 5.0, M_W - 12.0, 32.0);
    let screen_bg = match (m.state, m.os) {
        (MState::Clean, OsKind::Haiku) => Color::new(1.0, 0.85, 0.35, 1.0),
        (MState::Clean, OsKind::Solaris) => Color::new(0.15, 0.10, 0.25, 1.0),
        (MState::Clean, OsKind::FreeBsd) => Color::new(0.20, 0.22, 0.28, 1.0),
        (MState::Clean, _) => Color::new(0.05, 0.07, 0.08, 1.0),
        // Infected: bright "penguin sky" so the black-and-white Tux pops.
        _ => Color::new(0.62, 0.82, 0.97, 1.0),
    };
    draw_rectangle(sc.x, sc.y, sc.w, sc.h, screen_bg);
    let c = sc.center();
    if m.infected() {
        // A smug Tux who winks now and then, each screen in its own time.
        let smug = winking(t, m.pos.x * 0.013 + m.pos.y * 0.007);
        sprite_c(if smug { &TUX_WINK } else { &TUX }, c.x, c.y, 3.0);
    } else {
        draw_os_badge(m, c);
    }
    if m.state == MState::Tainted && (t * 4.0).fract() < 0.7 {
        draw_rectangle(x - 10.0, y - 18.0, M_W + 20.0, 15.0, ALERT);
        text_c("KERNEL TAINTED", m.pos.x, y - 6.0, 15, WHITE);
    }
    if m.flash > 0.0 {
        draw_rectangle(x, y, M_W, 44.0, Color::new(1.0, 1.0, 1.0, m.flash * 0.7));
    }
    if hl {
        draw_rectangle_lines(x - 6.0, y - 6.0, M_W + 12.0, M_H + 12.0, 3.0, OK_GREEN);
    }
    let label = if m.purge_hits > 0 { format!("{} 1/2", m.name()) } else { m.name().to_string() };
    let lc = if m.infected() { Color::new(0.55, 0.55, 0.55, 1.0) } else { m.os.color() };
    text_c(&label, m.pos.x, y + M_H + 14.0, 15, lc);
    if m.os == OsKind::Haiku && !m.be_done && !m.infected() {
        let p = (m.be_timer / 12.0).min(1.0);
        draw_rectangle(x, y + M_H + 18.0, M_W * p, 3.0, Color::new(0.5, 0.8, 1.0, 1.0));
    }
    if let Some(p) = progress {
        draw_rectangle(x, y - 10.0, M_W, 6.0, Color::new(0.0, 0.0, 0.0, 0.7));
        draw_rectangle(x, y - 10.0, M_W * p.min(1.0), 6.0, TUX_ORANGE);
    }
}

fn draw_item(it: &Item, machines: &[Machine], t: f32) {
    match it.kind {
        ItemKind::Iso => {
            let glow = 0.25 + 0.15 * (t * 6.0).sin();
            draw_circle(it.pos.x, it.pos.y, 15.0, Color::new(0.5, 0.95, 1.0, glow));
            sprite_c(&ISO, it.pos.x, it.pos.y, 3.0);
        }
        ItemKind::OsDisk(k) => {
            let m = &machines[k];
            let col = m.os.color();
            draw_sprite(&FLOPPY, it.pos.x - 10.5, it.pos.y - 10.5, 3.0, false, &|c| match c {
                b'c' => Some(col),
                b's' => Some(Color::new(0.75, 0.75, 0.8, 1.0)),
                b'w' => Some(WHITE),
                _ => None,
            });
            text_c(m.name(), it.pos.x, it.pos.y + 22.0, 13, WHITE);
        }
    }
}

pub(crate) fn draw_world(g: &Game, t: f32) {
    draw_rectangle(0.0, 0.0, W, H, BG);
    let mut row = 0;
    let mut y = HUD_H;
    while y < TRAY_Y {
        let mut x = if row % 2 == 0 { 0.0 } else { -40.0 };
        while x < W {
            draw_rectangle_lines(x, y, 80.0, 48.0, 1.0, TILE);
            x += 80.0;
        }
        y += 48.0;
        row += 1;
    }

    // Thicknet coax, with packets crawling along it during a storm.
    for e in &g.edges {
        let a = g.machines[e.a].pos + vec2(0.0, 26.0);
        let b = g.machines[e.b].pos + vec2(0.0, 26.0);
        draw_line(a.x, a.y, b.x, b.y, 5.0, Color::new(0.35, 0.30, 0.08, 1.0));
        draw_line(a.x, a.y, b.x, b.y, 3.0, COAX);
        if e.progress > 0.0 {
            let (from, to) = if g.machines[e.a].infected() { (a, b) } else { (b, a) };
            for k in 0..3 {
                let f = (e.progress - k as f32 * 0.07).max(0.0);
                let p = from.lerp(to, f);
                draw_rectangle(p.x - 3.0, p.y - 3.0, 6.0, 6.0, TUX_ORANGE);
            }
        }
    }

    let mut progress: Vec<Option<f32>> = vec![None; g.machines.len()];
    for h in &g.hackers {
        if let Mode::Install(m, tt) = h.mode {
            progress[m] = Some(tt / (g.install_time() * g.machines[m].os.resilience()));
        }
    }
    for b in &g.baits {
        match b.kind {
            BaitKind::Pizza => draw_pizza(b.pos, b.slices, PIZZA_FLOOR, t),
            BaitKind::Eula => {
                draw_circle_lines(b.pos.x, b.pos.y, EULA_RADIUS, 1.0, Color::new(1.0, 0.4, 0.3, 0.35));
                draw_eula(b.pos, 1.0);
                text_c("p. 1 of 300", b.pos.x, b.pos.y + 44.0, 13, LIGHTGRAY);
            }
        }
    }
    for it in &g.items {
        draw_item(it, &g.machines, t);
    }

    if let Some(e) = &g.elephant {
        draw_elephant(e.pos.x, e.pos.y, ELEPHANT_PX, e.dir < 0.0, (t * 4.0) as i32 % 2 == 0);
        if !e.vacuumed && (30.0..W - 30.0).contains(&e.pos.x) && e.age < 6.0 {
            draw_bubble("Need a VACUUM?", e.pos.x, e.pos.y - ELEPHANT_H * ELEPHANT_PX - 6.0, 1.0);
        }
    }

    // Draw machines and hackers by depth.
    let mut order: Vec<(f32, bool, usize)> = vec![];
    for (i, m) in g.machines.iter().enumerate() {
        order.push((m.pos.y + M_H / 2.0, true, i));
    }
    for (i, h) in g.hackers.iter().enumerate() {
        order.push((h.pos.y, false, i));
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let under = g.machine_at(g.cursor);
    for (_, is_m, i) in order {
        if is_m {
            let m = &g.machines[i];
            let ok = match g.drag {
                Drag::Purge => m.infected(),
                Drag::Item(ItemKind::OsDisk(k)) => k == i && m.infected(),
                _ => false,
            };
            draw_machine(m, progress[i], ok && under == Some(i), t);
        } else {
            draw_hacker(&g.hackers[i], t);
        }
    }

    // The Distractor's flame-thread mails: paper with a red LKML header, over
    // the room, since a click there reads the mail, not what's under it.
    for r in &g.rants {
        let a = r.t.min(1.0);
        let (x, y, w, h) = (r.rect.x, r.rect.y, r.rect.w, r.rect.h);
        draw_rectangle(x - 1.0, y - 1.0, w + 2.0, h + 2.0, Color::new(0.45, 0.08, 0.08, a));
        draw_rectangle(x, y, w, h, Color::new(1.0, 0.97, 0.86, a));
        draw_rectangle(x, y, w, RANT_HEAD, Color::new(0.80, 0.12, 0.12, a));
        draw_text("LKML", x + 4.0, y + 12.0, 14.0, Color::new(1.0, 1.0, 1.0, a));
        draw_text("[flame]", x + w - 50.0, y + 12.0, 14.0, Color::new(1.0, 0.85, 0.85, a));
        for k in 0..3 {
            let line = RANT_LINES[(r.seed + k) % RANT_LINES.len()];
            draw_text(line, x + 4.0, y + RANT_HEAD + 13.0 + k as f32 * 14.0, 14.0, Color::new(0.1, 0.1, 0.1, a));
        }
    }

    // Speech bubbles on top of everything in the room.
    for h in &g.hackers {
        if let Some((line, left)) = h.speech() {
            if !h.on_screen() || matches!(h.mode, Mode::Stall(..)) {
                continue;
            }
            let px = h.px();
            let top = if h.down() {
                // Squashed: only the top 11 rows and the stars are left.
                h.pos.y - 11.0 * px - 24.0
            } else {
                // Clear of the Architect's click pips and the "!!" of a buffed hacker.
                let above = if h.buff > 0.0 { 20.0 } else if h.kind == Kind::Architect { 16.0 } else { 6.0 };
                h.pos.y - HACKER_H * px - above
            };
            draw_bubble(line, h.pos.x, top, (left * 5.0).min(1.0));
        }
    }

    draw_countdown(g, t);

    if g.freeze > 0.0 {
        draw_rectangle(0.0, HUD_H, W, TRAY_Y - HUD_H, Color::new(0.4, 0.7, 1.0, 0.15));
        text_c(&format!("COMPILE FREEZE  {:.1}s", g.freeze), W / 2.0, HUD_H + 30.0, 24, Color::new(0.6, 0.85, 1.0, 1.0));
    }

    if g.slashdot > 0.0 {
        draw_slashdot_label(g.slashdot, g.slashdot_count());
    }
    if g.vacuum_t > 0.0 {
        let row = if g.slashdot > 0.0 { 1.0 } else { 0.0 };
        draw_vacuum_ticker(g.vacuumed_n, row, g.vacuum_t, t);
    }

    for p in &g.popups {
        let a = (1.0 - p.t / 1.4).max(0.0);
        if p.term {
            let d = measure_text(&p.text, None, 16, 1.0);
            let cx = p.pos.x.clamp(d.width / 2.0 + 6.0, W - d.width / 2.0 - 6.0);
            let y = p.pos.y.max(HUD_H + 18.0);
            draw_rectangle(cx - d.width / 2.0 - 5.0, y - 15.0, d.width + 10.0, 20.0, Color::new(0.0, 0.0, 0.0, 0.85 * a));
        }
        let size = if p.term { 16 } else { 19 };
        // Keep popups on screen.
        let half = measure_text(&p.text, None, size, 1.0).width / 2.0 + 6.0;
        let cx = p.pos.x.clamp(half, W - half);
        text_c(&p.text, cx, p.pos.y.max(HUD_H + 18.0), size, Color::new(p.color.r, p.color.g, p.color.b, a));
    }

    // HUD
    draw_rectangle(0.0, 0.0, W, HUD_H, Color::new(0.04, 0.05, 0.07, 1.0));
    draw_text("xLinus", 10.0, 25.0, 28.0, TUX_ORANGE);
    let hud = format!(
        "Level {}   Score {}   x{:.1}   UNIX {}/{}   Penguinistas {}",
        g.level,
        g.score,
        g.multiplier(),
        g.clean_count(),
        g.machines.len(),
        g.remaining()
    );
    draw_text(&hud, 100.0, 24.0, 21.0, WHITE);
    if !g.bell {
        draw_text("bell off", W - 70.0, 24.0, 16.0, GRAY);
    }

    // Tray
    draw_rectangle(0.0, TRAY_Y, W, H - TRAY_Y, Color::new(0.06, 0.07, 0.09, 1.0));
    draw_line(0.0, TRAY_Y, W, TRAY_Y, 2.0, Color::new(0.25, 0.28, 0.33, 1.0));
    let hint = Color::new(0.75, 0.75, 0.78, 1.0);
    draw_text("Click penguinistas. ISOs to /dev/null.", 12.0, TRAY_Y + 22.0, 16.0, hint);
    draw_text("OS disks back home. Tainted: Purge.", 12.0, TRAY_Y + 42.0, 16.0, hint);
    draw_text("P pause  F full  B bell  M music", 12.0, TRAY_Y + 62.0, 16.0, GRAY);

    let unlocked = g.level >= BAIT_LEVEL;
    for (r, label, cd, dragging) in [
        (PIZZA_BOX, "PIZZA", g.pizza_cd, g.drag == Drag::Pizza),
        (EULA_BOX, "EULA", g.eula_cd, g.drag == Drag::Eula),
    ] {
        let c = vec2(r.center().x, r.y + 24.0);
        if label == "PIZZA" {
            draw_pizza(c + vec2(0.0, 10.0), PIZZA_SLICES, 0.52, t)
        } else {
            draw_eula(c + vec2(0.0, -2.0), 0.6)
        }
        let ready = unlocked && cd <= 0.0 && !dragging;
        if !ready {
            draw_rectangle(r.x + 8.0, r.y, r.w - 16.0, r.h - 14.0, Color::new(0.06, 0.07, 0.09, 0.7));
        }
        if !unlocked {
            text_c("level 3", c.x, c.y + 4.0, 14, GRAY);
        } else if cd > 0.0 {
            draw_rectangle(r.x + 14.0, r.y + 2.0, (r.w - 28.0) * cd / BAIT_COOLDOWN, 4.0, WHITE);
        }
        text_c(label, c.x, r.bottom() - 2.0, 15, if ready { WHITE } else { GRAY });
    }

    let b = BUCKET;
    draw_rectangle(b.x + 14.0, b.y + 10.0, b.w - 28.0, b.h - 26.0, Color::new(0.30, 0.32, 0.36, 1.0));
    draw_rectangle(b.x + 10.0, b.y + 6.0, b.w - 20.0, 6.0, Color::new(0.45, 0.47, 0.52, 1.0));
    for k in 0..3 {
        draw_rectangle(b.x + 24.0 + k as f32 * 11.0, b.y + 16.0, 3.0, b.h - 38.0, Color::new(0.2, 0.2, 0.24, 1.0));
    }
    text_c("/dev/null", b.center().x, b.bottom() - 2.0, 15, TERM_GREEN);

    let p = PURGE;
    let ready = g.purge_cd <= 0.0 && g.drag != Drag::Purge;
    let red = if ready { Color::new(0.85, 0.20, 0.18, 1.0) } else { Color::new(0.35, 0.15, 0.15, 1.0) };
    draw_rectangle(p.x + 16.0, p.y + 10.0, p.w - 32.0, p.h - 26.0, red);
    draw_rectangle(p.x + 12.0, p.y + 6.0, p.w - 24.0, 6.0, Color::new(0.75, 0.75, 0.8, 1.0));
    text_c("PURGE", p.center().x, p.bottom() - 2.0, 15, if ready { WHITE } else { GRAY });
    if g.purge_cd > 0.0 {
        let f = g.purge_cd / PURGE_COOLDOWN;
        draw_rectangle(p.x + 16.0, p.y + 10.0, (p.w - 32.0) * f, 4.0, WHITE);
    }

    match g.drag {
        Drag::Item(kind) => draw_item(&Item { pos: g.cursor, kind }, &g.machines, t),
        Drag::Purge => {
            draw_rectangle(g.cursor.x - 12.0, g.cursor.y - 10.0, 24.0, 22.0, Color::new(0.85, 0.20, 0.18, 1.0));
            draw_rectangle(g.cursor.x - 14.0, g.cursor.y - 13.0, 28.0, 4.0, Color::new(0.75, 0.75, 0.8, 1.0));
        }
        Drag::Pizza => draw_pizza(g.cursor, PIZZA_SLICES, PIZZA_FLOOR, t),
        Drag::Eula => draw_eula(g.cursor, 1.0),
        Drag::None => {}
    }
}

pub(crate) fn overlay(a: f32) {
    draw_rectangle(0.0, 0.0, W, H, Color::new(0.0, 0.0, 0.0, a));
}

/// Shown on the menu between the rules and the top ten. Also in the README.
const DEDICATION: [&str; 5] = [
    "For Linus Torvalds,",
    "and for everyone who writes, reviews, tests, packages, documents,",
    "translates, answers questions at 2 a.m. or files a good bug report:",
    "thank you for keeping our systems up and running 24/7.",
    "You built the thing this game pretends to fight.",
];

#[derive(PartialEq, Debug, Clone, Copy)]
enum MenuPage {
    Dedication,
    Rules,
    TopTen,
    WorldTen,
    Achievements,
}

/// The dedication comes first and stays long enough to read, then the rules,
/// the top ten and (online) the world top ten; round again. `menu_t` counts
/// from when the menu came up.
fn menu_page(menu_t: f32, online: bool) -> MenuPage {
    const DEDICATION_S: f32 = 14.0;
    const PAGE_S: f32 = 8.0;
    let pages: &[MenuPage] = if online {
        &[MenuPage::Rules, MenuPage::TopTen, MenuPage::WorldTen, MenuPage::Achievements]
    } else {
        &[MenuPage::Rules, MenuPage::TopTen, MenuPage::Achievements]
    };
    let c = menu_t % (DEDICATION_S + pages.len() as f32 * PAGE_S);
    if c < DEDICATION_S {
        return MenuPage::Dedication;
    }
    pages[(((c - DEDICATION_S) / PAGE_S) as usize).min(pages.len() - 1)]
}

/// Tap here (or press Tab) while typing a handle: world board or lab only.
pub(crate) const PUBLIC_TOGGLE: Rect = Rect { x: W / 2.0 - 300.0, y: 494.0, w: 600.0, h: 26.0 };
/// The board while a handle is typed: on a phone, tap it for the keyboard.
pub(crate) const BOARD_AREA: Rect = Rect { x: W / 2.0 - 200.0, y: 224.0, w: 400.0, h: 258.0 };
/// "Share score", after a game.
pub(crate) const SHARE_BUTTON: Rect = Rect { x: W / 2.0 + 150.0, y: 193.0, w: 128.0, h: 24.0 };
/// The menu's link line: the avatar maker, then the privacy page.
const LINK_LINE: (&str, &str, &str) = ("Make your own penguinista: penguinistas.slonik.vip", "  ·  ", "Privacy");
const LINK_Y: f32 = 556.0;

/// Where the menu's two links sit, for clicks and taps.
pub(crate) fn menu_links() -> [(Rect, &'static str); 2] {
    let (a, sep, b) = LINK_LINE;
    let w = |s: &str| measure_text(s, None, 16, 1.0).width;
    let x0 = W / 2.0 - (w(a) + w(sep) + w(b)) / 2.0;
    let (top, h) = (LINK_Y - 16.0, 22.0);
    [
        (Rect::new(x0 - 4.0, top, w(a) + 8.0, h), "https://penguinistas.slonik.vip"),
        (Rect::new(x0 + w(a) + w(sep) - 4.0, top, w(b) + 8.0, h), "privacy.html"),
    ]
}

/// Tap here (or press Tab) after a game: show the other board.
pub(crate) const BOARD_TOGGLE: Rect = Rect { x: W / 2.0 - 250.0, y: 220.0, w: 500.0, h: 26.0 };

/// What a parade sprinter can carry.
#[derive(Clone, Copy)]
enum Media {
    Iso,
    Floppy,
    Reel,
    Worm,
}
const PARADE_MEDIA: [Media; 4] = [Media::Iso, Media::Floppy, Media::Reel, Media::Worm];

pub(crate) fn draw_menu(g: &Game, t: f32, menu_t: f32) {
    draw_rectangle(0.0, 0.0, W, H, BG);
    if crate::season::festive() {
        // Snow, drifting: each flake has its own speed and sway.
        for i in 0..70 {
            let f = i as f32;
            let speed = 18.0 + (i % 7) as f32 * 7.0;
            let x = (f * 137.5 + (t * 0.6 + f).sin() * 14.0).rem_euclid(W);
            let y = (f * 53.0 + t * speed).rem_euclid(H);
            let sz = if i % 5 == 0 { 3.0 } else { 2.0 };
            draw_rectangle(snap(x), snap(y), sz, sz, Color::new(0.9, 0.93, 1.0, 0.55));
        }
    }
    // The parade marches round a loop a little wider than the screen, with
    // equal gaps between figures; the elephant (wider) joins at the back.
    let cycle = W + 120.0;
    let hacker_w = HACKER_W * PX;
    let elephant_w = ELEPHANT_W * ELEPHANT_PX;
    let n = g.menu_looks.len() as f32 + if g.psql { 1.0 } else { 0.0 };
    let bodies = g.menu_looks.len() as f32 * hacker_w + if g.psql { elephant_w } else { 0.0 };
    let gap = (cycle - bodies) / n;
    let at = |offset: f32| ((t * 60.0 + offset) % cycle) - 60.0;
    for (i, look) in g.menu_looks.iter().enumerate() {
        let x = at(i as f32 * (hacker_w + gap) + hacker_w / 2.0);
        // Sprinters carry 1994's install media: a different one each time
        // round the loop (staggered, so the screen shows a mix).
        let offset = i as f32 * (hacker_w + gap) + hacker_w / 2.0;
        let lap = ((t * 60.0 + offset) / cycle) as usize;
        let media = if i % 3 == 0 { Some(PARADE_MEDIA[(lap + i / 3) % PARADE_MEDIA.len()]) } else { None };
        let carry = match media {
            Some(Media::Iso) => Carry::Iso,
            Some(Media::Floppy) => Carry::OsDisk(0),
            _ => Carry::None,
        };
        let kind = [Kind::Sprinter, Kind::Rusher, Kind::Distractor][i % 3];
        let mut demo = Hacker::new(kind, vec2(x, 205.0), 0.0, carry, Mode::Seek);
        demo.walk = t * 8.0 + i as f32;
        demo.face_left = false;
        demo.look = *look;
        draw_hacker(&demo, t);
        // The front hand, as draw_hacker places it for a walker facing right.
        let hand = vec2(snap(x - hacker_w / 2.0) + hacker_w - 12.0, snap(205.0 - HACKER_H * PX) + 14.0 * PX);
        match media {
            Some(Media::Reel) => draw_sprite(&REEL, hand.x - 1.0, hand.y - 2.0, 2.5, false, &media_pal),
            Some(Media::Worm) => draw_sprite(&WORM, hand.x, hand.y - 2.0, 2.5, false, &media_pal),
            _ => {}
        }
    }
    if g.psql {
        // `psql` was typed: the elephant marches with them.
        let x = at(g.menu_looks.len() as f32 * (hacker_w + gap) + elephant_w / 2.0);
        draw_elephant(x, 205.0, ELEPHANT_PX, false, (t * 4.0) as i32 % 2 == 0);
        text_c("postgres=# SELECT 'runs best on Linux';", W / 2.0, 536.0, 16, TERM_GREEN);
    }
    text_c("xLinus", W / 2.0, 90.0, 84, TUX_ORANGE);
    let q = Color::new(0.85, 0.85, 0.80, 1.0);
    text_c("\"It is 1994. Your lab is quiet. Your Solaris boxes are humming.", W / 2.0, 240.0, 19, q);
    text_c("Your BSD daemons are politely serving NFS.", W / 2.0, 262.0, 19, q);
    text_c("Everything is fine, until he arrives.\"", W / 2.0, 284.0, 19, q);
    let lines = [
        "Squash the mini-Linuses before they put Linux on your UNIX boxes.",
        "Drag dropped Penguin ISOs into the Bit Bucket (/dev/null).",
        "Return a machine's original OS disk, or drag the Purge bucket over it.",
        "Force-pushers taint kernels: only Purge fixes those. From level 3: pizza and EULAs.",
        "Infected machines spread over the coax. Lose the whole lab and it's over.",
    ];
    // Attract mode: the dedication, the rules and the top ten take turns.
    let page = menu_page(menu_t, g.world.is_some());
    if page == MenuPage::Rules {
        for (i, l) in lines.iter().enumerate() {
            text_c(l, W / 2.0, 330.0 + i as f32 * 24.0, 18, Color::new(0.7, 0.72, 0.76, 1.0));
        }
    } else if page == MenuPage::Dedication {
        text_c("Dedication", W / 2.0, 322.0, 20, TUX_ORANGE);
        for (i, l) in DEDICATION.iter().enumerate() {
            let c = if i == 0 { WHITE } else { Color::new(0.75, 0.77, 0.8, 1.0) };
            text_c(l, W / 2.0, 352.0 + i as f32 * 23.0, 18, c);
        }
    } else if page == MenuPage::Achievements {
        let have = |id: &str| g.scores.achievements.iter().any(|a| a == id);
        let n = achievements::ALL.iter().filter(|a| have(a.id)).count();
        text_c(&format!("Achievements  {n}/{}", achievements::ALL.len()), W / 2.0, 318.0, 20, TUX_ORANGE);
        // Two columns of four, clear of "Click to start" below.
        for (i, a) in achievements::ALL.iter().enumerate() {
            let (col, row) = (i / 4, i % 4);
            let x = W / 2.0 - 370.0 + col as f32 * 380.0;
            let y = 342.0 + row as f32 * 30.0;
            let (mark, c) = if have(a.id) { ("[x]", TUX_ORANGE) } else { ("[ ]", Color::new(0.55, 0.57, 0.62, 1.0)) };
            draw_text(&format!("{mark} {}", a.title), x, y, 18.0, c);
            draw_text(a.how, x + 33.0, y + 14.0, 14.0, Color::new(0.6, 0.62, 0.66, 1.0));
        }
    } else {
        let (title, board) = match (&page, &g.world) {
            (MenuPage::WorldTen, Some(w)) => ("World top ten", w),
            _ => ("Top ten sysadmins", &g.scores),
        };
        text_c(title, W / 2.0, 322.0, 20, TUX_ORANGE);
        if board.entries.is_empty() {
            text_c("Empty so far. Your name could be here.", W / 2.0, 372.0, 19, Color::new(0.75, 0.77, 0.8, 1.0));
        }
        for (i, e) in board.entries.iter().enumerate() {
            let (col, row) = (i / 5, i % 5);
            let x = W / 2.0 - 330.0 + col as f32 * 350.0;
            let y = 350.0 + row as f32 * 22.0;
            let c = if i == 0 { TUX_ORANGE } else { Color::new(0.75, 0.77, 0.8, 1.0) };
            draw_text(&format!("{:>2}. {}", i + 1, e.name), x, y, 19.0, c);
            let sc = e.score.to_string();
            draw_text(&sc, x + 300.0 - measure_text(&sc, None, 19, 1.0).width, y, 19.0, c);
        }
    }
    let a = 0.6 + 0.4 * (t * 4.0).sin();
    text_c("Click to start", W / 2.0, 485.0, 32, Color::new(1.0, 0.85, 0.3, a));
    let (a, sep, b) = LINK_LINE;
    text_c(&format!("{a}{sep}{b}"), W / 2.0, LINK_Y, 16, Color::new(0.85, 0.6, 0.2, 0.9));
    if g.best > 0 {
        text_c(&format!("Best score {}", g.best), W / 2.0, 520.0, 20, GRAY);
    }
    text_c(&format!("v{VERSION}  ·  by Piotr Adamiak  ·  GPLv2+, obviously  ·  F fullscreen  ·  B bell  ·  M music"), W / 2.0, 580.0, 16, GRAY);
}

/// The last few hackers: a big see-through number at the top of the room,
/// and for the very last one a pointing hand over his head.
fn draw_countdown(g: &Game, t: f32) {
    let Some(left) = g.countdown() else { return };
    // A see-through strip under the HUD (below any news strips), the count
    // scrolling slowly across it. It brightens for a moment each time one goes.
    let row = (g.slashdot > 0.0) as u8 as f32 + (g.vacuum_t > 0.0) as u8 as f32;
    let (y, h) = (HUD_H + row * 22.0, 26.0);
    draw_rectangle(0.0, y, W, h, Color::new(0.02, 0.03, 0.05, 0.40 + 0.25 * g.count_pop));
    let (text, ink) = if left == 1 {
        ("LAST ONE!   ***   ".to_string(), Color::new(1.0, 0.72, 0.35, 0.85))
    } else {
        (format!("{left} PENGUINISTAS LEFT   ***   "), Color::new(1.0, 1.0, 1.0, 0.75 + 0.2 * g.count_pop))
    };
    let size = 22u16;
    let span = measure_text(&text, None, size, 1.0).width;
    let mut x = -((t * 45.0) % span);
    while x < W {
        draw_text(&text, snap(x), y + 19.0, size as f32, ink);
        x += span;
    }
    let Some(h) = g.last_hacker() else { return };
    let bob = (t * 6.0).sin().abs() * 6.0;
    let head = h.pos.y - HACKER_H * h.px();
    if h.pos.x < 24.0 {
        draw_hand(4.0 + bob, (h.pos.y - 30.0).max(HUD_H + 30.0), 3.0, Point::Left);
    } else if h.pos.x > W - 24.0 {
        draw_hand(W - 4.0 - bob, (h.pos.y - 30.0).max(HUD_H + 30.0), 3.0, Point::Right);
    } else if head < HUD_H + 60.0 {
        draw_hand(h.pos.x, h.pos.y + 8.0 + bob, 3.0, Point::Up);
    } else {
        draw_hand(h.pos.x, head - 6.0 - bob, 3.0, Point::Down);
    }
}

pub(crate) fn draw_level_done(g: &Game, t: f32) {
    overlay(0.88);
    if g.slashdotted {
        // Now there's time to read it.
        draw_slashdot_ticker(1.0, t);
    }
    text_c(&format!("Level {} survived", g.level), W / 2.0, 150.0, 48, OK_GREEN);
    text_c(&format!("{} UNIX machines untouched: bonus +{}", g.clean_count(), g.bonus), W / 2.0, 195.0, 24, WHITE);
    if g.recycled > 0 {
        let discs = if g.recycled == 1 { "1 ISO" } else { "ISOs" };
        let count = if g.recycled == 1 { String::new() } else { format!("{} ", g.recycled) };
        let line = if g.recycle_bonus > 0 {
            format!("{count}{discs} recycled, floor clean: bonus +{}", g.recycle_bonus)
        } else {
            format!("{count}{discs} recycled, {} left on the floor", g.iso_left)
        };
        let c = if g.recycle_bonus > 0 { TERM_GREEN } else { GRAY };
        text_c(&line, W / 2.0, 224.0, 20, c);
    }
    draw_big_tux(W / 2.0, 284.0, 4.6, t);
    let (q, a) = TRIVIA[g.tip];
    text_c("Trivia", W / 2.0, 358.0, 20, GRAY);
    text_c(q, W / 2.0, 388.0, 24, TUX_ORANGE);
    if t > 1.5 {
        for (i, l) in a.iter().enumerate() {
            text_c(l, W / 2.0, 426.0 + i as f32 * 28.0, 24, WHITE);
        }
    }
    if t > 2.0 {
        text_c("Click for the next wave", W / 2.0, 512.0, 26, LIGHTGRAY);
    }
}

pub(crate) fn draw_game_over(g: &Game, t: f32) {
    overlay(0.85);
    draw_big_tux(W / 2.0, 84.0, 4.2, t);
    text_c("Congratulations!", W / 2.0, 154.0, 40, TUX_ORANGE);
    text_c("The whole lab runs Linux now.", W / 2.0, 183.0, 28, TUX_ORANGE);
    text_c(&format!("Final score {}  -  level {}", g.score, g.level), W / 2.0, 210.0, 22, WHITE);

    let rows_of = |t: &scores::Table| -> Vec<(String, u32, u32)> { t.entries.iter().map(|e| (e.name.clone(), e.score, e.level)).collect() };
    let hint = Color::new(0.7, 0.72, 0.76, 1.0);
    if let Some(name) = &g.entry {
        // Show where the new score will land, with the handle being typed:
        // on the world board if it goes there, else on the lab's.
        let world = g.world_qualifies();
        let mut rows = match (&g.world, world) {
            (Some(w), true) => rows_of(w),
            _ => rows_of(&g.scores),
        };
        let gold = Color::new(1.0, 0.85, 0.3, 1.0);
        if world || g.scores.qualifies(g.score) {
            let at = rows.iter().position(|r| g.score > r.1).unwrap_or(rows.len());
            let caret = if (t * 3.0) as i32 % 2 == 0 { "_" } else { " " };
            rows.insert(at, (format!("{name}{caret}"), g.score, g.level));
            rows.truncate(scores::SLOTS);
            let title = match (world, g.touch) {
                (_, true) => "Top ten! Tap the board to type, anywhere else to save.",
                (true, false) => "World top ten! Type your handle and press Enter.",
                (false, false) => "Top ten! Type your handle and press Enter.",
            };
            text_c(title, W / 2.0, 236.0, 20, gold);
            draw_score_table(&rows, Some(at), 256.0, t);
        } else {
            // Lab only was picked, and the score is short of the lab's board.
            text_c("Not enough for the lab's top ten this time. Enter to go on.", W / 2.0, 236.0, 20, gold);
            draw_score_table(&rows, None, 256.0, t);
        }
        if g.world.is_some() {
            let line = if g.public {
                "Goes on the public world top ten  ·  Tab or tap here: lab only"
            } else {
                "Lab only  ·  Tab or tap here to put it on the world top ten"
            };
            text_c(line, W / 2.0, 512.0, 18, hint);
        }
    } else {
        let (title, rows, mark) = match &g.world {
            Some(w) if g.board_world => {
                let mark = if g.world_wait { None } else { g.world_rank };
                ("World top ten  ·  Tab: the lab's", rows_of(w), mark)
            }
            Some(_) => ("Top ten sysadmins  ·  Tab: the world's", rows_of(&g.scores), g.rank),
            None => ("Top ten sysadmins", rows_of(&g.scores), g.rank),
        };
        text_c(title, W / 2.0, 236.0, 20, GRAY);
        draw_score_table(&rows, mark, 256.0, t);
        if t > 0.5 && !g.snap_now {
            let r = SHARE_BUTTON;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.12, 0.12, 0.15, 0.95));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, TUX_ORANGE);
            let label = g.share_note.map_or("Share score", |(note, _)| note);
            text_c(label, r.x + r.w / 2.0, r.y + 17.0, 18, Color::new(1.0, 0.85, 0.3, 1.0));
        }
        if g.world_wait {
            text_c("Sending your score to the world top ten...", W / 2.0, 484.0, 18, hint);
        } else if let Some(note) = g.world_note {
            text_c(note, W / 2.0, 484.0, 18, Color::new(1.0, 0.72, 0.35, 1.0));
        }
        if t > 1.0 {
            text_c("Click to play again", W / 2.0, 510.0, 28, Color::new(1.0, 0.85, 0.3, 1.0));
        }
    }
    let c = Color::new(0.7, 0.72, 0.76, 1.0);
    text_c("Honestly? Everything still works. Maybe he had a point.", W / 2.0, 540.0, 18, c);
    text_c("Try it yourself: put a Linux distro on a USB stick and boot it.", W / 2.0, 562.0, 18, c);
    text_c("Just maybe not on the production server first.", W / 2.0, 584.0, 18, Color::new(1.0, 0.72, 0.35, 1.0));
}

/// Rank, handle, level and score, one row each; `mark` is highlighted.
/// The banner for an achievement just earned, under the HUD, for a few seconds.
pub(crate) fn draw_achievement_banner(g: &Game) {
    let Some((title, t)) = g.ach_banner else { return };
    let a = if t < 0.3 { t / 0.3 } else if t > 3.2 { ((3.6 - t) / 0.4).max(0.0) } else { 1.0 };
    let text = format!("Achievement: {title}");
    let w = measure_text(&text, None, 22, 1.0).width + 40.0;
    let (x, y) = (snap(W / 2.0 - w / 2.0), 74.0);
    draw_rectangle(x, y, w, 34.0, Color::new(0.08, 0.08, 0.1, 0.92 * a));
    draw_rectangle_lines(x, y, w, 34.0, 2.0, Color::new(1.0, 0.68, 0.1, a));
    text_c(&text, W / 2.0, y + 24.0, 22, Color::new(1.0, 0.85, 0.3, a));
}

fn draw_score_table(rows: &[(String, u32, u32)], mark: Option<usize>, y0: f32, t: f32) {
    let (x0, w, step) = (W / 2.0 - 190.0, 380.0, 22.0);
    for (i, (name, score, level)) in rows.iter().enumerate() {
        let y = y0 + i as f32 * step;
        let hot = mark == Some(i);
        if hot {
            let a = 0.25 + 0.1 * (t * 5.0).sin();
            draw_rectangle(x0 - 8.0, y - 2.0, w + 16.0, step, Color::new(1.0, 0.68, 0.1, a));
        }
        let col = if hot { WHITE } else if i == 0 { TUX_ORANGE } else { LIGHTGRAY };
        draw_text(&format!("{:>2}.", i + 1), x0, y + 15.0, 20.0, col);
        draw_text(name, x0 + 40.0, y + 15.0, 20.0, col);
        draw_text(&format!("L{level}"), x0 + 230.0, y + 15.0, 20.0, GRAY);
        let sc = score.to_string();
        let sw = measure_text(&sc, None, 20, 1.0).width;
        draw_text(&sc, x0 + w - sw, y + 15.0, 20.0, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_opens_on_the_dedication_and_holds_it() {
        assert_eq!(menu_page(0.0, false), MenuPage::Dedication);
        assert_eq!(menu_page(13.9, false), MenuPage::Dedication);
        assert_eq!(menu_page(14.1, false), MenuPage::Rules);
        assert_eq!(menu_page(22.1, false), MenuPage::TopTen);
        assert_eq!(menu_page(30.1, false), MenuPage::Achievements);
        assert_eq!(menu_page(38.1, false), MenuPage::Dedication);
        // Online, the world top ten follows the lab's.
        assert_eq!(menu_page(30.1, true), MenuPage::WorldTen);
        assert_eq!(menu_page(38.1, true), MenuPage::Achievements);
        assert_eq!(menu_page(46.1, true), MenuPage::Dedication);
    }
}
