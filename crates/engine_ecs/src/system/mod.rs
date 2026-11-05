pub mod function_system;
pub mod param;
pub mod commands;

mod tests;

use super::prelude::*;

pub type BoxedSystem = Box<dyn System>;

pub trait System {
    fn run(&mut self, world: &mut World);
}

pub trait IntoSystem<Marker> {
    type System: System;
    fn into_system(self) -> Self::System;
}

