use eidos_macros::eidos_operation_metadata;

struct BadOptimization;

eidos_operation_metadata!(
    BadOptimization,
    name = "bad_optimization",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "none",
    formats = ["R8"],
    owner = "eidos-mask",
    category = "threshold",
    optimizations = ["gpu"],
);

fn main() {}
