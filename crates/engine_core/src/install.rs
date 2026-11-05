use engine_ecs::prelude::*;

use crate::prelude::*;
use crate::scheduler::Scheduler;

pub fn install(world: &mut World, scheduler: &mut Scheduler) {
    use engine_assets::{AssetServer, Filter};

    use crate::systems;
    
    world.insert_resource(Time::new());
    world.insert_resource(FixedTime::default());
    world.insert_resource(Input::new());
    world.insert_resource(AssetServer::new(Filter::Nearest));

    scheduler.add_system(ScheduleId::First, systems::time::update_time);
    scheduler.add_system(ScheduleId::First, systems::assets::process_asset_server_pending);
}