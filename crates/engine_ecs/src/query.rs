use std::marker::PhantomData;

use super::prelude::*;
use crate::system::param::SystemParam;

pub struct Query<'w, Q: hecs::Query> {
    world: &'w World,
    _marker: PhantomData<fn() -> Q>
}

impl<Q: hecs::Query + 'static> SystemParam for Query<'_, Q> {
    type Item<'w> = Query<'w, Q>;

    fn fetch<'w>(world: &'w World) -> Self::Item<'w> {
        Query {
            world,
            _marker: PhantomData,
        }
    }
}

impl<'w, Q: hecs::Query> Query<'w, Q> {
    pub fn iter(&self) -> hecs::QueryBorrow<'w, Q> {
        self.world.entities.query::<Q>()
    }
}