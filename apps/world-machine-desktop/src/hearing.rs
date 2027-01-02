//! What is heard: the harbour's sea, wind and gulls, its tune, and a noise
//! for everything that happens.
//!
//! One output stream serves the whole app. It is opened, away from the
//! window, the first time sound is wanted, and opened afresh if the device
//! goes away. The window sends it commands; its callback makes the sound.

use harbour::cast::{Actor, WIDE};
use harbour_art::Season;
use world_sound::{Levels, Scene, Sky, Tune};

/// The harbour's own colours, which its tune and key are made from.
const COLOURS: [u32; 5] = [0x5da2cf, 0xdceadf, 0x8fb58a, 0x2f7f98, 0xfff0c4];

/// How loud each part is.
pub fn levels(sound: bool, music: bool) -> Levels {
    if !sound {
        return Levels::default();
    }
    Levels {
        music: if music { 0.2 } else { 0.0 },
        ambience: 0.3,
        voices: 0.42,
        interface: 0.4,
    }
}

/// What the harbour sounds like in a season, by day or by night, and
/// livelier while someone in it is making music.
pub fn scene(season: Season, night: bool, playing: bool) -> Scene {
    Scene {
        tune: Tune::of(COLOURS),
        hour: if night { 22.0 } else { 14.0 },
        sky: match season {
            Season::Spring | Season::Summer => Sky::Clear,
            Season::Autumn => Sky::Cloudy,
            Season::Winter => Sky::Snow,
        },
        festival: playing,
    }
}

/// Where across the room something at `x` is heard, from -1 to 1.
pub fn place(x: f32) -> f32 {
    ((x / WIDE - 0.5) * 1.3).clamp(-0.65, 0.65)
}

/// Whose voice is whose: a number that is theirs for good.
pub fn voice(who: Actor) -> u32 {
    // Low and slow to high and quick, by who they are: Evan, Emma, Leo,
    // Noah, Mara, Sofia, Mia, Jonas; and anything else that talks.
    const VOICES: [u32; 8] = [
        0x40_a0_38, 0xa0_60_90, 0x20_d8_20, 0x70_50_60, 0x90_90_50, 0xb8_40_a8, 0xf8_18_e0,
        0x08_c8_18,
    ];
    who.as_resident().map_or(0xd0_30_70, |who| VOICES[who])
}

#[cfg(gui)]
pub use output::Speaker;

#[cfg(gui)]
mod output {
    use super::*;
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::time::Duration;
    use world_sound::{Command, Engine, BUFFER_FRAMES};

    type SynthJob = Box<dyn FnOnce(f32) -> Option<Command> + Send + 'static>;

    struct SynthTask {
        job: SynthJob,
        commands: Sender<Command>,
        rate: f32,
        broken: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    struct Output {
        commands: Sender<Command>,
        stop: Sender<()>,
        rate: f32,
        broken: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    enum Device {
        Closed,
        /// Being asked for: a device can take seconds to answer.
        Opening(Receiver<Result<Output, String>>),
        Open(Output),
        /// It would not open; retried after a short pause when sound is on.
        Silent(std::time::Instant),
    }

    pub struct Speaker {
        device: Device,
        levels: Levels,
        scene: Option<Scene>,
        turn: u32,
        synth: Option<Sender<SynthTask>>,
    }

    impl Default for Speaker {
        fn default() -> Self {
            let (tx, rx) = mpsc::channel::<SynthTask>();
            let synth = std::thread::Builder::new()
                .name("sound-synth".into())
                .spawn(move || {
                    while let Ok(task) = rx.recv() {
                        if let Some(command) = (task.job)(task.rate) {
                            if task.commands.send(command).is_err() {
                                task.broken
                                    .store(true, std::sync::atomic::Ordering::Release);
                            }
                        }
                    }
                })
                .ok()
                .map(|_| tx);
            Self {
                device: Device::Closed,
                levels: Levels::default(),
                scene: None,
                turn: 0,
                synth,
            }
        }
    }

    impl Speaker {
        pub fn set_levels(&mut self, levels: Levels) {
            if self.levels == levels {
                return;
            }
            self.levels = levels;
            if levels == Levels::default() {
                // Fades, then the device closes.
                self.send(Command::Levels(levels));
                self.device = Device::Closed;
            } else {
                if matches!(self.device, Device::Silent(_)) {
                    self.device = Device::Closed;
                }
                self.send(Command::Levels(levels));
            }
        }

        /// The place to be heard, or none while the window is behind others.
        pub fn set_scene(&mut self, scene: Option<Scene>) {
            if self.scene != scene {
                self.scene.clone_from(&scene);
                self.send(Command::Scene(scene));
            } else {
                self.check_health();
            }
        }

        /// A thing's noise, from `x` in the harbour.
        pub fn noise(&mut self, name: &'static str, x: f32) {
            self.turn = self.turn.wrapping_add(1);
            let turn = self.turn;
            self.make(move |rate| {
                let samples = world_sound::effect(name, turn, rate)?;
                Some(Command::Noise {
                    samples,
                    place: place(x),
                })
            });
        }

        /// Someone at `x` says a line this many syllables long.
        pub fn speak(&mut self, who: Actor, syllables: u8, x: f32) {
            self.turn = self.turn.wrapping_add(1);
            let turn = (self.turn % 3) as u8;
            self.make(move |rate| {
                let samples = world_sound::babble(voice(who), syllables, turn, rate);
                Some(Command::Say {
                    samples,
                    place: place(x),
                })
            });
        }

        fn check_health(&mut self) {
            self.answer();
            match &self.device {
                Device::Open(output)
                    if output.broken.load(std::sync::atomic::Ordering::Acquire) =>
                {
                    self.device = Device::Closed;
                    self.open();
                }
                Device::Silent(since)
                    if self.levels != Levels::default()
                        && since.elapsed() >= Duration::from_secs(5) =>
                {
                    self.device = Device::Closed;
                    self.open();
                }
                _ => {}
            }
        }

        /// Makes a sound away from the window, and plays it.
        fn make(&mut self, make: impl FnOnce(f32) -> Option<Command> + Send + 'static) {
            self.check_health();
            let Device::Open(output) = &self.device else {
                return;
            };
            if let Some(synth) = &self.synth {
                let _ = synth.send(SynthTask {
                    job: Box::new(make),
                    commands: output.commands.clone(),
                    rate: output.rate,
                    broken: output.broken.clone(),
                });
            }
        }

        /// Whether a device being opened has answered yet.
        fn answer(&mut self) {
            if let Device::Opening(answer) = &self.device {
                self.device = match answer.try_recv() {
                    Ok(Ok(output)) => {
                        let _ = output.commands.send(Command::Levels(self.levels));
                        let _ = output.commands.send(Command::Scene(self.scene.clone()));
                        Device::Open(output)
                    }
                    Ok(Err(error)) => {
                        eprintln!("world-machine: no sound: {error}");
                        Device::Silent(std::time::Instant::now())
                    }
                    Err(TryRecvError::Disconnected) => Device::Silent(std::time::Instant::now()),
                    Err(TryRecvError::Empty) => return,
                };
            }
        }

        fn send(&mut self, command: Command) {
            self.check_health();
            match &self.device {
                Device::Open(output) => {
                    if output.commands.send(command).is_err() {
                        // The device went away: ask for whatever is there now.
                        self.device = Device::Closed;
                        self.open();
                    }
                }
                Device::Closed => self.open(),
                Device::Opening(_) | Device::Silent(_) => {}
            }
        }

        fn open(&mut self) {
            if self.levels == Levels::default() {
                return;
            }
            let (told, answer) = mpsc::channel();
            let started = std::thread::Builder::new()
                .name("sound".into())
                .spawn(move || run(told));
            self.device = match started {
                Ok(_) => Device::Opening(answer),
                Err(_) => Device::Silent(std::time::Instant::now()),
            };
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            let _ = self.stop.send(());
        }
    }

    fn run(ready: Sender<Result<Output, String>>) {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else {
            let _ = ready.send(Err("there is no output device".into()));
            return;
        };
        let supported = match device.default_output_config() {
            Ok(supported) => supported,
            Err(error) => {
                let _ = ready.send(Err(error.to_string()));
                return;
            }
        };
        let rate = supported.sample_rate() as f32;
        let format = supported.sample_format();
        // Small buffers first, for a quick answer to a click; the
        // device's own if it will not have them.
        let small = match supported.buffer_size() {
            cpal::SupportedBufferSize::Range { min, max } => {
                Some(cpal::BufferSize::Fixed(BUFFER_FRAMES.clamp(*min, *max)))
            }
            cpal::SupportedBufferSize::Unknown => None,
        };
        let mut last_error = String::new();
        for buffer_size in small.into_iter().chain([cpal::BufferSize::Default]) {
            let mut config = supported.config();
            config.buffer_size = buffer_size;
            let (commands, received) = mpsc::channel();
            let (stop, stopped) = mpsc::channel::<()>();
            // A device that goes away (headphones unplugged, Bluetooth
            // switched, the default output changed) stops this stream:
            // the thread ends, and the next sound opens the output afresh.
            let broken = stop.clone();
            let stream = match format {
                cpal::SampleFormat::F32 => build::<f32>(&device, config, received, rate, broken),
                cpal::SampleFormat::I16 => build::<i16>(&device, config, received, rate, broken),
                cpal::SampleFormat::I32 => build::<i32>(&device, config, received, rate, broken),
                other => Err(format!("the device wants {other} samples")),
            };
            let stream = match stream.and_then(|stream| {
                stream.play().map_err(|error| error.to_string())?;
                Ok(stream)
            }) {
                Ok(stream) => stream,
                Err(error) => {
                    last_error = error;
                    continue;
                }
            };
            if ready
                .send(Ok(Output {
                    commands,
                    stop,
                    rate,
                    broken: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                }))
                .is_err()
            {
                return;
            }
            // Until sound is turned off or the app ends; then a moment for
            // the fade already sent to finish.
            let _ = stopped.recv();
            std::thread::sleep(Duration::from_millis(150));
            drop(stream);
            return;
        }
        let _ = ready.send(Err(last_error));
    }

    fn build<T>(
        device: &cpal::Device,
        config: cpal::StreamConfig,
        commands: Receiver<Command>,
        rate: f32,
        broken: Sender<()>,
    ) -> Result<cpal::Stream, String>
    where
        T: cpal::SizedSample + cpal::FromSample<f32>,
    {
        use cpal::traits::DeviceTrait;
        let channels = usize::from(config.channels.max(1));
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos() as u64);
        let mut engine = Engine::new(rate, seed);
        let mut scratch = vec![0.0_f32; 1024 * 2];
        device
            .build_output_stream(
                config,
                move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                    while let Ok(command) = commands.try_recv() {
                        engine.apply(command);
                    }
                    let frames = data.len() / channels;
                    let mut done = 0;
                    while done < frames {
                        let count = (frames - done).min(scratch.len() / 2);
                        let rendered = &mut scratch[..count * 2];
                        engine.render(rendered);
                        let out = &mut data[done * channels..(done + count) * channels];
                        for (frame, stereo) in out.chunks_mut(channels).zip(rendered.chunks(2)) {
                            if channels == 1 {
                                frame[0] = T::from_sample((stereo[0] + stereo[1]) * 0.5);
                                continue;
                            }
                            frame[0] = T::from_sample(stereo[0]);
                            frame[1] = T::from_sample(stereo[1]);
                            for other in &mut frame[2..] {
                                *other = T::EQUILIBRIUM;
                            }
                        }
                        done += count;
                    }
                },
                move |_| {
                    let _ = broken.send(());
                },
                None,
            )
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harbour::play::SOUNDS;

    #[test]
    fn there_is_a_noise_for_everything_a_scene_can_ask_for() {
        for name in SOUNDS.iter().chain(&["lift", "page", "shutter", "wave"]) {
            assert!(world_sound::effect(name, 0, 8_000.0).is_some(), "{name}");
        }
    }

    #[test]
    fn sound_off_is_silence_and_music_off_leaves_the_sea() {
        assert_eq!(levels(false, true), Levels::default());
        let sea = levels(true, false);
        assert!(sea.music == 0.0 && sea.ambience > 0.0);
    }

    #[test]
    fn everyone_has_a_voice_of_their_own_and_mia_has_the_highest() {
        let pitch = |who: usize| world_sound::voice(voice(Actor::resident(who))).pitch;
        let mut all: Vec<_> = (0..8).map(pitch).collect();
        assert!((0..8).all(|who| who == 6 || pitch(who) < pitch(6)));
        all.sort_by(f32::total_cmp);
        assert!(all.windows(2).all(|two| two[1] - two[0] > 4.0), "{all:?}");
    }
}
