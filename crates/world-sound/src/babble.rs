//! Voices: a babble like Animal Crossing's under what someone says, in a
//! voice of their own.

/// A voice of someone's own: how high they speak, how quickly, and how
/// bright or round their vowels are, all from their stable number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub pitch: f32,
    pub syllable_seconds: f32,
    pub brightness: f32,
}

pub fn voice(seed: u32) -> Voice {
    let unit = |shift: u32| ((seed >> shift) & 0xff) as f32 / 255.0;
    Voice {
        // From a low murmur to a bright chirp.
        pitch: 150.0 * 2.0_f32.powf(unit(0) * 1.3),
        syllable_seconds: 0.065 + 0.035 * unit(8),
        brightness: 0.4 + 0.6 * unit(16),
    }
}

/// Where the two lowest resonances of each vowel sit (a, e, i, o, u).
const VOWELS: [(f32, f32); 5] = [
    (800.0, 1200.0),
    (500.0, 1900.0),
    (320.0, 2300.0),
    (500.0, 900.0),
    (350.0, 750.0),
];

/// A babble: `syllables` short vowel sounds in the voice numbered `seed`,
/// a touch of breath before some, falling a little over the line. Mono
/// samples at `rate`, the same for the same arguments.
pub fn babble(seed: u32, syllables: u8, variation: u8, rate: f32) -> Vec<f32> {
    if !rate.is_finite() || rate <= 0.0 {
        return Vec::new();
    }
    let voice = voice(seed);
    let syllables = syllables.clamp(1, 12) as usize;
    let length = voice.syllable_seconds;
    let gap = length * 0.25;
    let total = ((length + gap) * syllables as f32 * rate) as usize + (0.05 * rate) as usize;
    let mut samples = vec![0.0_f32; total];
    let mut dice = seed ^ (u32::from(variation) << 24) ^ 0x9e37_79b9 | 1;
    let mut roll = move || {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as f32 / u32::MAX as f32
    };
    let tau = std::f32::consts::TAU;
    for syllable in 0..syllables {
        let start = ((length + gap) * syllable as f32 * rate) as usize;
        let (first, second) = VOWELS[(roll() * VOWELS.len() as f32) as usize % VOWELS.len()];
        let through = syllable as f32 / syllables.max(2) as f32;
        let pitch = voice.pitch * (1.06 - 0.12 * through) * (0.96 + 0.08 * roll());
        let breath = roll() < 0.4;
        let count = (length * rate) as usize;
        // Harmonics of the pitch, loudest near the vowel's resonances.
        let mut harmonics = [(0.0_f32, 0.0_f32); 14];
        let mut harmonic_count = 0;
        for harmonic in 1..=14 {
            let frequency = pitch * harmonic as f32;
            if frequency > rate * 0.45 {
                break;
            }
            let near = |centre: f32, width: f32| (-((frequency - centre) / width).powi(2)).exp();
            let weight = near(first, 130.0)
                + voice.brightness * 0.7 * near(second, 220.0)
                + 0.15 / harmonic as f32;
            harmonics[harmonic_count] = (tau * frequency, weight);
            harmonic_count += 1;
        }
        let mut hiss = 0.0_f32;
        for offset in 0..count.min(total - start) {
            let t = offset as f32 / rate;
            let envelope = (t / 0.008).min(1.0) * ((length - t) / 0.02).clamp(0.0, 1.0);
            let mut sample = 0.0;
            for &(omega, weight) in &harmonics[..harmonic_count] {
                sample += weight * (omega * t).sin();
            }
            if breath && t < 0.018 {
                let white = roll() * 2.0 - 1.0;
                hiss += 0.5 * (white - hiss);
                sample += 1.2 * hiss * (1.0 - t / 0.018);
            }
            samples[start + offset] += sample * envelope;
        }
    }
    let peak = samples
        .iter()
        .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
    let gain = if peak > 0.0 { 0.38 / peak } else { 0.0 };
    samples
        .into_iter()
        .map(|sample| (sample * gain).clamp(-1.0, 1.0))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    #[test]
    fn everyone_babbles_in_a_voice_of_their_own() {
        let mut voices = std::collections::BTreeSet::new();
        for person in 0..40_u32 {
            let seed = person.wrapping_mul(0x0100_0193) ^ 0x811c_9dc5;
            let heard = voice(seed);
            assert!(heard.pitch >= 150.0 && heard.pitch <= 370.0);
            let samples = babble(seed, 6, 0, RATE);
            assert_eq!(samples, babble(seed, 6, 0, RATE));
            voices.insert(format!("{samples:?}"));
        }
        assert_eq!(voices.len(), 40, "no two people sound the same");
        let short = babble(11, 2, 0, RATE);
        let long = babble(11, 9, 0, RATE);
        assert!(long.len() > short.len() * 3);
        let peak = long.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()));
        assert!(peak > 0.3 && peak < 0.5, "{peak}");
    }
}
