use crate::access::{Access, TypeDesc};

pub trait QueryAccess {
    const READ_ONLY: bool;

    fn accesses(access: &mut Access);
}

impl<T: hecs::Component> QueryAccess for &T {
    const READ_ONLY: bool = true;

    fn accesses(access: &mut Access) {
        access.add_read(TypeDesc::of::<T>());
    }
}

impl<T: hecs::Component> QueryAccess for &mut T {
    const READ_ONLY: bool = false;

    fn accesses(access: &mut Access) {
        access.add_write(TypeDesc::of::<T>());
    }
}

impl<Q: QueryAccess> QueryAccess for Option<Q> {
    const READ_ONLY: bool = Q::READ_ONLY;

    fn accesses(access: &mut Access) {
        Q::accesses(access);
    }
}

impl QueryAccess for hecs::Entity {
    const READ_ONLY: bool = true;

    fn accesses(_access: &mut Access) {}
}

impl<Q: QueryAccess, R: hecs::Query> QueryAccess for hecs::With<Q, R> {
    const READ_ONLY: bool = Q::READ_ONLY;

    fn accesses(access: &mut Access) {
        Q::accesses(access);
    }
}

impl<Q: QueryAccess, R: hecs::Query> QueryAccess for hecs::Without<Q, R> {
    const READ_ONLY: bool = Q::READ_ONLY;

    fn accesses(access: &mut Access) {
        Q::accesses(access);
    }
}

macro_rules! impl_tuple_access {
    ($($T:ident),*) => {
        impl<$($T: QueryAccess),*> QueryAccess for ($($T,)*) {
            const READ_ONLY: bool = true $(&& $T::READ_ONLY)*;

            fn accesses(_access: &mut Access) {
                $($T::accesses(_access);)*
            }
        }
    };
}

variadics_please::all_tuples!(impl_tuple_access, 0, 15, P);
