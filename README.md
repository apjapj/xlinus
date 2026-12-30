# xLinus

> "It is 1994. Your lab is quiet. Your Solaris boxes are humming. Your BSD
> daemons are politely serving NFS. Everything is fine, until *he* arrives."

**xLinus** is a fast-paced arcade sysadmin simulator in the noble tradition of
xBill. This time the threat isn't a corporate monolith trying to sell you a
licence. It's worse: a horde of miniature, caffeine-powered kernel authors who
think your carefully curated UNIX estate would be "way cooler" running a hobby
kernel they hacked together over a long weekend in Helsinki.

Armed only with a mouse cursor, a well-placed smack and a bottomless
`/dev/null`, you must intercept rogue ISOs, neutralise force-pushing penguinistas
(1994's word for Linux fans), and stop your enterprise hardware from being
converted *just for fun*.

(Between levels you get a round of Linux and Linus trivia: when did 1.0 come
out, what was it almost called, why a penguin? Lose, and you find out the lab
runs fine on Linux. You may end up trying it yourself.)

Play it in your browser at <https://xlinus.slonik.vip>, and make your own
penguinista at <https://penguinistas.slonik.vip>.

<p align="center">
  <img src="docs/images/play.png" width="720" alt="Level 1: penguinistas walk the lab carrying Linux ISOs; two machines already show Tux, one penguinista says 'Bash beats csh!', and a banner counts 5 penguinistas left.">
</p>

<p align="center">
  <img src="docs/images/menu.png" width="32%" alt="The menu: a parade of six penguinistas carrying laptops, disks and two airmail envelopes, the 1994 intro and the dedication to Linus Torvalds.">
  <img src="docs/images/bbs.png" width="32%" alt="The loading screen: the xLINUS BBS in ANSI colours, 'The Mini-Linus Defence Network, est. 1994'.">
  <img src="docs/images/final.png" width="32%" alt="Game over: a big Tux, 'Congratulations! The whole lab runs Linux now.' and the top ten sysadmins.">
</p>

## The enemy

No corporate drones here: every mini-Linus is a T-shirt, hoodie or flannel
fanatic with his own hair, glasses, beard, colours and (sometimes) socks with
sandals. You tell them apart by what they carry.

They preach as they go. Speech bubbles pop up with Linux propaganda ("Use
Linux!", "Free as in speech!", "Runs on a 386!"), each type with its own lines:
force-pushers want to ship it, Distro Hoppers have found a new distro, the
Architect insists it's just a hobby. Squash one and you may hear last words
("My uptime!").

| Penguinista | Looks like | What he does |
| --- | --- | --- |
| **Floppy/USB Sprinter** | Glowing Penguin ISO | Heads for the nearest clean machine, swaps the OS and walks off with the original disk. Squash him and he drops what he carries. A stray ISO left on the floor gets picked up by the next clone. If every clean box already has a penguinista on it, he hangs around until one frees up. |
| **`git push --force` Rusher** | Laptop, speed lines | Twice as fast. Overwrites the partition table on contact and leaves a flickering **KERNEL TAINTED** badge. Goes for Solaris first. |
| **Mailing List Distractor** | Airmail envelope | From level 3; the first one of a game is announced. Shouts at nearby clones ("NAK!", a speed buff) and drops LKML flame-thread mails. A click on a mail only marks it read, so whatever is under it is safe from that click. |
| **"Just for Fun" Architect** | Big, pushing a rack of 386s | Shows up on levels 4, 6, 8... Spawns Sprinters. Needs three rapid clicks: `Are you sure?`, `Breaking userspace!`, `Merged anyway`. |
| **Distro Hopper** | Fan of CDs from his CD wallet | From level 5. Installs almost twice as fast, then moves straight on to the next box, three in a row. He drops your OS disk on the floor as he goes, so you can put it back. |

<p align="center">
  <img src="docs/images/distractor.png" width="720" alt="Level 3: three Mailing List Distractors carry airmail envelopes and shout 'Re: Re: Re:', 'Who wrote this?' and 'WRONG!', while LKML flame mails with red headers cover machines in the lab.">
</p>

## Your lab

| OS | Looks like | Trait |
| --- | --- | --- |
| **FreeBSD** | Little red daemon | Takes twice as long to overwrite. |
| **Solaris / SunOS** | Purple-and-gold workstation | Each untouched one adds 0.5 to your score multiplier. Rushers go for these first. |
| **MINIX** | Beige CRT | Starts in the centre. Losing it speeds up the wave. |
| **HP-UX / AIX** | Chunky enterprise tower | Heavy iron: clones can't carry its disk away, so only Purge can rescue it, and it takes two. |
| **BeOS / Haiku** | Blue leaf badge | Rare bonus box that appears mid-level. Keep it clean for 12 seconds to get a 5-second Compile Freeze. |

Machines are linked by yellow thicknet coax. A machine with Penguinitis
spreads it to its neighbours unless you fix it in time.

## Logging in

The game starts the way 1994 did: in a terminal program. Press any key to
dial the xLINUS BBS. Your modem dials, screeches and connects at 14400 bps,
then the BBS sends its ANSI welcome screen at the speed a 14400 modem really
could. Any key skips ahead, Esc goes straight to the game.

## Controls

| Action | What it does |
| --- | --- |
| Click a penguinista | `kill -9` him (a click just behind a fast runner counts too) |
| Drag a Penguin ISO to `/dev/null` | Recycled: 10 points × level, up to ×5 for a quick run of discs |
| Drag a machine's original OS disk onto it | Restores it (not for tainted kernels) |
| Drag the Purge bucket onto a machine | Re-images it (short cooldown) |
| Drag the pizza onto the floor (level 3+) | Nearby penguinistas stop to eat |
| Drag the EULA onto the floor (level 3+) | Penguinistas who walk into it stop and rant |
| Tap the board (phones, game over) | Type your handle on the screen keyboard |
| P or Esc | Pause |
| F | Fullscreen |
| B | PC speaker bell (sound effects) on/off |
| M | Music on/off |

You survive a level when every penguinista is gone. Every untouched UNIX machine
pays a bonus. Lose the whole lab and it's over.

Recycling pays too. Each Penguin ISO you drop in `/dev/null` is worth 10
points times the level. Bin the next one within 4 seconds and the streak goes
up (×2, ×3, up to ×5). End a level with no ISO left on the floor and you get a
clean-floor bonus of 100 points times the level.

## Music

A 1994-style tracker tune in D minor at 150 BPM loops while you play: PWM
square lead, 16th-note arpeggios, a saw bass and a synthesised drum kit. It is
generated in code at startup (`src/music.rs`), so there are no music files and
nothing to credit. From level 5 the arpeggio switches to a harsher narrow
pulse. The menu plays a lighter mix (no lead, no snare) under the
penguinista parade. Changing track (menu to game, level 4 to 5) fades the old
loop out and the new one in. It goes quiet while paused and on the game-over screen.

## Higher levels

Levels never end, and something new turns up on each of the first eight:

| Level | What's new |
| --- | --- |
| 2 | Force-pushers join in |
| 3 | Mailing list ranters, and pizza and EULAs in your tray |
| 4 | The Architect (and on every even level after) |
| 5 | Distro Hoppers |
| 6 | Beowulf clusters: four sprinters at once, from the same side, then a breather |
| 7 | The /. effect: once a level, a six-second traffic spike under a SLASHDOTTED! banner that counts down its last three seconds; the news scrolls on the level-done screen |
| 8 | The lab grows to 17 machines |

After that it keeps getting faster and busier.

## Top ten

The best ten scores are kept with a handle of up to 12 characters. A fresh
install starts with the usual system accounts on the board (root, operator,
daemon...). Beat one and type your handle on the game over screen. The menu
and the BBS show the board too.

Scores are stored in `~/.local/share/xlinus/scores.txt` on Linux (or
`$XDG_DATA_HOME`), `~/Library/Application Support/xlinus/` on macOS,
`%APPDATA%\xlinus\` on Windows, and in the browser's local storage on the web.

### Achievements

Eight of them, kept with the lab's top ten and listed on the menu:

| Achievement | How |
| --- | --- |
| 99.999% uptime | Finish a level without losing a machine |
| Merged anyway | Revert the "Just for Fun" Architect |
| Read the whole thread | Mark 10 LKML mails read in one game |
| /dev/null is web scale | Recycle 5 ISOs in a quick run |
| VACUUM FULL | Let the elephant clean the floor |
| BeOS lives | Keep the Haiku box clean until it compiles |
| Survived the /. effect | Finish a slashdotted level |
| Senior sysadmin | Reach level 10 |

### World top ten

On <https://xlinus.slonik.vip> there is also a world top ten. The menu shows it
after the lab's, and a score good enough for it asks for a handle that goes on
the public board. Press Tab (or tap the line under the board) to keep a score in
the lab only; after a game, Tab switches between the two boards.

Handles there go through a word filter, and rude ones show as `#####`; the
maintainer can hash out, rename or remove any entry. Each score is stored with
its handle, level and time, plus a daily-changing hash of the sender's address
for rate limits; no address, cookie or account is kept. To have an entry
removed, open an issue. The [privacy note](web/privacy.html) has the details.
After a game, Share score opens the phone's share menu, with a picture of your
final screen, or copies a line with your score. The server is in [`server/`](server/README.md); without
it (a desktop build, a local copy, another site) the game keeps only the lab's
board.

### The holidays

From 18 December to 6 January the penguinistas wear Santa hats, snow falls on
the menu, and they now and then say something seasonal.

## Build and run

Written in Rust with [macroquad](https://macroquad.rs). One codebase runs on
Linux, Windows, macOS and in any modern browser (WebAssembly), including
phones and tablets. It needs only basic OpenGL, so software rendering is fine.

Install Rust from <https://rustup.rs>, then:

```sh
cargo run --release
cargo test          # game rule tests
```

### Linux

Building needs the ALSA headers for sound (`sudo apt install libasound2-dev`
on Debian/Ubuntu, `alsa-lib-devel` on Fedora). Running needs only the usual
desktop libraries (libGL, libX11, libXi, libasound).

### Windows and macOS

`cargo build --release` works natively. To cross-build a Windows `.exe`
from Linux:

```sh
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64
cargo build --release --target x86_64-pc-windows-gnu
```

### Browser (WebAssembly)

```sh
rustup target add wasm32-unknown-unknown
./scripts/build-web.sh
python3 -m http.server -d dist/web 8000
```

Then open <http://localhost:8000>. `dist/web` holds only static files, so any
web server can host it. `deploy/game.conf` and `deploy/avatars.conf` are the
nginx configs for the two sites (the game and the avatar maker): a strict
Content-Security-Policy, the other security headers, and `/health`. The game's
config also forwards `/api/` to the world top ten server, if there is one.

On a phone, the browser's "Add to Home screen" (or "Install app") puts xLinus
next to your other apps; it then opens full screen, without the address bar.

The icons and the link-preview pictures both sites show when shared
(`web/icons/`, `web/og.png`, `avatars/web/og.png`) are made from the game's own
sprite and screenshots by `scripts/make-web-images.py`; run it again after
changing them.

`THIRD-PARTY-LICENSES.txt` lists the crates the game is built from, with their
licences; regenerate it with `scripts/third-party-licenses.py` after changing
dependencies.

## Avatar maker

Make your own penguinista at <https://penguinistas.slonik.vip>.

<p align="center">
  <img src="docs/images/penguinista-unite.png" width="200" alt="A bearded penguinista in glasses and a blue penguin hoodie says 'Penguinistas unite!'">
  <img src="docs/images/penguinista-dance.gif" width="200" alt="An orange-haired penguinista in shorts dances left and right, saying 'World domination!'">
  <img src="docs/images/penguinista-rage.gif" width="200" alt="A long-haired penguinista in flannel, red-faced and pumping his fists, shouts '300 pages of NOPE'.">
</p>

`avatars/` is a web page that makes pixel avatars of penguinistas for social
media: post pictures, banners, team pages. Pick the hair, glasses, beard, skin,
top, print and trousers (or press Shuffle), add a speech bubble with one of
the game's lines or your own words, and download a PNG or an animated GIF
(Blink, Wink, Walk, Dance or Rage) at 400, 800 or 1080 pixels square.

The drawing is the game's own Rust code compiled to WebAssembly: the avatar
crate compiles `src/look.rs` (parts, colours, shuffled decks, the rage) and
`src/lines.rs` (what they say) straight from the game, so the two never
drift apart. Bubble text uses the public-domain X11 "fixed" 6x10 font.

```sh
./scripts/build-avatars.sh
python3 -m http.server -d dist/avatars 8767
```

Then open <http://localhost:8767>. Your choices live in the page's link, so a
link brings an avatar back. `cd avatars && cargo test` runs its tests.

## Dedication

For Linus Torvalds, and for everyone who writes, reviews, tests, packages,
documents, translates, answers questions at 2 a.m. or files a good bug
report: thank you for keeping our systems up and running 24/7. You built the
thing this game pretends to fight.

The game's menu opens on this page and holds it for 14 seconds before the
rules and the top ten take their turns.

## Credits

xLinus is by Piotr Adamiak, written with help from Claude (Anthropic). The
sprites, sounds and music are all drawn or synthesised in code for this game,
with one exception: the elephant's trumpet is a real recording,
["Elephant voice - trumpeting"](https://commons.wikimedia.org/wiki/File:Elephant_voice_-_trumpeting.ogg)
by தகவலுழவன் on Wikimedia Commons, dedicated to the public domain (CC0).
It is trimmed, filtered and normalised in `assets/sounds/elephant-trumpet.wav`.

PostgreSQL runs best on Linux. Rumour has it an elephant visits the lab now
and then, and that he knows a thing or two about cleaning up dead tuples.

## Licence

Copyright (C) 2026 Piotr Adamiak.

Released under the GNU GPL, version 2 or (at your option) any later version,
obviously. `LICENSE` holds the GPLv2 text, `LICENSES/GPL-3.0.txt` the GPLv3.
Irony is not covered by the warranty.

The native builds include `hound` (via macroquad's audio), which is licensed
under Apache-2.0 alone; Apache-2.0 fits GPLv3 but not GPLv2, so native
binaries are distributed under GPLv3. The web build doesn't include it.
`THIRD-PARTY-LICENSES.txt` lists every crate and its licence.

xLinus is an affectionate parody and an original game. It borrows the idea of
xBill (stop little clones installing an OS on your machines) but no code, art
or names. All sprites are drawn, and all sound and music synthesised, from scratch in code,
except the elephant's trumpet, a CC0 recording credited above. It is not affiliated
with or endorsed by Linus Torvalds or any OS vendor or project. Linux is a
registered trademark of Linus Torvalds. FreeBSD, Solaris, SunOS, MINIX, HP-UX,
AIX, BeOS and Haiku belong to their owners and are named only to say which
system a machine runs. Postgres and PostgreSQL are trademarks of the PostgreSQL
Community Association; the elephant in xLinus is original pixel art, not the
PostgreSQL logo, and the game is not affiliated with or endorsed by the project.
