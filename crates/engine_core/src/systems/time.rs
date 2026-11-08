use engine_ecs::prelude::*;

use crate::prelude::*;

pub fn update_time(mut time: ResMut<Time>) {
    time.update();
}
