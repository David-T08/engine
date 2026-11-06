use super::prelude::*;
use crate::access::WorldAccess;
use crate::system::param::SystemParam;
use crate::query::access::QueryAccess;

pub mod access;

pub struct Query<'w, Q: hecs::Query> {
    borrow: hecs::QueryBorrow<'w, Q>,
}

impl<Q: hecs::Query + QueryAccess + 'static> SystemParam for Query<'_, Q> {
    type Item<'w, 's> = Query<'w, Q>;
    type State = ();

    fn init_state(_world: &mut World) -> Self::State {}
    fn apply(_state: &mut Self::State, _world: &mut World) {}
    
    fn fetch<'w, 's>(world: &'w World, _state: &'s mut Self::State) -> Self::Item<'w, 's> {
        Query {
            borrow: world.query::<Q>()
        }
    }

    fn access(access: &mut WorldAccess) {
        Q::accesses(&mut access.components);
    }
}

impl<'w, Q: hecs::Query> Query<'w, Q> {
    pub fn iter(&mut self) -> hecs::QueryIter<'_, Q> {
        self.borrow.iter()
    }
}

impl<'a, 'w, Q: hecs::Query> IntoIterator for &'a mut Query<'w, Q> {
    type Item = <hecs::QueryIter<'a, Q> as Iterator>::Item;
    type IntoIter = hecs::QueryIter<'a, Q>;

    fn into_iter(self) -> Self::IntoIter {
        self.borrow.iter()
    }
}