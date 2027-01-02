//! World Machine's sound, as a pure render graph: the harbour's landscape,
//! its music following the hour note by note, everyone's babble and a noise
//! for everything that happens, mixed in stereo into a buffer. Nothing here
//! touches a sound device or a file; the app feeds the graph to its output,
//! and tests render it into memory.
//!
//! It is presentation only, like the picture: nothing a World records
//! depends on it, and replay never needs it. The same seed and the same
//! commands always render the same samples.
//!
//! The mix has four channels: music, the landscape, voices and noises.
//! [`Engine::apply`] takes a [`Command`]; [`Engine::render`] fills
//! interleaved stereo samples.

#![forbid(unsafe_code)]

mod babble;
mod dsp;
mod effects;
mod landscape;
mod music;
mod tune;
mod voices;
mod wav;

pub use babble::{babble, voice, Voice};
pub use effects::{effect, EFFECTS};
pub use landscape::{beds, daylight, Bed};
pub use music::{layers, Layers};
pub use tune::{motif, pentatonic, phrase, root, Motif, Palette, Tune};
pub use wav::wav;

use dsp::{pan, Room, Smoother};
use voices::{Bus, Pool, Tone, BUSES};

/// The sample rate tests render at, and the one the app asks for first.
pub const RATE: u32 = 48_000;

/// How many frames the app asks the device for in each callback: 5.3 ms
/// at 48 kHz. An act waits at most one callback to be heard, plus one
/// callback in flight to the device.
pub const BUFFER_FRAMES: u32 = 256;

/// The graph renders in slices this many frames long; the music and the
/// landscape change their settings once a slice.
const SLICE: usize = 16;

/// The sky, as far as the sound cares.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum Sky {
    #[default]
    Clear,
    Cloudy,
    Snow,
}

/// Everything the sound follows about the World in front.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub tune: Tune,
    /// The hour on the player's clock, 0 to 24, with its minutes.
    pub hour: f32,
    pub sky: Sky,
    /// There is music to gather for.
    pub festival: bool,
}

/// How loud each channel plays, as a gain: 0 is silent, and 1 is the
/// channel at full.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Levels {
    pub music: f32,
    pub ambience: f32,
    pub voices: f32,
    pub interface: f32,
}

impl Levels {
    fn gains(self) -> [f32; 4] {
        [self.music, self.ambience, self.voices, self.interface]
    }
}

/// What the app tells the graph.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// The World in front, or none: the music and landscape fade to it.
    Scene(Option<Scene>),
    /// The player's levels.
    Levels(Levels),
    /// Someone speaking: mono samples at the graph's rate, placed at
    /// `place` (-1 left to 1 right), on the voices channel.
    Say { samples: Vec<f32>, place: f32 },
    /// A noise ([`effect`]), likewise, on the interface channel.
    Noise { samples: Vec<f32>, place: f32 },
}

/// Someone's babble, or a noise, playing.
struct Said {
    noise: bool,
    samples: Vec<f32>,
    at: usize,
    left: f32,
    right: f32,
}

/// The most voices or noises played at once.
const MAX_SAID: usize = 12;

/// The whole mix.
pub struct Engine {
    rate: f32,
    clock: u64,
    seed: u64,
    notes: u64,
    scene: Option<Scene>,
    channels: [Smoother; 4],
    music: music::Music,
    land: landscape::Landscape,
    pool: Pool,
    said: Vec<Said>,
    room: Room,
    buses: [[Vec<f32>; 2]; BUSES],
    ambience: [Vec<f32>; 2],
    voices: [Vec<f32>; 2],
    noises: [Vec<f32>; 2],
    limit: f32,
    limit_release: f32,
    /// Leftover interleaved samples when a caller asks for a buffer that is
    /// not a multiple of `SLICE` frames, so output does not depend on chunking.
    pending: [f32; SLICE * 2],
    pending_at: usize,
    pending_len: usize,
}

/// How each channel is trimmed so that at a gain of 1 it is as loud as its
/// sound was when it was played from files: music peaking near 0.4, the
/// landscape near 0.35, and a babble or a noise as it was made, which is
/// mono and so is lifted by the pan's 3 dB here.
const TRIM: [f32; 4] = [
    0.45,
    0.35,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
];

/// A few milliseconds in and out of a babble, whatever its first and last
/// samples, so it can never click.
const SAY_FADE_SECONDS: f32 = 0.003;

impl Engine {
    /// A silent graph at `rate` samples a second, its choices seeded by
    /// `seed`. Nothing sounds until it has levels, and a scene or an act.
    pub fn new(rate: f32, seed: u64) -> Self {
        let rate = if rate.is_finite() && rate > 0.0 {
            rate.clamp(8_000.0, 384_000.0)
        } else {
            RATE as f32
        };
        let control = rate / SLICE as f32;
        let slice = || [vec![0.0; SLICE], vec![0.0; SLICE]];
        Self {
            rate,
            clock: 0,
            seed,
            notes: 0,
            scene: None,
            channels: std::array::from_fn(|_| Smoother::new(0.0, 0.03, control)),
            music: music::Music::new(rate, seed, control),
            land: landscape::Landscape::new(rate, seed, control),
            pool: Pool::new(40),
            said: Vec::with_capacity(MAX_SAID),
            room: Room::new(rate),
            buses: std::array::from_fn(|_| slice()),
            ambience: slice(),
            voices: slice(),
            noises: slice(),
            limit: 1.0,
            limit_release: 1.0 - dsp::decay(0.25, rate),
            pending: [0.0; SLICE * 2],
            pending_at: 0,
            pending_len: 0,
        }
    }

    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// How many frames have been rendered.
    pub fn clock(&self) -> u64 {
        self.clock
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::Scene(scene) => {
                self.music.set_scene(scene.as_ref(), self.clock);
                self.land.set_scene(scene.as_ref());
                self.scene = scene;
            }
            Command::Levels(levels) => {
                for (channel, gain) in self.channels.iter_mut().zip(levels.gains()) {
                    channel.target = if gain.is_finite() {
                        gain.clamp(0.0, 2.0)
                    } else {
                        0.0
                    };
                }
            }
            Command::Say { samples, place } => self.say(samples, place, false),
            Command::Noise { samples, place } => self.say(samples, place, true),
        }
    }

    fn say(&mut self, samples: Vec<f32>, place: f32, noise: bool) {
        // Twelve at once is a din; a thirteenth is not heard, rather than
        // cutting anyone off.
        if self.said.len() < MAX_SAID {
            let place = if place.is_finite() { place } else { 0.0 };
            let (left, right) = pan(place);
            self.said.push(Said {
                noise,
                samples,
                at: 0,
                left,
                right,
            });
        }
    }

    /// Fills `out` with interleaved stereo samples, left then right.
    pub fn render(&mut self, out: &mut [f32]) {
        let mut cursor = 0;
        let want = out.len() & !1;
        if self.pending_at < self.pending_len {
            let take = (self.pending_len - self.pending_at).min(want);
            out[..take].copy_from_slice(&self.pending[self.pending_at..self.pending_at + take]);
            self.pending_at += take;
            cursor += take;
            if self.pending_at >= self.pending_len {
                self.pending_at = 0;
                self.pending_len = 0;
            }
        }
        while cursor + SLICE * 2 <= want {
            self.render_slice(&mut out[cursor..cursor + SLICE * 2]);
            cursor += SLICE * 2;
        }
        if cursor < want {
            let mut full = [0.0_f32; SLICE * 2];
            self.render_slice(&mut full);
            let take = want - cursor;
            out[cursor..want].copy_from_slice(&full[..take]);
            self.pending[..SLICE * 2 - take].copy_from_slice(&full[take..]);
            self.pending_at = 0;
            self.pending_len = SLICE * 2 - take;
        }
    }

    /// Renders `seconds` of sound, interleaved stereo.
    pub fn render_seconds(&mut self, seconds: f32) -> Vec<f32> {
        let frames = if seconds.is_finite() && seconds > 0.0 {
            (seconds * self.rate) as usize
        } else {
            0
        };
        let mut out = vec![0.0; frames * 2];
        self.render(&mut out);
        out
    }

    fn render_slice(&mut self, out: &mut [f32]) {
        let frames = out.len() / 2;
        let until = self.clock + frames as u64;

        let (rate, seed) = (self.rate, self.seed);
        let (pool, notes) = (&mut self.pool, &mut self.notes);
        self.music.advance(until, |note| {
            *notes = notes.wrapping_add(1);
            pool.start(
                Tone::note(note, rate, seed ^ notes.wrapping_mul(0x9e37_79b9_7f4a_7c15)),
                rate,
            );
        });

        for side in self
            .buses
            .iter_mut()
            .flatten()
            .chain(self.ambience.iter_mut())
            .chain(self.voices.iter_mut())
            .chain(self.noises.iter_mut())
        {
            side[..frames].fill(0.0);
        }
        self.pool.render(&mut self.buses, frames);
        {
            let [left, right] = &mut self.ambience;
            self.land.render(&mut left[..frames], &mut right[..frames]);
        }
        let fade = (SAY_FADE_SECONDS * self.rate).max(1.0);
        let (voices, noises) = (&mut self.voices, &mut self.noises);
        self.said.retain_mut(|said| {
            let [on_left, on_right] = if said.noise {
                &mut *noises
            } else {
                &mut *voices
            };
            let length = said.samples.len();
            for frame in 0..frames {
                if said.at >= length {
                    return false;
                }
                let edge = (said.at.min(length - 1 - said.at) as f32 / fade).min(1.0);
                let value = said.samples[said.at] * edge;
                on_left[frame] += value * said.left;
                on_right[frame] += value * said.right;
                said.at += 1;
            }
            said.at < length
        });

        let [music, ambience, voices, interface] = {
            let gains = self.channels.each_mut().map(Smoother::step);
            std::array::from_fn::<f32, 4, _>(|index| gains[index] * TRIM[index])
        };
        let layers = self.music.gains.each_mut().map(Smoother::step);
        for frame in 0..frames {
            let mut dry = [0.0_f32; 2];
            let mut send = [0.0_f32; 2];
            for side in 0..2 {
                let tune = self.buses[Bus::Pad as usize][side][frame] * layers[0]
                    + self.buses[Bus::Day as usize][side][frame] * layers[1]
                    + self.buses[Bus::Evening as usize][side][frame] * layers[2]
                    + self.buses[Bus::Festival as usize][side][frame] * layers[3];
                let tune = tune * music;
                let place = self.ambience[side][frame] * ambience;
                let voice = self.voices[side][frame] * voices;
                let act = self.noises[side][frame] * interface;
                dry[side] = tune + place + voice + act;
                send[side] = tune * 0.45 + place * 0.08 + voice * 0.12 + act * 0.3;
            }
            let (wet_left, wet_right) = self.room.run(send[0], send[1]);
            let left = dry[0] + wet_left * 0.5;
            let right = dry[1] + wet_right * 0.5;
            // A gentle limiter: instant down, slow back up, so nothing
            // ever reaches full scale.
            let peak = left.abs().max(right.abs()) * self.limit;
            if peak > 0.9 {
                self.limit *= 0.9 / peak;
            } else {
                self.limit += self.limit_release * (1.0 - self.limit);
            }
            out[frame * 2] = (left * self.limit).clamp(-1.0, 1.0);
            out[frame * 2 + 1] = (right * self.limit).clamp(-1.0, 1.0);
        }
        self.clock = until;
    }

    /// How many notes are sounding.
    pub fn sounding(&self) -> usize {
        self.pool.len()
    }

    /// How loud each landscape bed plays now, in [`Bed::ALL`] order.
    pub fn bed_levels(&self) -> [f32; Bed::ALL.len()] {
        self.land.levels()
    }

    /// How loud each music layer plays now: chords, day, evening, festival.
    pub fn music_levels(&self) -> [f32; 4] {
        self.music.gains.each_ref().map(|gain| gain.value)
    }

    /// How many notes of the day layer are sounding.
    pub fn day_notes(&self) -> usize {
        self.pool.sounding(Bus::Day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_graph_is_silent() {
        let mut engine = Engine::new(RATE as f32, 1);
        // Far below anything a device can play: the filters' idle hum.
        assert!(engine
            .render_seconds(0.5)
            .iter()
            .all(|sample| sample.abs() < 1e-9));
    }

    #[test]
    fn chunk_size_does_not_change_what_is_heard() {
        let scene = Scene {
            tune: Tune::of([0x5da2cf, 0xdceadf, 0x8fb58a, 0x2f7f98, 0xfff0c4]),
            hour: 14.0,
            sky: Sky::Clear,
            festival: false,
        };
        let levels = Levels {
            music: 0.25,
            ambience: 0.35,
            voices: 0.4,
            interface: 0.4,
        };
        let render_in = |chunk_frames: usize| {
            let mut engine = Engine::new(RATE as f32, 7);
            engine.apply(Command::Levels(levels));
            engine.apply(Command::Scene(Some(scene.clone())));
            let mut out = vec![0.0; 4_410 * 2];
            for chunk in out.chunks_mut(chunk_frames * 2) {
                engine.render(chunk);
            }
            out
        };
        let a = render_in(256);
        let b = render_in(441);
        let max_diff = a
            .iter()
            .zip(&b)
            .fold(0.0_f32, |m, (x, y)| m.max((x - y).abs()));
        assert!(max_diff == 0.0, "chunk-size drift: {max_diff}");
    }

    #[test]
    fn invalid_rates_and_nans_stay_finite() {
        assert!(effect("bell", 1, f32::NAN).is_none());
        assert!(effect("bell", 1, 0.0).is_none());
        assert!(babble(1, 3, 0, -1.0).is_empty());
        let mut engine = Engine::new(f32::NAN, 3);
        engine.apply(Command::Levels(Levels {
            music: f32::NAN,
            ambience: 0.3,
            voices: 0.4,
            interface: 0.4,
        }));
        engine.apply(Command::Noise {
            samples: vec![0.1; 64],
            place: f32::NAN,
        });
        assert!(engine
            .render_seconds(0.1)
            .iter()
            .all(|sample| sample.is_finite()));
    }
}
