//! The cues of the original (KBSOUND.PAS and the beeps in KB2.PAS): a PC speaker
//! playing square waves, rendered to WAV in memory.

use crate::rules::Cue;
use quad_snd::{AudioContext, PlaySoundParams, Sound};
use std::collections::HashMap;

const RATE: u32 = 44_100;
/// Of the ten steps of the settings the fifth is the usual one.
const VOLUME_STEP: f32 = 0.07;
const AMPLITUDE: f32 = 0.45 * i16::MAX as f32;
/// Turbo Pascal's `Sound` ignores anything lower.
const LOWEST_HZ: u16 = 19;
/// The original takes this long to draw one step of a fallen troop.
pub const FALL_STEP_MS: u32 = 30;

/// Frequency (0 is silence) and duration in milliseconds.
type Tone = (u16, u32);

/// How many steps a troop in this column takes to leave the field.
pub fn fall_steps(column: i32) -> u32 {
    let columns = if column > 2 { column } else { 5 - column };
    (columns.clamp(0, 5) * 3) as u32
}

fn fall_tones(column: i32) -> Vec<Tone> {
    (1..=fall_steps(column)).map(|i| (i as u16 * 10, FALL_STEP_MS)).collect()
}

fn tones(cue: Cue) -> Vec<Tone> {
    let with_gaps = |tone: Tone, gap: u32, times: usize| [tone, (0, gap)].repeat(times);
    match cue {
        Cue::Victory => [
            vec![(524, 300), (660, 150), (784, 150)],
            with_gaps((1048, 60), 15, 8),
            with_gaps((1168, 60), 15, 8),
            vec![(1320, 300), (1168, 300), (1048, 150), (784, 150), (1048, 150)],
        ]
        .concat(),
        Cue::Coins(hz) => with_gaps((hz, 40), 10, 5),
        Cue::Raise => vec![
            (392, 500),
            (440, 240),
            (0, 10),
            (440, 240),
            (0, 10),
            (392, 375),
            (330, 125),
            (262, 240),
        ],
        Cue::Tunnel => (1..=50).map(|i| (i * 50, 2)).collect(),
        Cue::Purchase(hz) => vec![(hz, 100)],
        // A silent instant between the steps restarts the wave, as `NoSound` does.
        Cue::Magic => (10..=500).rev().flat_map(|hz| [(hz, 2), (0, 0)]).collect(),
        Cue::Hit => vec![(3000, 40)],
        Cue::Defeat => [with_gaps((220, 350), 25, 3), vec![(175, 1500)]].concat(),
        Cue::Step => vec![(600, 2)],
        Cue::Blocked => vec![(200, 30)],
    }
}

/// A square wave as the speaker would give it. Every sample averages several
/// points, which softens the harshest overtones of high notes.
fn samples(tones: &[Tone]) -> Vec<i16> {
    const POINTS: u32 = 8;
    let mut out = vec![];
    let mut phase = 0.0f64;
    let mut elapsed = 0;
    for &(hz, ms) in tones {
        // Rounded over the whole sound, so that short steps do not drift.
        elapsed += ms;
        let end = (elapsed as u64 * RATE as u64 / 1000) as usize;
        let count = end.saturating_sub(out.len());
        if hz < LOWEST_HZ || hz as u32 >= RATE / 2 {
            phase = 0.0;
            out.extend(std::iter::repeat_n(0, count));
            continue;
        }
        let step = hz as f64 / (RATE * POINTS) as f64;
        for _ in 0..count {
            let mut sum = 0.0;
            for _ in 0..POINTS {
                sum += if phase < 0.5 { 1.0 } else { -1.0 };
                phase = (phase + step).fract();
            }
            out.push((sum / POINTS as f32 * AMPLITUDE) as i16);
        }
    }
    out
}

fn wav(samples: &[i16]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    // PCM, one channel.
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    out.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    out
}

/// Opens the way to the speakers. On a Mac without a sound device the library
/// panics here, and the game goes on in silence. On the other systems only its own
/// thread ends. So the sound is not left to macroquad, which starts it unguarded.
fn open(library: impl FnOnce() -> AudioContext + std::panic::UnwindSafe) -> Option<AudioContext> {
    let device = std::panic::catch_unwind(library).ok();
    if device.is_none() {
        eprintln!("There is no sound device, the game stays silent.");
    }
    device
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Cue(Cue),
    /// A troop falls out of this column.
    Fall(i32),
}

pub struct Sounds {
    pub on: bool,
    /// 1 to 10.
    pub volume: u8,
    /// None without a sound device.
    device: Option<AudioContext>,
    cache: HashMap<Key, Sound>,
}

impl Sounds {
    pub fn load() -> Sounds {
        let mut sounds = Sounds { on: true, volume: 5, device: open(AudioContext::new), cache: HashMap::new() };
        // The pitch of coins and purchases is only known when they are played.
        for cue in [
            Cue::Victory,
            Cue::Raise,
            Cue::Tunnel,
            Cue::Magic,
            Cue::Hit,
            Cue::Defeat,
            Cue::Step,
            Cue::Blocked,
        ] {
            sounds.ready(Key::Cue(cue), || tones(cue));
        }
        sounds
    }

    pub fn play(&mut self, cue: Cue) {
        self.start(Key::Cue(cue), || tones(cue));
    }

    /// The rising tone of a troop leaving the field from a column
    /// (`RemoveFallenUnit`).
    pub fn play_fall(&mut self, column: i32) {
        self.start(Key::Fall(column), || fall_tones(column));
    }

    fn start(&mut self, key: Key, tones: impl FnOnce() -> Vec<Tone>) {
        if !self.on {
            return;
        }
        let volume = self.volume as f32 * VOLUME_STEP;
        if let Some((sound, device)) = self.ready(key, tones) {
            sound.play(device, PlaySoundParams { looped: false, volume });
        }
    }

    /// A sound, made when it is needed for the first time.
    fn ready(&mut self, key: Key, tones: impl FnOnce() -> Vec<Tone>) -> Option<(&Sound, &mut AudioContext)> {
        let device = self.device.as_mut()?;
        let make = || Sound::load(device, &wav(&samples(&tones())));
        let sound = self.cache.entry(key).or_insert_with(make);
        Some((sound, device))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn milliseconds(samples: &[i16]) -> usize {
        (samples.len() * 1000 + RATE as usize / 2) / RATE as usize
    }

    #[test]
    fn cues_last_as_long_as_in_the_original() {
        assert_eq!(milliseconds(&samples(&tones(Cue::Victory))), 2850);
        assert_eq!(milliseconds(&samples(&tones(Cue::Coins(500)))), 250);
        assert_eq!(milliseconds(&samples(&tones(Cue::Magic))), 982);
        assert_eq!(milliseconds(&samples(&tones(Cue::Defeat))), 2625);
    }

    #[test]
    fn the_wave_is_square_and_has_the_pitch() {
        let wave = samples(&[(441, 1000)]);
        let rises = wave.windows(2).filter(|w| w[0] <= 0 && w[1] > 0).count();
        assert!((439..=442).contains(&rises), "{rises}");
        let top = wave.iter().filter(|s| s.unsigned_abs() > 14_000).count();
        assert!(top > wave.len() * 9 / 10);
        assert!(samples(&[(0, 5), (10, 5), (30_000, 5)]).iter().all(|&s| s == 0));
    }

    #[test]
    fn a_fallen_troop_rises_in_tone_towards_the_far_edge() {
        assert_eq!((fall_steps(0), fall_steps(2), fall_steps(3), fall_steps(5)), (15, 9, 9, 15));
        assert_eq!(fall_tones(5).last(), Some(&(150, FALL_STEP_MS)));
        assert_eq!(wav(&samples(&tones(Cue::Hit))).len(), 44 + 1764 * 2);
    }

    #[test]
    fn without_a_sound_device_the_game_is_silent() {
        let device = open(|| panic!("as the library does"));
        assert!(device.is_none());
        let mut sounds = Sounds { on: true, volume: 5, device, cache: HashMap::new() };
        sounds.play(Cue::Hit);
        sounds.play_fall(3);
        assert!(sounds.cache.is_empty());
    }

    /// Run it where there is no sound: on a build server, or in a sandbox.
    #[test]
    #[ignore = "opens the sound device"]
    fn the_real_device_never_stops_the_game() {
        let mut sounds = Sounds::load();
        println!("sound device: {}", sounds.device.is_some());
        sounds.volume = 0;
        sounds.play(Cue::Hit);
        std::thread::sleep(std::time::Duration::from_millis(300));
        sounds.play(Cue::Step);
    }
}
