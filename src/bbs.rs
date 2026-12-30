//! The BBS you dial before the game: an 80x25 ANSI text-mode screen.
//!
//! The screen is a real (tiny) ANSI terminal: the script below is a stream of
//! text with escape codes, typed out at modem speed into a grid of cells.
//! Block and box-drawing characters are drawn as rectangles, so the art does
//! not depend on what the font can show.

use macroquad::prelude::*;

pub const COLS: usize = 80;
pub const ROWS: usize = 25;
/// The last row is the terminal program's own status line.
const STREAM_ROWS: usize = ROWS - 1;
/// 80x25 cells fill the 800x600 playfield. On a 4:3 CRT a VGA text cell
/// (9x16 pixels at 720x400) has the same 10:24 shape.
const CW: f32 = 10.0;
const CH: f32 = 24.0;
/// 14400 bps, 10 bits per character on the wire.
const BAUD_CPS: f32 = 1440.0;
/// Modem commands echoed back as the dialer sends them.
const ECHO_CPS: f32 = 30.0;
const INSTANT: f32 = 1.0e6;
/// The BBS's number, shown in the directory, dialled and played as touch tones.
const PHONE: &str = "555-0199";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modem {
    Dial,
    Handshake,
}

enum Seg {
    Type(Vec<char>, f32),
    Wait(f32),
    Sound(Modem),
    Online,
    Key,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    pub ch: char,
    pub fg: u8,
    pub bg: u8,
    pub blink: bool,
}

const BLANK: Cell = Cell { ch: ' ', fg: 7, bg: 0, blink: false };

// ------------------------------------------------------------------ terminal

pub struct Term {
    pub cells: [[Cell; COLS]; ROWS],
    pub x: usize,
    pub y: usize,
    fg: u8,
    bg: u8,
    bold: bool,
    blink: bool,
    esc: Option<String>,
    /// Lines that ran past column 80. The script should never do that.
    pub wraps: usize,
    /// Times the screen scrolled. The script should never do that either.
    pub scrolls: usize,
}

impl Term {
    pub fn new() -> Self {
        Term {
            cells: [[BLANK; COLS]; ROWS],
            x: 0,
            y: 0,
            fg: 7,
            bg: 0,
            bold: false,
            blink: false,
            esc: None,
            wraps: 0,
            scrolls: 0,
        }
    }

    #[cfg(test)]
    pub fn feed(&mut self, s: &str) {
        for c in s.chars() {
            self.put(c);
        }
    }

    pub fn put(&mut self, c: char) {
        if let Some(mut seq) = self.esc.take() {
            if seq.is_empty() {
                // Only CSI sequences (ESC [) are understood.
                if c == '[' {
                    self.esc = Some("[".into());
                }
                return;
            }
            if c.is_ascii_digit() || c == ';' {
                seq.push(c);
                self.esc = Some(seq);
                return;
            }
            let params: Vec<u32> = seq[1..].split(';').map(|p| p.parse().unwrap_or(0)).collect();
            self.csi(c, &params);
            return;
        }
        match c {
            '\x1b' => self.esc = Some(String::new()),
            '\n' => self.newline(),
            '\r' => self.x = 0,
            _ => {
                if self.x >= COLS {
                    self.wraps += 1;
                    self.newline();
                }
                let fg = if self.bold && self.fg < 8 { self.fg + 8 } else { self.fg };
                self.cells[self.y][self.x] = Cell { ch: c, fg, bg: self.bg, blink: self.blink };
                self.x += 1;
            }
        }
    }

    fn newline(&mut self) {
        self.x = 0;
        self.y += 1;
        if self.y >= STREAM_ROWS {
            self.scrolls += 1;
            self.cells.copy_within(1..STREAM_ROWS, 0);
            self.cells[STREAM_ROWS - 1] = [BLANK; COLS];
            self.y = STREAM_ROWS - 1;
        }
    }

    fn csi(&mut self, cmd: char, p: &[u32]) {
        let first = p.first().copied().unwrap_or(0);
        match cmd {
            'm' => {
                for &n in p {
                    match n {
                        0 => {
                            self.fg = 7;
                            self.bg = 0;
                            self.bold = false;
                            self.blink = false;
                        }
                        1 => self.bold = true,
                        5 => self.blink = true,
                        30..=37 => self.fg = (n - 30) as u8,
                        40..=47 => self.bg = (n - 40) as u8,
                        90..=97 => self.fg = (n - 90 + 8) as u8,
                        _ => {}
                    }
                }
            }
            'J' if first == 2 => {
                self.cells = [[BLANK; COLS]; ROWS];
                self.x = 0;
                self.y = 0;
            }
            'H' => {
                let row = p.first().copied().unwrap_or(1).max(1) as usize - 1;
                let col = p.get(1).copied().unwrap_or(1).max(1) as usize - 1;
                self.y = row.min(STREAM_ROWS - 1);
                self.x = col.min(COLS - 1);
            }
            'K' => {
                for x in self.x..COLS {
                    self.cells[self.y][x] = BLANK;
                }
            }
            _ => {}
        }
    }
}

// ------------------------------------------------------------------ script

fn sgr(code: &str) -> String {
    format!("\x1b[{code}m")
}

/// Visible width of a line, ignoring escape codes.
pub fn visible_len(s: &str) -> usize {
    let mut n = 0;
    let mut esc = false;
    for c in s.chars() {
        if esc {
            if c.is_ascii_alphabetic() {
                esc = false;
            }
        } else if c == '\x1b' {
            esc = true;
        } else {
            n += 1;
        }
    }
    n
}

fn pad(s: &str, w: usize) -> String {
    let n = visible_len(s);
    format!("{s}{}", " ".repeat(w.saturating_sub(n)))
}

fn centre(s: &str) -> String {
    format!("{}{s}", " ".repeat((COLS - visible_len(s)) / 2))
}

/// A full-width bar with text at both ends.
fn bar(colour: &str, left: &str, right: &str) -> String {
    let gap = COLS - visible_len(left) - visible_len(right);
    format!("{}{left}{}{right}{}", sgr(colour), " ".repeat(gap), sgr("0"))
}

/// A box drawn with single lines, `indent` columns from the left.
fn boxed(indent: usize, width: usize, title: &str, frame: &str, lines: &[String]) -> String {
    let lead = " ".repeat(indent);
    let inner = width - 2;
    let head = format!("\u{2500} {title} ");
    let mut out = format!(
        "{lead}{}\u{250c}{head}{}\u{2510}{}\n",
        sgr(frame),
        "\u{2500}".repeat(inner - visible_len(&head)),
        sgr("0")
    );
    for l in lines {
        out += &format!("{lead}{}\u{2502}{}{}{}\u{2502}{}\n", sgr(frame), sgr("0"), pad(l, inner), sgr(frame), sgr("0"));
    }
    out += &format!("{lead}{}\u{2514}{}\u{2518}{}\n", sgr(frame), "\u{2500}".repeat(inner), sgr("0"));
    out
}

/// Big letters, two bitmap rows per text row (half blocks).
const LETTERS: [&[&str; 12]; 6] = [
    &[
        "..........", "..........", "..........", "###....###", "####..####", ".########.",
        "..######..", "...####...", "..######..", ".########.", "####..####", "###....###",
    ],
    &[
        "####.....", "####.....", "####.....", "####.....", "####.....", "####.....",
        "####.....", "####.....", "####.....", "####.....", "#########", "#########",
    ],
    &[
        "####", "####", "####", "####", "####", "####",
        "####", "####", "####", "####", "####", "####",
    ],
    &[
        "####....###", "####....###", "#####...###", "#####...###", "######..###", "###.###.###",
        "###.###.###", "###..######", "###...#####", "###...#####", "###....####", "###.....###",
    ],
    &[
        "###....###", "###....###", "###....###", "###....###", "###....###", "###....###",
        "###....###", "###....###", "###....###", "####..####", ".########.", "..######..",
    ],
    &[
        "..########", ".#########", "###.......", "###.......", "####......", ".########.",
        "..########", "......####", ".......###", ".......###", "#########.", "########..",
    ],
];

/// The "xLINUS" banner: 6 text rows, "x" in cyan and LINUS in fire colours.
pub fn banner() -> Vec<String> {
    let gap = 2;
    let width: usize = LETTERS.iter().map(|l| l[0].len()).sum::<usize>() + gap * (LETTERS.len() - 1);
    let lead = (COLS - width) / 2;
    let fire = ["1;33", "1;33", "0;33", "1;31", "0;31", "0;31"];
    (0..6)
        .map(|row| {
            let mut s = " ".repeat(lead);
            for (i, l) in LETTERS.iter().enumerate() {
                s += &sgr(if i == 0 { "1;36" } else { fire[row] });
                let (top, bot) = (l[row * 2].as_bytes(), l[row * 2 + 1].as_bytes());
                for c in 0..top.len() {
                    s.push(match (top[c] == b'#', bot[c] == b'#') {
                        (true, true) => '\u{2588}',
                        (true, false) => '\u{2580}',
                        (false, true) => '\u{2584}',
                        _ => ' ',
                    });
                }
                if i + 1 < LETTERS.len() {
                    s += &" ".repeat(gap);
                }
            }
            s + &sgr("0")
        })
        .collect()
}

/// What the terminal program shows before you dial.
fn dialer() -> String {
    let mut s = sgr("0") + "\x1b[2J";
    s += &bar("0;30;46", " xTERM 1.4  Dialing directory", "COM2  14400 N81 ");
    s += "\n\n";
    let sel = |l: &str| format!("{}{}{}", sgr("0;30;47"), pad(l, 58), sgr("0"));
    let lines = [
        format!("{}  #  Name                   Number      Speed{}", sgr("1;37"), sgr("0")),
        sel(&format!("  1  xLINUS BBS             {PHONE}    14400")),
        "  2  Lab NFS server         555-0142     2400".to_string(),
        format!("  3  Penguin mirror         555-0123     9600   {}busy{}", sgr("1;31"), sgr("0")),
        "  4  Mom                    555-0100      300".to_string(),
    ];
    s += &boxed(10, 60, "Dialing directory", "1;34", &lines);
    s += "\n";
    s += &centre(&format!("Press {}any key{} to dial #1.   {}Esc{} skips straight to the game.", sgr("1;37"), sgr("0"), sgr("1;37"), sgr("0")));
    s += "\n\n";
    s
}

/// The BBS welcome screen, sent at 14400 baud.
fn welcome(top: &str) -> String {
    let mut s = sgr("0") + "\x1b[2J";
    s += &bar("1;37;44", " xLINUS BBS  -  Node 1 of 1  -  14400 bps", "SysOp: root ");
    s += "\n\n";
    for l in banner() {
        s += &l;
        s += "\n";
    }
    s += &format!("{}{}{}\n", sgr("0;34"), centre(&"\u{2550}".repeat(64)), sgr("0"));
    s += &format!("{}{}{}\n\n", sgr("1;36"), centre("The Mini-Linus Defence Network  -  est. 1994"), sgr("0"));
    let k = |label: &str| format!("{}{}{}", sgr("1;33"), pad(label, 15), sgr("0"));
    let lines = [
        format!("  {}386DX/40, 4 MB RAM, 120 MB disk, one 3.5\" floppy", k("Running on")),
        format!("  {}3 (one from Helsinki, \"just looking\")", k("Callers today")),
        format!("  {}LINUX-1.0.TAR.GZ ........ {}QUARANTINED{}", k("New files"), sgr("1;31"), sgr("0")),
        format!("  {}comp.os.minix: 2,317 unread flames", k("Message base")),
        // Period-correct: Berkeley's POSTGRES 4.2 was the 1994 release.
        format!("  {}POSTGRES 4.2 from Berkeley (runs best on Linux)", k("Database")),
        format!("  {}{}", k("Top sysadmin"), top),
        format!("  {}{}Penguins sighted in the server room!{}", k("Warning"), sgr("1;5;31"), sgr("0")),
    ];
    s += &boxed(6, 68, "System info", "0;36", &lines);
    s += "\n";
    s += &format!("{}{}{}\n\n", sgr("1;30"), centre("Unauthorised penguins will be piped to /dev/null."), sgr("0"));
    s += &format!("{}{}{}", sgr("1;5;37"), centre("Press any key to log in..."), sgr("0"));
    s
}

fn script(top: &str) -> Vec<Seg> {
    let ty = |s: String, cps: f32| Seg::Type(s.chars().collect(), cps);
    let green = sgr("1;32");
    vec![
        ty(dialer(), INSTANT),
        Seg::Key,
        ty(format!("{green}  ATZ\n"), ECHO_CPS),
        Seg::Wait(0.3),
        ty("  OK\n".into(), INSTANT),
        Seg::Wait(0.2),
        ty(format!("  ATDT {PHONE}\n"), ECHO_CPS),
        Seg::Sound(Modem::Dial),
        Seg::Wait(1.8),
        Seg::Sound(Modem::Handshake),
        Seg::Wait(2.9),
        ty(format!("{}  CONNECT 14400/ARQ/V42BIS{}\n", sgr("1;37"), sgr("0")), INSTANT),
        Seg::Online,
        Seg::Wait(0.8),
        ty(welcome(top), BAUD_CPS),
        Seg::Key,
    ]
}

// ------------------------------------------------------------------ player

pub struct Bbs {
    segs: Vec<Seg>,
    idx: usize,
    sub: usize,
    acc: f32,
    pub term: Term,
    /// Seconds since CONNECT.
    pub online: Option<f32>,
    pub done: bool,
}

impl Bbs {
    pub fn new(top: &str) -> Self {
        Bbs { segs: script(top), idx: 0, sub: 0, acc: 0.0, term: Term::new(), online: None, done: false }
    }

    fn next(&mut self) {
        self.idx += 1;
        self.sub = 0;
        self.acc = 0.0;
        if self.idx >= self.segs.len() {
            self.done = true;
        }
    }

    pub fn waiting_for_key(&self) -> bool {
        !self.done && matches!(self.segs[self.idx], Seg::Key)
    }

    /// Advance by `dt` seconds. A key either answers a prompt or skips ahead to
    /// the next one (silently). Returns the sounds to play.
    pub fn update(&mut self, dt: f32, key: bool) -> Vec<Modem> {
        let mut out = vec![];
        if self.done {
            return out;
        }
        if let Some(o) = &mut self.online {
            *o += dt;
        }
        if key {
            if self.waiting_for_key() {
                self.next();
            } else {
                self.skip();
            }
            return out;
        }
        let mut budget = dt;
        while !self.done {
            match &self.segs[self.idx] {
                Seg::Key => break,
                Seg::Wait(s) => {
                    let left = s - self.acc;
                    if budget < left {
                        self.acc += budget;
                        break;
                    }
                    budget -= left;
                    self.next();
                }
                Seg::Sound(m) => {
                    out.push(*m);
                    self.next();
                }
                Seg::Online => {
                    self.online = Some(0.0);
                    self.next();
                }
                Seg::Type(chars, cps) => {
                    let cps = *cps;
                    self.acc += budget * cps;
                    while self.sub < chars.len() && self.acc >= 1.0 {
                        self.term.put(chars[self.sub]);
                        self.sub += 1;
                        self.acc -= 1.0;
                    }
                    if self.sub < chars.len() {
                        break;
                    }
                    budget = self.acc / cps;
                    self.next();
                }
            }
        }
        out
    }

    /// Fast-forward to the next prompt without playing sounds.
    fn skip(&mut self) {
        while !self.done && !self.waiting_for_key() {
            match &self.segs[self.idx] {
                Seg::Type(chars, _) => {
                    for &c in &chars[self.sub..] {
                        self.term.put(c);
                    }
                }
                Seg::Online => self.online = Some(self.online.unwrap_or(0.0)),
                _ => {}
            }
            self.next();
        }
    }
}

// ------------------------------------------------------------------ drawing

/// The 16 text-mode colours, in ANSI order (30-37, then bright).
const PALETTE: [(f32, f32, f32); 16] = [
    (0.0, 0.0, 0.0),
    (0.67, 0.0, 0.0),
    (0.0, 0.67, 0.0),
    (0.67, 0.33, 0.0), // "yellow" is brown on a VGA card
    (0.0, 0.0, 0.67),
    (0.67, 0.0, 0.67),
    (0.0, 0.67, 0.67),
    (0.67, 0.67, 0.67),
    (0.33, 0.33, 0.33),
    (1.0, 0.33, 0.33),
    (0.33, 1.0, 0.33),
    (1.0, 1.0, 0.33),
    (0.33, 0.33, 1.0),
    (1.0, 0.33, 1.0),
    (0.33, 1.0, 1.0),
    (1.0, 1.0, 1.0),
];

fn colour(i: u8) -> Color {
    let (r, g, b) = PALETTE[i as usize & 15];
    Color::new(r, g, b, 1.0)
}

/// Arms of a box-drawing character: up, down, left, right (0 none, 1 single, 2 double).
fn box_arms(c: char) -> Option<[u8; 4]> {
    Some(match c {
        '\u{2500}' => [0, 0, 1, 1],
        '\u{2502}' => [1, 1, 0, 0],
        '\u{250c}' => [0, 1, 0, 1],
        '\u{2510}' => [0, 1, 1, 0],
        '\u{2514}' => [1, 0, 0, 1],
        '\u{2518}' => [1, 0, 1, 0],
        '\u{251c}' => [1, 1, 0, 1],
        '\u{2524}' => [1, 1, 1, 0],
        '\u{252c}' => [0, 1, 1, 1],
        '\u{2534}' => [1, 0, 1, 1],
        '\u{253c}' => [1, 1, 1, 1],
        '\u{2550}' => [0, 0, 2, 2],
        '\u{2551}' => [2, 2, 0, 0],
        '\u{2554}' => [0, 2, 0, 2],
        '\u{2557}' => [0, 2, 2, 0],
        '\u{255a}' => [2, 0, 0, 2],
        '\u{255d}' => [2, 0, 2, 0],
        _ => return None,
    })
}

/// Characters drawn as shapes rather than with the font.
pub fn is_drawn(c: char) -> bool {
    matches!(c, '\u{2588}' | '\u{2580}' | '\u{2584}' | '\u{258c}' | '\u{2590}' | '\u{2591}' | '\u{2592}' | '\u{2593}')
        || box_arms(c).is_some()
}

fn draw_shape(c: char, x: f32, y: f32, fg: Color) {
    let shade = |a: f32| Color::new(fg.r, fg.g, fg.b, a);
    match c {
        '\u{2588}' => draw_rectangle(x, y, CW, CH, fg),
        '\u{2580}' => draw_rectangle(x, y, CW, CH / 2.0, fg),
        '\u{2584}' => draw_rectangle(x, y + CH / 2.0, CW, CH / 2.0, fg),
        '\u{258c}' => draw_rectangle(x, y, CW / 2.0, CH, fg),
        '\u{2590}' => draw_rectangle(x + CW / 2.0, y, CW / 2.0, CH, fg),
        '\u{2591}' => draw_rectangle(x, y, CW, CH, shade(0.25)),
        '\u{2592}' => draw_rectangle(x, y, CW, CH, shade(0.5)),
        '\u{2593}' => draw_rectangle(x, y, CW, CH, shade(0.75)),
        _ => {
            let Some([u, d, l, r]) = box_arms(c) else { return };
            let (cx, cy, th) = (x + CW / 2.0, y + CH / 2.0, 2.0);
            let offs = |n: u8| -> &'static [f32] {
                match n {
                    1 => &[0.0],
                    2 => &[-2.5, 2.5],
                    _ => &[],
                }
            };
            // Double lines meet a little past the centre so corners close.
            let reach = |n: u8| if n == 2 { 2.5 + th / 2.0 } else { th / 2.0 };
            for &o in offs(l) {
                draw_rectangle(x, cy + o - th / 2.0, CW / 2.0 + reach(u.max(d)), th, fg);
            }
            for &o in offs(r) {
                let x0 = cx - reach(u.max(d));
                draw_rectangle(x0, cy + o - th / 2.0, x + CW - x0, th, fg);
            }
            for &o in offs(u) {
                draw_rectangle(cx + o - th / 2.0, y, th, CH / 2.0 + reach(l.max(r)), fg);
            }
            for &o in offs(d) {
                let y0 = cy - reach(l.max(r));
                draw_rectangle(cx + o - th / 2.0, y0, th, y + CH - y0, fg);
            }
        }
    }
}

pub fn draw(b: &Bbs, t: f32) {
    draw_rectangle(0.0, 0.0, COLS as f32 * CW, ROWS as f32 * CH, BLACK);
    let size = 22u16;
    let m = measure_text("M", None, size, 1.0).width.max(1.0);
    let aspect = 8.6 / m;
    let blink_off = (t * 1.6) as i32 % 2 == 1;
    let mut cells = b.term.cells;

    // The terminal program's status line.
    let online = match b.online {
        Some(s) => {
            let s = s as u32;
            format!("Online {:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        }
        None => "Offline".into(),
    };
    let status = format!(" xTERM 1.4 | COM2 14400 N81 | ANSI | {online} | Esc skips");
    for (x, ch) in pad(&status, COLS).chars().take(COLS).enumerate() {
        cells[ROWS - 1][x] = Cell { ch, fg: 0, bg: 6, blink: false };
    }

    for (row, line) in cells.iter().enumerate() {
        for (col, cell) in line.iter().enumerate() {
            let (x, y) = (col as f32 * CW, row as f32 * CH);
            if cell.bg != 0 {
                draw_rectangle(x, y, CW, CH, colour(cell.bg));
            }
            if cell.ch == ' ' || (cell.blink && blink_off) {
                continue;
            }
            let fg = colour(cell.fg);
            if is_drawn(cell.ch) {
                draw_shape(cell.ch, x, y, fg);
            } else {
                let mut buf = [0u8; 4];
                draw_text_ex(
                    cell.ch.encode_utf8(&mut buf),
                    x + (CW - m * aspect) / 2.0,
                    y + 17.0,
                    TextParams { font_size: size, font_scale_aspect: aspect, color: fg, ..Default::default() },
                );
            }
        }
    }
    // Text cursor.
    if !b.done && (t * 3.0) as i32 % 2 == 0 && b.term.x < COLS {
        draw_rectangle(b.term.x as f32 * CW + 1.0, b.term.y as f32 * CH + CH - 5.0, CW - 2.0, 3.0, colour(7));
    }
}

// ------------------------------------------------------------------ sounds

const RATE: f32 = 22050.0;

fn tone(out: &mut Vec<f32>, secs: f32, f: impl Fn(f32) -> f32) {
    let n = (secs * RATE) as usize;
    for i in 0..n {
        out.push(f(i as f32 / RATE));
    }
}

fn sine(f: f32, t: f32) -> f32 {
    (t * f * std::f32::consts::TAU).sin()
}

/// Dial tone, then the number as touch tones.
pub fn dial_samples() -> Vec<f32> {
    let mut out = vec![];
    tone(&mut out, 0.7, |t| 0.4 * (sine(350.0, t) + sine(440.0, t)));
    for d in PHONE.chars().filter(char::is_ascii_digit) {
        let (lo, hi) = match d {
            '1' => (697.0, 1209.0),
            '5' => (770.0, 1336.0),
            '9' => (852.0, 1477.0),
            _ => (941.0, 1336.0), // 0
        };
        tone(&mut out, 0.09, |t| 0.45 * (sine(lo, t) + sine(hi, t)));
        tone(&mut out, 0.07, |_| 0.0);
    }
    out
}

/// The handshake: answer tone, warbles, the "bong", then the hiss.
pub fn handshake_samples() -> Vec<f32> {
    let mut out = vec![];
    let mut seed = 0x2545_f491u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    tone(&mut out, 0.35, |t| 0.8 * sine(2100.0, t));
    tone(&mut out, 0.12, |_| 0.0);
    tone(&mut out, 0.3, |t| 0.7 * sine(if (t * 50.0) as i32 % 2 == 0 { 1300.0 } else { 2100.0 }, t));
    tone(&mut out, 0.5, |t| 0.45 * (sine(1200.0, t) + sine(2400.0, t)) * (0.6 + 0.4 * sine(30.0, t)));
    tone(&mut out, 0.2, |t| 0.4 * (sine(600.0, t) + sine(3000.0, t)));
    let n = (0.9 * RATE) as usize;
    for i in 0..n {
        let t = i as f32 / RATE;
        out.push(0.55 * noise() + 0.3 * sine(1800.0, t));
    }
    let n = (0.4 * RATE) as usize;
    for i in 0..n {
        let fade = 1.0 - i as f32 / n as f32;
        out.push(0.4 * noise() * fade);
    }
    out
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    fn run_to_prompt(b: &mut Bbs) -> Vec<Modem> {
        let mut sounds = vec![];
        for _ in 0..10_000 {
            if b.waiting_for_key() || b.done {
                break;
            }
            sounds.extend(b.update(1.0 / 60.0, false));
        }
        sounds
    }

    #[test]
    fn ansi_colours_and_cursor_moves() {
        let mut t = Term::new();
        t.feed("\x1b[1;33mHi\x1b[0m!\x1b[3;5H\x1b[44mX");
        assert_eq!(t.cells[0][0], Cell { ch: 'H', fg: 11, bg: 0, blink: false });
        assert_eq!(t.cells[0][2].fg, 7);
        assert_eq!(t.cells[2][4], Cell { ch: 'X', fg: 7, bg: 4, blink: false });
        t.feed("\x1b[2J");
        assert_eq!((t.x, t.y, t.cells[2][4].ch), (0, 0, ' '));
    }

    #[test]
    fn banner_fits_and_uses_half_blocks() {
        let rows = banner();
        assert_eq!(rows.len(), 6);
        for r in &rows {
            assert!(visible_len(r) <= COLS);
        }
        assert!(rows.concat().contains('\u{2580}') && rows.concat().contains('\u{2584}'));
    }

    #[test]
    fn script_never_wraps_or_scrolls_and_every_char_can_be_drawn() {
        let mut b = Bbs::new("root, 10000 points (level 10)");
        b.update(0.0, true); // skip to the dialer prompt
        b.update(0.0, true); // dial
        b.update(0.0, true); // skip to the welcome screen
        assert!(b.waiting_for_key());
        assert_eq!((b.term.wraps, b.term.scrolls), (0, 0));
        for seg in &b.segs {
            if let Seg::Type(chars, _) = seg {
                for &c in chars {
                    assert!(c.is_ascii() || is_drawn(c), "no way to draw {c:?}");
                }
            }
        }
    }

    #[test]
    fn dialling_plays_the_modem_then_waits_for_a_key() {
        let mut b = Bbs::new("root, 10000 points (level 10)");
        assert!(run_to_prompt(&mut b).is_empty());
        assert!(b.online.is_none());
        b.update(0.0, true);
        let sounds = run_to_prompt(&mut b);
        assert_eq!(sounds, vec![Modem::Dial, Modem::Handshake]);
        assert!(b.online.is_some());
        let text: String = b.term.cells.iter().flatten().map(|c| c.ch).collect();
        assert!(text.contains("Press any key to log in"));
        assert!(!b.done);
        b.update(0.0, true);
        assert!(b.done);
    }

    #[test]
    fn a_key_skips_the_modem_noise() {
        let mut b = Bbs::new("root, 10000 points (level 10)");
        run_to_prompt(&mut b);
        b.update(0.0, true);
        b.update(0.5, false);
        b.update(0.0, true);
        assert!(b.waiting_for_key());
        assert!(run_to_prompt(&mut b).is_empty());
    }

    #[test]
    fn welcome_screen_takes_about_a_second_at_14400() {
        let chars = welcome("root").chars().count() as f32;
        let secs = chars / BAUD_CPS;
        assert!((0.5..3.0).contains(&secs), "{secs}s");
    }
}
