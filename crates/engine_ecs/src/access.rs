use std::any::TypeId;
use std::collections::HashSet;
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Copy)]
pub struct TypeDesc {
    id: TypeId,
    name: &'static str,
}

impl TypeDesc {
    pub fn of<T: 'static>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: std::any::type_name::<T>(),
        }
    }

    pub fn id(&self) -> TypeId {
        self.id
    }

    pub fn name(&self) -> &'static str {
        self.name
    }
}

impl PartialEq for TypeDesc {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for TypeDesc {}

impl Hash for TypeDesc {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl fmt::Display for TypeDesc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeSet(HashSet<TypeDesc>);

impl TypeSet {
    pub fn new() -> Self {
        Self(HashSet::new())
    }

    pub fn insert(&mut self, desc: TypeDesc) {
        self.0.insert(desc);
    }

    pub fn remove(&mut self, desc: TypeDesc) {
        self.0.remove(&desc);
    }

    pub fn contains(&self, desc: TypeDesc) -> bool {
        self.0.contains(&desc)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = TypeDesc> + '_ {
        self.0.iter().copied()
    }

    pub fn union(&self, other: &Self) -> Self {
        Self(self.0.union(&other.0).copied().collect())
    }

    pub fn intersection(&self, other: &Self) -> Self {
        Self(self.0.intersection(&other.0).copied().collect())
    }

    pub fn difference(&self, other: &Self) -> Self {
        Self(self.0.difference(&other.0).copied().collect())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvertibleTypeSet {
    Included(TypeSet),
    Excluded(TypeSet),
}

impl Default for InvertibleTypeSet {
    fn default() -> Self {
        Self::new()
    }
}

impl InvertibleTypeSet {
    pub fn new() -> Self {
        Self::Included(TypeSet::new())
    }

    pub fn all() -> Self {
        Self::Excluded(TypeSet::new())
    }

    pub fn insert(&mut self, desc: TypeDesc) {
        match self {
            Self::Included(set) => set.insert(desc),
            Self::Excluded(set) => set.remove(desc),
        }
    }

    pub fn remove(&mut self, desc: TypeDesc) {
        match self {
            Self::Included(set) => set.remove(desc),
            Self::Excluded(set) => set.insert(desc),
        }
    }

    pub fn contains(&self, desc: TypeDesc) -> bool {
        match self {
            Self::Included(set) => set.contains(desc),
            Self::Excluded(set) => !set.contains(desc),
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Self::Included(set) => set.is_empty(),
            Self::Excluded(_) => false,
        }
    }

    pub fn is_all(&self) -> bool {
        matches!(self, Self::Excluded(set) if set.is_empty())
    }

    pub fn union(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Included(a), Self::Included(b)) => Self::Included(a.union(b)),
            (Self::Included(a), Self::Excluded(b)) | (Self::Excluded(b), Self::Included(a)) => {
                Self::Excluded(b.difference(a))
            }
            (Self::Excluded(a), Self::Excluded(b)) => Self::Excluded(a.intersection(b)),
        }
    }

    pub fn intersection(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Included(a), Self::Included(b)) => Self::Included(a.intersection(b)),
            (Self::Included(a), Self::Excluded(b)) | (Self::Excluded(b), Self::Included(a)) => {
                Self::Included(a.difference(b))
            }
            (Self::Excluded(a), Self::Excluded(b)) => Self::Excluded(a.union(b)),
        }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        !self.intersection(other).is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conflicts {
    All,
    Individual(TypeSet),
}

impl Conflicts {
    pub fn none() -> Self {
        Self::Individual(TypeSet::new())
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Individual(set) if set.is_empty())
    }

    fn from_set(set: InvertibleTypeSet) -> Self {
        match set {
            InvertibleTypeSet::Included(set) => Self::Individual(set),
            InvertibleTypeSet::Excluded(_) => Self::All,
        }
    }

    fn merge(self, other: Self) -> Self {
        match (self, other) {
            (Self::All, _) | (_, Self::All) => Self::All,
            (Self::Individual(a), Self::Individual(b)) => Self::Individual(a.union(&b)),
        }
    }
}

impl fmt::Display for Conflicts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("everything"),
            Self::Individual(set) => {
                let mut names: Vec<&str> = set.iter().map(|desc| desc.name()).collect();
                names.sort_unstable();
                f.write_str(&names.join(", "))
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Access {
    reads: InvertibleTypeSet,
    writes: InvertibleTypeSet,
}

impl Access {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read_all() -> Self {
        Self {
            reads: InvertibleTypeSet::all(),
            writes: InvertibleTypeSet::new(),
        }
    }

    pub fn write_all() -> Self {
        Self {
            reads: InvertibleTypeSet::all(),
            writes: InvertibleTypeSet::all(),
        }
    }

    pub fn add_read(&mut self, desc: TypeDesc) {
        self.reads.insert(desc);
    }

    pub fn add_write(&mut self, desc: TypeDesc) {
        self.reads.insert(desc);
        self.writes.insert(desc);
    }

    pub fn has_read(&self, desc: TypeDesc) -> bool {
        self.reads.contains(desc)
    }

    pub fn has_write(&self, desc: TypeDesc) -> bool {
        self.writes.contains(desc)
    }

    pub fn has_any_read(&self) -> bool {
        !self.reads.is_empty()
    }

    pub fn has_any_write(&self) -> bool {
        !self.writes.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.reads.is_empty()
    }

    pub fn extend(&mut self, other: &Self) {
        self.reads = self.reads.union(&other.reads);
        self.writes = self.writes.union(&other.writes);
    }

    pub fn is_compatible(&self, other: &Self) -> bool {
        !self.writes.intersects(&other.reads) && !other.writes.intersects(&self.reads)
    }

    pub fn conflicts(&self, other: &Self) -> Conflicts {
        let ours = Conflicts::from_set(self.writes.intersection(&other.reads));
        let theirs = Conflicts::from_set(other.writes.intersection(&self.reads));
        ours.merge(theirs)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldAccess {
    pub components: Access,
    pub resources: Access,
}

impl WorldAccess {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty() && self.resources.is_empty()
    }

    pub fn extend(&mut self, other: &Self) {
        self.components.extend(&other.components);
        self.resources.extend(&other.resources);
    }

    pub fn is_compatible(&self, other: &Self) -> bool {
        self.components.is_compatible(&other.components)
            && self.resources.is_compatible(&other.resources)
    }

    pub fn conflicts(&self, other: &Self) -> WorldConflicts {
        WorldConflicts {
            components: self.components.conflicts(&other.components),
            resources: self.resources.conflicts(&other.resources),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldConflicts {
    pub components: Conflicts,
    pub resources: Conflicts,
}

impl WorldConflicts {
    pub fn is_empty(&self) -> bool {
        self.components.is_empty() && self.resources.is_empty()
    }
}

impl fmt::Display for WorldConflicts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        if !self.components.is_empty() {
            parts.push(format!("components: {}", self.components));
        }
        if !self.resources.is_empty() {
            parts.push(format!("resources: {}", self.resources));
        }
        f.write_str(&parts.join("; "))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SystemAccess {
    #[default]
    None,
    Shared(WorldAccess),
    Exclusive,
}

impl SystemAccess {
    pub fn from_world_access(access: WorldAccess) -> Self {
        if access.is_empty() {
            Self::None
        } else {
            Self::Shared(access)
        }
    }

    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn is_shared(&self) -> bool {
        matches!(self, Self::Shared(_))
    }

    pub fn is_exclusive(&self) -> bool {
        matches!(self, Self::Exclusive)
    }

    pub fn is_compatible(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::None, _) | (_, Self::None) => true,
            (Self::Exclusive, _) | (_, Self::Exclusive) => false,
            (Self::Shared(a), Self::Shared(b)) => a.is_compatible(b),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct A;
    struct B;
    struct C;

    fn a() -> TypeDesc {
        TypeDesc::of::<A>()
    }
    fn b() -> TypeDesc {
        TypeDesc::of::<B>()
    }
    fn c() -> TypeDesc {
        TypeDesc::of::<C>()
    }

    fn included(items: &[TypeDesc]) -> InvertibleTypeSet {
        let mut set = InvertibleTypeSet::new();
        for &item in items {
            set.insert(item);
        }
        set
    }

    fn excluded(items: &[TypeDesc]) -> InvertibleTypeSet {
        let mut set = InvertibleTypeSet::all();
        for &item in items {
            set.remove(item);
        }
        set
    }

    #[test]
    fn invertible_intersections() {
        assert!(included(&[a(), b()]).intersects(&included(&[b(), c()])));
        assert!(!included(&[a()]).intersects(&included(&[b()])));
        assert!(included(&[a(), b()]).intersects(&excluded(&[a()])));
        assert!(!included(&[a()]).intersects(&excluded(&[a()])));
        assert!(excluded(&[a()]).intersects(&included(&[b()])));
        assert!(excluded(&[a()]).intersects(&excluded(&[b()])));
    }

    #[test]
    fn invertible_unions() {
        assert!(included(&[a()]).union(&included(&[b()])).contains(b()));
        let u = included(&[a()]).union(&excluded(&[a(), b()]));
        assert!(u.contains(a()) && !u.contains(b()) && u.contains(c()));
        let u = excluded(&[a(), b()]).union(&excluded(&[b(), c()]));
        assert!(u.contains(a()) && !u.contains(b()) && u.contains(c()));
    }

    #[test]
    fn is_empty_only_for_empty_included() {
        assert!(InvertibleTypeSet::new().is_empty());
        assert!(!excluded(&[a()]).is_empty());
        assert!(InvertibleTypeSet::all().is_all());
        assert!(!excluded(&[a()]).is_all());
    }

    #[test]
    fn reads_never_conflict() {
        let mut x = Access::new();
        x.add_read(a());
        let mut y = Access::new();
        y.add_read(a());
        assert!(x.is_compatible(&y));
        assert!(x.conflicts(&y).is_empty());
    }

    #[test]
    fn write_conflicts_with_read_and_write() {
        let mut w = Access::new();
        w.add_write(a());
        let mut r = Access::new();
        r.add_read(a());
        assert!(!w.is_compatible(&r));
        assert!(!r.is_compatible(&w));
        assert!(!w.is_compatible(&w.clone()));
        assert_eq!(
            w.conflicts(&r),
            Conflicts::Individual({
                let mut s = TypeSet::new();
                s.insert(a());
                s
            })
        );
    }

    #[test]
    fn disjoint_writes_are_compatible() {
        let mut x = Access::new();
        x.add_write(a());
        let mut y = Access::new();
        y.add_write(b());
        assert!(x.is_compatible(&y));
    }

    #[test]
    fn write_all_conflicts_with_everything_but_empty() {
        let all = Access::write_all();
        let mut r = Access::new();
        r.add_read(c());
        assert!(!all.is_compatible(&r));
        assert_eq!(
            all.conflicts(&r),
            Conflicts::Individual({
                let mut s = TypeSet::new();
                s.insert(c());
                s
            })
        );
        assert!(all.is_compatible(&Access::new()));
        assert_eq!(all.conflicts(&Access::write_all()), Conflicts::All);
    }

    #[test]
    fn components_and_resources_do_not_mix() {
        let mut x = WorldAccess::new();
        x.components.add_write(a());
        let mut y = WorldAccess::new();
        y.resources.add_write(a());
        assert!(x.is_compatible(&y));
    }

    #[test]
    fn system_access_rules() {
        let mut shared = WorldAccess::new();
        shared.components.add_read(a());
        let shared = SystemAccess::from_world_access(shared);
        assert!(SystemAccess::None.is_compatible(&SystemAccess::Exclusive));
        assert!(!shared.is_compatible(&SystemAccess::Exclusive));
        assert!(!SystemAccess::Exclusive.is_compatible(&SystemAccess::Exclusive));
        assert!(shared.is_compatible(&shared.clone()));
        assert!(SystemAccess::from_world_access(WorldAccess::new()).is_none());
    }

    #[test]
    fn display_names_conflicts() {
        let mut x = WorldAccess::new();
        x.components.add_write(a());
        let mut y = WorldAccess::new();
        y.components.add_read(a());
        let text = x.conflicts(&y).to_string();
        assert!(text.contains("components:") && text.contains("A"), "{text}");
    }
}
