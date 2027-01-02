//! The harbour's landscape: beds of sound, each fading in and out with
//! the hour, the sky and what is going on.
//!
//! Every bed is made as it plays, from noise and a few sines shaped by
//! filters, with its own seeded dice for when a gull calls,
//! so nothing ever repeats as a loop does, and nothing ever joins itself
//! with a seam.

use crate::dsp::{advance, decay, pan, sine, Dice, OnePole, Pink, Smoother, Svf};
use crate::{Scene, Sky};

/// The beds a landscape is made of.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Bed {
    /// The sea's swell, rising and falling in waves.
    Sea,
    /// Gulls calling now and then, far and near.
    Gulls,
    /// Wind, gusting.
    Wind,
    /// A crowd's murmur, while there is something to gather for.
    Crowd,
}

impl Bed {
    pub const ALL: [Bed; 4] = [Bed::Sea, Bed::Gulls, Bed::Wind, Bed::Crowd];
}

const BEDS: usize = Bed::ALL.len();

/// How light it is outside at `hour`: 0 at one in the morning, 1 at one in
/// the afternoon, smoothly between.
pub fn daylight(hour: f32) -> f32 {
    0.5 - 0.5 * (std::f32::consts::TAU * (hour - 1.0) / 24.0).cos()
}

/// Near `centre` o'clock, within `width` hours, round the clock.
fn near(hour: f32, centre: f32, width: f32) -> f32 {
    let apart = (hour.rem_euclid(24.0) - centre).abs();
    let apart = apart.min(24.0 - apart);
    (1.0 - (apart / width).powi(2)).max(0.0)
}

/// What a sky does to the landscape.
struct Weather {
    wind: f32,
    swell: f32,
    birds: f32,
}

fn weather(sky: Sky) -> Weather {
    let (wind, swell, birds) = match sky {
        Sky::Clear => (0.3, 0.3, 1.0),
        Sky::Cloudy => (0.42, 0.45, 0.7),
        Sky::Snow => (0.55, 0.4, 0.2),
    };
    Weather { wind, swell, birds }
}

/// How loud each bed is in a scene, from 0 to 1, in [`Bed::ALL`] order.
pub fn beds(scene: &Scene) -> [f32; BEDS] {
    let light = daylight(scene.hour);
    let sky = weather(scene.sky);
    // A crowd gathers through the day and thins after dark.
    let crowd = if scene.festival {
        0.35 + 0.65 * near(scene.hour, 16.0, 9.0)
    } else {
        0.0
    };
    [
        0.55 + 0.45 * sky.swell,
        light.powf(1.2) * sky.birds,
        0.8 * sky.wind,
        crowd,
    ]
}

/// How loud each bed is made at full, so that at 1 they sit together.
const GAIN: [f32; BEDS] = [
    1.1,  // sea
    0.16, // gulls
    1.4,  // wind
    1.1,  // crowd
];

pub(crate) struct Landscape {
    rate: f32,
    levels: [Smoother; BEDS],
    sea: Sea,
    gulls: Gulls,
    wind: Wind,
    crowd: Crowd,
}

impl Landscape {
    pub(crate) fn new(rate: f32, seed: u64, control_rate: f32) -> Self {
        let seed = |bed: Bed| seed ^ (0x6265_6400 + bed as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        Self {
            rate,
            levels: std::array::from_fn(|_| Smoother::new(0.0, 1.2, control_rate)),
            sea: Sea::new(rate, seed(Bed::Sea), control_rate),
            gulls: Gulls::new(rate, seed(Bed::Gulls)),
            wind: Wind::new(rate, seed(Bed::Wind), control_rate),
            crowd: Crowd::new(rate, seed(Bed::Crowd)),
        }
    }

    pub(crate) fn set_scene(&mut self, scene: Option<&Scene>) {
        let targets = scene.map_or([0.0; BEDS], beds);
        for (level, target) in self.levels.iter_mut().zip(targets) {
            level.target = target;
        }
        if let Some(scene) = scene {
            let sky = weather(scene.sky);
            self.sea.rough.target = sky.swell;
            self.wind.strength.target = sky.wind;
        }
    }

    /// How loud each bed plays now, in [`Bed::ALL`] order.
    pub(crate) fn levels(&self) -> [f32; BEDS] {
        std::array::from_fn(|index| self.levels[index].value)
    }

    /// Adds every bed that can be heard into the two sides.
    pub(crate) fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        let rate = self.rate;
        for bed in Bed::ALL {
            let level = &mut self.levels[bed as usize];
            let gain = level.step();
            if gain < 1e-4 && level.target == 0.0 {
                continue;
            }
            let gain = gain * GAIN[bed as usize];
            match bed {
                Bed::Sea => self.sea.render(gain, left, right, rate),
                Bed::Gulls => self.gulls.render(gain, left, right, rate),
                Bed::Wind => self.wind.render(gain, left, right, rate),
                Bed::Crowd => self.crowd.render(gain, left, right),
            }
        }
    }
}

/// The sea: waves of low noise that swell and draw back, each a few
/// seconds long, with a hiss where they break. Rougher weather makes them
/// bigger, brighter and closer together.
struct Sea {
    dice: Dice,
    noise: [Pink; 2],
    body: [Svf; 2],
    hiss: [OnePole; 2],
    at: f32,
    length: f32,
    peak: f32,
    rough: Smoother,
}

impl Sea {
    fn new(rate: f32, seed: u64, control_rate: f32) -> Self {
        Self {
            dice: Dice::new(seed),
            noise: [Pink::new(seed ^ 1), Pink::new(seed ^ 2)],
            body: [Svf::new(400.0, 0.7, rate), Svf::new(420.0, 0.7, rate)],
            hiss: [OnePole::new(1800.0, rate), OnePole::new(1900.0, rate)],
            at: 0.0,
            length: 8.0,
            peak: 0.8,
            rough: Smoother::new(0.3, 2.0, control_rate),
        }
    }

    fn render(&mut self, gain: f32, left: &mut [f32], right: &mut [f32], rate: f32) {
        let rough = self.rough.step();
        let u = (self.at / self.length).min(1.0);
        let wave = (std::f32::consts::PI * u.powf(0.7)).sin();
        let swell = 0.3 + self.peak * wave * wave;
        let cutoff = 180.0 + 900.0 * swell * (0.6 + 0.6 * rough);
        self.body[0].set(cutoff, 0.7, rate);
        self.body[1].set(cutoff * 1.12, 0.7, rate);
        let spray = swell * swell * swell * 0.08;
        for (out_left, out_right) in left.iter_mut().zip(right.iter_mut()) {
            let mut side = [0.0; 2];
            for (index, value) in side.iter_mut().enumerate() {
                let body = self.body[index].low(self.noise[index].next());
                let hiss = self.hiss[index].high(self.noise[index].white());
                *value = body * swell + hiss * spray;
            }
            *out_left += side[0] * gain;
            *out_right += side[1] * gain;
        }
        self.at += left.len() as f32 / rate;
        if self.at >= self.length {
            self.at = 0.0;
            self.length = self.dice.range(6.0, 11.0) / (0.7 + 0.6 * rough);
            self.peak = self.dice.range(0.55, 1.0);
        }
    }
}

/// Wind: noise through two moving band-passes, gusting, with a thin howl
/// in the strongest gusts.
struct Wind {
    dice: Dice,
    noise: [Pink; 2],
    band: [Svf; 2],
    howl: Svf,
    gust: Smoother,
    wander: Smoother,
    next_change: u32,
    strength: Smoother,
}

impl Wind {
    fn new(rate: f32, seed: u64, control_rate: f32) -> Self {
        Self {
            dice: Dice::new(seed),
            noise: [Pink::new(seed ^ 1), Pink::new(seed ^ 2)],
            band: [Svf::new(400.0, 1.4, rate), Svf::new(460.0, 1.4, rate)],
            howl: Svf::new(900.0, 10.0, rate),
            gust: Smoother::new(0.5, 1.2, control_rate),
            wander: Smoother::new(0.5, 3.0, control_rate),
            next_change: 0,
            strength: Smoother::new(0.3, 1.5, control_rate),
        }
    }

    fn render(&mut self, gain: f32, left: &mut [f32], right: &mut [f32], rate: f32) {
        if self.next_change == 0 {
            self.gust.target = self.dice.range(0.15, 1.0);
            self.wander.target = self.dice.unit();
            self.next_change =
                ((self.dice.range(1.5, 5.0) * rate / left.len().max(1) as f32) as u32).max(1);
        }
        self.next_change = self.next_change.saturating_sub(1);
        let gust = self.gust.step();
        let wander = self.wander.step();
        let strength = self.strength.step();
        let strong = 0.6 + 0.7 * strength;
        let cutoff = (200.0 + 600.0 * (0.4 * wander + 0.6 * gust)) * strong;
        self.band[0].set(cutoff, 1.4, rate);
        self.band[1].set(cutoff * 1.15, 1.4, rate);
        self.howl.set(700.0 + 700.0 * wander, 12.0, rate);
        let body = (0.2 + 0.8 * gust) * (0.5 + 0.5 * strength);
        let howl = gust * gust * strength * strength * 0.5;
        for (out_left, out_right) in left.iter_mut().zip(right.iter_mut()) {
            let a = self.noise[0].next();
            let b = self.noise[1].next();
            let whistle = self.howl.band(a + b) * howl;
            *out_left += (self.band[0].band(a) * body + whistle) * gain;
            *out_right += (self.band[1].band(b) * body + whistle) * gain;
        }
    }
}

/// Gulls: now and then a call of a few rising and falling cries, somewhere
/// along the shore.
struct Gulls {
    dice: Dice,
    wait: f32,
    cries_left: u32,
    at: f32,
    length: f32,
    gap: f32,
    pitch: f32,
    phases: [f32; 3],
    rough: f32,
    left: f32,
    right: f32,
    distance: f32,
    soften: OnePole,
}

impl Gulls {
    fn new(rate: f32, seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        Self {
            wait: dice.range(2.0, 8.0),
            dice,
            cries_left: 0,
            at: 0.0,
            length: 0.2,
            gap: 0.15,
            pitch: 1200.0,
            phases: [0.0; 3],
            rough: 0.0,
            left: 0.7,
            right: 0.7,
            distance: 1.0,
            soften: OnePole::new(3500.0, rate),
        }
    }

    fn render(&mut self, gain: f32, left: &mut [f32], right: &mut [f32], rate: f32) {
        let tick = 1.0 / rate;
        for (out_left, out_right) in left.iter_mut().zip(right.iter_mut()) {
            if self.cries_left == 0 {
                self.wait -= tick;
                if self.wait <= 0.0 {
                    self.cries_left = 2 + self.dice.pick(3) as u32;
                    self.pitch = self.dice.range(1000.0, 1400.0);
                    self.distance = self.dice.range(0.3, 1.0);
                    (self.left, self.right) = pan(self.dice.signed() * 0.8);
                    self.at = 0.0;
                    self.length = self.dice.range(0.18, 0.32);
                    self.gap = self.dice.range(0.1, 0.25);
                    self.phases = [0.0; 3];
                }
                let quiet = self.soften.low(0.0);
                *out_left += quiet * gain;
                *out_right += quiet * gain;
                continue;
            }
            let mut value = 0.0;
            if self.at < self.length {
                let u = self.at / self.length;
                // Up quickly to the cry, then falling away.
                let bend = if u < 0.3 {
                    1.0 + 0.4 * u / 0.3
                } else {
                    1.4 - 0.6 * (u - 0.3) / 0.7
                };
                let hertz = self.pitch * bend;
                let shape = (std::f32::consts::PI * u.powf(0.6)).sin();
                advance(&mut self.rough, 38.0 * tick);
                let rough = 1.0 + 0.25 * sine(self.rough);
                value = (sine(self.phases[0])
                    + 0.5 * sine(self.phases[1])
                    + 0.2 * sine(self.phases[2]))
                    * shape
                    * shape
                    * rough
                    * self.distance;
                for (index, phase) in self.phases.iter_mut().enumerate() {
                    advance(phase, hertz * (index + 1) as f32 * tick);
                }
            }
            self.at += tick;
            if self.at >= self.length + self.gap {
                self.cries_left -= 1;
                self.at = 0.0;
                self.length = self.dice.range(0.15, 0.3);
                self.pitch *= self.dice.range(0.93, 1.05);
                self.phases = [0.0; 3];
                if self.cries_left == 0 {
                    self.wait = self.dice.range(5.0, 18.0);
                }
            }
            let value = self.soften.low(value);
            *out_left += value * self.left * gain;
            *out_right += value * self.right * gain;
        }
    }
}

/// One voice in a crowd: a murmur of vowels, on and off like speech.
struct Talker {
    noise: Pink,
    formant: Svf,
    gate: f32,
    target: f32,
    timer: u32,
    left: f32,
    right: f32,
}

/// A crowd's murmur: six voices talking over each other.
struct Crowd {
    dice: Dice,
    talkers: Vec<Talker>,
    glide: f32,
    rate: f32,
}

impl Crowd {
    fn new(rate: f32, seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        let talkers = (0..6)
            .map(|index| {
                let (left, right) = pan(-0.8 + 0.32 * index as f32);
                Talker {
                    noise: Pink::new(seed ^ (index + 11)),
                    formant: Svf::new(dice.range(380.0, 900.0), 3.0, rate),
                    gate: 0.0,
                    target: 0.0,
                    timer: 1,
                    left,
                    right,
                }
            })
            .collect();
        Self {
            dice,
            talkers,
            glide: 1.0 - decay(0.02, rate),
            rate,
        }
    }

    fn render(&mut self, gain: f32, left: &mut [f32], right: &mut [f32]) {
        for (out_left, out_right) in left.iter_mut().zip(right.iter_mut()) {
            let (mut sum_left, mut sum_right) = (0.0, 0.0);
            for talker in &mut self.talkers {
                talker.timer -= 1;
                if talker.timer == 0 {
                    // A syllable, or now and then a pause for breath.
                    let (target, seconds) = if self.dice.chance(0.12) {
                        (0.0, self.dice.range(0.3, 1.4))
                    } else {
                        (self.dice.range(0.3, 1.0), self.dice.range(0.06, 0.18))
                    };
                    talker.target = target;
                    talker.timer = ((seconds * self.rate) as u32).max(1);
                }
                talker.gate += self.glide * (talker.target - talker.gate);
                if talker.gate < 1e-6 && talker.target == 0.0 {
                    talker.gate = 0.0;
                }
                let value = talker.formant.band(talker.noise.next()) * talker.gate;
                sum_left += value * talker.left;
                sum_right += value * talker.right;
            }
            *out_left += sum_left * gain;
            *out_right += sum_right * gain;
        }
    }
}
