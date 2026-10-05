use crate::{PointI, RectI};
use eidos_core::Rgba8;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextRasterStrategy {
    #[default]
    BuiltInBitmap5x7,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAnchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextStyle {
    pub color: Rgba8,
    pub background: Option<Rgba8>,
    pub scale: u32,
    pub padding: u32,
    pub raster: TextRasterStrategy,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            color: Rgba8 {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            },
            background: None,
            scale: 1,
            padding: 0,
            raster: TextRasterStrategy::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextExtent {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelText {
    pub text: String,
    pub position: PointI,
    pub anchor: TextAnchor,
    pub style: TextStyle,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HudValue {
    Text(String),
    I64(i64),
    U64(u64),
    F64 { value: f64, decimals: u8 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct HudItem {
    pub label: String,
    pub value: HudValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudLayout {
    pub origin: PointI,
    pub anchor: TextAnchor,
    pub line_gap: u32,
    pub style: TextStyle,
}

impl Default for HudLayout {
    fn default() -> Self {
        Self {
            origin: PointI { x: 0, y: 0 },
            anchor: TextAnchor::TopLeft,
            line_gap: 2,
            style: TextStyle::default(),
        }
    }
}

impl TextStyle {
    pub fn normalized(self) -> Self {
        Self {
            scale: self.scale.max(1),
            ..self
        }
    }
}

impl LabelText {
    pub fn new(text: impl Into<String>, position: PointI) -> Self {
        Self {
            text: text.into(),
            position,
            anchor: TextAnchor::TopLeft,
            style: TextStyle::default(),
        }
    }

    pub fn extent(&self) -> TextExtent {
        estimate_text_extent(&self.text, self.style)
    }

    pub fn bounds(&self) -> RectI {
        self.anchor.resolve(self.position, self.extent())
    }
}

impl HudValue {
    pub fn display_text(&self) -> String {
        match self {
            Self::Text(value) => value.clone(),
            Self::I64(value) => value.to_string(),
            Self::U64(value) => value.to_string(),
            Self::F64 { value, decimals } => {
                format!("{value:.precision$}", precision = *decimals as usize)
            }
        }
    }
}

impl HudItem {
    pub fn new(label: impl Into<String>, value: HudValue) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }

    pub fn display_text(&self) -> String {
        format!("{}: {}", self.label, self.value.display_text())
    }
}

impl HudLayout {
    pub fn labels_for(&self, items: &[HudItem]) -> Vec<LabelText> {
        let mut labels = Vec::with_capacity(items.len());
        self.labels_for_into(items, &mut labels);
        labels
    }

    pub fn labels_for_into(&self, items: &[HudItem], labels: &mut Vec<LabelText>) {
        labels.clear();
        if labels.capacity() < items.len() {
            labels.reserve(items.len());
        }
        let style = self.style.normalized();
        let line_step = estimate_text_extent("M", style)
            .height
            .saturating_add(self.line_gap) as i32;
        labels.extend(items.iter().enumerate().map(|(index, item)| {
            LabelText {
                text: item.display_text(),
                position: PointI {
                    x: self.origin.x,
                    y: self
                        .origin
                        .y
                        .saturating_add((index as i32).saturating_mul(line_step)),
                },
                anchor: self.anchor,
                style,
            }
        }));
    }
}

impl TextAnchor {
    pub fn resolve(self, position: PointI, extent: TextExtent) -> RectI {
        let width = extent.width as i32;
        let height = extent.height as i32;
        let x = match self {
            Self::TopLeft | Self::Left | Self::BottomLeft => position.x,
            Self::Top | Self::Center | Self::Bottom => position.x - width / 2,
            Self::TopRight | Self::Right | Self::BottomRight => position.x - width,
        };
        let y = match self {
            Self::TopLeft | Self::Top | Self::TopRight => position.y,
            Self::Left | Self::Center | Self::Right => position.y - height / 2,
            Self::BottomLeft | Self::Bottom | Self::BottomRight => position.y - height,
        };
        RectI {
            x,
            y,
            width: extent.width,
            height: extent.height,
        }
    }
}

pub fn estimate_text_extent(text: &str, style: TextStyle) -> TextExtent {
    let style = style.normalized();
    let char_count = text.chars().count() as u32;
    let glyph_width = 5_u32.saturating_mul(style.scale);
    let glyph_gap = style.scale;
    let text_width = if char_count == 0 {
        0
    } else {
        char_count
            .saturating_mul(glyph_width)
            .saturating_add(char_count.saturating_sub(1).saturating_mul(glyph_gap))
    };
    let text_height = 7_u32.saturating_mul(style.scale);
    let pad = style.padding.saturating_mul(2);
    TextExtent {
        width: text_width.saturating_add(pad),
        height: text_height.saturating_add(pad),
    }
}
