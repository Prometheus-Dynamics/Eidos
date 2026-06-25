use super::*;

impl ComponentFeatures {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply<'a>(
        &'a mut self,
        components: &ConnectedComponents,
        min_area: u32,
    ) -> &'a [ComponentFeature] {
        self.features.clear();
        let max_label = components
            .components
            .items
            .iter()
            .map(|component| component.label as usize)
            .max()
            .unwrap_or(0);
        self.moments.clear();
        self.moments
            .resize(max_label.saturating_add(1), ComponentMoments::default());
        for y in 0..components.height {
            for x in 0..components.width {
                let label = components.labels[y * components.width + x] as usize;
                if label != 0 && label <= max_label {
                    let x = components.origin_x as u64 + x as u64;
                    let y = components.origin_y as u64 + y as u64;
                    let item = &mut self.moments[label];
                    item.m00 = item.m00.saturating_add(1);
                    item.m10 = item.m10.saturating_add(x);
                    item.m01 = item.m01.saturating_add(y);
                    item.m20 = item.m20.saturating_add(x.saturating_mul(x));
                    item.m02 = item.m02.saturating_add(y.saturating_mul(y));
                    item.m11 = item.m11.saturating_add(x.saturating_mul(y));
                }
            }
        }
        self.features.extend(
            components
                .components
                .items
                .iter()
                .copied()
                .filter(|component| component.area >= min_area)
                .map(|component| component_feature_from_component(component, &self.moments)),
        );
        &self.features
    }
}

fn component_feature_from_component(
    component: Component,
    moments: &[ComponentMoments],
) -> ComponentFeature {
    let label = component.label as usize;
    let area = component.area.max(1) as f32;
    let raw_moments = moments.get(label).copied().unwrap_or_default();
    let centroid = (raw_moments.m10 as f32 / area, raw_moments.m01 as f32 / area);
    let normalized_moments = normalized_moments(raw_moments, centroid, area);
    let bbox_area = component.width().saturating_mul(component.height()).max(1) as f32;
    ComponentFeature {
        label: component.label,
        area: component.area,
        bounds: (
            component.min_x,
            component.min_y,
            component.width(),
            component.height(),
        ),
        centroid,
        raw_moments,
        normalized_moments,
        extent: component.area as f32 / bbox_area,
        aspect_ratio: component.width() as f32 / component.height().max(1) as f32,
    }
}

fn normalized_moments(
    moments: ComponentMoments,
    centroid: (f32, f32),
    area: f32,
) -> ComponentNormalizedMoments {
    let cx = centroid.0;
    let cy = centroid.1;
    ComponentNormalizedMoments {
        mu20: moments.m20 as f32 / area - cx * cx,
        mu02: moments.m02 as f32 / area - cy * cy,
        mu11: moments.m11 as f32 / area - cx * cy,
    }
}

pub(in crate::components) fn component_matches_filter(
    component: Component,
    config: ComponentFilterConfig,
) -> bool {
    component_stats_match_filter(
        component.area,
        component.min_x,
        component.min_y,
        component.max_x,
        component.max_y,
        config,
    )
}

#[derive(Clone, Copy)]
pub(in crate::components) struct PreparedComponentFilter {
    min_area: u32,
    max_area: u32,
    min_width_delta: u32,
    max_width: u32,
    min_height_delta: u32,
    max_height: u32,
    min_extent_percent: u32,
    max_extent_percent: u32,
    min_aspect_x100: u32,
    max_aspect_x100: u32,
    check_min_width: bool,
    check_min_height: bool,
    check_extent: bool,
    check_aspect: bool,
}

impl PreparedComponentFilter {
    #[inline(always)]
    pub(in crate::components) fn new(config: ComponentFilterConfig) -> Self {
        Self {
            min_area: config.min_area.unwrap_or(0),
            max_area: config.max_area.unwrap_or(u32::MAX),
            min_width_delta: config.min_width.unwrap_or(0).saturating_sub(1),
            max_width: config.max_width.unwrap_or(u32::MAX),
            min_height_delta: config.min_height.unwrap_or(0).saturating_sub(1),
            max_height: config.max_height.unwrap_or(u32::MAX),
            min_extent_percent: config.min_extent_percent.unwrap_or(0),
            max_extent_percent: config.max_extent_percent.unwrap_or(100),
            min_aspect_x100: config.min_aspect_x100.unwrap_or(100),
            max_aspect_x100: config.max_aspect_x100.unwrap_or(u32::MAX),
            check_min_width: config.min_width.unwrap_or(0) > 1,
            check_min_height: config.min_height.unwrap_or(0) > 1,
            check_extent: config.min_extent_percent.is_some()
                || config.max_extent_percent.is_some(),
            check_aspect: config.min_aspect_x100.is_some() || config.max_aspect_x100.is_some(),
        }
    }

    #[inline(always)]
    pub(in crate::components) fn matches_stats(
        self,
        area: u32,
        min_x: u32,
        min_y: u32,
        max_x: u32,
        max_y: u32,
    ) -> bool {
        let width_delta = max_x.saturating_sub(min_x);
        if self.check_min_width && width_delta < self.min_width_delta {
            return false;
        }
        let width = width_delta.saturating_add(1);
        if width > self.max_width {
            return false;
        }
        let height_delta = max_y.saturating_sub(min_y);
        if self.check_min_height && height_delta < self.min_height_delta {
            return false;
        }
        let height = height_delta.saturating_add(1);
        if height > self.max_height {
            return false;
        }
        if area < self.min_area || area > self.max_area {
            return false;
        }

        if self.check_extent {
            let bbox_area = width.saturating_mul(height).max(1);
            let scaled_area = u64::from(area) * 100;
            if scaled_area < u64::from(self.min_extent_percent) * u64::from(bbox_area) {
                return false;
            }
            if scaled_area >= u64::from(self.max_extent_percent + 1) * u64::from(bbox_area) {
                return false;
            }
        }

        if self.check_aspect {
            let min_side = width.min(height).max(1);
            let max_side = width.max(height);
            let scaled_max_side = u64::from(max_side).saturating_mul(100);
            if scaled_max_side < u64::from(self.min_aspect_x100).saturating_mul(u64::from(min_side))
            {
                return false;
            }
            if scaled_max_side
                >= u64::from(self.max_aspect_x100.saturating_add(1))
                    .saturating_mul(u64::from(min_side))
            {
                return false;
            }
        }

        true
    }
}

#[inline(always)]
pub(in crate::components) fn component_stats_match_filter(
    area: u32,
    min_x: u32,
    min_y: u32,
    max_x: u32,
    max_y: u32,
    config: ComponentFilterConfig,
) -> bool {
    let width = max_x.saturating_sub(min_x).saturating_add(1);
    let height = max_y.saturating_sub(min_y).saturating_add(1);
    if !min_max_matches(area, config.min_area, config.max_area)
        || !min_max_matches(width, config.min_width, config.max_width)
        || !min_max_matches(height, config.min_height, config.max_height)
    {
        return false;
    }

    if config.min_extent_percent.is_some() || config.max_extent_percent.is_some() {
        let bbox_area = width.saturating_mul(height).max(1);
        let scaled_area = u64::from(area).saturating_mul(100);
        if let Some(min_extent_percent) = config.min_extent_percent
            && scaled_area < u64::from(min_extent_percent).saturating_mul(u64::from(bbox_area))
        {
            return false;
        }
        if let Some(max_extent_percent) = config.max_extent_percent
            && scaled_area
                >= u64::from(max_extent_percent.saturating_add(1))
                    .saturating_mul(u64::from(bbox_area))
        {
            return false;
        }
    }

    if config.min_aspect_x100.is_some() || config.max_aspect_x100.is_some() {
        let min_side = width.min(height).max(1);
        let max_side = width.max(height);
        let scaled_max_side = u64::from(max_side).saturating_mul(100);
        if let Some(min_aspect_x100) = config.min_aspect_x100
            && scaled_max_side < u64::from(min_aspect_x100).saturating_mul(u64::from(min_side))
        {
            return false;
        }
        if let Some(max_aspect_x100) = config.max_aspect_x100
            && scaled_max_side
                >= u64::from(max_aspect_x100.saturating_add(1)).saturating_mul(u64::from(min_side))
        {
            return false;
        }
    }

    true
}

#[inline(always)]
fn min_max_matches(value: u32, min: Option<u32>, max: Option<u32>) -> bool {
    if let Some(min) = min
        && value < min
    {
        return false;
    }
    if let Some(max) = max
        && value > max
    {
        return false;
    }
    true
}
