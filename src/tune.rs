//! The tune itself: patterns, instruments and the mixes, rendered to samples.
//! No playback and no macroquad here: the game compiles this file inside
//! `music` (which plays it through macroquad), and the avatar maker
//! (`avatars/`) compiles it too and plays it with Web Audio. Each supplies
//! `RATE` from its parent module.

use super::RATE;

pub(crate) const BPM: f32 = 150.0;
pub(crate) const STEPS_PER_BAR: usize = 16;
pub(crate) const BARS: usize = 16;
pub(crate) const TOTAL_STEPS: usize = BARS * STEPS_PER_BAR;

/// Exact samples per 16th-note step at 150 BPM, 22050 Hz:
/// (60 / 150 / 4) * 22050 = 2205.0 (no fractional drift at the loop boundary).
pub(crate) const SAMPLES_PER_STEP: usize = ((60.0 / BPM / 4.0) * RATE as f32) as usize;
pub(crate) const TOTAL_SAMPLES: usize = TOTAL_STEPS * SAMPLES_PER_STEP;

// ------------------------------------------------------------------ notes

const __: Option<u8> = None;

// Octave 2 (Bass)
const A1: Option<u8> = Some(33);
const AS1: Option<u8> = Some(34);
const C2: Option<u8> = Some(36);
const CS2: Option<u8> = Some(37);
const D2: Option<u8> = Some(38);
const E2: Option<u8> = Some(40);
const F2: Option<u8> = Some(41);
const G2: Option<u8> = Some(43);
const A2: Option<u8> = Some(45);
const AS2: Option<u8> = Some(46);
const C3: Option<u8> = Some(48);
const D3: Option<u8> = Some(50);

// Octave 3-5 (Arp / Lead)
const F3: Option<u8> = Some(53);
const G3: Option<u8> = Some(55);
const A3: Option<u8> = Some(57);
const AS3: Option<u8> = Some(58);
const C4: Option<u8> = Some(60);
const CS4: Option<u8> = Some(61);
const D4: Option<u8> = Some(62);
const E4: Option<u8> = Some(64);
const F4: Option<u8> = Some(65);
const G4: Option<u8> = Some(67);
const A4: Option<u8> = Some(69);
const AS4: Option<u8> = Some(70);
const C5: Option<u8> = Some(72);
const CS5: Option<u8> = Some(73);
const D5: Option<u8> = Some(74);
const E5: Option<u8> = Some(76);
const F5: Option<u8> = Some(77);
const G5: Option<u8> = Some(79);
const A5: Option<u8> = Some(81);

pub(crate) fn midi_hz(note: u8) -> f32 {
    440.0 * 2.0f32.powf((note as f32 - 69.0) / 12.0)
}

// ------------------------------------------------------------------ patterns
// 16-bar progression in D minor (resolving A7 -> Dm cleanly into bar 1):
//   Bars  1-4 : Dm  | Bb  | C   | A
//   Bars  5-8 : Dm  | F   | C   | Gm -> A
//   Bars  9-12: Dm  | Bb  | C   | Dm
//   Bars 13-16: Bb  | F   | Gm  | A (turnaround back to bar 1 Dm)

/// Channel 1: PWM Lead melody (16 bars x 16 steps).
#[rustfmt::skip]
pub(crate) const LEAD: [Option<u8>; TOTAL_STEPS] = [
    // Bar 1: Dm
    D5, __, __, A4,  D5, __, F5, __,  E5, __, D5, __,  C5, __, A4, __,
    // Bar 2: Bb
    AS4,__, __, F4,  AS4,__, D5, __,  C5, __, AS4,__,  A4, __, F4, __,
    // Bar 3: C
    C5, __, __, G4,  C5, __, E5, __,  D5, __, C5, __,  G4, __, E4, __,
    // Bar 4: A
    A4, __, __, E4,  CS5,__, E5, __,  A5, __, G5, __,  F5, __, E5, __,

    // Bar 5: Dm (soaring hook)
    F5, __, D5, __,  A5, __, F5, __,  E5, __, D5, __,  A4, __, __, __,
    // Bar 6: F
    C5, __, F5, __,  A5, __, C5, __,  G5, __, F5, __,  E5, __, C5, __,
    // Bar 7: C
    G5, __, E5, __,  C5, __, E5, __,  G5, __, F5, __,  E5, __, D5, __,
    // Bar 8: Gm -> A
    D5, __, AS4,__,  G4, __, AS4,__,  A4, __, CS5,__,  E5, __, A4, __,

    // Bar 9: Dm (driving octave theme)
    D5, D5, __, D5,  F5, __, E5, __,  D5, __, C5, __,  A4, __, __, __,
    // Bar 10: Bb
    AS4,AS4,__, AS4, D5, __, C5, __,  AS4,__, A4, __,  F4, __, __, __,
    // Bar 11: C
    C5, C5, __, C5,  E5, __, D5, __,  C5, __, G4, __,  E4, __, __, __,
    // Bar 12: Dm
    D5, __, F5, __,  A5, __, G5, __,  F5, __, E5, __,  D5, __, __, __,

    // Bar 13: Bb (heroic climb)
    D5, __, F5, __,  AS4,__, D5, __,  F5, __, G5, __,  F5, __, D5, __,
    // Bar 14: F
    C5, __, F5, __,  A5, __, G5, __,  F5, __, E5, __,  C5, __, A4, __,
    // Bar 15: Gm
    G4, __, AS4,__,  D5, __, G5, __,  F5, __, D5, __,  AS4,__, G4, __,
    // Bar 16: A (tension -> resolves to Bar 1 D5)
    A4, __, CS5,__,  E5, __, A5, __,  G5, __, E5, __,  CS5,__, E5, __,
];

/// Channel 2: Rapid-fire 16th-note arpeggio / counter-melody.
#[rustfmt::skip]
pub(crate) const ARP: [Option<u8>; TOTAL_STEPS] = [
    // Bar 1: Dm
    D4, F4, A4, D5,  A4, F4, D4, F4,  D4, F4, A4, D5,  A4, F4, D4, A4,
    // Bar 2: Bb
    AS3,D4, F4, AS4, F4, D4, AS3,D4,  AS3,D4, F4, AS4, F4, D4, AS3,F4,
    // Bar 3: C
    C4, E4, G4, C5,  G4, E4, C4, E4,  C4, E4, G4, C5,  G4, E4, C4, G4,
    // Bar 4: A
    A3, CS4,E4, A4,  E4, CS4,A3, CS4, A3, CS4,E4, A4,  E4, CS4,A3, E4,

    // Bar 5: Dm
    D4, A4, F4, D5,  A4, F4, D4, A4,  D4, A4, F4, D5,  A4, F4, D4, F4,
    // Bar 6: F
    F3, A3, C4, F4,  C4, A3, F3, A3,  F3, A3, C4, F4,  C4, A3, F3, C4,
    // Bar 7: C
    C4, G4, E4, C5,  G4, E4, C4, G4,  C4, G4, E4, C5,  G4, E4, C4, E4,
    // Bar 8: Gm -> A
    G3, AS3,D4, G4,  D4, AS3,G3, AS3, A3, CS4,E4, A4,  E4, CS4,A3, E4,

    // Bar 9: Dm
    D4, F4, A4, F4,  D4, F4, A4, D5,  D4, F4, A4, F4,  D4, F4, A4, D5,
    // Bar 10: Bb
    AS3,D4, F4, D4,  AS3,D4, F4, AS4, AS3,D4, F4, D4,  AS3,D4, F4, AS4,
    // Bar 11: C
    C4, E4, G4, E4,  C4, E4, G4, C5,  C4, E4, G4, E4,  C4, E4, G4, C5,
    // Bar 12: Dm
    D4, F4, A4, D5,  A4, F4, D4, F4,  D4, F4, A4, D5,  C5, A4, F4, D4,

    // Bar 13: Bb
    AS3,D4, F4, AS4, F4, D4, AS3,D4,  AS3,D4, F4, AS4, F4, D4, AS3,F4,
    // Bar 14: F
    F3, A3, C4, F4,  C4, A3, F3, A3,  F3, A3, C4, F4,  C4, A3, F3, C4,
    // Bar 15: Gm
    G3, AS3,D4, G4,  D4, AS3,G3, AS3, G3, AS3,D4, G4,  D4, AS3,G3, D4,
    // Bar 16: A (rising turnaround)
    A3, CS4,E4, A4,  E4, CS4,E4, A4,  CS4,E4, A4, CS5, E5, CS5,A4, E4,
];

/// Channel 3: Driving 16th-note saw/triangle bassline.
#[rustfmt::skip]
pub(crate) const BASS: [Option<u8>; TOTAL_STEPS] = [
    // Bar 1: Dm
    D2, __, D2, D3,  D2, __, D2, D3,  D2, __, D2, D3,  C2, __, D2, D3,
    // Bar 2: Bb
    AS1,__, AS1,AS2, AS1,__, AS1,AS2, AS1,__, AS1,AS2, A1, __, AS1,AS2,
    // Bar 3: C
    C2, __, C2, C3,  C2, __, C2, C3,  C2, __, C2, C3,  G2, __, C2, C3,
    // Bar 4: A
    A1, __, A1, A2,  A1, __, A1, A2,  A1, __, A1, A2,  E2, __, G2, A2,

    // Bar 5: Dm
    D2, __, D2, D3,  D2, __, D2, D3,  D2, __, D2, D3,  D2, __, E2, F2,
    // Bar 6: F
    F2, __, F2, F3,  F2, __, F2, F3,  F2, __, F2, F3,  F2, __, E2, D2,
    // Bar 7: C
    C2, __, C2, C3,  C2, __, C2, C3,  C2, __, C2, C3,  C2, __, D2, E2,
    // Bar 8: Gm -> A
    G2, __, G2, G3,  G2, __, G2, G3,  A1, __, A1, A2,  A1, __, G2, A2,

    // Bar 9: Dm
    D2, D2, D3, D2,  D2, D2, D3, D2,  D2, D2, D3, D2,  C2, D2, E2, F2,
    // Bar 10: Bb
    AS1,AS1,AS2,AS1, AS1,AS1,AS2,AS1, AS1,AS1,AS2,AS1, AS1,C2, D2, E2,
    // Bar 11: C
    C2, C2, C3, C2,  C2, C2, C3, C2,  C2, C2, C3, C2,  G2, F2, E2, D2,
    // Bar 12: Dm
    D2, D2, D3, D2,  D2, D2, D3, D2,  D2, __, A2, __,  F2, __, D2, __,

    // Bar 13: Bb
    AS1,__, AS1,AS2, AS1,__, AS1,AS2, AS1,__, AS1,AS2, AS1,__, C2, D2,
    // Bar 14: F
    F2, __, F2, F3,  F2, __, F2, F3,  F2, __, F2, F3,  E2, __, F2, G2,
    // Bar 15: Gm
    G2, __, G2, G3,  G2, __, G2, G3,  G2, __, G2, G3,  G2, __, F2, E2,
    // Bar 16: A turnaround
    A1, __, A1, A2,  A1, __, A1, A2,  A1, A2, A1, A2,  A1, __, C2, CS2,
];

/// Channel 4: 4-beat pattern repeated with fills every 4th bar.
pub(crate) const DRUM_MAIN: &[u8; 16] = b"KHSHKHSHKHSHKHSO";
pub(crate) const DRUM_FILL: &[u8; 16] = b"KHSHKHSHKHSSKSSS";

// ------------------------------------------------------------------ synthesis

pub(crate) fn pulse(phase: f32, duty: f32) -> f32 {
    if phase.fract() < duty {
        1.0
    } else {
        -1.0
    }
}

pub(crate) fn saw(phase: f32) -> f32 {
    phase.fract() * 2.0 - 1.0
}

pub(crate) fn tri(phase: f32) -> f32 {
    let p = phase.fract();
    if p < 0.5 {
        p * 4.0 - 1.0
    } else {
        3.0 - p * 4.0
    }
}

/// Renders the full 16-bar seamless loop into PCM samples in `-1.0..=1.0`.
pub(crate) fn render_samples(track: Track) -> Vec<f32> {
    let mut out = vec![0.0f32; TOTAL_SAMPLES];
    let mut seed = 0x1994_c0deu32;
    let mut noise = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };

    let mut lead_phase = 0.0f32;
    let mut arp_phase = 0.0f32;
    let mut bass_phase = 0.0f32;
    let mut kick_phase = 0.0f32;

    let mut lead_hz = 0.0f32;
    let mut arp_hz = 0.0f32;
    let mut bass_hz = 0.0f32;

    let mut lead_age = 1.0f32;
    let mut arp_age = 1.0f32;
    let mut bass_age = 1.0f32;
    let mut kick_age = 1.0f32;
    let mut snare_age = 1.0f32;
    let mut hat_age = 1.0f32;
    let mut hat_open = false;
    let mut hat_prev = 0.0f32;

    let dt = 1.0 / RATE as f32;
    let high = track == Track::Intense;
    let menu = track == Track::Menu;

    for step in 0..TOTAL_STEPS {
        if let Some(n) = LEAD[step] {
            lead_hz = midi_hz(n);
            lead_age = 0.0;
        }
        if let Some(n) = ARP[step] {
            arp_hz = midi_hz(n);
            arp_age = 0.0;
        }
        if let Some(n) = BASS[step] {
            bass_hz = midi_hz(n);
            bass_age = 0.0;
        }

        let bar = step / STEPS_PER_BAR;
        let pat = if bar % 4 == 3 { DRUM_FILL } else { DRUM_MAIN };
        match pat[step % STEPS_PER_BAR] {
            b'K' => {
                kick_age = 0.0;
                kick_phase = 0.0;
            }
            b'S' => snare_age = 0.0,
            b'H' => {
                hat_age = 0.0;
                hat_open = false;
            }
            b'O' => {
                hat_age = 0.0;
                hat_open = true;
            }
            _ => {}
        }

        for i in 0..SAMPLES_PER_STEP {
            let idx = step * SAMPLES_PER_STEP + i;
            let t = idx as f32 * dt;

            // 1. Lead: PWM square wave with subtle vibrato on sustained notes.
            let mut s_lead = 0.0f32;
            if lead_hz > 0.0 && !menu {
                let env = (-lead_age * 7.0).exp();
                let duty = 0.5 + 0.22 * (t * 2.2 * std::f32::consts::TAU).sin();
                let vib = if lead_age > 0.08 {
                    1.0 + 0.004 * (t * 6.0 * std::f32::consts::TAU).sin()
                } else {
                    1.0
                };
                lead_phase = (lead_phase + lead_hz * vib * dt).fract();
                s_lead = pulse(lead_phase, duty) * env * 0.24;
            }

            // 2. Counter-melody / Arp: warm triangle+sine on menu, crisp pulse at high intensity.
            let mut s_arp = 0.0f32;
            if arp_hz > 0.0 {
                arp_phase = (arp_phase + arp_hz * dt).fract();
                if menu {
                    let env = (-arp_age * 9.0).exp();
                    let wave = tri(arp_phase) * 0.65 + (arp_phase * std::f32::consts::TAU).sin() * 0.35;
                    s_arp = wave * env * 0.16;
                } else {
                    let env = (-arp_age * 14.0).exp();
                    let wave = if high { pulse(arp_phase, 0.25) } else { tri(arp_phase) };
                    s_arp = wave * env * (if high { 0.20 } else { 0.18 });
                }
            }

            // 3. Bass: smooth round bass on menu, punchy saw + triangle hybrid in game.
            let mut s_bass = 0.0f32;
            if bass_hz > 0.0 {
                bass_phase = (bass_phase + bass_hz * dt).fract();
                if menu {
                    let env = (-bass_age * 8.5).exp();
                    let wave = tri(bass_phase) * 0.65 + (bass_phase * std::f32::consts::TAU).sin() * 0.35;
                    s_bass = wave * env * 0.22;
                } else {
                    let env = (-bass_age * 11.0).exp();
                    s_bass = (saw(bass_phase) * 0.55 + tri(bass_phase) * 0.45) * env * 0.34;
                }
            }

            // 4. Percussion: pitch-envelope kick, noise snare, crisp hi-hat.
            let mut s_drum = 0.0f32;
            if kick_age < 0.16 {
                if menu {
                    let k_freq = 48.0 + 90.0 * (-kick_age * 40.0).exp();
                    kick_phase = (kick_phase + k_freq * dt).fract();
                    s_drum += (kick_phase * std::f32::consts::TAU).sin() * (-kick_age * 20.0).exp() * 0.24;
                } else {
                    let k_freq = 48.0 + 130.0 * (-kick_age * 36.0).exp();
                    kick_phase = (kick_phase + k_freq * dt).fract();
                    s_drum += (kick_phase * std::f32::consts::TAU).sin() * (-kick_age * 18.0).exp() * 0.42;
                }
            }
            if snare_age < 0.14 && !menu {
                s_drum += noise() * (-snare_age * 24.0).exp() * 0.24;
            }
            let hat_len = if hat_open { 0.12 } else { 0.045 };
            if hat_age < hat_len {
                let decay = if hat_open { 22.0 } else { 65.0 };
                if menu {
                    let raw = noise();
                    let hp = (raw - hat_prev) * 0.5;
                    hat_prev = raw;
                    s_drum += hp * (-hat_age * decay).exp() * 0.08;
                } else {
                    s_drum += noise() * (-hat_age * decay).exp() * 0.11;
                }
            }

            out[idx] = (s_lead + s_arp + s_bass + s_drum).clamp(-0.98, 0.98);

            lead_age += dt;
            arp_age += dt;
            bass_age += dt;
            kick_age += dt;
            snare_age += dt;
            hat_age += dt;
        }
    }

    // Tiny 3 ms edge fade so the loop boundary never clicks.
    let fade = (0.003 * RATE as f32) as usize;
    for k in 0..fade {
        let g = k as f32 / fade as f32;
        out[k] *= g;
        out[TOTAL_SAMPLES - 1 - k] *= g;
    }

    out
}

/// Which loop is playing. All three are mixes of the same 16 bars.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Track {
    /// Menu: no lead and no snare, just the band ticking over.
    Menu,
    Game,
    /// Level 5 and up: a harsher narrow-pulse arpeggio.
    Intense,
}

impl Track {
    pub(crate) fn for_level(level: u32) -> Track {
        if level >= 5 {
            Track::Intense
        } else {
            Track::Game
        }
    }
}
