use bytemuck::{Pod, Zeroable};
use wgpu::Sampler;
use wgpu::util::DeviceExt;

use crate::instance::create_buffer;
use crate::instance::ui::UiInstance;
use crate::pipeline::{PipelineConfig, create_pipeline};
use crate::texture::{GpuTexture, Texture};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct ScreenUniform {
    size: [f32; 2],
    _padding: [f32; 2],
}

pub(crate) struct UiRenderer {
    pipeline: wgpu::RenderPipeline,

    screen_buffer: wgpu::Buffer,
    screen_bind_group: wgpu::BindGroup,

    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
}

impl UiRenderer {
    const INITIAL_CAPACITY: usize = 256;

    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ui.wgsl").into()),
        });

        let screen = ScreenUniform {
            size: [width as f32, height as f32],
            _padding: [0.0; 2],
        };

        let screen_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ui screen buffer"),
            contents: bytemuck::cast_slice(&[screen]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let screen_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui screen bind group layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let screen_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui screen bind group"),
            layout: &screen_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: screen_buffer.as_entire_binding(),
            }],
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui pipeline layout"),
            bind_group_layouts: &[Some(&screen_layout), Some(texture_layout)],
            immediate_size: 0,
        });

        let buffers = [Some(UiInstance::BUFFER_LAYOUT)];

        let pipeline = create_pipeline(
            device,
            &PipelineConfig {
                label: "ui pipeline",
                layout: &layout,
                shader: &shader,
                vs_entry: "vs_main",
                fs_entry: "fs_main",
                buffers: &buffers,
                format,
                polygon_mode: wgpu::PolygonMode::Fill,
                cull_mode: None,
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                depth: false,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            },
        );

        Self {
            pipeline,
            screen_buffer,
            screen_bind_group,
            instance_buffer: create_buffer::<UiInstance>(
                device,
                Self::INITIAL_CAPACITY,
                "ui instance buffer",
            ),
            instance_capacity: Self::INITIAL_CAPACITY,
        }
    }

    pub fn resize(&mut self, queue: &wgpu::Queue, width: u32, height: u32) {
        let screen = ScreenUniform {
            size: [width as f32, height as f32],
            _padding: [0.0; 2],
        };
        queue.write_buffer(&self.screen_buffer, 0, bytemuck::cast_slice(&[screen]));
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        rects: &[UiInstance],
        texture: &wgpu::BindGroup,
    ) {
        if rects.is_empty() {
            return;
        }

        if rects.len() > self.instance_capacity {
            self.instance_capacity = rects.len().next_power_of_two();
            self.instance_buffer =
                create_buffer::<UiInstance>(device, self.instance_capacity, "ui instance buffer");
        }
        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(rects));

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.screen_bind_group, &[]);
        pass.set_bind_group(1, texture, &[]);
        pass.set_vertex_buffer(0, self.instance_buffer.slice(..));
        pass.draw(0..4, 0..rects.len() as u32);
    }
}
