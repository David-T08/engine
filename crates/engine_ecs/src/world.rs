use atomic_refcell::{AtomicRef, AtomicRefCell, AtomicRefMut};

use crate::resource::{Resource, Resources};

pub struct World {
    pub(crate) entities: hecs::World,
    pub(crate) resources: Resources,
    pub(crate) commands: AtomicRefCell<hecs::CommandBuffer>
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: hecs::World::new(),
            resources: Resources::default(),
            commands: AtomicRefCell::new(hecs::CommandBuffer::new())
        }
    }

    pub fn entities(&self) -> &hecs::World {
        &self.entities
    }
    
    pub(crate) fn apply_commands(&mut self) {
        self.commands.get_mut().run_on(&mut self.entities);
    }
}

impl World {
    pub fn insert_resource<T: Resource>(&mut self, value: T) {
        self.resources.insert(value);
    }

    pub fn resource<T: Resource>(&self) -> AtomicRef<'_, T> {
        self.resources
            .get::<T>()
            .unwrap_or_else(|| panic!("resource {} not found", std::any::type_name::<T>()))
    }

    pub fn resource_mut<T: Resource>(&self) -> AtomicRefMut<'_, T> {
        self.resources
            .get_mut::<T>()
            .unwrap_or_else(|| panic!("resource {} not found", std::any::type_name::<T>()))
    }
}