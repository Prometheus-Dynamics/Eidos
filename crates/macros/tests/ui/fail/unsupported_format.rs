use eidos_macros::eidos_operation_metadata;

struct BadFormat;

eidos_operation_metadata!(
    BadFormat,
    name = "bad_format",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "none",
    formats = ["MJPG"],
);

fn main() {}
