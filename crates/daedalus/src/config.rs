//! Node parameters as Daedalus config ports.
//!
//! Every node's parameters are one plain struct (`Copy`, with a `Default`)
//! declared with [`node_config!`]. Each field becomes a config input port of
//! the node with a typed schema, a default (`const_value`) and, for numbers,
//! a `min`/`max` range in the node metadata (`inputs.<port>.min` and
//! `.max`), so an editor can show and edit it. Out-of-range values are
//! clamped and logged by Daedalus's config sanitizing.
//!
//! Reading a config is allocation-free: ports hold `Value` constants (or
//! typed values from an edge), and enum ports compare names in place. That
//! is why this crate implements [`NodeConfig`] itself instead of deriving it:
//! the derive reads enums through Daedalus's const coercers, which box every
//! value and which `Engine::compile_registry` does not wire to the executor.

use std::borrow::Cow;
use std::collections::BTreeMap;

use daedalus::data::model::{EnumVariant, TypeExpr, Value, ValueType};
use daedalus::registry::capability::PortDecl;
use daedalus::runtime::NodeIo;
use daedalus::runtime::config::{ConfigChange, ConfigPolicy};

/// A field type of a [`node_config!`] struct.
pub trait ConfigValue: Copy + PartialEq + Send + Sync + 'static {
    /// The port schema.
    fn type_expr() -> TypeExpr;
    /// The value as a graph constant.
    fn to_value(self) -> Value;
    /// Reads a graph constant without allocating; `None` when it does not
    /// fit the type.
    fn from_value(value: &Value) -> Option<Self>;
}

impl ConfigValue for bool {
    fn type_expr() -> TypeExpr {
        TypeExpr::Scalar(ValueType::Bool)
    }

    fn to_value(self) -> Value {
        Value::Bool(self)
    }

    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Bool(value) => Some(*value),
            Value::Int(value) => Some(*value != 0),
            _ => None,
        }
    }
}

macro_rules! int_config_value {
    ($($ty:ty),* $(,)?) => {$(
        impl ConfigValue for $ty {
            fn type_expr() -> TypeExpr {
                TypeExpr::Scalar(ValueType::Int)
            }

            fn to_value(self) -> Value {
                Value::Int(self as i64)
            }

            fn from_value(value: &Value) -> Option<Self> {
                match value {
                    Value::Int(value) => <$ty>::try_from(*value).ok(),
                    Value::Float(value) if value.fract() == 0.0 => {
                        <$ty>::try_from(*value as i64).ok()
                    }
                    Value::Bool(value) => Some(<$ty>::from(*value)),
                    _ => None,
                }
            }
        }
    )*};
}

int_config_value!(u8, u16, u32, usize, i16, i32);

impl ConfigValue for f32 {
    fn type_expr() -> TypeExpr {
        TypeExpr::Scalar(ValueType::Float)
    }

    fn to_value(self) -> Value {
        Value::Float(f64::from(self))
    }

    fn from_value(value: &Value) -> Option<Self> {
        f64::from_value(value).map(|value| value as f32)
    }
}

impl ConfigValue for f64 {
    fn type_expr() -> TypeExpr {
        TypeExpr::Scalar(ValueType::Float)
    }

    fn to_value(self) -> Value {
        Value::Float(self)
    }

    fn from_value(value: &Value) -> Option<Self> {
        match value {
            Value::Float(value) => Some(*value),
            Value::Int(value) => Some(*value as f64),
            _ => None,
        }
    }
}

/// Reads config port `port` of a node: a typed value on an edge or a
/// constant. `None` when the port is unset or holds something else.
pub fn read_port<T: ConfigValue>(io: &NodeIo, port: &str) -> Option<T> {
    let payload = io.get_payload(port)?;
    if let Some(value) = payload.get_ref::<T>() {
        return Some(*value);
    }
    T::from_value(payload.get_ref::<Value>()?)
}

/// The config port `name` of type `T` with default `default`.
pub fn port_decl<T: ConfigValue>(name: &str, default: T) -> PortDecl {
    let ty = T::type_expr();
    let key = daedalus::runtime::transport::typeexpr_transport_key(&ty);
    PortDecl::new(name, key)
        .schema(ty)
        .const_value(default.to_value())
}

/// Clamps `value` into `min..=max`, recording the change.
pub fn clamp_field<T: ConfigValue + PartialOrd>(
    port: &'static str,
    value: &mut T,
    min: T,
    max: T,
    changes: &mut Vec<ConfigChange>,
) {
    let previous = *value;
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
    if *value != previous {
        changes.push(ConfigChange {
            port,
            previous: previous.to_value(),
            next: value.to_value(),
            policy: ConfigPolicy::Clamp,
        });
    }
}

/// Adds the description and range of port `name` to node metadata.
pub fn port_metadata(
    meta: &mut BTreeMap<String, Value>,
    name: &str,
    description: &str,
    range: Option<(Value, Value)>,
) {
    let description = description.trim();
    if !description.is_empty() {
        meta.insert(
            format!("inputs.{name}.description"),
            Value::String(Cow::Owned(description.to_owned())),
        );
    }
    if let Some((min, max)) = range {
        meta.insert(format!("inputs.{name}.min"), min);
        meta.insert(format!("inputs.{name}.max"), max);
    }
}

/// Declares a node parameter struct and its [`NodeConfig`] implementation.
///
/// ```ignore
/// node_config! {
///     /// Adaptive-mean mask parameters.
///     pub struct MaskConfig {
///         /// Window radius in pixels.
///         radius: usize = 3, range(1, 31);
///         /// Invert the mask.
///         invert: bool = true;
///     }
/// }
/// ```
///
/// Each field is a config port named after it, with the given default and,
/// when given, a clamped range. The field docs become port descriptions.
///
/// [`NodeConfig`]: daedalus::runtime::config::NodeConfig
macro_rules! node_config {
    (
        $(#[doc = $doc:literal])*
        pub struct $name:ident {
            $(
                $(#[doc = $field_doc:literal])*
                $field:ident : $ty:ty = $default:expr $(, range($min:expr, $max:expr))? ;
            )*
        }
    ) => {
        $(#[doc = $doc])*
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name {
            $(
                $(#[doc = $field_doc])*
                pub $field: $ty,
            )*
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $default,)* }
            }
        }

        impl $name {
            /// Names of the config ports, in declaration order.
            pub const PORTS: &'static [&'static str] = &[$(stringify!($field)),*];
        }

        impl $crate::__private::NodeConfig for $name {
            fn ports(
                _types: &$crate::__private::TypeRegistry,
            ) -> Vec<$crate::__private::PortDecl> {
                #[allow(unused_variables)]
                let defaults = <Self as Default>::default();
                vec![$($crate::__private::port_decl::<$ty>(stringify!($field), defaults.$field)),*]
            }

            fn port_names() -> &'static [&'static str] {
                Self::PORTS
            }

            fn metadata() -> ::std::collections::BTreeMap<String, $crate::__private::Value> {
                #[allow(unused_mut)]
                let mut meta = ::std::collections::BTreeMap::new();
                $(
                    let range: Option<($crate::__private::Value, $crate::__private::Value)> =
                        None $(.or(Some((
                            <$ty as $crate::config::ConfigValue>::to_value($min),
                            <$ty as $crate::config::ConfigValue>::to_value($max),
                        ))))?;
                    $crate::__private::port_metadata(
                        &mut meta,
                        stringify!($field),
                        concat!($($field_doc, " "),*),
                        range,
                    );
                )*
                meta
            }

            fn from_io(
                io: &$crate::__private::NodeIo,
            ) -> Result<Self, $crate::__private::NodeError> {
                #[allow(unused_variables)]
                let defaults = <Self as Default>::default();
                let _ = io;
                Ok(Self {
                    $(
                        $field: $crate::__private::read_port::<$ty>(io, stringify!($field))
                            .unwrap_or(defaults.$field),
                    )*
                })
            }

            fn sanitize(
                self,
            ) -> Result<
                $crate::__private::Sanitized<Self>,
                $crate::__private::ConfigError,
            > {
                #[allow(unused_mut)]
                let mut value = self;
                #[allow(unused_mut)]
                let mut changes = Vec::new();
                $($(
                    $crate::__private::clamp_field(
                        stringify!($field),
                        &mut value.$field,
                        $min,
                        $max,
                        &mut changes,
                    );
                )?)*
                Ok($crate::__private::Sanitized { value, changes })
            }

            fn validate(&self) -> Result<(), $crate::__private::ConfigError> {
                Ok(())
            }
        }
    };
}

/// Declares a config enum: a `Copy` enum whose variants have stable,
/// snake-case names, usable as a [`node_config!`] field. Graph constants
/// may give a variant by name (`"aruco_4x4_50"`), as a `Value::Enum`, or by
/// index.
macro_rules! config_enum {
    (
        $(#[doc = $doc:literal])*
        pub enum $name:ident: $key:literal {
            $(
                $(#[doc = $variant_doc:literal])*
                $variant:ident = $label:literal,
            )*
        }
    ) => {
        $(#[doc = $doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $(
                $(#[doc = $variant_doc])*
                $variant,
            )*
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),*];

            /// The variant's stable name.
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $label,)*
                }
            }

            /// The variant named `name` (ASCII case-insensitive).
            pub fn from_name(name: &str) -> Option<Self> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|variant| variant.name().eq_ignore_ascii_case(name))
            }
        }

        impl $crate::__private::DaedalusTypeExpr for $name {
            const TYPE_KEY: &'static str = $key;

            fn type_expr() -> $crate::__private::TypeExpr {
                $crate::__private::enum_type_expr(&[$($label),*])
            }
        }

        impl $crate::config::ConfigValue for $name {
            fn type_expr() -> $crate::__private::TypeExpr {
                <Self as $crate::__private::DaedalusTypeExpr>::type_expr()
            }

            fn to_value(self) -> $crate::__private::Value {
                $crate::__private::Value::String(::std::borrow::Cow::Borrowed(self.name()))
            }

            fn from_value(value: &$crate::__private::Value) -> Option<Self> {
                match value {
                    $crate::__private::Value::String(name) => Self::from_name(name),
                    $crate::__private::Value::Enum(value) => Self::from_name(&value.name),
                    $crate::__private::Value::Int(index) => usize::try_from(*index)
                        .ok()
                        .and_then(|index| Self::ALL.get(index).copied()),
                    _ => None,
                }
            }
        }
    };
}

/// `TypeExpr::Enum` of unit variants named `names`.
pub fn enum_type_expr(names: &[&str]) -> TypeExpr {
    TypeExpr::Enum(
        names
            .iter()
            .map(|name| EnumVariant {
                name: (*name).to_owned(),
                ty: None,
            })
            .collect(),
    )
}

pub(crate) use {config_enum, node_config};
