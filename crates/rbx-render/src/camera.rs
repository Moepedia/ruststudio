//! Orbit camera with perspective and orthographic projection.
//! World convention: Y is up (like Roblox).

use crate::math::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// Point the camera orbits around / looks at.
    pub target: Vec3,
    /// Distance from the target in perspective mode (also used to derive ortho zoom).
    pub distance: f32,
    /// Horizontal orbit angle in radians (0 looks from +Z toward -Z).
    pub yaw: f32,
    /// Vertical orbit angle in radians, clamped to roughly +/- 89 degrees.
    pub pitch: f32,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub orthographic: bool,
    /// Visible world height when in orthographic mode.
    pub ortho_height: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            target: Vec3::ZERO,
            distance: 20.0,
            yaw: 0.6,
            pitch: 0.45,
            fov_y: 60.0f32.to_radians(),
            near: 0.1,
            far: 1000.0,
            orthographic: false,
            ortho_height: 20.0,
        }
    }
}

const PITCH_LIMIT: f32 = 1.55; // just under 89 degrees

impl Camera {
    pub fn new(target: Vec3, distance: f32) -> Self {
        Camera { target, distance, ..Default::default() }
    }

    /// Direction from the target toward the camera eye.
    pub fn offset_dir(&self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(cp * self.yaw.sin(), self.pitch.sin(), cp * self.yaw.cos())
    }

    pub fn eye(&self) -> Vec3 {
        self.target + self.offset_dir() * self.distance
    }

    pub fn forward(&self) -> Vec3 {
        (self.target - self.eye()).normalized()
    }

    /// Camera-space right vector in world space.
    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalized()
    }

    /// Camera-space up vector in world space.
    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward()).normalized()
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at(self.eye(), self.target, Vec3::Y)
    }

    pub fn projection_matrix(&self, aspect: f32) -> Mat4 {
        let aspect = if aspect.is_finite() && aspect > 1e-4 { aspect } else { 1.0 };
        if self.orthographic {
            let hh = self.ortho_height.max(0.01) * 0.5;
            let hw = hh * aspect;
            Mat4::orthographic(-hw, hw, -hh, hh, self.near, self.far)
        } else {
            Mat4::perspective(self.fov_y, aspect, self.near, self.far)
        }
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection_matrix(aspect).mul(self.view_matrix())
    }

    /// Orbit by mouse/pixel deltas (radians per pixel = 0.008).
    pub fn orbit(&mut self, dx: f32, dy: f32) {
        const SENS: f32 = 0.008;
        self.yaw = (self.yaw + dx * SENS).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + dy * SENS).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    }

    /// Pan the target in the camera plane by pixel deltas (drag moves the scene with the cursor).
    pub fn pan(&mut self, dx: f32, dy: f32) {
        let world_per_px = if self.orthographic {
            self.ortho_height / 600.0
        } else {
            2.0 * (self.fov_y * 0.5).tan() * self.distance / 600.0
        };
        let right = self.right();
        let up = self.up();
        self.target = self.target - right * (dx * world_per_px) + up * (dy * world_per_px);
    }

    /// Zoom by a multiplicative factor (< 1 zooms in, > 1 zooms out).
    pub fn zoom(&mut self, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        if self.orthographic {
            self.ortho_height = (self.ortho_height * factor).clamp(0.25, 5000.0);
        }
        self.distance = (self.distance * factor).clamp(0.05, 5000.0);
    }

    /// Move the orbit pivot to `point`, optionally resetting distance.
    pub fn focus(&mut self, point: Vec3, distance: Option<f32>) {
        self.target = point;
        if let Some(d) = distance {
            if d.is_finite() && d > 0.0 {
                self.distance = d.clamp(0.05, 5000.0);
            }
        }
    }

    /// Toggle perspective/orthographic while keeping roughly the same framing.
    pub fn set_orthographic(&mut self, ortho: bool) {
        if ortho != self.orthographic {
            if ortho {
                self.ortho_height = 2.0 * (self.fov_y * 0.5).tan() * self.distance;
            } else {
                let d = self.ortho_height / (2.0 * (self.fov_y * 0.5).tan());
                self.distance = d.clamp(0.05, 5000.0);
            }
            self.orthographic = ortho;
        }
    }
}
