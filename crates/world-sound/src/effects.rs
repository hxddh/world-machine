//! The noises of things: a splash, a sneeze, a church bell, a whale. Each
//! is made from sines and filtered noise when it is asked for, and no two
//! playings are quite alike.

use crate::dsp::{midi, sine, Dice, OnePole, Svf};

/// Everything there is a noise for.
pub const EFFECTS: [&str; 24] = [
    "thud", "splash", "squawk", "boom", "bell", "drum", "piano", "click", "whale", "bleat", "pop",
    "crash", "creak", "tick", "chime", "whoosh", "buzz", "sneeze", "snore", "horn", "lift", "page",
    "shutter", "wave",
];

/// `name`'s noise as mono samples at `rate`, or none if there is no such
/// noise. `variation` moves its pitch and its grain a little.
pub fn effect(name: &str, variation: u32, rate: f32) -> Option<Vec<f32>> {
    if !rate.is_finite() || rate <= 0.0 {
        return None;
    }
    let seed = name.bytes().fold(u64::from(variation) + 1, |seed, byte| {
        seed.wrapping_mul(31).wrapping_add(u64::from(byte))
    });
    let mut dice = Dice::new(seed);
    // A few percent up or down, so nothing repeats exactly.
    let bend = 1.0 + (dice.unit() - 0.5) * 0.06;
    let mut make = Maker {
        rate,
        bend,
        dice,
        out: Vec::new(),
    };
    let m = &mut make;
    let peak = match name {
        "thud" => {
            m.sweep(0.0, 0.22, 130.0, 48.0, 1.0, 0.06);
            m.noise(0.0, 0.05, 900.0, 500.0, 0.8, 0.5, 0.015);
            0.5
        }
        "drum" => {
            m.sweep(0.0, 0.4, 190.0, 88.0, 1.0, 0.11);
            m.noise(0.0, 0.08, 1800.0, 900.0, 0.7, 0.35, 0.02);
            0.5
        }
        "boom" => {
            m.sweep(0.0, 1.5, 95.0, 30.0, 1.0, 0.4);
            m.noise(0.0, 1.3, 700.0, 90.0, 0.6, 1.0, 0.3);
            0.6
        }
        "splash" => {
            m.noise(0.0, 0.8, 1500.0, 600.0, 0.6, 1.0, 0.22);
            m.noise(0.05, 0.6, 4200.0, 2200.0, 0.8, 0.4, 0.16);
            for drop in 0..5 {
                let at = 0.22 + drop as f32 * 0.09 + m.dice.unit() * 0.05;
                let low = m.dice.range(500.0, 1100.0);
                m.sweep(at, 0.07, low, low * 1.8, 0.18, 0.025);
            }
            0.42
        }
        "squawk" => {
            for (at, long) in [(0.0, 0.17), (0.22, 0.26)] {
                m.voice(at, long, 860.0, 620.0, 5, 0.6, 30.0, 0.12);
                m.noise(at, long, 2600.0, 1800.0, 2.0, 0.22, long * 0.6);
            }
            0.32
        }
        "bell" => {
            for (partial, much, ring) in [
                (0.5, 0.5, 1.4),
                (1.0, 1.0, 1.1),
                (1.19, 0.5, 0.8),
                (1.5, 0.3, 0.6),
                (2.0, 0.6, 0.5),
                (2.74, 0.25, 0.3),
                (4.1, 0.15, 0.15),
            ] {
                m.ring(0.0, 2.6, 392.0 * partial, much, ring);
            }
            0.4
        }
        "chime" => {
            for (step, note) in [76.0, 81.0, 88.0].into_iter().enumerate() {
                let at = step as f32 * 0.1;
                m.ring(at, 1.3, midi(note), 1.0, 0.38);
                m.ring(at, 0.6, midi(note) * 2.76, 0.2, 0.1);
            }
            0.3
        }
        "piano" => {
            let tune: [&[f32]; 3] = [
                &[60.0, 64.0, 67.0, 72.0],
                &[62.0, 65.0, 69.0, 74.0],
                &[55.0, 62.0, 67.0, 71.0],
            ];
            for (step, note) in tune[variation as usize % 3].iter().enumerate() {
                let at = step as f32 * 0.13;
                for harmonic in 1..6 {
                    let h = harmonic as f32;
                    m.ring(at, 1.4, midi(*note) * h, 0.9 / (h * h), 0.55 / h);
                }
            }
            0.36
        }
        "click" => {
            m.ring(0.0, 0.05, 1900.0, 1.0, 0.006);
            m.ring(0.0, 0.05, 620.0, 0.7, 0.012);
            0.3
        }
        "tick" => {
            for (at, pitch) in [(0.0, 1500.0), (0.34, 1160.0), (0.68, 1500.0)] {
                m.ring(at, 0.07, pitch, 1.0, 0.012);
            }
            0.24
        }
        "whale" => {
            m.voice(0.0, 1.5, 128.0, 236.0, 4, 0.5, 4.5, 0.03);
            m.voice(1.35, 1.6, 230.0, 96.0, 4, 0.5, 3.5, 0.04);
            0.42
        }
        "bleat" => {
            m.voice(0.0, 0.62, 365.0, 300.0, 9, 0.85, 11.0, 0.16);
            0.34
        }
        "pop" => {
            m.sweep(0.0, 0.08, 420.0, 1300.0, 1.0, 0.03);
            0.36
        }
        "crash" => {
            m.noise(0.0, 0.5, 3000.0, 900.0, 0.6, 1.0, 0.09);
            for _ in 0..12 {
                let at = m.dice.unit() * 0.35;
                let pitch = m.dice.range(900.0, 4200.0);
                m.ring(at, 0.3, pitch, 0.35, 0.05);
            }
            0.46
        }
        "creak" => {
            for step in 0..13 {
                let through = step as f32 / 13.0;
                let at = through * 0.7 + m.dice.unit() * 0.012;
                m.ring(at, 0.06, 340.0 + 300.0 * through, 0.7, 0.012);
                m.ring(at, 0.05, 1130.0 + 500.0 * through, 0.3, 0.008);
            }
            0.26
        }
        "whoosh" => {
            m.swell(0.0, 0.62, 350.0, 2100.0, 1.1, 1.0);
            0.34
        }
        "wave" => {
            m.swell(0.0, 1.9, 320.0, 950.0, 0.6, 1.0);
            m.swell(0.5, 1.7, 1900.0, 3600.0, 0.6, 0.22);
            0.3
        }
        "lift" => {
            m.swell(0.0, 0.16, 700.0, 1900.0, 1.0, 0.6);
            m.sweep(0.02, 0.09, 520.0, 780.0, 0.4, 0.04);
            0.16
        }
        "page" => {
            m.swell(0.0, 0.26, 2600.0, 900.0, 0.8, 1.0);
            m.noise(0.2, 0.05, 1600.0, 900.0, 0.8, 0.5, 0.015);
            0.2
        }
        "shutter" => {
            for at in [0.0, 0.09] {
                m.ring(at, 0.04, 2300.0, 0.6, 0.004);
                m.noise(at, 0.05, 3000.0, 1500.0, 0.8, 1.0, 0.01);
            }
            0.28
        }
        "buzz" => {
            m.voice(0.0, 0.9, 208.0, 226.0, 12, 0.9, 23.0, 0.07);
            0.17
        }
        "sneeze" => {
            m.swell(0.0, 0.4, 900.0, 1700.0, 2.0, 0.35);
            m.voice(0.08, 0.3, 300.0, 430.0, 5, 0.6, 6.0, 0.02);
            m.noise(0.46, 0.3, 2900.0, 1100.0, 0.7, 1.4, 0.08);
            m.voice(0.46, 0.2, 520.0, 260.0, 6, 0.7, 8.0, 0.02);
            0.42
        }
        "snore" => {
            m.voice(0.0, 0.75, 74.0, 88.0, 12, 0.9, 26.0, 0.2);
            m.swell(0.0, 0.8, 260.0, 520.0, 2.0, 0.5);
            m.swell(0.95, 0.6, 1300.0, 700.0, 2.0, 0.16);
            0.26
        }
        "horn" => {
            for (at, long) in [(0.0, 0.28), (0.4, 0.75)] {
                m.voice(at, long, 174.0, 174.0, 9, 0.85, 5.0, 0.006);
                m.voice(at, long, 219.0, 219.0, 9, 0.85, 5.0, 0.006);
            }
            0.38
        }
        _ => return None,
    };
    Some(make.finish(peak))
}

struct Maker {
    rate: f32,
    bend: f32,
    dice: Dice,
    out: Vec<f32>,
}

impl Maker {
    /// Adds `long` seconds from `at`, `sample(seconds in, 0 to 1)` each.
    fn add(&mut self, at: f32, long: f32, mut sample: impl FnMut(f32, f32) -> f32) {
        let start = (at * self.rate) as usize;
        let count = (long * self.rate) as usize;
        if self.out.len() < start + count {
            self.out.resize(start + count, 0.0);
        }
        for index in 0..count {
            let t = index as f32 / self.rate;
            self.out[start + index] += sample(t, t / long);
        }
    }

    /// A sine going from one pitch to another as it dies away.
    fn sweep(&mut self, at: f32, long: f32, from: f32, to: f32, much: f32, ring: f32) {
        let (rate, bend) = (self.rate, self.bend);
        let mut phase = 0.0;
        self.add(at, long, |t, u| {
            phase += (to + (from - to) * (-5.0 * u).exp()) * bend / rate;
            sine(phase.fract()) * much * (-t / ring).exp() * (t / 0.002).min(1.0)
        });
    }

    /// A struck sine.
    fn ring(&mut self, at: f32, long: f32, pitch: f32, much: f32, ring: f32) {
        if pitch * self.bend > self.rate * 0.45 {
            return;
        }
        self.sweep(at, long, pitch, pitch, much, ring);
    }

    /// Noise through a band that moves, dying away.
    #[allow(clippy::too_many_arguments)]
    fn noise(&mut self, at: f32, long: f32, from: f32, to: f32, q: f32, much: f32, ring: f32) {
        let shape = move |t: f32, _: f32| (-t / ring).exp() * (t / 0.003).min(1.0);
        self.hiss(at, long, from, to, q, much, shape);
    }

    /// Noise through a band that moves, rising and falling.
    fn swell(&mut self, at: f32, long: f32, from: f32, to: f32, q: f32, much: f32) {
        let shape = |_: f32, u: f32| (std::f32::consts::PI * u.powf(0.8)).sin().max(0.0);
        self.hiss(at, long, from, to, q, much, shape);
    }

    #[allow(clippy::too_many_arguments)]
    fn hiss(
        &mut self,
        at: f32,
        long: f32,
        from: f32,
        to: f32,
        q: f32,
        much: f32,
        shape: impl Fn(f32, f32) -> f32,
    ) {
        let (rate, bend) = (self.rate, self.bend);
        let mut dice = Dice::new(u64::from(self.dice.next_u32()));
        let mut band = Svf::new(from, q, rate);
        self.add(at, long, |t, u| {
            band.set((from + (to - from) * u) * bend, q, rate);
            band.band(dice.signed()) * much * shape(t, u)
        });
    }

    /// A throat: `harmonics` of a pitch that slides and wavers, each
    /// `bright` times the one below it.
    #[allow(clippy::too_many_arguments)]
    fn voice(
        &mut self,
        at: f32,
        long: f32,
        from: f32,
        to: f32,
        harmonics: usize,
        bright: f32,
        waver: f32,
        depth: f32,
    ) {
        let (rate, bend) = (self.rate, self.bend);
        let mut phase = 0.0;
        let mut soft = OnePole::new(3200.0, rate);
        self.add(at, long, |t, u| {
            let slide = u * u * (3.0 - 2.0 * u);
            let shake = 1.0 + depth * sine((t * waver).fract());
            phase += (from + (to - from) * slide) * bend * shake / rate;
            let mut sum = 0.0;
            let mut much = 1.0;
            for harmonic in 1..=harmonics {
                sum += much * sine((phase * harmonic as f32).fract());
                much *= bright;
            }
            let edge = (t / 0.03).min(1.0) * ((long - t) / (long * 0.3)).clamp(0.0, 1.0);
            soft.low(sum) * edge
        });
    }

    /// As loud as `peak` at its loudest, and silent at both ends.
    fn finish(self, peak: f32) -> Vec<f32> {
        let mut out = self.out;
        let loudest = out.iter().fold(0.0_f32, |most, each| most.max(each.abs()));
        let count = out.len();
        let edge = (0.004 * self.rate).max(1.0);
        for (index, sample) in out.iter_mut().enumerate() {
            *sample *= peak / loudest.max(1e-6) * ((count - index) as f32 / edge).min(1.0);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_noise_is_heard_ends_and_never_clips() {
        for name in EFFECTS {
            for rate in [44_100.0, 48_000.0] {
                let made = effect(name, 3, rate).unwrap();
                let seconds = made.len() as f32 / rate;
                assert!((0.03..3.2).contains(&seconds), "{name}: {seconds} s");
                assert!(made.iter().all(|sample| sample.is_finite()), "{name}");
                let peak = made.iter().fold(0.0_f32, |most, each| most.max(each.abs()));
                assert!((0.1..0.65).contains(&peak), "{name}: {peak}");
                assert!(made[made.len() - 1].abs() < 0.01, "{name} ends in a click");
            }
            assert_ne!(effect(name, 1, 48_000.0), effect(name, 2, 48_000.0));
        }
        assert_eq!(effect("silence", 0, 48_000.0), None);
    }
}
