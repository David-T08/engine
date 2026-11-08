use std::ops::{Deref, DerefMut};

use crate::prelude::*;
use crate::system::param::SystemParam;

pub struct Local<'s, T> {
    value: &'s mut T,
}

impl<T> SystemParam for Local<'_, T>
where
    T: Default + Send + Sync + 'static,
{
    type State = T;
    type Item<'world, 'state> = Local<'state, T>;

    fn init_state(_world: &mut World) -> Self::State {
        Self::State::default()
    }

    fn fetch<'world, 'state>(
        _world: &'world World,
        state: &'state mut Self::State,
    ) -> Self::Item<'world, 'state> {
        Local { value: state }
    }
}

impl<T> Deref for Local<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}

impl<T> DerefMut for Local<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value
    }
}
