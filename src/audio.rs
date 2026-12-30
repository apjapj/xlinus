//! PC-speaker beeps and the modem, made at start-up as tiny WAV files.

use macroquad::audio::{load_sound_from_bytes, Sound};

use crate::bbs;

pub(crate) struct Sounds {
    pub(crate) bell: Sound,
    pub(crate) squash: Sound,
    pub(crate) infect: Sound,
    pub(crate) rescue: Sound,
    pub(crate) freeze: Sound,
    pub(crate) warn: Sound,
    pub(crate) dial: Sound,
    pub(crate) modem: Sound,
    pub(crate) trumpet: Sound,
    pub(crate) ping: Sound,
}

/// PC speaker style square-wave beeps, made at start-up as tiny WAV files.
fn wav(notes: &[(f32, f32)]) -> Vec<u8> {
    let mut data = vec![];
    for &(freq, dur) in notes {
        let n = (RATE as f32 * dur) as usize;
        for i in 0..n {
            let s = if freq <= 0.0 {
                128
            } else {
                let phase = (i as f32 * freq / RATE as f32).fract();
                let amp = 60.0 * (1.0 - i as f32 / n as f32 * 0.3);
                if phase < 0.5 {
                    (128.0 + amp) as u8
                } else {
                    (128.0 - amp) as u8
                }
            };
            data.push(s);
        }
    }
    riff(data)
}

pub(crate) const RATE: u32 = 22050;

/// Samples in -1..1 as an 8-bit WAV.
pub(crate) fn pcm(samples: &[f32]) -> Vec<u8> {
    riff(samples.iter().map(|s| (128.0 + s.clamp(-1.0, 1.0) * 100.0) as u8).collect())
}

/// Sonar ping for the last hacker of a wave: two soft, ringing sine notes, up.
fn ping_samples() -> Vec<f32> {
    let rate = RATE as f32;
    let note = |hz: f32, len: f32| -> Vec<f32> {
        (0..(rate * len) as usize)
            .map(|i| {
                let t = i as f32 / rate;
                let attack = (t / 0.004).min(1.0);
                (t * hz * std::f32::consts::TAU).sin() * attack * (-t * 9.0).exp() * 0.8
            })
            .collect()
    };
    let mut out = note(1175.0, 0.12);
    out.extend(note(1568.0, 0.42));
    let n = out.len();
    // Fade the very end to silence so the WAV doesn't click.
    for (i, s) in out.iter_mut().enumerate() {
        *s *= ((n - i) as f32 / 400.0).min(1.0);
    }
    out
}

/// The elephant's trumpet: a real recording, "Elephant voice - trumpeting" by
/// தகவலுழவன் on Wikimedia Commons, CC0. Trimmed, high-passed, faded and
/// normalised, as a mono 22 kHz WAV, which every browser can play.
const TRUMPET_WAV: &[u8] = include_bytes!("../assets/sounds/elephant-trumpet.wav");

/// `kill -9` on a teletype: a quick rattle of keys, then the heavy Return.
fn kill_samples() -> Vec<f32> {
    let rate = RATE as f32;
    let mut out = vec![0.0f32; (rate * 0.24) as usize];
    let mut seed = 0x6b69_6c6cu32; // "kill"
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    // (start in seconds, loudness, body pitch): keys, then Return lower and louder.
    let strikes = [(0.0, 0.55, 2400.0), (0.032, 0.5, 2150.0), (0.061, 0.55, 2500.0), (0.088, 0.45, 2300.0), (0.135, 0.95, 900.0)];
    for (start, loud, pitch) in strikes {
        let s0 = (start * rate) as usize;
        let len = (0.05 * rate) as usize;
        for i in 0..len.min(out.len() - s0) {
            let t = i as f32 / rate;
            // The type bar's click (noise) plus the ring of the metal (a sine).
            let click = noise() * (-t * 900.0).exp();
            let ring = (t * pitch * std::f32::consts::TAU).sin() * (-t * 120.0).exp() * 0.5;
            let thump = if pitch < 1000.0 { (t * 110.0 * std::f32::consts::TAU).sin() * (-t * 45.0).exp() * 0.7 } else { 0.0 };
            out[s0 + i] += (click + ring + thump) * loud;
        }
    }
    out.iter().map(|s| s.clamp(-1.0, 1.0)).collect()
}

fn riff(data: Vec<u8>) -> Vec<u8> {
    let rate = RATE;
    let mut out = vec![];
    out.extend(b"RIFF");
    out.extend((36 + data.len() as u32).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend(rate.to_le_bytes());
    out.extend(rate.to_le_bytes()); // byte rate
    out.extend(1u16.to_le_bytes()); // block align
    out.extend(8u16.to_le_bytes()); // bits per sample
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

pub(crate) async fn load_sounds() -> Option<Sounds> {
    Some(Sounds {
        bell: load_sound_from_bytes(&wav(&[(880.0, 0.08)])).await.ok()?,
        squash: load_sound_from_bytes(&pcm(&kill_samples())).await.ok()?,
        infect: load_sound_from_bytes(&wav(&[(220.0, 0.12), (110.0, 0.2)])).await.ok()?,
        rescue: load_sound_from_bytes(&wav(&[(523.0, 0.06), (659.0, 0.06), (784.0, 0.1)])).await.ok()?,
        freeze: load_sound_from_bytes(&wav(&[(1568.0, 0.08), (1318.0, 0.08), (1046.0, 0.08), (784.0, 0.16)])).await.ok()?,
        warn: load_sound_from_bytes(&wav(&[(440.0, 0.06), (0.0, 0.03), (440.0, 0.06)])).await.ok()?,
        dial: load_sound_from_bytes(&pcm(&bbs::dial_samples())).await.ok()?,
        modem: load_sound_from_bytes(&pcm(&bbs::handshake_samples())).await.ok()?,
        trumpet: load_sound_from_bytes(TRUMPET_WAV).await.ok()?,
        ping: load_sound_from_bytes(&pcm(&ping_samples())).await.ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_is_short_and_ends_silent() {
        let s = ping_samples();
        assert!(s.len() as f32 / RATE as f32 <= 0.6);
        assert!(s.iter().fold(0.0f32, |m, x| m.max(x.abs())) > 0.5);
        assert!(s[s.len() - 20..].iter().all(|x| x.abs() < 0.02));
    }

    #[test]
    fn trumpet_recording_is_a_short_mono_wav() {
        let w = TRUMPET_WAV;
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..16], b"WAVEfmt ");
        let u16_at = |i: usize| u16::from_le_bytes([w[i], w[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([w[i], w[i + 1], w[i + 2], w[i + 3]]);
        assert_eq!(u16_at(20), 1, "PCM");
        assert_eq!(u16_at(22), 1, "mono");
        assert_eq!(u32_at(24), 22050);
        assert_eq!(u16_at(34), 16);
        let secs = (w.len() - 44) as f32 / (22050.0 * 2.0);
        assert!((0.5..=1.5).contains(&secs), "{secs} s");
    }

    #[test]
    fn kill_sound_is_short_loud_and_silent_at_the_end() {
        let s = kill_samples();
        assert!(s.len() as f32 / RATE as f32 <= 0.25, "a squash must not drag on");
        let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.4, "peak {peak}");
        let tail = s[s.len() - 200..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(tail < 0.02, "it ends in silence, no click: {tail}");
    }
}
