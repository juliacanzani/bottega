//! Lights a canvas into pixels, on the graphics card.

use wgpu::util::DeviceExt;

use crate::canvas::Canvas;
use crate::config::{Light, Medium};
use crate::graphite::{FLAT, LOOSE, MIRRORS};
use crate::picture::Picture;

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("a marbling bath cannot be lit as a layered canvas")]
    WrongModel,
    #[error("no graphics device to render with: {0}")]
    NoDevice(String),
    #[error(
        "the picture needs {needed} MB in one piece and the graphics device allows {allowed} MB; use a larger cell"
    )]
    TooLarge { needed: u64, allowed: u64 },
    #[error("the graphics device failed: {0}")]
    Failed(String),
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Scene {
    light: [f32; 3],
    cell: f32,
    size: [u32; 2],
    mirror: f32,
    roughness: f32,
    ambient: f32,
    graphite: f32,
    flat_flakes: f32,
    loose: f32,
    lamp: f32,
    exposure: f32,
    /// Uniforms are sized in steps of 16 bytes.
    padding: [f32; 2],
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    /// Name of the graphics device.
    pub device_name: String,
}

impl Renderer {
    pub async fn new() -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::NoDevice(e.to_string()))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::NoDevice(e.to_string()))?;
        let shader = device.create_shader_module(wgpu::include_wgsl!("render.wgsl"));
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("render"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            device_name: adapter.get_info().name,
        })
    }

    pub async fn render(
        &self,
        canvas: &Canvas,
        medium: &Medium,
        light: &Light,
    ) -> Result<Picture, RenderError> {
        let crate::Model::Layers(medium) = &medium.model else {
            return Err(RenderError::WrongModel);
        };
        let surface = canvas.surface();
        let bytes: &[u8] = bytemuck::cast_slice(&surface);
        let limits = self.device.limits();
        let allowed = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size);
        if bytes.len() as u64 > allowed {
            return Err(RenderError::TooLarge {
                needed: bytes.len() as u64 >> 20,
                allowed: allowed >> 20,
            });
        }

        let (width, height) = (canvas.columns as u32, canvas.rows as u32);
        let (azimuth, elevation) = (light.azimuth.to_radians(), light.elevation.to_radians());
        let reflect = (medium.refractive_index - 1.0) / (medium.refractive_index + 1.0);
        let scene = Scene {
            light: [
                azimuth.sin() * elevation.cos(),
                -azimuth.cos() * elevation.cos(),
                elevation.sin(),
            ],
            cell: canvas.cell as f32,
            size: [width, height],
            mirror: reflect * reflect,
            roughness: medium.roughness,
            ambient: light.ambient,
            graphite: MIRRORS,
            flat_flakes: FLAT,
            loose: LOOSE,
            lamp: light.distance * width.max(height) as f32 * canvas.cell as f32,
            exposure: light.exposure,
            padding: [0.0; 2],
        };
        let input = |contents, usage| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents,
                    usage,
                })
        };
        let scene = input(bytemuck::bytes_of(&scene), wgpu::BufferUsages::UNIFORM);
        let surface = input(bytes, wgpu::BufferUsages::STORAGE);
        let finish = canvas.finish();
        let finish = input(bytemuck::cast_slice(&finish), wgpu::BufferUsages::STORAGE);
        let size = u64::from(width) * u64::from(height) * 4;
        let output = |usage| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let picture = output(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
        let readback = output(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);

        let entries = [&scene, &surface, &picture, &finish];
        let entries: [_; 4] = std::array::from_fn(|binding| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: entries[binding].as_entire_binding(),
        });
        let bindings = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &entries,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bindings, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
        encoder.copy_buffer_to_buffer(&picture, 0, &readback, 0, size);
        self.queue.submit([encoder.finish()]);

        let failed = |e: &dyn std::fmt::Display| RenderError::Failed(e.to_string());
        let (done, mapped) = futures_channel::oneshot::channel();
        readback.map_async(wgpu::MapMode::Read, .., |result| {
            // The receiver is only gone if this render was dropped.
            let _ = done.send(result);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| failed(&e))?;
        mapped
            .await
            .map_err(|e| failed(&e))?
            .map_err(|e| failed(&e))?;
        let rgba = readback
            .get_mapped_range(..)
            .map_err(|e| failed(&e))?
            .to_vec();
        Ok(Picture {
            width,
            height,
            rgba,
        })
    }
}
