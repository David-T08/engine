use super::prelude::*;
use crate::system::param::SystemParam;

pub struct Query<'w, Q: hecs::Query> {
    borrow: hecs::QueryBorrow<'w, Q>
}

impl<Q: hecs::Query + 'static> SystemParam for Query<'_, Q> {
    type Item<'w> = Query<'w, Q>;

    fn fetch<'w>(world: &'w World) -> Self::Item<'w> {
        Query {
            borrow: world.query::<Q>()
        }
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