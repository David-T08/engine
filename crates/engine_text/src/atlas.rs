use std::collections::HashMap;

use cosmic_text::{CacheKey, FontSystem, SwashCache, SwashContent};
use etagere::{AtlasAllocator, size2};
use glam::{UVec2, Vec2};

const PADDING: i32 = 1;
const WHITE_SIZE: u32 = 4;

#[derive(Debug, Clone, Copy)]
pub(crate) struct AtlasEntry {
    pub left: i32,
    pub top: i32,
    pub size: Vec2,
    pub uv_min: Vec2,
    pub uv_max: Vec2,
}

pub struct GlyphAtlas {
    size: u32,
    allocator: AtlasAllocator,
    pixels: Vec<u8>,
    entries: HashMap<CacheKey, Option<AtlasEntry>>,
    dirty: Option<(UVec2, UVec2)>,
    generation: u32,
    white_uv: Vec2,
}

impl GlyphAtlas {
    pub fn new(size: u32) -> Self {
        let mut atlas = Self {
            size,
            allocator: AtlasAllocator::new(size2(size as i32, size as i32)),
            pixels: vec![0; (size * size * 4) as usize],
            entries: HashMap::new(),
            dirty: None,
            generation: 0,
            white_uv: Vec2::ZERO,
        };
        atlas.reserve_white();
        atlas
    }

    pub fn white_uv(&self) -> Vec2 {
        self.white_uv
    }

    fn reserve_white(&mut self) {
        let side = WHITE_SIZE as i32 + PADDING;
        let alloc = self
            .allocator
            .allocate(size2(side, side))
            .expect("atlas too small for the white block");

        let min = UVec2::new(alloc.rectangle.min.x as u32, alloc.rectangle.min.y as u32);
        let max = min + UVec2::splat(WHITE_SIZE);

        for y in min.y..max.y {
            for x in min.x..max.x {
                self.set_pixel(x, y, [255, 255, 255, 255]);
            }
        }

        self.mark_dirty(min, max);
        self.white_uv = (min.as_vec2() + Vec2::splat(WHITE_SIZE as f32 / 2.0)) / self.size as f32;
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn generation(&self) -> u32 {
        self.generation
    }

    pub fn take_dirty(&mut self) -> Option<(UVec2, UVec2)> {
        self.dirty.take()
    }

    pub(crate) fn get_or_insert(
        &mut self,
        key: CacheKey,
        font_system: &mut FontSystem,
        swash_cache: &mut SwashCache,
    ) -> Option<AtlasEntry> {
        if let Some(entry) = self.entries.get(&key) {
            return *entry;
        }

        let Some(image) = swash_cache.get_image(font_system, key) else {
            self.entries.insert(key, None);
            return None;
        };

        let w = image.placement.width as i32;
        let h = image.placement.height as i32;
        if w == 0 || h == 0 {
            self.entries.insert(key, None);
            return None;
        }

        let Some(alloc) = self.allocator.allocate(size2(w + PADDING, h + PADDING)) else {
            log::warn!("glyph atlas full, glyph {} skipped", key.glyph_id);
            return None;
        };
        let x0 = alloc.rectangle.min.x;
        let y0 = alloc.rectangle.min.y;

        for py in 0..h {
            for px in 0..w {
                let i = (py * w + px) as usize;
                let rgba = match image.content {
                    SwashContent::Mask => [255, 255, 255, image.data[i]],
                    SwashContent::Color => {
                        let j = i * 4;
                        [
                            image.data[j],
                            image.data[j + 1],
                            image.data[j + 2],
                            image.data[j + 3],
                        ]
                    }
                    SwashContent::SubpixelMask => [255, 255, 255, image.data[i * 4]],
                };
                self.set_pixel((x0 + px) as u32, (y0 + py) as u32, rgba);
            }
        }

        let min = UVec2::new(x0 as u32, y0 as u32);
        let max = min + UVec2::new(w as u32, h as u32);
        self.mark_dirty(min, max);

        let atlas_size = self.size as f32;
        let entry = AtlasEntry {
            left: image.placement.left,
            top: image.placement.top,
            size: Vec2::new(w as f32, h as f32),
            uv_min: min.as_vec2() / atlas_size,
            uv_max: max.as_vec2() / atlas_size,
        };

        self.entries.insert(key, Some(entry));
        Some(entry)
    }

    fn set_pixel(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        let i = ((y * self.size + x) * 4) as usize;
        self.pixels[i..i + 4].copy_from_slice(&rgba);
    }

    fn mark_dirty(&mut self, min: UVec2, max: UVec2) {
        self.dirty = Some(match self.dirty {
            Some((old_min, old_max)) => (old_min.min(min), old_max.max(max)),
            None => (min, max),
        });
    }
}

#[cfg(test)]
mod tests {
    use cosmic_text::{Attrs, Buffer, Metrics, Shaping};

    use super::*;

    fn keys(font_system: &mut FontSystem, text: &str) -> Vec<CacheKey> {
        let mut buffer = Buffer::new(font_system, Metrics::new(24.0, 30.0));
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer.shape_until_scroll(font_system, false);
        buffer
            .layout_runs()
            .flat_map(|run| {
                run.glyphs
                    .iter()
                    .map(|g| g.physical((0.0, 0.0), 1.0).cache_key)
            })
            .collect()
    }

    #[test]
    fn same_glyph_reuses_entry_and_space_has_none() {
        let mut fs = FontSystem::new();
        let mut cache = SwashCache::new();
        let mut atlas = GlyphAtlas::new(256);

        let k = keys(&mut fs, "A A");
        let a1 = atlas.get_or_insert(k[0], &mut fs, &mut cache).unwrap();
        assert!(atlas.take_dirty().is_some());

        let space = atlas.get_or_insert(k[1], &mut fs, &mut cache);
        assert!(space.is_none());

        let a2 = atlas.get_or_insert(k[0], &mut fs, &mut cache).unwrap();
        assert_eq!(a1.uv_min, a2.uv_min);
        assert!(
            atlas.take_dirty().is_none(),
            "cached glyph must not dirty the atlas"
        );

        assert!(a1.uv_max.x > a1.uv_min.x && a1.uv_max.y > a1.uv_min.y);
        assert!(atlas.pixels().chunks(4).any(|p| p[3] > 0));
    }

    #[test]
    fn white_block_is_reserved_and_white_around_its_center() {
        let mut atlas = GlyphAtlas::new(256);

        assert!(
            atlas.take_dirty().is_some(),
            "new atlas must upload the white block"
        );

        let center = atlas.white_uv() * atlas.size() as f32;
        for dy in [-1.0, 0.0] {
            for dx in [-1.0, 0.0] {
                let x = (center.x + dx) as u32;
                let y = (center.y + dy) as u32;
                let i = ((y * atlas.size() + x) * 4) as usize;
                assert_eq!(&atlas.pixels()[i..i + 4], &[255, 255, 255, 255]);
            }
        }
    }

    #[test]
    fn glyphs_do_not_overlap_the_white_block() {
        let mut fs = FontSystem::new();
        let mut cache = SwashCache::new();
        let mut atlas = GlyphAtlas::new(256);
        let white = atlas.white_uv();

        for key in keys(&mut fs, "Hello") {
            if let Some(entry) = atlas.get_or_insert(key, &mut fs, &mut cache) {
                let inside = white.x >= entry.uv_min.x
                    && white.x < entry.uv_max.x
                    && white.y >= entry.uv_min.y
                    && white.y < entry.uv_max.y;
                assert!(!inside);
            }
        }
    }
}
