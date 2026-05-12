pub(crate) use super::*;
pub(crate) fn should_update(policy: BackgroundUpdatePolicy, changed: bool) -> bool {
    match policy {
        BackgroundUpdatePolicy::AdaptAlways => true,
        BackgroundUpdatePolicy::Freeze => false,
        BackgroundUpdatePolicy::AdaptUnchangedOnly => !changed,
    }
}

pub(crate) fn is_shadow(policy: BackgroundShadowPolicy, current: f32, background: f32) -> bool {
    match policy {
        BackgroundShadowPolicy::Disabled => false,
        BackgroundShadowPolicy::ConservativeDarker => {
            current < background && current >= background * 0.5
        }
    }
}

pub(crate) fn validate_alpha(alpha: f32, name: &'static str) -> EidosResult<()> {
    if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor { reason: name })
    }
}

pub(crate) fn validate_sigma_threshold(sigma_threshold: f32) -> EidosResult<()> {
    if sigma_threshold.is_finite() && sigma_threshold >= 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "running-variance background sigma threshold must be finite and non-negative",
        })
    }
}

pub(crate) fn validate_initial_variance(initial_variance: f32) -> EidosResult<()> {
    if initial_variance.is_finite() && initial_variance >= 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor {
            reason: "running-variance background initial variance must be finite and non-negative",
        })
    }
}
