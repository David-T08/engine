#[derive(Debug, Clone, Copy, Default)]
pub struct RenderStats {
    pub draw_calls: u32,
    pub mesh_instances: u32,
    pub ui_instances: u32,
}
