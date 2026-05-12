use crate::{AngleUnit, LengthUnit};

pub fn convert_length(value: f64, from: LengthUnit, to: LengthUnit) -> f64 {
    let meters = match from {
        LengthUnit::Meters => value,
        LengthUnit::Centimeters => value * 0.01,
        LengthUnit::Millimeters => value * 0.001,
    };
    match to {
        LengthUnit::Meters => meters,
        LengthUnit::Centimeters => meters * 100.0,
        LengthUnit::Millimeters => meters * 1000.0,
    }
}

pub fn convert_angle(value: f64, from: AngleUnit, to: AngleUnit) -> f64 {
    let radians = match from {
        AngleUnit::Radians => value,
        AngleUnit::Degrees => value.to_radians(),
    };
    match to {
        AngleUnit::Radians => radians,
        AngleUnit::Degrees => radians.to_degrees(),
    }
}
