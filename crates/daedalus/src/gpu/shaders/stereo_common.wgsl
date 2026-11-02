// What the rectified stereo matchers share (prepended to stereo_bm.wgsl and
// stereo_sgbm.wgsl, which declare `params` with `size` = width, height,
// .. and `speckle` = new value, largest region (u32 bits), largest step,
// 0): the disparity map and OpenCV's `filterSpeckles` on it.
//
// The speckle filter's regions are the 4-connected components of values
// other than the new value whose neighbours differ by at most the step: a
// union-find (each region rooted at its lowest pixel), the sizes by atomic
// counts, and the regions no larger than the limit set to the new value.
// The CPU's flood fill finds the same components (its step test is
// symmetric).
//
// Slots (binding = slot + 1): 0 the disparities (one i32 a pixel), 1 the
// labels, 2 the region sizes.

const NONE: u32 = 0xffffffffu;

@group(0) @binding(1) var<storage, read_write> disp: array<i32>;
@group(0) @binding(2) var<storage, read_write> labels: array<atomic<u32>>;
@group(0) @binding(3) var<storage, read_write> counts: array<atomic<u32>>;

fn pixel_of(id: vec3<u32>, groups: vec3<u32>) -> u32 {
    return id.x + id.y * groups.x * 64u;
}

fn pixel_count() -> u32 {
    return params.size.x * params.size.y;
}

@compute @workgroup_size(64)
fn speckle_init(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    atomicStore(&counts[p], 0u);
    if (disp[p] == params.speckle.x) {
        atomicStore(&labels[p], NONE);
    } else {
        atomicStore(&labels[p], p);
    }
}

fn find(x: u32) -> u32 {
    var r = x;
    loop {
        let parent = atomicLoad(&labels[r]);
        if (parent == r) {
            break;
        }
        r = parent;
    }
    return r;
}

// Links the regions of `a0` and `b0`, the higher root under the lower.
fn unite(a0: u32, b0: u32) {
    var a = a0;
    var b = b0;
    loop {
        a = find(a);
        b = find(b);
        if (a == b) {
            return;
        }
        if (a < b) {
            let t = a;
            a = b;
            b = t;
        }
        let old = atomicMin(&labels[a], b);
        if (old == a) {
            return;
        }
        a = old;
    }
}

fn joins(a: u32, b: u32) -> bool {
    return atomicLoad(&labels[b]) != NONE && abs(disp[a] - disp[b]) <= params.speckle.z;
}

@compute @workgroup_size(64)
fn speckle_merge(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    let w = params.size.x;
    if (p >= pixel_count() || atomicLoad(&labels[p]) == NONE) {
        return;
    }
    if (p % w > 0u && joins(p, p - 1u)) {
        unite(p, p - 1u);
    }
    if (p >= w && joins(p, p - w)) {
        unite(p, p - w);
    }
}

@compute @workgroup_size(64)
fn speckle_count(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count() || atomicLoad(&labels[p]) == NONE) {
        return;
    }
    let root = find(p);
    atomicStore(&labels[p], root);
    atomicAdd(&counts[root], 1u);
}

@compute @workgroup_size(64)
fn speckle_apply(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let p = pixel_of(id, groups);
    if (p >= pixel_count()) {
        return;
    }
    let label = atomicLoad(&labels[p]);
    if (label != NONE && atomicLoad(&counts[label]) <= bitcast<u32>(params.speckle.y)) {
        disp[p] = params.speckle.x;
    }
}
