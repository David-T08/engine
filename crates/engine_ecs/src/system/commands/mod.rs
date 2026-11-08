use crate::system::param::SystemParam;
use crate::world::World;

pub struct Commands<'s> {
    buffer: &'s mut hecs::CommandBuffer,
}

impl SystemParam for Commands<'_> {
    type Item<'w, 's> = Commands<'s>;
    type State = hecs::CommandBuffer;

    fn init_state(_world: &mut World) -> Self::State {
        hecs::CommandBuffer::new()
    }

    fn fetch<'w, 's>(_world: &'w World, state: &'s mut Self::State) -> Self::Item<'w, 's> {
        Commands { buffer: state }
    }

    fn apply(state: &mut Self::State, world: &mut World) {
        state.run_on(&mut world.entities);
    }
}

impl Commands<'_> {
    pub fn spawn(&mut self, components: impl hecs::DynamicBundle) {
        self.buffer.spawn(components);
    }

    pub fn despawn(&mut self, entity: hecs::Entity) {
        self.buffer.despawn(entity);
    }
}
