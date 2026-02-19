use super::WaveFunction;
use crate::Measurement;
use nalgebra::{Point3, Vector3};
use rand::prelude::*;
use rand_distr::{Distribution, Uniform, Normal};

/// Quantum probability cloud sampler
/// Uses rejection sampling with importance sampling optimization
pub struct ProbabilityCloud {
    wavefunction: WaveFunction,
    bounds: f32, // Sampling boundary (typically 10-20 Bohr radii)
}

impl ProbabilityCloud {
    pub fn new(wf: WaveFunction) -> Self {
        Self {
            wavefunction: wf,
            bounds: 20.0,
        }
    }
    
    /// Generate measurement samples using quantum Monte Carlo
    pub fn sample<R: Rng>(&self, count: usize, rng: &mut R) -> Vec<Measurement> {
        let mut samples = Vec::with_capacity(count);
        let uniform = Uniform::new(-self.bounds, self.bounds);
        let normal = Normal::new(0.0, self.bounds / 3.0).unwrap();
        
        // Find approximate maximum for rejection sampling
        let max_prob = self.estimate_max_probability(rng);
        
        let mut attempts = 0;
        while samples.len() < count && attempts < count * 100 {
            // Importance sampling: bias toward nucleus
            let x = normal.sample(rng);
            let y = normal.sample(rng);
            let z = normal.sample(rng);
            
            let r = (x*x + y*y + z*z).sqrt();
            let theta = (z / r).acos();
            let phi = y.atan2(x);
            
            let prob = self.wavefunction.probability_density(r, theta, phi);
            
            // Rejection sampling
            if rng.r#gen::<f32>() * max_prob < prob {
                samples.push(Measurement {
                    position: Point3::new(x, y, z),
                    probability: prob,
                    phase: 0.0, // Could add phase for visualization
                });
            }
            attempts += 1;
        }
        
        samples
    }
    
    fn estimate_max_probability<R: Rng>(&self, rng: &mut R) -> f32 {
        // Quick heuristic estimate
        let mut max = 0.0f32;
        for _ in 0..1000 {
            let r = rng.r#gen::<f32>() * 5.0;
            let theta = rng.r#gen::<f32>() * std::f32::consts::PI;
            let phi = rng.r#gen::<f32>() * 2.0 * std::f32::consts::PI;
            max = max.max(self.wavefunction.probability_density(r, theta, phi));
        }
        max * 2.0 // Safety margin
    }
}