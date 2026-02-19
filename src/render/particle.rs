use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Particle {
    pub position: [f32; 3],
    pub probability: f32,
    pub color: [f32; 4],
}

pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub buffer: Option<wgpu::Buffer>,
    pub bind_group: Option<wgpu::BindGroup>,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            buffer: None,
            bind_group: None,
        }
    }

    pub fn from_measurements(&mut self, measurements: &[crate::Measurement]) {
        self.particles = measurements
            .iter()
            .map(|m| {
                // Color based on probability (quantum "brightness")
                let intensity = (m.probability * 1000.0).min(1.0).sqrt();
                Particle {
                    position: [m.position.x, m.position.y, m.position.z],
                    probability: m.probability,
                    color: [intensity, intensity * 0.8, intensity * 0.4, 0.6],
                }
            })
            .collect();
    }

    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
    ) {
        if self.particles.is_empty() {
            return;
        }

        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Particle Buffer"),
            contents: bytemuck::cast_slice(&self.particles),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Particle Bind Group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        self.buffer = Some(buffer);
        self.bind_group = Some(bind_group);
    }
}
