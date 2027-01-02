//! Renders every sound effect, voice and ambience mood to WAV files with a
//! plain HTML listening sheet, for auditioning by ear outside the game:
//!
//!   cargo run --release -p world-sound --example audition [out_dir]

#![forbid(unsafe_code)]

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use world_sound::{
    babble, effect, wav, Command, Engine, Levels, Palette, Scene, Sky, Tune, EFFECTS, RATE,
};

const PALETTE: Palette = [0x5da2cf, 0xdceadf, 0x8fb58a, 0x2f7f98, 0xfff0c4];
const VOICES: [u32; 8] = [
    0x40_a0_38, 0xa0_60_90, 0x20_d8_20, 0x70_50_60, 0x90_90_50, 0xb8_40_a8, 0xf8_18_e0, 0x08_c8_18,
];

fn stereo(mono: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(mono.len() * 2);
    for &s in mono {
        out.push(s);
        out.push(s);
    }
    out
}

fn stats(interleaved: &[f32]) -> (f32, f32, f32) {
    let mut peak = 0.0_f32;
    let mut sum = 0.0_f64;
    for &s in interleaved {
        peak = peak.max(s.abs());
        sum += f64::from(s) * f64::from(s);
    }
    let rms = if interleaved.is_empty() {
        0.0
    } else {
        (sum / interleaved.len() as f64).sqrt() as f32
    };
    let dur = (interleaved.len() / 2) as f32 / RATE as f32;
    (dur, peak, rms)
}

fn db(linear: f32) -> String {
    if linear <= 1e-6 {
        "-inf dB".into()
    } else {
        format!("{:+.1} dB", 20.0 * linear.log10())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/sound-audition"));
    fs::create_dir_all(&out_dir)?;

    let mut rows = String::new();
    let mut write_clip =
        |section: &str, label: &str, file: &str, samples: &[f32]| -> std::io::Result<()> {
            let bytes = wav(samples, RATE);
            fs::write(out_dir.join(file), bytes)?;
            let (dur, peak, rms) = stats(samples);
            let _ = writeln!(
                rows,
                "<tr><td>{section}</td><td><code>{label}</code></td>\
                 <td><audio controls preload=\"none\" src=\"{file}\"></audio></td>\
                 <td>{dur:.2}s</td><td>{}</td><td>{}</td></tr>",
                db(peak),
                db(rms),
            );
            Ok(())
        };

    for name in EFFECTS {
        let Some(mono) = effect(name, 1, RATE as f32) else {
            continue;
        };
        write_clip(
            "Effect",
            name,
            &format!("effect-{name}.wav"),
            &stereo(&mono),
        )?;
    }

    for (idx, seed) in VOICES.into_iter().enumerate() {
        let key = format!("voice-{idx}");
        let mono = babble(seed, 4, 1, RATE as f32);
        write_clip("Voice", &key, &format!("{key}.wav"), &stereo(&mono))?;
    }

    let moods = [
        ("day-clear", 14.0, Sky::Clear, false),
        ("day-cloudy", 14.0, Sky::Cloudy, false),
        ("night-snow", 22.0, Sky::Snow, false),
        ("festival-night", 22.0, Sky::Clear, true),
    ];
    let frames = RATE as usize * 6;
    for (name, hour, sky, festival) in moods {
        let mut engine = Engine::new(RATE as f32, 7);
        engine.apply(Command::Levels(Levels {
            music: 0.2,
            ambience: 0.3,
            voices: 0.42,
            interface: 0.4,
        }));
        engine.apply(Command::Scene(Some(Scene {
            tune: Tune::of(PALETTE),
            hour,
            sky,
            festival,
        })));
        let mut buf = vec![0.0_f32; frames * 2];
        engine.render(&mut buf);
        write_clip("Scene", name, &format!("scene-{name}.wav"), &buf)?;
    }

    let html = format!(
        "<!doctype html><meta charset=\"utf-8\"><title>World Sound Audition</title>\
         <style>body{{font:14px/1.5 system-ui,sans-serif;max-width:960px;margin:24px auto;padding:0 16px}}\
         table{{width:100%;border-collapse:collapse}}th,td{{padding:6px 10px;border-bottom:1px solid #ddd;text-align:left}}\
         audio{{height:28px;width:280px}}</style>\
         <h1>World Sound Audition ({} effects, {} voices, 4 scenes)</h1>\
         <table><thead><tr><th>Kind</th><th>Name</th><th>Listen</th><th>Length</th><th>Peak</th><th>RMS</th></tr></thead>\
         <tbody>{rows}</tbody></table>",
        EFFECTS.len(),
        VOICES.len(),
    );
    fs::write(out_dir.join("index.html"), html)?;
    println!(
        "Wrote sound audition sheet to {}",
        out_dir.join("index.html").display()
    );
    Ok(())
}
