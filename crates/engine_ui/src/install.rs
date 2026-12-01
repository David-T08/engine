use engine_core::scheduler::ScheduleId::PostUpdate;
use engine_core::scheduler::Scheduler;
use engine_ecs::prelude::*;

use crate::layout::compute_ui_layout;
use crate::prelude::*;

pub fn install(world: &mut World, scheduler: &mut Scheduler) {
    // use crate::systems;

    world.register_required::<UiNode, ComputedUiNode>();
    world.register_required::<Button, Interaction>();

    scheduler.add_system(PostUpdate, compute_ui_layout);
}
