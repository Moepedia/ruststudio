//! Software rasterizer: z-buffered flat-shaded triangles, perspective-correct clipping,
//! ground grid, wireframe overlay and selection outlines.

use crate::camera::Camera;
use crate::framebuffer::FrameBuffer;
use crate::math::{Mat4, Vec3};
use crate::scene::{extract_parts, RenderPart};
use rbx_core::{InstanceId, Scene};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct RenderOptions {
    /// Overlay triangle edges on every part.
    pub wireframe: bool,
    /// Draw the ground grid at y = 0.
    pub grid: bool,
    /// Bottom background colour (RGB).
    pub background: [u8; 3],
    /// Top background colour (RGB); set equal to `background` for a flat colour.
    pub background_top: [u8; 3],
    /// Instances to outline as selected.
    pub selected: HashSet<InstanceId>,
    pub grid_extent: f32,
    pub grid_step: f32,
    pub selection_color: [f32; 3],
    /// Direction (unit vector) from a surface toward the directional light.
    pub light_dir: Vec3,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            wireframe: false,
            grid: true,
            background: [24, 28, 36],
            background_top: [46, 56, 74],
            selected: HashSet::new(),
            grid_extent: 64.0,
            grid_step: 4.0,
            selection_color: [1.0, 0.62, 0.12],
            light_dir: Vec3::new(0.45, 0.85, 0.35).normalized(),
        }
    }
}

impl RenderOptions {
    pub fn flat(selected: HashSet<InstanceId>) -> Self {
        RenderOptions { grid: false, background: [24, 28, 36], background_top: [24, 28, 36], selected, ..Default::default() }
    }
}

/// Render a whole scene into a new framebuffer.
pub fn render_scene(
    scene: &Scene,
    camera: &Camera,
    width: usize,
    height: usize,
    options: &RenderOptions,
) -> FrameBuffer {
    let parts = extract_parts(scene);
    render_parts(&parts, camera, width, height, options)
}

#[derive(Clone, Copy, Debug)]
pub struct ClipVert {
    pub pos: [f32; 4],
    pub color: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct ScreenVert {
    x: f32,
    y: f32,
    /// Depth in [0, 1] (NDC z remapped).
    z: f32,
}

pub type PlaneFn = fn([f32; 4]) -> f32;

const FRUSTUM_PLANES: [PlaneFn; 7] = [
    |p| p[2] + p[3], // near:   z + w >= 0
    |p| p[3] - p[2], // far:    w - z >= 0
    |p| p[0] + p[3], // left:   x + w >= 0
    |p| p[3] - p[0], // right:  w - x >= 0
    |p| p[1] + p[3], // bottom: y + w >= 0
    |p| p[3] - p[1], // top:    w - y >= 0
    |p| p[3] - 1e-6, // in front of the eye
];

fn clip_polygon_plane(poly: &[ClipVert], plane: PlaneFn) -> Vec<ClipVert> {
    let mut out: Vec<ClipVert> = Vec::with_capacity(poly.len() + 2);
    if poly.is_empty() {
        return out;
    }
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let da = plane(a.pos);
        let db = plane(b.pos);
        let a_in = da >= 0.0;
        let b_in = db >= 0.0;
        if a_in {
            out.push(a);
        }
        if a_in != b_in {
            let denom = da - db;
            if denom.abs() > 1e-12 {
                let t = (da / denom).clamp(0.0, 1.0);
                let mut pos = [0.0f32; 4];
                for k in 0..4 {
                    pos[k] = a.pos[k] + (b.pos[k] - a.pos[k]) * t;
                }
                let color = a.color.lerp(b.color, t);
                out.push(ClipVert { pos, color });
            }
        }
    }
    out
}

/// Clip a convex polygon in homogeneous clip space against the view frustum.
pub fn clip_polygon(poly: Vec<ClipVert>, planes: &[PlaneFn]) -> Vec<ClipVert> {
    let mut cur = poly;
    for plane in planes {
        cur = clip_polygon_plane(&cur, *plane);
        if cur.len() < 3 {
            return Vec::new();
        }
    }
    cur
}

fn project(v: ClipVert, width: f32, height: f32) -> ScreenVert {
    let w = v.pos[3];
    let inv_w = if w.abs() > 1e-9 { 1.0 / w } else { 0.0 };
    let nx = v.pos[0] * inv_w;
    let ny = v.pos[1] * inv_w;
    let nz = v.pos[2] * inv_w;
    ScreenVert {
        x: (nx * 0.5 + 0.5) * width,
        y: (0.5 - ny * 0.5) * height,
        z: nz * 0.5 + 0.5,
    }
}

#[inline]
fn edge(a: ScreenVert, b: ScreenVert, px: f32, py: f32) -> f32 {
    (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x)
}

fn raster_triangle(fb: &mut FrameBuffer, depth: &mut [f32], a: ScreenVert, b: ScreenVert, c: ScreenVert, rgb: [u8; 3]) {
    let area = edge(a, b, c.x, c.y);
    if !area.is_finite() || area.abs() < 1e-7 {
        return;
    }
    let w = fb.width as f32;
    let h = fb.height as f32;
    let min_x = a.x.min(b.x).min(c.x).floor().clamp(0.0, w) as usize;
    let max_x = (a.x.max(b.x).max(c.x).ceil().clamp(0.0, w)) as usize;
    let min_y = a.y.min(b.y).min(c.y).floor().clamp(0.0, h) as usize;
    let max_y = (a.y.max(b.y).max(c.y).ceil().clamp(0.0, h)) as usize;
    if min_x >= max_x || min_y >= max_y {
        return;
    }
    let inv_area = 1.0 / area;
    const EPS: f32 = -1e-5;
    for y in min_y..max_y {
        let py = y as f32 + 0.5;
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let w0 = edge(b, c, px, py) * inv_area;
            if w0 < EPS {
                continue;
            }
            let w1 = edge(c, a, px, py) * inv_area;
            if w1 < EPS {
                continue;
            }
            let w2 = 1.0 - w0 - w1;
            if w2 < EPS {
                continue;
            }
            let z = w0 * a.z + w1 * b.z + w2 * c.z;
            if !(0.0..=1.0).contains(&z) {
                continue;
            }
            let idx = y * fb.width + x;
            if z < depth[idx] {
                depth[idx] = z;
                fb.set_pixel(x, y, rgb);
            }
        }
    }
}

fn shade(base: Vec3, normal: Vec3, light_dir: Vec3) -> Vec3 {
    let ndl = normal.dot(light_dir).max(0.0);
    let hemi = 0.5 + 0.5 * normal.y;
    let intensity = 0.36 + 0.30 * hemi + 0.42 * ndl;
    (base * intensity + Vec3::splat(0.04)).max(Vec3::ZERO).min(Vec3::ONE)
}

fn to_u8(c: Vec3) -> [u8; 3] {
    [
        (c.x.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.y.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.z.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

/// A triangle in world space.
#[derive(Clone, Copy)]
pub struct WorldTriangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub color: [f32; 3],
    pub transparency: f32,
}

/// Box mesh: 6 faces x 2 triangles. Outward-facing CCW winding.
fn box_triangles(part: &RenderPart) -> Vec<WorldTriangle> {
    let c = part.corners();
    let faces: [(usize, usize, usize, usize); 6] = [
        (4, 5, 6, 7), // +Z
        (1, 0, 3, 2), // -Z
        (5, 1, 2, 6), // +X
        (0, 4, 7, 3), // -X
        (3, 7, 6, 2), // +Y
        (0, 1, 5, 4), // -Y
    ];
    let mut tris = Vec::with_capacity(12);
    for (i0, i1, i2, i3) in faces {
        let quad = [(c[i0], c[i1], c[i2]), (c[i0], c[i2], c[i3])];
        for (a, b, cc) in quad {
            tris.push(WorldTriangle { a, b, c: cc, color: part.color, transparency: part.transparency });
        }
    }
    tris
}

fn lerp_color(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Draw a clipped 3D line. `depth_test` tests (and optionally writes) the z-buffer with `bias`.
#[allow(clippy::too_many_arguments)]
fn draw_line_3d(
    fb: &mut FrameBuffer,
    depth: &mut [f32],
    vp: &Mat4,
    p0: Vec3,
    p1: Vec3,
    color: [u8; 3],
    thickness: usize,
    depth_test: bool,
    write_depth: bool,
    bias: f32,
) {
    let pa = vp.transform_point_h(p0);
    let pb = vp.transform_point_h(p1);
    let mut t0 = 0.0f32;
    let mut t1 = 1.0f32;
    // Clip against near (z+w>=0), far (w-z>=0) and w>0 planes in homogeneous space.
    let planes: [PlaneFn; 3] = [|p| p[2] + p[3], |p| p[3] - p[2], |p| p[3] - 1e-6];
    for plane in planes {
        let da = plane(pa);
        let db = plane(pb);
        if da < 0.0 && db < 0.0 {
            return;
        }
        if da < 0.0 || db < 0.0 {
            let denom = da - db;
            if denom.abs() < 1e-12 {
                return;
            }
            let t = (da / denom).clamp(0.0, 1.0);
            if da < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t0 > t1 {
        return;
    }
    let mut ca = [0.0f32; 4];
    let mut cb = [0.0f32; 4];
    for k in 0..4 {
        ca[k] = pa[k] + (pb[k] - pa[k]) * t0;
        cb[k] = pa[k] + (pb[k] - pa[k]) * t1;
    }
    let sa = project(ClipVert { pos: ca, color: Vec3::ZERO }, fb.width as f32, fb.height as f32);
    let sb = project(ClipVert { pos: cb, color: Vec3::ZERO }, fb.width as f32, fb.height as f32);
    if !sa.x.is_finite() || !sa.y.is_finite() || !sb.x.is_finite() || !sb.y.is_finite() {
        return;
    }
    let dx = sb.x - sa.x;
    let dy = sb.y - sa.y;
    let steps = dx.abs().max(dy.abs()).ceil() as usize;
    let thick = thickness.max(1);
    let half = (thick as isize - 1) / 2;
    for i in 0..=steps {
        let t = if steps == 0 { 0.0 } else { i as f32 / steps as f32 };
        let x = sa.x + dx * t;
        let y = sa.y + dy * t;
        let z = sa.z + (sb.z - sa.z) * t;
        if !(0.0..=1.0).contains(&z) {
            continue;
        }
        let zc = z - bias;
        for oy in 0..thick as isize {
            for ox in 0..thick as isize {
                let px = (x.round() as isize) + ox - half;
                let py = (y.round() as isize) + oy - half;
                if px < 0 || py < 0 || px >= fb.width as isize || py >= fb.height as isize {
                    continue;
                }
                let idx = py as usize * fb.width + px as usize;
                if depth_test {
                    if zc > depth[idx] {
                        continue;
                    }
                    if write_depth && zc < depth[idx] {
                        depth[idx] = zc;
                    }
                }
                fb.set_pixel(px as usize, py as usize, color);
            }
        }
    }
}

const BOX_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (3, 0),
    (4, 5),
    (5, 6),
    (6, 7),
    (7, 4),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

fn draw_grid(fb: &mut FrameBuffer, depth: &mut [f32], vp: &Mat4, options: &RenderOptions) {
    let extent = options.grid_extent.max(1.0);
    let step = options.grid_step.max(0.1);
    let n = (extent / step).round() as i32;
    let minor = [78, 88, 104];
    let major = [104, 116, 136];
    let axis_x = [168, 74, 74];
    let axis_z = [70, 104, 178];
    for i in -n..=n {
        let v = i as f32 * step;
        let color = if i == 0 {
            axis_z
        } else if i % 5 == 0 {
            major
        } else {
            minor
        };
        draw_line_3d(fb, depth, vp, Vec3::new(v, 0.0, -extent), Vec3::new(v, 0.0, extent), color, 1, true, true, 0.0);
        let color = if i == 0 {
            axis_x
        } else if i % 5 == 0 {
            major
        } else {
            minor
        };
        draw_line_3d(fb, depth, vp, Vec3::new(-extent, 0.0, v), Vec3::new(extent, 0.0, v), color, 1, true, true, 0.0);
    }
}

/// Render extracted parts into a framebuffer.
pub fn render_parts(
    parts: &[RenderPart],
    camera: &Camera,
    width: usize,
    height: usize,
    options: &RenderOptions,
) -> FrameBuffer {
    let width = width.max(1);
    let height = height.max(1);
    let mut fb = FrameBuffer::new(width, height, options.background);
    // Subtle vertical gradient background.
    for y in 0..height {
        let t = y as f32 / (height.max(2) - 1) as f32;
        let c = to_u8(Vec3::from_array(options.background_top.map(|v| v as f32 / 255.0))
            .lerp(Vec3::from_array(options.background.map(|v| v as f32 / 255.0)), t));
        for x in 0..width {
            fb.set_pixel(x, y, c);
        }
    }
    let mut depth = vec![1.0f32; width * height];
    let aspect = width as f32 / height as f32;
    let vp = camera.view_projection(aspect);

    if options.grid {
        draw_grid(&mut fb, &mut depth, &vp, options);
    }

    let light = if options.light_dir.length_squared() > 1e-8 {
        options.light_dir.normalized()
    } else {
        Vec3::Y
    };

    for part in parts {
        let tris = box_triangles(part);
        for tri in &tris {
            let n = (tri.b - tri.a).cross(tri.c - tri.a).normalized();
            let base = Vec3::from_array(tri.color);
            let shaded = shade(base, n, light);
            // Fake slight transparency by blending toward background colour.
            let shaded = if tri.transparency > 0.01 {
                let bg = Vec3::from_array(options.background.map(|v| v as f32 / 255.0));
                shaded.lerp(bg, tri.transparency)
            } else {
                shaded
            };
            let color = to_u8(shaded);
            let mut poly = Vec::with_capacity(3);
            for p in [tri.a, tri.b, tri.c] {
                poly.push(ClipVert { pos: vp.transform_point_h(p), color: Vec3::from_array(tri.color) });
            }
            let clipped = clip_polygon(poly, &FRUSTUM_PLANES);
            if clipped.len() < 3 {
                continue;
            }
            let screen: Vec<ScreenVert> = clipped
                .iter()
                .map(|v| project(*v, width as f32, height as f32))
                .collect();
            for i in 1..screen.len() - 1 {
                raster_triangle(&mut fb, &mut depth, screen[0], screen[i], screen[i + 1], color);
            }
        }

        let corners = part.corners();
        if options.wireframe {
            let wc = to_u8((Vec3::from_array(part.color) * 1.45 + Vec3::splat(0.08)).min(Vec3::ONE));
            for (i, j) in BOX_EDGES {
                draw_line_3d(&mut fb, &mut depth, &vp, corners[i], corners[j], wc, 1, true, false, 0.002);
            }
        }
        if options.selected.contains(&part.id) {
            let sc = to_u8(Vec3::from_array(options.selection_color));
            for (i, j) in BOX_EDGES {
                draw_line_3d(&mut fb, &mut depth, &vp, corners[i], corners[j], sc, 2, true, false, 0.004);
            }
        }
    }

    fb
}

/// Utility used by tests / external callers: blend two RGB triples.
pub fn blend_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    lerp_color(a, b, t)
}
