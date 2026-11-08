use super::World;
use crate::access::WorldAccess;

pub trait SystemParam {
    const READ_ONLY: bool = false;

    type State: Send + Sync + 'static;
    type Item<'world, 'state>;

    fn init_state(world: &mut World) -> Self::State;
    fn fetch<'world, 'state>(
        world: &'world World,
        state: &'state mut Self::State,
    ) -> Self::Item<'world, 'state>;
    fn apply(_state: &mut Self::State, _world: &mut World) {}
    fn access(_access: &mut WorldAccess) {}
}
