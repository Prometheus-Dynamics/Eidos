#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


GREEN = (0, 255, 0)
ORANGE = (255, 140, 0)
CYAN = (0, 220, 255)
WHITE = (255, 255, 255)
BLACK = (0, 0, 0)


def load_font(size=15):
    for path in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ):
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


FONT = load_font()


def parse_boxes(raw):
    boxes = []
    for item in raw.split(";"):
        if not item:
            continue
        x, y, w, h = (int(value) for value in item.split(":"))
        boxes.append((x, y, w, h))
    return boxes


def parse_weak_csv(path):
    if path is None:
        return []
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    return parse_boxes(rows[0].get("boxes", ""))


def parse_detection_csv(path):
    if path is None:
        return []
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    row = rows[0]
    ids = [value for value in row.get("ids", "").split(";") if value]
    detections = []
    for marker_id, quad_raw in zip(ids, row.get("corners", "").split(";")):
        points = []
        for point_raw in quad_raw.split("|"):
            if not point_raw:
                continue
            x, y = point_raw.split(":")
            points.append((float(x), float(y)))
        if len(points) == 4:
            detections.append((marker_id, points))
    return detections


def draw_label(draw, xy, text, fill):
    bbox = draw.textbbox(xy, text, font=FONT)
    pad = 2
    draw.rectangle(
        (bbox[0] - pad, bbox[1] - pad, bbox[2] + pad, bbox[3] + pad),
        fill=BLACK,
    )
    draw.text(xy, text, fill=fill, font=FONT)


def render(args):
    gray = args.raw_gray.read_bytes()
    expected = args.width * args.height
    if len(gray) != expected:
        raise ValueError(f"{args.raw_gray} has {len(gray)} bytes, expected {expected}")
    image = Image.frombytes("L", (args.width, args.height), gray).convert("RGB")
    draw = ImageDraw.Draw(image)

    for index, (x, y, w, h) in enumerate(parse_weak_csv(args.weak_csv)):
        draw.rectangle((x, y, x + w - 1, y + h - 1), outline=ORANGE, width=3)
        draw_label(draw, (x + 3, y + 3), f"w{index}", ORANGE)

    for marker_id, quad in parse_detection_csv(args.detections_csv):
        xy = [(int(round(x)), int(round(y))) for x, y in quad]
        draw.line(xy + [xy[0]], fill=GREEN, width=3)
        for x, y in xy:
            draw.ellipse((x - 4, y - 4, x + 4, y + 4), fill=CYAN, outline=BLACK)
        draw_label(draw, (xy[0][0] + 4, xy[0][1] + 4), marker_id, WHITE)

    args.out.parent.mkdir(parents=True, exist_ok=True)
    image.save(args.out)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--raw-gray", type=Path, required=True)
    parser.add_argument("--width", type=int, required=True)
    parser.add_argument("--height", type=int, required=True)
    parser.add_argument("--weak-csv", type=Path)
    parser.add_argument("--detections-csv", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    render(parser.parse_args())


if __name__ == "__main__":
    main()
