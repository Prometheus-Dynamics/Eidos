// `detectors.tracked`, the window filter of the tracked tag detector's
// window search (`TrackWindowSearch::apply_windows_mask_into`): each
// candidate quad of a window rounded to whole pixels (half away from zero,
// as `f32::round`), kept when every corner lies in the window's trusted
// interior (`band` in from every window edge that is not a level edge), and
// moved to level pixels. One invocation per candidate.
//
// Slots (binding = slot + 1): 0 candidate corners (8 f32 words each), 1 the
// window of each candidate, 2 windows (x, y, width, height), 3 out (keep
// then 8 i32 corner words per candidate).

struct Params {
    // level width, level height, band, candidates
    size: vec4<u32>,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> corners: array<u32>;
@group(0) @binding(2) var<storage, read> owner: array<u32>;
@group(0) @binding(3) var<storage, read> windows: array<vec4<u32>>;
@group(0) @binding(4) var<storage, read_write> out: array<u32>;

fn flat64(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

// `f32::round` then `as i32`: the fraction `v - trunc(v)` is exact, and a
// half or more rounds away from zero.
fn round_away(v: f32) -> i32 {
    let t = trunc(v);
    if (abs(v - t) >= 0.5) {
        return i32(t + sign(v));
    }
    return i32(t);
}

@compute @workgroup_size(64)
fn keep(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = flat64(id, groups);
    if (q >= params.size.w) {
        return;
    }
    let roi = windows[owner[q]];
    let band = i32(params.size.z);
    let w = i32(roi.z);
    let h = i32(roi.w);
    let x0 = select(0, band, roi.x > 0u);
    let y0 = select(0, band, roi.y > 0u);
    let x1 = select(w, w - band, roi.x + roi.z < params.size.x);
    let y1 = select(h, h - band, roi.y + roi.w < params.size.y);
    var inside = true;
    for (var c = 0u; c < 4u; c++) {
        let x = round_away(bitcast<f32>(corners[8u * q + 2u * c]));
        let y = round_away(bitcast<f32>(corners[8u * q + 2u * c + 1u]));
        inside = inside && x >= x0 && x < x1 && y >= y0 && y < y1;
        out[9u * q + 1u + 2u * c] = bitcast<u32>(x + i32(roi.x));
        out[9u * q + 2u + 2u * c] = bitcast<u32>(y + i32(roi.y));
    }
    out[9u * q] = select(0u, 1u, inside);
}
