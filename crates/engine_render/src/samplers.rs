use wgpu::{AddressMode, FilterMode, MipmapFilterMode, Sampler};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SamplerKind {
    Linear,
    Nearest,
    LinearRepeat,
    NearestRepeat,
}

pub(crate) struct Samplers {
    linear: Sampler,
    nearest: Sampler,
    linear_repeat: Sampler,
    nearest_repeat: Sampler,
}

impl Samplers {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            linear: create(
                device,
                "linear sampler",
                FilterMode::Linear,
                MipmapFilterMode::Linear,
                AddressMode::ClampToEdge,
            ),
            nearest: create(
                device,
                "nearest sampler",
                FilterMode::Nearest,
                MipmapFilterMode::Nearest,
                AddressMode::ClampToEdge,
            ),
            linear_repeat: create(
                device,
                "linear repeat sampler",
                FilterMode::Linear,
                MipmapFilterMode::Linear,
                AddressMode::Repeat,
            ),
            nearest_repeat: create(
                device,
                "nearest repeat sampler",
                FilterMode::Nearest,
                MipmapFilterMode::Nearest,
                AddressMode::Repeat,
            ),
        }
    }

    pub fn get(&self, kind: SamplerKind) -> &Sampler {
        match kind {
            SamplerKind::Linear => &self.linear,
            SamplerKind::Nearest => &self.nearest,
            SamplerKind::LinearRepeat => &self.linear_repeat,
            SamplerKind::NearestRepeat => &self.nearest_repeat,
        }
    }
}

fn create(
    device: &wgpu::Device,
    label: &str,
    filter: FilterMode,
    mip: MipmapFilterMode,
    address: AddressMode,
) -> Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some(label),
        address_mode_u: address,
        address_mode_v: address,
        address_mode_w: address,
        mag_filter: filter,
        min_filter: filter,
        mipmap_filter: mip,
        ..Default::default()
    })
}
