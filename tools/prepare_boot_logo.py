#!/usr/bin/env python3
"""Prepare the user-directed Z-Link logo for offline RGB565 display review.

This host-only tool never changes firmware, a BTF package, or any radio.  It
preserves the full square source image with a white 240x320 letterbox canvas
and emits big-endian RGB565 bytes matching panel_transfer::send_tile.
"""

import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image

WIDTH = 240
HEIGHT = 320
BACKGROUND = (255, 255, 255)
PLACEMENT = (0, 40)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def prepare(source):
    with Image.open(source) as opened:
        image = opened.convert("RGB")
    if image.width != image.height:
        raise ValueError("source logo must be square to preserve its appearance")
    resized = image.resize((WIDTH, WIDTH), Image.Resampling.LANCZOS)
    canvas = Image.new("RGB", (WIDTH, HEIGHT), BACKGROUND)
    canvas.paste(resized, PLACEMENT)
    return canvas


def rgb565_be(image):
    raw = bytearray()
    pixels = (image.get_flattened_data()
              if hasattr(image, "get_flattened_data") else image.getdata())
    for red, green, blue in pixels:
        pixel = ((red >> 3) << 11) | ((green >> 2) << 5) | (blue >> 3)
        raw.extend(pixel.to_bytes(2, "big"))
    return bytes(raw)


def relative_to_root(path):
    root = Path(__file__).resolve().parents[1]
    try:
        return str(path.resolve().relative_to(root))
    except ValueError:
        return str(path.resolve())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    args = parser.parse_args()
    if args.output.exists() or args.manifest.exists():
        parser.error("refusing to overwrite an existing prepared asset or manifest")

    source = args.source.read_bytes()
    raw = rgb565_be(prepare(args.source))
    if len(raw) != WIDTH * HEIGHT * 2:
        raise ValueError("unexpected RGB565 output size")
    manifest = {
        "schema": 1,
        "provenance": "user-directed reconstruction; not historical source bytes",
        "source": {
            "path": relative_to_root(args.source),
            "sha256": digest(source),
        },
        "target": {
            "width": WIDTH,
            "height": HEIGHT,
            "pixel_format": "RGB565_BE",
            "fit": "contain",
            "background_rgb888": "#ffffff",
            "placement": list(PLACEMENT),
            "bytes": len(raw),
            "sha256": digest(raw),
        },
        "limitations": [
            "offline display preparation only",
            "not included in native firmware or BTF",
            "not physical panel or radio validation",
        ],
    }
    args.output.write_bytes(raw)
    args.manifest.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n",
                             encoding="utf-8")


if __name__ == "__main__":
    main()
