use rbx_core::{Scene, Value};
use rbx_render::framebuffer::FrameBuffer;
use rbx_render::math::{Mat3, Mat4};
use rbx_render::picking::{pick_instance, pick_part_from_list, ray_from_ndc, ray_from_viewport};
use rbx_render::scene::extract_parts;
use rbx_render::{render_parts, render_scene, Camera, RenderOptions, Vec3};
use std::collections::HashSet;

fn part_scene(class: &str, name: &str, props: &[(&str, Value)]) -> (Scene, u64) {
    let mut scene = Scene::new();
    let id = scene.create(class, name, None);
    for (k, v) in props {
        assert!(scene.set_property(id, k, v.clone()));
    }
    (scene, id)
}

fn approx(a: f32, b: f32, eps: f32) {
    assert!((a - b).abs() <= eps, "expected {a} ~= {b} (eps {eps})");
}

fn approx_vec(a: Vec3, b: Vec3, eps: f32) {
    approx(a.x, b.x, eps);
    approx(a.y, b.y, eps);
    approx(a.z, b.z, eps);
}

fn non_background(fb: &FrameBuffer, bg: [u8; 3]) -> usize {
    fb.pixel_count_with(|p| p[0] != bg[0] || p[1] != bg[1] || p[2] != bg[2])
}

fn flat_options() -> RenderOptions {
    let mut o = RenderOptions::default();
    o.grid = false;
    o.background = [24, 28, 36];
    o.background_top = [24, 28, 36];
    o
}

#[test]
fn camera_view_matrix_points_at_target() {
    let mut cam = Camera::default();
    cam.target = Vec3::new(1.0, 2.0, 3.0);
    cam.distance = 15.0;
    let eye = cam.eye();
    approx((eye - cam.target).length(), 15.0, 1e-4);
    let view = cam.view_matrix();
    let eye_view = view.transform_point(eye);
    approx_vec(eye_view, Vec3::ZERO, 1e-4);
    let target_view = view.transform_point(cam.target);
    approx_vec(target_view, Vec3::new(0.0, 0.0, -15.0), 1e-4);
    // Camera basis vectors are orthonormal.
    approx(cam.forward().dot(cam.right()), 0.0, 1e-5);
    approx(cam.forward().dot(cam.up()), 0.0, 1e-5);
    approx(cam.right().dot(cam.up()), 0.0, 1e-5);
}

#[test]
fn camera_projection_puts_target_at_center() {
    let cam = Camera::default();
    let vp = cam.view_projection(16.0 / 9.0);
    let clip = vp.transform_point_h(cam.target);
    approx(clip[0] / clip[3], 0.0, 1e-4);
    approx(clip[1] / clip[3], 0.0, 1e-4);
    assert!(clip[3] > 0.0);
    let ndc_z = clip[2] / clip[3];
    assert!(ndc_z > -1.0 && ndc_z < 1.0, "target ndc z = {ndc_z}");
}

#[test]
fn perspective_perspective_vs_ortho() {
    let cam = Camera::default();
    let aspect = 1.5;
    let persp = cam.view_projection(aspect);
    let near_pt = Vec3::new(cam.target.x + 2.0, cam.target.y, cam.target.z);
    let a = persp.transform_point_h(near_pt);
    // Orthographic projection keeps x independent of depth.
    let mut ortho = cam;
    ortho.set_orthographic(true);
    let ovp = ortho.view_projection(aspect);
    // Compare the screen x of two world points on the camera-right axis at different depths.
    let right = cam.right();
    let forward = cam.forward();
    let p_far = cam.target + right * 2.0 + forward * 5.0;
    let p_near = cam.target + right * 2.0;
    let clip_o_far = ovp.transform_point_h(p_far);
    let clip_o_near = ovp.transform_point_h(p_near);
    // Ortho: same world lateral offset => same NDC x.
    approx(clip_o_far[0] / clip_o_far[3], clip_o_near[0] / clip_o_near[3], 1e-4);
    // Perspective: farther point appears closer to the center (smaller |ndc x|).
    let clip_p_far = persp.transform_point_h(p_far);
    let clip_p_near = persp.transform_point_h(p_near);
    let x_far = (clip_p_far[0] / clip_p_far[3]).abs();
    let x_near = (clip_p_near[0] / clip_p_near[3]).abs();
    assert!(x_far < x_near, "far {x_far} should be < near {x_near}");
    // Point at target is centered under perspective too.
    let t = persp.transform_point_h(cam.target);
    approx(t[0] / t[3], 0.0, 1e-4);
    let _ = a;
}

#[test]
fn camera_orbit_pan_zoom() {
    let mut cam = Camera::default();
    let eye0 = cam.eye();
    let yaw0 = cam.yaw;
    let pitch0 = cam.pitch;
    cam.orbit(20.0, 10.0);
    assert!(cam.yaw != yaw0);
    assert!(cam.pitch > pitch0);
    assert!((cam.eye() - eye0).length() > 1e-3);
    // Distance from target is preserved by orbit.
    approx((cam.eye() - cam.target).length(), cam.distance, 1e-4);
    // Pitch clamps near +/- 89 degrees.
    cam.orbit(0.0, 100_000.0);
    assert!(cam.pitch < 1.56 && cam.pitch > 1.5);
    cam.orbit(0.0, -200_000.0);
    assert!(cam.pitch > -1.56 && cam.pitch < -1.5);

    // Zoom in reduces distance.
    let mut cam = Camera::default();
    cam.zoom(0.5);
    approx(cam.distance, 10.0, 1e-4);
    cam.zoom(2.0);
    approx(cam.distance, 20.0, 1e-4);
    cam.zoom(1e9);
    assert!(cam.distance <= 5000.0);
    cam.zoom(1e-9);
    assert!(cam.distance >= 0.05);

    // Pan moves the target in the camera plane and keeps the eye at the same distance.
    let mut cam = Camera::default();
    let t0 = cam.target;
    let dist0 = cam.distance;
    cam.pan(30.0, -15.0);
    assert!((cam.target - t0).length() > 1e-3);
    approx(cam.distance, dist0, 1e-6);
    approx((cam.eye() - cam.target).length(), dist0, 1e-4);
}

#[test]
fn camera_focus_and_ortho_toggle() {
    let mut cam = Camera::default();
    cam.focus(Vec3::new(5.0, 1.0, -2.0), Some(12.0));
    approx_vec(cam.target, Vec3::new(5.0, 1.0, -2.0), 1e-6);
    approx(cam.distance, 12.0, 1e-6);
    let d0 = cam.distance;
    cam.set_orthographic(true);
    assert!(cam.orthographic);
    approx(cam.ortho_height, 2.0 * (cam.fov_y * 0.5).tan() * d0, 1e-3);
    cam.set_orthographic(false);
    assert!(!cam.orthographic);
    approx(cam.distance, d0, 1e-3);
}

#[test]
fn render_colored_cube_to_framebuffer() {
    let (scene, _id) = part_scene(
        "Part",
        "RedCube",
        &[
            ("Size", Value::Vector3([4.0, 4.0, 4.0])),
            ("Position", Value::Vector3([0.0, 0.0, 0.0])),
            ("Color", Value::Color3([1.0, 0.0, 0.0])),
        ],
    );
    let cam = Camera::default();
    let opts = flat_options();
    let fb = render_scene(&scene, &cam, 160, 120, &opts);
    assert_eq!(fb.width, 160);
    assert_eq!(fb.height, 120);
    assert_eq!(fb.pixels.len(), 160 * 120 * 4);
    let n = non_background(&fb, opts.background);
    assert!(n > 200, "expected a visible cube, got {n} non-background pixels");
    // Center of the viewport hits the cube and is red-dominant.
    let center = fb.get_pixel(80, 60).unwrap();
    assert!(center[0] > center[2] + 40, "center pixel should be red: {center:?}");
    assert!(center[0] > center[1] + 40, "center pixel should be red: {center:?}");
    // Corners remain background.
    assert_eq!(fb.get_pixel(0, 0).unwrap(), [24, 28, 36, 255]);

    // Empty scene renders only background.
    let empty = Scene::new();
    let fb_empty = render_scene(&empty, &cam, 64, 48, &opts);
    assert_eq!(non_background(&fb_empty, opts.background), 0);
}

#[test]
fn render_defaults_and_properties() {
    // A bare Part with no properties renders with default 4x1x2 size and default colour.
    let (scene, id) = part_scene("Part", "Bare", &[]);
    let parts = extract_parts(&scene);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].id, id);
    approx_vec(parts[0].half_extents, Vec3::new(2.0, 0.5, 1.0), 1e-6);
    approx_vec(parts[0].center, Vec3::ZERO, 1e-6);
    // Legacy Color3uint8 stored as raw 0..255 bytes.
    let mut scene2 = scene.clone();
    // Remove the canonical "Color" if the core crate seeded a default one.
    if let Some(inst) = scene2.get_mut(id) {
        inst.properties.remove("Color");
    }
    scene2.set_property(id, "Color3uint8", Value::Vector3([0.0, 255.0, 0.0]));
    let parts2 = extract_parts(&scene2);
    assert!((parts2[0].color[1] - 1.0).abs() < 1e-6);
    // Disabled parts are not rendered.
    scene2.get_mut(id).unwrap().enabled = false;
    assert!(extract_parts(&scene2).is_empty());
    // CFrame map with Position is honored.
    let mut scene3 = Scene::new();
    let id3 = scene3.create("Part", "CFramed", None);
    // Core crates may seed a default "Position"; remove it so CFrame is the only transform.
    if let Some(inst) = scene3.get_mut(id3) {
        inst.properties.remove("Position");
    }
    let mut m = std::collections::BTreeMap::new();
    m.insert("Position".to_string(), Value::Vector3([1.0, 2.0, 3.0]));
    scene3.set_property(id3, "CFrame", Value::Map(m));
    let p3 = extract_parts(&scene3);
    approx_vec(p3[0].center, Vec3::new(1.0, 2.0, 3.0), 1e-6);
}

#[test]
fn near_and_far_clipping() {
    let opts = flat_options();
    // Part behind the camera contributes nothing.
    let (mut scene, behind_id) = part_scene(
        "Part",
        "Behind",
        &[("Size", Value::Vector3([4.0, 4.0, 4.0])), ("Position", Value::Vector3([0.0, 0.0, 0.0]))],
    );
    let cam = Camera::default();
    let behind = cam.eye() - cam.forward() * 10.0;
    assert!(scene.set_property(behind_id, "Position", Value::Vector3(behind.to_array())));
    let fb = render_scene(&scene, &cam, 96, 72, &opts);
    assert_eq!(non_background(&fb, opts.background), 0);

    // Part beyond the far plane contributes nothing.
    let mut cam = Camera::default();
    cam.distance = 20.0;
    cam.far = 8.0;
    let fb = render_scene(&scene, &cam, 96, 72, &opts);
    assert_eq!(non_background(&fb, opts.background), 0);
    // With a far plane past the part it is visible again.
    cam.far = 100.0;
    let (scene_ok, _) = part_scene(
        "Part",
        "Front",
        &[("Size", Value::Vector3([4.0, 4.0, 4.0])), ("Position", Value::Vector3([0.0, 0.0, 0.0]))],
    );
    let fb = render_scene(&scene_ok, &cam, 96, 72, &opts);
    assert!(non_background(&fb, opts.background) > 50);

    // Part that straddles the near plane (camera sits inside a big box) still renders,
    // exercising polygon clipping against the near plane.
    let (scene_big, _) = part_scene(
        "Part",
        "Big",
        &[("Size", Value::Vector3([30.0, 30.0, 30.0])), ("Position", Value::Vector3([0.0, 0.0, 0.0]))],
    );
    let mut cam = Camera::default();
    cam.distance = 5.0;
    let fb = render_scene(&scene_big, &cam, 96, 72, &opts);
    let n = non_background(&fb, opts.background);
    assert!(n > 1000, "box surrounding the camera should fill the view, got {n}");
    // A part partly in front of the camera (one half behind the near plane).
    let (scene_edge, _) = part_scene(
        "Part",
        "Edge",
        &[("Size", Value::Vector3([2.0, 2.0, 2.0])), ("Position", Value::Vector3([0.0, 0.0, 0.0]))],
    );
    let mut cam = Camera::default();
    cam.distance = 1.05;
    let fb = render_scene(&scene_edge, &cam, 96, 72, &opts);
    assert!(non_background(&fb, opts.background) > 100);
}

#[test]
fn render_orthographic_cube() {
    let (scene, _) = part_scene(
        "Part",
        "Cube",
        &[("Size", Value::Vector3([4.0, 4.0, 4.0])), ("Color", Value::Color3([0.2, 0.5, 0.9]))],
    );
    let mut cam = Camera::default();
    cam.set_orthographic(true);
    let opts = flat_options();
    let fb = render_scene(&scene, &cam, 120, 90, &opts);
    assert!(non_background(&fb, opts.background) > 200);
    let c = fb.get_pixel(60, 45).unwrap();
    assert!(c[2] > c[0], "center pixel should be blue-ish: {c:?}");

    // Zooming ortho in changes the footprint.
    let n_before = non_background(&fb, opts.background);
    let mut cam_zoom = cam;
    cam_zoom.zoom(0.5);
    let fb_zoom = render_scene(&scene, &cam_zoom, 120, 90, &opts);
    let n_after = non_background(&fb_zoom, opts.background);
    assert!(n_after > n_before, "zoom in should grow the cube: {n_before} -> {n_after}");
}

#[test]
fn grid_wireframe_and_selection_render() {
    let (scene, id) = part_scene(
        "Part",
        "Cube",
        &[("Size", Value::Vector3([4.0, 4.0, 4.0])), ("Position", Value::Vector3([0.0, 3.0, 0.0]))],
    );
    let cam = Camera::default();

    // Grid only (no parts).
    let empty = Scene::new();
    let mut opts = flat_options();
    opts.grid = true;
    let fb_grid = render_scene(&empty, &cam, 200, 150, &opts);
    assert!(non_background(&fb_grid, opts.background) > 20, "grid should draw lines");

    // Wireframe adds brighter edge pixels compared to plain shading.
    let mut plain = flat_options();
    plain.grid = false;
    let fb_plain = render_scene(&scene, &cam, 200, 150, &plain);
    let mut wire = flat_options();
    wire.grid = false;
    wire.wireframe = true;
    let fb_wire = render_scene(&scene, &cam, 200, 150, &wire);
    let diff = fb_plain
        .pixels
        .chunks_exact(4)
        .zip(fb_wire.pixels.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    assert!(diff > 20, "wireframe should change edge pixels, changed={diff}");

    // Selection outline draws in the selection colour.
    let mut sel = flat_options();
    sel.selected = HashSet::from([id]);
    sel.selection_color = [1.0, 0.0, 1.0];
    let fb_sel = render_scene(&scene, &cam, 200, 150, &sel);
    let magenta = fb_sel.pixel_count_with(|p| p[0] > 180 && p[1] < 90 && p[2] > 180);
    assert!(magenta > 10, "expected magenta selection outline pixels, got {magenta}");

    // Partial transparency blends toward the background but still renders.
    let mut scene_t = scene.clone();
    scene_t.set_property(id, "Transparency", Value::Number(0.5));
    let fb_t = render_scene(&scene_t, &cam, 200, 150, &plain);
    assert!(non_background(&fb_t, plain.background) > 100);
}

#[test]
fn ppm_export_and_framebuffer_helpers() {
    let (scene, _) = part_scene(
        "Part",
        "Cube",
        &[("Size", Value::Vector3([3.0, 3.0, 3.0])), ("Color", Value::Color3([0.0, 0.8, 0.2]))],
    );
    let fb = render_scene(&scene, &Camera::default(), 32, 24, &flat_options());
    let ppm = fb.to_ppm();
    assert!(ppm.starts_with(b"P6\n32 24\n255\n"));
    assert_eq!(ppm.len(), "P6\n32 24\n255\n".len() + 32 * 24 * 3);
    let path = std::env::temp_dir().join(format!("rbx_render_test_{}.ppm", std::process::id()));
    fb.write_ppm(&path).unwrap();
    let on_disk = std::fs::read(&path).unwrap();
    assert_eq!(on_disk, ppm);
    let _ = std::fs::remove_file(&path);

    let mut fb2 = FrameBuffer::new(2, 2, [1, 2, 3]);
    fb2.set_pixel(1, 1, [9, 8, 7]);
    assert_eq!(fb2.get_pixel(1, 1), Some([9, 8, 7, 255]));
    assert_eq!(fb2.get_pixel(5, 5), None);
}

#[test]
fn ray_aabb_intersection() {
    let ray = rbx_render::Ray::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0));
    let t = ray.intersect_aabb(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)).unwrap();
    approx(t, 9.0, 1e-4);

    // Ray pointing away misses.
    let away = rbx_render::Ray::new(Vec3::new(0.0, 0.0, 10.0), Vec3::new(0.0, 0.0, 1.0));
    assert!(away.intersect_aabb(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)).is_none());
    // Ray parallel and outside misses.
    let offset = rbx_render::Ray::new(Vec3::new(3.0, 0.0, 10.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(offset.intersect_aabb(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0)).is_none());

    // Origin inside box hits at t = 0.
    let inside = rbx_render::Ray::new(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(inside.intersect_aabb(Vec3::splat(-1.0), Vec3::splat(1.0)), Some(0.0));

    // Rotated box: a world AABB would contain the corner point, the OBB does not.
    let mut scene = Scene::new();
    let id = scene.create("Part", "Rotated", None);
    scene.set_property(id, "Size", Value::Vector3([4.0, 2.0, 4.0]));
    scene.set_property(id, "Orientation", Value::Vector3([0.0, 45.0, 0.0]));
    let parts = extract_parts(&scene);
    let corner_ray = rbx_render::Ray::new(Vec3::new(2.5, 5.0, 2.5), Vec3::new(0.0, -1.0, 0.0));
    assert!(corner_ray.intersect_aabb(Vec3::splat(-2.83), Vec3::splat(2.83)).is_some());
    assert!(corner_ray.intersect_part(&parts[0]).is_none());
    // A ray toward the center still hits the rotated part.
    let center_ray = rbx_render::Ray::new(Vec3::new(5.0, 0.0, 5.0), Vec3::new(-1.0, 0.0, -1.0));
    assert!(center_ray.intersect_part(&parts[0]).is_some());
    let hit = pick_part_from_list(&parts, &center_ray).unwrap();
    assert_eq!(hit.instance_id, id);

    let _ = (Mat3::identity(), Mat4::identity());
}

#[test]
fn viewport_ray_picking_selects_nearest_part() {
    let mut scene = Scene::new();
    let near = scene.create("Part", "Near", None);
    scene.set_property(near, "Size", Value::Vector3([2.0, 2.0, 2.0]));
    scene.set_property(near, "Position", Value::Vector3([0.0, 0.0, 3.0]));
    let far = scene.create("Part", "Far", None);
    scene.set_property(far, "Size", Value::Vector3([2.0, 2.0, 2.0]));
    scene.set_property(far, "Position", Value::Vector3([0.0, 0.0, -3.0]));

    let mut cam = Camera::default();
    cam.yaw = 0.0;
    cam.pitch = 0.0;
    let (w, h) = (200.0f32, 150.0f32);
    // Center click looks straight down -Z from (0, 0, 20) through both boxes.
    let ray = ray_from_viewport(&cam, w * 0.5, h * 0.5, w, h);
    let hit = pick_instance(&scene, &ray).unwrap();
    assert_eq!(hit.instance_id, near, "nearest part along the ray should win");

    // Remove the near part; the same click picks the far part.
    let mut scene2 = scene.clone();
    scene2.remove(near);
    let hit2 = pick_instance(&scene2, &ray).unwrap();
    assert_eq!(hit2.instance_id, far);

    // Corner click hits nothing.
    // Move the near box back to the center line; a click near the top-left corner misses it.
    scene.set_property(near, "Position", Value::Vector3([0.0, 0.0, 3.0]));
    let side = ray_from_viewport(&cam, 5.0, 5.0, w, h);
    assert!(pick_instance(&scene, &side).is_none());

    // NDC ray agrees with the viewport ray.
    let ndc_ray = ray_from_ndc(&cam, 0.0, 0.0, w / h);
    approx_vec(ndc_ray.direction, ray.direction, 1e-4);

    // Orthographic picking also works.
    let mut ocam = cam;
    ocam.set_orthographic(true);
    let oray = ray_from_viewport(&ocam, w * 0.5, h * 0.5, w, h);
    assert!(pick_instance(&scene, &oray).is_some());
}

#[test]
fn render_parts_directly_matches_render_scene() {
    let (scene, _) = part_scene(
        "Part",
        "Cube",
        &[("Size", Value::Vector3([3.0, 3.0, 3.0])), ("Color", Value::Color3([0.6, 0.3, 0.1]))],
    );
    let parts = extract_parts(&scene);
    let cam = Camera::default();
    let opts = flat_options();
    let a = render_scene(&scene, &cam, 80, 60, &opts);
    let b = render_parts(&parts, &cam, 80, 60, &opts);
    assert_eq!(a, b);
}
