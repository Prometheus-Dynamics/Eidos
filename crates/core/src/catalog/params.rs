//! Operation parameters: the schema of an op's config, and its values.
//!
//! An op's config struct derives [`OpParams`] (`#[derive(eidos_core::OpParams)]`),
//! and each config enum derives [`ParamEnum`]. The derives read the fields'
//! doc comments and `#[param(...)]` attributes, so the config struct is the one
//! place a parameter's name, type, default, range and description live:
//!
//! ```ignore
//! #[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
//! pub struct BlurConfig {
//!     /// Kernel radius in pixels; the kernel is `2 * radius + 1` wide.
//!     #[param(default = 2, range(1, 31))]
//!     pub radius: u32,
//!     /// Pixels outside the frame.
//!     #[param(default = BorderMode::Reflect101)]
//!     pub border: BorderMode,
//! }
//! ```
//!
//! Field attributes: `default = <expr>` (required unless `skip`), `range(min,
//! max)` for numbers (values are clamped into it), `name = "..."` to rename the
//! parameter, `label = "..."` for an editor's name (default: the name, first
//! letter capitalised, `_` as spaces), `unit = "..."` for its unit (`px`,
//! `deg`, `s`, `m`; default none), `skip = <expr>` for a field that is not a parameter (it gets
//! that value), and `flatten` for a field whose type is itself an
//! [`OpParams`] config (its parameters join this one's, in place). On an
//! enum, `#[param(name = "...")]` renames a variant; the default name is the
//! variant's snake-case name. `#[params(default)]` on the struct also
//! implements `Default` from the parameter defaults.

#[allow(unused_imports)]
use crate::prelude::*;

/// A parameter value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    /// The index of an enum variant in its [`ParamKind::Enum`] list.
    Enum(u16),
}

/// The type of a parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ParamKind {
    Bool,
    /// An integer in `min..=max`.
    Int {
        min: i64,
        max: i64,
    },
    /// A number in `min..=max`.
    Float {
        min: f64,
        max: f64,
    },
    /// One of these variants.
    Enum(&'static [ParamVariant]),
}

/// One variant of an enum parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamVariant {
    /// Stable snake-case name (`reflect101`).
    pub name: &'static str,
    pub summary: &'static str,
}

/// One parameter of an operation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParamSpec {
    /// Stable snake-case name, the config field's name.
    pub name: &'static str,
    /// The field's doc comment.
    pub summary: &'static str,
    /// A short name for an editor: `#[param(label = "...")]`, else the name
    /// with its first letter capitalised and `_` as spaces (`max_points` is
    /// "Max points").
    pub label: &'static str,
    /// The value's unit (`#[param(unit = "px")]`), empty for none.
    pub unit: &'static str,
    pub kind: ParamKind,
    pub default: ParamValue,
}

impl ParamSpec {
    /// `value` converted to this parameter's kind and clamped into its range;
    /// `None` when it cannot be (a bool for an enum, an unknown variant).
    pub fn coerce(&self, value: ParamValue) -> Option<ParamValue> {
        match (self.kind, value) {
            (ParamKind::Bool, ParamValue::Bool(value)) => Some(ParamValue::Bool(value)),
            (ParamKind::Bool, ParamValue::Int(value)) => Some(ParamValue::Bool(value != 0)),
            (ParamKind::Int { min, max }, ParamValue::Int(value)) => {
                Some(ParamValue::Int(value.clamp(min, max)))
            }
            (ParamKind::Int { min, max }, ParamValue::Float(value)) if value.fract() == 0.0 => {
                Some(ParamValue::Int((value as i64).clamp(min, max)))
            }
            (ParamKind::Int { min, max }, ParamValue::Bool(value)) => {
                Some(ParamValue::Int(i64::from(value).clamp(min, max)))
            }
            (ParamKind::Float { min, max }, ParamValue::Float(value)) if !value.is_nan() => {
                Some(ParamValue::Float(value.clamp(min, max)))
            }
            (ParamKind::Float { min, max }, ParamValue::Int(value)) => {
                Some(ParamValue::Float((value as f64).clamp(min, max)))
            }
            (ParamKind::Enum(variants), ParamValue::Enum(index))
                if usize::from(index) < variants.len() =>
            {
                Some(ParamValue::Enum(index))
            }
            (ParamKind::Enum(variants), ParamValue::Int(index))
                if usize::try_from(index).is_ok_and(|index| index < variants.len()) =>
            {
                Some(ParamValue::Enum(index as u16))
            }
            _ => None,
        }
    }

    /// The variant of an enum parameter named `name` (ASCII
    /// case-insensitive), as a value.
    pub fn variant(&self, name: &str) -> Option<ParamValue> {
        match self.kind {
            ParamKind::Enum(variants) => variants
                .iter()
                .position(|variant| variant.name.eq_ignore_ascii_case(name.trim()))
                .map(|index| ParamValue::Enum(index as u16)),
            _ => None,
        }
    }
}

/// An operation's parameter set, read from [`ParamValue`]s.
///
/// Derive it (`#[derive(eidos_core::OpParams)]`); see the module docs.
pub trait OpParams: Sized {
    /// The parameters, in field order.
    const PARAMS: &'static [ParamSpec];

    /// The config from `values`, parallel to [`Self::PARAMS`]: a missing or
    /// unfitting value is the parameter's default, and numbers are clamped
    /// into their range.
    fn from_params(values: &[ParamValue]) -> Self;

    /// The config with every parameter at its default.
    fn from_defaults() -> Self {
        Self::from_params(&[])
    }
}

/// Operations without parameters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoParams;

impl OpParams for NoParams {
    const PARAMS: &'static [ParamSpec] = &[];

    fn from_params(_values: &[ParamValue]) -> Self {
        Self
    }
}

/// A config enum whose unit variants are parameter values.
///
/// Derive it (`#[derive(eidos_core::ParamEnum)]`); the derive also adds an
/// inherent `const fn param_index(self) -> u16`.
pub trait ParamEnum: Sized + Copy {
    const VARIANTS: &'static [ParamVariant];

    fn from_index(index: u16) -> Option<Self>;
}

/// A field type a parameter can have.
pub trait ParamField: Sized + Copy {
    /// The kind of a parameter of this type without a `range`.
    const KIND: ParamKind;

    /// `value` as this type; `value` was already coerced to the parameter's
    /// kind.
    fn from_param(value: ParamValue) -> Option<Self>;
}

impl ParamField for bool {
    const KIND: ParamKind = ParamKind::Bool;

    fn from_param(value: ParamValue) -> Option<Self> {
        match value {
            ParamValue::Bool(value) => Some(value),
            _ => None,
        }
    }
}

macro_rules! int_param_field {
    ($($ty:ty),* $(,)?) => {$(
        impl ParamField for $ty {
            const KIND: ParamKind = ParamKind::Int {
                min: <$ty>::MIN as i64,
                max: if (<$ty>::MAX as u128) > (i64::MAX as u128) {
                    i64::MAX
                } else {
                    <$ty>::MAX as i64
                },
            };

            fn from_param(value: ParamValue) -> Option<Self> {
                match value {
                    ParamValue::Int(value) => <$ty>::try_from(value).ok(),
                    _ => None,
                }
            }
        }
    )*};
}

int_param_field!(u8, u16, u32, u64, usize, i8, i16, i32, i64);

impl ParamField for f32 {
    const KIND: ParamKind = ParamKind::Float {
        min: f32::MIN as f64,
        max: f32::MAX as f64,
    };

    fn from_param(value: ParamValue) -> Option<Self> {
        match value {
            ParamValue::Float(value) => Some(value as f32),
            _ => None,
        }
    }
}

impl ParamField for f64 {
    const KIND: ParamKind = ParamKind::Float {
        min: f64::MIN,
        max: f64::MAX,
    };

    fn from_param(value: ParamValue) -> Option<Self> {
        match value {
            ParamValue::Float(value) => Some(value),
            _ => None,
        }
    }
}

/// The filler of the derive's parameter array before each slot is written.
#[doc(hidden)]
pub const PLACEHOLDER: ParamSpec = ParamSpec {
    name: "",
    summary: "",
    label: "",
    unit: "",
    kind: ParamKind::Bool,
    default: ParamValue::Bool(false),
};

/// Field `index` of a derived [`OpParams`] config: the value at `index` (or
/// the default), coerced to `spec`'s kind and range.
#[doc(hidden)]
pub fn param_field<T: ParamField>(values: &[ParamValue], index: usize, spec: &ParamSpec) -> T {
    values
        .get(index)
        .and_then(|value| spec.coerce(*value))
        .and_then(T::from_param)
        .or_else(|| spec.coerce(spec.default).and_then(T::from_param))
        .unwrap_or_else(|| panic!("parameter `{}` has an invalid default", spec.name))
}

/// [`ParamField`] for a [`ParamEnum`] (used by the derive).
#[doc(hidden)]
pub fn enum_from_param<T: ParamEnum>(value: ParamValue) -> Option<T> {
    match value {
        ParamValue::Enum(index) => T::from_index(index),
        _ => None,
    }
}
