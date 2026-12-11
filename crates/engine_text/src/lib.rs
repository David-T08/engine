use cosmic_text::{Attrs, Buffer, FontSystem, Metrics, Shaping, SwashCache};
use glam::Vec2;

use crate::atlas::GlyphAtlas;

pub mod atlas;

pub mod prelude {
    pub use crate::TextSystem;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

pub struct TextSystem {
    font_system: FontSystem,
    swash_cache: SwashCache,
    atlas: atlas::GlyphAtlas,
}

#[derive(Debug, Clone, Copy)]
pub struct TextGlyph {
    pub offset: Vec2,
    pub size: Vec2,
    pub uv_min: Vec2,
    pub uv_max: Vec2,
}

#[derive(Debug, Clone, Copy)]
pub struct TextRequest<'a> {
    pub content: &'a str,

    /// Font size (em height), in physical pixels.
    pub font_size: f32,

    /// Line height as a multiplier of `font_size`
    pub line_height: f32,

    /// Maximum line width in physical pixels before wrapping
    pub max_width: Option<f32>,

    /// Horizontal text alignment
    pub align: TextAlign,
}
pub struct ShapedText {
    pub glyphs: Vec<TextGlyph>,
    pub size: Vec2,
}

impl TextSystem {
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
            atlas: GlyphAtlas::new(1024),
        }
    }

    pub fn shape(&mut self, request: &TextRequest) -> ShapedText {
        let font_size = request.font_size;
        if !font_size.is_finite() || font_size <= 0.0 || request.content.is_empty() {
            return ShapedText {
                glyphs: Vec::new(),
                size: Vec2::ZERO,
            };
        }

        let line_height = (font_size * request.line_height).max(1.0);
        if !line_height.is_finite() {
            return ShapedText {
                glyphs: Vec::new(),
                size: Vec2::ZERO,
            };
        }

        let metrics = Metrics::new(request.font_size, request.font_size * request.line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);

        let align = match request.align {
            TextAlign::Left => cosmic_text::Align::Left,
            TextAlign::Center => cosmic_text::Align::Center,
            TextAlign::Right => cosmic_text::Align::Right,
        };

        buffer.set_size(request.max_width, None);
        buffer.set_text(request.content, &Attrs::new(), Shaping::Advanced, Some(align));
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut glyphs = Vec::new();
        let mut size = Vec2::ZERO;

        for run in buffer.layout_runs() {
            size.x = size.x.max(run.line_w);
            size.y = size.y.max(run.line_top + metrics.line_height);

            for glyph in run.glyphs.iter() {
                let physical = glyph.physical((0.0, 0.0), 1.0);

                let Some(entry) = self.atlas.get_or_insert(
                    physical.cache_key,
                    &mut self.font_system,
                    &mut self.swash_cache,
                ) else {
                    continue;
                };

                glyphs.push(TextGlyph {
                    offset: Vec2::new(
                        (physical.x + entry.left) as f32,
                        (run.line_y as i32 + physical.y - entry.top) as f32,
                    ),
                    size: entry.size,
                    uv_min: entry.uv_min,
                    uv_max: entry.uv_max,
                });
            }
        }

        ShapedText { glyphs, size }
    }

    pub fn atlas(&self) -> &GlyphAtlas {
        &self.atlas
    }

    pub fn atlas_mut(&mut self) -> &mut GlyphAtlas {
        &mut self.atlas
    }
}
