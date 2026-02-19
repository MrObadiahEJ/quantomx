//! GPU-accelerated rendering using wgpu
//! 
//! Implements a compute shader pipeline for particle updates
//! and a render pipeline for point cloud visualization.

pub mod camera;
pub mod particle;
pub mod shader;

pub use camera::QuantumCamera;
pub use particle::ParticleSystem;