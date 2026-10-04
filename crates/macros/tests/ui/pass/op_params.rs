use eidos_core::catalog::{OpParams, ParamValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
enum Border {
    Clamp,
    Reflect101,
}

/// An op config: every field a parameter, skipped or flattened.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
#[params(default)]
struct BlurConfig {
    /// Kernel radius in pixels.
    #[param(default = 2, range(1, 31))]
    radius: u32,
    /// Strength.
    #[param(default = 0.5, range(0.0, 1.0))]
    amount: f32,
    #[param(default = Border::Reflect101)]
    border: Border,
    #[param(default = true, name = "normalize")]
    normalized: bool,
    #[param(skip = 0)]
    reserved: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
struct Outer {
    #[param(flatten)]
    blur: BlurConfig,
}

fn main() {
    assert_eq!(BlurConfig::PARAMS.len(), 4);
    assert_eq!(Outer::PARAMS.len(), 4);
    let config = BlurConfig::from_params(&[ParamValue::Int(5)]);
    assert_eq!(config.radius, 5);
    assert_eq!(config.border, Border::Reflect101);
    assert_eq!(BlurConfig::default().amount, 0.5);
    assert_eq!(Border::Clamp.param_index(), 0);
}
