use super::*;

#[test]
fn estimates_bitmap_text_extent_with_scale_and_padding() {
    let extent = estimate_text_extent(
        "abc",
        TextStyle {
            scale: 2,
            padding: 1,
            ..TextStyle::default()
        },
    );

    assert_eq!(
        extent,
        TextExtent {
            width: 36,
            height: 16
        }
    );
}

#[test]
fn resolves_centered_label_bounds() {
    let label = LabelText {
        text: "id".to_owned(),
        position: PointI { x: 20, y: 10 },
        anchor: TextAnchor::Center,
        style: TextStyle::default(),
    };

    assert_eq!(
        label.bounds(),
        RectI {
            x: 15,
            y: 7,
            width: 11,
            height: 7
        }
    );
}

#[test]
fn formats_hud_numeric_items_into_label_lines() {
    let layout = HudLayout {
        origin: PointI { x: 2, y: 3 },
        line_gap: 1,
        ..HudLayout::default()
    };
    let items = [
        HudItem::new("frames", HudValue::U64(42)),
        HudItem::new(
            "fps",
            HudValue::F64 {
                value: 29.973,
                decimals: 1,
            },
        ),
    ];
    let labels = layout.labels_for(&items);
    let mut reused_labels = Vec::with_capacity(4);
    layout.labels_for_into(&items, &mut reused_labels);

    assert_eq!(labels.len(), 2);
    assert_eq!(reused_labels, labels);
    assert!(reused_labels.capacity() >= 4);
    assert_eq!(labels[0].text, "frames: 42");
    assert_eq!(labels[0].position, PointI { x: 2, y: 3 });
    assert_eq!(labels[1].text, "fps: 30.0");
    assert_eq!(labels[1].position, PointI { x: 2, y: 11 });
}
