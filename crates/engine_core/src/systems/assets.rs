use engine_assets::AssetServer;
use engine_ecs::prelude::*;

pub fn process_asset_server_pending(mut assets: ResMut<AssetServer>) {
    assets.process_pending();
}
