#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

impl Color {
    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    pub const TRANSPARENT: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
    pub const RED: Self = Self::rgb(1.0, 0.0, 0.0);
    pub const GREEN: Self = Self::rgb(0.0, 1.0, 0.0);
    pub const BLUE: Self = Self::rgb(0.0, 0.0, 1.0);
    pub const YELLOW: Self = Self::rgb(1.0, 1.0, 0.0);
    pub const CYAN: Self = Self::rgb(0.0, 1.0, 1.0);
    pub const MAGENTA: Self = Self::rgb(1.0, 0.0, 1.0);
    pub const GRAY: Self = Self::rgb(0.5, 0.5, 0.5);

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::rgba_u8(r, g, b, 255)
    }

    pub const fn rgba_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub fn hex(hex: &str) -> Option<Self> {
        let hex = hex.strip_prefix('#').unwrap_or(hex);
        let digit = |i: usize| u8::from_str_radix(hex.get(i..i + 1)?, 16).ok();
        let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();

        match hex.len() {
            3 => Some(Self::rgb_u8(digit(0)? * 17, digit(1)? * 17, digit(2)? * 17)),
            4 => Some(Self::rgba_u8(
                digit(0)? * 17,
                digit(1)? * 17,
                digit(2)? * 17,
                digit(3)? * 17,
            )),
            6 => Some(Self::rgb_u8(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Self::rgba_u8(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            _ => None,
        }
    }

    pub fn hsv(hue: f32, saturation: f32, value: f32) -> Self {
        let h = hue.rem_euclid(360.0) / 60.0;
        let c = value * saturation;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let m = value - c;

        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };

        Self::rgb(r + m, g + m, b + m)
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }

    pub fn lighten(self, amount: f32) -> Self {
        self.lerp(Self::WHITE.with_alpha(self.a), amount)
    }

    pub fn darken(self, amount: f32) -> Self {
        self.lerp(Self::BLACK.with_alpha(self.a), amount)
    }

    pub fn to_linear(self) -> [f32; 4] {
        [
            srgb_to_linear(self.r),
            srgb_to_linear(self.g),
            srgb_to_linear(self.b),
            self.a,
        ]
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn hex_forms() {
        assert_eq!(Color::hex("#ff0000"), Some(Color::RED));
        assert_eq!(Color::hex("00ff00"), Some(Color::GREEN));
        assert_eq!(Color::hex("#00f"), Some(Color::BLUE));
        assert_eq!(Color::hex("#ffffff80").unwrap().a, 128.0 / 255.0);
        assert_eq!(Color::hex("#f008").unwrap().a, 136.0 / 255.0);
        assert_eq!(Color::hex("#ggg"), None);
        assert_eq!(Color::hex("#12345"), None);
        assert_eq!(Color::hex("#éé"), None);
    }

    #[test]
    fn u8_matches_float() {
        assert_eq!(Color::rgb_u8(255, 0, 255), Color::MAGENTA);
    }

    #[test]
    fn hsv_primaries() {
        assert_eq!(Color::hsv(0.0, 1.0, 1.0), Color::RED);
        assert_eq!(Color::hsv(120.0, 1.0, 1.0), Color::GREEN);
        assert_eq!(Color::hsv(240.0, 1.0, 1.0), Color::BLUE);
        assert_eq!(Color::hsv(360.0, 1.0, 1.0), Color::RED);
        assert_eq!(Color::hsv(60.0, 1.0, 1.0), Color::YELLOW);
    }

    #[test]
    fn linear_conversion() {
        let [r, g, b, a] = Color::rgba(0.0, 0.5, 1.0, 0.5).to_linear();
        assert!(close(r, 0.0));
        assert!(close(g, 0.21404));
        assert!(close(b, 1.0));
        assert_eq!(a, 0.5);
    }

    #[test]
    fn lerp_and_shades() {
        assert_eq!(Color::BLACK.lerp(Color::WHITE, 0.5), Color::GRAY);
        assert_eq!(Color::RED.darken(1.0), Color::BLACK);
        assert_eq!(
            Color::RED.with_alpha(0.3).lighten(1.0),
            Color::WHITE.with_alpha(0.3)
        );
    }
}
