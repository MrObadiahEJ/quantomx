/// Validated quantum numbers (n, l, m)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuantumNumbers {
    pub n: u32, // Principal: 1, 2, 3, ...
    pub l: u32, // Azimuthal: 0 to n-1
    pub m: i32, // Magnetic: -l to +l
}

impl QuantumNumbers {
    pub fn new(n: u32, l: u32, m: i32) -> Result<Self, &'static str> {
        if n == 0 {
            return Err("n must be >= 1");
        }
        if l >= n {
            return Err("l must be < n");
        }
        if m.abs() as u32 > l {
            return Err("|m| must be <= l");
        }
        Ok(Self { n, l, m })
    }

    pub fn orbital_name(&self) -> String {
        let subshell = match self.l {
            0 => "s",
            1 => "p",
            2 => "d",
            3 => "f",
            4 => "g",
            _ => "h",
        };
        format!("{}{}", self.n, subshell)
    }

    /// Energy level in eV (hydrogen atom)
    pub fn energy_ev(&self) -> f32 {
        -13.6 / (self.n * self.n) as f32
    }
}
