use crate::{InstanceRaw, Vertex};

pub(crate) struct MeshPipelines {
    pub fill: wgpu::RenderPipeline,
    pub wireframe: wgpu::RenderPipeline,
}

impl MeshPipelines {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        camera_layout: &wgpu::BindGroupLayout,
        texture_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shader.wgsl").into()),
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mesh pipeline layout"),
            bind_group_layouts: &[Some(camera_layout), Some(texture_layout)],
            immediate_size: 0,
        });

        let buffers = [
            Some(Vertex::BUFFER_LAYOUT),
            Some(InstanceRaw::BUFFER_LAYOUT),
        ];

        let mut config = PipelineConfig {
            label: "mesh pipeline",
            layout: &layout,
            shader: &shader,
            vs_entry: "vs_main",
            fs_entry: "fs_main",
            buffers: &buffers,
            format,
            polygon_mode: wgpu::PolygonMode::Fill,
            cull_mode: Some(wgpu::Face::Back),
            topology: wgpu::PrimitiveTopology::TriangleList,
            depth: true,
            blend: None,
        };
        let fill = create_pipeline(device, &config);

        config.label = "mesh wireframe pipeline";
        config.polygon_mode = wgpu::PolygonMode::Line;
        config.cull_mode = None;
        let wireframe = create_pipeline(device, &config);

        Self { fill, wireframe }
    }
}

pub(crate) struct PipelineConfig<'a> {
    pub label: &'a str,
    pub layout: &'a wgpu::PipelineLayout,
    pub shader: &'a wgpu::ShaderModule,
    pub vs_entry: &'a str,
    pub fs_entry: &'a str,
    pub buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub format: wgpu::TextureFormat,
    pub polygon_mode: wgpu::PolygonMode,
    pub cull_mode: Option<wgpu::Face>,
    pub topology: wgpu::PrimitiveTopology,
    pub depth: bool,
    pub blend: Option<wgpu::BlendState>,
}

pub(crate) fn create_pipeline(
    device: &wgpu::Device,
    config: &PipelineConfig,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(config.label),
        layout: Some(config.layout),
        vertex: wgpu::VertexState {
            module: config.shader,
            entry_point: Some(config.vs_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: config.buffers,
        },
        fragment: Some(wgpu::FragmentState {
            module: config.shader,
            entry_point: Some(config.fs_entry),
            targets: &[Some(wgpu::ColorTargetState {
                format: config.format,
                blend: config.blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: config.topology,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: config.cull_mode,
            polygon_mode: config.polygon_mode,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: if config.depth {
            Some(wgpu::DepthStencilState {
                format: crate::texture::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            })
        } else {
            None
        },
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}
