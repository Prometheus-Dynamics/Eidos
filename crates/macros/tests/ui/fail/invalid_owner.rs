use eidos_macros::eidos_operation_metadata;

struct BadOwner;

eidos_operation_metadata!(
    BadOwner,
    name = "bad_owner",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "none",
    formats = ["R8"],
    owner = "helios-lib-cv",
    category = "threshold",
);

fn main() {}
