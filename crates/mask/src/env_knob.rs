//! The one place eidos-mask reads its environment tuning knobs
//! (`FASTEDGE_*`, `EIDOS_RUN_SUPPORT_*`, `EIDOS_ISOLATED_*`, ...).
//!
//! With `std` each knob is read exactly as before. Without `std` there is no
//! environment: every read reports the knob as unset, so each knob takes its
//! default value.

/// Whether knob `name` is set to a true value (`1`, `true` or `yes`, ASCII
/// case-insensitive), or `None` when it is unset. The value is read lossily,
/// so a non-UTF-8 value is set but not true.
pub(crate) fn truthy(name: &str) -> Option<bool> {
    #[cfg(feature = "std")]
    {
        std::env::var_os(name).map(|value| {
            let value = value.to_string_lossy();
            value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
        })
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = name;
        None
    }
}

/// Knob `name` parsed as a `T`, or `None` when it is unset, not UTF-8 or
/// does not parse.
pub(crate) fn parse<T: core::str::FromStr>(name: &str) -> Option<T> {
    #[cfg(feature = "std")]
    {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse::<T>().ok())
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = name;
        None
    }
}
