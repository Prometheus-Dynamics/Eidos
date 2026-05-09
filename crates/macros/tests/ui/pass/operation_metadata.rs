use eidos_macros::eidos_operation_metadata;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Config {
    threshold: u8,
}

struct ThresholdOp {
    config: Config,
}

eidos_operation_metadata!(
    ThresholdOp,
    name = "threshold",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "owned",
    formats = ["R8", "GREY", "BGR", "NV12"],
    owner = "eidos-mask",
    category = "threshold",
    optimizations = ["algorithmic", "format-native", "ROI/tiling"],
    constructor = "config",
    default_config = true,
    builder = true,
);

fn main() {
    let op = ThresholdOp::new(Config { threshold: 128 });
    let built = ThresholdOpBuilder::new()
        .config(Config { threshold: 64 })
        .build();
    assert_eq!(op.config.threshold, 128);
    assert_eq!(built.config.threshold, 64);
    assert_eq!(ThresholdOp::default().config.threshold, 0);
    assert!(ThresholdOp::supports_format("NV12"));
    assert_eq!(ThresholdOp::EIDOS_OPERATION_TRACE_LABEL, "threshold");
    assert_eq!(ThresholdOp::EIDOS_OPERATION_OWNER, "eidos-mask");
    assert!(ThresholdOp::metadata_docs_match());
}
