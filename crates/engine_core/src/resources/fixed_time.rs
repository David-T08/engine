pub struct FixedTime {
    timestep: f32,
    accumulator: f32,
    max_steps: u32,
}

impl FixedTime {
    pub fn new(hz: f32, max_steps: u32) -> Self {
        assert!(hz > 0.0, "fixed update rate must be positive");
        assert!(max_steps > 0, "max_steps must be at least 1");

        Self {
            timestep: 1.0 / hz,
            accumulator: 0.0,
            max_steps,
        }
    }

    pub fn timestep(&self) -> f32 {
        self.timestep
    }

    pub fn frequency(&self) -> f32 {
        1.0 / self.timestep
    }

    pub fn overstep(&self) -> f32 {
        self.accumulator / self.timestep
    }

    pub fn set_frequency(&mut self, frequency: f32) {
        assert!(frequency > 0.0, "fixed update rate must be positive");
        self.timestep = 1.0 / frequency;
    }

    #[doc(hidden)]
    pub fn accumulate(&mut self, delta: f32) -> u32 {
        self.accumulator += delta;

        let available = (self.accumulator / self.timestep).floor() as u32;
        let steps = available.min(self.max_steps);

        self.accumulator -= self.timestep * steps as f32;

        if available > self.max_steps {
            self.accumulator %= self.timestep;
        }

        steps
    }
}

impl Default for FixedTime {
    fn default() -> Self {
        Self::new(60.0, 5)
    }
}
