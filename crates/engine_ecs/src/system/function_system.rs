use std::marker::PhantomData;

use super::{IntoSystem, System, World, ParamTuple, SystemAccess, WorldAccess};
use super::param::SystemParam;

pub struct FunctionSystem<F, Marker: ParamTuple> {
    function: F,
    access: SystemAccess,
    state: Option<Marker::State>,
    _marker: PhantomData<Marker>
}

pub struct ExclusiveFunctionSystem<F> {
    access: SystemAccess,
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
                let mut combined = WorldAccess::new();
            
                $(
                    let mut param = WorldAccess::new();
                    <$T as SystemParam>::access(&mut param);
            
                    if !combined.is_compatible(&param) {
                        panic!(
                            "system `{}` has conflicting access: {}",
                            std::any::type_name::<F>(),
                            combined.conflicts(&param),
                        );
                    }
            
                    combined.extend(&param);
                )*
                
                Self::System {
                    function: self,
                    state: None,
                    access: SystemAccess::from_world_access(combined),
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
            
                let _world: &World = world;
                (self.function)($($T::fetch(_world, $T)),*)
            }

            #[allow(non_snake_case)]
            fn apply(&mut self, _world: &mut World) {
                if let Some(($($T,)*)) = &mut self.state {
                    $($T::apply($T, _world);)*
                }
            }

            fn access(&self) -> &SystemAccess {
                &self.access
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

    fn access(&self) -> &SystemAccess {
        &self.access
    }
}

pub struct ExclusiveMarker;

impl<F> IntoSystem<ExclusiveMarker> for F
where
    F: FnMut(&mut World) + Send + Sync + 'static,
{
    type System = ExclusiveFunctionSystem<F>;

    fn into_system(self) -> Self::System {
        ExclusiveFunctionSystem { 
            function: self,
            access: SystemAccess::Exclusive
        }
    }
}

variadics_please::all_tuples!(impl_function_system, 0, 15, P);