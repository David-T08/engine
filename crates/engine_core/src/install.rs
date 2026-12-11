use engine_ecs::prelude::*;

use crate::prelude::*;
use crate::scheduler::Scheduler;

fn apply_required_components(world: &mut World) {
    world.apply_required();
}

pub fn register_message<M: Message>(world: &mut World, scheduler: &mut Scheduler) {
    world.insert_resource(Messages::<M>::default());
    scheduler.add_system(ScheduleId::First, engine_ecs::message::update_messages::<M>);

    log::debug!("added message: {:?}", std::any::type_name::<M>())
}

pub fn install(world: &mut World, scheduler: &mut Scheduler) {
    use engine_assets::{AssetServer, Filter};

    use crate::systems;

    world.register_required::<Transform, GlobalTransform>();

    world.insert_resource(Time::new());
    world.insert_resource(Window::new());
    world.insert_resource(FixedTime::default());
    world.insert_resource(Input::new());
    world.insert_resource(AssetServer::new(Filter::Linear));
    world.insert_resource(RenderStats::default());
    world.insert_resource(CursorOptions::default());
    world.insert_resource(ExitOnCloseRequested::default());

    register_message::<AppExit>(world, scheduler);
    register_message::<WindowCloseRequested>(world, scheduler);

    scheduler.add_system(ScheduleId::First, systems::update_time);
    scheduler.add_system(ScheduleId::First, systems::process_asset_server_pending);
    
    scheduler.add_system(ScheduleId::PostUpdate, apply_required_components);
    scheduler.add_system(ScheduleId::PostUpdate, systems::propagate_transforms);

    scheduler.add_system(ScheduleId::Last, systems::exit::exit_on_close_requested);
}
