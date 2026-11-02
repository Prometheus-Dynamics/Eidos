// A GPU bitset for the GPU traversals (scratch.bitset on the GPU: the
// label and visit maps of eidos_scratch's bitset frames). Rows of u32
// words, bit x of row y bit x % 32 of word y * stride + x / 32; sets by
// atomicOr, so any invocation may set any bit; the row scans (any, all,
// first set) are workgroup reductions, every lane of the workgroup
// calling them with the same row.
//
// The including shader declares `bits: array<atomic<u32>>` and
// `bitset_shape() -> vec3<u32>` (width, height, words per row).

const BITSET_NONE: u32 = 0xffffffffu;

var<workgroup> bitset_any: atomic<u32>;
var<workgroup> bitset_all: atomic<u32>;
var<workgroup> bitset_first: atomic<u32>;

fn bitset_set(x: u32, y: u32) {
    let shape = bitset_shape();
    atomicOr(&bits[y * shape.z + (x >> 5u)], 1u << (x & 31u));
}

fn bitset_get(x: u32, y: u32) -> bool {
    let shape = bitset_shape();
    return ((atomicLoad(&bits[y * shape.z + (x >> 5u)]) >> (x & 31u)) & 1u) == 1u;
}

// Sets bits `start..=end` of row `y` (one invocation).
fn bitset_set_range(y: u32, start: u32, end: u32) {
    let shape = bitset_shape();
    for (var w = start >> 5u; w <= end >> 5u; w = w + 1u) {
        let lo = max(start, w * 32u) - w * 32u;
        let hi = min(end, w * 32u + 31u) - w * 32u;
        let span = hi - lo + 1u;
        var mask = 0xffffffffu;
        if (span < 32u) {
            mask = ((1u << span) - 1u) << lo;
        }
        atomicOr(&bits[y * shape.z + w], mask);
    }
}

// Word `w` of row `y` with the bits past the width cleared.
fn bitset_word(y: u32, w: u32) -> u32 {
    let shape = bitset_shape();
    var v = atomicLoad(&bits[y * shape.z + w]);
    let tail = shape.x - w * 32u;
    if (tail < 32u) {
        v = v & ((1u << tail) - 1u);
    }
    return v;
}

// Whether row `y` has a set bit, all bits set, and its first set bit (or
// BITSET_NONE): every lane of a workgroup of `lanes` calls it.
fn bitset_row_scan(y: u32, lid: u32, lanes: u32) -> vec3<u32> {
    let shape = bitset_shape();
    if (lid == 0u) {
        atomicStore(&bitset_any, 0u);
        atomicStore(&bitset_all, 1u);
        atomicStore(&bitset_first, BITSET_NONE);
    }
    workgroupBarrier();
    for (var w = lid; w < shape.z; w = w + lanes) {
        let v = bitset_word(y, w);
        var full = 0xffffffffu;
        let tail = shape.x - w * 32u;
        if (tail < 32u) {
            full = (1u << tail) - 1u;
        }
        if (v != 0u) {
            atomicStore(&bitset_any, 1u);
            atomicMin(&bitset_first, w * 32u + firstTrailingBit(v));
        }
        if (v != full) {
            atomicStore(&bitset_all, 0u);
        }
    }
    workgroupBarrier();
    let out = vec3<u32>(atomicLoad(&bitset_any), atomicLoad(&bitset_all), atomicLoad(&bitset_first));
    workgroupBarrier();
    return out;
}
