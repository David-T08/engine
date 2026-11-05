use atomic_refcell::{AtomicRef, AtomicRefCell, AtomicRefMut};
use hecs::{ComponentRef, Query};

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

    #[doc(hidden)]
    pub fn entities(&self) -> &hecs::World {
        &self.entities
    }
    
    pub(crate) fn apply_commands(&mut self) {
        self.commands.get_mut().run_on(&mut self.entities);
    }
}

impl World {
    pub fn spawn(&mut self, components: impl hecs::DynamicBundle) -> hecs::Entity {
        self.entities.spawn(components)
    }

    pub fn despawn(&mut self, entity: hecs::Entity) -> bool {
        self.entities.despawn(entity).is_ok()
    }

    pub fn insert(&mut self, entity: hecs::Entity, components: impl hecs::DynamicBundle) -> bool {
        self.entities.insert(entity, components).is_ok()
    }

    pub fn remove<T: hecs::Bundle + 'static>(&mut self, entity: hecs::Entity) -> Option<T> {
       self.entities.remove::<T>(entity).ok()
    }

    pub fn get<'a, T: hecs::ComponentRef<'a>>(&'a self, entity: hecs::Entity) -> Option<T::Ref> {
        self.entities.get::<T>(entity).ok()
    }

    pub fn get_mut<T: hecs::Component>(&mut self, entity: hecs::Entity) -> Option<&mut T> {
        self.entities.query_one_mut::<&mut T>(entity).ok()
    }

    pub fn contains(&self, entity: hecs::Entity) -> bool {
        self.entities.contains(entity)
    }

    pub fn query<Q: hecs::Query>(&self) -> hecs::QueryBorrow<'_, Q> {
        self.entities.query::<Q>()
    }
    
    pub fn query_mut<Q: hecs::Query>(&mut self) -> hecs::QueryMut<'_, Q> {
        self.entities.query_mut::<Q>()
    }
    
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