use engine_core::prelude::*;
use engine_ecs::prelude::*;
use engine_text::{TextAlign, TextRequest, TextSystem};

use crate::prelude::*;

impl From<TextAlignX> for TextAlign {
    fn from(value: TextAlignX) -> Self {
        match value {
            TextAlignX::Left => Self::Left,
            TextAlignX::Center => Self::Center,
            TextAlignX::Right => Self::Right,
        }
    }
}

pub fn shape_text(
    window: Res<Window>,
    mut text_system: ResMut<TextSystem>,
    mut texts: Query<(&Text, &ComputedUiNode, &mut ComputedText)>,
) {
    let scale = window.scale_factor();
    let generation = text_system.atlas().generation();

    for (text, node, computed) in texts.iter() {
        let rect = node.rect();
        if rect.is_empty() {
            continue;
        }

        let font_size = text.font_size * scale;
        let wrap_width = rect.size.x;

        if computed.is_shaped_with(&text.content, font_size, text.line_height, wrap_width, generation, text.align_x) {
            continue;
        }

        let shaped = text_system.shape(&TextRequest {
            content: &text.content,
            font_size,
            line_height: text.line_height,
            max_width: Some(wrap_width),
            align: text.align_x.into()
        });

        computed.set(
            shaped.glyphs,
            shaped.size,
            ShapedWith {
                content: text.content.clone(),
                font_size,
                wrap_width,
                atlas_generation: generation,
                line_height: text.line_height,
                align_x: text.align_x,
            },
        );
    }
}
