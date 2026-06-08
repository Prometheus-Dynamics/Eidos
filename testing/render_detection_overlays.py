#!/usr/bin/env python3
import argparse
import csv
import os
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


GREEN = (0, 255, 0)
RED = (255, 0, 0)
CYAN = (0, 255, 255)
YELLOW = (255, 220, 0)
MAGENTA = (255, 0, 255)
WHITE = (255, 255, 255)
BLACK = (0, 0, 0)


def load_font(size=16):
    for path in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    ):
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


FONT = load_font()


def parse_detection_csv(path):
    detections_by_frame = {}
    with open(path, newline="") as f:
        reader = csv.DictReader(f)
        for row in reader:
            frame = int(row["frame"])
            ids = [v for v in row.get("ids", "").split(";") if v != ""]
            corners_raw = row.get("corners", "")
            quads = []
            if corners_raw:
                for quad_raw in corners_raw.split(";"):
                    points = []
                    for point_raw in quad_raw.split("|"):
                        x_raw, y_raw = point_raw.split(":")
                        points.append((float(x_raw), float(y_raw)))
                    if len(points) == 4:
                        quads.append(points)
            detections_by_frame[frame] = list(zip(ids, quads))
    return detections_by_frame


def draw_overlay(gray_bytes, width, height, detections):
    image = Image.frombytes("L", (width, height), gray_bytes).convert("RGB")
    draw = ImageDraw.Draw(image)
    for marker_id, quad in detections:
        xy = [(int(round(x)), int(round(y))) for x, y in quad]
        draw.line(xy + [xy[0]], fill=GREEN, width=3)
        corner_colors = (RED, CYAN, YELLOW, MAGENTA)
        for idx, (x, y) in enumerate(xy):
            r = 5 if idx == 0 else 4
            draw.ellipse((x - r, y - r, x + r, y + r), fill=corner_colors[idx], outline=BLACK)
        label_x = max(0, min(width - 1, xy[0][0] + 4))
        label_y = max(0, min(height - 1, xy[0][1] + 4))
        label = str(marker_id)
        bbox = draw.textbbox((label_x, label_y), label, font=FONT)
        pad = 2
        draw.rectangle(
            (bbox[0] - pad, bbox[1] - pad, bbox[2] + pad, bbox[3] + pad),
            fill=(0, 0, 0),
        )
        draw.text((label_x, label_y), label, fill=WHITE, font=FONT)
    return image


def render_video(args):
    detections = parse_detection_csv(args.detections_csv)
    frame_size = args.width * args.height
    frame = 0
    reader = sys.stdin.buffer if str(args.raw_gray) == "-" else open(args.raw_gray, "rb")
    writer = sys.stdout.buffer
    try:
        while args.max_frames is None or frame < args.max_frames:
            gray = reader.read(frame_size)
            if len(gray) != frame_size:
                break
            image = draw_overlay(gray, args.width, args.height, detections.get(frame, []))
            writer.write(image.tobytes())
            frame += 1
    finally:
        if reader is not sys.stdin.buffer:
            reader.close()
    writer.flush()
    print(f"rendered_frames={frame}", file=sys.stderr)


def read_manifest(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def render_stills(args):
    rows = read_manifest(args.manifest)
    args.out_dir.mkdir(parents=True, exist_ok=True)
    summary_rows = []
    for row in rows:
        label = row["label"]
        width = int(row["width"])
        height = int(row["height"])
        raw_path = args.raw_dir / row["raw"]
        det_path = args.detections_dir / f"{label}_det.csv"
        detections = parse_detection_csv(det_path).get(0, [])
        gray = raw_path.read_bytes()
        if len(gray) != width * height:
            raise ValueError(f"{raw_path} has {len(gray)} bytes, expected {width * height}")
        image = draw_overlay(gray, width, height, detections)
        out_path = args.out_dir / f"{label}_{len(detections):02d}_detections.png"
        image.save(out_path)
        expected_min = int(row["expected_min"])
        expected_max = int(row["expected_max"])
        status = "OK"
        if len(detections) < expected_min:
            status = "LOW"
        elif len(detections) > expected_max:
            status = "HIGH"
        summary_rows.append((label, len(detections), status, out_path.name))
    with open(args.out_dir / "summary.csv", "w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(("label", "detections", "status", "image"))
        writer.writerows(summary_rows)
    print(f"rendered_stills={len(summary_rows)} out_dir={args.out_dir}")


def main():
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="cmd", required=True)

    video = sub.add_parser("video")
    video.add_argument("--raw-gray", required=True)
    video.add_argument("--width", type=int, required=True)
    video.add_argument("--height", type=int, required=True)
    video.add_argument("--detections-csv", type=Path, required=True)
    video.add_argument("--max-frames", type=int)
    video.set_defaults(func=render_video)

    stills = sub.add_parser("stills")
    stills.add_argument("--manifest", type=Path, required=True)
    stills.add_argument("--raw-dir", type=Path, required=True)
    stills.add_argument("--detections-dir", type=Path, required=True)
    stills.add_argument("--out-dir", type=Path, required=True)
    stills.set_defaults(func=render_stills)

    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
