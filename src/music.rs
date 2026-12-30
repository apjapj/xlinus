//! 1994 demoscene / Amiga MOD / SB16 chiptune soundtrack for xLinus.
//!
//! Zero external dependencies: synthesizes a 16-bar loop at 150 BPM in pure
//! Rust and hands the pre-rendered 8-bit WAV to macroquad's audio backend,
//! which works identically on Linux, Windows, macOS, and WASM.
//!
//! Pattern format (tracker-style, 16 steps = 1 bar of 4/4 in 16th notes):
//! - a note constant (`D2`, `AS4` for A#4, ...) starts that MIDI note;
//! - `__` starts nothing, so the last note rings on and decays.
//! - Drums use characters: `'K'` kick, `'S'` snare, `'H'` closed hat, `'O'` open hat.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

use crate::audio::{pcm, RATE};

// The tune lives in tune.rs, shared with the avatar maker.
#[path = "tune.rs"]
mod tune;
pub(crate) use tune::*;

// ------------------------------------------------------------------ engine

/// Cross-platform BGM player using macroquad's audio backend (native + WASM).
/// Changing track: the old loop fades out, then the new one fades in from
/// the top. One after the other, not overlapped: the tracks run at
/// different speeds, and two tempos at once sound like a stumble.
const FADE_OUT: f32 = 0.5;
const FADE_IN: f32 = 0.35;
const MUSIC_VOLUME: f32 = 0.22;

/// What the fader wants done to the actual sounds.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cmd {
    Start(Track),
    Stop(Track),
    /// Set a track's volume, as a fraction of full music volume.
    Gain(Track, f32),
}

/// The fading logic on its own, without any sound, so tests can drive it.
#[derive(Default)]
struct Fader {
    /// The track playing (or fading in), and how far up it is (0 to 1).
    current: Option<(Track, f32)>,
    /// The track fading out, and how loud it still is.
    leaving: Option<(Track, f32)>,
    /// Waiting for the old track to finish fading out.
    next: Option<Track>,
}

impl Fader {
    fn play(&mut self, track: Track) -> Vec<Cmd> {
        if self.current.map(|c| c.0) == Some(track) || self.next == Some(track) {
            return vec![];
        }
        let mut cmds = vec![];
        if let Some(cur) = self.current.take() {
            // Already fading something out? Cut that one; this one leaves now.
            if let Some((old, _)) = self.leaving.replace(cur) {
                cmds.push(Cmd::Stop(old));
            }
        }
        self.next = Some(track);
        if self.leaving.is_none() {
            cmds.extend(self.start_next());
        }
        cmds
    }

    fn start_next(&mut self) -> Vec<Cmd> {
        match self.next.take() {
            Some(t) => {
                self.current = Some((t, 0.0));
                vec![Cmd::Start(t), Cmd::Gain(t, 0.0)]
            }
            None => vec![],
        }
    }

    fn step(&mut self, dt: f32) -> Vec<Cmd> {
        let mut cmds = vec![];
        if let Some((t, g)) = &mut self.leaving {
            *g -= dt / FADE_OUT;
            if *g <= 0.0 {
                cmds.push(Cmd::Stop(*t));
                self.leaving = None;
                cmds.extend(self.start_next());
            } else {
                cmds.push(Cmd::Gain(*t, *g));
            }
        }
        if let Some((t, g)) = &mut self.current {
            if *g < 1.0 {
                *g = (*g + dt / FADE_IN).min(1.0);
                cmds.push(Cmd::Gain(*t, *g));
            }
        }
        cmds
    }

    /// Everything stops at once (game over).
    fn stop(&mut self) -> Vec<Cmd> {
        self.next = None;
        [self.current.take(), self.leaving.take()].into_iter().flatten().map(|(t, _)| Cmd::Stop(t)).collect()
    }

    fn gains(&self) -> Vec<Cmd> {
        [self.current, self.leaving].into_iter().flatten().map(|(t, g)| Cmd::Gain(t, g)).collect()
    }
}

pub(crate) struct AudioEngine {
    menu: Sound,
    game: Sound,
    intense: Sound,
    fader: Fader,
    paused: bool,
    muted: bool,
}

impl AudioEngine {
    pub(crate) async fn new() -> Option<Self> {
        let menu = load_sound_from_bytes(&pcm(&render_samples(Track::Menu))).await.ok()?;
        let game = load_sound_from_bytes(&pcm(&render_samples(Track::Game))).await.ok()?;
        let intense = load_sound_from_bytes(&pcm(&render_samples(Track::Intense))).await.ok()?;
        Some(AudioEngine { menu, game, intense, fader: Fader::default(), paused: false, muted: false })
    }

    fn sound(&self, track: Track) -> &Sound {
        match track {
            Track::Menu => &self.menu,
            Track::Game => &self.game,
            Track::Intense => &self.intense,
        }
    }

    fn volume(&self) -> f32 {
        if self.muted || self.paused {
            0.0
        } else {
            MUSIC_VOLUME
        }
    }

    fn apply(&self, cmds: Vec<Cmd>) {
        for c in cmds {
            match c {
                Cmd::Start(t) => play_sound(self.sound(t), PlaySoundParams { looped: true, volume: 0.0 }),
                Cmd::Stop(t) => stop_sound(self.sound(t)),
                Cmd::Gain(t, g) => set_sound_volume(self.sound(t), self.volume() * g),
            }
        }
    }

    /// Switches to `track`, fading the old one out and this one in. Cheap to
    /// call every frame: does nothing if `track` is already playing.
    pub(crate) fn play(&mut self, track: Track) {
        self.paused = false;
        let cmds = self.fader.play(track);
        self.apply(cmds);
    }

    /// Moves the fades along; call once a frame.
    pub(crate) fn update(&mut self, dt: f32) {
        let cmds = self.fader.step(dt);
        self.apply(cmds);
    }

    /// Stops the music at once; the next `play` starts from the top.
    pub(crate) fn stop(&mut self) {
        let cmds = self.fader.stop();
        self.apply(cmds);
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.apply(self.fader.gains());
    }

    pub(crate) fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.apply(self.fader.gains());
    }
}

// ------------------------------------------------------------------ tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_length_is_exact_at_150_bpm() {
        assert_eq!(SAMPLES_PER_STEP, 2205);
        assert_eq!(TOTAL_SAMPLES, 564_480);
    }

    #[test]
    fn rendered_bgm_is_audible_and_seamless() {
        for track in [Track::Menu, Track::Game, Track::Intense] {
            let samples = render_samples(track);
            assert_eq!(samples.len(), TOTAL_SAMPLES);
            let peak = samples.iter().fold(0.0f32, |m, &s| m.max(s.abs()));
            assert!(peak > 0.2 && peak <= 1.0, "peak={peak}");
            let seam = (samples[TOTAL_SAMPLES - 1] - samples[0]).abs();
            assert!(seam < 0.05, "loop seam jump too large: {seam}");
        }
    }

    #[test]
    fn the_menu_mix_is_lighter_than_the_game_mix() {
        let rms = |s: Vec<f32>| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        let (menu, game) = (rms(render_samples(Track::Menu)), rms(render_samples(Track::Game)));
        assert!(menu < game * 0.9 && menu > game * 0.3, "menu {menu} game {game}");
        assert_eq!(Track::for_level(4), Track::Game);
        assert_eq!(Track::for_level(5), Track::Intense);
    }

    #[test]
    fn bass_stays_in_the_bass() {
        for n in BASS.iter().flatten() {
            assert!((33..=55).contains(n), "bass note {n} out of register");
        }
    }

    #[test]
    fn changing_track_fades_out_then_in() {
        let mut f = Fader::default();
        assert_eq!(f.play(Track::Game), vec![Cmd::Start(Track::Game), Cmd::Gain(Track::Game, 0.0)]);
        for _ in 0..30 {
            f.step(1.0 / 60.0);
        }
        assert_eq!(f.current, Some((Track::Game, 1.0)), "faded in");
        assert!(f.play(Track::Game).is_empty(), "already playing");
        // Level 5: the old loop fades out first; the new one waits.
        assert!(f.play(Track::Intense).is_empty());
        assert!(f.current.is_none() && f.next == Some(Track::Intense));
        let mut started_at = None;
        for k in 1..=60 {
            let cmds = f.step(1.0 / 60.0);
            if cmds.contains(&Cmd::Stop(Track::Game)) {
                assert!(cmds.contains(&Cmd::Start(Track::Intense)), "starts as the old one stops");
                started_at = Some(k);
            }
        }
        let k = started_at.expect("switched");
        assert!((29..=31).contains(&k), "after about FADE_OUT: frame {k}");
        assert_eq!(f.current, Some((Track::Intense, 1.0)));
        assert!(f.leaving.is_none());
    }

    #[test]
    fn stop_cuts_everything_at_once() {
        let mut f = Fader::default();
        f.play(Track::Game);
        f.step(0.5);
        f.play(Track::Intense);
        let cmds = f.stop();
        assert_eq!(cmds, vec![Cmd::Stop(Track::Game)]);
        assert!(f.current.is_none() && f.leaving.is_none() && f.next.is_none());
        assert!(f.step(0.1).is_empty());
    }
}

