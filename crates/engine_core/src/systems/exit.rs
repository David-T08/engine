use crate::prelude::*;
use engine_ecs::prelude::*;

pub fn exit_on_close_requested(
    setting: Res<ExitOnCloseRequested>,
    mut requests: MessageReader<WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    let requested = requests.read().count() > 0;
    if requested && setting.0 {
        log::info!("wrote exit from system");
        exit.write(AppExit::Success);
    }
}