use engine_core::color::Color;
use engine_text::TextGlyph;
use glam::Vec2;

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum TextAlignX {
    #[default]
    Left,
    Center,
    Right,
}

impl TextAlignX {
    pub const fn factor(self) -> f32 {
        match self {
            Self::Left => 0.0,
            Self::Center => 0.5,
            Self::Right => 1.0,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, Eq, PartialEq)]
pub enum TextAlignY {
    #[default]
    Top,
    Center,
    Bottom,
}

impl TextAlignY {
    pub const fn factor(self) -> f32 {
        match self {
            Self::Top => 0.0,
            Self::Center => 0.5,
            Self::Bottom => 1.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Text {
    pub color: Color,
    pub content: String,
    pub font_size: f32,
    pub line_height: f32,

    pub align_x: TextAlignX,
    pub align_y: TextAlignY,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            content: String::new(),

            font_size: 16.0,
            line_height: 1.2,

            align_x: Default::default(),
            align_y: Default::default(),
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

impl Text {
    pub fn with_align(mut self, x: TextAlignX, y: TextAlignY) -> Self {
        self.align_x = x;
        self.align_y = y;
        self
    }

    pub fn align_left(mut self) -> Self {
        self.align_x = TextAlignX::Left;
        self
    }

    pub fn align_center_x(mut self) -> Self {
        self.align_x = TextAlignX::Center;
        self
    }

    pub fn align_right(mut self) -> Self {
        self.align_x = TextAlignX::Right;
        self
    }

    pub fn align_top(mut self) -> Self {
        self.align_y = TextAlignY::Top;
        self
    }

    pub fn align_center_y(mut self) -> Self {
        self.align_y = TextAlignY::Center;
        self
    }

    pub fn align_bottom(mut self) -> Self {
        self.align_y = TextAlignY::Bottom;
        self
    }

    pub fn align_center(self) -> Self {
        self.align_center_x().align_center_y()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ShapedWith {
    pub content: String,
    pub font_size: f32,
    pub wrap_width: f32,
    pub atlas_generation: u32,
    pub line_height: f32,
    pub align_x: TextAlignX,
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

    pub(crate) fn is_shaped_with(
        &self,
        content: &str,
        font_size: f32,
        line_height: f32,
        wrap_width: f32,
        generation: u32,
        align_x: TextAlignX,
    ) -> bool {
        self.shaped_with.as_ref().is_some_and(|s| {
            s.content == content
                && s.line_height == line_height
                && s.align_x == align_x
                && s.font_size == font_size
                && s.wrap_width == wrap_width
                && s.atlas_generation == generation
        })
    }
}
