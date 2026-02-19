use quantomx::{Config, quantum::QuantumNumbers};

fn main() {
    // Parse arguments or use defaults
    let args: Vec<String> = std::env::args().collect();

    let (n, l, m) = if args.len() >= 4 {
        (
            args[1].parse().expect("Invalid n"),
            args[2].parse().expect("Invalid l"),
            args[3].parse().expect("Invalid m"),
        )
    } else {
        println!("Usage: {} <n> <l> <m>", args[0]);
        println!("Example: {} 3 2 0 (3d orbital)", args[0]);
        println!("Running demo: 4 2 1 (4d orbital)");
        (4, 2, 1)
    };

    // Validate quantum numbers
    let _qn = QuantumNumbers::new(n, l, m).expect("Invalid quantum numbers");

    let config = Config::new(n, l, m).with_particles(100_000); // Adjust based on your GPU

    println!("Starting Atoms Quantum...");
    println!(
        "Orbital: {} (n={}, l={}, m={})",
        _qn.orbital_name(),
        n,
        l,
        m
    );

    pollster::block_on(quantomx::app::run(config));
}
