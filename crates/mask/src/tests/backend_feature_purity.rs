#[test]
fn explicit_mask_arch_backends_require_their_cargo_feature() {
    const SOURCES: [(&str, &str); 2] = [
        (
            "byte_mask_pixel_count.rs",
            include_str!("../byte_mask_pixel_count.rs"),
        ),
        (
            "row_threshold_runs.rs",
            include_str!("../row_threshold_runs.rs"),
        ),
    ];
    const ARCH_ONLY_GATES: [&str; 8] = [
        "#[cfg(target_arch = \"aarch64\")]",
        "#[cfg(not(target_arch = \"aarch64\"))]",
        "#[cfg_attr(target_arch = \"aarch64\",",
        "#[cfg_attr(not(target_arch = \"aarch64\"),",
        "#[cfg(target_arch = \"x86\")]",
        "#[cfg(target_arch = \"x86_64\")]",
        "#[cfg(not(target_arch = \"x86\"))]",
        "#[cfg(not(target_arch = \"x86_64\"))]",
    ];

    for (name, source) in SOURCES {
        for gate in ARCH_ONLY_GATES {
            assert!(
                !source.contains(gate),
                "{name} has an explicit architecture backend without a Cargo feature gate: {gate}"
            );
        }
    }
}
