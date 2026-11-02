// Sub-pixel corner refinement (eidos-features `CornerSubPix`, OpenCV
// `cornerSubPix`): a workgroup a corner. Each iteration samples the
// `(2 hw + 3) x (2 hh + 3)` patch around the estimate bilinearly
// (getRectSubPix's incremental form inside the image, replicated borders
// outside) into workgroup memory, sums the weighted gradient products over
// the window across the workgroup, and steps to G^-1 b. The CPU sums in
// f64, these in f32 (a tree): positions agree to a small fraction of a
// pixel, and a corner at an iteration's stopping limit may stop a step
// apart.
//
// Slots (binding = slot + 1): 0 the image (bytes, four a word), 1 the
// window weights, 2 the corners (x, y; refined in place).

struct Params {
    // corners, half window x, half window y, iteration limit
    size: vec4<u32>,
    // image width, height, 0, 0
    image: vec4<u32>,
    // squared step limit, 0, 0, 0
    eps: vec4<f32>,
}

const MAX_PATCH: u32 = 1089u; // (2 * 15 + 3)^2

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> image: array<u32>;
@group(0) @binding(2) var<storage, read> weights: array<f32>;
@group(0) @binding(3) var<storage, read_write> corners: array<vec2<f32>>;

var<workgroup> samples: array<f32, 1089>;
var<workgroup> sums: array<array<f32, 5>, 64>;
var<workgroup> current: vec2<f32>;
var<workgroup> done: u32;

fn pixel(x: i32, y: i32) -> f32 {
    let w = i32(params.image.x);
    let h = i32(params.image.y);
    let i = u32(clamp(y, 0, h - 1) * w + clamp(x, 0, w - 1));
    return f32((image[i >> 2u] >> ((i & 3u) * 8u)) & 255u);
}

// Row `i` of the patch around `centre` (getRectSubPix to f32).
fn sample_row(centre: vec2<f32>, i: u32, pw: u32, ph: u32) {
    let cx = centre.x - (f32(pw) - 1.0) * 0.5;
    let cy = centre.y - (f32(ph) - 1.0) * 0.5;
    let ipx = floor(cx);
    let ipy = floor(cy);
    let ix = i32(ipx);
    let iy = i32(ipy);
    let w = i32(params.image.x);
    let h = i32(params.image.y);
    let y = iy + i32(i);
    if (0 <= ix && ix + i32(pw) < w && 0 <= iy && iy + i32(ph) < h) {
        let a = max(cx - ipx, 0.0001);
        let b = cy - ipy;
        let a12 = a * (1.0 - b);
        let a22 = a * b;
        let b1 = 1.0 - b;
        let b2 = b;
        let s = (1.0 - a) / a;
        var prev = (1.0 - a) * (b1 * pixel(ix, y) + b2 * pixel(ix, y + 1));
        for (var j = 0u; j < pw; j++) {
            let t = a12 * pixel(ix + i32(j) + 1, y) + a22 * pixel(ix + i32(j) + 1, y + 1);
            samples[i * pw + j] = prev + t;
            prev = t * s;
        }
        return;
    }
    let a = cx - ipx;
    let b = cy - ipy;
    let a11 = (1.0 - a) * (1.0 - b);
    let a12 = a * (1.0 - b);
    let a21 = (1.0 - a) * b;
    let a22 = a * b;
    for (var j = 0u; j < pw; j++) {
        let x = ix + i32(j);
        samples[i * pw + j] = pixel(x, y) * a11 + pixel(x + 1, y) * a12 + pixel(x, y + 1) * a21
            + pixel(x + 1, y + 1) * a22;
    }
}

@compute @workgroup_size(64)
fn subpix(@builtin(workgroup_id) wid: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let corner = wid.x + wid.y * groups.x;
    let valid = corner < params.size.x;
    let hw = params.size.y;
    let hh = params.size.z;
    let ww = 2u * hw + 1u;
    let wh = 2u * hh + 1u;
    let pw = ww + 2u;
    let ph = wh + 2u;
    var start = vec2<f32>(0.0);
    if (valid) {
        start = corners[corner];
    }
    if (lid.x == 0u) {
        current = start;
        done = select(1u, 0u, valid);
    }
    var iteration = 0u;
    loop {
        let finished = workgroupUniformLoad(&done);
        if (finished != 0u) {
            break;
        }
        let centre = current;
        for (var i = lid.x; i < ph; i += 64u) {
            sample_row(centre, i, pw, ph);
        }
        workgroupBarrier();
        var acc = array<f32, 5>(0.0, 0.0, 0.0, 0.0, 0.0);
        for (var k = lid.x; k < ww * wh; k += 64u) {
            let i = k / ww;
            let j = k % ww;
            let m = weights[k];
            let tgx = samples[(i + 1u) * pw + j + 2u] - samples[(i + 1u) * pw + j];
            let tgy = samples[(i + 2u) * pw + j + 1u] - samples[i * pw + j + 1u];
            let gxx = tgx * tgx * m;
            let gxy = tgx * tgy * m;
            let gyy = tgy * tgy * m;
            let px = f32(j) - f32(hw);
            let py = f32(i) - f32(hh);
            acc[0] += gxx;
            acc[1] += gxy;
            acc[2] += gyy;
            acc[3] += gxx * px + gxy * py;
            acc[4] += gxy * px + gyy * py;
        }
        sums[lid.x] = acc;
        workgroupBarrier();
        for (var stride = 32u; stride > 0u; stride >>= 1u) {
            if (lid.x < stride) {
                for (var s = 0u; s < 5u; s++) {
                    sums[lid.x][s] += sums[lid.x + stride][s];
                }
            }
            workgroupBarrier();
        }
        if (lid.x == 0u) {
            let a = sums[0][0];
            let b = sums[0][1];
            let c = sums[0][2];
            let bb1 = sums[0][3];
            let bb2 = sums[0][4];
            let det = a * c - b * b;
            if (abs(det) <= 4.930380657631324e-32) {
                done = 1u;
            } else {
                let scale = 1.0 / det;
                let next = vec2<f32>(
                    centre.x + c * scale * bb1 - b * scale * bb2,
                    centre.y - b * scale * bb1 + a * scale * bb2,
                );
                let d = next - centre;
                let err = d.x * d.x + d.y * d.y;
                current = next;
                let w = f32(params.image.x);
                let h = f32(params.image.y);
                iteration++;
                if (next.x < 0.0 || next.x >= w || next.y < 0.0 || next.y >= h
                    || iteration >= params.size.w || err <= params.eps.x) {
                    done = 1u;
                }
            }
        }
        workgroupBarrier();
    }
    if (lid.x == 0u && valid) {
        var out = current;
        if (abs(out.x - start.x) > f32(hw) || abs(out.y - start.y) > f32(hh)) {
            out = start;
        }
        corners[corner] = out;
    }
}
