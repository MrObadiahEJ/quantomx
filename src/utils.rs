//! Utility functions and math helpers

use rand::Rng;
use std::f32::consts::PI;

/// Fast approximation of factorial for small integers
pub fn factorial(n: u32) -> u32 {
    match n {
        0 | 1 => 1,
        2 => 2,
        3 => 6,
        4 => 24,
        5 => 120,
        6 => 720,
        7 => 5040,
        8 => 40320,
        _ => (2..=n).product(),
    }
}

/// Double factorial n!! = n*(n-2)*(n-4)...
pub fn double_factorial(n: u32) -> u32 {
    if n <= 1 {
        return 1;
    }
    let mut result = n;
    let mut current = n - 2;
    while current > 1 {
        result *= current;
        current -= 2;
    }
    result
}

/// Associated Legendre polynomial P_l^m(x) - optimized version
pub fn associated_legendre(x: f32, l: i32, m: i32) -> f32 {
    let m_abs = m.abs() as u32;
    let l_u = l as u32;

    if m_abs > l_u {
        return 0.0;
    }

    // Calculate P_m^m(x) using product formula
    let mut pmm = 1.0f32;
    if m_abs > 0 {
        let somx2 = ((1.0 - x) * (1.0 + x)).max(0.0).sqrt();
        let mut fact = 1.0f32;
        for _ in 0..m_abs {
            pmm *= -fact * somx2;
            fact += 2.0;
        }
    }

    if l_u == m_abs {
        return if m < 0 {
            // Condon-Shortley phase and normalization for negative m
            let sign = if m_abs % 2 == 0 { 1.0 } else { -1.0 };
            sign * factorial(l_u - m_abs) as f32 / factorial(l_u + m_abs) as f32 * pmm
        } else {
            pmm
        };
    }

    // Calculate P_{m+1}^m(x)
    let mut pmmp1 = x * (2.0 * m_abs as f32 + 1.0) * pmm;
    if l_u == m_abs + 1 {
        return if m < 0 {
            let sign = if m_abs % 2 == 0 { 1.0 } else { -1.0 };
            sign * factorial(l_u - m_abs) as f32 / factorial(l_u + m_abs) as f32 * pmmp1
        } else {
            pmmp1
        };
    }

    // Use recurrence for higher l
    let mut pll = 0.0f32;
    for ll in (m_abs + 2)..=l_u {
        pll = ((2.0 * ll as f32 - 1.0) * x * pmmp1 - (ll as f32 + m_abs as f32 - 1.0) * pmm)
            / (ll as f32 - m_abs as f32) as f32;
        pmm = pmmp1;
        pmmp1 = pll;
    }

    if m < 0 {
        let sign = if m_abs % 2 == 0 { 1.0 } else { -1.0 };
        sign * factorial(l_u - m_abs) as f32 / factorial(l_u + m_abs) as f32 * pll
    } else {
        pll
    }
}

/// Associated Laguerre polynomial L_n^k(x)
pub fn associated_laguerre(x: f32, n: u32, k: u32) -> f32 {
    if n == 0 {
        return 1.0;
    }
    if n == 1 {
        return -x + k as f32 + 1.0;
    }

    // Recurrence relation for stability
    let mut l_prev2 = 1.0f32;
    let mut l_prev1 = -x + k as f32 + 1.0;

    for i in 2..=n {
        let i_f = i as f32;
        let k_f = k as f32;
        let l_curr = ((2.0 * i_f + k_f - 1.0 - x) * l_prev1 - (i_f + k_f - 1.0) * l_prev2) / i_f;
        l_prev2 = l_prev1;
        l_prev1 = l_curr;
    }

    l_prev1
}

/// Spherical to Cartesian coordinates
pub fn spherical_to_cartesian(r: f32, theta: f32, phi: f32) -> (f32, f32, f32) {
    let x = r * theta.sin() * phi.cos();
    let y = r * theta.cos();
    let z = r * theta.sin() * phi.sin();
    (x, y, z)
}

/// Cartesian to Spherical coordinates
pub fn cartesian_to_spherical(x: f32, y: f32, z: f32) -> (f32, f32, f32) {
    let r = (x * x + y * y + z * z).sqrt();
    if r == 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let theta = (y / r).acos(); // polar angle from y-axis
    let phi = z.atan2(x); // azimuthal angle in x-z plane
    (r, theta, phi)
}

/// Generate random point in sphere using rejection sampling
pub fn random_in_sphere<R: Rng>(radius: f32, rng: &mut R) -> (f32, f32, f32) {
    loop {
        let x = rng.gen_range(-radius..radius);
        let y = rng.gen_range(-radius..radius);
        let z = rng.gen_range(-radius..radius);
        if x * x + y * y + z * z <= radius * radius {
            return (x, y, z);
        }
    }
}

/// Color mapping for probability (heatmap style)
pub fn probability_to_color(prob: f32, max_prob: f32) -> [f32; 4] {
    let t = (prob / max_prob).min(1.0).sqrt();

    // Heatmap: blue -> cyan -> green -> yellow -> red
    let r = (t * 3.0).max(0.0).min(1.0) + ((t - 0.66) * 3.0).max(0.0).min(1.0);
    let g = ((t - 0.33) * 3.0).max(0.0).min(1.0) + ((t - 0.66) * 3.0).max(0.0).min(1.0);
    let b = ((t - 0.66) * 3.0).max(0.0).min(1.0);

    [r, g, b, t * 0.8 + 0.2] // alpha based on probability
}

/// Color mapping for phase (HSV style)
pub fn phase_to_color(phase: f32, magnitude: f32) -> [f32; 4] {
    // Map phase -pi..pi to hue 0..1
    let hue = (phase + PI) / (2.0 * PI);
    let saturation = 1.0;
    let value = magnitude.min(1.0).sqrt();

    hsv_to_rgb(hue, saturation, value)
}

/// HSV to RGB conversion
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 4] {
    let c = v * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h * 6.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    [r + m, g + m, b + m, 1.0]
}

/// Quantum mechanical normalization check
pub fn verify_normalization(samples: &[(f32, f32, f32)], volume: f32) -> f32 {
    let count = samples.len() as f32;
    let density = count / volume;
    density // Should be ~1 for normalized wavefunction sampling
}
