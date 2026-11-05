use std::time::Duration;
use std::time::Instant;

const MAX_DELTA: Duration = Duration::from_millis(250);

pub struct Time {
    delta: Duration,
    elapsed: Duration,
    frame: u64,

    previous_frame: Instant,
    startup: Instant,
}

impl Time {
    pub(crate) fn new() -> Self {
        let now = Instant::now();
        Self {
            delta: Duration::ZERO,
            elapsed: Duration::ZERO,
            frame: 0,

            previous_frame: now,
            startup: now,
        }
    }

    pub(crate) fn update(&mut self) {
        let now = Instant::now();

        self.delta = (now - self.previous_frame).min(MAX_DELTA);
        self.elapsed = now - self.startup;
        self.frame += 1;
        self.previous_frame = now;
    }

    pub fn delta(&self) -> f32 {
        self.delta.as_secs_f32()
    }

    pub fn delta_duration(&self) -> Duration {
        self.delta
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }
}