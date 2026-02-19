// Compute shader for quantum fluctuations (optional animation)
struct Particle {
    position: vec3<f32>,
    probability: f32,
    color: vec4<f32>,
};

@group(0) @binding(0)
var<storage, read_write> particles: array<Particle>;

@compute @workgroup_size(256)
fn cs_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    if (idx >= arrayLength(&particles)) {
        return;
    }
    
    var p = particles[idx];
    
    // Add subtle quantum fluctuation (Zitterbewegung simulation)
    let time = f32(idx) * 0.01;
    let noise = vec3<f32>(
        sin(time) * 0.001,
        cos(time * 1.3) * 0.001,
        sin(time * 0.7) * 0.001
    );
    
    p.position += noise;
    particles[idx] = p;
}