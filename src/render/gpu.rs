use anyhow::{Context, Result, anyhow, bail};
use bytemuck::{Pod, Zeroable};
use std::time::Duration;
use wgpu::{
    AddressMode, Backends, BindGroup, BindGroupDescriptor, BindGroupEntry,
    BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingResource, BindingType, BlendState,
    Buffer, BufferBindingType, BufferDescriptor, BufferUsages, ColorTargetState, ColorWrites,
    CommandEncoderDescriptor, Device, DeviceDescriptor, Extent3d, Features, FilterMode,
    FragmentState, Instance, InstanceDescriptor, Limits, LoadOp, MapMode, MipmapFilterMode,
    MultisampleState, Operations, Origin3d, PipelineCompilationOptions, PipelineLayoutDescriptor,
    PollType, PowerPreference, PrimitiveState, Queue, RenderPassColorAttachment,
    RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, RequestAdapterOptions,
    SamplerBindingType, SamplerDescriptor, ShaderModuleDescriptor, ShaderSource, ShaderStages,
    StoreOp, TexelCopyBufferInfo, TexelCopyBufferLayout, TexelCopyTextureInfo, Texture,
    TextureAspect, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType,
    TextureUsages, TextureView, TextureViewDescriptor, TextureViewDimension, VertexState,
};

use crate::assets::PetSheet;

const TARGET_FORMAT: TextureFormat = TextureFormat::Bgra8UnormSrgb;
const SHEET_FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
const UNIFORM_BUFFER_SIZE: u64 = 256;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct UvParams {
    offset: [f32; 2],
    scale: [f32; 2],
}

pub struct GpuRenderer {
    device: Device,
    queue: Queue,
    target: Texture,
    target_view: TextureView,
    readback: Buffer,
    padded_row: u32,
    width: u32,
    height: u32,
    pipeline: RenderPipeline,
    bind_group: BindGroup,
    uniform: Buffer,
    sheet_width: u32,
    sheet_height: u32,
    sheet_columns: u32,
    sheet_rows: u32,
    cell_width: u32,
    cell_height: u32,
    crop_x: u32,
    crop_y: u32,
    crop_width: u32,
    crop_height: u32,
}

impl GpuRenderer {
    pub fn new(width: u32, height: u32, sheet: &PetSheet) -> Result<Self> {
        let (sheet_width, sheet_height) = sheet.rgba.dimensions();
        let backends = match std::env::var("DESK_PET_BACKEND").as_deref() {
            Ok("dx12") => Backends::DX12,
            Ok("vulkan") => Backends::VULKAN,
            Ok("gl") => Backends::GL,
            _ => Backends::DX12 | Backends::VULKAN,
        };
        let instance = Instance::new(InstanceDescriptor {
            backends,
            ..InstanceDescriptor::new_without_display_handle()
        });

        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            apply_limit_buckets: false,
        }))
        .context("no suitable GPU adapter")?;

        let info = adapter.get_info();
        crate::logging::info(&format!("gpu: {} ({:?})", info.name, info.backend));

        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            label: Some("desk-pet"),
            required_features: Features::empty(),
            required_limits: Limits::default(),
            ..Default::default()
        }))
        .context("create GPU device")?;

        let target = device.create_texture(&TextureDescriptor {
            label: Some("pet render target"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let target_view = target.create_view(&TextureViewDescriptor::default());

        let padded_row = (width * 4).div_ceil(256) * 256;
        let readback = device.create_buffer(&BufferDescriptor {
            label: Some("pet readback"),
            size: (padded_row * height) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let sheet_texture = device.create_texture(&TextureDescriptor {
            label: Some("pet spritesheet"),
            size: Extent3d {
                width: sheet_width,
                height: sheet_height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: SHEET_FORMAT,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &sheet_texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            sheet.rgba.as_raw(),
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(sheet_width * 4),
                rows_per_image: Some(sheet_height),
            },
            Extent3d {
                width: sheet_width,
                height: sheet_height,
                depth_or_array_layers: 1,
            },
        );
        let sheet_view = sheet_texture.create_view(&TextureViewDescriptor::default());

        let sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("pet sampler"),
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::Nearest,
            ..Default::default()
        });

        let uniform = device.create_buffer(&BufferDescriptor {
            label: Some("pet uv params"),
            size: UNIFORM_BUFFER_SIZE,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("pet bind group layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("pet bind group"),
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&sheet_view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: uniform.as_entire_binding(),
                },
            ],
        });

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("pet shader"),
            source: ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("pet pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("pet pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format: TARGET_FORMAT,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        Ok(Self {
            device,
            queue,
            target,
            target_view,
            readback,
            padded_row,
            width,
            height,
            pipeline,
            bind_group,
            uniform,
            sheet_width,
            sheet_height,
            sheet_columns: sheet.columns,
            sheet_rows: sheet.rows,
            cell_width: sheet.cell_width,
            cell_height: sheet.cell_height,
            crop_x: sheet.crop.x,
            crop_y: sheet.crop.y,
            crop_width: sheet.crop.width,
            crop_height: sheet.crop.height,
        })
    }

    pub fn render_frame(&self, column: u32, row: u32) -> Result<Vec<u8>> {
        if column >= self.sheet_columns || row >= self.sheet_rows {
            bail!(
                "sprite frame {column},{row} outside {}x{} sheet",
                self.sheet_columns,
                self.sheet_rows
            );
        }
        let u0 = (self.crop_x + column * self.cell_width) as f32 / self.sheet_width as f32;
        let v0 = (self.crop_y + row * self.cell_height) as f32 / self.sheet_height as f32;
        let u1 = (self.crop_x + column * self.cell_width + self.crop_width) as f32
            / self.sheet_width as f32;
        let v1 = (self.crop_y + row * self.cell_height + self.crop_height) as f32
            / self.sheet_height as f32;

        let uv = UvParams {
            offset: [u0, v0],
            scale: [u1 - u0, v1 - v0],
        };
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&uv));

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("pet frame encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("pet render pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &self.target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }

        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                texture: &self.target,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.padded_row),
                    rows_per_image: Some(self.height),
                },
            },
            Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );

        self.queue.submit(Some(encoder.finish()));

        let slice = self.readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(MapMode::Read, move |result| {
            let _ = sender.send(result);
        });

        let result = (|| -> Result<Vec<u8>> {
            self.device
                .poll(PollType::Wait {
                    submission_index: None,
                    timeout: Some(Duration::from_secs(2)),
                })
                .map_err(|err| anyhow!("device poll failed: {err:?}"))?;
            receiver
                .recv_timeout(Duration::from_secs(2))
                .context("readback callback timed out or was dropped")?
                .map_err(|err| anyhow!("readback failed: {err:?}"))?;

            let data = slice
                .get_mapped_range()
                .map_err(|err| anyhow!("map readback range failed: {err:?}"))?;
            let row_bytes = (self.width * 4) as usize;
            let mut out = Vec::with_capacity(row_bytes * self.height as usize);
            for row in 0..self.height as usize {
                let start = row * self.padded_row as usize;
                out.extend_from_slice(&data[start..start + row_bytes]);
            }
            drop(data);
            Ok(out)
        })();
        // Always unmap, including poll/timeout/map failures, so a later frame
        // can retry instead of failing validation on a still-mapped buffer.
        self.readback.unmap();
        result
    }
}
