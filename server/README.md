# xlinus-scores: the world top ten

A small server for the world top ten on <https://xlinus.slonik.vip>. The game
works without it: the desktop builds, a local copy and any other site keep only
the local top ten in the browser.

## How it fits together

```
browser ──> nginx (deploy/game.conf) ──┬─ the game's files
                                       └─ /api/ ──> xlinus-scores :8000 ──> /data (a volume)
LAN only ──> xlinus-scores :8001 (admin page, Basic auth)
```

The game asks `GET /api/top` when it starts. If the answer is a board, the world
top ten is on: the menu shows it, a game asks the server for a run token, and a
good enough score is sent with the handle. If not, nothing changes.

| Route | What |
| --- | --- |
| `GET /api/top` | The board, in the game's text format (`xlinus-scores 1`, then `name<TAB>score<TAB>level` lines) |
| `POST /api/run` | A run token for a game that starts |
| `POST /api/score` | `token<TAB>name<TAB>score<TAB>level`; answers `placed<TAB>place<TAB>shown as<TAB>status` and the board, or `refused<TAB>why` |
| `GET /health` | `ok` |

## Keeping names clean

1. **Character rules** (`src/handle.rs`, shared with the game): letters, digits,
   `. _ -` and space, at most 12. No emoji, no lookalike letters, no markup.
2. **Word filter** (`src/filter.rs`): handles are lowercased, digits read as
   letters (`0` o, `1` i or l, `3` e, `4` a, `5` s, `7` t) and repeated letters
   squeezed, then checked against the word list in `/data/blocklist.txt`. A plain
   word matches a whole part of a handle (`ass` catches `a.s.s`, not
   `assassin`); `*word` also matches inside words. A hit is stored but shown as
   `#####`.
3. **The admin page** (LAN only): newest entries, with Hash out, Show, Hide,
   Delete and Rename, and the word list to edit (saving it re-checks names).
   The same from a shell: `xlinus-scores admin list`, `admin hash 42`,
   `admin rename 42 dennis`.
4. **Pre-moderation**, if ever needed: `XS_MODERATION=pre` shows every new name
   as `#####` until approved.

The word list is not in this repository. `scripts/build-server.sh` copies a
starter list into the image when `XS_SEED` names one; the server copies it to
`/data` on first start, and it is edited on the admin page after that.

## Fake scores

Anyone can send any number from a browser, so the server only takes scores that
look like a real game (`src/limits.rs`, checked against the game's rules by the
game's tests): one score per run token, a token is signed and good for 12 hours,
the game must have lasted long enough for the level it claims, and the score must
be under a generous ceiling for that level. One sender may send 12 scores an
hour, everyone together 600, and nginx limits `/api/` to 30 requests a minute
per visitor. What slips through gets deleted on the admin page.

## What is stored

For each score: the handle, the score, the level, the time, and a sender tag: a
hash of the IP address with a key that changes every day, used only for rate
limits and to spot a flood on the admin page. The address itself is not stored,
and there are no cookies or accounts. To have an entry removed, open an issue at
<https://github.com/apjapj/xlinus/issues> or write to maintainer@slonik.vip.

## Settings

| Variable | Default | What |
| --- | --- | --- |
| `XS_DATA` | `/data` | Where `store.json`, `blocklist.txt` and the signing `key` live |
| `XS_PUBLIC_ADDR` | `0.0.0.0:8000` | The API, for nginx only |
| `XS_ADMIN_ADDR` | `0.0.0.0:8001` | The admin page |
| `XS_ADMIN_USER` | `admin` | |
| `XS_ADMIN_PASSWORD` | (empty) | Empty turns the admin side off |
| `XS_MODERATION` | `post` | `pre` holds new names until approved |
| `XS_SEED_BLOCKLIST` | `/app/blocklist-seed.txt` | Starter word list, used once |

## Build and test

```sh
cd server && cargo test
rustup target add x86_64-unknown-linux-musl
XS_SEED=/path/to/words.txt ./scripts/build-server.sh   # dist/server/xlinus-scores, static
```

The container runs the static binary as a non-root user on a read-only root
filesystem, with `/data` as its only writable place. It must be reachable from
the nginx container as `xlinus-scores:8000`, and its admin port must never be
published to the internet.
