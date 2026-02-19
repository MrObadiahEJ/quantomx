# Atoms Quantum ⚛️

A high-performance Hydrogen orbital visualizer written in Rust with GPU acceleration.

## Features

- **Quantum Accurate**: Solves Schrödinger equation for hydrogen-like atoms
- **GPU Accelerated**: Uses wgpu for cross-platform compute and rendering
- **Real-time**: 60+ FPS with 100k+ particles on integrated graphics
- **Lightweight**: Pure Rust, minimal dependencies (~5MB release binary)

## Quantum Numbers

- **n**: Principal (1, 2, 3...) - energy level
- **l**: Azimuthal (0 to n-1) - orbital shape (s, p, d, f)
- **m**: Magnetic (-l to +l) - orientation

## Usage

```bash
# Build
cargo build --release

# Run 3d orbital (n=3, l=2, m=0)
cargo run -- 3 2 0

# Run 2p orbital
cargo run -- 2 1 0
```
