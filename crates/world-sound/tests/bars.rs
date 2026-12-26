//! The bars the sound is held to: no clicks, answers within a few
//! milliseconds, cheap to render, the same for the same seed, following
//! the hour and the sky within two seconds, and a landscape for each place.

use std::time::Instant;
use world_sound::{
    babble, effect, Bed, Command, Engine, Levels, Scene, Sky, Tune, BUFFER_FRAMES, EFFECTS, RATE,
};

const HARBOUR: [u32; 5] = [0xa9cfe6, 0xe9f1ef, 0x7f9f8a, 0x2f6a86, 0xffe2a0];

const FULL: Levels = Levels {
    music: 1.0,
    ambience: 1.0,
    voices: 1.0,
    interface: 1.0,
};

fn scene(hour: f32, sky: Sky, festival: bool) -> Scene {
    Scene {
        tune: Tune::of(HARBOUR),
        hour,
        sky,
        festival,
    }
}

fn harbour(hour: f32, sky: Sky) -> Scene {
    scene(hour, sky, false)
}

fn engine(seed: u64, levels: Levels, scene: Option<Scene>) -> Engine {
    let mut engine = Engine::new(RATE as f32, seed);
    engine.apply(Command::Levels(levels));
    engine.apply(Command::Scene(scene));
    engine
}

fn rms(samples: &[f32]) -> f32 {
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt()
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0_f32, |peak, s| peak.max(s.abs()))
}

/// The largest jump between neighbouring samples on either side.
fn largest_step(samples: &[f32]) -> (f32, usize) {
    let mut worst = (0.0_f32, 0);
    for side in 0..2 {
        let mut previous = samples[side];
        for (index, sample) in samples.iter().skip(side).step_by(2).enumerate() {
            let step = (sample - previous).abs();
            if step > worst.0 {
                worst = (step, index);
            }
            previous = *sample;
        }
    }
    worst
}

/// Clicks: a jump between two samples that stands far out from the jumps
/// around it. Rain and paper move quickly all the time, and are not clicks;
/// a sound cut off or started mid-wave is a single jump where its
/// neighbours are small. Returns the worst jump's size, how many times the
/// jumps within a millisecond either side it is, and where it is.
fn worst_click(samples: &[f32], rate: f32) -> (f32, f32, usize) {
    let half = (rate / 1000.0) as usize;
    let mut worst = (0.0_f32, 0.0_f32, 0);
    for side in 0..2 {
        let signal = samples
            .iter()
            .skip(side)
            .step_by(2)
            .copied()
            .collect::<Vec<_>>();
        let jumps = signal
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect::<Vec<_>>();
        let mut energy = vec![0.0_f64; jumps.len() + 1];
        for (index, jump) in jumps.iter().enumerate() {
            energy[index + 1] = energy[index] + f64::from(jump * jump);
        }
        for (index, jump) in jumps.iter().enumerate() {
            if jump.abs() < 0.01 {
                continue;
            }
            let from = index.saturating_sub(half);
            let to = (index + half + 1).min(jumps.len());
            let around = energy[to] - energy[from] - f64::from(jump * jump);
            let local = (around / (to - from - 1) as f64).sqrt() as f32;
            let ratio = jump.abs() / local.max(1e-6);
            if ratio > worst.1 {
                worst = (jump.abs(), ratio, index);
            }
        }
    }
    worst
}

fn noise(name: &str, variation: u32) -> Command {
    Command::Noise {
        samples: effect(name, variation, RATE as f32).unwrap(),
        place: -0.1,
    }
}

/// A minute of everything at once: every sky, a crowd, dusk, a noise every
/// 0.7 s and someone talking every 3 s.
fn busy_minute(seed: u64) -> Vec<f32> {
    let mut engine = engine(seed, FULL, Some(harbour(12.0, Sky::Clear)));
    let rate = RATE as f32;
    let changes: [(f32, Scene); 5] = [
        (8.0, harbour(12.0, Sky::Cloudy)),
        (16.0, harbour(12.0, Sky::Snow)),
        (24.0, scene(12.0, Sky::Clear, true)),
        (36.0, scene(21.0, Sky::Cloudy, true)),
        (48.0, harbour(2.0, Sky::Snow)),
    ];
    let mut out = Vec::with_capacity(60 * RATE as usize * 2);
    let mut block = vec![0.0; BUFFER_FRAMES as usize * 2];
    let mut next_act = 0.3;
    let mut next_say = 1.0;
    let mut noises = EFFECTS.iter().cycle();
    while out.len() < 60 * RATE as usize * 2 {
        let now = out.len() as f32 / 2.0 / rate;
        for (at, change) in &changes {
            if now <= *at && *at < now + BUFFER_FRAMES as f32 / rate {
                engine.apply(Command::Scene(Some(change.clone())));
            }
        }
        if now >= next_act {
            engine.apply(noise(noises.next().unwrap(), 0));
            next_act += 0.7;
        }
        if now >= next_say {
            let who = (now * 1000.0) as u32;
            engine.apply(Command::Say {
                samples: babble(who, 6, 0, rate),
                place: 0.2,
            });
            next_say += 3.0;
        }
        engine.render(&mut block);
        out.extend_from_slice(&block);
    }
    out
}

#[test]
fn a_busy_minute_never_clicks_clips_or_falls_silent() {
    let minute = busy_minute(7);
    assert!(minute.iter().all(|sample| sample.is_finite()));
    let (step, at) = largest_step(&minute);
    println!(
        "largest step between samples: {step:.4} at {:.3} s; peak {:.3}; rms {:.4}",
        at as f32 / RATE as f32,
        peak(&minute),
        rms(&minute)
    );
    let (jump, ratio, where_) = worst_click(&minute, RATE as f32);
    println!(
        "most click-like jump: {jump:.4}, {ratio:.1} times its surroundings, at {:.3} s",
        where_ as f32 / RATE as f32
    );
    // No jump stands out eight times from the millisecond around it, and
    // none at all is large enough to be a gross fault. (Rain and spray in
    // a storm, with every channel at twice or more its fullest setting in
    // the app, move up to about 0.4 between samples, and that is hiss.)
    assert!(ratio < 8.0, "a click of {jump} at {where_}");
    assert!(step < 0.6, "a step of {step} at {at}");
    assert!(peak(&minute) < 0.95, "never at full scale");
    for (index, second) in minute.chunks(RATE as usize * 2).enumerate() {
        assert!(
            rms(second) > 0.003,
            "second {index} is silent: {}",
            rms(second)
        );
    }
}

#[test]
fn the_same_seed_renders_the_same_samples() {
    let one = busy_minute(11);
    assert_eq!(one, busy_minute(11), "deterministic given a seed");
    let other = busy_minute(12);
    assert_ne!(one, other, "and another seed plays another way");
}

#[test]
fn the_players_levels_scale_their_channels() {
    let render = |levels: Levels| {
        let mut graph = engine(5, levels, None);
        graph.apply(noise("bell", 0));
        graph.render_seconds(1.0)
    };
    let full = rms(&render(FULL));
    let half = rms(&render(Levels {
        interface: 0.5,
        ..FULL
    }));
    assert!((half / full - 0.5).abs() < 0.02, "{half} / {full}");
    let off = render(Levels {
        interface: 0.0,
        ..FULL
    });
    assert!(peak(&off) < 1e-4, "a channel at nothing is silent");

    // Music off leaves the landscape; the landscape off leaves the music.
    let place = |levels: Levels| {
        let mut graph = engine(5, levels, Some(harbour(13.0, Sky::Clear)));
        graph.render_seconds(6.0)
    };
    let everything = rms(&place(FULL));
    let landscape = rms(&place(Levels { music: 0.0, ..FULL }));
    let music = rms(&place(Levels {
        ambience: 0.0,
        ..FULL
    }));
    println!("harbour at noon: all {everything:.4}, landscape {landscape:.4}, music {music:.4}");
    assert!(landscape > 0.005 && music > 0.005);
    assert!(everything > landscape && everything > music);
    let silent = place(Levels::default());
    assert!(peak(&silent) < 1e-4, "sound off is silence");
}

#[test]
fn a_change_of_hour_or_sky_is_heard_within_two_seconds() {
    let mut graph = engine(2, FULL, Some(harbour(13.0, Sky::Clear)));
    graph.render_seconds(10.0);
    let [_, day, evening, _] = graph.music_levels();
    assert!(day > 0.9 && evening < 0.05, "{day} {evening}");
    // Snow comes: fewer plucks, and fewer gulls.
    let gulls = graph.bed_levels()[Bed::Gulls as usize];
    graph.apply(Command::Scene(Some(harbour(13.0, Sky::Snow))));
    graph.render_seconds(2.0);
    let [_, day, _, _] = graph.music_levels();
    assert!(day < 0.5, "plucks after snow came: {day}");
    assert!(graph.bed_levels()[Bed::Gulls as usize] < gulls * 0.5);
    // Evening falls: the hum takes over.
    graph.apply(Command::Scene(Some(harbour(21.0, Sky::Clear))));
    graph.render_seconds(2.0);
    let [_, day, evening, _] = graph.music_levels();
    assert!(day < 0.05 && evening > 0.9, "{day} {evening}");
}

#[test]
fn the_landscape_follows_the_hour_the_sky_and_the_crowd() {
    let level = |scene: Scene, bed: Bed| world_sound::beds(&scene)[bed as usize];
    let noon = harbour(13.0, Sky::Clear);
    assert!(level(noon.clone(), Bed::Sea) > 0.5 && level(noon.clone(), Bed::Gulls) > 0.9);
    assert_eq!(level(noon.clone(), Bed::Crowd), 0.0);
    assert!(level(harbour(1.0, Sky::Clear), Bed::Gulls) < 0.1, "asleep");
    assert!(level(harbour(13.0, Sky::Snow), Bed::Wind) > level(noon, Bed::Wind));
    assert!(level(scene(17.0, Sky::Clear, true), Bed::Crowd) > 0.5);
}

#[test]
fn rendering_the_full_mix_costs_little() {
    let rate = RATE as f32;
    let seconds = 4;
    let mut block = vec![0.0; BUFFER_FRAMES as usize * 2];
    let blocks = seconds * RATE as usize / BUFFER_FRAMES as usize;
    // The same seconds five times over: the fastest is what they cost, and
    // the rest is what else the computer was doing.
    let pass = |_| {
        // The busiest there is: a crowd, music, noises and voices.
        let mut graph = engine(8, FULL, Some(scene(17.0, Sky::Cloudy, true)));
        graph.render_seconds(2.0);
        let started = Instant::now();
        for index in 0..blocks {
            if index % 60 == 0 {
                graph.apply(noise(EFFECTS[index / 60 % EFFECTS.len()], 0));
            }
            if index % 300 == 0 {
                graph.apply(Command::Say {
                    samples: babble(index as u32, 8, 0, rate),
                    place: -0.2,
                });
            }
            graph.render(&mut block);
        }
        started.elapsed().as_secs_f32() / seconds as f32
    };
    let share = (0..5).map(pass).fold(f32::MAX, f32::min);
    println!(
        "rendering 1 s of the full mix took {:.2} ms ({:.2}% of real time)",
        share * 1000.0,
        share * 100.0
    );
    // Release builds are held to 5%; unoptimised ones only to real time.
    let bar = if cfg!(debug_assertions) { 0.5 } else { 0.05 };
    assert!(share < bar, "{share}");
}

#[test]
fn a_world_leaving_fades_rather_than_stops() {
    let mut graph = engine(6, FULL, Some(harbour(13.0, Sky::Clear)));
    let playing = graph.render_seconds(4.0);
    graph.apply(Command::Scene(None));
    let leaving = graph.render_seconds(0.2);
    let joined = [&playing[..], &leaving[..]].concat();
    let (_, ratio, _) = worst_click(&joined[joined.len() - 20_000..], RATE as f32);
    assert!(ratio < 8.0, "{ratio}");
    let later = {
        graph.render_seconds(8.0);
        graph.render_seconds(1.0)
    };
    assert!(rms(&later) < 1e-3, "gone: {}", rms(&later));
}

/// Writes the harbour by day and night, and every noise, to listen to:
/// `WORLD_MACHINE_SOUNDS=folder cargo test -p world-sound -- --ignored write_sounds`.
#[test]
#[ignore]
fn write_sounds() {
    let folder = std::env::var("WORLD_MACHINE_SOUNDS").expect("a folder to write into");
    let write = |name: &str, samples: &[f32]| {
        std::fs::write(
            format!("{folder}/{name}.wav"),
            world_sound::wav(samples, RATE),
        )
        .unwrap();
    };
    let app = Levels {
        music: 0.2,
        ambience: 0.3,
        voices: 0.42,
        interface: 0.4,
    };
    for (name, scene) in [
        ("day", harbour(14.0, Sky::Clear)),
        ("night", harbour(22.0, Sky::Clear)),
        ("dance", scene(14.0, Sky::Clear, true)),
    ] {
        write(name, &engine(1, app, Some(scene)).render_seconds(20.0));
    }
    for name in EFFECTS {
        let mut graph = engine(1, app, None);
        graph.apply(noise(name, 0));
        write(name, &graph.render_seconds(3.5));
    }
}
