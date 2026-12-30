# Changelog

## 0.21.0 (2026-12-30)

Sharing looks better, and the game installs on a phone.

- Link previews: both sites now carry Open Graph and Twitter card tags and a
  1200×630 picture, so a shared link shows the game (or the avatar maker), not a
  bare address. Both get a favicon too.
- Share score on a phone now attaches a picture of the final screen (captured
  once, without the Share button, cropped to the playfield), with the line and
  the address as text.
- Add to Home screen: a web app manifest and icons (the game-over Tux on its
  disc, maskable), so xLinus installs from the browser and opens full screen.
  `deploy/game.conf` allows the manifest in its CSP and serves it as
  `application/manifest+json`.
- `scripts/make-web-images.py` makes the icons and the preview pictures from
  `src/sprites.rs` and `docs/images/`.

## 0.20.0 (2026-12-30)

Phones, sharing, the holidays and achievements.

- Phones and tablets: tap the board on the game over screen to bring up the
  keyboard and type a handle; Done (or a tap anywhere else) saves it. The page
  keeps a hidden text field for this (`web/xlinus-ui.js`, `src/ui.rs`): browsers
  open the keyboard only inside a real tap, so the game tells the page where its
  tap zones are.
- Share score, after a game: the phone's share menu, or elsewhere a line copied
  to the clipboard ("Linux took my whole lab in xLinus: ... Your turn:" and the
  address).
- A privacy note (`privacy.html`): what stays in the browser, what the world top
  ten keeps, removal. Linked from the menu's footer (with the avatar maker, both
  now clickable) and from the page's links.
- The holidays, 18 December to 6 January: Santa hats on the penguinistas, snow on
  the menu, and a seasonal line now and then ("Jingle bells, bash shells!").
- Achievements, eight of them, from "99.999% uptime" (a level with no machine
  lost) to "Merged anyway" (the Architect reverted) and "VACUUM FULL". A banner
  and a chime when one is earned; a menu page lists them. They are kept with the
  lab's top ten.

## 0.19.0 (2026-12-30)

A world top ten on xlinus.slonik.vip.

- New score server in `server/` (Rust, axum): `GET /api/top`, `POST /api/run`,
  `POST /api/score`, behind the game's nginx at `/api/`. Data is one JSON file in
  a volume; the admin page (rude names hashed out, renamed, hidden, deleted; the
  word list edited) listens on a separate port meant for the LAN only, with Basic
  auth and a form token. `xlinus-scores admin ...` does the same from a shell.
- Rude handles: the character rules as before, then a word filter that reads
  digits as letters and squeezes repeats; a hit shows as `#####`. The starter word
  list is kept out of the repository (`XS_SEED` in `scripts/build-server.sh`).
- Fake scores: one score per signed run token, a minimum game length per level
  and a ceiling per level (`src/limits.rs`, shared with the server and checked
  against the game's rules in its tests), rate limits in the server and nginx.
- The game: the menu shows the world top ten after the lab's; a score that makes
  it asks for a handle, with Tab (or a tap) to keep it in the lab only; after a
  game Tab switches boards. If the server can't be reached, or the game runs
  anywhere else, only the lab's board is used, as before.
- Handle rules moved to `src/handle.rs`; the game's wave size and spawn pace come
  from `src/limits.rs`, so the server's limits follow the game.
- Privacy: no IP address, cookie or account is stored; each score carries a
  sender tag that changes daily, for rate limits. See server/README.md.

## 0.18.8 (2026-12-30)

- README art: the menu shot shows the parade as it is now, with the
  Distractor's airmail envelope instead of the old scroll, and the current
  footer. A new shot under the enemy table shows Mailing List Distractors and
  their LKML flame mails on level 3.

## 0.18.7 (2026-12-30)

- Smooth motion in big windows and on fast displays. Figures were placed on
  whole pixels of the 800x600 playfield, so in a big window each step was 2-3
  screen pixels, and at 120-144 Hz a walker stood still for a frame or two and
  then jumped. Positions now round to real screen pixels (scale x DPI).
  Measured at 120 Hz in a 1700-pixel window: the parade stood still on half the
  frames before, and now moves on every frame.
- The frame time is lightly smoothed: the browser's clock ticks in whole
  milliseconds, which jitters by up to 15% a frame at 144 Hz.

## 0.18.6 (2026-12-30)

The Mailing List Distractor was easy to miss.

- He carries an airmail envelope instead of a scroll, which read as a
  cartridge changer at game size.
- His flame-thread notes look like mail: paper with a red "LKML [flame]"
  header and a dark edge, drawn over the room, since a click there reads the
  mail and not what is under it.
- His shouts ("NAK!", "WRONG!") come in speech bubbles, not faint text.
- The first Distractor of a game is announced, as the Architect is.

## 0.18.5 (2026-12-30)

- The README shows the game: a level in play, the menu parade, the BBS
  loading screen, the final screen, and three avatars (one still, two
  animated). The pictures live in `docs/images/`, captured from the game and
  the avatar maker.
- New slogan: "Penguinistas unite!", in play and in the avatar maker's
  "Deal a line".
- Site hosting: `deploy/game.conf` and `deploy/avatars.conf` replace
  `deploy/nginx.conf`, one nginx config per site with a `/health` endpoint,
  ready for one small container each (`.dockerignore` keeps the build
  context to the built sites). Both tested as read-only, unprivileged
  containers.
- The web page's corner links hide in windows under 640 pixels tall, where
  they would sit on the game's footer line.

## 0.18.4 (2026-12-30)

- Relicensed from GPL-2.0-only to GPL-2.0-or-later. The native builds include
  `hound` (Apache-2.0 only, via macroquad's audio), which GPLv3 allows and
  GPLv2 does not; native binaries are now distributed under GPLv3. GPLv3 text
  in `LICENSES/GPL-3.0.txt`; `LICENSE` stays GPLv2.

## 0.18.3 (2026-12-30)

- The avatar maker has a Music button: the game's menu tune, played by the
  same Rust synth compiled to WebAssembly and looped with Web Audio. Off until
  clicked; fades in and out as in the game.
- The tune's patterns and synth moved from `src/music.rs` to `src/tune.rs`,
  shared by the game and the avatar maker; playback stays in `music.rs`.

## 0.18.2 (2026-12-30)

Hardening from a security review before the public release; nothing high or
medium was found.

- Both web pages link to the source (GPLv2), and the game's web build ships
  `THIRD-PARTY-LICENSES.txt` (generated offline by
  `scripts/third-party-licenses.py`).
- No inline script or style left in either page, so `deploy/nginx.conf` can
  serve both sites with a strict CSP and no hashes; tested in the browser.
- Build scripts start from an empty output folder and build with `--locked`.
- Avatar maker: the link updates once changes settle (dragging a colour picker
  could hit the browser's limit on address changes); rectangles are clipped on
  every side; memory views are taken after the calls that fill them.
- The web build no longer logs that the score-store plugin is unused.

## 0.18.1 (2026-12-30)

- The game and the avatar maker point at each other: a line on the menu
  ("Make your own penguinista: penguinistas.slonik.vip"), a link in the web
  page's corner (off the canvas, hidden on small screens), and "Play xLinus"
  on the avatar page. The README names both addresses.

## 0.18.0 (2026-12-30)

- New: the avatar maker (`avatars/`, built by `scripts/build-avatars.sh`). A
  web page that turns penguinistas into square PNG avatars and animated GIFs
  (Blink, Wink, Walk, Dance, Rage), with an optional speech bubble dealing
  the game's slogans, last words or EULA rants, or your own words. Drawn by
  the game's Rust code compiled to WebAssembly, with its own GIF encoder and
  no dependencies; bubble text in the public-domain X11 6x10 font.
- The hacker look (parts, colours, decks, the rage face and fists) moved to
  `src/look.rs`, and what they say to `src/lines.rs`, without macroquad, so
  the game and the avatar maker share them. No change in the game itself.

## 0.17.5 (2026-12-30)

- The invaders are now called penguinistas (1994's word for Linux fans), not
  hackers: "5 PENGUINISTAS LEFT", the HUD counter, the tray hint, the Beowulf
  notice and the README. "kill -9 a hacker" read like fighting intruders.

## 0.17.4 (2026-12-30)

- Hacker looks vary more. Each feature (hair style and colour, skin, shirt,
  trousers, top, print, glasses, beard, shorts) is dealt from a shuffled deck:
  every option comes up once before any repeats. Fair dice clumped, so the
  same hair style often turned up two or three times in a row.
- The menu parade deals from a fresh deck: seven hackers, seven hair styles.
- The random generator is seeded from the clock to the microsecond.

## 0.17.3 (2026-12-30)

- The countdown strip now shows from five left, not just the last one. It
  counted only after the whole wave had arrived, but a quick player keeps the
  floor clear, so the last hacker usually arrived with the room nearly empty.
  It now counts those still to come as well. The hand and the ping still wait
  for the last hacker to be in the room.
- Music changes fade: the old loop fades out (0.5 s), then the new one fades in
  from the top (0.35 s), instead of cutting from one to the other at level 5.
- 22 more last words (32 in all), sharing the slogans' no-repeat memory.
- Black jeans are now faded charcoal; true black vanished into the floor.
- In the menu parade, sprinters carry 1994's media, a different one each lap:
  an ISO, a floppy, a 9-track tape reel or a WORM optical cartridge.

## 0.17.2 (2026-12-30)

- The elephant now trumpets with a real elephant: "Elephant voice -
  trumpeting" by தகவலுழவன் on Wikimedia Commons (CC0), trimmed, high-passed
  and normalised into `assets/sounds/elephant-trumpet.wav`. It replaces the
  synthesised trumpet, which sounded more like a scream. Credited in the README.

## 0.17.1 (2026-12-30)

- A new elephant trumpet that sounds like one: a raspy, brassy blast through
  the trunk (a bright buzz with a growl, two brass-like resonances and breath
  noise) that shoots up, wobbles at the top and sags as the air runs out,
  nearly a second long.
- Gentler on the menu: when `psql` brings him into the parade he trumpets at
  half the volume of the click in play.

## 0.17.0 (2026-12-30)

- Countdown for the last five: once the whole wave is in, a see-through strip
  under the HUD scrolls "5 HACKERS LEFT" ... "2 HACKERS LEFT", brightening
  each time one goes, then "LAST ONE!" in orange.
- The last hacker gets a soft two-note sonar ping and a pointing hand (an
  original white-glove pixel hand) that bobs over his head, or points in from
  the edge of the screen if he's out at the side.
- Slashdot spike: the scrolling news is replaced by a fixed SLASHDOTTED!
  banner you can read mid-fight, counting down its last three seconds. The
  jokes scroll on the level-done screen instead.
- Game over: "Congratulations! The whole lab runs Linux now.", and the advice
  to boot a distro from a USB stick adds "Just maybe not on the production
  server first."

## 0.16.6 (2026-12-30)

- Softer menu music, same arrangement: a warm triangle and sine arpeggio with a
  longer ring, a round triangle and sine bass at lower gain, a lighter kick, and
  high-passed hi-hats. The in-game tracks are unchanged.

## 0.16.5 (2026-12-30)

- Two trivia questions on real kernel codenames: "Hurr durr I'ma sheep" (4.0),
  "Blurry Fish Butt" (4.3), "Kleptomaniac Octopus" (5.10), "One Giant Leap for
  Frogkind" (3.13) and "Unicycling Gorilla" (3.10), checked against the
  kernel's Makefile at each release tag.

## 0.16.4 (2026-12-30)

- Two new trivia questions between levels: Tuz, the Tasmanian devil in a fake
  penguin beak who stood in for Tux in Linux 2.6.29, and Linux 3.11, nicknamed
  "Linux for Workgroups".

## 0.16.3 (2026-12-30)

- Web build: no more "register_plugin is not defined" error on page load.
  macroquad 0.4.16's JS bundle assigns its quad_net plugin's
  `register_plugin` without declaring it, which throws under the bundle's
  "use strict". `scripts/build-web.sh` now declares it in the copy it puts in
  dist/web; the registry file is untouched, and the patch is skipped if a later
  macroquad fixes this upstream.

## 0.16.2 (2026-12-30)

- The elephant trumpets much louder: a brassier, soft-clipped blare played at
  full volume instead of the 35% the other effects use.
- 29 new speech-bubble lines: 16 sprinter slogans ("Real multitasking!",
  "GNU's Not Unix!", "Emacs or vi? Both!"...), plus new lines for rushers,
  distro hoppers and the Architect, and three new last words. A line said in
  the last eight now waits its turn.

## 0.16.1 (2026-12-29)

- The menu parade keeps equal gaps between figures, and they close up evenly
  when the elephant joins at full size.
- Hackers no longer repeat a slogan said in the last six lines, so
  "PostgreSQL runs best on Linux!" can't come round three times in a row.

## 0.16.0 (2026-12-29)

- Easter egg: the Postgres elephant. From level 3 he strolls across the lab in
  about one level in three, asking "Need a VACUUM?". Click him and he runs
  VACUUM FULL: every ISO on the floor goes as a dead tuple, with recycling
  points, he trumpets, and a Postgres-blue news strip scrolls under the HUD.
  Hackers in front of him still take the click first.
- Type `psql` on the menu and he joins the hacker parade.
- Original pixel art, not the PostgreSQL logo; trademark note in the README.

## 0.15.1 (2026-12-29)

- Three Postgres questions join the trivia between levels: what the "95" in
  Postgres95 stood for, who added SQL to Berkeley's POSTGRES, and when it
  became PostgreSQL. The heading over the trivia is now just "Trivia".

## 0.15.0 (2026-12-29)

- Credits: xLinus is by Piotr Adamiak. A copyright line in the README, the
  source and `Cargo.toml`; a Credits section in the README (written with help
  from Claude); "by Piotr Adamiak" in the menu footer.
- PostgreSQL runs best on Linux: a new sprinter speech bubble, a line in the
  README credits, and a period-correct "POSTGRES 4.2 from Berkeley (runs best
  on Linux)" in the BBS system info box. Speech bubbles may now be up to 30
  characters.

## 0.14.1 (2026-12-29)

- New hair style: fully bald, no side tufts, with a small shine on the dome
  in a lighter shade of the hacker's own skin. Seven styles now.

## 0.14.0 (2026-12-29)

- New hair style: the dev top-knot, a bun on top tied in over hair pulled
  back. One of six styles now (messy, short, long, curly, bald with side
  tufts, top-knot), picked at random for hackers and the menu parade.

## 0.13.2 (2026-12-29)

- The menu opens on the dedication and holds it for 14 seconds, long enough
  to read to the end, before the rules and the top ten (8 seconds each). The
  pages now count from when the menu comes up, not from when the game
  started, so the dedication is always the first thing you see.
- Test for the page order.

## 0.13.1 (2026-12-29)

- Tux winks now and then instead of like clockwork (it looked like a tic, or
  SOS). Big Tux winks once every 6.5 seconds on average, at random moments
  never closer than 2 seconds apart, sometimes skipping one, each wink 0.3 s.
  The small Tux on infected screens does the same, each screen in its own
  time (it used to wink a quarter of the time).
- Test for the wink timing.

## 0.13.0 (2026-12-29)

- Not every Linux hacker wears glasses: about 2 in 5 do now (it was 2 in 3).
  Eyes without glasses get a white and a pupil, so they look awake. The menu
  parade always shows a mix, three in glasses and four without.
- A dedication to Linus Torvalds and to everyone who writes, reviews, tests,
  packages, documents, translates, answers questions or files bug reports,
  for keeping our systems up and running 24/7. It takes a turn on the menu
  between the rules and the top ten, and has its own section in the README.
- Test for the share of glasses and the parade mix.

## 0.12.0 (2026-12-29)

- Menu music: the menu plays a lighter mix of the game tune (arpeggio, bass,
  kick and hats; no lead, no snare) under the hacker parade. Starting a game
  brings in the full band from the top. The music engine now has named
  tracks (menu, game, intense).
- The last hacker of a wave finishes falling, plus a half-second beat, before
  the level-done screen comes up. No more frozen half-drawn hacker under the
  overlay.
- A hacker with an ISO who finds every clean box already taken by another
  hacker now hangs around and looks again, instead of walking off past all
  the computers. He leaves only when nothing clean is left.
- Big Tux's wink is a fully closed eye. The small Tux drops its one-pixel
  fang (it read as a gap in the beak) and smirks with a lopsided beak.
- Tests for the menu mix, the wind-down at the end of a wave and loitering.

## 0.11.0 (2026-12-29)

- Squashing a hacker sounds like `kill -9` typed on a teletype: a rattle of
  keys and a heavy Return, in place of the two-tone beep. The popup reads
  `kill -9 <pid>  +points`.
- Fast hackers are easier to hit: a click on the stretch a runner covered in
  the last ~0.12 s still counts, so you aren't punished for hand and eye
  trailing a 300 px/s force-pusher.
- Calmer waves from level 6: a Beowulf cluster of four is followed by a
  breather of three normal gaps, no cluster arrives during a Slashdot spike,
  arrivals never come faster than one per 0.9 s (was 0.5 s), and the spike
  multiplies arrivals by 2.5 (was 3.5).
- The Slashdot spike gets a red news strip under the HUD that scrolls
  "SLASHDOTTED!" headlines for the whole six seconds and fades out as the
  traffic drops. It replaces the one-off popup.
- Big Tux's wink is a plain closed eye; the two stray white dots under it
  are gone.
- Tests for the hit trail, the cluster breather and the squash sound.

## 0.10.0 (2026-12-29)

- Recycling pays. Binning a Penguin ISO is worth 10 points times the level
  (it was a flat 10, nothing next to a squash on later levels).
- Recycling streak: each disc binned within 4 seconds of the last raises the
  multiplier, ×2 up to ×5 ("recycled x3").
- Clean-floor bonus: end a level with no ISO left lying around and get 100
  points times the level. The level-done screen shows how many discs you
  recycled and the bonus, or how many you left behind.
- Tests for the streak, its cap and reset, and the clean-floor bonus.

## 0.9.2 (2026-12-29)

- The mouse no longer lags. The game used to hide the system pointer and
  draw its own arrow every frame, so the arrow trailed the hand by a frame
  or more (more in a browser). It now uses the real system pointer.
- Flame-thread walls from mailing-list ranters no longer slow the cursor to
  a crawl, which felt like lag and can't work with a real pointer. Instead a
  wall swallows the first click on it ("Marked as read") and then fades, so
  a hacker standing behind it costs you an extra click.
- Measured on the web build: about 0.7 ms of work per frame at 120 frames a
  second, so frame rate was never the problem.

## 0.9.1 (2026-12-29)

- Big Tux (level and game-over screens) gets a new mouth. The old fangs were
  square white bars inside the beak and read as a muzzle. Now the beak tilts
  into a smirk and two pointed fangs hang below it.

## 0.9.0 (2026-12-29)

- Background music: an original 16-bar chiptune loop (D minor, 150 BPM, four
  tracker channels) synthesised in code at startup, with no new dependencies
  and no music files. It loops seamlessly, pauses with the game, and switches
  to a brighter arpeggio from level 5.
- M turns the music on and off, separately from B (the PC speaker bell for
  sound effects). Both hints show on the menu and in the HUD.
- The music stops on the game-over screen and starts from the top with the
  next game.
- Tests: exact loop length, level and seam for both variants, bass register.

## 0.8.1 (2026-12-29)

Speech bubble fixes from a review:

- Hackers outside the room (walking in or out, Beowulf clusters lining up)
  don't talk, so they can't use up the three bubble slots, and no bubble tail
  reaches off the screen.
- Last words point at the squashed hacker, not the air above him.
- Bubbles sit above the Architect's click pips and a buffed hacker's "!!".
- A hacker who stops for pizza or a EULA drops his bubble, so the cap stays
  honest.

## 0.8.0 (2026-12-29)

- Hackers preach: comic speech bubbles with Linux propaganda pop up now and
  then while they walk or install. Each type has its own lines (sprinters:
  "Use Linux!", "Free as in speech!"; force-pushers: "Ship it!"; Distro
  Hoppers: "Distro of the week!"; the Architect: "Just a hobby!"). At most
  three bubbles at once, and they stay on screen.
- Squashed hackers sometimes get last words ("My uptime!", "Kernel panic!").
  The Architect goes down with "It was just for fun!".
- Tests for line length, the bubble cap and last words.

## 0.7.3 (2026-12-29)

Internal only, from a review of the module split:

- Modules import what they use by name instead of `use crate::...::*`.
- Only what another module uses is `pub(crate)`. The hacker part kit (hair,
  eyes, mouths, tops, legs), the sound generators and most drawing helpers
  are private to their module now.
- Our pixel-grid drawer is `draw_pixels`, so it can't be mixed up with
  macroquad's 3D `draw_grid`.

## 0.7.2 (2026-12-29)

Internal only, nothing changes in the game:

- `src/main.rs` (3,000 lines) is split into modules: `sprites.rs` (pixel art,
  hacker looks, Tux), `game.rs` (model, rules, levels), `render.rs` (all
  drawing), `audio.rs` (generated sounds) and a short `main.rs` (window,
  camera, main loop). Tests sit next to the code they test.
- The Architect test pinned his clone timer; a clone could appear next to him
  and catch a click, failing the test now and then.

## 0.7.1 (2026-12-29)

Fixes from a code review:

- The bonus BeOS box failed to appear on about 6 of 10 crowded labs (level 8
  and up, 17 machines). It now accepts a tighter spot when there is no roomy
  one; a test checks crowded labs.
- The handle box only accepts the characters a handle may contain, so what
  you type is what gets saved.
- The web score store reads localStorage once per load, so another tab saving
  at the same moment cannot cut the scores short.
- Sorting uses `total_cmp`, which cannot panic.
- The BBS phone number lives in one place.
- The Distro Hopper test timed the walk as well as the install and failed now
  and then; it now times the install only.

## 0.7.0 (2026-12-29)

- Higher levels bring something new up to level 8, announced when the level starts:
  - Level 4: a heads-up about the Architect.
  - Level 5: **Distro Hoppers** carry a fan of CDs, install almost twice as
    fast and move on to the next box, three in a row. They drop your OS disk.
  - Level 6: **Beowulf clusters**: four sprinters at once from the same side.
  - Level 7: **The /. effect**: once a level, six seconds of triple spawn rate
    and four extra hackers allowed on screen.
  - Level 8: the lab grows from 14 to 17 machines.
- **Top ten**: scores saved with a handle (up to 12 characters), typed on the
  game over screen. The board starts with the usual system accounts. It shows
  on the game over screen, in turns with the rules on the menu, and the top
  score shows on the BBS.
  - Saved in the user data folder on the desktop, localStorage on the web
    (`web/xlinus-store.js`).
- Letters typed into a handle no longer toggle fullscreen or the bell.
- Tests for every new level feature and for the score board.

## 0.6.0 (2026-12-29)

- The game now opens in an 80x25 ANSI text-mode terminal, BBS style:
  - A dialing directory. Press any key to dial the xLINUS BBS.
  - `ATZ`, `ATDT 555-0199`, touch tones, the modem handshake, then
    `CONNECT 14400/ARQ/V42BIS`.
  - The welcome screen arrives at real 14400 baud: an ANSI block-letter
    xLINUS banner, system info, and a blinking "Press any key to log in".
  - A status line with an online timer, like the terminal programs had.
  - Any key skips ahead; Esc goes straight to the game.
- The key that dials also unlocks audio in browsers, so the modem is heard.
- Block and box-drawing characters are drawn as shapes, not font glyphs.
- Tests for the ANSI parser, the script's timing, skipping, and that the
  screens never wrap or scroll.

## 0.5.1 (2026-12-29)

- EULA rage gets a proper angry face: brows slanting down to the nose and a
  shouting mouth that snaps open and shut.
- A hacker who walks into a EULA is pushed back to its edge, so the EULA label
  stays readable.
- The pizza is bigger and comes in a real box: open lid with the shop's label,
  crust, sauce rim, cheese, pepperoni, basil, cut lines and steam. Eaten slices
  leave greasy cardboard and crumbs. The tray icon is a small copy of it.

## 0.5.0 (2026-12-29)

- New tray items from level 3, each with a 12-second cooldown:
  - **Pizza**: drop it on the floor and hackers within reach walk over and stop to
    eat ("nom") for 3 seconds. Six slices, gone after 15 seconds.
  - **EULA**: a 300-page document with EULA in big bold letters. A hacker who walks
    into it goes red in the face, waves his fists, stomps and rants for 3 seconds
    ("This is not FREE!", "Section 14(b)?! NO."). Lasts 10 seconds.
  - Each hacker falls for the same pizza or EULA only once.
- Popups stay on screen instead of running off the edge.
- Shorter tray hints to make room.
- Tests for pizza, EULA, unlock level and cooldowns.

## 0.4.1 (2026-12-29)

- Tux has attitude: the big Tux on the level and game-over screens smirks, shows two
  fangs (Linus says a penguin bit him once) and winks every couple of seconds.
- The small Tux on infected screens winks with a lopsided beak and one fang,
  instead of blinking both eyes.

## 0.4.0 (2026-12-29)

- Between levels: a Linux/Linus trivia question, with the answer shown a moment
  later (16 questions: Linux 1.0 in 1994, 0.01, the comp.os.minix announcement,
  Freax, Tux, penguinitis, the GPL switch, the Tanenbaum debate, Git, and more).
- Darker overlay on the level screen so the text reads cleanly.
- Test checks every trivia line fits on screen.

## 0.3.0 (2026-12-29)

- Infected screens now have a light "penguin sky" background so the black-and-white
  Tux stands out; the FreeBSD daemon sits on a lighter slate. Big Tux on the
  level and game-over screens gets the same backdrop.
- The hackers no longer look four-eyed: the dark mouth corners are gone (plain smile
  line) and glasses now show one pair of pupils.
- Every hacker is a random fanatic: 5 hair styles (messy, short, long, curly, bald),
  6 hair colours, 5 skin tones, T-shirt, hoodie or flannel shirt in 11 colours,
  shirt prints, glasses or not, optional beard, jeans or cargo shorts with socks and
  sandals. Hacker types are told apart by what they carry.
- The title screen shows a marching line-up of them.
- New test builds every look combination and checks for exactly one pair of eyes.

## 0.2.0 (2026-12-29)

Rebuilt to follow the original design sketch.

- You are the sysadmin of a 1994 UNIX lab; mini-Linus clones try to install Linux on it.
- Bigger pixel-art hackers: messy hair, glasses, grin, hoodie with a penguin print.
- Four enemy types:
  - Sprinter (blue hoodie): carries a glowing Penguin ISO, swaps the OS and walks
    off with the original disk. Squash him and he drops what he carries.
  - `git push --force` Rusher (red hoodie, laptop): twice as fast, taints kernels on
    contact, goes for Solaris first. Tainted machines can only be re-imaged with Purge.
  - Mailing List Distractor (green hoodie, LKML scroll): shouts to speed up nearby
    clones and drops walls of rant text that slow your cursor.
  - "Just for Fun" Architect (levels 4, 6, 8...): pushes a rack of 386s, spawns
    Sprinters, needs three rapid clicks ("Are you sure?", "Breaking userspace!",
    "Merged anyway").
- Five OS targets with traits: FreeBSD (2x slower to overwrite), Solaris/SunOS
  (+0.5 score multiplier each while untouched), MINIX (in the centre; losing it speeds
  up the wave), HP-UX/AIX (disk can't be carried away; needs two Purges), BeOS/Haiku
  (rare bonus box; keep it clean 12 s for a 5 s Compile Freeze).
- Bit Bucket (/dev/null) for stray ISOs; Purge bucket with a cooldown.
- Thicknet coax: infected machines spread Penguinitis to linked machines.
- PC speaker bell sound effects (B toggles), X11-style pixel cursor.
- Linux tips between levels; a friendly "try Linux" game-over screen.
- Unit tests for the game rules (`cargo test`).

## 0.1.0 (2026-12-29)

- First playable version, written in Rust with macroquad.
- Lock-in suits walk in with LockOS disks and lock Linux machines; click them to stop them.
- Dropped disks can be shredded, or another suit picks them up.
- Drag a Tux CD from the tray onto a locked machine to free it.
- Levels get faster, with more machines and suits; some machines start locked from level 2.
- "Did you know?" Linux tips between levels.
- Native builds for Linux, Windows and macOS; WebAssembly build for any browser.
