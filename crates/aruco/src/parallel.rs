//! Fork-join helpers: rayon with the `rayon` feature, the calling thread
//! without it, so a build without the feature does not link rayon.

#[cfg(feature = "rayon")]
pub(crate) use rayon::join;

/// Runs `a` then `b` on the calling thread; the serial stand-in for
/// `rayon::join`.
#[cfg(not(feature = "rayon"))]
pub(crate) fn join<A, B, RA, RB>(a: A, b: B) -> (RA, RB)
where
    A: FnOnce() -> RA,
    B: FnOnce() -> RB,
{
    (a(), b())
}

/// `items.par_iter_mut().try_for_each(f)` with rayon, a serial loop that
/// stops at the first error without it.
pub(crate) fn try_for_each_mut<T, E, F>(items: &mut [T], f: F) -> Result<(), E>
where
    T: Send,
    E: Send,
    F: Fn(&mut T) -> Result<(), E> + Sync + Send,
{
    #[cfg(feature = "rayon")]
    {
        use rayon::prelude::*;
        items.par_iter_mut().try_for_each(f)
    }
    #[cfg(not(feature = "rayon"))]
    {
        items.iter_mut().try_for_each(f)
    }
}
