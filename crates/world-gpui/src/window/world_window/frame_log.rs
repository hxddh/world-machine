//! How long the scene takes on the window's thread, for the soak and the
//! curious (`WORLD_MACHINE_FRAME_LOG`). Measuring only.

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// A frame at least this long is told on a line of its own.
const SLOW: Duration = Duration::from_millis(30);

/// One frame's scene being worked out.
pub(super) struct FrameClock {
    began: Instant,
    /// How long this thread had run, and waited its turn to, by then.
    stood: Option<(Duration, Duration)>,
}

/// What a frame took, and how much of it this thread ran for and waited
/// its turn for; the rest it slept, waiting for something else.
#[derive(Clone, Copy)]
pub(super) struct FrameTime {
    took: Duration,
    ran: Option<(Duration, Duration)>,
}

fn asked() -> bool {
    std::env::var_os("WORLD_MACHINE_FRAME_LOG").is_some()
}

/// How long this thread has run, and has waited to run while others did,
/// where the system says (Linux).
fn thread_time() -> Option<(Duration, Duration)> {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    let mut spent = stat
        .split_whitespace()
        .map_while(|word| word.parse().ok().map(Duration::from_nanos));
    Some((spent.next()?, spent.next()?))
}

impl FrameClock {
    pub(super) fn start() -> Self {
        Self {
            stood: asked().then(thread_time).flatten(),
            began: Instant::now(),
        }
    }

    pub(super) fn stop(self) -> FrameTime {
        let took = self.began.elapsed();
        let ran = self
            .stood
            .filter(|_| took >= SLOW)
            .zip(thread_time())
            .map(|(then, now)| (now.0.saturating_sub(then.0), now.1.saturating_sub(then.1)));
        FrameTime { took, ran }
    }
}

/// With `WORLD_MACHINE_FRAME_LOG` set, how long the scene takes on the
/// window's thread (working out its still layers and drawing everything):
/// every two seconds, the mean and the longest frame, and how long was
/// spent painting still layers (off this thread, unless painting is
/// synchronous). A slow frame says what this thread did meanwhile.
pub(super) fn frame_log(frame: FrameTime) {
    thread_local! {
        static LOG: RefCell<(Option<Instant>, u32, Duration, Duration)> =
            const { RefCell::new((None, 0, Duration::ZERO, Duration::ZERO)) };
    }
    if !asked() {
        return;
    }
    let ms = |time: Duration| time.as_secs_f64() * 1000.0;
    let took = frame.took;
    if let Some((ran, queued)) = frame.ran {
        eprintln!(
            "slow frame: {:.1} ms, of which {:.1} ms running, {:.1} ms waiting for a processor, {:.1} ms asleep",
            ms(took),
            ms(ran),
            ms(queued),
            ms(took.saturating_sub(ran + queued)),
        );
    }
    LOG.with(|log| {
        let mut log = log.borrow_mut();
        let since = *log.0.get_or_insert_with(Instant::now);
        log.1 += 1;
        log.2 += took;
        log.3 = log.3.max(took);
        if since.elapsed() > Duration::from_secs(2) {
            let (painted, paints) = crate::painter::painting_time();
            eprintln!(
                "frame: {} frames, mean {:.2} ms, longest {:.2} ms; still layers: {} painted in {:.1} ms",
                log.1,
                ms(log.2) / log.1.max(1) as f64,
                ms(log.3),
                paints,
                ms(painted),
            );
            *log = (Some(Instant::now()), 0, Duration::ZERO, Duration::ZERO);
        }
    });
}
