use super::*;
pub(crate) fn gradient_clamp_kind(plan: GradientKernelPlan) -> GradientClampKind {
    if plan.x == &SOBEL_X && plan.y == &SOBEL_Y {
        GradientClampKind::Sobel
    } else if plan.x == &PREWITT_X && plan.y == &PREWITT_Y {
        GradientClampKind::Prewitt
    } else if plan.x == &SCHARR_X && plan.y == &SCHARR_Y {
        GradientClampKind::Scharr
    } else {
        GradientClampKind::Generic
    }
}
