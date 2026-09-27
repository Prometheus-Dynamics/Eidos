/// Implements [`CvInstrumentedOp`](crate::CvInstrumentedOp) for an operation
/// type, plus its `with_metrics_level` and `with_path_policy` builders.
///
/// The type must keep its telemetry in a field named `metrics` of type
/// [`CvMetricsState`](crate::CvMetricsState). Pass `paths = <expr>` to
/// declare the operation's supported paths; the macro then also generates
/// the inherent `supported_paths()` constructor-time accessor. Without it,
/// the type must already define `Self::supported_paths()`.
///
/// Pass `per_instance` in place of an operation id for a type whose id is
/// chosen per instance (for example by blend mode) and stored in its
/// `metrics` state at construction.
///
/// ```ignore
/// eidos_core::impl_cv_instrumented_op!(
///     SpeckleDenoise,
///     CvOperationId::FilterSpeckleDenoise,
/// );
/// ```
#[macro_export]
macro_rules! impl_cv_instrumented_op {
    (@impl $type:ty, |$state:ident| $operation_id:expr) => {
        impl $type {
            pub fn with_metrics_level(mut self, level: $crate::CvMetricsLevel) -> Self {
                $crate::CvInstrumentedOp::set_metrics_level(&mut self, level);
                self
            }

            pub fn with_path_policy(mut self, policy: $crate::CvPathPolicy) -> Self {
                $crate::CvInstrumentedOp::set_path_policy(&mut self, policy);
                self
            }
        }

        impl $crate::CvInstrumentedOp for $type {
            fn operation_id(&self) -> $crate::CvOperationId {
                let $state = &self.metrics;
                $operation_id
            }

            fn supported_paths(&self) -> &'static [$crate::CvPathDeclaration] {
                <$type>::supported_paths()
            }

            fn metrics_level(&self) -> $crate::CvMetricsLevel {
                self.metrics.level()
            }

            fn set_metrics_level(&mut self, level: $crate::CvMetricsLevel) {
                self.metrics.set_level(level);
            }

            fn path_policy(&self) -> $crate::CvPathPolicy {
                self.metrics.path_policy()
            }

            fn set_path_policy(&mut self, policy: $crate::CvPathPolicy) {
                self.metrics.set_path_policy(policy);
            }

            fn metrics(&self) -> &$crate::CvOperationMetrics {
                self.metrics.metrics()
            }

            fn reset_metrics(&mut self) {
                self.metrics.reset();
            }
        }
    };
    ($type:ty, per_instance, paths = $paths:expr $(,)?) => {
        impl $type {
            pub fn supported_paths() -> &'static [$crate::CvPathDeclaration] {
                $paths
            }
        }
        $crate::impl_cv_instrumented_op!(@impl $type, |state| state.metrics().operation_id);
    };
    ($type:ty, $operation_id:expr, paths = $paths:expr $(,)?) => {
        impl $type {
            pub fn supported_paths() -> &'static [$crate::CvPathDeclaration] {
                $paths
            }
        }
        $crate::impl_cv_instrumented_op!($type, $operation_id);
    };
    ($type:ty, $operation_id:expr $(,)?) => {
        $crate::impl_cv_instrumented_op!(@impl $type, |_state| $operation_id);
    };
}
