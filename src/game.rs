//! The game itself: machines, hackers, the tray, levels and rules.

use macroquad::audio::{play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use macroquad::rand::{gen_range, ChooseRandom};

use crate::audio::Sounds;
use crate::achievements;
use crate::limits;
use crate::net;
use crate::scores;
use crate::ui;
use crate::sprites::{ELEPHANT_H, ELEPHANT_W, HACKER_H, HACKER_W, Look, TUX_ORANGE};

// Logical playfield; the camera scales it to any window and keeps the aspect.
pub(crate) const W: f32 = 800.0;
pub(crate) const H: f32 = 600.0;
pub(crate) const HUD_H: f32 = 36.0;
pub(crate) const TRAY_Y: f32 = 520.0;

pub(crate) const M_W: f32 = 64.0;
pub(crate) const M_H: f32 = 58.0;
pub(crate) const PX: f32 = 3.0; // pixel size for the hackers

pub(crate) const OK_GREEN: Color = Color::new(0.40, 0.90, 0.45, 1.0);
pub(crate) const ALERT: Color = Color::new(1.0, 0.25, 0.20, 1.0);
pub(crate) const TERM_GREEN: Color = Color::new(0.35, 1.0, 0.45, 1.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum OsKind {
    FreeBsd,
    Solaris,
    Minix,
    HpUx,
    Haiku,
}

impl OsKind {
    pub(crate) fn color(self) -> Color {
        match self {
            OsKind::FreeBsd => Color::new(0.95, 0.30, 0.30, 1.0),
            OsKind::Solaris => Color::new(0.75, 0.55, 0.95, 1.0),
            OsKind::Minix => Color::new(0.90, 0.85, 0.70, 1.0),
            OsKind::HpUx => Color::new(0.55, 0.70, 1.0, 1.0),
            OsKind::Haiku => Color::new(0.40, 0.70, 1.0, 1.0),
        }
    }
    /// FreeBSD is resilient: twice as long to overwrite.
    pub(crate) fn resilience(self) -> f32 {
        if self == OsKind::FreeBsd {
            2.0
        } else {
            1.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum MState {
    Clean,
    Linuxed,
    Tainted,
}

#[derive(Clone, Copy)]
pub(crate) struct Machine {
    pub(crate) pos: Vec2,
    pub(crate) os: OsKind,
    pub(crate) alt: bool, // HP-UX vs AIX, Solaris vs SunOS, BeOS vs Haiku
    pub(crate) state: MState,
    pub(crate) flash: f32,
    pub(crate) purge_hits: u8,
    pub(crate) be_timer: f32,
    pub(crate) be_done: bool,
}

impl Machine {
    pub(crate) fn name(&self) -> &'static str {
        match (self.os, self.alt) {
            (OsKind::FreeBsd, _) => "FreeBSD",
            (OsKind::Solaris, false) => "Solaris",
            (OsKind::Solaris, true) => "SunOS",
            (OsKind::Minix, _) => "MINIX",
            (OsKind::HpUx, false) => "HP-UX",
            (OsKind::HpUx, true) => "AIX",
            (OsKind::Haiku, false) => "BeOS",
            (OsKind::Haiku, true) => "Haiku",
        }
    }
    pub(crate) fn rect(&self) -> Rect {
        let extra = if self.os == OsKind::HpUx { 18.0 } else { 0.0 };
        Rect::new(self.pos.x - M_W / 2.0, self.pos.y - M_H / 2.0, M_W + extra, M_H)
    }
    fn stand(&self) -> Vec2 {
        let extra = if self.os == OsKind::HpUx { 18.0 } else { 0.0 };
        self.pos + vec2(M_W / 2.0 + 22.0 + extra, M_H / 2.0 + 6.0)
    }
    pub(crate) fn infected(&self) -> bool {
        self.state != MState::Clean
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Sprinter,
    Rusher,
    Distractor,
    Architect,
    /// Level 5+: installs fast and moves straight on to the next box.
    Hopper,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Carry {
    None,
    Iso,
    OsDisk(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mode {
    Seek,
    Install(usize, f32),
    Fetch,
    Leave,
    Wander(Vec2),
    Down(f32),
    GoBait(u32),
    Stall(f32, Stall),
}

/// Why a hacker stopped: eating pizza or reading a EULA in horror.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Stall {
    Eat,
    Read,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum BaitKind {
    Pizza,
    Eula,
}

/// Pizza or a EULA on the floor.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bait {
    id: u32,
    pub(crate) kind: BaitKind,
    pub(crate) pos: Vec2,
    left: f32,
    pub(crate) slices: u8,
}

pub(crate) const BAIT_COOLDOWN: f32 = 12.0;
pub(crate) const BAIT_LEVEL: u32 = 3;
pub(crate) const PIZZA_SLICES: u8 = 6;
const PIZZA_LURE: f32 = 220.0;
/// Later levels: something new every level up to 8.
const HOPPER_LEVEL: u32 = 5;
const BEOWULF_LEVEL: u32 = 6;
const SLASHDOT_LEVEL: u32 = 7;
const BIG_LAB_LEVEL: u32 = 8;
/// A Distro Hopper installs on this many machines before he leaves.
const HOPS: u8 = 3;
const SLASHDOT_TIME: f32 = 6.0;
/// After a Beowulf cluster the next arrival waits this many normal gaps.
const CLUSTER_BREATHER: f32 = 3.0;

/// Announced when a level starts.
fn level_news(level: u32) -> Option<&'static str> {
    Some(match level {
        BAIT_LEVEL => "New in the tray: pizza and EULAs!",
        4 => "Rumour has it the Architect drops by on even levels.",
        HOPPER_LEVEL => "Distro Hoppers: they install fast and never stop.",
        BEOWULF_LEVEL => "Beowulf clusters: some penguinistas now arrive in fours.",
        SLASHDOT_LEVEL => "Beware the /. effect: sudden traffic spikes.",
        BIG_LAB_LEVEL => "The lab is growing: more boxes to defend.",
        _ => return None,
    })
}
/// Draw scale of a pizza box on the floor.
pub(crate) const PIZZA_FLOOR: f32 = 0.95;
pub(crate) const EULA_RADIUS: f32 = 50.0;
const STALL_TIME: f32 = 3.0;

#[derive(Clone, Copy)]
pub(crate) struct Hacker {
    pub(crate) kind: Kind,
    pub(crate) pos: Vec2, // feet
    pub(crate) carry: Carry,
    pub(crate) mode: Mode,
    target: Option<usize>,
    speed: f32,
    pub(crate) walk: f32,
    pub(crate) face_left: bool,
    pub(crate) buff: f32,
    timer: f32,
    timer2: f32,
    life: f32,
    count: u8,
    last_bait: u32,
    pub(crate) clicks: u8,
    click_t: f32,
    gone: bool,
    pub(crate) look: Look,
    /// Seconds until he next feels like preaching.
    talk: f32,
    say: Option<&'static str>,
    say_t: f32,
    /// Where he was about HIT_LAG seconds ago; clicks there still count.
    trail: Vec2,
}

impl Hacker {
    pub(crate) fn new(kind: Kind, pos: Vec2, speed: f32, carry: Carry, mode: Mode) -> Self {
        Hacker {
            kind,
            pos,
            carry,
            mode,
            target: None,
            speed,
            walk: gen_range(0.0, 6.0),
            face_left: pos.x > W / 2.0,
            buff: 0.0,
            timer: gen_range(1.0, 3.0),
            timer2: gen_range(2.0, 4.0),
            life: 0.0,
            count: 0,
            last_bait: 0,
            clicks: 0,
            click_t: 0.0,
            gone: false,
            look: Look::random(),
            talk: gen_range(1.5, 6.0),
            say: None,
            say_t: 0.0,
            trail: pos,
        }
    }
    pub(crate) fn px(&self) -> f32 {
        if self.kind == Kind::Architect {
            4.0
        } else {
            PX
        }
    }
    fn hit(&self, p: Vec2) -> bool {
        let px = self.px();
        let (w, h) = (HACKER_W * px + 10.0, HACKER_H * px + 10.0);
        let at = |c: Vec2| Rect::new(c.x - w / 2.0, c.y - h, w, h + 6.0);
        let mut r = at(self.pos);
        // A fast hacker is hard to catch: the eye and the hand run a little
        // behind, so the stretch he just covered counts too.
        if self.trail.distance(self.pos) < 120.0 {
            r = r.combine_with(at(self.trail));
        }
        if self.kind == Kind::Architect {
            r.x -= 50.0;
            r.w += 100.0;
        }
        r.contains(p)
    }
    pub(crate) fn down(&self) -> bool {
        matches!(self.mode, Mode::Down(_))
    }
    /// Far enough inside the room for a bubble to point at him.
    pub(crate) fn on_screen(&self) -> bool {
        (10.0..W - 10.0).contains(&self.pos.x)
    }
    /// What he is shouting, and for how much longer.
    pub(crate) fn speech(&self) -> Option<(&'static str, f32)> {
        self.say.filter(|_| !self.gone).map(|s| (s, self.say_t))
    }
    fn shout(&mut self, line: &'static str, secs: f32) {
        self.say = Some(line);
        self.say_t = secs;
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum ItemKind {
    Iso,
    OsDisk(usize),
}

#[derive(Clone, Copy)]
pub(crate) struct Item {
    pub(crate) pos: Vec2,
    pub(crate) kind: ItemKind,
}

/// How far behind a moving hacker a click still counts, in seconds of his walk.
const HIT_LAG: f32 = 0.12;

/// Pause after the last hacker of a wave has gone before the level-done screen.
const END_BEAT: f32 = 0.5;

/// Points per ISO binned, times the level and the streak.
const RECYCLE: u32 = 10;
/// Binning another disc within this many seconds raises the streak, up to STREAK_MAX.
const STREAK_TIME: f32 = 4.0;
const STREAK_MAX: u32 = 5;
/// End-of-level bonus per level for leaving no ISO on the floor.
const CLEAN_FLOOR: f32 = 100.0;

/// A rant that was clicked fades out over this many seconds and lets clicks through.
const RANT_READ: f32 = 0.35;
/// Height of the red LKML header on a flame-thread mail.
pub(crate) const RANT_HEAD: f32 = 16.0;

pub(crate) struct Rant {
    pub(crate) rect: Rect,
    pub(crate) t: f32,
    pub(crate) seed: usize,
}

pub(crate) struct Edge {
    pub(crate) a: usize,
    pub(crate) b: usize,
    pub(crate) progress: f32,
}

pub(crate) struct Popup {
    pub(crate) pos: Vec2,
    pub(crate) text: String,
    pub(crate) t: f32,
    pub(crate) color: Color,
    pub(crate) term: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Drag {
    None,
    Item(ItemKind),
    Purge,
    Pizza,
    Eula,
}

#[derive(PartialEq)]
pub(crate) enum Screen {
    Boot,
    Menu,
    Play,
    Paused,
    LevelDone(f32),
    GameOver(f32),
}

pub(crate) const RANT_LINES: &[&str] = &[
    "> On Tue, you wrote:",
    ">> this patch is fine",
    "NAK. This is garbage.",
    "Who thought this was",
    "a good idea?!",
    "WE DO NOT BREAK",
    "USERSPACE.",
    "Re: Re: Re: [PATCH]",
    "Please, just stop.",
    "> > > > > > > > >",
];
// What they say lives in lines.rs, shared with the avatar maker.
#[path = "lines.rs"]
mod lines;
use lines::*;

const MAX_BUBBLES: usize = 3;
const SAY_TIME: f32 = 2.2;

fn say_lines(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Sprinter => SAY_SPRINTER,
        Kind::Rusher => SAY_RUSHER,
        Kind::Hopper => SAY_HOPPER,
        Kind::Architect => SAY_ARCHITECT,
        Kind::Distractor => &[],
    }
}

const SHOUTS: &[&str] = &["NAK!", "WRONG!", "Who wrote this?", "Breaks my build!", "Re: Re: Re:"];
const ARCH_WARN: &[&str] = &["Are you sure?", "Breaking userspace!", "Merged anyway"];

/// Between-level trivia: a question, then the answer after a short pause.
pub(crate) const TRIVIA: &[(&str, &[&str])] = &[
    ("When was Linux 1.0 released?", &["14 March 1994.", "Yes, the year this game is set in."]),
    ("When did the first Linux code (0.01) come out?", &["17 September 1991,", "about 10,000 lines of code."]),
    ("Where did Linus first announce Linux?", &["On the comp.os.minix newsgroup,", "25 August 1991, calling it \"just a hobby\"."]),
    ("What did Linus almost call it?", &["Freax. Ari Lemmke named the FTP folder", "\"linux\" instead, and the name stuck."]),
    ("Who drew Tux the penguin, and when?", &["Larry Ewing, in 1996,", "using the GIMP."]),
    ("Why a penguin?", &["Linus says a penguin bit him at a zoo", "in Australia. He blamed it on penguinitis."]),
    ("Which licence did Linux start with?", &["Linus's own, which banned commercial use.", "It switched to the GNU GPL in 1992 (0.12)."]),
    ("Which flame war broke out in January 1992?", &["MINIX author Andrew Tanenbaum posted", "\"Linux is obsolete\". Linus disagreed."]),
    ("What else did Linus write, in April 2005?", &["Git, to manage the kernel's code", "after losing access to BitKeeper."]),
    ("How big was Linux 1.0?", &["About 176,000 lines of code.", "Today's kernel has tens of millions."]),
    ("What is Linus's book called?", &["Just for Fun (2001),", "written with David Diamond."]),
    ("When did Linux 2.0 arrive?", &["June 1996, with support for", "computers with several CPUs."]),
    ("How many of the 500 fastest supercomputers run Linux?", &["All of them,", "every list since November 2017."]),
    ("Which phone system runs on the Linux kernel?", &["Android."]),
    ("How can you try Linux without installing it?", &["Boot a distro like Linux Mint, Ubuntu", "or Fedora from a USB stick."]),
    ("Which animal stood in for Tux in Linux 2.6.29?", &["Tuz, a Tasmanian devil in a fake penguin beak,", "to help save the endangered devils."]),
    ("Which kernel was nicknamed \"Linux for Workgroups\"?", &["Linux 3.11, in 2013: a nod to Windows for", "Workgroups 3.11, with a boot logo to match."]),
    ("Name a real Linux kernel codename.", &["\"Hurr durr I'ma sheep\" (4.0), \"Blurry Fish Butt\"", "(4.3) or \"Kleptomaniac Octopus\" (5.10)."]),
    ("What was Linux 3.13 called?", &["\"One Giant Leap for Frogkind\". Linux 3.10", "was \"Unicycling Gorilla\"."]),
    ("Can you play games on Linux?", &["Yes: Steam's Proton runs thousands of", "games made for other systems."]),
    ("What did the \"95\" in Postgres95 stand for?", &["The year 1995, not Windows 95.", "It ran on UNIX boxes and early Linux."]),
    ("Who taught Berkeley's POSTGRES to speak SQL?", &["Andrew Yu and Jolly Chen, in 1994.", "They called the result Postgres95."]),
    ("When did Postgres95 become PostgreSQL?", &["In 1996, with version 6.0.", "It still runs best on Linux."]),
];

pub(crate) const BUCKET: Rect = Rect { x: 540.0, y: 528.0, w: 80.0, h: 64.0 };
pub(crate) const PURGE: Rect = Rect { x: 650.0, y: 528.0, w: 80.0, h: 64.0 };
pub(crate) const PURGE_COOLDOWN: f32 = 3.0;
pub(crate) const PIZZA_BOX: Rect = Rect { x: 320.0, y: 528.0, w: 80.0, h: 64.0 };
pub(crate) const EULA_BOX: Rect = Rect { x: 430.0, y: 528.0, w: 80.0, h: 64.0 };

/// The Postgres elephant: wanders across the lab now and then. Click him and
/// he runs VACUUM on the floor.
pub(crate) struct Elephant {
    pub(crate) pos: Vec2, // feet
    pub(crate) dir: f32,
    pub(crate) vacuumed: bool,
    pub(crate) age: f32,
}

impl Elephant {
    fn enter() -> Elephant {
        let left = gen_range(0, 2) == 0;
        let y = gen_range(HUD_H + 140.0, TRAY_Y - 30.0);
        Elephant { pos: vec2(if left { -60.0 } else { W + 60.0 }, y), dir: if left { 1.0 } else { -1.0 }, vacuumed: false, age: 0.0 }
    }
    fn rect(&self) -> Rect {
        let (w, h) = (ELEPHANT_W * ELEPHANT_PX + 10.0, ELEPHANT_H * ELEPHANT_PX + 10.0);
        Rect::new(self.pos.x - w / 2.0, self.pos.y - h + 5.0, w, h)
    }
    fn gone(&self) -> bool {
        (self.dir > 0.0 && self.pos.x > W + 80.0) || (self.dir < 0.0 && self.pos.x < -80.0)
    }
}

pub(crate) const ELEPHANT_PX: f32 = 4.0;
/// The elephant may visit from this level, in about one level in ELEPHANT_ODDS.
const ELEPHANT_LEVEL: u32 = 3;
const ELEPHANT_ODDS: u32 = 3;
const ELEPHANT_SPEED: f32 = 55.0;
/// The big countdown shows when this many hackers or fewer are left.
pub(crate) const COUNTDOWN: usize = 5;
/// The Slashdot label counts down over its last this-many seconds.
pub(crate) const SLASHDOT_COUNT: f32 = 3.0;
/// How many recent lines a hacker avoids repeating.
const RECENT_SAYS: usize = 8;
/// An elephant is loud: clicked in play, the trumpet plays well above the
/// other effects (0.35). Arriving on the menu he's gentler, so as not to
/// startle anyone just typing `psql`.
const TRUMPET_VOLUME: f32 = 0.9;
const TRUMPET_MENU_VOLUME: f32 = 0.45;
/// How long the VACUUM news strip runs.
const VACUUM_TICKER: f32 = 6.0;

pub(crate) struct Game {
    pub(crate) screen: Screen,
    pub(crate) level: u32,
    pub(crate) score: u32,
    pub(crate) best: u32,
    pub(crate) scores: scores::Table,
    /// The handle being typed after a top-ten game.
    pub(crate) entry: Option<String>,
    /// Where the last game landed on the board.
    pub(crate) rank: Option<usize>,
    /// The world top ten (web only), once the score server has answered.
    pub(crate) world: Option<scores::Table>,
    /// Where the last game landed on the world board.
    pub(crate) world_rank: Option<usize>,
    /// A word from the world board about the last score, if any.
    pub(crate) world_note: Option<&'static str>,
    /// The player wants the score on the world board.
    pub(crate) public: bool,
    /// The game-over screen shows the world board, not the lab's.
    pub(crate) board_world: bool,
    /// A score is on its way to the world board.
    pub(crate) world_wait: bool,
    /// The achievement just earned, and how long its banner has shown.
    pub(crate) ach_banner: Option<(&'static str, f32)>,
    /// Achievements changed: the top ten file needs saving.
    pub(crate) ach_new: bool,
    /// LKML mails marked read this game.
    rants_read: u32,
    /// A phone or tablet: the handle is typed on the screen keyboard.
    pub(crate) touch: bool,
    /// The screen keyboard's text field has the focus.
    pub(crate) kb_focus: bool,
    /// This frame is the one captured for sharing (the Share button hides).
    pub(crate) snap_now: bool,
    /// The final screen has been captured for this game.
    pub(crate) snap_done: bool,
    /// What became of "Share score", and for how long it has shown.
    pub(crate) share_note: Option<(&'static str, f32)>,
    slashdot_due: bool,
    pub(crate) slashdot: f32,
    pub(crate) machines: Vec<Machine>,
    pub(crate) hackers: Vec<Hacker>,
    pub(crate) items: Vec<Item>,
    pub(crate) baits: Vec<Bait>,
    bait_id: u32,
    pub(crate) pizza_cd: f32,
    pub(crate) eula_cd: f32,
    pub(crate) rants: Vec<Rant>,
    pub(crate) edges: Vec<Edge>,
    pub(crate) popups: Vec<Popup>,
    wave_total: u32,
    spawned: u32,
    spawn_t: f32,
    architect_due: bool,
    /// The first Mailing List Distractor of a game gets announced.
    distractor_met: bool,
    haiku_due: bool,
    pub(crate) drag: Drag,
    pub(crate) purge_cd: f32,
    pub(crate) freeze: f32,
    speed_mult: f32,
    minix_lost: bool,
    pub(crate) tip: usize,
    pub(crate) bonus: u32,
    /// ISOs binned this level, and how many were left on the floor at the end.
    pub(crate) recycled: u32,
    pub(crate) iso_left: u32,
    pub(crate) recycle_bonus: u32,
    recycle_streak: u32,
    recycle_t: f32,
    /// Seconds since the last hacker of a beaten wave finished falling.
    wind_down: f32,
    pub(crate) elephant: Option<Elephant>,
    elephant_due: bool,
    /// Seconds left on the VACUUM news strip, and how many ISOs it cleared.
    pub(crate) vacuum_t: f32,
    pub(crate) vacuumed_n: u32,
    /// Someone typed `psql` on the menu: the elephant joins the parade.
    pub(crate) psql: bool,
    menu_typed: String,
    /// The countdown number on screen (0: none), and its pop when it changes.
    count_shown: usize,
    pub(crate) count_pop: f32,
    last_pinged: bool,
    /// This level had a Slashdot spike: its news runs on the level-done screen.
    pub(crate) slashdotted: bool,
    /// Lines said lately: a hacker picks a line that isn't among them.
    recent_says: Vec<&'static str>,
    pub(crate) cursor: Vec2,
    pub(crate) bell: bool,
    pub(crate) sounds: Option<Sounds>,
    pub(crate) menu_looks: Vec<Look>,
}

fn step(pos: &mut Vec2, to: Vec2, d: f32) -> (bool, f32) {
    let delta = to - *pos;
    let len = delta.length();
    if len <= d {
        *pos = to;
    } else {
        *pos += delta / len * d;
    }
    (len <= d, delta.x)
}

/// What a hacker goes back to after pizza or a EULA.
fn resume_mode(h: &Hacker) -> Mode {
    match h.kind {
        Kind::Distractor | Kind::Architect => Mode::Wander(random_floor_point()),
        Kind::Sprinter | Kind::Hopper if h.carry == Carry::Iso => Mode::Seek,
        Kind::Rusher if h.count < 2 => Mode::Seek,
        _ => Mode::Leave,
    }
}

fn exit_point(p: Vec2) -> Vec2 {
    if p.x < W / 2.0 {
        vec2(-50.0, p.y)
    } else {
        vec2(W + 50.0, p.y)
    }
}

fn random_floor_point() -> Vec2 {
    vec2(gen_range(60.0, W - 60.0), gen_range(HUD_H + 90.0, TRAY_Y - 20.0))
}

/// Seven hackers for the menu, each with a different hair style, and always
/// a mix: three in glasses, four without.
fn menu_parade() -> Vec<Look> {
    let mut specs = [true, true, true, false, false, false, false];
    specs.shuffle();
    Look::fresh(specs.len())
        .into_iter()
        .zip(specs)
        .map(|(mut look, glasses)| {
            look.glasses = glasses;
            look
        })
        .collect()
}

/// A short stroll from `p`, kept on the lab floor.
fn loiter_point(p: Vec2) -> Vec2 {
    let to = p + vec2(gen_range(-140.0, 140.0), gen_range(-80.0, 80.0));
    vec2(to.x.clamp(60.0, W - 60.0), to.y.clamp(HUD_H + 90.0, TRAY_Y - 20.0))
}

impl Game {
    pub(crate) fn new(sounds: Option<Sounds>) -> Self {
        Game {
            screen: Screen::Menu,
            level: 1,
            score: 0,
            best: 0,
            scores: scores::Table::default_table(),
            entry: None,
            rank: None,
            world: None,
            world_rank: None,
            world_note: None,
            public: true,
            board_world: false,
            world_wait: false,
            ach_banner: None,
            ach_new: false,
            rants_read: 0,
            touch: false,
            kb_focus: false,
            share_note: None,
            snap_now: false,
            snap_done: false,
            slashdot_due: false,
            slashdot: 0.0,
            machines: vec![],
            hackers: vec![],
            items: vec![],
            rants: vec![],
            edges: vec![],
            popups: vec![],
            wave_total: 0,
            spawned: 0,
            spawn_t: 0.0,
            architect_due: false,
            distractor_met: false,
            haiku_due: false,
            drag: Drag::None,
            purge_cd: 0.0,
            baits: vec![],
            bait_id: 0,
            pizza_cd: 0.0,
            eula_cd: 0.0,
            freeze: 0.0,
            speed_mult: 1.0,
            minix_lost: false,
            tip: 0,
            bonus: 0,
            recycled: 0,
            iso_left: 0,
            recycle_bonus: 0,
            recycle_streak: 0,
            recycle_t: 0.0,
            wind_down: 0.0,
            elephant: None,
            elephant_due: false,
            vacuum_t: 0.0,
            vacuumed_n: 0,
            psql: false,
            menu_typed: String::new(),
            count_shown: 0,
            count_pop: 0.0,
            last_pinged: false,
            slashdotted: false,
            recent_says: vec![],
            cursor: vec2(W / 2.0, H / 2.0),
            bell: true,
            sounds,
            menu_looks: menu_parade(),
        }
    }

    pub(crate) fn play(&self, f: impl Fn(&Sounds) -> &Sound) {
        self.play_at(f, 0.35);
    }

    /// Play a sound louder or softer than the usual effects.
    fn play_at(&self, f: impl Fn(&Sounds) -> &Sound, volume: f32) {
        if let (true, Some(s)) = (self.bell, &self.sounds) {
            play_sound(f(s), PlaySoundParams { looped: false, volume });
        }
    }

    /// Runs the clocks of the achievement banner and the share note.
    pub(crate) fn tick_banner(&mut self, dt: f32) {
        if let Some((_, t)) = &mut self.ach_banner {
            *t += dt;
            if *t > 3.6 {
                self.ach_banner = None;
            }
        }
        if let Some((_, t)) = &mut self.share_note {
            *t += dt;
            if *t > 3.0 {
                self.share_note = None;
            }
        }
    }

    /// Whether to capture the final screen now, for sharing: once the handle
    /// is in and the screen has settled (the world board answered, or gave up).
    pub(crate) fn snap_ready(&self) -> bool {
        match self.screen {
            Screen::GameOver(gt) => !self.snap_done && self.entry.is_none() && gt > 0.8 && (!self.world_wait || gt > 4.0),
            _ => false,
        }
    }

    /// The line "Share score" shares or copies; the page adds its address.
    pub(crate) fn share_text(&self) -> String {
        let place = self.world_rank.map_or(String::new(), |r| format!(", #{} on the world top ten", r + 1));
        format!("Linux took my whole lab in xLinus: {} points on level {}{place}. Your turn:", self.score, self.level)
    }

    /// Something the page reports (ui.rs). True when the handle is to be
    /// saved now (Enter or Done on the screen keyboard).
    pub(crate) fn on_ui(&mut self, ev: ui::Event) -> bool {
        match ev {
            ui::Event::Typed { text, enter } => {
                if let Some(name) = &mut self.entry {
                    *name = text.chars().filter(|&c| scores::name_char(c)).take(scores::NAME_MAX).collect();
                    return enter;
                }
            }
            ui::Event::Focus(on) => self.kb_focus = on,
            ui::Event::Shared(how) => {
                self.share_note = Some((
                    match how.as_str() {
                        "copied" => "Copied!",
                        "shared" => "Shared!",
                        _ => "Can't share",
                    },
                    0.0,
                ));
            }
        }
        false
    }

    /// Earns an achievement, once: a banner, a chime, and a save.
    pub(crate) fn unlock(&mut self, id: &str) {
        let Some(a) = achievements::get(id) else { return };
        if self.scores.achievements.iter().any(|x| x == id) {
            return;
        }
        self.scores.achievements.push(id.to_string());
        self.ach_new = true;
        self.ach_banner = Some((a.title, 0.0));
        self.play(|s| &s.rescue);
    }

    /// Whether the score would make the world top ten, and the player wants it there.
    pub(crate) fn world_qualifies(&self) -> bool {
        self.public && self.world.as_ref().is_some_and(|w| w.qualifies(self.score))
    }

    /// The handle is typed: the score goes on the lab's board if it made it,
    /// and the name and score to send are returned if it makes the world's.
    pub(crate) fn save_entry(&mut self) -> Option<(String, u32, u32)> {
        let name = scores::clean_name(&self.entry.take().unwrap_or_default());
        self.rank = self.scores.insert(&name, self.score, self.level);
        if !name.is_empty() {
            self.scores.last_name = name.clone();
        }
        self.world_wait = self.world_qualifies();
        self.board_world = self.world_wait;
        self.world_wait.then_some((name, self.score, self.level))
    }

    /// An answer from the score server.
    pub(crate) fn on_net(&mut self, reply: net::Reply) {
        match reply {
            net::Reply::Top(t) => self.world = Some(t),
            net::Reply::Placed { place, shown, pending, top } => {
                self.world = Some(top);
                self.world_rank = place;
                self.world_wait = false;
                self.world_note = if pending {
                    Some("Your handle shows as ##### until a moderator approves it.")
                } else if shown.starts_with('#') {
                    Some("That handle didn't pass the filter, so it shows as #####.")
                } else if place.is_none() {
                    Some("Someone just beat it: not on the world board this time.")
                } else {
                    None
                };
            }
            net::Reply::Refused(why) => {
                self.world_wait = false;
                self.board_world = false;
                self.world_note = Some(match why.as_str() {
                    "rate" => "Too many scores from here lately: saved in the lab only.",
                    "network" | "server" | "storage" => "The world board is out of reach: saved in the lab only.",
                    _ => "The world board didn't take this score.",
                });
            }
        }
    }

    pub(crate) fn start_game(&mut self) {
        self.level = 1;
        self.score = 0;
        self.distractor_met = false;
        self.world_rank = None;
        self.world_note = None;
        self.board_world = false;
        self.world_wait = false;
        self.rants_read = 0;
        self.share_note = None;
        self.snap_done = false;
        self.tip = gen_range(0, TRIVIA.len());
        self.start_level();
    }

    pub(crate) fn start_level(&mut self) {
        let cap = if self.level >= BIG_LAB_LEVEL { 17 } else { 14 };
        let n = (5 + self.level).min(cap) as usize;
        let (cols, rows) = (6usize, 3usize);
        let cw = (W - 80.0) / cols as f32;
        let ch = (TRAY_Y - HUD_H - 90.0) / rows as f32;
        let centre = (2 + gen_range(0, 2), 1);
        let mut cells: Vec<(usize, usize)> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (c, r)))
            .filter(|&c| c != centre)
            .collect();
        cells.shuffle();
        cells.insert(0, centre); // MINIX starts in the centre of the map
        let mut pool = vec![OsKind::FreeBsd, OsKind::Solaris, OsKind::HpUx];
        let mut kinds = vec![OsKind::Minix];
        while kinds.len() < n {
            pool.shuffle();
            kinds.extend(pool.iter().copied());
        }
        self.machines = cells
            .iter()
            .zip(kinds.iter())
            .take(n)
            .map(|(&(c, r), &os)| Machine {
                pos: vec2(
                    40.0 + cw * (c as f32 + 0.5) - 8.0 + gen_range(-10.0, 10.0),
                    HUD_H + 60.0 + ch * (r as f32 + 0.5) + gen_range(-8.0, 8.0),
                ),
                os,
                alt: gen_range(0, 2) == 1,
                state: MState::Clean,
                flash: 0.0,
                purge_hits: 0,
                be_timer: 0.0,
                be_done: false,
            })
            .collect();
        self.edges.clear();
        for i in 0..self.machines.len() {
            self.link_nearest(i, if self.level >= 3 { 2 } else { 1 });
        }
        self.hackers.clear();
        self.items.clear();
        self.baits.clear();
        self.recycled = 0;
        self.recycle_streak = 0;
        self.recycle_t = 0.0;
        self.wind_down = 0.0;
        self.pizza_cd = 0.0;
        self.eula_cd = 0.0;
        self.rants.clear();
        self.popups.clear();
        self.wave_total = limits::wave_total(self.level);
        self.spawned = 0;
        self.spawn_t = 1.0;
        self.architect_due = self.level >= 4 && self.level % 2 == 0;
        self.haiku_due = self.level == 3 || (self.level >= 2 && gen_range(0, 2) == 0);
        self.drag = Drag::None;
        self.purge_cd = 0.0;
        self.freeze = 0.0;
        self.speed_mult = 1.0;
        self.minix_lost = false;
        self.slashdot_due = self.level >= SLASHDOT_LEVEL;
        self.slashdot = 0.0;
        self.elephant = None;
        self.elephant_due = self.level >= ELEPHANT_LEVEL && gen_range(0, ELEPHANT_ODDS) == 0;
        self.vacuum_t = 0.0;
        self.count_shown = 0;
        self.count_pop = 0.0;
        self.last_pinged = false;
        self.slashdotted = false;
        self.screen = Screen::Play;
        if let Some(news) = level_news(self.level) {
            self.popup(vec2(W / 2.0, 100.0), news, TUX_ORANGE);
        }
        if self.level >= 10 {
            self.unlock("level10");
        }
    }

    /// Thicknet coax between nearby machines.
    fn link_nearest(&mut self, i: usize, k: usize) {
        let p = self.machines[i].pos;
        let mut others: Vec<(f32, usize)> = (0..self.machines.len())
            .filter(|&j| j != i)
            .map(|j| (self.machines[j].pos.distance(p), j))
            .collect();
        others.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(_, j) in others.iter().take(k) {
            let (a, b) = (i.min(j), i.max(j));
            if !self.edges.iter().any(|e| e.a == a && e.b == b) {
                self.edges.push(Edge { a, b, progress: 0.0 });
            }
        }
    }

    pub(crate) fn clean_count(&self) -> usize {
        self.machines.iter().filter(|m| !m.infected()).count()
    }

    /// Every untouched Solaris box adds 0.5 to the score multiplier.
    pub(crate) fn multiplier(&self) -> f32 {
        1.0 + 0.5
            * self
                .machines
                .iter()
                .filter(|m| m.os == OsKind::Solaris && !m.infected())
                .count() as f32
    }

    fn award(&mut self, base: u32) -> u32 {
        let pts = (base as f32 * self.multiplier()).round() as u32;
        self.score += pts;
        pts
    }

    fn popup(&mut self, pos: Vec2, text: impl Into<String>, color: Color) {
        self.popups.push(Popup { pos, text: text.into(), t: 0.0, color, term: false });
    }

    fn term_popup(&mut self, pos: Vec2, text: impl Into<String>) {
        self.popups.push(Popup { pos, text: text.into(), t: 0.0, color: TERM_GREEN, term: true });
    }

    pub(crate) fn install_time(&self) -> f32 {
        (2.6 - self.level as f32 * 0.12).max(0.9)
    }

    fn spread_time(&self) -> f32 {
        (12.0 - self.level as f32 * 0.6).max(5.0)
    }

    pub(crate) fn infect(&mut self, k: usize, st: MState) {
        let m = &mut self.machines[k];
        if m.infected() {
            if st == MState::Tainted {
                m.state = MState::Tainted;
            }
            return;
        }
        m.state = st;
        m.flash = 1.0;
        m.purge_hits = 0;
        let (pos, os) = (m.pos, m.os);
        self.play(|s| &s.infect);
        if os == OsKind::Minix && !self.minix_lost {
            self.minix_lost = true;
            self.speed_mult = 1.35;
            self.popup(pos - vec2(0.0, 60.0), "MINIX LOST! Wave speeds up!", ALERT);
        }
    }

    pub(crate) fn rescue(&mut self, k: usize, base: u32) {
        let m = &mut self.machines[k];
        m.state = MState::Clean;
        m.flash = 1.0;
        m.purge_hits = 0;
        let pos = m.pos;
        self.items.retain(|it| it.kind != ItemKind::OsDisk(k));
        for e in &mut self.edges {
            if e.a == k || e.b == k {
                e.progress = 0.0;
            }
        }
        let pts = self.award(base * self.level);
        self.popup(pos - vec2(0.0, 44.0), format!("restored +{pts}"), OK_GREEN);
        self.play(|s| &s.rescue);
    }

    fn pick_kind(&self) -> Kind {
        let r = gen_range(0.0, 1.0);
        let rusher = if self.level >= 2 { (0.12 * (self.level - 1) as f32).min(0.3) } else { 0.0 };
        let distractor = if self.level >= 3 { 0.12 } else { 0.0 };
        let hopper = if self.level >= HOPPER_LEVEL { 0.15 } else { 0.0 };
        if r < rusher {
            Kind::Rusher
        } else if r < rusher + distractor {
            Kind::Distractor
        } else if r < rusher + distractor + hopper {
            Kind::Hopper
        } else {
            Kind::Sprinter
        }
    }

    fn spawn(&mut self, kind: Kind, at: Option<Vec2>) {
        let pos = at.unwrap_or_else(|| {
            let x = if gen_range(0, 2) == 0 { -30.0 } else { W + 30.0 };
            vec2(x, gen_range(HUD_H + 90.0, TRAY_Y - 20.0))
        });
        let base = (46.0 + self.level as f32 * 6.0).min(140.0) * gen_range(0.85, 1.15);
        let h = match kind {
            Kind::Sprinter => Hacker::new(kind, pos, base, Carry::Iso, Mode::Seek),
            Kind::Rusher => Hacker::new(kind, pos, base * 2.0, Carry::None, Mode::Seek),
            Kind::Distractor => Hacker::new(kind, pos, base * 0.7, Carry::None, Mode::Wander(random_floor_point())),
            Kind::Architect => Hacker::new(kind, pos, 28.0, Carry::None, Mode::Wander(random_floor_point())),
            Kind::Hopper => Hacker::new(kind, pos, base * 1.1, Carry::Iso, Mode::Seek),
        };
        self.hackers.push(h);
    }

    /// Four sprinters at once, from the same side.
    fn spawn_cluster(&mut self) {
        let left = gen_range(0, 2) == 0;
        let y = gen_range(HUD_H + 130.0, TRAY_Y - 70.0);
        for k in 0..4 {
            let x = if left { -30.0 - k as f32 * 26.0 } else { W + 30.0 + k as f32 * 26.0 };
            let dy = if k % 2 == 0 { -22.0 } else { 22.0 };
            self.spawn(Kind::Sprinter, Some(vec2(x, y + dy)));
        }
        self.spawned += 4;
        let px = if left { 200.0 } else { W - 200.0 };
        self.popup(vec2(px, y - 60.0), "Imagine a Beowulf cluster of these!", TUX_ORANGE);
    }

    fn spawn_haiku(&mut self) {
        // A crowded lab (level 8+) may have no roomy spot: accept a tighter one.
        for k in 0..240 {
            let room = [110.0, 95.0, 80.0][k / 80];
            let p = vec2(gen_range(70.0, W - 110.0), gen_range(HUD_H + 70.0, TRAY_Y - 60.0));
            if self.machines.iter().all(|m| m.pos.distance(p) > room) {
                self.machines.push(Machine {
                    pos: p,
                    os: OsKind::Haiku,
                    alt: gen_range(0, 2) == 1,
                    state: MState::Clean,
                    flash: 1.0,
                    purge_hits: 0,
                    be_timer: 0.0,
                    be_done: false,
                });
                let k = self.machines.len() - 1;
                self.link_nearest(k, 1);
                let name = self.machines[k].name();
                self.popup(p - vec2(0.0, 50.0), format!("A wild {name} box appears!"), Color::new(0.5, 0.75, 1.0, 1.0));
                self.play(|s| &s.bell);
                return;
            }
        }
    }

    /// Hackers other than `me` with a speech bubble up.
    fn speaking(&self, me: usize) -> usize {
        self.hackers.iter().enumerate().filter(|(i, h)| *i != me && h.speech().is_some()).count()
    }

    fn taken_by_others(&self, me: usize) -> Vec<usize> {
        self.hackers
            .iter()
            .enumerate()
            .filter(|(i, h)| *i != me && !h.gone && matches!(h.kind, Kind::Sprinter | Kind::Hopper))
            .filter_map(|(_, h)| match h.mode {
                Mode::Install(m, _) => Some(m),
                Mode::Seek => h.target,
                _ => None,
            })
            .collect()
    }

    fn nearest_clean(&self, from: Vec2, exclude: &[usize], prefer: Option<OsKind>) -> Option<usize> {
        let cands: Vec<usize> = (0..self.machines.len())
            .filter(|i| !self.machines[*i].infected() && !exclude.contains(i))
            .collect();
        let pref: Vec<usize> = match prefer {
            Some(os) => cands.iter().copied().filter(|&i| self.machines[i].os == os).collect(),
            None => vec![],
        };
        let pool = if pref.is_empty() { cands } else { pref };
        pool.into_iter().min_by(|&a, &b| {
            let da = self.machines[a].pos.distance(from);
            let db = self.machines[b].pos.distance(from);
            da.total_cmp(&db)
        })
    }

    /// Seconds between arrivals; shrinks with the level but never below a floor.
    fn spawn_gap(&self) -> f32 {
        limits::spawn_gap(self.level)
    }

    fn max_active(&self) -> usize {
        (2 + self.level as usize).min(12) + if self.slashdot > 0.0 { 4 } else { 0 }
    }

    /// The wave is beaten: let the last squash play out, then a short beat,
    /// before the level-done screen freezes the room.
    fn wound_down(&mut self, dt: f32) -> bool {
        if self.hackers.iter().any(|h| h.down()) {
            self.wind_down = 0.0;
            return false;
        }
        self.wind_down += dt;
        self.wind_down >= END_BEAT
    }

    /// How many are left to squash (still to come plus standing), when that
    /// is COUNTDOWN or fewer: the countdown strip. A quick player keeps the
    /// floor clear, so the last of a wave often hasn't arrived yet: count
    /// them too, or the strip would only ever show "1".
    pub(crate) fn countdown(&self) -> Option<usize> {
        let left = self.remaining();
        (1..=COUNTDOWN).contains(&left).then_some(left)
    }

    /// The last hacker of the wave, once he is in the room.
    pub(crate) fn last_hacker(&self) -> Option<&Hacker> {
        if self.countdown() != Some(1) {
            return None;
        }
        self.hackers.iter().find(|h| !h.down() && !h.gone)
    }

    /// The strip brightens when the count changes, and the last hacker gets
    /// a ping once he is in the room.
    fn update_countdown(&mut self) {
        let now = self.countdown().unwrap_or(0);
        if now != self.count_shown {
            if now > 0 {
                self.count_pop = 1.0;
            }
            self.count_shown = now;
        }
        if !self.last_pinged && self.last_hacker().is_some() {
            self.last_pinged = true;
            self.play(|s| &s.ping);
        }
    }

    /// Seconds to show on the Slashdot label: only in its last few seconds.
    pub(crate) fn slashdot_count(&self) -> Option<u32> {
        (self.slashdot > 0.0 && self.slashdot <= SLASHDOT_COUNT).then(|| self.slashdot.ceil() as u32)
    }

    pub(crate) fn remaining(&self) -> usize {
        (self.wave_total - self.spawned) as usize
            + self.hackers.iter().filter(|h| !h.down()).count()
            + self.architect_due as usize
    }

    // -------------------------------------------------------------- update

    pub(crate) fn update_play(&mut self, dt: f32, mouse: Vec2, pressed: bool, released: bool) {
        // The real system pointer: nothing may slow it or it feels like lag.
        self.cursor = mouse;
        let cur = self.cursor;
        let frozen = self.freeze > 0.0;
        self.freeze = (self.freeze - dt).max(0.0);
        self.purge_cd = (self.purge_cd - dt).max(0.0);
        self.pizza_cd = (self.pizza_cd - dt).max(0.0);
        self.eula_cd = (self.eula_cd - dt).max(0.0);
        self.recycle_t = (self.recycle_t - dt).max(0.0);
        self.vacuum_t = (self.vacuum_t - dt).max(0.0);
        self.count_pop = (self.count_pop - dt / 0.3).max(0.0);
        self.update_elephant(dt);
        self.update_countdown();
        if !frozen {
            for b in &mut self.baits {
                b.left -= dt;
            }
        }
        self.baits.retain(|b| b.left > 0.0 && b.slices > 0);

        // Spawning.
        let active = self.hackers.iter().filter(|h| !h.down()).count();
        let spike = if self.slashdot > 0.0 { 2.5 } else { 1.0 };
        self.slashdot = (self.slashdot - dt).max(0.0);
        self.spawn_t -= dt * self.speed_mult * spike;
        if !frozen && self.spawned < self.wave_total && self.spawn_t <= 0.0 && active < self.max_active() {
            let gap = self.spawn_gap() * gen_range(0.7, 1.3);
            let cluster = self.level >= BEOWULF_LEVEL
                && self.wave_total - self.spawned >= 4
                && self.slashdot == 0.0
                && gen_range(0, 5) == 0;
            if cluster {
                self.spawn_cluster();
                // Four at once: give the player a breather before the next.
                self.spawn_t = gap * CLUSTER_BREATHER;
            } else {
                let k = self.pick_kind();
                self.spawn(k, None);
                if k == Kind::Distractor && !self.distractor_met {
                    self.distractor_met = true;
                    self.popup(vec2(W / 2.0, 90.0), "A Mailing List Distractor joins the thread", TUX_ORANGE);
                    self.play(|s| &s.warn);
                }
                self.spawned += 1;
                self.spawn_t = gap;
            }
            if self.slashdot_due && self.spawned * 3 >= self.wave_total {
                self.slashdot_due = false;
                self.slashdot = SLASHDOT_TIME;
                self.slashdotted = true;
                self.play(|s| &s.warn);
            }
            if self.architect_due && self.spawned * 2 >= self.wave_total {
                self.architect_due = false;
                self.spawn(Kind::Architect, None);
                self.popup(vec2(W / 2.0, 90.0), "The \"Just for Fun\" Architect has arrived", TUX_ORANGE);
                self.play(|s| &s.warn);
            }
            if self.haiku_due && self.spawned as f32 >= self.wave_total as f32 * 0.4 {
                self.haiku_due = false;
                self.spawn_haiku();
            }
        }

        // Input.
        if pressed {
            self.on_press(cur);
        }
        if self.drag != Drag::None && released {
            let d = self.drag;
            self.drag = Drag::None;
            self.on_drop(d, cur);
        }

        if !frozen {
            self.update_hackers(dt);
            self.update_network(dt);
        }
        self.hackers.retain(|h| !h.gone);

        // BeOS/Haiku: keep it clean for 12 s and you get a Compile Freeze.
        for k in 0..self.machines.len() {
            let m = &mut self.machines[k];
            m.flash = (m.flash - dt * 2.0).max(0.0);
            if m.os == OsKind::Haiku && !m.be_done && !m.infected() {
                m.be_timer += dt;
                if m.be_timer >= 12.0 {
                    m.be_done = true;
                    let p = m.pos;
                    self.freeze = 5.0;
                    let pts = self.award(300);
                    self.popup(p - vec2(0.0, 50.0), format!("COMPILE FREEZE! +{pts}"), Color::new(0.5, 0.8, 1.0, 1.0));
                    self.play(|s| &s.freeze);
                    self.unlock("haiku");
                }
            }
        }
        for r in &mut self.rants {
            r.t -= dt;
        }
        self.rants.retain(|r| r.t > 0.0);
        for p in &mut self.popups {
            p.t += dt;
            p.pos.y -= 26.0 * dt;
        }
        self.popups.retain(|p| p.t < 1.4);

        if self.clean_count() == 0 {
            self.best = self.best.max(self.score);
            self.drag = Drag::None;
            self.screen = Screen::GameOver(0.0);
            self.rank = None;
            self.entry = (self.scores.qualifies(self.score) || self.world_qualifies()).then(|| self.scores.last_name.clone());
        } else if self.remaining() == 0 && !self.haiku_due && self.wound_down(dt) {
            self.bonus = (self.clean_count() as f32 * 50.0 * self.level as f32 * self.multiplier()) as u32;
            self.score += self.bonus;
            // Recycling: a clean floor at the end of the wave pays extra.
            self.iso_left = self.items.iter().filter(|it| it.kind == ItemKind::Iso).count() as u32;
            self.recycle_bonus = if self.recycled > 0 && self.iso_left == 0 {
                (CLEAN_FLOOR * self.level as f32 * self.multiplier()) as u32
            } else {
                0
            };
            self.score += self.recycle_bonus;
            self.best = self.best.max(self.score);
            if self.clean_count() == self.machines.len() {
                self.unlock("uptime");
            }
            if self.slashdotted {
                self.unlock("slashdot");
            }
            self.tip = (self.tip + 1) % TRIVIA.len();
            self.drag = Drag::None;
            self.screen = Screen::LevelDone(0.0);
        }
    }

    /// Zero-mercy networking: Penguinitis spreads along the coax.
    fn update_network(&mut self, dt: f32) {
        let base = self.spread_time();
        let mut to_infect = vec![];
        for e in &mut self.edges {
            let (ma, mb) = (&self.machines[e.a], &self.machines[e.b]);
            let target = match (ma.infected(), mb.infected()) {
                (true, false) => Some(e.b),
                (false, true) => Some(e.a),
                _ => None,
            };
            match target {
                Some(t) => {
                    e.progress += dt / (base * self.machines[t].os.resilience());
                    if e.progress >= 1.0 {
                        e.progress = 0.0;
                        to_infect.push(t);
                    }
                }
                None => e.progress = 0.0,
            }
        }
        for t in to_infect {
            if !self.machines[t].infected() {
                let p = self.machines[t].pos;
                self.infect(t, MState::Linuxed);
                self.popup(p - vec2(0.0, 44.0), "packet storm!", TUX_ORANGE);
            }
        }
    }

    fn update_hackers(&mut self, dt: f32) {
        let install = self.install_time();
        for i in 0..self.hackers.len() {
            let mut h = self.hackers[i];
            if h.gone {
                continue;
            }
            h.buff = (h.buff - dt).max(0.0);
            h.life += dt;
            h.trail += (h.pos - h.trail) * (dt / HIT_LAG).min(1.0);
            h.say_t = (h.say_t - dt).max(0.0);
            if h.say_t == 0.0 {
                h.say = None;
            }
            h.talk -= dt;
            if h.talk <= 0.0 {
                h.talk = gen_range(6.0, 12.0);
                let chatty = matches!(h.mode, Mode::Seek | Mode::Fetch | Mode::Leave | Mode::Wander(_) | Mode::Install(..))
                    && h.on_screen();
                if chatty && self.speaking(i) < MAX_BUBBLES {
                    if let Some(line) = self.pick_line(h.kind) {
                        h.shout(line, SAY_TIME);
                    }
                }
            }
            h.click_t = (h.click_t - dt).max(0.0);
            if h.click_t == 0.0 {
                h.clicks = 0;
            }
            let boost = if h.buff > 0.0 { 1.6 } else { 1.0 };
            let d = h.speed * self.speed_mult * boost * dt;
            let mut moved = None;
            self.bait_check(&mut h);
            match h.mode {
                Mode::Down(t) => {
                    let t = t - dt;
                    if t <= 0.0 {
                        h.gone = true
                    } else {
                        h.mode = Mode::Down(t)
                    }
                }
                Mode::Seek => match h.kind {
                    Kind::Sprinter | Kind::Hopper => {
                        if h.carry != Carry::Iso {
                            h.mode = Mode::Fetch;
                        } else {
                            let valid = h.target.map_or(false, |m| !self.machines[m].infected());
                            if !valid {
                                let taken = self.taken_by_others(i);
                                h.target = self.nearest_clean(h.pos, &taken, None);
                            }
                            match h.target {
                                // Every clean box has a hacker on it: hang around and look
                                // again, rather than walk off with the ISO. Leave only
                                // when the lab has nothing clean left.
                                None if self.clean_count() > 0 => h.mode = Mode::Wander(loiter_point(h.pos)),
                                None => h.mode = Mode::Leave,
                                Some(m) => {
                                    let (arrived, dx) = step(&mut h.pos, self.machines[m].stand(), d);
                                    moved = Some(dx);
                                    if arrived {
                                        h.mode = Mode::Install(m, 0.0);
                                    }
                                }
                            }
                        }
                    }
                    Kind::Rusher => {
                        // git push --force: straight for the target, Solaris first.
                        let valid = h.target.map_or(false, |m| !self.machines[m].infected());
                        if !valid {
                            h.target = self.nearest_clean(h.pos, &[], Some(OsKind::Solaris));
                        }
                        match h.target {
                            None => h.mode = Mode::Leave,
                            Some(m) => {
                                let (arrived, dx) = step(&mut h.pos, self.machines[m].stand(), d);
                                moved = Some(dx);
                                if arrived {
                                    self.infect(m, MState::Tainted);
                                    let p = self.machines[m].pos - vec2(0.0, 50.0);
                                    self.term_popup(p, "$ git push --force");
                                    h.count += 1;
                                    h.target = None;
                                    if h.count >= 2 {
                                        h.mode = Mode::Leave;
                                    }
                                }
                            }
                        }
                    }
                    _ => h.mode = Mode::Leave,
                },
                Mode::Fetch => {
                    let nearest = self
                        .items
                        .iter()
                        .enumerate()
                        .filter(|(_, it)| it.kind == ItemKind::Iso)
                        .min_by(|a, b| a.1.pos.distance(h.pos).total_cmp(&b.1.pos.distance(h.pos)))
                        .map(|(k, it)| (k, it.pos));
                    match nearest {
                        None => h.mode = Mode::Leave,
                        Some((k, p)) => {
                            let (arrived, dx) = step(&mut h.pos, p, d);
                            moved = Some(dx);
                            if arrived {
                                self.items.remove(k);
                                h.carry = Carry::Iso;
                                h.target = None;
                                h.mode = Mode::Seek;
                            }
                        }
                    }
                }
                Mode::Install(m, t) => {
                    h.face_left = true;
                    if self.machines[m].infected() {
                        h.target = None;
                        h.mode = Mode::Seek;
                    } else {
                        let rate = if h.kind == Kind::Hopper { 1.7 } else { 1.0 };
                        let t = t + dt * boost * rate;
                        if h.kind == Kind::Hopper && t >= install * self.machines[m].os.resilience() {
                            // He keeps his CD wallet, drops your OS disk and moves on.
                            self.infect(m, MState::Linuxed);
                            let mp = self.machines[m].pos;
                            self.term_popup(mp - vec2(0.0, 50.0), "$ distro-hop --next");
                            if self.machines[m].os != OsKind::HpUx {
                                let drop = self.machines[m].stand() + vec2(gen_range(-20.0, 20.0), 14.0);
                                self.items.push(Item { pos: drop, kind: ItemKind::OsDisk(m) });
                            }
                            h.count += 1;
                            h.target = None;
                            h.mode = if h.count >= HOPS { Mode::Leave } else { Mode::Seek };
                        } else if t >= install * self.machines[m].os.resilience() {
                            self.infect(m, MState::Linuxed);
                            let p = self.machines[m].pos - vec2(0.0, 44.0);
                            self.popup(p, "Penguinitis!", TUX_ORANGE);
                            // Swap: he walks off with the original OS. Heavy iron
                            // (HP-UX/AIX) is too big to carry away.
                            h.carry = if self.machines[m].os == OsKind::HpUx { Carry::None } else { Carry::OsDisk(m) };
                            h.target = None;
                            h.mode = Mode::Leave;
                        } else {
                            h.mode = Mode::Install(m, t);
                        }
                    }
                }
                Mode::Leave => {
                    let iso_near = self
                        .items
                        .iter()
                        .any(|it| it.kind == ItemKind::Iso && it.pos.distance(h.pos) < 140.0);
                    if h.kind == Kind::Sprinter && h.carry == Carry::None && iso_near {
                        h.mode = Mode::Fetch;
                    } else {
                        let exit = exit_point(h.pos);
                        let (arrived, dx) = step(&mut h.pos, exit, d * 1.2);
                        moved = Some(dx);
                        if arrived {
                            h.gone = true;
                        }
                    }
                }
                Mode::GoBait(id) => match self.baits.iter().position(|b| b.id == id) {
                    None => h.mode = resume_mode(&h),
                    Some(bi) => {
                        let spot = self.baits[bi].pos + vec2(if h.pos.x < self.baits[bi].pos.x { -26.0 } else { 26.0 }, 8.0);
                        let (arrived, dx) = step(&mut h.pos, spot, d);
                        moved = Some(dx);
                        if arrived {
                            let b = &mut self.baits[bi];
                            b.slices = b.slices.saturating_sub(1);
                            h.mode = Mode::Stall(STALL_TIME, Stall::Eat);
                            h.say = None; // "nom" instead
                            h.face_left = h.pos.x > b.pos.x;
                        }
                    }
                },
                Mode::Stall(t, why) => {
                    let t = t - dt;
                    h.mode = if t <= 0.0 { resume_mode(&h) } else { Mode::Stall(t, why) };
                }
                Mode::Wander(to) => {
                    let (arrived, dx) = step(&mut h.pos, to, d);
                    moved = Some(dx);
                    if arrived {
                        h.mode = match h.kind {
                            // A loitering installer: time to look for a free box again.
                            Kind::Sprinter | Kind::Hopper => Mode::Seek,
                            _ => Mode::Wander(random_floor_point()),
                        };
                    }
                    match h.kind {
                        Kind::Distractor => {
                            h.timer -= dt;
                            h.timer2 -= dt;
                            if h.timer <= 0.0 {
                                // Shouts at nearby clones: speed buff.
                                h.timer = 3.0;
                                let me = h.pos;
                                for (j, o) in self.hackers.iter_mut().enumerate() {
                                    if j != i && !o.down() && o.pos.distance(me) < 170.0 {
                                        o.buff = 3.0;
                                    }
                                }
                                h.shout(SHOUTS.choose().unwrap(), 1.6);
                            }
                            if h.timer2 <= 0.0 {
                                // Drops a wall of rant text that swallows your next click there.
                                h.timer2 = 5.0;
                                let r = Rect::new(h.pos.x - 75.0, h.pos.y - 32.0, 150.0, 48.0 + RANT_HEAD);
                                self.rants.push(Rant { rect: r, t: 8.0, seed: gen_range(0, RANT_LINES.len()) });
                            }
                            if h.life > 22.0 {
                                h.mode = Mode::Leave;
                            }
                        }
                        Kind::Architect => {
                            h.timer -= dt;
                            if h.timer <= 0.0 {
                                h.timer = (4.5 - self.level as f32 * 0.15).max(2.5);
                                let p = h.pos + vec2(if h.face_left { -50.0 } else { 50.0 }, 0.0);
                                self.spawn(Kind::Sprinter, Some(p));
                            }
                        }
                        _ => {}
                    }
                }
            }
            if let Some(dx) = moved {
                h.walk += dt * 8.0;
                if dx.abs() > 0.5 {
                    h.face_left = dx < 0.0;
                }
            }
            self.hackers[i] = h;
        }
    }

    fn on_press(&mut self, m: Vec2) {
        // A flame thread is in the way: the click goes on reading it, not on
        // what's underneath. One click marks it read and it fades.
        if let Some(r) = self.rants.iter_mut().rev().find(|r| r.t > RANT_READ && r.rect.contains(m)) {
            r.t = RANT_READ;
            let p = vec2(r.rect.center().x, r.rect.y - 8.0);
            self.popup(p, "Marked as read", Color::new(0.8, 0.8, 0.8, 1.0));
            self.rants_read += 1;
            if self.rants_read >= 10 {
                self.unlock("thread");
            }
            return;
        }
        if let Some(i) = (0..self.hackers.len()).rev().find(|&i| !self.hackers[i].down() && self.hackers[i].hit(m)) {
            let mut h = self.hackers[i];
            if h.kind == Kind::Architect {
                // Three rapid clicks; each one pops a terminal warning.
                let msg = ARCH_WARN[h.clicks as usize % 3];
                h.clicks += 1;
                h.click_t = 1.2;
                let p = h.pos - vec2(0.0, 100.0 + h.clicks as f32 * 22.0);
                self.term_popup(p, format!("$ {msg}"));
                self.play(|s| &s.warn);
                if h.clicks >= 3 {
                    h.mode = Mode::Down(1.4);
                    h.shout("It was just for fun!", 1.4);
                    let pts = self.award(500 * self.level);
                    self.popup(h.pos - vec2(0.0, 60.0), format!("Architect reverted! +{pts}"), OK_GREEN);
                    self.play(|s| &s.squash);
                    self.unlock("merged");
                }
                self.hackers[i] = h;
                return;
            }
            let drop = h.pos + vec2(gen_range(-8.0, 8.0), 4.0);
            match h.carry {
                Carry::Iso => self.items.push(Item { pos: drop, kind: ItemKind::Iso }),
                Carry::OsDisk(k) => self.items.push(Item { pos: drop, kind: ItemKind::OsDisk(k) }),
                Carry::None => {}
            }
            h.carry = Carry::None;
            h.mode = Mode::Down(0.9);
            h.say = None;
            if gen_range(0, 10) < 4 {
                let words = self.pick_from(LAST_WORDS);
                h.shout(words, 0.9);
            }
            let base = match h.kind {
                Kind::Rusher => 50,
                Kind::Distractor => 40,
                _ => 25,
            };
            let pts = self.award(base * self.level);
            let pid = gen_range(100, 30000);
            self.popup(h.pos - vec2(0.0, 70.0), format!("kill -9 {pid}  +{pts}"), TERM_GREEN);
            self.play(|s| &s.squash);
            self.hackers[i] = h;
            return;
        }
        if self.elephant.as_ref().is_some_and(|e| !e.vacuumed && e.rect().contains(m)) {
            self.vacuum();
            return;
        }
        if let Some(k) = self.items.iter().rposition(|it| it.pos.distance(m) < 16.0) {
            let it = self.items.remove(k);
            self.drag = Drag::Item(it.kind);
            return;
        }
        if PURGE.contains(m) && self.purge_cd <= 0.0 {
            self.drag = Drag::Purge;
        }
        if self.level >= BAIT_LEVEL {
            if PIZZA_BOX.contains(m) && self.pizza_cd <= 0.0 {
                self.drag = Drag::Pizza;
            }
            if EULA_BOX.contains(m) && self.eula_cd <= 0.0 {
                self.drag = Drag::Eula;
            }
        }
    }

    /// The elephant turns up a third of the way into some waves, strolls
    /// across and leaves. He never holds a level open.
    fn update_elephant(&mut self, dt: f32) {
        if self.elephant_due && self.elephant.is_none() && self.spawned * 3 >= self.wave_total {
            self.elephant_due = false;
            self.elephant = Some(Elephant::enter());
        }
        if let Some(e) = &mut self.elephant {
            let speed = ELEPHANT_SPEED * if e.vacuumed { 2.2 } else { 1.0 };
            e.pos.x += e.dir * speed * dt;
            e.age += dt;
            if e.gone() {
                self.elephant = None;
            }
        }
    }

    /// VACUUM FULL: every ISO on the floor is a dead tuple, and goes.
    fn vacuum(&mut self) {
        let n = self.items.iter().filter(|it| it.kind == ItemKind::Iso).count() as u32;
        self.items.retain(|it| it.kind != ItemKind::Iso);
        self.recycled += n;
        let pts = self.award(if n > 0 { RECYCLE * self.level * n } else { 50 * self.level });
        let Some(e) = self.elephant.as_mut() else { return };
        e.vacuumed = true;
        let p = e.pos;
        self.term_popup(p - vec2(0.0, 84.0), format!("VACUUM FULL: {n} dead tuples"));
        self.popup(p - vec2(0.0, 62.0), format!("+{pts}"), TERM_GREEN);
        self.vacuumed_n = n;
        self.vacuum_t = VACUUM_TICKER;
        self.unlock("vacuum");
        self.play_at(|s| &s.trumpet, TRUMPET_VOLUME);
    }

    /// A propaganda line for a hacker of `kind`, avoiding the last few said,
    /// so the same slogan doesn't come round twice in a row.
    fn pick_line(&mut self, kind: Kind) -> Option<&'static str> {
        let lines = say_lines(kind);
        if lines.is_empty() {
            return None;
        }
        // The holidays: one line in three is seasonal.
        if crate::season::festive() && gen_range(0, 3) == 0 {
            return Some(self.pick_from(SAY_HOLIDAY));
        }
        Some(self.pick_from(lines))
    }

    /// A line from `lines` that isn't among the last few said (slogans and
    /// last words alike), falling back to any line if all are recent.
    fn pick_from(&mut self, lines: &[&'static str]) -> &'static str {
        let fresh: Vec<&'static str> = lines.iter().copied().filter(|l| !self.recent_says.contains(l)).collect();
        let line = *fresh.choose().or_else(|| lines.choose()).expect("lines to pick from");
        self.recent_says.push(line);
        if self.recent_says.len() > RECENT_SAYS {
            self.recent_says.remove(0);
        }
        line
    }

    /// A key typed on the menu. `psql` brings the elephant into the parade.
    pub(crate) fn menu_key(&mut self, c: char) {
        self.menu_typed.push(c.to_ascii_lowercase());
        if self.menu_typed.len() > 8 {
            self.menu_typed.remove(0);
        }
        if !self.psql && self.menu_typed.ends_with("psql") {
            self.psql = true;
            self.play_at(|s| &s.trumpet, TRUMPET_MENU_VOLUME);
        }
    }

    /// Free pizza pulls hackers in; walking into a EULA stops them cold.
    fn bait_check(&mut self, h: &mut Hacker) {
        if h.kind == Kind::Architect || matches!(h.mode, Mode::Down(_) | Mode::Stall(..) | Mode::GoBait(_)) {
            return;
        }
        for b in &self.baits {
            if b.id == h.last_bait {
                continue;
            }
            match b.kind {
                BaitKind::Eula if h.pos.distance(b.pos) < EULA_RADIUS => {
                    h.last_bait = b.id;
                    h.mode = Mode::Stall(STALL_TIME, Stall::Read);
                    h.say = None; // curses instead
                    // Bump back to the edge of the document so its EULA label stays readable.
                    let away = (h.pos - b.pos).normalize_or_zero();
                    let away = if away == Vec2::ZERO { vec2(1.0, 0.0) } else { away };
                    h.pos = b.pos + away * EULA_RADIUS;
                    h.face_left = away.x > 0.0;
                    let rant = *EULA_RANTS.choose().unwrap();
                    let p = h.pos - vec2(0.0, 74.0);
                    self.popups.push(Popup { pos: p, text: rant.into(), t: 0.0, color: Color::new(1.0, 0.9, 0.4, 1.0), term: false });
                    return;
                }
                BaitKind::Pizza if b.slices > 0 && h.pos.distance(b.pos) < PIZZA_LURE => {
                    h.last_bait = b.id;
                    h.mode = Mode::GoBait(b.id);
                    return;
                }
                _ => {}
            }
        }
    }

    pub(crate) fn machine_at(&self, p: Vec2) -> Option<usize> {
        (0..self.machines.len()).find(|&k| {
            let r = self.machines[k].rect();
            Rect::new(r.x - 6.0, r.y - 6.0, r.w + 12.0, r.h + 12.0).contains(p)
        })
    }

    fn on_drop(&mut self, d: Drag, p: Vec2) {
        match d {
            Drag::None => {}
            Drag::Pizza | Drag::Eula => {
                if p.y > HUD_H + 20.0 && p.y < TRAY_Y - 10.0 {
                    self.bait_id += 1;
                    let (kind, left, slices) = if d == Drag::Pizza {
                        self.pizza_cd = BAIT_COOLDOWN;
                        (BaitKind::Pizza, 15.0, PIZZA_SLICES)
                    } else {
                        self.eula_cd = BAIT_COOLDOWN;
                        (BaitKind::Eula, 10.0, 1)
                    };
                    self.baits.push(Bait { id: self.bait_id, kind, pos: p, left, slices });
                    self.play(|s| &s.bell);
                }
            }
            Drag::Purge => {
                if let Some(k) = self.machine_at(p).filter(|&k| self.machines[k].infected()) {
                    self.purge_cd = PURGE_COOLDOWN;
                    if self.machines[k].os == OsKind::HpUx && self.machines[k].purge_hits == 0 {
                        self.machines[k].purge_hits = 1;
                        let pos = self.machines[k].pos - vec2(0.0, 44.0);
                        self.popup(pos, "heavy iron: purge again (1/2)", Color::new(0.7, 0.8, 1.0, 1.0));
                        self.play(|s| &s.bell);
                    } else {
                        self.rescue(k, 50);
                    }
                }
            }
            Drag::Item(kind) => {
                if BUCKET.contains(p) {
                    let at = vec2(BUCKET.center().x, BUCKET.y - 6.0);
                    match kind {
                        ItemKind::Iso => {
                            // Recycling pays with the level, more for a quick run of discs.
                            self.recycle_streak = if self.recycle_t > 0.0 { (self.recycle_streak + 1).min(STREAK_MAX) } else { 1 };
                            self.recycle_t = STREAK_TIME;
                            self.recycled += 1;
                            let pts = self.award(RECYCLE * self.level * self.recycle_streak);
                            if self.recycle_streak >= STREAK_MAX {
                                self.unlock("webscale");
                            }
                            let text = match self.recycle_streak {
                                1 => format!("> /dev/null  recycled +{pts}"),
                                n => format!("> /dev/null  recycled x{n} +{pts}"),
                            };
                            self.popup(at, text, TERM_GREEN);
                        }
                        ItemKind::OsDisk(_) => self.popup(at, "oops: that was the original!", ALERT),
                    }
                    self.play(|s| &s.bell);
                    return;
                }
                if let ItemKind::OsDisk(k) = kind {
                    if self.machine_at(p) == Some(k) {
                        match self.machines[k].state {
                            MState::Linuxed => {
                                self.rescue(k, 100);
                                return;
                            }
                            MState::Tainted => {
                                let pos = self.machines[k].pos - vec2(0.0, 44.0);
                                self.popup(pos, "tainted: re-image with Purge", ALERT);
                            }
                            MState::Clean => {}
                        }
                    }
                }
                let pos = vec2(p.x.clamp(20.0, W - 20.0), p.y.clamp(HUD_H + 20.0, TRAY_Y - 14.0));
                self.items.push(Item { pos, kind });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        let mut g = Game::new(None);
        g.start_game();
        g
    }

    fn idx(g: &Game, os: OsKind) -> usize {
        g.machines.iter().position(|m| m.os == os).expect("machine of that OS")
    }

    fn press(g: &mut Game, p: Vec2) {
        g.cursor = p;
        g.on_press(p);
    }

    #[test]
    fn pizza_lures_hackers_and_they_stop_to_eat() {
        let mut g = game();
        g.level = BAIT_LEVEL;
        g.hackers.clear();
        g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
        g.on_drop(Drag::Pizza, vec2(420.0, 300.0));
        assert_eq!(g.baits.len(), 1);
        assert!(g.pizza_cd > 0.0);
        let mut ate = false;
        for _ in 0..300 {
            g.update_hackers(0.02);
            if matches!(g.hackers[0].mode, Mode::Stall(_, Stall::Eat)) {
                ate = true;
                break;
            }
        }
        assert!(ate);
        assert_eq!(g.baits[0].slices, PIZZA_SLICES - 1);
        // After eating he goes back to work and is not lured again by the same pizza.
        for _ in 0..200 {
            g.update_hackers(0.02);
        }
        assert!(!matches!(g.hackers[0].mode, Mode::Stall(..) | Mode::GoBait(_)));
    }

    #[test]
    fn eula_freezes_a_hacker_who_walks_into_it() {
        let mut g = game();
        g.level = BAIT_LEVEL;
        g.hackers.clear();
        g.spawn(Kind::Rusher, Some(vec2(300.0, 300.0)));
        g.on_drop(Drag::Eula, vec2(310.0, 300.0));
        g.update_hackers(0.02);
        assert!(matches!(g.hackers[0].mode, Mode::Stall(_, Stall::Read)));
        assert!(g.popups.iter().any(|p| EULA_RANTS.contains(&p.text.as_str())));
    }

    #[test]
    fn bait_is_locked_before_level_3_and_has_a_cooldown() {
        let mut g = game();
        g.on_press(PIZZA_BOX.center());
        assert_eq!(g.drag, Drag::None);
        g.level = BAIT_LEVEL;
        g.on_press(PIZZA_BOX.center());
        assert_eq!(g.drag, Drag::Pizza);
        g.drag = Drag::None;
        g.on_drop(Drag::Pizza, vec2(400.0, 300.0));
        g.on_press(PIZZA_BOX.center());
        assert_eq!(g.drag, Drag::None, "cooldown");
        g.on_press(EULA_BOX.center());
        assert_eq!(g.drag, Drag::Eula, "separate cooldown");
    }

    #[test]
    fn trivia_lines_are_short_enough() {
        for (q, a) in TRIVIA {
            assert!(q.len() <= 56, "{q}");
            assert!(!a.is_empty() && a.len() <= 2);
            for l in a.iter() {
                assert!(l.len() <= 56, "{l}");
            }
        }
    }

    #[test]
    fn minix_starts_in_the_centre() {
        for _ in 0..20 {
            let g = game();
            let m = &g.machines[idx(&g, OsKind::Minix)];
            assert!(m.pos.x > W * 0.3 && m.pos.x < W * 0.7, "x {}", m.pos.x);
        }
    }

    #[test]
    fn squashing_a_sprinter_drops_the_iso_and_bucket_takes_it() {
        let mut g = game();
        g.hackers.clear();
        g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
        press(&mut g, vec2(300.0, 270.0));
        assert!(g.hackers[0].down());
        assert_eq!(g.items.len(), 1);
        assert!(g.score > 0);
        let before = g.score;
        let iso = g.items[0].pos;
        press(&mut g, iso);
        assert_eq!(g.drag, Drag::Item(ItemKind::Iso));
        g.on_drop(Drag::Item(ItemKind::Iso), BUCKET.center());
        assert!(g.items.is_empty());
        assert!(g.score > before);
    }

    #[test]
    fn another_clone_picks_up_a_dropped_iso() {
        let mut g = game();
        g.hackers.clear();
        g.items.push(Item { pos: vec2(400.0, 300.0), kind: ItemKind::Iso });
        g.spawn(Kind::Sprinter, Some(vec2(380.0, 300.0)));
        g.hackers[0].carry = Carry::None;
        for _ in 0..200 {
            g.update_hackers(0.02);
        }
        assert!(g.items.is_empty());
    }

    #[test]
    fn sprinter_converts_and_walks_off_with_the_original_disk() {
        let mut g = game();
        g.hackers.clear();
        let k = idx(&g, OsKind::Solaris);
        let stand = g.machines[k].stand();
        g.spawn(Kind::Sprinter, Some(stand));
        g.hackers[0].target = Some(k);
        for _ in 0..400 {
            g.update_hackers(0.02);
        }
        assert_eq!(g.machines[k].state, MState::Linuxed);
        let h = g.hackers.iter().find(|h| !h.gone).copied();
        if let Some(h) = h {
            assert_eq!(h.carry, Carry::OsDisk(k));
        }
    }

    #[test]
    fn freebsd_takes_twice_as_long() {
        let mut g = game();
        g.hackers.clear();
        let k = idx(&g, OsKind::FreeBsd);
        g.spawn(Kind::Sprinter, Some(g.machines[k].stand()));
        g.hackers[0].target = Some(k);
        g.hackers[0].mode = Mode::Install(k, 0.0);
        let t = g.install_time();
        let mut el = 0.0;
        while el < t * 1.5 {
            g.update_hackers(0.02);
            el += 0.02;
        }
        assert_eq!(g.machines[k].state, MState::Clean, "still clean at 1.5x");
        while el < t * 2.2 {
            g.update_hackers(0.02);
            el += 0.02;
        }
        assert_eq!(g.machines[k].state, MState::Linuxed);
    }

    #[test]
    fn original_disk_restores_but_not_a_tainted_kernel() {
        let mut g = game();
        let k = idx(&g, OsKind::FreeBsd);
        g.infect(k, MState::Linuxed);
        g.on_drop(Drag::Item(ItemKind::OsDisk(k)), g.machines[k].pos);
        assert_eq!(g.machines[k].state, MState::Clean);

        g.infect(k, MState::Tainted);
        g.on_drop(Drag::Item(ItemKind::OsDisk(k)), g.machines[k].pos);
        assert_eq!(g.machines[k].state, MState::Tainted);
        assert_eq!(g.items.len(), 1, "disk stays on the floor");
        g.on_drop(Drag::Purge, g.machines[k].pos);
        assert_eq!(g.machines[k].state, MState::Clean);
        assert!(g.items.is_empty(), "its disk is cleared once restored");
    }

    #[test]
    fn heavy_iron_needs_two_purges_and_keeps_its_disk() {
        let mut g = game();
        g.hackers.clear();
        let k = idx(&g, OsKind::HpUx);
        g.spawn(Kind::Sprinter, Some(g.machines[k].stand()));
        g.hackers[0].mode = Mode::Install(k, 0.0);
        for _ in 0..300 {
            g.update_hackers(0.02);
        }
        assert_eq!(g.machines[k].state, MState::Linuxed);
        assert!(g.hackers.iter().all(|h| h.carry == Carry::None));
        g.on_drop(Drag::Purge, g.machines[k].pos);
        assert_eq!(g.machines[k].state, MState::Linuxed);
        g.purge_cd = 0.0;
        g.on_drop(Drag::Purge, g.machines[k].pos);
        assert_eq!(g.machines[k].state, MState::Clean);
    }

    #[test]
    fn rusher_taints_on_contact_and_prefers_solaris() {
        let mut g = game();
        g.hackers.clear();
        g.spawn(Kind::Rusher, Some(vec2(10.0, 300.0)));
        let sol: Vec<usize> = (0..g.machines.len()).filter(|&i| g.machines[i].os == OsKind::Solaris).collect();
        let mut first = None;
        for _ in 0..1000 {
            g.update_hackers(0.02);
            if first.is_none() {
                first = (0..g.machines.len()).find(|&i| g.machines[i].state == MState::Tainted);
            }
        }
        let f = first.expect("rusher tainted something");
        assert!(sol.contains(&f), "first victim is Solaris");
        assert_eq!(g.machines.iter().filter(|m| m.state == MState::Tainted).count(), 2);
    }

    #[test]
    fn solaris_multiplier() {
        let mut g = game();
        let n = g.machines.iter().filter(|m| m.os == OsKind::Solaris).count() as f32;
        assert_eq!(g.multiplier(), 1.0 + 0.5 * n);
        let k = idx(&g, OsKind::Solaris);
        g.infect(k, MState::Tainted);
        assert_eq!(g.multiplier(), 1.0 + 0.5 * (n - 1.0));
    }

    #[test]
    fn losing_minix_speeds_up_the_wave() {
        let mut g = game();
        assert_eq!(g.speed_mult, 1.0);
        g.infect(idx(&g, OsKind::Minix), MState::Linuxed);
        assert!(g.speed_mult > 1.0);
    }

    #[test]
    fn penguinitis_spreads_over_the_coax() {
        let mut g = game();
        let e = &g.edges[0];
        let (a, b) = (e.a, e.b);
        g.infect(a, MState::Linuxed);
        let t = g.spread_time() * g.machines[b].os.resilience();
        let mut el = 0.0;
        while el < t + 0.1 {
            g.update_network(0.05);
            el += 0.05;
        }
        assert!(g.machines[b].infected());
    }

    #[test]
    fn architect_needs_three_rapid_clicks() {
        let mut g = game();
        g.hackers.clear();
        g.spawn(Kind::Architect, Some(vec2(400.0, 400.0)));
        // No clones popping up next to him to catch a click.
        g.hackers[0].timer = 1e9;
        let p = vec2(400.0, 360.0);
        press(&mut g, p);
        press(&mut g, p);
        assert!(!g.hackers[0].down());
        // Too slow: the count resets.
        for _ in 0..80 {
            g.update_hackers(0.02);
        }
        let p = g.hackers[0].pos - vec2(0.0, 40.0);
        press(&mut g, p);
        assert!(!g.hackers[0].down());
        press(&mut g, p);
        press(&mut g, p);
        assert!(g.hackers[0].down());
        assert!(g.popups.iter().any(|p| p.text.contains("Merged anyway")));
        assert_eq!(g.scores.achievements, ["merged"]);
        assert!(g.ach_new && g.ach_banner.is_some());
    }

    #[test]
    fn the_screen_keyboard_types_and_saves_and_sharing_reports_back() {
        let mut g = game();
        g.entry = Some(String::new());
        assert!(!g.on_ui(ui::Event::Focus(true)));
        assert!(g.kb_focus);
        assert!(!g.on_ui(ui::Event::Typed { text: "dmr <script>!".into(), enter: false }));
        assert_eq!(g.entry.as_deref(), Some("dmr script"));
        assert!(g.on_ui(ui::Event::Typed { text: "dennis".into(), enter: true }));
        assert_eq!(g.entry.as_deref(), Some("dennis"));
        // Not typing: a stray event changes nothing.
        g.entry = None;
        assert!(!g.on_ui(ui::Event::Typed { text: "x".into(), enter: true }));

        g.score = 4200;
        g.level = 3;
        assert_eq!(g.share_text(), "Linux took my whole lab in xLinus: 4200 points on level 3. Your turn:");
        g.world_rank = Some(1);
        assert!(g.share_text().contains(", #2 on the world top ten."));
        g.on_ui(ui::Event::Shared("copied".into()));
        assert_eq!(g.share_note.map(|n| n.0), Some("Copied!"));
    }

    #[test]
    fn achievements_come_once_and_the_banner_goes() {
        let mut g = game();
        g.unlock("uptime");
        g.unlock("uptime");
        g.unlock("no such thing");
        assert_eq!(g.scores.achievements, ["uptime"]);
        for _ in 0..200 {
            g.tick_banner(0.02);
        }
        assert!(g.ach_banner.is_none());
    }

    #[test]
    fn a_clean_level_is_99999_uptime() {
        let mut g = game();
        g.spawn_t = 1e9;
        g.spawned = g.wave_total;
        g.haiku_due = false;
        g.hackers.clear();
        for _ in 0..200 {
            g.update_play(0.02, vec2(0.0, 0.0), false, false);
        }
        assert!(matches!(g.screen, Screen::LevelDone(_)));
        assert!(g.scores.achievements.iter().any(|a| a == "uptime"));
    }

    #[test]
    fn architect_spawns_clones() {
        let mut g = game();
        g.hackers.clear();
        g.spawn(Kind::Architect, Some(vec2(400.0, 400.0)));
        for _ in 0..300 {
            g.update_hackers(0.02);
        }
        assert!(g.hackers.iter().any(|h| h.kind == Kind::Sprinter));
    }

    #[test]
    fn distractor_buffs_clones_and_rant_swallows_a_click() {
        let mut g = game();
        g.hackers.clear();
        g.spawn(Kind::Distractor, Some(vec2(400.0, 300.0)));
        g.spawn(Kind::Sprinter, Some(vec2(450.0, 300.0)));
        let mut shouted = false;
        for _ in 0..300 {
            g.update_hackers(0.02);
            shouted |= g.hackers.iter().any(|h| h.kind == Kind::Distractor && h.speech().is_some_and(|(s, _)| SHOUTS.contains(&s)));
        }
        assert!(!g.rants.is_empty());
        assert!(shouted, "he shouts in a speech bubble");
        // A hacker under a rant is safe from the first click: it reads the rant.
        g.rants.truncate(1);
        let r = g.rants[0].rect;
        g.hackers.retain(|h| h.kind == Kind::Sprinter);
        g.hackers[0].pos = r.center() + vec2(0.0, 20.0);
        g.hackers[0].mode = Mode::Wander(r.center());
        let aim = r.center() + vec2(0.0, 6.0);
        assert!(g.hackers[0].hit(aim));
        press(&mut g, aim);
        assert!(!g.hackers[0].down(), "the rant took the click");
        assert!(g.popups.iter().any(|p| p.text == "Marked as read"));
        press(&mut g, aim);
        assert!(g.hackers[0].down(), "a read rant lets clicks through");
    }

    #[test]
    fn the_first_distractor_of_a_game_is_announced_once() {
        let mut g = at_level(3);
        g.wave_total = 400;
        let mut notices = 0;
        for _ in 0..(60 * 120) {
            g.popups.clear();
            g.update_play(1.0 / 60.0, vec2(-100.0, -100.0), false, false);
            notices += g.popups.iter().filter(|p| p.text.contains("Mailing List Distractor")).count();
            g.machines.iter_mut().for_each(|m| m.os = OsKind::Minix); // keep the lab alive
        }
        assert!(g.distractor_met);
        assert_eq!(notices, 1);
    }

    #[test]
    fn recycling_pays_with_the_level_and_the_streak() {
        let mut g = at_level(6);
        g.machines.iter_mut().for_each(|m| m.os = OsKind::Minix); // multiplier 1
        let bin = |g: &mut Game| {
            let before = g.score;
            g.on_drop(Drag::Item(ItemKind::Iso), BUCKET.center());
            g.score - before
        };
        assert_eq!(bin(&mut g), 60);
        assert_eq!(bin(&mut g), 120, "a quick second disc doubles");
        for _ in 0..5 {
            bin(&mut g);
        }
        assert_eq!(bin(&mut g), 60 * STREAK_MAX, "the streak is capped");
        g.recycle_t = 0.0;
        assert_eq!(bin(&mut g), 60, "a pause resets the streak");
        assert_eq!(g.recycled, 9);
    }

    #[test]
    fn a_clean_floor_pays_a_recycling_bonus() {
        for (left, paid) in [(0, true), (1, false)] {
            let mut g = at_level(4);
            g.machines.iter_mut().for_each(|m| m.os = OsKind::Minix);
            g.hackers.clear();
            g.spawned = g.wave_total;
            g.architect_due = false;
            g.haiku_due = false; // random from level 2: a Haiku box would hold the level open
            g.on_drop(Drag::Item(ItemKind::Iso), BUCKET.center());
            for k in 0..left {
                g.items.push(Item { pos: vec2(300.0 + k as f32 * 20.0, 300.0), kind: ItemKind::Iso });
            }
            for _ in 0..100 {
                g.update_play(0.01, vec2(0.0, 0.0), false, false);
            }
            assert!(matches!(g.screen, Screen::LevelDone(_)));
            assert_eq!(g.iso_left, left);
            assert_eq!(g.recycle_bonus > 0, paid, "left {left}");
            if paid {
                assert_eq!(g.recycle_bonus, 400);
            }
        }
    }

    #[test]
    fn a_click_just_behind_a_fast_hacker_still_counts() {
        let mut g = at_level(8);
        g.spawn_t = 1e9;
        g.spawn(Kind::Rusher, Some(vec2(300.0, 300.0)));
        let h = &mut g.hackers[0];
        let half = (HACKER_W * PX + 10.0) / 2.0;
        let behind = h.pos - vec2(half + 15.0, 10.0);
        assert!(!h.hit(behind), "standing still: outside his box");
        h.trail = h.pos - vec2(40.0, 0.0); // he just ran in from the left
        assert!(h.hit(behind), "running: the stretch he just covered counts");
        assert!(!h.hit(h.pos - vec2(half + 60.0, 10.0)), "but not further back");
        h.trail = h.pos - vec2(400.0, 0.0); // a hop, not a run
        assert!(!h.hit(behind));
    }

    #[test]
    fn waves_get_a_breather_after_a_beowulf_cluster() {
        assert!(at_level(20).spawn_gap() >= 0.9, "arrivals never pile up faster than this");
        let mut g = at_level(BEOWULF_LEVEL);
        let mut seen = false;
        for _ in 0..400 {
            g.hackers.clear();
            g.spawned = 0;
            g.spawn_t = 0.0;
            g.slashdot = 0.0;
            g.update_play(0.001, vec2(0.0, 0.0), false, false);
            if g.spawned == 4 {
                assert!(g.spawn_t >= g.spawn_gap() * 0.7 * CLUSTER_BREATHER - 0.01);
                seen = true;
                break;
            }
        }
        assert!(seen, "a cluster turned up");
    }

    #[test]
    fn the_last_hacker_finishes_falling_before_the_level_closes() {
        let mut g = at_level(1);
        g.hackers.clear();
        g.spawned = g.wave_total;
        g.haiku_due = false;
        g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
        press(&mut g, vec2(300.0, 280.0));
        assert!(g.hackers[0].down());
        let mut closed_at = None;
        for k in 1..=300 {
            g.update_play(0.01, vec2(0.0, 0.0), false, false);
            if matches!(g.screen, Screen::LevelDone(_)) {
                closed_at = Some(k as f32 * 0.01);
                break;
            }
            assert!(g.hackers.iter().all(|h| !h.gone), "nobody vanishes mid-fall");
        }
        let at = closed_at.expect("the level closes");
        assert!(at >= 0.9 + END_BEAT - 0.02, "closed at {at}s, before he finished falling");
        assert!(g.hackers.is_empty(), "no half-drawn hacker left under the overlay");
    }

    #[test]
    fn a_hacker_with_nothing_free_waits_instead_of_leaving() {
        let mut g = at_level(1);
        g.spawn_t = 1e9;
        g.hackers.clear();
        // One clean box, already being installed on by someone else.
        for m in 1..g.machines.len() {
            g.machines[m].state = MState::Linuxed;
        }
        let stand = g.machines[0].stand();
        g.spawn(Kind::Sprinter, Some(stand));
        g.hackers[0].mode = Mode::Install(0, 0.0);
        g.spawn(Kind::Sprinter, Some(vec2(400.0, 300.0)));
        g.hackers[1].mode = Mode::Seek;
        g.update_hackers(0.01);
        assert!(matches!(g.hackers[1].mode, Mode::Wander(_)), "he loiters: {:?}", g.hackers[1].mode);
        assert_eq!(g.hackers[1].carry, Carry::Iso);
        // Once the box is gone too, there is nothing left to wait for.
        g.machines[0].state = MState::Linuxed;
        g.hackers[1].mode = Mode::Seek;
        g.update_hackers(0.01);
        assert!(matches!(g.hackers[1].mode, Mode::Leave));
    }

    #[test]
    fn not_every_hacker_wears_glasses() {
        let n = 2000;
        let specs = (0..n).filter(|_| Look::random().glasses).count() as f32 / n as f32;
        assert!((0.3..0.5).contains(&specs), "{specs} in glasses");
        let parade = menu_parade();
        assert_eq!(parade.iter().filter(|l| l.glasses).count(), 3);
        assert_eq!(parade.len(), 7);
    }

    #[test]
    fn haiku_grants_compile_freeze() {
        let mut g = game();
        g.level = 3;
        g.spawn_haiku();
        let k = idx(&g, OsKind::Haiku);
        g.hackers.clear();
        g.wave_total = 100; // keep the level going
        g.spawn_t = 1e9; // and nobody else walks in
        for _ in 0..(13.0 / 0.05) as usize {
            g.update_play(0.05, vec2(0.0, 0.0), false, false);
        }
        assert!(g.machines[k].be_done);
        assert!(g.freeze > 0.0);
    }

    #[test]
    fn game_over_when_whole_lab_flips() {
        let mut g = game();
        for k in 0..g.machines.len() {
            g.infect(k, MState::Linuxed);
        }
        g.update_play(0.01, vec2(0.0, 0.0), false, false);
        assert!(matches!(g.screen, Screen::GameOver(_)));
    }

    #[test]
    fn a_top_ten_score_asks_for_a_handle() {
        let mut g = game();
        g.score = 50_000;
        g.scores.last_name = "ken".into();
        for k in 0..g.machines.len() {
            g.infect(k, MState::Linuxed);
        }
        g.update_play(0.01, vec2(0.0, 0.0), false, false);
        assert_eq!(g.entry.as_deref(), Some("ken"));

        let mut g = game();
        g.score = 10;
        for k in 0..g.machines.len() {
            g.infect(k, MState::Linuxed);
        }
        g.update_play(0.01, vec2(0.0, 0.0), false, false);
        assert_eq!(g.entry, None);
    }

    #[test]
    fn a_world_top_ten_score_asks_for_a_handle_and_is_sent() {
        let lose = |g: &mut Game| {
            for k in 0..g.machines.len() {
                g.infect(k, MState::Linuxed);
            }
            g.update_play(0.01, vec2(0.0, 0.0), false, false);
        };
        // Too low for the lab's board, but the world board has room.
        let mut g = game();
        g.score = 10;
        g.world = scores::Table::parse("xlinus-scores 1\nken\t500\t2\n");
        lose(&mut g);
        assert!(g.entry.is_some());
        g.entry = Some("  dmr ".into());
        assert_eq!(g.save_entry(), Some(("dmr".to_string(), 10, 1)));
        assert_eq!(g.rank, None);
        assert_eq!(g.scores.last_name, "dmr");
        assert!(g.world_wait && g.board_world);
        let reply = net::parse("placed\t1\tdmr\tshown\nxlinus-scores 1\nken\t500\t2\ndmr\t10\t1\n").unwrap();
        g.on_net(reply);
        assert_eq!((g.world_rank, g.world_note, g.world_wait), (Some(1), None, false));

        // Kept local: nothing is sent.
        let mut g = game();
        g.score = 10;
        g.world = scores::Table::parse("xlinus-scores 1\n");
        g.public = false;
        lose(&mut g);
        assert_eq!(g.entry, None);

        // A refusal keeps the lab's board on screen.
        let mut g = game();
        g.score = 50_000;
        g.world = scores::Table::parse("xlinus-scores 1\n");
        lose(&mut g);
        assert!(g.save_entry().is_some());
        g.on_net(net::Reply::Refused("rate".into()));
        assert!(!g.board_world && g.world_note.is_some());
    }

    #[test]
    fn honest_games_pass_the_world_boards_limits() {
        // The server's pacing numbers are the game's own.
        let mut g = game();
        for level in 1..=30 {
            g.level = level;
            assert_eq!(g.spawn_gap(), limits::spawn_gap(level));
        }
        // A generous best case fits under each level's cap: every penguinista
        // squashed at the top rate with 20 extra spawns, a x3 multiplier, all 17
        // machines clean, a clean floor, every disc recycled on a full streak,
        // a compile freeze and the Architect.
        for level in 1..=20u32 {
            let (l, mult) = (level as f32, 3.0);
            let kills = (limits::wave_total(level) + 20) as f32 * 50.0 * l;
            let bonus = 17.0 * 50.0 * l + CLEAN_FLOOR * l;
            let recycling = limits::wave_total(level) as f32 * (RECYCLE * level * STREAK_MAX) as f32;
            let extras = 300.0 + 500.0 * l;
            let best = (kills + bonus + recycling + extras) * mult;
            assert!((best as u64) <= limits::level_cap(level), "level {level}: {best}");
        }
    }

    #[test]
    fn clicking_the_elephant_vacuums_the_floor() {
        let mut g = at_level(ELEPHANT_LEVEL);
        g.spawn_t = 1e9;
        for k in 0..3 {
            g.items.push(Item { pos: vec2(100.0 + k as f32 * 40.0, 420.0), kind: ItemKind::Iso });
        }
        g.items.push(Item { pos: vec2(300.0, 420.0), kind: ItemKind::OsDisk(0) });
        g.elephant = Some(Elephant { pos: vec2(500.0, 350.0), dir: 1.0, vacuumed: false, age: 0.0 });
        let before = g.score;
        let mult = g.multiplier();
        press(&mut g, vec2(500.0, 330.0));
        assert!(g.items.iter().all(|it| it.kind != ItemKind::Iso), "ISOs are dead tuples");
        assert_eq!(g.items.len(), 1, "an OS disk is not");
        assert_eq!(g.recycled, 3);
        assert_eq!(g.score - before, ((RECYCLE * ELEPHANT_LEVEL * 3) as f32 * mult).round() as u32);
        assert!(g.elephant.as_ref().unwrap().vacuumed);
        assert!(g.vacuum_t > 0.0 && g.vacuumed_n == 3, "the news strip runs");
        let after = g.score;
        press(&mut g, vec2(500.0, 330.0));
        assert_eq!(g.score, after, "once per visit");
    }

    #[test]
    fn a_hacker_in_front_of_the_elephant_takes_the_click() {
        let mut g = at_level(ELEPHANT_LEVEL);
        g.spawn_t = 1e9;
        g.elephant = Some(Elephant { pos: vec2(500.0, 350.0), dir: 1.0, vacuumed: false, age: 0.0 });
        g.spawn(Kind::Sprinter, Some(vec2(500.0, 352.0)));
        press(&mut g, vec2(500.0, 330.0));
        assert!(g.hackers[0].down());
        assert!(!g.elephant.as_ref().unwrap().vacuumed);
    }

    #[test]
    fn the_elephant_visits_some_levels_and_wanders_off() {
        let visits = (0..600).filter(|_| at_level(ELEPHANT_LEVEL).elephant_due).count();
        assert!((120..280).contains(&visits), "{visits} of 600");
        assert!(!at_level(ELEPHANT_LEVEL - 1).elephant_due);
        let mut g = at_level(ELEPHANT_LEVEL);
        g.elephant = Some(Elephant::enter());
        for _ in 0..3000 {
            g.update_elephant(0.01);
        }
        assert!(g.elephant.is_none(), "he leaves on his own");
    }

    #[test]
    fn sprinters_dont_repeat_a_recent_line() {
        let mut g = game();
        let said: Vec<&str> = (0..300).map(|_| g.pick_line(Kind::Sprinter).unwrap()).collect();
        for w in said.windows(RECENT_SAYS + 1) {
            let last = w[RECENT_SAYS];
            assert!(!w[..RECENT_SAYS].contains(&last), "{last} again within {RECENT_SAYS}");
        }
        assert!(said.contains(&"PostgreSQL runs best on Linux!"), "still said sometimes");
        assert!(g.pick_line(Kind::Distractor).is_none());
    }

    #[test]
    fn countdown_counts_those_still_to_come() {
        let mut g = at_level(3);
        g.spawn_t = 1e9;
        g.architect_due = false;
        g.spawned = g.wave_total - 2;
        g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
        assert_eq!(g.countdown(), Some(3), "two to come plus one standing");
        assert!(g.last_hacker().is_none());
        g.spawned = g.wave_total - 6;
        assert_eq!(g.countdown(), None, "seven left is too many");
    }

    #[test]
    fn a_quick_player_sees_the_whole_countdown() {
        // Squash every hacker the moment he arrives: the strip must still
        // count 5, 4, 3, 2, 1, not jump straight to the last one.
        let mut g = at_level(4);
        g.haiku_due = false;
        let mut seen = vec![];
        for _ in 0..(60 * 300) {
            g.update_play(1.0 / 60.0, vec2(-100.0, -100.0), false, false);
            if !matches!(g.screen, Screen::Play) {
                break;
            }
            if let Some(h) = g.hackers.iter().find(|h| !h.down() && h.on_screen()).copied() {
                g.on_press(h.pos - vec2(0.0, 20.0));
            }
            if let Some(n) = g.countdown() {
                if seen.last() != Some(&n) {
                    seen.push(n);
                }
            }
        }
        assert!(matches!(g.screen, Screen::LevelDone(_)), "the level ends");
        assert_eq!(seen, vec![5, 4, 3, 2, 1]);
    }

    #[test]
    fn the_last_hacker_is_found_and_pinged_once() {
        let mut g = at_level(3);
        g.spawn_t = 1e9;
        g.spawned = g.wave_total;
        g.architect_due = false;
        g.spawn(Kind::Sprinter, Some(vec2(200.0, 300.0)));
        g.spawn(Kind::Sprinter, Some(vec2(400.0, 300.0)));
        g.update_countdown();
        assert_eq!(g.count_shown, 2);
        assert!(g.last_hacker().is_none());
        press(&mut g, vec2(200.0, 280.0));
        g.update_countdown();
        assert_eq!(g.count_shown, 1);
        assert!(g.count_pop > 0.0, "the number pops");
        assert!(g.last_pinged);
        let last = g.last_hacker().expect("one left");
        assert_eq!(last.pos.x, 400.0);
    }

    #[test]
    fn slashdot_label_counts_only_its_last_seconds() {
        let mut g = at_level(7);
        g.slashdot = SLASHDOT_TIME;
        assert_eq!(g.slashdot_count(), None);
        g.slashdot = 2.4;
        assert_eq!(g.slashdot_count(), Some(3));
        g.slashdot = 0.3;
        assert_eq!(g.slashdot_count(), Some(1));
        g.slashdot = 0.0;
        assert_eq!(g.slashdot_count(), None);
    }

    #[test]
    fn last_words_dont_repeat_a_recent_line() {
        let mut g = game();
        let said: Vec<&str> = (0..300).map(|_| g.pick_from(LAST_WORDS)).collect();
        for w in said.windows(RECENT_SAYS + 1) {
            assert!(!w[..RECENT_SAYS].contains(&w[RECENT_SAYS]), "{} again", w[RECENT_SAYS]);
        }
        assert!(LAST_WORDS.len() >= 30);
    }

    #[test]
    fn typing_psql_on_the_menu_brings_the_elephant() {
        let mut g = game();
        for c in "xyzpsq".chars() {
            g.menu_key(c);
        }
        assert!(!g.psql);
        g.menu_key('L');
        assert!(g.psql);
    }

    fn at_level(level: u32) -> Game {
        let mut g = Game::new(None);
        g.level = level;
        g.start_level();
        g.hackers.clear();
        g
    }

    #[test]
    fn every_level_from_3_to_8_brings_news() {
        for l in 3..=8 {
            assert!(level_news(l).is_some(), "level {l}");
        }
        assert!(level_news(2).is_none());
    }

    #[test]
    fn hopper_installs_fast_on_three_boxes_and_drops_your_disks() {
        let mut g = at_level(HOPPER_LEVEL);
        g.spawn_t = 1e9;
        // All the same OS: heavy iron has no disk to drop, FreeBSD is slower.
        for m in &mut g.machines {
            m.os = OsKind::Solaris;
        }
        let k = idx(&g, OsKind::Solaris);
        g.spawn(Kind::Hopper, Some(g.machines[k].stand()));
        // Time the first install only, not the walk to it.
        let (mut started, mut first) = (None, None);
        for step in 0..4000 {
            g.update_hackers(0.01);
            let now = step as f32 * 0.01;
            if started.is_none() && matches!(g.hackers[0].mode, Mode::Install(..)) {
                started = Some(now);
            }
            if first.is_none() && g.machines.iter().any(|m| m.infected()) {
                first = Some(now - started.expect("installing before infecting"));
            }
        }
        let first = first.expect("hopper installed");
        assert!(first < g.install_time() * 0.7, "fast install: {first}s");
        assert_eq!(g.hackers[0].count, HOPS);
        assert!(g.machines.iter().filter(|m| m.infected()).count() >= HOPS as usize);
        let disks = g.items.iter().filter(|it| matches!(it.kind, ItemKind::OsDisk(_))).count();
        assert_eq!(disks, HOPS as usize);
    }

    #[test]
    fn beowulf_cluster_arrives_in_fours() {
        let mut g = at_level(BEOWULF_LEVEL);
        g.spawn_cluster();
        assert_eq!(g.hackers.len(), 4);
        assert_eq!(g.spawned, 4);
        let side = g.hackers[0].pos.x < 0.0;
        assert!(g.hackers.iter().all(|h| (h.pos.x < 0.0) == side && h.kind == Kind::Sprinter));
    }

    #[test]
    fn slashdot_spike_comes_once_from_level_7() {
        assert!(!at_level(SLASHDOT_LEVEL - 1).slashdot_due);
        let mut g = at_level(SLASHDOT_LEVEL);
        assert!(g.slashdot_due);
        let calm = g.max_active();
        let mut peaked = false;
        for _ in 0..3000 {
            g.update_play(0.01, vec2(-100.0, -100.0), false, false);
            if g.slashdot > 0.0 {
                peaked = true;
                assert_eq!(g.max_active(), calm + 4);
            }
            if g.screen != Screen::Play {
                break;
            }
        }
        assert!(peaked);
        assert!(!g.slashdot_due);
    }

    #[test]
    fn propaganda_lines_fit_in_a_bubble() {
        for kind in [Kind::Sprinter, Kind::Rusher, Kind::Hopper, Kind::Architect] {
            assert!(!say_lines(kind).is_empty(), "{kind:?} has something to say");
        }
        for l in [SAY_SPRINTER, SAY_RUSHER, SAY_HOPPER, SAY_ARCHITECT, SAY_HOLIDAY, LAST_WORDS].concat() {
            assert!(l.len() <= 30, "too long for a bubble: {l}");
        }
    }

    #[test]
    fn hackers_preach_but_not_all_at_once() {
        let mut g = at_level(1);
        g.spawn_t = 1e9;
        for k in 0..8 {
            g.spawn(Kind::Sprinter, Some(vec2(-30.0, 120.0 + k as f32 * 40.0)));
        }
        let (mut heard, mut most) = (0, 0);
        for _ in 0..1500 {
            g.update_hackers(0.01);
            let now = g.hackers.iter().filter(|h| h.speech().is_some()).count();
            most = most.max(now);
            heard += now;
        }
        assert!(heard > 0, "somebody said something");
        assert!(most <= MAX_BUBBLES, "{most} bubbles at once");
    }

    #[test]
    fn nobody_preaches_from_outside_the_room() {
        let mut g = at_level(1);
        g.spawn_t = 1e9;
        g.spawn(Kind::Sprinter, Some(vec2(-30.0, 300.0)));
        g.hackers[0].talk = 0.0;
        g.update_hackers(0.001);
        assert!(g.hackers[0].speech().is_none());
    }

    #[test]
    fn a_eula_shuts_him_up() {
        let mut g = at_level(BAIT_LEVEL);
        g.spawn_t = 1e9;
        g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
        g.hackers[0].shout("Use Linux!", SAY_TIME);
        g.on_drop(Drag::Eula, vec2(310.0, 300.0));
        g.update_hackers(0.01);
        assert!(matches!(g.hackers[0].mode, Mode::Stall(_, Stall::Read)));
        assert!(g.hackers[0].speech().is_none(), "a raging hacker doesn't hold a bubble slot");
    }

    #[test]
    fn squashed_hackers_sometimes_have_last_words() {
        let mut said = 0;
        for _ in 0..60 {
            let mut g = at_level(1);
            g.spawn(Kind::Sprinter, Some(vec2(300.0, 300.0)));
            press(&mut g, vec2(300.0, 280.0));
            assert!(g.hackers[0].down());
            if let Some((line, _)) = g.hackers[0].speech() {
                assert!(LAST_WORDS.contains(&line));
                said += 1;
            }
        }
        assert!((5..=45).contains(&said), "{said} of 60");
    }

    #[test]
    fn haiku_finds_room_in_a_crowded_lab() {
        let mut fails = 0;
        for _ in 0..200 {
            let mut g = at_level(BIG_LAB_LEVEL + 2);
            let n = g.machines.len();
            g.spawn_haiku();
            fails += (g.machines.len() == n) as u32;
        }
        assert!(fails <= 4, "{fails} of 200 crowded labs had no room");
    }

    #[test]
    fn the_lab_grows_from_level_8() {
        assert_eq!(at_level(BIG_LAB_LEVEL - 1).machines.len(), 12);
        assert_eq!(at_level(BIG_LAB_LEVEL + 4).machines.len(), 17);
    }
}
