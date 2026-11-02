// `depth.consistency` (eidos_depth::ConsistencyFilter::apply): per pixel,
// the other maps that agree with its depth (the forward-backward check).
// One invocation per reference pixel.

const MAX_OTHERS: u32 = 16u;

struct Params {
    cam: Cam,
    // width, height, others, 0
    size: vec4<u32>,
    // max reprojection px squared, max relative depth, 0, 0
    limits: vec4<f32>,
    // Per other map: other-from-reference rows, then reference-from-other
    // rows (six vec4 a map).
    poses: array<vec4<f32>, 96>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> rays: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read> depth: array<f32>;
@group(0) @binding(3) var<storage, read> others: array<f32>;
@group(0) @binding(4) var<storage, read_write> agreeing: array<u32>;

@compute @workgroup_size(64)
fn consistency(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let width = params.size.x;
    let height = params.size.y;
    let i = id.x + id.y * groups.x * 64u;
    if (i >= width * height) {
        return;
    }
    let z = depth[i];
    let ray = rays[i];
    if (!(z > 0.0) || !ray_valid(ray)) {
        // Not checked (the CPU skips it: no count, kept as it is).
        agreeing[i] = 0xffffffffu;
        return;
    }
    let x = f32(i % width);
    let y = f32(i / width);
    let point = vec3<f32>(ray.x * z, ray.y * z, z);
    let max_x = f32(width - 1u);
    let max_y = f32(height - 1u);
    var count = 0u;
    for (var o = 0u; o < params.size.z; o = o + 1u) {
        let b = 6u * o;
        let pixel = project_cam(params.cam, apply_rows(params.poses[b], params.poses[b + 1u], params.poses[b + 2u], point));
        if (pixel.x <= -1.0e29) {
            continue;
        }
        let u = round_away(pixel.x);
        let v = round_away(pixel.y);
        if (!(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y)) {
            continue;
        }
        let j = u32(v) * width + u32(u);
        let other_z = others[o * width * height + j];
        let other_ray = rays[j];
        if (!(other_z > 0.0) || !ray_valid(other_ray)) {
            continue;
        }
        let back = apply_rows(params.poses[b + 3u], params.poses[b + 4u], params.poses[b + 5u],
            vec3<f32>(other_ray.x * other_z, other_ray.y * other_z, other_z));
        let reprojected = project_cam(params.cam, back);
        if (reprojected.x <= -1.0e29) {
            continue;
        }
        let du = reprojected.x - x;
        let dv = reprojected.y - y;
        if (du * du + dv * dv <= params.limits.x && abs(back.z - z) <= params.limits.y * z) {
            count = min(count + 1u, 255u);
        }
    }
    agreeing[i] = count;
}
