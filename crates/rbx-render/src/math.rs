//! Minimal 3D math used by the software renderer: vectors, 3x3 / 4x4 matrices.
//! Matrices are row-major (`m[row][col]`) and act on column vectors: `M * v`.

use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const X: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }

    pub fn from_array(a: [f32; 3]) -> Self {
        Vec3::new(a[0], a[1], a[2])
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn splat(v: f32) -> Self {
        Vec3::new(v, v, v)
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length_squared(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn normalized(self) -> Vec3 {
        let len = self.length();
        if len > 1e-12 {
            self / len
        } else {
            Vec3::ZERO
        }
    }

    pub fn abs(self) -> Vec3 {
        Vec3::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    pub fn min(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }

    pub fn max(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self + (o - self) * t
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}
impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, o: Vec3) {
        *self = *self - o;
    }
}
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}
impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul<Vec3> for f32 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}
impl MulAssign<f32> for Vec3 {
    fn mul_assign(&mut self, s: f32) {
        *self = *self * s;
    }
}
impl Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f32) -> Vec3 {
        Vec3::new(self.x / s, self.y / s, self.z / s)
    }
}

/// Row-major 3x3 matrix, used for part rotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [[f32; 3]; 3],
}

impl Default for Mat3 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Mat3 {
    pub const fn identity() -> Self {
        Mat3 { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }

    pub fn from_rows(m: [[f32; 3]; 3]) -> Self {
        Mat3 { m }
    }

    pub fn transpose(self) -> Mat3 {
        Mat3 {
            m: [
                [self.m[0][0], self.m[1][0], self.m[2][0]],
                [self.m[0][1], self.m[1][1], self.m[2][1]],
                [self.m[0][2], self.m[1][2], self.m[2][2]],
            ],
        }
    }

    pub fn mul_vec(self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.m[0][0] * v.x + self.m[0][1] * v.y + self.m[0][2] * v.z,
            self.m[1][0] * v.x + self.m[1][1] * v.y + self.m[1][2] * v.z,
            self.m[2][0] * v.x + self.m[2][1] * v.y + self.m[2][2] * v.z,
        )
    }

    pub fn mul(self, o: Mat3) -> Mat3 {
        let mut r = [[0.0f32; 3]; 3];
        for (i, row) in r.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..3).map(|k| self.m[i][k] * o.m[k][j]).sum();
            }
        }
        Mat3 { m: r }
    }

    pub fn rotation_x(deg: f32) -> Mat3 {
        let (s, c) = deg.to_radians().sin_cos();
        Mat3::from_rows([[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]])
    }

    pub fn rotation_y(deg: f32) -> Mat3 {
        let (s, c) = deg.to_radians().sin_cos();
        Mat3::from_rows([[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]])
    }

    pub fn rotation_z(deg: f32) -> Mat3 {
        let (s, c) = deg.to_radians().sin_cos();
        Mat3::from_rows([[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]])
    }

    /// Roblox-style `Orientation` / `CFrame.Angles` order: R = Ry * Rx * Rz.
    pub fn from_euler_yxz_deg(x: f32, y: f32, z: f32) -> Mat3 {
        Mat3::rotation_y(y).mul(Mat3::rotation_x(x)).mul(Mat3::rotation_z(z))
    }

    pub fn from_array(a: [f32; 9]) -> Mat3 {
        Mat3::from_rows([[a[0], a[1], a[2]], [a[3], a[4], a[5]], [a[6], a[7], a[8]]])
    }
}

/// Row-major 4x4 matrix (column-vector convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4 {
    pub m: [[f32; 4]; 4],
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::identity()
    }
}

impl Mat4 {
    pub const fn identity() -> Self {
        Mat4 {
            m: [
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        }
    }

    pub fn from_rows(m: [[f32; 4]; 4]) -> Self {
        Mat4 { m }
    }

    pub fn translation(t: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[0][3] = t.x;
        r.m[1][3] = t.y;
        r.m[2][3] = t.z;
        r
    }

    pub fn scaling(s: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[0][0] = s.x;
        r.m[1][1] = s.y;
        r.m[2][2] = s.z;
        r
    }

    pub fn rotation_x(deg: f32) -> Mat4 {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Mat4::identity();
        r.m[1][1] = c;
        r.m[1][2] = -s;
        r.m[2][1] = s;
        r.m[2][2] = c;
        r
    }

    pub fn rotation_y(deg: f32) -> Mat4 {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Mat4::identity();
        r.m[0][0] = c;
        r.m[0][2] = s;
        r.m[2][0] = -s;
        r.m[2][2] = c;
        r
    }

    pub fn rotation_z(deg: f32) -> Mat4 {
        let (s, c) = deg.to_radians().sin_cos();
        let mut r = Mat4::identity();
        r.m[0][0] = c;
        r.m[1][0] = s;
        r.m[0][1] = -s;
        r.m[1][1] = c;
        r
    }

    /// Standard OpenGL-style right-handed look-at view matrix.
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = (target - eye).normalized();
        let s = f.cross(up).normalized();
        let u = s.cross(f);
        Mat4::from_rows([
            [s.x, s.y, s.z, -s.dot(eye)],
            [u.x, u.y, u.z, -u.dot(eye)],
            [-f.x, -f.y, -f.z, f.dot(eye)],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Right-handed perspective projection mapping to OpenGL NDC (z in [-1, 1]).
    pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (near - far);
        Mat4::from_rows([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, (far + near) * nf, 2.0 * far * near * nf],
            [0.0, 0.0, -1.0, 0.0],
        ])
    }

    /// Right-handed orthographic projection (z in [-1, 1]).
    pub fn orthographic(l: f32, r: f32, b: f32, t: f32, near: f32, far: f32) -> Mat4 {
        let lr = 1.0 / (l - r);
        let bt = 1.0 / (b - t);
        let nf = 1.0 / (near - far);
        Mat4::from_rows([
            [-2.0 * lr, 0.0, 0.0, (l + r) * lr],
            [0.0, -2.0 * bt, 0.0, (b + t) * bt],
            [0.0, 0.0, 2.0 * nf, (far + near) * nf],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    pub fn mul(self, o: Mat4) -> Mat4 {
        let mut r = [[0.0f32; 4]; 4];
        for (i, row) in r.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = (0..4).map(|k| self.m[i][k] * o.m[k][j]).sum();
            }
        }
        Mat4 { m: r }
    }

    pub fn mul_vec4(self, v: [f32; 4]) -> [f32; 4] {
        let mut out = [0.0f32; 4];
        for (i, o) in out.iter_mut().enumerate() {
            let row = self.m[i];
            *o = row[0] * v[0] + row[1] * v[1] + row[2] * v[2] + row[3] * v[3];
        }
        out
    }

    pub fn transform_point(self, p: Vec3) -> Vec3 {
        let r = self.mul_vec4([p.x, p.y, p.z, 1.0]);
        Vec3::new(r[0], r[1], r[2])
    }

    pub fn transform_point_h(self, p: Vec3) -> [f32; 4] {
        self.mul_vec4([p.x, p.y, p.z, 1.0])
    }

    /// Transform a point and perform the perspective divide by w (for inverse projections).
    pub fn transform_point_div(self, p: Vec3) -> Vec3 {
        let r = self.mul_vec4([p.x, p.y, p.z, 1.0]);
        if r[3].abs() > 1e-12 {
            Vec3::new(r[0] / r[3], r[1] / r[3], r[2] / r[3])
        } else {
            Vec3::new(r[0], r[1], r[2])
        }
    }

    pub fn transform_dir(self, d: Vec3) -> Vec3 {
        let r = self.mul_vec4([d.x, d.y, d.z, 0.0]);
        Vec3::new(r[0], r[1], r[2])
    }

    pub fn transpose(self) -> Mat4 {
        let mut r = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                r[i][j] = self.m[j][i];
            }
        }
        Mat4 { m: r }
    }

    /// General 4x4 inverse via cofactors. Returns identity for singular matrices.
    pub fn inverse(self) -> Mat4 {
        let a = &self.m;
        let mut inv = [[0.0f32; 4]; 4];
        inv[0][0] = a[1][1] * a[2][2] * a[3][3] - a[1][1] * a[2][3] * a[3][2]
            - a[1][2] * a[2][1] * a[3][3]
            + a[1][2] * a[2][3] * a[3][1]
            + a[1][3] * a[2][1] * a[3][2]
            - a[1][3] * a[2][2] * a[3][1];
        inv[0][1] = -a[0][1] * a[2][2] * a[3][3] + a[0][1] * a[2][3] * a[3][2]
            + a[0][2] * a[2][1] * a[3][3]
            - a[0][2] * a[2][3] * a[3][1]
            - a[0][3] * a[2][1] * a[3][2]
            + a[0][3] * a[2][2] * a[3][1];
        inv[0][2] = a[0][1] * a[1][2] * a[3][3] - a[0][1] * a[1][3] * a[3][2]
            - a[0][2] * a[1][1] * a[3][3]
            + a[0][2] * a[1][3] * a[3][1]
            + a[0][3] * a[1][1] * a[3][2]
            - a[0][3] * a[1][2] * a[3][1];
        inv[0][3] = -a[0][1] * a[1][2] * a[2][3] + a[0][1] * a[1][3] * a[2][2]
            + a[0][2] * a[1][1] * a[2][3]
            - a[0][2] * a[1][3] * a[2][1]
            - a[0][3] * a[1][1] * a[2][2]
            + a[0][3] * a[1][2] * a[2][1];
        inv[1][0] = -a[1][0] * a[2][2] * a[3][3] + a[1][0] * a[2][3] * a[3][2]
            + a[1][2] * a[2][0] * a[3][3]
            - a[1][2] * a[2][3] * a[3][0]
            - a[1][3] * a[2][0] * a[3][2]
            + a[1][3] * a[2][2] * a[3][0];
        inv[1][1] = a[0][0] * a[2][2] * a[3][3] - a[0][0] * a[2][3] * a[3][2]
            - a[0][2] * a[2][0] * a[3][3]
            + a[0][2] * a[2][3] * a[3][0]
            + a[0][3] * a[2][0] * a[3][2]
            - a[0][3] * a[2][2] * a[3][0];
        inv[1][2] = -a[0][0] * a[1][2] * a[3][3] + a[0][0] * a[1][3] * a[3][2]
            + a[0][2] * a[1][0] * a[3][3]
            - a[0][2] * a[1][3] * a[3][0]
            - a[0][3] * a[1][0] * a[3][2]
            + a[0][3] * a[1][2] * a[3][0];
        inv[1][3] = a[0][0] * a[1][2] * a[2][3] - a[0][0] * a[1][3] * a[2][2]
            - a[0][2] * a[1][0] * a[2][3]
            + a[0][2] * a[1][3] * a[2][0]
            + a[0][3] * a[1][0] * a[2][2]
            - a[0][3] * a[1][2] * a[2][0];
        inv[2][0] = a[1][0] * a[2][1] * a[3][3] - a[1][0] * a[2][3] * a[3][1]
            - a[1][1] * a[2][0] * a[3][3]
            + a[1][1] * a[2][3] * a[3][0]
            + a[1][3] * a[2][0] * a[3][1]
            - a[1][3] * a[2][1] * a[3][0];
        inv[2][1] = -a[0][0] * a[2][1] * a[3][3] + a[0][0] * a[2][3] * a[3][1]
            + a[0][1] * a[2][0] * a[3][3]
            - a[0][1] * a[2][3] * a[3][0]
            - a[0][3] * a[2][0] * a[3][1]
            + a[0][3] * a[2][1] * a[3][0];
        inv[2][2] = a[0][0] * a[1][1] * a[3][3] - a[0][0] * a[1][3] * a[3][1]
            - a[0][1] * a[1][0] * a[3][3]
            + a[0][1] * a[1][3] * a[3][0]
            + a[0][3] * a[1][0] * a[3][1]
            - a[0][3] * a[1][1] * a[3][0];
        inv[2][3] = -a[0][0] * a[1][1] * a[2][3] + a[0][0] * a[1][3] * a[2][1]
            + a[0][1] * a[1][0] * a[2][3]
            - a[0][1] * a[1][3] * a[2][0]
            - a[0][3] * a[1][0] * a[2][1]
            + a[0][3] * a[1][1] * a[2][0];
        inv[3][0] = -a[1][0] * a[2][1] * a[3][2] + a[1][0] * a[2][2] * a[3][1]
            + a[1][1] * a[2][0] * a[3][2]
            - a[1][1] * a[2][2] * a[3][0]
            - a[1][2] * a[2][0] * a[3][1]
            + a[1][2] * a[2][1] * a[3][0];
        inv[3][1] = a[0][0] * a[2][1] * a[3][2] - a[0][0] * a[2][2] * a[3][1]
            - a[0][1] * a[2][0] * a[3][2]
            + a[0][1] * a[2][2] * a[3][0]
            + a[0][2] * a[2][0] * a[3][1]
            - a[0][2] * a[2][1] * a[3][0];
        inv[3][2] = -a[0][0] * a[1][1] * a[3][2] + a[0][0] * a[1][2] * a[3][1]
            + a[0][1] * a[1][0] * a[3][2]
            - a[0][1] * a[1][2] * a[3][0]
            - a[0][2] * a[1][0] * a[3][1]
            + a[0][2] * a[1][1] * a[3][0];
        inv[3][3] = a[0][0] * a[1][1] * a[2][2] - a[0][0] * a[1][2] * a[2][1]
            - a[0][1] * a[1][0] * a[2][2]
            + a[0][1] * a[1][2] * a[2][0]
            + a[0][2] * a[1][0] * a[2][1]
            - a[0][2] * a[1][1] * a[2][0];

        let det = a[0][0] * inv[0][0] + a[0][1] * inv[1][0] + a[0][2] * inv[2][0] + a[0][3] * inv[3][0];
        if det.abs() < 1e-20 {
            return Mat4::identity();
        }
        let inv_det = 1.0 / det;
        for row in inv.iter_mut() {
            for cell in row.iter_mut() {
                *cell *= inv_det;
            }
        }
        Mat4 { m: inv }
    }
}
