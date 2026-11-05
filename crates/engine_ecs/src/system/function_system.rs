use std::marker::PhantomData;

use super::{IntoSystem, System, World};
use super::param::SystemParam;

pub struct FunctionSystem<F, Marker> {
    function: F,
    _marker: PhantomData<Marker>
}

macro_rules! impl_function_system {
    ($($T:ident),*) => {
        impl<F, $($T),*> IntoSystem<fn($($T), *)> for F 
        where
            F: FnMut($($T), *) + for<'w> FnMut($($T::Item<'w>), *) + Send + Sync + 'static,
            $($T: SystemParam + 'static), *
        {
            type System = FunctionSystem<F, fn($($T), *)>;

            fn into_system(self) -> Self::System {
                Self::System {
                    function: self,
                    _marker: PhantomData
                }
            }
        }

        impl<F, $($T),*> System for FunctionSystem<F, fn($($T),*)> 
        where
            F: for<'w> FnMut($($T::Item<'w>), *) + Send + Sync + 'static,
            $($T: SystemParam + 'static), *
        {
            fn run(&mut self, world: &mut World) {
                let _world: &World = world;
                (self.function)($($T::fetch(_world)),*)
            }
        }
    }
}

impl<F> System for FunctionSystem<F, fn(&mut World)> 
where 
    F: for<'w> FnMut(&mut World) + Send + Sync + 'static
{
    fn run(&mut self, world: &mut World) {
        (self.function)(world)
    }
}

impl<F> IntoSystem<fn(&mut World)> for F
where 
    F: FnMut(&mut World) + for<'w> FnMut(&'w mut World) + Send + Sync + 'static
{
    type System = FunctionSystem<F, fn(&mut World)>;

    fn into_system(self) -> Self::System {
        Self::System {
            function: self,
            _marker: PhantomData
        }
    }
}

variadics_please::all_tuples!(impl_function_system, 0, 15, P);