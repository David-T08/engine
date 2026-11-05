use std::marker::PhantomData;

use super::{IntoSystem, System, World, ParamTuple};
use super::param::SystemParam;

pub struct FunctionSystem<F, Marker: ParamTuple> {
    function: F,
    state: Option<Marker::State>,
    _marker: PhantomData<Marker>
}

pub struct ExclusiveFunctionSystem<F> {
    function: F,
}

macro_rules! impl_function_system {
    ($($T:ident),*) => {
        impl<$($T: SystemParam),*> ParamTuple for fn($($T),*) {
            type State = ($($T::State,)*);
        }
        
        impl<F, $($T),*> IntoSystem<fn($($T), *)> for F 
        where
            F: FnMut($($T), *) + for<'w, 's> FnMut($($T::Item<'w, 's>), *) + Send + Sync + 'static,
            $($T: SystemParam + 'static), *
        {
            type System = FunctionSystem<F, fn($($T), *)>;

            fn into_system(self) -> Self::System {
                Self::System {
                    function: self,
                    state: None,
                    _marker: PhantomData
                }
            }
        }

        impl<F, $($T),*> System for FunctionSystem<F, fn($($T),*)> 
        where
            F: for<'w, 's> FnMut($($T::Item<'w, 's>), *) + Send + Sync + 'static,
            $($T: SystemParam + 'static), *
        {
            #[allow(non_snake_case)]
            fn run(&mut self, world: &mut World) {
                let state = self
                    .state
                    .get_or_insert_with(|| ($($T::init_state(world),)*));
            
                let ($($T,)*) = state;
            
                let world: &World = world;
                (self.function)($($T::fetch(world, $T)),*)
            }

            #[allow(non_snake_case)]
            fn apply(&mut self, world: &mut World) {
                if let Some(($($T,)*)) = &mut self.state {
                    $($T::apply($T, world);)*
                }
            }
        }
    }
}

impl<F> System for ExclusiveFunctionSystem<F>
where
    F: FnMut(&mut World) + Send + Sync + 'static,
{
    fn run(&mut self, world: &mut World) {
        (self.function)(world);
    }
}

pub struct ExclusiveMarker;

impl<F> IntoSystem<ExclusiveMarker> for F
where
    F: FnMut(&mut World) + Send + Sync + 'static,
{
    type System = ExclusiveFunctionSystem<F>;

    fn into_system(self) -> Self::System {
        ExclusiveFunctionSystem { function: self }
    }
}

variadics_please::all_tuples!(impl_function_system, 0, 15, P);