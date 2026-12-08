//! Draws a grid of characters with wgpu, using a glyph atlas.

mod atlas;
mod font;

use std::collections::HashMap;

use atlas::{ATLAS_SIZE, Shelves};
use font::{CellMetrics, Font};

pub use wgpu::SurfaceTarget;

const FONT_SIZE: f32 = 16.0;
const PADDING: f32 = 6.0;
const BACKGROUND: [f32; 4] = [0.055, 0.063, 0.078, 1.0];
const FOREGROUND: [f32; 4] = [0.84, 0.86, 0.89, 1.0];
const CURSOR: [f32; 4] = [0.35, 0.78, 0.72, 1.0];

/// What to draw: `cols` characters per row, row by row.
pub struct Frame<'a> {
    pub cells: &'a [char],
    pub cols: usize,
    /// Column and row of the cursor.
    pub cursor: Option<(usize, usize)>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Quad {
    pos: [f32; 2],
    size: [f32; 2],
    uv_pos: [f32; 2],
    uv_size: [f32; 2],
    color: [f32; 4],
}

#[derive(Clone, Copy)]
struct Glyph {
    uv: [f32; 2],
    size: [f32; 2],
    left: i32,
    top: i32,
}

struct AtlasFull;

pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    screen_uniform: wgpu::Buffer,
    texture: wgpu::Texture,
    instances: wgpu::Buffer,
    quads: Vec<Quad>,
    shelves: Shelves,
    glyphs: HashMap<char, Option<Glyph>>,
    font: Font,
    scale: f32,
    cell: CellMetrics,
}

impl Renderer {
    pub fn new(
        target: impl Into<SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        scale: f64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let font = Font::load_system()?;
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(target)?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                required_limits:
                    wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            }))?;

        let mut config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or("the graphics adapter cannot draw on this window")?;
        // Colors are written as they are, without gamma conversion.
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(format) = formats.into_iter().find(|format| !format.is_srgb()) {
            config.format = format;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        config.desired_maximum_frame_latency = 1;
        surface.configure(&device, &config);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("glyph atlas"),
            size: wgpu::Extent3d {
                width: ATLAS_SIZE,
                height: ATLAS_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let screen_uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screen size"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let shader = device.create_shader_module(wgpu::include_wgsl!("text.wgsl"));
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("text"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Quad>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("text"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: screen_uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let instances = instance_buffer(&device, 2048);

        let scale = scale as f32;
        let cell = font.cell_metrics(FONT_SIZE * scale);
        let mut renderer = Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            screen_uniform,
            texture,
            instances,
            quads: Vec::new(),
            shelves: Shelves::default(),
            glyphs: HashMap::new(),
            font,
            scale,
            cell,
        };
        renderer.reset_atlas();
        renderer.write_screen_size();
        Ok(renderer)
    }

    /// Size of one cell in pixels.
    pub fn cell_size(&self) -> (u16, u16) {
        (self.cell.width as u16, self.cell.height as u16)
    }

    /// How many columns and rows fit in the window.
    pub fn grid_size(&self) -> (u16, u16) {
        let padding = 2.0 * PADDING * self.scale;
        let cols = (self.config.width as f32 - padding) / self.cell.width as f32;
        let rows = (self.config.height as f32 - padding) / self.cell.height as f32;
        ((cols as u16).max(2), (rows as u16).max(1))
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.write_screen_size();
    }

    pub fn set_scale(&mut self, scale: f64) {
        self.scale = scale as f32;
        self.cell = self.font.cell_metrics(FONT_SIZE * self.scale);
        self.reset_atlas();
    }

    fn write_screen_size(&self) {
        let data = [
            self.config.width as f32,
            self.config.height as f32,
            ATLAS_SIZE as f32,
            ATLAS_SIZE as f32,
        ];
        self.queue
            .write_buffer(&self.screen_uniform, 0, bytemuck::cast_slice(&data));
    }

    /// Forgets every glyph. The pixel at (0, 0) stays white, for solid rectangles.
    fn reset_atlas(&mut self) {
        self.glyphs.clear();
        self.shelves = Shelves::default();
        if let Some(spot) = self.shelves.place(1, 1) {
            self.upload(spot, 1, 1, &[255]);
        }
    }

    fn upload(&self, (x, y): (u32, u32), width: u32, height: u32, pixels: &[u8]) {
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    fn glyph(&mut self, c: char) -> Result<Option<Glyph>, AtlasFull> {
        if let Some(glyph) = self.glyphs.get(&c) {
            return Ok(*glyph);
        }
        let glyph = match self.font.rasterize(c, FONT_SIZE * self.scale) {
            Some((placement, pixels)) => {
                let (width, height) = (placement.width, placement.height);
                let spot = self.shelves.place(width, height).ok_or(AtlasFull)?;
                self.upload(spot, width, height, &pixels);
                Some(Glyph {
                    uv: [spot.0 as f32, spot.1 as f32],
                    size: [width as f32, height as f32],
                    left: placement.left,
                    top: placement.top,
                })
            }
            None => None,
        };
        self.glyphs.insert(c, glyph);
        Ok(glyph)
    }

    fn build_quads(&mut self, frame: &Frame) -> Result<(), AtlasFull> {
        self.quads.clear();
        let padding = (PADDING * self.scale).round();
        let (width, height) = (self.cell.width as f32, self.cell.height as f32);
        let origin =
            |col: usize, row: usize| [padding + col as f32 * width, padding + row as f32 * height];

        if let Some((col, row)) = frame.cursor {
            self.quads.push(Quad {
                pos: origin(col, row),
                size: [width, height],
                uv_pos: [0.5, 0.5],
                uv_size: [0.0, 0.0],
                color: CURSOR,
            });
        }

        for (index, &c) in frame.cells.iter().enumerate() {
            if c == ' ' {
                continue;
            }
            let (col, row) = (index % frame.cols, index / frame.cols);
            let Some(glyph) = self.glyph(c)? else {
                continue;
            };
            let [x, y] = origin(col, row);
            self.quads.push(Quad {
                pos: [
                    x + glyph.left as f32,
                    y + (self.cell.baseline - glyph.top) as f32,
                ],
                size: glyph.size,
                uv_pos: glyph.uv,
                uv_size: glyph.size,
                color: if frame.cursor == Some((col, row)) {
                    BACKGROUND
                } else {
                    FOREGROUND
                },
            });
        }
        Ok(())
    }

    /// Draws one frame. Returns `false` when the caller should ask for another redraw.
    pub fn draw(&mut self, frame: &Frame) -> bool {
        if self.build_quads(frame).is_err() {
            self.reset_atlas();
            // With an empty atlas, one screen of text fits.
            let _ = self.build_quads(frame);
        }

        let bytes: &[u8] = bytemuck::cast_slice(&self.quads);
        if bytes.len() as u64 > self.instances.size() {
            let capacity = self.quads.len().next_power_of_two();
            self.instances = instance_buffer(&self.device, capacity);
        }
        self.queue.write_buffer(&self.instances, 0, bytes);

        let (output, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(output) => (output, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(output) => (output, true),
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return false;
            }
            // Hidden or busy: the next real event draws again.
            _ => return true,
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let [r, g, b, a] = BACKGROUND.map(f64::from);
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("text"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..4, 0..self.quads.len() as u32);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(output);

        if suboptimal {
            self.surface.configure(&self.device, &self.config);
        }
        true
    }
}

fn instance_buffer(device: &wgpu::Device, quads: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("quads"),
        size: (quads * size_of::<Quad>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
