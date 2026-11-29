#!/usr/bin/env python3
"""Prepare PixelLab references and build optional action strips without losing frames.

  python3 tools/sprites/animations.py prepare /private/tmp/paw-animation-refs
  python3 tools/sprites/animations.py build
  python3 tools/sprites/animations.py status
  python3 tools/sprites/animations.py import units western scout walk frame-*.png

Specs live in manifest.json's animations list. Keep raw horizontal strips at
originals/animations/{units|battle}/{faction}/{unit}-{action}.png. Review them
before building. Runtime strips are recolored, never repositioned per frame.
"""

import argparse
import json
from pathlib import Path

from remove_bg import read_png, write_png
from team_colors import FACTIONS, REPO, faction_colors, prepare_frame, recolor

SPRITES = REPO / "assets" / "sprites"


def specs():
    return json.loads((SPRITES / "manifest.json").read_text()).get("animations", [])


def filename(spec):
    direction = f"-{spec['direction']}" if spec.get("direction") else ""
    return f"{spec['unit']}-{spec['action']}{direction}.png"


def raw_path(spec, faction=None):
    return SPRITES / "originals" / "animations" / spec["kind"] / (faction or spec["faction"]) / filename(spec)


def source_for(spec, faction):
    own = raw_path(spec, faction)
    if own.exists():
        return own
    # An army with a distinct static design (Northern axe militia) must have
    # its own animation. A Western sword clip would change the character.
    own_idle = SPRITES / "originals" / spec["kind"] / faction / f"{spec['unit']}.png"
    if faction != spec["faction"] and own_idle.exists():
        return None
    source = raw_path(spec)
    return source if source.exists() else None


def validate_strip(path, spec):
    w, h, pixels = read_png(path)
    size, frames = spec["size"], spec["frames"]
    if (w, h) != (size * frames, size):
        raise ValueError(f"{path}: expected {frames} frames of {size}x{size}, got {w}x{h}")
    for frame in range(frames):
        part = [pixels[y * w + frame * size + x] for y in range(h) for x in range(size)]
        if not any(p[3] == 0 for p in part) or not any(p[3] > 0 for p in part):
            raise ValueError(f"{path}: frame {frame} must contain art and transparency")
    return w, h, pixels


def import_frames(spec, paths, replace=False):
    """Pack ordered exports into a reviewed source strip, never runtime art.

    Accept one horizontal strip or exactly the requested number of square
    frames. No trimming, scaling, sorting or per-frame alignment is performed.
    """
    output = raw_path(spec)
    if output.exists() and not replace:
        raise ValueError(f"{output} already exists; use --replace to replace this original")
    if len(paths) == 1:
        w, h, pixels = validate_strip(paths[0], spec)
    else:
        if len(paths) != spec["frames"]:
            raise ValueError(f"Expected {spec['frames']} ordered frames, got {len(paths)}")
        frames = []
        size = spec["size"]
        for path in paths:
            fw, fh, frame = read_png(path)
            if (fw, fh) != (size, size):
                raise ValueError(f"{path}: expected {size}x{size}, got {fw}x{fh}")
            if not any(p[3] == 0 for p in frame) or not any(p[3] > 0 for p in frame):
                raise ValueError(f"{path}: frame must contain art and transparency")
            frames.append(frame)
        w, h = size * len(frames), size
        pixels = [frames[x // size][y * size + x % size] for y in range(h) for x in range(w)]
    output.parent.mkdir(parents=True, exist_ok=True)
    write_png(output, w, h, pixels)
    return output


def prepare(destination):
    destination.mkdir(parents=True, exist_ok=True)
    for spec in specs():
        source = SPRITES / spec["reference"] if spec.get("reference") else SPRITES / "originals" / spec["kind"] / spec["faction"] / f"{spec['unit']}.png"
        w, h, pixels = read_png(source)
        reference_size = spec.get("reference_size", spec["size"])
        if (w, h) != (reference_size, reference_size):
            raise ValueError(f"Wrong reference dimensions: {source}")
        pixels = prepare_frame(spec["unit"], w, h, pixels)
        path = destination / f"{spec['kind']}-{spec['faction']}-{filename(spec)}"
        write_png(path, w, h, pixels)
        print(f"{path}\n{spec['frames']} frames: {spec['prompt']}\n")


def build_all(factions=FACTIONS):
    colors = faction_colors()
    count = 0
    # Validate the full batch before writing any derived sprites.
    jobs = []
    batch = specs()
    def key(spec, faction):
        return (spec["kind"], faction, spec["unit"], spec["action"], spec.get("direction"))
    own_specs = {key(spec, spec["faction"]): spec for spec in batch}
    scheduled = set()
    for spec in batch:
        for faction in factions:
            # Each army's clip owns its dimensions and timing. Do not validate
            # or rebuild it again using another army's specification.
            target = key(spec, faction)
            if target in scheduled or own_specs.get(target, spec) is not spec:
                continue
            source = source_for(spec, faction)
            if source is not None:
                jobs.append((spec, faction, validate_strip(source, spec)))
                scheduled.add(target)
    for spec, faction, (w, h, pixels) in jobs:
        output = SPRITES / spec["kind"] / faction / filename(spec)
        output.parent.mkdir(parents=True, exist_ok=True)
        write_png(output, w, h, [recolor(p, colors[faction]) for p in pixels])
        count += 1
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("prepare").add_argument("directory", type=Path)
    sub.add_parser("build")
    sub.add_parser("status")
    importer = sub.add_parser("import")
    importer.add_argument("kind", choices=["units", "battle"])
    importer.add_argument("faction", choices=FACTIONS)
    importer.add_argument("unit")
    importer.add_argument("action", choices=["walk", "attack", "hit"])
    importer.add_argument("frames", nargs="+", type=Path, help="PNG files in playback order, or one horizontal strip")
    importer.add_argument("--replace", action="store_true")
    importer.add_argument("--direction", choices=["north", "south", "east", "west"])
    args = parser.parse_args()
    if args.command == "prepare":
        prepare(args.directory)
    elif args.command == "build":
        print(f"Wrote {build_all()} action strips")
    elif args.command == "import":
        spec = next((s for s in specs() if (s["kind"], s["faction"], s["unit"], s["action"], s.get("direction")) ==
                     (args.kind, args.faction, args.unit, args.action, args.direction)), None)
        if spec is None:
            parser.error("Add this animation's specification to manifest.json before importing")
        try:
            path = import_frames(spec, args.frames, args.replace)
        except (ValueError, AssertionError) as error:
            parser.error(str(error))
        print(f"Imported {path.relative_to(REPO)}; review it before running build")
    else:
        for spec in specs():
            path = raw_path(spec)
            if path.exists():
                validate_strip(path, spec)
            print(f"{'ready' if path.exists() else 'missing'}: {path.relative_to(REPO)}")


if __name__ == "__main__":
    main()
