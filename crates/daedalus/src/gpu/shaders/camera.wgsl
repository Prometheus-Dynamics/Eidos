// The camera of the per-op kernels (`gpu::kernel::camera_words`): the lens
// projection of `eidos_calibration::project_camera_point_checked` in f32,
// the same as the sweep's. Prepended to an op's shader, which declares
// `params` with a `cam: Cam` member.

struct Cam {
    // fx, fy, cx, cy
    k: vec4<f32>,
    // skew, lens (0 pinhole, 1 fisheye), 0, 0
    k2: vec4<f32>,
    // k1, k2, k3, k4
    d0: vec4<f32>,
    // k5, k6, p1, p2
    d1: vec4<f32>,
}

const INVALID: f32 = -1.0e30;

fn ray_valid(r: vec2<f32>) -> bool {
    return r.x > -1.0e29;
}

// A 3x4 transform stored as three rows of (rotation row, translation).
fn apply_rows(r0: vec4<f32>, r1: vec4<f32>, r2: vec4<f32>, p: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        r0.x * p.x + r0.y * p.y + r0.z * p.z + r0.w,
        r1.x * p.x + r1.y * p.y + r1.z * p.z + r1.w,
        r2.x * p.x + r2.y * p.y + r2.z * p.z + r2.w,
    );
}

// The pixel of a camera-frame point through the lens, or INVALID.
fn project_cam(cam: Cam, p: vec3<f32>) -> vec2<f32> {
    if (!(p.z > 1.0e-9)) {
        return vec2<f32>(INVALID);
    }
    let x = p.x / p.z;
    let y = p.y / p.z;
    var dx = x;
    var dy = y;
    if (cam.k2.y > 0.5) {
        let r = sqrt(x * x + y * y);
        if (r > 1.0e-12) {
            let theta = atan(r);
            let t2 = theta * theta;
            let t4 = t2 * t2;
            let t6 = t4 * t2;
            let t8 = t4 * t4;
            let theta_d = theta * (1.0 + cam.d0.x * t2 + cam.d0.y * t4 + cam.d0.z * t6 + cam.d0.w * t8);
            let s = theta_d / r;
            dx = x * s;
            dy = y * s;
        }
    } else {
        let r2 = x * x + y * y;
        let r4 = r2 * r2;
        let r6 = r4 * r2;
        let num = 1.0 + cam.d0.x * r2 + cam.d0.y * r4 + cam.d0.z * r6;
        let den = 1.0 + cam.d0.w * r2 + cam.d1.x * r4 + cam.d1.y * r6;
        var radial = num;
        if (abs(den) > 1.0e-12) {
            radial = num / den;
        }
        let xy2 = 2.0 * x * y;
        dx = x * radial + cam.d1.z * xy2 + cam.d1.w * (r2 + 2.0 * x * x);
        dy = y * radial + cam.d1.z * (r2 + 2.0 * y * y) + cam.d1.w * xy2;
    }
    let u = cam.k.x * dx + cam.k2.x * dy + cam.k.z;
    let v = cam.k.y * dy + cam.k.w;
    if (abs(u) > 1.0e20 || abs(v) > 1.0e20) {
        return vec2<f32>(INVALID);
    }
    return vec2<f32>(u, v);
}

// f64 `round` of the CPU (half away from zero).
fn round_away(x: f32) -> f32 {
    return sign(x) * floor(abs(x) + 0.5);
}
