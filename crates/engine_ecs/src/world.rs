use atomic_refcell::{AtomicRef, AtomicRefMut};
use hecs::{DynamicBundle, Entity};

use crate::resource::{Resource, Resources};
use crate::hierarchy::{ChildOf, Children};
use crate::required::RequiredComponents;

pub struct World {
    pub(crate) entities: hecs::World,
    pub(crate) resources: Resources,
    pub(crate) required: RequiredComponents,
}

impl World {
    pub fn new() -> Self {
        Self {
            entities: hecs::World::new(),
            resources: Resources::default(),
            required: RequiredComponents::default()
        }
    }

    #[doc(hidden)]
    pub fn entities(&self) -> &hecs::World {
        &self.entities
    }
}

// general
impl World {
    pub fn spawn(&mut self, components: impl hecs::DynamicBundle) -> hecs::Entity {
        self.entities.spawn(components)
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        self.remove_parent(entity);
    
        if let Some(children) = self.remove_one::<Children>(entity) {
            for child in children.0 {
                let _ = self.entities.remove_one::<ChildOf>(child);
            }
        }
    
        self.entities.despawn(entity).is_ok()
    }

    pub fn insert(&mut self, entity: hecs::Entity, components: impl hecs::DynamicBundle) -> bool {
        self.entities.insert(entity, components).is_ok()
    }

    pub fn insert_one(&mut self, entity: hecs::Entity, component: impl hecs::Component) -> bool {
        self.entities.insert_one(entity, component).is_ok()
    }

    pub fn remove<T: hecs::Bundle + 'static>(&mut self, entity: hecs::Entity) -> Option<T> {
        self.entities.remove::<T>(entity).ok()
    }

    pub fn remove_one<T: hecs::Component + 'static>(&mut self, entity: hecs::Entity) -> Option<T> {
        self.entities.remove_one::<T>(entity).ok()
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

// hierachy
impl World {
    pub fn spawn_child(&mut self, parent: Entity, bundle: impl DynamicBundle) -> Entity {
        let child = self.spawn(bundle);
        self.set_parent(child, parent);
        child
    }

    pub fn set_parent(&mut self, child: Entity, parent: Entity) {
        self.remove_parent(child);
        if !self.insert_one(child, ChildOf(parent)) {
            panic!("child doesn't exist");
        }

        let pushed = match self.get::<&mut Children>(parent) {
            Some(mut children) => {
                children.0.push(child);
                true
            }
            None => false,
        };
        if !pushed {
            if !self.insert_one(parent, Children(vec![child])) {
                panic!("parent doesn't exist");
            }
        }
    }

    pub fn remove_parent(&mut self, child: Entity) {
        if let Some(ChildOf(parent)) = self.remove_one::<ChildOf>(child) {
            if let Some(mut children) = self.get::<&mut Children>(parent) {
                children.0.retain(|&e| e != child);
            }
        }
    }

    pub fn despawn_recursive(&mut self, entity: Entity) {
        let kids = self
            .get::<&Children>(entity)
            .map(|c| c.0.clone())
            .unwrap_or_default();
        for kid in kids {
            self.despawn_recursive(kid);
        }

        let _ = self.despawn(entity);
    }
}

// required
impl World {
    pub fn register_required<A: hecs::Component, B: hecs::Component + Default>(&mut self) {
        self.required.register::<A, B>(B::default);
    }

    pub fn register_required_with<A: hecs::Component, B: hecs::Component>(
        &mut self,
        ctor: impl Fn() -> B + Send + Sync + 'static,
    ) {
        self.required.register::<A, B>(ctor);
    }

    pub fn apply_required(&mut self) {
        self.required.apply(&mut self.entities);
    }
}