use crate::vector::{Lane1, Map2, U8Kernel, U8x, dispatch, for_each_backend, map2_lanes};
use eidos_core::CvBackendKind;

/// Every lane operation, applied to one pair of registers and folded into
/// one output register per operation.
const OPS: usize = 11;

fn reference(a: u8, b: u8) -> [u8; OPS] {
    let mask = |c: bool| 0u8.wrapping_sub(u8::from(c));
    [
        a.min(b),
        a.max(b),
        a.saturating_add(b),
        a.saturating_sub(b),
        a & b,
        a | b,
        a ^ b,
        mask(a == b),
        mask(a > b),
        a.abs_diff(b),
        if a > b { a } else { b.saturating_add(7) },
    ]
}

#[derive(Clone, Copy)]
struct AllOps(usize);

impl Map2 for AllOps {
    fn apply<V: U8x>(self, a: V, b: V) -> V {
        match self.0 {
            0 => a.min(b),
            1 => a.max(b),
            2 => a.saturating_add(b),
            3 => a.saturating_sub(b),
            4 => a.and(b),
            5 => a.or(b),
            6 => a.xor(b),
            7 => a.eq_mask(b),
            8 => a.gt_mask(b),
            9 => a.abs_diff(b),
            _ => V::select(a.gt_mask(b), a, b.saturating_add(V::splat(7))),
        }
    }
}

struct Job {
    lhs: Vec<u8>,
    rhs: Vec<u8>,
}

impl U8Kernel for Job {
    type Output = Vec<Vec<u8>>;
    fn run<V: U8x>(self) -> Self::Output {
        (0..OPS)
            .map(|op| {
                let mut dst = vec![0; self.lhs.len()];
                map2_lanes::<V, AllOps>(AllOps(op), &self.lhs, &self.rhs, &mut dst);
                dst
            })
            .collect()
    }
}

fn operands(len: usize) -> (Vec<u8>, Vec<u8>) {
    // Every byte pair appears once over a 65536-long row; shorter rows mix
    // extremes and equal lanes through the index arithmetic.
    let lhs = (0..len).map(|i| (i % 256) as u8).collect();
    let rhs = (0..len)
        .map(|i| ((i / 256) as u8).wrapping_add((i % 3) as u8))
        .collect();
    (lhs, rhs)
}

#[test]
fn every_backend_matches_the_scalar_reference_for_every_operation() {
    for len in [0, 1, 15, 16, 17, 31, 32, 33, 63, 100, 65_536] {
        let (lhs, rhs) = operands(len);
        let expected: Vec<Vec<u8>> = (0..OPS)
            .map(|op| {
                lhs.iter()
                    .zip(&rhs)
                    .map(|(&a, &b)| reference(a, b)[op])
                    .collect()
            })
            .collect();
        for (backend, results) in for_each_backend(|| Job {
            lhs: lhs.clone(),
            rhs: rhs.clone(),
        }) {
            for (op, (got, want)) in results.iter().zip(&expected).enumerate() {
                assert_eq!(got, want, "backend {backend:?}, op {op}, len {len}");
            }
        }
    }
}

#[test]
fn dispatch_reports_the_backend_that_ran() {
    let (lhs, rhs) = operands(40);
    let (_, backend) = dispatch(Job { lhs, rhs });
    let available: Vec<_> = for_each_backend(|| Job {
        lhs: Vec::new(),
        rhs: Vec::new(),
    })
    .into_iter()
    .map(|(backend, _)| backend)
    .collect();
    assert!(
        available.contains(&backend),
        "{backend:?} not among {available:?}"
    );
    if cfg!(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    )) {
        assert!(matches!(
            backend,
            CvBackendKind::X86Avx2 | CvBackendKind::X86Sse2
        ));
    } else if cfg!(all(feature = "neon", target_arch = "aarch64")) {
        assert_eq!(backend, CvBackendKind::Neon);
    } else if cfg!(feature = "simd") {
        assert_eq!(backend, CvBackendKind::PortableSimd);
    } else {
        assert_eq!(backend, CvBackendKind::Scalar);
    }
    assert_eq!(AllOps(9).apply(Lane1(3), Lane1(10)), Lane1(7));
}
