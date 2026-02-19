use crate::utils::{associated_laguerre, associated_legendre, factorial};
use nalgebra::{Vector3, Point3};
use std::f32::consts::PI;

/// Quantum wavefunction Ψ(n,l,m)(r,θ,φ)
pub struct WaveFunction {
    n: u32,
    l: u32,
    m: i32,
    a0: f32, // Bohr radius (scaled)
}

impl WaveFunction {
    pub const BOHR_RADIUS: f32 = 1.0; // Atomic units
    
    pub fn new(n: u32, l: u32, m: i32) -> Self {
        Self {
            n,
            l,
            m,
            a0: Self::BOHR_RADIUS,
        }
    }
    
    /// Evaluate wavefunction at spherical coordinates
    /// Returns complex value as (real, imag) tuple
    pub fn evaluate(&self, r: f32, theta: f32, phi: f32) -> (f32, f32) {
        let radial = self.radial_part(r);
        let angular = self.spherical_harmonic(theta, phi);
        
        // Ψ = R(r) * Y(θ,φ)
        let real = radial * angular.0;
        let imag = radial * angular.1;
        
        (real, imag)
    }
    
    /// Probability density |Ψ|²
    pub fn probability_density(&self, r: f32, theta: f32, phi: f32) -> f32 {
        let (re, im) = self.evaluate(r, theta, phi);
        re * re + im * im
    }
    
    /// Radial part R_nl(r)
    fn radial_part(&self, r: f32) -> f32 {
        let n = self.n as f32;
        let l = self.l as f32;
        let rho = 2.0 * r / (n * self.a0);
        
        // Normalization constant
        let norm = (2.0 / (n * self.a0)).powi(3).sqrt()
            * ((factorial(self.n - self.l - 1) as f32) / 
               (2.0 * n * factorial(self.n + self.l) as f32)).sqrt();
        
        // Associated Laguerre polynomial term
        let laguerre = associated_laguerre(rho, self.n - self.l - 1, 2 * self.l + 1);
        
        norm * (-rho / 2.0).exp() * rho.powf(l) * laguerre
    }
    
    /// Spherical harmonic Y_lm(θ,φ)
    fn spherical_harmonic(&self, theta: f32, phi: f32) -> (f32, f32) {
        let l = self.l as i32;
        let m = self.m;
        
        // Normalization
        let norm = ((2 * l + 1) as f32 / (4.0 * PI) * 
                   factorial((l - m).abs() as u32) as f32 / 
                   factorial((l + m).abs() as u32) as f32).sqrt();
        
        // Associated Legendre polynomial
        let legendre = associated_legendre(theta.cos(), l, m);
        
        // Angular part
        let angular = norm * legendre;
        
        // Complex exponential e^(imφ)
        let real = angular * (m as f32 * phi).cos();
        let imag = angular * (m as f32 * phi).sin();
        
        (real, imag)
    }
}