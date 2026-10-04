//! The derives' expansion on the shapes op configs use; the parameter
//! semantics (ranges, coercion, defaults) are tested in `eidos-core`.

use eidos_core::catalog::{OpParams, ParamEnum, ParamKind, ParamValue};

/// Variants named the way op configs name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
enum Operation {
    /// Erode then dilate.
    Open,
    TopHat,
    Rec601,
    RGBToHsv,
    #[param(name = "custom")]
    Renamed,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
struct Fixed {
    #[param(skip = 4)]
    width: u32,
    #[param(skip = Operation::Open)]
    operation: Operation,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
#[params(default)]
struct Window {
    #[param(default = 3, range(1, 9))]
    radius: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
struct Pair {
    #[param(flatten)]
    first: Window,
    #[param(flatten)]
    fixed: Fixed,
    #[param(flatten)]
    second: Window,
    #[param(default = Operation::TopHat, name = "op")]
    operation: Operation,
}

#[test]
fn enum_variants_take_snake_case_names_and_doc_summaries() {
    let names: Vec<&str> = Operation::VARIANTS
        .iter()
        .map(|variant| variant.name)
        .collect();
    assert_eq!(names, ["open", "top_hat", "rec601", "rgb_to_hsv", "custom"]);
    assert_eq!(Operation::VARIANTS[0].summary, "Erode then dilate.");
    assert_eq!(Operation::VARIANTS[1].summary, "");
    assert_eq!(Operation::Renamed.param_index(), 4);
    assert_eq!(Operation::from_index(4), Some(Operation::Renamed));
}

#[test]
fn skipped_fields_are_not_parameters() {
    assert!(Fixed::PARAMS.is_empty());
    assert_eq!(
        Fixed::from_params(&[ParamValue::Int(9)]),
        Fixed {
            width: 4,
            operation: Operation::Open,
        }
    );
}

#[test]
fn flattened_structs_read_their_own_slice_of_values() {
    let names: Vec<&str> = Pair::PARAMS.iter().map(|param| param.name).collect();
    assert_eq!(names, ["radius", "radius", "op"]);
    assert_eq!(Pair::PARAMS[0].kind, ParamKind::Int { min: 1, max: 9 });
    let pair = Pair::from_params(&[ParamValue::Int(2), ParamValue::Int(20), ParamValue::Enum(3)]);
    assert_eq!(pair.first.radius, 2);
    assert_eq!(pair.second.radius, 9, "clamped into its range");
    assert_eq!(pair.fixed.width, 4);
    assert_eq!(pair.operation, Operation::RGBToHsv);
    assert_eq!(Pair::from_defaults().second, Window::default());
    assert_eq!(Pair::from_defaults().operation, Operation::TopHat);
}
