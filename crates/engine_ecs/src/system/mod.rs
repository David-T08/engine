pub mod function_system;
pub mod param;
pub mod commands;

#[cfg(test)]
mod tests;

use crate::access::{SystemAccess, WorldAccess};

use super::prelude::*;

pub type BoxedSystem = Box<dyn System>;

pub trait ParamTuple {
    type State: Send + Sync + 'static;
}

pub trait System {
    fn run(&mut self, world: &mut World);
    fn apply(&mut self, _world: &mut World) {}
    fn access(&self) -> &SystemAccess;
}

pub trait IntoSystem<Marker> {
    type System: System;
    fn into_system(self) -> Self::System;
}

