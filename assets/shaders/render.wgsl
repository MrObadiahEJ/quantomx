// Vertex shader for point cloud rendering
struct Camera {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: Camera;

struct Particle {
    position: vec3<f32>,
    probability: f32,
    color: vec4<f32>,
};

@group(1) @binding(0)
var<storage, read> particles: array<Particle>;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) probability: f32,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    let particle = particles[vertex_index];
    
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(particle.position, 1.0);
    out.color = particle.color;
    out.probability = particle.probability;
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Glow effect based on probability
    let glow = 1.0 + in.probability * 100.0;
    return vec4<f32>(in.color.rgb * glow, in.color.a);
}

// In render.wgsl
struct ClipPlane {
    normal: vec3<f32>,
    distance: f32,
};
@group(2) @binding(0)
var<uniform> clip: ClipPlane;