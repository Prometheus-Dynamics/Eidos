// `gpu.invert` and the M0 probes: the grey image inverted (255 - p), four
// pixels per u32 word, one word per invocation. `noop` does nothing (the
// dispatch latency probe).

struct Params {
    words: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<storage, read_write> dst: array<u32>;

@compute @workgroup_size(256)
fn invert(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let i = gid.x + gid.y * groups.x * 256u;
    if (i >= params.words) {
        return;
    }
    dst[i] = ~src[i];
}

@compute @workgroup_size(64)
fn noop(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x > params.words + 0x40000000u) {
        dst[0] = src[0];
    }
}
