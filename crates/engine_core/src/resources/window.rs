use glam::Vec2;

pub struct Window {
    size: Vec2,
    title: String,
    scale_factor: f32,
}

impl Window {
    pub fn new() -> Self {
        Window {
            size: Vec2::ZERO,
            title: "".into(),
            scale_factor: 0.0
        }
    }
    
    pub fn size(&self) -> Vec2 {
        self.size
    }

    pub fn title(&self) -> String {
        self.title.clone()
    }

    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    #[doc(hidden)]
    pub fn set_size(&mut self, new: Vec2) {
        self.size = new;
    }

    #[doc(hidden)]
    pub fn set_scale_factor(&mut self, new: f32) {
        self.scale_factor = new;
    }

    #[doc(hidden)]
    pub fn set_title(&mut self, new: String) {
        self.title = new;
    }
}