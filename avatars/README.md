# xLinus avatars

Pixel avatars of xLinus's penguinistas, as square PNGs and animated GIFs,
with an optional speech bubble. A web page; the drawing is the game's own
Rust code compiled to WebAssembly.

## Build

```sh
rustup target add wasm32-unknown-unknown
../scripts/build-avatars.sh
python3 -m http.server -d ../dist/avatars 8767
```

The build embeds the WebAssembly module in `avatars-wasm.js`, so `dist/avatars`
is three static files any web server can host.

## How it fits together

- `../src/look.rs` and `../src/lines.rs` come straight from the game: the
  parts, colours, shuffled decks and rage, and what penguinistas say. This
  crate supplies the `Color`, `WHITE` and `gen_range` they expect.
- `../src/tune.rs` is the game's music synth. The page's Music button plays
  the menu tune from it, looped with Web Audio, off until clicked.
- `src/lib.rs` composes each picture (figure, bubble, tail), runs the moves,
  and encodes GIFs (its own LZW, no dependencies). The page calls it through
  plain exported functions: no bindings generator.
- `src/font.rs` is the X11 "fixed" 6x10 font, printable ASCII, public domain.
- `web/` is the page: controls and downloads only.

`cargo test` checks the frames, the layout (bubble clear of the head, the
dance inside the square), word wrap, and the LZW against a reference decoder.
Set `AVATAR_DUMP=<dir>` to write sample GIFs for checking in other software,
and `AVATAR_TUNE=<file>` to write the tune as raw f32 samples (22050 Hz, mono),
for example to make a ringtone:
`ffmpeg -f f32le -ar 22050 -ac 1 -i tune.f32 -af volume=5.5dB tune.ogg`.

Copyright (C) 2026 Piotr Adamiak. GPL-2.0-or-later, like the game.
