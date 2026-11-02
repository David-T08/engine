use std::num::NonZeroU32;

use engine_util::Id;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct TextureId(NonZeroU32);

impl Id for TextureId {
    fn from_raw(raw: NonZeroU32) -> Self {
        Self(raw)
    }

    fn raw(self) -> NonZeroU32 {
        self.0
    }
}

impl std::fmt::Display for TextureId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TextureId({})", self.0)
    }
}

impl TextureId {
    pub const MISSING: TextureId = TextureId(NonZeroU32::MIN);
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct MeshId(NonZeroU32);

impl Id for MeshId {
    fn from_raw(raw: NonZeroU32) -> Self {
        Self(raw)
    }

    fn raw(self) -> NonZeroU32 {
        self.0
    }
}

impl std::fmt::Display for MeshId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MeshId({})", self.0)
    }
}
