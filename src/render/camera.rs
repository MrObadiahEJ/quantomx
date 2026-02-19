use nalgebra::{Isometry3, Matrix4, Perspective3, Point3, Vector3};

/// Camera with quantum observer effect simulation
/// The "measurement" affects the visualization (Heisenberg uncertainty)
pub struct QuantumCamera {
    pub(crate) eye: Point3<f32>,
    pub(crate) target: Point3<f32>,
    up: Vector3<f32>,
    fov: f32,
    near: f32,
    far: f32,
    aspect: f32,
}

impl QuantumCamera {
    pub fn new(eye: Point3<f32>, target: Point3<f32>, aspect: f32) -> Self {
        Self {
            eye,
            target,
            up: Vector3::y(),
            fov: 45f32.to_radians(),
            near: 0.1,
            far: 1000.0,
            aspect,
        }
    }

    pub fn view_matrix(&self) -> Matrix4<f32> {
        Isometry3::look_at_rh(&self.eye, &self.target, &self.up).to_homogeneous()
    }

    pub fn proj_matrix(&self) -> Matrix4<f32> {
        Perspective3::new(self.aspect, self.fov, self.near, self.far).to_homogeneous()
    }

    pub fn view_proj(&self) -> Matrix4<f32> {
        self.proj_matrix() * self.view_matrix()
    }

    /// Rotate around target (quantum observation angle)
    pub fn orbit(&mut self, delta_theta: f32, delta_phi: f32) {
        let radius = (self.eye - self.target).norm();
        let current_theta = ((self.eye.y - self.target.y) / radius).acos();
        let current_phi = (self.eye.z - self.target.z).atan2(self.eye.x - self.target.x);

        let new_theta = (current_theta + delta_theta).clamp(0.01, std::f32::consts::PI - 0.01);
        let new_phi = current_phi + delta_phi;

        self.eye = Point3::new(
            self.target.x + radius * new_theta.sin() * new_phi.cos(),
            self.target.y + radius * new_theta.cos(),
            self.target.z + radius * new_theta.sin() * new_phi.sin(),
        );
    }

    pub fn zoom(&mut self, delta: f32) {
        let direction = (self.target - self.eye).normalize();
        let distance = (self.target - self.eye).norm();
        let new_distance = (distance - delta).clamp(2.0, 100.0);
        self.eye = self.target - direction * new_distance;
    }
}
