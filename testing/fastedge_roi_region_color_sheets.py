#!/usr/bin/env python3
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fastedge_roi_overlay_artifacts as fo  # noqa: E402
import fastedge_roi_region_experiment as exp  # noqa: E402
import roi_quality_experiment as rq  # noqa: E402


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_roi_region_color_overlays_20260607"
FRAME_DIR = OUT / "frames"

VARIANT_NAMES = [
    "pixel_raw_close3_d3_pad4_a48_s6",
    "pixel_raw_close3_d3_pad4_a48_s6_contain85_p20_expand2",
    "pixel_raw_close3_d3_pad4_a48_s6_contain90_p35_expand2",
    "pixel_raw_close3_d3_pad4_a48_s6_drop40c4_contain85_p25_expand2",
    "pixel_raw_close3_d3_pad4_a48_s6_drop60c6_contain85_p35_expand2",
    "pixel_raw_close3_d3_pad4_a48_s6_drop40c4_merge70_contain85_p25_expand2",
    "hybrid_pixel_split16_drop40c4_contain85_p25_expand2",
    "hybrid_pixel_split16_drop22c4_gap8_prune512_contain85_p25_expand2",
    "hybrid_pixel_split16_drop22c4_gap16_prune512_contain85_p25_expand2",
    "hybrid_split16_drop40_dyn35-24-64_snap48",
    "hybrid_split16_drop40_dyn35-24-64_snap48_cap30",
    "hybrid_split16_drop40_dyn50-32-96_snap64",
    "hybrid_split16_drop40_dyn60-32-112_snap64_cap35",
    "hybrid_split16_drop40_tagdyn50_cap35",
    "hybrid_split16_drop40_tagdyn60_cap35",
    "hybrid_split16_drop40_dyn75-40-128_snap80",
    "hybrid_pixel_split16_drop60c6_contain85_p35_expand2",
    "replace_light_c1d1_g12_large35_contain85_prune96",
    "replace_light_c1d2_g16_large35_contain85_prune128",
    "replace_light_d2_g20_large40_contain85_prune160",
    "replace_split8_large35_contain85_prune96",
    "replace_light_split8_large35_contain85_prune128",
    "split_count16_s20_a220_v030_pad8",
    "split_count16_s16_a144_v025_pad8",
    "cc_count_ge16_c4_pad8",
    "pixel_raw_d3_pad6_a24_s4",
    "pixel_raw_close5_d3_pad4_a64_s8",
    "rowrun_d1_current",
]

PALETTE = [
    (230, 25, 75),
    (60, 180, 75),
    (255, 225, 25),
    (0, 130, 200),
    (245, 130, 48),
    (145, 30, 180),
    (70, 240, 240),
    (240, 50, 230),
    (210, 245, 60),
    (250, 190, 212),
    (0, 128, 128),
    (220, 190, 255),
    (170, 110, 40),
    (255, 250, 200),
    (128, 0, 0),
    (170, 255, 195),
    (128, 128, 0),
    (255, 215, 180),
    (0, 0, 128),
    (128, 128, 128),
]


def color_for(index: int) -> tuple[int, int, int]:
    base = PALETTE[index % len(PALETTE)]
    cycle = index // len(PALETTE)
    if cycle == 0:
        return base
    return tuple(max(0, min(255, channel + ((cycle * 37) % 91) - 45)) for channel in base)


def draw_colored_regions(
    gray: np.ndarray,
    label: str,
    variant_name: str,
    golden: list[tuple[int, int, int, int]],
    boxes: list[tuple[int, int, int, int]],
) -> Image.Image:
    base = Image.fromarray(gray, mode="L").convert("RGBA")
    fill_layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
    fill_draw = ImageDraw.Draw(fill_layer)
    outline = ImageDraw.Draw(base)

    for index, (x0, y0, x1, y1) in enumerate(boxes):
        color = color_for(index)
        fill_draw.rectangle((x0, y0, x1 - 1, y1 - 1), fill=(*color, 42))
    base.alpha_composite(fill_layer)

    outline = ImageDraw.Draw(base)
    for index, (x0, y0, x1, y1) in enumerate(boxes):
        color = color_for(index)
        outline.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(*color, 255), width=3)

    for x0, y0, x1, y1 in golden:
        outline.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 255, 255, 255), width=2)
        outline.rectangle((x0 + 2, y0 + 2, x1 - 3, y1 - 3), outline=(0, 0, 0, 230), width=1)

    outline.rectangle((0, 0, min(base.width, 980), 30), fill=(0, 0, 0, 220))
    outline.text(
        (6, 7),
        f"{label} {variant_name} roi={len(boxes)} colored=roi white=gold",
        fill=(255, 255, 255, 255),
    )
    return base.convert("RGB")


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.LANCZOS))
    row_heights = [max(img.height for img in thumbs[i : i + columns]) for i in range(0, len(thumbs), columns)]
    sheet = Image.new("RGB", (columns * thumb_width, sum(row_heights)), (20, 20, 20))
    y = 0
    for row_index, row_height in enumerate(row_heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def main() -> None:
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    variants = {variant.name: variant for variant in exp.VARIANTS}
    selected = [variants[name] for name in VARIANT_NAMES]

    sheets: dict[str, list[Image.Image]] = {variant.name: [] for variant in selected}
    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
        detections = ROOT / "frames" / label / "detections.csv"
        golden = fo.parse_boxes(detections, info.width, info.height)
        raw_mask = rq.tilemean_mask(gray, exp.FASTEDGE)
        counts = fo.exact_counts_from_mask(raw_mask)
        seed, active_d1, _ = fo.roi_from_counts(gray, counts)

        for variant in selected:
            _, boxes = exp.boxes_for_variant(
                variant,
                seed,
                active_d1,
                counts,
                raw_mask,
                info.width,
                info.height,
            )
            image = draw_colored_regions(gray, label, variant.name, golden, boxes)
            sheets[variant.name].append(image)
            image.save(FRAME_DIR / f"{label}_{variant.name}_colored_roi_overlay.png")

    for variant_name, images in sheets.items():
        contact_sheet(images, 4, 640, OUT / f"{variant_name}_colored_roi_overlay_sheet.png")

    print(OUT)


if __name__ == "__main__":
    main()
