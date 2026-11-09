use std::ops::Deref;

use hecs::Entity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildOf(pub(crate) Entity);

impl ChildOf {
    pub fn parent(&self) -> Entity {
        self.0
    }
}

impl Deref for ChildOf {
    type Target = Entity;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Children(pub(crate) Vec<Entity>);

impl Children {
    pub fn iter(&self) -> impl Iterator<Item = Entity> + '_ {
        self.0.iter().copied()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn contains(&self, entity: Entity) -> bool {
        self.0.contains(&entity)
    }

    pub fn first(&self) -> Option<Entity> {
        self.0.first().copied()
    }

    pub fn get(&self, index: usize) -> Option<Entity> {
        self.0.get(index).copied()
    }
}

impl Deref for Children {
    type Target = [Entity];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a Children {
    type Item = &'a Entity;
    type IntoIter = std::slice::Iter<'a, Entity>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests;
