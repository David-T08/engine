use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use atomic_refcell::{AtomicRef, AtomicRefCell, AtomicRefMut};

use crate::access::{TypeDesc, WorldAccess};
use crate::system::param::SystemParam;
use crate::world::World;

pub trait Resource: Send + Sync + 'static {}
impl<T: Send + Sync + 'static> Resource for T {}

#[derive(Default)]
pub struct Resources {
    map: HashMap<TypeId, AtomicRefCell<Box<dyn Any + Send + Sync>>>,
}

impl Resources {
    pub fn insert<T: Resource>(&mut self, value: T) {
        self.map
            .insert(TypeId::of::<T>(), AtomicRefCell::new(Box::new(value)));
    }

    pub fn get<T: Resource>(&self) -> Option<AtomicRef<'_, T>> {
        let cell = self.map.get(&TypeId::of::<T>())?;
        Some(AtomicRef::map(cell.borrow(), |b| {
            b.downcast_ref::<T>().unwrap()
        }))
    }

    pub fn get_mut<T: Resource>(&self) -> Option<AtomicRefMut<'_, T>> {
        let cell = self.map.get(&TypeId::of::<T>())?;
        Some(AtomicRefMut::map(cell.borrow_mut(), |b| {
            b.downcast_mut::<T>().unwrap()
        }))
    }
}

pub struct Res<'w, T: Resource> {
    value: AtomicRef<'w, T>,
}

impl<T: Resource> SystemParam for Res<'_, T> {
    const READ_ONLY: bool = true;

    type Item<'w, 's> = Res<'w, T>;
    type State = ();

    fn fetch<'w, 's>(world: &'w World, _state: &'s mut Self::State) -> Res<'w, T> {
        let value = world
            .resources
            .get::<T>()
            .unwrap_or_else(|| panic!("resource {} not found", std::any::type_name::<T>()));
        Res { value }
    }

    fn init_state(_world: &mut World) -> Self::State {}

    fn access(access: &mut WorldAccess) {
        access.resources.add_read(TypeDesc::of::<T>());
    }
}

impl<T: Resource> Deref for Res<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

pub struct ResMut<'w, T: Resource> {
    value: AtomicRefMut<'w, T>,
}

impl<T: Resource> SystemParam for ResMut<'_, T> {
    type Item<'w, 's> = ResMut<'w, T>;
    type State = ();

    fn init_state(_world: &mut World) -> Self::State {}

    fn fetch<'w, 's>(world: &'w World, _state: &'s mut Self::State) -> ResMut<'w, T> {
        let value = world
            .resources
            .get_mut::<T>()
            .unwrap_or_else(|| panic!("resource {} not found", std::any::type_name::<T>()));
        ResMut { value }
    }

    fn access(access: &mut WorldAccess) {
        access.resources.add_write(TypeDesc::of::<T>());
    }
}

impl<T: Resource> Deref for ResMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T: Resource> DerefMut for ResMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}
