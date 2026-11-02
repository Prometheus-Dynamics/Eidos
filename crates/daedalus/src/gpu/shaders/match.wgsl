// Brute-force Hamming matching (eidos-features `BruteForceMatcher`, OpenCV
// `BFMatcher` with NORM_HAMMING): an invocation per query (or per train
// descriptor for the cross-check), distances counted over the rows' u32
// words, the first minimum on ties, and the k nearest kept in train order
// among equal distances.
//
// Slots (binding = slot + 1): 0 the query rows, 1 the train rows, 2 the
// nearest train per query (train, distance), 3 the nearest query per train
// descriptor, 4 the k nearest per query (train, distance; k a query, empty
// entries train 0xffffffff).

struct Params {
    // queries, trains, u32 words a row, k
    size: vec4<u32>,
}

const NONE: u32 = 0xffffffffu;
const MAX_K: u32 = 16u;

@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> query: array<u32>;
@group(0) @binding(2) var<storage, read> train: array<u32>;
@group(0) @binding(3) var<storage, read_write> nearest: array<vec2<u32>>;
@group(0) @binding(4) var<storage, read_write> reverse: array<u32>;
@group(0) @binding(5) var<storage, read_write> knn: array<vec2<u32>>;

fn hamming(q: u32, t: u32) -> u32 {
    let words = params.size.z;
    var d = 0u;
    for (var i = 0u; i < words; i++) {
        d += countOneBits(query[q * words + i] ^ train[t * words + i]);
    }
    return d;
}

@compute @workgroup_size(64)
fn match_nearest(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = id.x + id.y * groups.x * 64u;
    if (q >= params.size.x) {
        return;
    }
    var best = vec2<u32>(NONE, NONE);
    for (var t = 0u; t < params.size.y; t++) {
        let d = hamming(q, t);
        if (d < best.y) {
            best = vec2<u32>(t, d);
        }
    }
    nearest[q] = best;
}

@compute @workgroup_size(64)
fn match_reverse(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let t = id.x + id.y * groups.x * 64u;
    if (t >= params.size.y) {
        return;
    }
    var best = NONE;
    var best_distance = NONE;
    for (var q = 0u; q < params.size.x; q++) {
        let d = hamming(q, t);
        if (d < best_distance) {
            best = q;
            best_distance = d;
        }
    }
    reverse[t] = best;
}

@compute @workgroup_size(64)
fn match_knn(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) groups: vec3<u32>) {
    let q = id.x + id.y * groups.x * 64u;
    if (q >= params.size.x) {
        return;
    }
    let k = min(params.size.w, MAX_K);
    var kept: array<vec2<u32>, 16>;
    var found = 0u;
    for (var t = 0u; t < params.size.y; t++) {
        let d = hamming(q, t);
        // With k kept, only a strictly nearer one gets in.
        if (found == k && d >= kept[k - 1u].y) {
            continue;
        }
        // After every kept one that is not farther.
        var at = found;
        while (at > 0u && kept[at - 1u].y > d) {
            at--;
        }
        var i = min(found, k - 1u);
        while (i > at) {
            kept[i] = kept[i - 1u];
            i--;
        }
        kept[at] = vec2<u32>(t, d);
        found = min(found + 1u, k);
    }
    for (var i = 0u; i < k; i++) {
        knn[q * k + i] = select(vec2<u32>(NONE, NONE), kept[i], i < found);
    }
}
