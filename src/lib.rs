//! Atoms Quantum - High-Performance Orbital Visualizer
//! 
//! A quantum-classical hybrid simulation using GPU compute for
//! probability density calculations and real-time rendering.

pub mod quantum;
pub mod render;
pub mod app;
pub mod utils;

use nalgebra::{Vector3, Point3};

/// Quantum measurement outcome (observer effect)
#[derive(Debug, Clone, Copy)]
pub struct Measurement {
    pub position: Point3<f32>,
    pub probability: f32,
    pub phase: f32,
}

/// Simulation configuration
#[derive(Debug, Clone)]
pub struct Config {
    pub n: u32, // Principal quantum number
    pub l: u32, // Azimuthal quantum number  
    pub m: i32, // Magnetic quantum number
    pub particle_count: usize,
    pub seed: Option<u64>,
}

impl Config {
    pub fn new(n: u32, l: u32, m: i32) -> Self {
        assert!(n > 0 && l < n && m.abs() as u32 <= l, "Invalid quantum numbers");
        assert!(n <= 20, "n must be <= 20 to prevent numerical overflow");
        Self {
            n,
            l,
            m,
            particle_count: 50_000,
            seed: None,
        }
    }
    
    pub fn with_particles(mut self, count: usize) -> Self {
        self.particle_count = count;
        self
    }
}