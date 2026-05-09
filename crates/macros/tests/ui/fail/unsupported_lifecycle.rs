use eidos_macros::eidos_operation_metadata;

struct BadLifecycle;

eidos_operation_metadata!(
    BadLifecycle,
    name = "bad_lifecycle",
    lifecycle = "execute",
    output = "MaskFrame",
    scratch = "none",
    formats = ["R8"],
);

fn main() {}
