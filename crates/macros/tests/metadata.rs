use eidos_macros::eidos_operation_metadata;

struct ThresholdLuma;

eidos_operation_metadata!(
    ThresholdLuma,
    name = "threshold_luma",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "owned",
    formats = ["R8", "GREY", "BGR3"],
    owner = "eidos-mask",
    category = "threshold",
    optimizations = ["algorithmic", "format-native"],
);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Config {
    level: u8,
}

struct ConfiguredOp {
    config: Config,
}

eidos_operation_metadata!(
    ConfiguredOp,
    name = "configured",
    lifecycle = "dst_required",
    output = "MaskFrame",
    scratch = "none",
    formats = ["R8"],
    owner = "eidos-mask",
    category = "threshold",
    optimizations = ["allocation-free"],
    constructor = "config",
    default_config = true,
    builder = true,
);

#[test]
fn metadata_macro_generates_auditable_constants() {
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_NAME, "threshold_luma");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_LIFECYCLE, "dst_required");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_OUTPUT, "MaskFrame");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_SCRATCH, "owned");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_OWNER, "eidos-mask");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_CATEGORY, "threshold");
    assert_eq!(ThresholdLuma::EIDOS_OPERATION_TRACE_LABEL, "threshold_luma");
    assert_eq!(
        ThresholdLuma::EIDOS_OPERATION_OPTIMIZATIONS,
        &["algorithmic", "format-native"]
    );
    assert_eq!(
        ThresholdLuma::EIDOS_METHOD_FORMAT_SUPPORT,
        ThresholdLuma::EIDOS_OPERATION_FORMATS
    );
    assert!(ThresholdLuma::supports_format("BGR3"));
    assert!(!ThresholdLuma::supports_format("MJPG"));
}

#[test]
fn metadata_macro_generates_obvious_config_constructor_when_requested() {
    let op = ConfiguredOp::new(Config { level: 7 });

    assert_eq!(op.config, Config { level: 7 });
    assert_eq!(ConfiguredOp::EIDOS_OPERATION_NAME, "configured");
    assert_eq!(ConfiguredOp::default().config, Config { level: 0 });
    assert_eq!(
        ConfiguredOpBuilder::new()
            .config(Config { level: 11 })
            .build()
            .config,
        Config { level: 11 }
    );
    assert_eq!(
        ConfiguredOpBuilder::default().build().config,
        Config::default()
    );
}

#[test]
fn metadata_macro_generates_inventory_docs_and_consistency_check() {
    let inventory = ThresholdLuma::operation_inventory_markdown();
    let formats = ThresholdLuma::format_support_markdown();

    assert!(inventory.contains("eidos-mask"));
    assert!(inventory.contains("threshold_luma"));
    assert!(formats.contains("| R8 | yes |"));
    assert!(ThresholdLuma::metadata_docs_match());
}
