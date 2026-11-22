#!/usr/bin/env python3
"""Build calm, seamless homeworld ground using the existing 32px tile grammar.

Palettes and subjects live in manifest.json. Western retains the shipped art.
Regional feature originals are reviewed PixelLab downloads; importing only
aligns their feet to the bottom row, preserving every nontransparent pixel.

Usage: python3 tools/sprites/homeworlds.py [--features]
"""
import argparse
import json
from pathlib import Path

import ground_tiles as ground
from remove_bg import read_png, write_png

ROOT = Path(__file__).resolve().parents[2]
SPRITES = ROOT / "assets/sprites"
MEADOW = ground.meadow


def meadow(world):
    def draw(rng, variant, palette=None, tuft_count=4):
        palette = ground.PLAINS if palette is None else palette
        if world in ("western", "southern", "eastern"):
            return MEADOW(rng, variant, palette, tuft_count)
        img = ground.blank(palette[0])
        ground.speckle(img, rng, palette[1], 12)
        # Snow drifts and cavern gravel have their own shapes, not recolored flowers.
        for _ in range(2 + variant):
            x, y = rng.randrange(4, 27), rng.randrange(4, 27)
            if world == "northern":
                for dx, dy in ((0, 0), (1, 0), (2, 0), (3, 0), (1, 1), (2, 1)):
                    ground.put(img, x + dx, y + dy, palette[2])
                ground.put(img, x + 1, y + 2, palette[1])
            else:
                for dx, dy, color in ((0, 0, palette[2]), (1, 0, palette[2]), (0, 1, palette[1])):
                    ground.put(img, x + dx, y + dy, color)
        return img
    return draw


def build_tiles(world, spec, destination):
    for key, colors in spec["palettes"].items():
        setattr(ground, key, [tuple(c) for c in colors])
    ground.TRAIL_EDGE = tuple(spec["trail_edge"])
    ground.CLOVER = tuple(spec["clover"])
    ground.RAIL = tuple(spec["rail"])
    ground.meadow = meadow(world)
    destination.mkdir(parents=True, exist_ok=True)
    for name in ground.TERRAIN:
        variants = [ground.tile(name, v) for v in range(ground.columns(name))]
        width = ground.SIZE * len(variants)
        pixels = [variants[x // 32][y][x % 32] + (255,) for y in range(32) for x in range(width)]
        write_png(destination / f"{name}.png", width, 32, pixels)


def import_feature(source, destination):
    w, h, pixels = read_png(source)
    if (w, h) != (32, 32) or not any(p[3] == 0 for p in pixels) or not any(p[3] for p in pixels):
        raise ValueError(f"Expected a transparent, nonempty 32x32 feature: {source}")
    # Do not trim, resize, repaint or otherwise repair a generated silhouette.
    bottom = max(i // w for i, p in enumerate(pixels) if p[3])
    shift = 31 - bottom
    aligned = [(0, 0, 0, 0)] * (shift * w) + pixels[:(h - shift) * w]
    destination.parent.mkdir(parents=True, exist_ok=True)
    write_png(destination, w, h, aligned)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--features", action="store_true")
    args = parser.parse_args()
    manifest = json.loads((SPRITES / "manifest.json").read_text())
    for world, spec in manifest["homeworlds"].items():
        if world == "western":
            continue
        folder = SPRITES / "terrain/homeworlds" / world
        build_tiles(world, spec, folder / "tiles")
        if args.features:
            for entry in spec["features"]:
                name = entry["id"] + ".png"
                import_feature(SPRITES / "originals/terrain" / world / name, folder / "features" / name)
        print(f"Built {world}: 17 tile atlases" + (", 6 features" if args.features else ""))


if __name__ == "__main__":
    main()
