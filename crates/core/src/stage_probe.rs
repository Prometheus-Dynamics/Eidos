//! Stage boundaries for a bench-side probe (the `stage-probe` feature).
//!
//! The pipelines mark where their stages begin and end with [`enter`] and
//! [`leave`], or with a [`StageScope`] guard. Without the `stage-probe`
//! feature these are empty `#[inline(always)]` functions and a zero-sized
//! guard without `Drop`, so they compile to nothing and change nothing.
//!
//! With the feature, a bench installs one [`StageProbe`] function per
//! process ([`install`]) and is called at every boundary: it reads hardware
//! counters, allocation counters or the clock there (see
//! `eidos-benches`'s `stage-metrics` feature and `docs/stage-metrics.md`).
//! Library crates never install a probe and never read what a probe
//! measures; the boundaries are the only thing they carry. Cargo's feature
//! unification turns the probe on in every crate of a build at once: the
//! crates call this module unconditionally and only this crate has the
//! feature.
//!
//! Stage names are `&'static str`, `<area>.<stage>` (`tag.mask`,
//! `map.pose solve`, `sweep.planes`). Scopes nest: a probe sees the enters
//! and leaves in call order and keeps its own stack.

/// Which edge of a stage a [`StageProbe`] call marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageEdge {
    /// The stage begins.
    Enter,
    /// The stage ends.
    Leave,
}

/// A probe called at every stage boundary of the build (`stage-probe`).
pub type StageProbe = fn(StageEdge, &'static str);

#[cfg(feature = "stage-probe")]
static PROBE: std::sync::OnceLock<StageProbe> = std::sync::OnceLock::new();

/// Installs the process's stage probe. Returns `false` when one is already
/// installed (the first one stays). Only with the `stage-probe` feature.
#[cfg(feature = "stage-probe")]
pub fn install(probe: StageProbe) -> bool {
    PROBE.set(probe).is_ok()
}

/// Marks the start of stage `name`.
#[inline(always)]
pub fn enter(name: &'static str) {
    #[cfg(feature = "stage-probe")]
    if let Some(probe) = PROBE.get() {
        probe(StageEdge::Enter, name);
    }
    #[cfg(not(feature = "stage-probe"))]
    let _ = name;
}

/// Marks the end of stage `name`.
#[inline(always)]
pub fn leave(name: &'static str) {
    #[cfg(feature = "stage-probe")]
    if let Some(probe) = PROBE.get() {
        probe(StageEdge::Leave, name);
    }
    #[cfg(not(feature = "stage-probe"))]
    let _ = name;
}

/// A stage from [`StageScope::enter`] to the guard's drop. Zero-sized and
/// without `Drop` when the `stage-probe` feature is off.
#[must_use = "the stage ends when the guard drops"]
pub struct StageScope {
    #[cfg(feature = "stage-probe")]
    name: &'static str,
}

impl StageScope {
    /// Enters stage `name` until the guard drops.
    #[inline(always)]
    pub fn enter(name: &'static str) -> Self {
        enter(name);
        Self {
            #[cfg(feature = "stage-probe")]
            name,
        }
    }
}

#[cfg(feature = "stage-probe")]
impl Drop for StageScope {
    #[inline(always)]
    fn drop(&mut self) {
        leave(self.name);
    }
}
