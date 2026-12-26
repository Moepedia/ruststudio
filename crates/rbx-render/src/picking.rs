//! Ray and ray-AABB raycasting for viewport object selection.

use crate::camera::Camera;
use crate::math::Vec3;
use crate::scene::{extract_parts, RenderPart};
use rbx_core::{InstanceId, Scene};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Ray { origin, direction: direction.normalized() }
    }

    pub fn point_at(&self, t: f32) -> Vec3 {
        self.origin + self.direction * t
    }

    /// Intersect ray with an Axis-Aligned Bounding Box (min, max).
    /// Returns `Some(t_entry)` if hit, where t >= 0.
    pub fn intersect_aabb(&self, min: Vec3, max: Vec3) -> Option<f32> {
        let mut tmin = 0.0f32;
        let mut tmax = f32::INFINITY;

        let o = [self.origin.x, self.origin.y, self.origin.z];
        let d = [self.direction.x, self.direction.y, self.direction.z];
        let bmin = [min.x, min.y, min.z];
        let bmax = [max.x, max.y, max.z];

        for i in 0..3 {
            if d[i].abs() < 1e-9 {
                if o[i] < bmin[i] || o[i] > bmax[i] {
                    return None;
                }
            } else {
                let inv = 1.0 / d[i];
                let mut t1 = (bmin[i] - o[i]) * inv;
                let mut t2 = (bmax[i] - o[i]) * inv;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                tmin = tmin.max(t1);
                tmax = tmax.min(t2);
                if tmin > tmax {
                    return None;
                }
            }
        }
        if tmax < 0.0 {
            None
        } else {
            Some(tmin)
        }
    }

    /// Intersect ray with an Oriented Bounding Box (OBB) defined by `RenderPart`.
    /// Transforms the ray into the box's local space and tests local AABB [-half, +half].
    pub fn intersect_part(&self, part: &RenderPart) -> Option<f32> {
        let inv_rot = part.rotation.transpose();
        let local_origin = inv_rot.mul_vec(self.origin - part.center);
        let local_dir = inv_rot.mul_vec(self.direction).normalized();
        let local_ray = Ray::new(local_origin, local_dir);
        let h = part.half_extents;
        local_ray.intersect_aabb(-h, h)
    }
}

/// Convert normalized device coordinates `(ndc_x, ndc_y)` in [-1, 1] x [-1, 1]
/// into a world space ray originating at the camera.
pub fn ray_from_ndc(camera: &Camera, ndc_x: f32, ndc_y: f32, aspect: f32) -> Ray {
    let inv_vp = camera.view_projection(aspect).inverse();
    let near_pt = inv_vp.transform_point_div(Vec3::new(ndc_x, ndc_y, -1.0));
    let far_pt = inv_vp.transform_point_div(Vec3::new(ndc_x, ndc_y, 1.0));
    let origin = if camera.orthographic { near_pt } else { camera.eye() };
    let direction = (far_pt - origin).normalized();
    Ray::new(origin, direction)
}

/// Convert viewport pixel coordinates `(pixel_x, pixel_y)` into a world space ray.
/// Origin is top-left (0,0) down to (width, height).
pub fn ray_from_viewport(
    camera: &Camera,
    pixel_x: f32,
    pixel_y: f32,
    width: f32,
    height: f32,
) -> Ray {
    let w = width.max(1.0);
    let h = height.max(1.0);
    let ndc_x = (pixel_x / w) * 2.0 - 1.0;
    let ndc_y = 1.0 - (pixel_y / h) * 2.0;
    ray_from_ndc(camera, ndc_x, ndc_y, w / h)
}

#[derive(Clone, Debug)]
pub struct PickHit {
    pub instance_id: InstanceId,
    pub distance: f32,
    pub point: Vec3,
    pub part_name: String,
}

/// Pick the closest scene instance intersected by a viewport ray.
pub fn pick_instance(scene: &Scene, ray: &Ray) -> Option<PickHit> {
    let parts = extract_parts(scene);
    pick_part_from_list(&parts, ray)
}

pub fn pick_part_from_list(parts: &[RenderPart], ray: &Ray) -> Option<PickHit> {
    let mut closest: Option<PickHit> = None;
    for part in parts {
        if let Some(t) = ray.intersect_part(part) {
            if t >= 0.0 {
                let hit_better = match &closest {
                    None => true,
                    Some(c) => t < c.distance,
                };
                if hit_better {
                    closest = Some(PickHit {
                        instance_id: part.id,
                        distance: t,
                        point: ray.point_at(t),
                        part_name: part.name.clone(),
                    });
                }
            }
        }
    }
    closest
}
