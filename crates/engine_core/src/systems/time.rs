use engine_ecs::prelude::*;
use crate::prelude::*;

pub(crate) fn update_time(mut time: ResMut<Time>) {
    time.update();
}