use engine_core::scheduler::ScheduleId::{PostUpdate, PreUpdate};
use engine_core::scheduler::Scheduler;
use engine_ecs::prelude::*;
use engine_text::TextSystem;

use crate::components::*;
use crate::layout::compute_ui_layout;
use crate::systems::interaction::pick;
use crate::systems::text::shape_text;

pub fn install(world: &mut World, scheduler: &mut Scheduler) {
    world.register_required::<UiNode, ComputedUiNode>();
    world.register_required::<Button, Interaction>();
    world.register_required::<Text, ComputedText>();

    world.insert_resource(TextSystem::new());

    scheduler.add_system(PreUpdate, pick);
    scheduler.add_system(PostUpdate, compute_ui_layout);
    scheduler.add_system(PostUpdate, shape_text);

    engine_core::register_message::<ButtonClicked>(world, scheduler);
}
