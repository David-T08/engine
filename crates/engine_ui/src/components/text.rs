use engine_core::color::Color;
use engine_text::TextGlyph;
use glam::Vec2;

#[derive(Debug, Clone)]
pub struct Text {
    pub content: String,
    pub font_size: f32,
    pub color: Color,
    pub line_height: f32,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            content: String::new(),
            font_size: 16.0,
            color: Color::WHITE,
            line_height: 1.2
        }
    }
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            ..Default::default()
        }
    }

    pub fn with_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn with_line_height(mut self, height: f32) -> Self {
        self.line_height = height;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShapedWith {
    pub content: String,
    pub font_size: f32,
    pub wrap_width: f32,
    pub atlas_generation: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ComputedText {
    glyphs: Vec<TextGlyph>,
    size: Vec2,
    shaped_with: Option<ShapedWith>,
}

impl ComputedText {
    pub fn glyphs(&self) -> &[TextGlyph] {
        &self.glyphs
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }
}

impl ComputedText {
    pub(crate) fn set(&mut self, glyphs: Vec<TextGlyph>, size: Vec2, shaped_with: ShapedWith) {
        self.glyphs = glyphs;
        self.size = size;
        self.shaped_with = Some(shaped_with);
    }

    pub(crate) fn is_shaped_with(&self, content: &str, font_size: f32, wrap_width: f32, generation: u32) -> bool {
        self.shaped_with.as_ref().is_some_and(|s| {
            s.content == content
                && s.font_size == font_size
                && s.wrap_width == wrap_width
                && s.atlas_generation == generation
        })
    }
}