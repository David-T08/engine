use engine_ecs::prelude::*;
use engine_ecs::system::System;
use strum::EnumCount;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumCount)]
pub enum ScheduleId {
    First,
    Startup,
    PreUpdate,
    FixedUpdate,
    Update,
    PostUpdate,
    Last,
}

pub struct Scheduler {
    schedules: [Schedule; ScheduleId::COUNT],
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            schedules: std::array::from_fn(|_| Schedule::new()),
        }
    }

    pub fn add_system<M, S>(&mut self, id: ScheduleId, system: S)
    where
        S: IntoSystem<M>,
        S::System: 'static,
    {
        self.schedules[id as usize].add_system(Box::new(system.into_system()));
    }

    pub fn run(&mut self, id: ScheduleId, world: &mut World) {
        self.schedules[id as usize].run(world);
    }
}
