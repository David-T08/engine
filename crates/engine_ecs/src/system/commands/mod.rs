use atomic_refcell::AtomicRefMut;

use crate::system::param::SystemParam;
use crate::world::World;

pub struct Commands<'w> {
    buffer: AtomicRefMut<'w, hecs::CommandBuffer>,
}

impl SystemParam for Commands<'_> {
    type Item<'w> = Commands<'w>;

    fn fetch<'w>(world: &'w World) -> Commands<'w> {
        Commands { buffer: world.commands.borrow_mut() }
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