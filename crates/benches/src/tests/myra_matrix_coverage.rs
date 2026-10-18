use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn cross_cells(inputs: &[&'static str], outputs: &[&'static str]) -> Vec<MyraFormatCell> {
    inputs
        .iter()
        .flat_map(|&input| {
            outputs
                .iter()
                .map(move |&output| MyraFormatCell::new(input, output))
        })
        .collect()
}

fn same_format_cells(formats: &[&'static str]) -> Vec<MyraFormatCell> {
    formats
        .iter()
        .map(|&format| MyraFormatCell::new(format, format))
        .collect()
}

#[test]
fn myra_manifest_and_catalog_counts_are_machine_checked() {
    let inventory = myra_matrix_coverage_inventory();
    let variant_keys = MYRA_OPERATION_VARIANTS
        .iter()
        .map(|variant| (variant.category, variant.benchmark_operation))
        .collect::<BTreeSet<_>>();

    assert_eq!(MYRA_OPERATION_VARIANTS.len(), 130);
    assert_eq!(variant_keys.len(), MYRA_OPERATION_VARIANTS.len());
    assert_eq!(inventory.support_rows, 1_934);
    assert_eq!(inventory.benchmarkable_support_rows, 1_913);
    assert_eq!(inventory.internal_operations.len(), 210);
    assert_eq!(inventory.public_operations.len(), 207);
    assert_eq!(inventory.benchmark_eligible_operations.len(), 198);
    assert_eq!(inventory.benchmark_eligible_public_operations.len(), 195);
    assert_eq!(inventory.manifest_variants, 130);
    assert_eq!(inventory.represented_operations.len(), 81);
    assert_eq!(inventory.directly_represented_operations.len(), 81);
    assert_eq!(inventory.represented_public_operations.len(), 79);
    assert_eq!(inventory.represented_internal_operations.len(), 2);
    assert_eq!(inventory.eligible_missing_operations.len(), 116);
    assert_eq!(inventory.policy_excluded_public_operations.len(), 12);
    assert_eq!(inventory.unrepresented_public_operations.len(), 128);
    assert!(inventory.unknown_manifest_targets.is_empty());
    assert!(inventory.unknown_public_targets.is_empty());
    assert!(inventory.ineligible_manifest_targets.is_empty());
    assert!(inventory.public_targets_without_direct_binding.is_empty());
}

#[test]
fn myra_format_domains_are_the_eight_exact_runner_shapes() {
    assert_eq!(MyraFormatDomain::ALL.len(), 8);
    assert_eq!(
        MyraFormatDomain::LumaInputToLumaOutput.expected_format_cells(),
        cross_cells(MYRA_LUMA_INPUT_FORMATS, MYRA_LUMA_OUTPUT_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::LumaSameFormat.expected_format_cells(),
        same_format_cells(MYRA_LUMA_OUTPUT_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::LumaOutputToLumaOutput.expected_format_cells(),
        cross_cells(MYRA_LUMA_OUTPUT_FORMATS, MYRA_LUMA_OUTPUT_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::PackedSameFormat.expected_format_cells(),
        same_format_cells(MYRA_PACKED_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::DirectSameFormat.expected_format_cells(),
        same_format_cells(MYRA_DIRECT_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::LumaInputToR8.expected_format_cells(),
        cross_cells(MYRA_LUMA_INPUT_FORMATS, &["R8"])
    );
    assert_eq!(
        MyraFormatDomain::PackedToLumaOutput.expected_format_cells(),
        cross_cells(MYRA_PACKED_FORMATS, MYRA_LUMA_OUTPUT_FORMATS)
    );
    assert_eq!(
        MyraFormatDomain::PackedToPacked.expected_format_cells(),
        cross_cells(MYRA_PACKED_FORMATS, MYRA_PACKED_FORMATS)
    );

    assert_eq!(
        MyraFormatDomain::ALL.map(|domain| (domain.label(), domain.expected_cell_count())),
        [
            ("luma_input_to_luma_output", 20),
            ("luma_same_format", 2),
            ("luma_output_to_luma_output", 4),
            ("packed_same_format", 6),
            ("direct_same_format", 8),
            ("luma_input_to_r8", 10),
            ("packed_to_luma_output", 12),
            ("packed_to_packed", 36),
        ]
    );
}

#[test]
fn myra_manifest_expands_to_1482_unique_expected_cells() {
    let mut variants_by_domain = BTreeMap::<MyraFormatDomain, usize>::new();
    for variant in MYRA_OPERATION_VARIANTS {
        *variants_by_domain.entry(variant.format_domain).or_default() += 1;
    }
    assert_eq!(
        variants_by_domain,
        BTreeMap::from([
            (MyraFormatDomain::LumaInputToLumaOutput, 41),
            (MyraFormatDomain::LumaSameFormat, 26),
            (MyraFormatDomain::LumaOutputToLumaOutput, 22),
            (MyraFormatDomain::PackedSameFormat, 6),
            (MyraFormatDomain::DirectSameFormat, 25),
            (MyraFormatDomain::LumaInputToR8, 1),
            (MyraFormatDomain::PackedToLumaOutput, 2),
            (MyraFormatDomain::PackedToPacked, 7),
        ])
    );

    let derived_cell_count = MYRA_OPERATION_VARIANTS
        .iter()
        .map(MyraOperationVariant::expected_cell_count)
        .sum::<usize>();
    assert_eq!(derived_cell_count, MYRA_EXPECTED_MATRIX_CELL_COUNT);

    let cells = expected_myra_matrix_cells();
    let unique_cells = cells.iter().copied().collect::<BTreeSet<_>>();
    assert_eq!(cells.len(), 1_482);
    assert_eq!(unique_cells.len(), cells.len());

    let cells_by_variant = cells.iter().fold(
        BTreeMap::<(&str, &str), BTreeSet<MyraFormatCell>>::new(),
        |mut grouped, cell| {
            grouped
                .entry((cell.category, cell.benchmark_operation))
                .or_default()
                .insert(MyraFormatCell::new(cell.input_format, cell.output_format));
            grouped
        },
    );
    assert_eq!(cells_by_variant.len(), MYRA_OPERATION_VARIANTS.len());
    for variant in MYRA_OPERATION_VARIANTS {
        let actual = &cells_by_variant[&(variant.category, variant.benchmark_operation)];
        let expected = variant
            .expected_format_cells()
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        assert_eq!(actual, &expected, "format cells differ for {variant:?}");
    }

    let csv = expected_myra_matrix_cells_csv();
    assert_eq!(csv.lines().count(), 1_483);
    assert!(csv.starts_with(
        "category,benchmark_operation,input_format,output_format\nchannel_swap,channel_swap,RG24,RG24\n"
    ));
    assert!(csv.ends_with("sharpen,unsharp_mask,GREY,GREY\n"));
}

#[test]
fn myra_manifest_names_internal_aliases_and_family_representatives() {
    let inventory = myra_matrix_coverage_inventory();
    assert_eq!(
        inventory.represented_internal_operations,
        vec![
            OperationCoverageKey::new("filter", "prewitt_edges"),
            OperationCoverageKey::new("filter", "scharr_edges"),
        ]
    );

    let family_variants = inventory
        .family_representative_variants
        .iter()
        .map(|variant| (variant.category, variant.benchmark_operation))
        .collect::<BTreeSet<_>>();
    assert_eq!(
        family_variants,
        BTreeSet::from([
            ("geometry", "warp_affine_shear_nearest_replicate"),
            (
                "geometry",
                "warp_perspective_keystone_linear_fixed_replicate"
            ),
            ("geometry", "warp_perspective_keystone_linear_replicate"),
            ("geometry", "warp_perspective_keystone_nearest_replicate"),
            ("mask", "grayscale_morphology_dilate_3x3"),
            ("mask", "grayscale_morphology_erode_3x3"),
            ("mask", "grayscale_morphology_gradient_3x3"),
        ])
    );
}

#[test]
fn myra_manifest_locks_current_policy_exclusions() {
    let inventory = myra_matrix_coverage_inventory();
    assert_eq!(
        inventory.policy_excluded_public_operations,
        vec![
            OperationCoverageKey::new("contour", "analyze_contours"),
            OperationCoverageKey::new("contour", "convex_hull"),
            OperationCoverageKey::new("contour", "convexity_defects"),
            OperationCoverageKey::new("contour", "enclosing_circle"),
            OperationCoverageKey::new("contour", "extract_quads"),
            OperationCoverageKey::new("contour", "filter_contours"),
            OperationCoverageKey::new("contour", "measure_contours"),
            OperationCoverageKey::new("contour", "rank_contours"),
            OperationCoverageKey::new("contour", "select_largest_contour"),
            OperationCoverageKey::new("contour", "shape_matching"),
            OperationCoverageKey::new("contour", "simplify_contours"),
            OperationCoverageKey::new("frame", "luma_access"),
        ]
    );
}

#[test]
fn myra_coverage_markdown_keeps_support_and_opencv_coverage_separate() {
    let markdown = myra_matrix_coverage_markdown();
    assert!(markdown.contains("Support-benchmarkable format rows | 1913"));
    assert!(markdown.contains("Configured Myra variants | 130"));
    assert!(markdown.contains("Myra-represented public identities | 79"));
    assert!(markdown.contains("Eligible public identities missing Myra coverage | 116"));
    assert!(markdown.contains("| geometry | 24 | 10 | 14 | 0 | 14 |"));
    assert!(markdown.contains("`filter/prewitt_edges`"));
    assert!(markdown.contains("warp_perspective_keystone_nearest_replicate"));

    let csv = myra_operation_variants_csv();
    assert_eq!(csv.lines().count(), 131);
    assert!(csv.starts_with("category,benchmark_operation,public_crate,public_operation,support_crate,support_operation,binding,format_domain,expected_cells\n"));
    assert!(
        csv.contains("luma,prewitt_l1_div3,filter,edge_luma,filter,prewitt_edges,internal_alias")
    );
    assert!(csv.contains("geometry,warp_perspective_keystone_nearest_replicate,geometry,remap_general_nearest,geometry,remap_general_nearest,family_representative"));
    assert!(csv.contains(
        "pyramid,build_pyramid,filter,build_pyramid,filter,build_pyramid,direct,luma_input_to_r8,10"
    ));
}
