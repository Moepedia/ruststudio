//! Physics & collision engine for RustStudio playtest.
//!
//! Implements semi-implicit Euler integrator, AABB collision detection,
//! and terrain voxel system.

use rbx_core::{Instance, InstanceId, Scene, Value};
use std::collections::HashMap;

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Aabb { min, max }
    }

    pub fn from_center_extents(center: Vec3, half_extents: Vec3) -> Self {
        Aabb {
            min: [center[0] - half_extents[0], center[1] - half_extents[1], center[2] - half_extents[2]],
            max: [center[0] + half_extents[0], center[1] + half_extents[1], center[2] + half_extents[2]],
        }
    }

    pub fn intersects(&self, other: &Aabb) -> bool {
        self.min[0] <= other.max[0] && self.max[0] >= other.min[0]
            && self.min[1] <= other.max[1] && self.max[1] >= other.min[1]
            && self.min[2] <= other.max[2] && self.max[2] >= other.min[2]
    }

    pub fn contains_point(&self, p: Vec3) -> bool {
        p[0] >= self.min[0] && p[0] <= self.max[0]
            && p[1] >= self.min[1] && p[1] <= self.max[1]
            && p[2] >= self.min[2] && p[2] <= self.max[2]
    }

    pub fn penetration(&self, other: &Aabb) -> Option<(Vec3, f32)> {
        if !self.intersects(other) {
            return None;
        }
        let mut min_overlap = f32::INFINITY;
        let mut normal = [0.0, 0.0, 0.0];

        for i in 0..3 {
            let overlap_min = self.max[i] - other.min[i];
            let overlap_max = other.max[i] - self.min[i];
            let overlap = overlap_min.min(overlap_max);
            if overlap < min_overlap {
                min_overlap = overlap;
                normal = [0.0, 0.0, 0.0];
                normal[i] = if overlap_min < overlap_max { 1.0 } else { -1.0 };
            }
        }

        Some((normal, min_overlap))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RigidBody {
    pub id: InstanceId,
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extents: Vec3,
    pub mass: f32,
    pub gravity_scale: f32,
    pub anchored: bool,
    pub can_collide: bool,
    pub restitution: f32,
    pub friction: f32,
}

pub struct PhysicsWorld {
    pub gravity: Vec3,
    pub bodies: HashMap<InstanceId, RigidBody>,
    pub substeps: usize,
    pub sleep_threshold: f32,
}

impl PhysicsWorld {
    pub fn new() -> Self {
        PhysicsWorld {
            gravity: [0.0, -196.2, 0.0], // Roblox-like gravity: ~20x Earth
            bodies: HashMap::new(),
            substeps: 4,
            sleep_threshold: 0.01,
        }
    }

    pub fn from_scene(scene: &Scene) -> Self {
        let mut world = PhysicsWorld::new();
        for inst in scene.instances.values() {
            if !rbx_core::is_a(inst, "BasePart") {
                continue;
            }

            let position = inst
                .properties
                .get("Position")
                .and_then(|v| v.as_vector3())
                .unwrap_or([0.0, 0.0, 0.0]);

            let size = inst
                .properties
                .get("Size")
                .and_then(|v| v.as_vector3())
                .unwrap_or([4.0, 1.0, 2.0]);

            let anchored = inst
                .properties
                .get("Anchored")
                .and_then(|v| match v {
                    Value::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(false);

            let can_collide = inst
                .properties
                .get("CanCollide")
                .and_then(|v| match v {
                    Value::Bool(b) => Some(*b),
                    _ => None,
                })
                .unwrap_or(true);

            let half_extents = [size[0] / 2.0, size[1] / 2.0, size[2] / 2.0];
            let mass = if anchored { f32::INFINITY } else { 1.0 };

            world.bodies.insert(
                inst.id,
                RigidBody {
                    id: inst.id,
                    position,
                    velocity: [0.0, 0.0, 0.0],
                    half_extents,
                    mass,
                    gravity_scale: 1.0,
                    anchored,
                    can_collide,
                    restitution: 0.0,
                    friction: 0.3,
                },
            );
        }
        world
    }

    pub fn sync_to_scene(&self, scene: &mut Scene) {
        for (id, body) in &self.bodies {
            scene.set_property(*id, "Position", Value::Vector3(body.position));
            scene.set_property(*id, "Velocity", Value::Vector3(body.velocity));
        }
    }

    pub fn step(&mut self, dt: f32) {
        let substep_dt = dt / self.substeps as f32;
        for _ in 0..self.substeps {
            self.substep(substep_dt);
        }
    }

    fn substep(&mut self, dt: f32) {
        let bodies: Vec<_> = self.bodies.values().copied().collect();

        for body in &bodies {
            if body.anchored {
                continue;
            }

            let accel = [
                0.0,
                self.gravity[1] * body.gravity_scale,
                0.0,
            ];

            let new_vel = [
                body.velocity[0] + accel[0] * dt,
                body.velocity[1] + accel[1] * dt,
                body.velocity[2] + accel[2] * dt,
            ];

            let new_pos = [
                body.position[0] + new_vel[0] * dt,
                body.position[1] + new_vel[1] * dt,
                body.position[2] + new_vel[2] * dt,
            ];

            if let Some(b) = self.bodies.get_mut(&body.id) {
                b.position = new_pos;
                b.velocity = new_vel;
            }
        }

        // Simple collision resolution
        let ids: Vec<_> = self.bodies.keys().copied().collect();
        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                let id_a = ids[i];
                let id_b = ids[j];

                let body_a = self.bodies[&id_a];
                let body_b = self.bodies[&id_b];

                if !body_a.can_collide || !body_b.can_collide {
                    continue;
                }

                let aabb_a = Aabb::from_center_extents(body_a.position, body_a.half_extents);
                let aabb_b = Aabb::from_center_extents(body_b.position, body_b.half_extents);

                if let Some((normal, _penetration)) = aabb_a.penetration(&aabb_b) {
                    // Simple separation along normal
                    if !body_a.anchored {
                        if let Some(ba) = self.bodies.get_mut(&id_a) {
                            ba.position[0] -= normal[0] * 0.01;
                            ba.position[1] -= normal[1] * 0.01;
                            ba.position[2] -= normal[2] * 0.01;
                        }
                    }
                    if !body_b.anchored {
                        if let Some(bb) = self.bodies.get_mut(&id_b) {
                            bb.position[0] += normal[0] * 0.01;
                            bb.position[1] += normal[1] * 0.01;
                            bb.position[2] += normal[2] * 0.01;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aabb_intersect() {
        let a = Aabb::new([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]);
        let b = Aabb::new([1.0, 1.0, 1.0], [3.0, 3.0, 3.0]);
        assert!(a.intersects(&b));
    }

    #[test]
    fn test_aabb_no_intersect() {
        let a = Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        let b = Aabb::new([2.0, 2.0, 2.0], [3.0, 3.0, 3.0]);
        assert!(!a.intersects(&b));
    }

    #[test]
    fn test_world_create() {
        let world = PhysicsWorld::new();
        assert_eq!(world.bodies.len(), 0);
        assert_eq!(world.gravity[1], -196.2);
    }

    #[test]
    fn test_gravity_step() {
        let mut world = PhysicsWorld::new();
        world.bodies.insert(
            1,
            RigidBody {
                id: 1,
                position: [0.0, 10.0, 0.0],
                velocity: [0.0, 0.0, 0.0],
                half_extents: [1.0, 1.0, 1.0],
                mass: 1.0,
                gravity_scale: 1.0,
                anchored: false,
                can_collide: true,
                restitution: 0.0,
                friction: 0.3,
            },
        );

        world.substep(0.016);
        let body = &world.bodies[&1];
        assert!(body.velocity[1] < 0.0);
        assert!(body.position[1] < 10.0);
    }
}
