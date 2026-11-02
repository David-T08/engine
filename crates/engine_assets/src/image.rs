use std::path::Path;

use crate::AssetResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Filter {
    #[default]
    Linear,
    Nearest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Wrap {
    #[default]
    Clamp,
    Repeat,
}

#[derive(Default)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
    pub color_space: ColorSpace,
    pub filter: Filter,
    pub wrap: Wrap,
}

#[derive(Default)]
pub enum ColorSpace {
    Srgb,
    #[default]
    Linear,
}

pub fn load_image(path: &Path, filter: Filter, wrap: Wrap) -> AssetResult<Image> {
    let img = image::open(path)?.to_rgba8();
    let (width, height) = img.dimensions();

    Ok(Image {
        width,
        height,
        data: img.into_raw(),
        color_space: ColorSpace::Srgb,
        filter,
        wrap,
    })
}

pub fn missing_texture_image() -> Image {
    const SIZE: u32 = 8;
    const PURPLE: [u8; 4] = [255, 0, 255, 255];
    const BLACK: [u8; 4] = [0, 0, 0, 255];

    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let pixel = if (x + y) % 2 == 0 { PURPLE } else { BLACK };
            data.extend_from_slice(&pixel);
        }
    }

    Image {
        width: SIZE,
        height: SIZE,
        data,
        color_space: ColorSpace::Srgb,
        filter: Filter::Nearest,
        wrap: Wrap::Clamp,
    }
}
