use engine_assets::ColorSpace;
use engine_util::{Id, IdCounter, IdVec};
use glam::{Mat4, UVec2};
use wgpu::util::DeviceExt;

use crate::camera::CameraResources;
use crate::error::RenderError;
use crate::instance::ui::UiInstance;
use crate::instance::{InstanceRaw, create_buffer};
use crate::mesh::GpuMesh;
use crate::pipeline::MeshPipelines;
use crate::samplers::{SamplerKind, Samplers};
use crate::texture::{GpuTexture, Texture};
use crate::ui::UiRenderer;
use crate::vertex::Vertex;

mod pipeline;
mod ui;

pub mod camera;
pub mod error;
pub mod ids;
pub mod instance;
pub mod mesh;
pub mod samplers;
pub mod texture;
pub mod vertex;

mod batch;

pub use ids::*;
use instance::mesh::MeshInstance;

pub struct DrawList {
    pub view_proj: Mat4,
    pub meshes: Vec<MeshInstance>,
    pub ui: Vec<UiInstance>,
}

impl DrawList {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY,
            meshes: Vec::new(),
            ui: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.meshes.clear();
        self.ui.clear();
    }
}

pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,

    wireframe: bool,

    texture_bind_group_layout: wgpu::BindGroupLayout,
    samplers: Samplers,

    texture_ids: IdCounter,
    textures: IdVec<TextureId, GpuTexture>,

    mesh_ids: IdCounter,
    meshes: IdVec<MeshId, GpuMesh>,

    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,

    depth_view: wgpu::TextureView,

    sort_scratch: Vec<(u64, u32)>,
    instance_scratch: Vec<InstanceRaw>,
    batches: Vec<batch::Batch>,

    camera: CameraResources,
    mesh_pipelines: MeshPipelines,

    ui: UiRenderer,
    ui_texture: Option<TextureId>,

    last_draw_calls: u32,
    last_mesh_instances: u32,
    last_ui_instances: u32,
}

impl Renderer {
    pub fn create_texture(
        &mut self,
        width: u32,
        height: u32,
        color_space: ColorSpace,
        sampler: SamplerKind,
    ) -> TextureId {
        let format = match color_space {
            ColorSpace::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
            ColorSpace::Linear => wgpu::TextureFormat::Rgba8Unorm,
        };
        let texture = Texture::empty(&self.device, width, height, format, "runtime texture");

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(self.samplers.get(sampler)),
                },
            ],
        });

        let id = TextureId::from_raw(self.texture_ids.next());
        self.textures.insert(
            id,
            GpuTexture {
                texture,
                bind_group,
            },
        );

        id
    }

    pub fn update_texture(
        &mut self,
        id: TextureId,
        origin: UVec2,
        size: UVec2,
        data: &[u8],
        offset: u64,
        bytes_per_row: u32,
    ) {
        match self.textures.get(id) {
            Some(gpu) => {
                gpu.texture
                    .write_region(&self.queue, origin, size, data, offset, bytes_per_row)
            }
            None => log::warn!("update_texture: unknown texture {id}"),
        }
    }

    pub fn set_ui_texture(&mut self, id: TextureId) {
        self.ui_texture = Some(id);
    }

    pub fn upload_texture(&mut self, image: &engine_assets::Image) -> TextureId {
        use engine_assets::{Filter, Wrap};
        let format = match image.color_space {
            engine_assets::ColorSpace::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
            engine_assets::ColorSpace::Linear => wgpu::TextureFormat::Rgba8Unorm,
        };

        let sampler = match (image.filter, image.wrap) {
            (Filter::Linear, Wrap::Clamp) => self.samplers.get(SamplerKind::Linear),
            (Filter::Nearest, Wrap::Clamp) => self.samplers.get(SamplerKind::Nearest),
            (Filter::Linear, Wrap::Repeat) => self.samplers.get(SamplerKind::LinearRepeat),
            (Filter::Nearest, Wrap::Repeat) => self.samplers.get(SamplerKind::NearestRepeat),
        };

        let texture = Texture::from_rgba(
            &self.device,
            &self.queue,
            image.width,
            image.height,
            &image.data,
            format,
            None,
        );

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &self.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
            label: None,
        });

        let id = TextureId::from_raw(self.texture_ids.next());

        self.textures.insert(
            id,
            GpuTexture {
                texture,
                bind_group,
            },
        );

        id
    }

    pub fn upload_mesh(&mut self, mesh: &engine_assets::Mesh) -> MeshId {
        let num_indices = mesh.indices.len() as u32;

        let vertices: Vec<Vertex> = mesh
            .positions
            .iter()
            .enumerate()
            .map(|(i, &position)| {
                let uv = mesh.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
                Vertex::new(position, uv)
            })
            .collect();

        let vertex_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Mesh buffer"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });

        let index_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Index buffer"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });

        let id = MeshId::from_raw(self.mesh_ids.next());

        self.meshes.insert(
            id,
            GpuMesh {
                vertex_buffer,
                index_buffer,
                num_indices,

                index_format: wgpu::IndexFormat::Uint32,
            },
        );

        id
    }

    pub fn toggle_wireframe(&mut self) {
        self.wireframe = !self.wireframe
    }
}

impl Renderer {
    const INITIAL_INSTANCE_CAPACITY: usize = 1024;

    pub fn new(
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let mut renderer = pollster::block_on(Self::new_async(window, width, height));

        if let Ok(r) = renderer.as_mut() {
            let tex = engine_assets::image::missing_texture_image();
            let id = r.upload_texture(&tex);

            debug_assert_eq!(id, TextureId::MISSING);
        }
        renderer
    }

    async fn new_async(
        window: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window)
            .expect("failed to create surface");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: true,
            })
            .await?;

        let mut features = wgpu::Features::empty();
        if adapter
            .features()
            .contains(wgpu::Features::POLYGON_MODE_LINE)
        {
            features |= wgpu::Features::POLYGON_MODE_LINE;
        }

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: features,
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        let camera = CameraResources::new(&device);
        let texture_bind_group_layout = texture::create_texture_bind_group_layout(&device);
        let mesh_pipelines = MeshPipelines::new(
            &device,
            config.format,
            &camera.layout,
            &texture_bind_group_layout,
        );
        let instance_buffer = create_buffer::<InstanceRaw>(
            &device,
            Renderer::INITIAL_INSTANCE_CAPACITY,
            "instance buffer",
        );
        let samplers = Samplers::new(&device);
        let depth_view = Texture::create_depth_view(&device, width, height);
        let ui = UiRenderer::new(
            &device,
            config.format,
            width,
            height,
            &texture_bind_group_layout,
        );

        Ok(Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: false,

            texture_bind_group_layout,
            samplers,

            texture_ids: IdCounter::new(),
            mesh_ids: IdCounter::new(),

            meshes: IdVec::new(),
            textures: IdVec::new(),

            instance_buffer,
            instance_capacity: Renderer::INITIAL_INSTANCE_CAPACITY,

            wireframe: false,
            depth_view,

            sort_scratch: Vec::new(),
            instance_scratch: Vec::new(),
            batches: Vec::new(),

            camera,
            mesh_pipelines,

            ui,
            ui_texture: None,

            last_draw_calls: 0,
            last_mesh_instances: 0,
            last_ui_instances: 0,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.is_surface_configured = true;

            self.ui.resize(&self.queue, width, height);
            self.depth_view = Texture::create_depth_view(&self.device, width, height);
        }
    }

    pub fn render(&mut self, draw_list: &DrawList) -> Result<(), RenderError> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => return Err(RenderError::SurfaceLost),
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        self.camera.update(&self.queue, draw_list.view_proj);

        batch::prepare_batches(
            draw_list,
            &mut self.sort_scratch,
            &mut self.instance_scratch,
            &mut self.batches,
        );

        // log::debug!("drawcalls went from: {} to {}", draw_list.meshes.len(), self.batches.len());

        self.ensure_instance_capacity(self.instance_scratch.len());

        if !self.instance_scratch.is_empty() {
            self.queue.write_buffer(
                &self.instance_buffer,
                0,
                bytemuck::cast_slice(&self.instance_scratch),
            );
        }

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            if self.wireframe {
                render_pass.set_pipeline(&self.mesh_pipelines.wireframe);
            } else {
                render_pass.set_pipeline(&self.mesh_pipelines.fill);
            }
            render_pass.set_bind_group(0, &self.camera.bind_group, &[]);
            render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));

            let mut bound_tex: Option<TextureId> = None;
            let mut bound_mesh: Option<MeshId> = None;

            for batch in &self.batches {
                let Some(gpu_mesh) = self.meshes.get(batch.mesh) else {
                    log::error!("mesh {} not in render map, skipping batch", batch.mesh);
                    continue;
                };

                if bound_tex != Some(batch.texture) {
                    let tex = self.textures.get(batch.texture).unwrap_or_else(|| {
                        log::warn!(
                            "texture {} not in render map, using missing texture",
                            batch.texture
                        );
                        self.textures.get(TextureId::MISSING).unwrap()
                    });
                    render_pass.set_bind_group(1, &tex.bind_group, &[]);
                    bound_tex = Some(batch.texture);
                }

                if bound_mesh != Some(batch.mesh) {
                    render_pass.set_vertex_buffer(0, gpu_mesh.vertex_buffer.slice(..));
                    render_pass
                        .set_index_buffer(gpu_mesh.index_buffer.slice(..), gpu_mesh.index_format);
                    bound_mesh = Some(batch.mesh);
                }

                render_pass.draw_indexed(0..gpu_mesh.num_indices, 0, batch.instances.clone());
            }
        }

        let ui_bind_group = self
            .ui_texture
            .and_then(|id| self.textures.get(id))
            .or_else(|| self.textures.get(TextureId::MISSING))
            .map(|t| &t.bind_group);

        if let Some(bind_group) = ui_bind_group {
            self.ui.render(
                &self.device,
                &self.queue,
                &mut encoder,
                &view,
                &draw_list.ui,
                bind_group,
            );
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        self.last_draw_calls = self.batches.len() as u32 + u32::from(!draw_list.ui.is_empty());
        self.last_mesh_instances = self.instance_scratch.len() as u32;
        self.last_ui_instances = draw_list.ui.len() as u32;

        Ok(())
    }

    fn ensure_instance_capacity(&mut self, needed: usize) {
        if needed > self.instance_capacity {
            let new_capacity = needed.next_power_of_two();
            self.instance_buffer =
                create_buffer::<InstanceRaw>(&self.device, new_capacity, "instance buffer");
            self.instance_capacity = new_capacity;
        }
    }

    pub fn stats(&self) -> (u32, u32, u32) {
        (
            self.last_draw_calls,
            self.last_mesh_instances,
            self.last_ui_instances,
        )
    }
}
