use super::*;

/// How the edge of the frame is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ParamEnum)]
enum Edge {
    /// Repeat the edge pixel.
    Clamp,
    /// Mirror without the edge pixel.
    Reflect101,
    #[param(name = "wrap_around")]
    WrapAround,
}

#[derive(Clone, Copy, Debug, PartialEq, OpParams)]
#[params(default)]
struct Config {
    /// Window radius in pixels;
    /// the window is `2 * radius + 1` wide.
    #[param(default = 2, range(1, 31))]
    radius: u32,
    /// Gain.
    #[param(default = 1.5, range(0.0, 10.0))]
    gain: f32,
    /// Invert the output.
    #[param(default = false)]
    invert: bool,
    #[param(default = Edge::Reflect101)]
    edge: Edge,
    /// Not a parameter.
    #[param(skip = 7)]
    fixed: u8,
    #[param(default = -3, name = "offset")]
    bias: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, OpParams)]
struct Outer {
    /// Before.
    #[param(default = 1)]
    first: u8,
    #[param(flatten)]
    inner: Config,
    /// After.
    #[param(default = true)]
    last: bool,
}

#[test]
fn flattened_params_join_in_place() {
    let names: Vec<&str> = Outer::PARAMS.iter().map(|param| param.name).collect();
    assert_eq!(
        names,
        [
            "first", "radius", "gain", "invert", "edge", "offset", "last"
        ]
    );
    let outer = Outer::from_params(&[
        ParamValue::Int(9),
        ParamValue::Int(5),
        ParamValue::Float(2.0),
        ParamValue::Bool(true),
        ParamValue::Enum(0),
        ParamValue::Int(-1),
        ParamValue::Bool(false),
    ]);
    assert_eq!(outer.first, 9);
    assert_eq!(outer.inner.radius, 5);
    assert_eq!(outer.inner.edge, Edge::Clamp);
    assert_eq!(outer.inner.bias, -1);
    assert_eq!(outer.inner.fixed, 7);
    assert!(!outer.last);
    assert_eq!(Outer::from_defaults().inner, Config::default());
}

#[test]
fn derived_params_describe_the_config() {
    let params = Config::PARAMS;
    let names: Vec<&str> = params.iter().map(|param| param.name).collect();
    assert_eq!(names, ["radius", "gain", "invert", "edge", "offset"]);
    assert_eq!(
        params[0].summary,
        "Window radius in pixels; the window is `2 * radius + 1` wide."
    );
    assert_eq!(params[0].kind, ParamKind::Int { min: 1, max: 31 });
    assert_eq!(params[0].default, ParamValue::Int(2));
    assert_eq!(
        params[1].kind,
        ParamKind::Float {
            min: 0.0,
            max: 10.0
        }
    );
    assert_eq!(params[2].kind, ParamKind::Bool);
    assert_eq!(params[3].default, ParamValue::Enum(1));
    let ParamKind::Enum(variants) = params[3].kind else {
        panic!("edge is an enum parameter");
    };
    let variant_names: Vec<&str> = variants.iter().map(|variant| variant.name).collect();
    assert_eq!(variant_names, ["clamp", "reflect101", "wrap_around"]);
    assert_eq!(variants[0].summary, "Repeat the edge pixel.");
    assert_eq!(params[4].kind, <i16 as ParamField>::KIND);
    assert_eq!(params[4].default, ParamValue::Int(-3));
}

#[test]
fn derived_params_read_values_with_defaults_and_clamping() {
    assert_eq!(
        Config::default(),
        Config {
            radius: 2,
            gain: 1.5,
            invert: false,
            edge: Edge::Reflect101,
            fixed: 7,
            bias: -3,
        }
    );
    let config = Config::from_params(&[
        ParamValue::Int(99),
        ParamValue::Int(3),
        ParamValue::Bool(true),
        ParamValue::Enum(2),
        ParamValue::Float(4.0),
    ]);
    assert_eq!(config.radius, 31, "clamped into the range");
    assert_eq!(config.gain, 3.0, "integers fit float parameters");
    assert!(config.invert);
    assert_eq!(config.edge, Edge::WrapAround);
    assert_eq!(config.bias, 4);
    // Values that do not fit fall back to the default.
    let config = Config::from_params(&[ParamValue::Bool(true), ParamValue::Enum(0)]);
    assert_eq!(config.radius, 1, "a bool counts as 0 or 1, then clamped");
    assert_eq!(config.gain, 1.5);
    assert_eq!(Edge::WrapAround.param_index(), 2);
    assert_eq!(Edge::from_index(1), Some(Edge::Reflect101));
    assert_eq!(Edge::from_index(3), None);
}

#[test]
fn param_specs_coerce_values_and_find_variants() {
    let edge = &Config::PARAMS[3];
    assert_eq!(edge.variant("Reflect101"), Some(ParamValue::Enum(1)));
    assert_eq!(edge.variant("mirror"), None);
    assert_eq!(edge.coerce(ParamValue::Int(2)), Some(ParamValue::Enum(2)));
    assert_eq!(edge.coerce(ParamValue::Int(3)), None);
    assert_eq!(edge.coerce(ParamValue::Bool(true)), None);
    let gain = &Config::PARAMS[1];
    assert_eq!(
        gain.coerce(ParamValue::Float(f64::NAN)),
        None,
        "NaN is not a value"
    );
    assert_eq!(
        gain.coerce(ParamValue::Float(-1.0)),
        Some(ParamValue::Float(0.0))
    );
}

struct Echo;

impl CatalogOp for Echo {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let value = *inputs.get::<u32>(0)?;
        let scale = inputs.optional::<u32>(1)?.copied().unwrap_or(1);
        let (sum, text) = outputs.pair::<u64, alloc::string::String>()?;
        *sum = u64::from(value * scale);
        text.clear();
        text.push_str("done");
        Ok(())
    }
}

#[test]
fn op_inputs_and_outputs_hand_out_typed_values() {
    let mut op = Echo;
    let value = 6u32;
    let mut sum = 0u64;
    let mut text = alloc::string::String::new();
    let inputs = [Some(&value as &dyn Any), None];
    let mut outputs = [&mut sum as &mut dyn Any, &mut text as &mut dyn Any];
    op.apply(&OpInputs::new(&inputs), &mut OpOutputs::new(&mut outputs))
        .expect("echo");
    assert_eq!((sum, text.as_str()), (6, "done"));

    let wrong = 6u8;
    let inputs = [Some(&wrong as &dyn Any), None];
    let mut outputs = [&mut sum as &mut dyn Any, &mut text as &mut dyn Any];
    assert!(matches!(
        op.apply(&OpInputs::new(&inputs), &mut OpOutputs::new(&mut outputs)),
        Err(EidosError::InvalidOperationPort { .. })
    ));
    let inputs = [None, None];
    let mut outputs = [&mut sum as &mut dyn Any, &mut text as &mut dyn Any];
    assert!(
        op.apply(&OpInputs::new(&inputs), &mut OpOutputs::new(&mut outputs))
            .is_err(),
        "a required input is missing"
    );
}
