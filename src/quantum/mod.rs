//! Quantum mechanical calculations
//!
//! Implements the time-independent Schrödinger equation for
//! hydrogen-like atoms using associated Laguerre and Legendre polynomials.

pub mod orbitals;
pub mod probability;
pub mod wavefunction;

pub use orbitals::QuantumNumbers;
pub use probability::ProbabilityCloud;
pub use wavefunction::WaveFunction;
