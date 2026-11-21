#!/usr/bin/env python3
"""Export missing commander/pilot requests for the official PixelLab v2 API.

This command is offline: it does not read credentials, upload art or spend
generations. Run manifest.py check first, then:
  python3 tools/sprites/pixellab_queue.py /private/tmp/paw-pixellab-queue

Check /balance and /pro-flash/cost before submitting. Submit one figure first
and inspect it before the rest. Keep background_job_id, poll the job, save
raw PNGs immediately and review them before promoting to runtime assets.

Schema reference: https://api.pixellab.ai/v2/openapi.json (2026-11-20).
"""

import argparse
import base64
import json
from pathlib import Path

import animations
from manifest import ASSETS, ROOT, load
from remove_bg import read_png

CAMPAIGN_FIRST = ["wriggle", "dredge", "burrower", "cinder", "carapace"]


def encoded(path):
    return {"type": "base64", "format": "png", "base64": base64.b64encode(path.read_bytes()).decode("ascii")}


def export(destination):
    destination.mkdir(parents=True, exist_ok=True)
    references = destination / "references"
    animations.prepare(references)
    manifest = load()
    index = []

    def write(name, endpoint, body, raw, runtime):
        (destination / f"{name}.json").write_text(json.dumps(body, indent=2) + "\n")
        index.append(dict(name=name, endpoint=endpoint, request=f"{name}.json", raw=str(raw.relative_to(ROOT)), runtime=runtime))

    commanders = sorted(manifest["commanders"], key=lambda c: (
        CAMPAIGN_FIRST.index(c["id"]) if c["id"] in CAMPAIGN_FIRST else len(CAMPAIGN_FIRST), c["id"]))
    for co in commanders:
        runtime = ASSETS / "sprites" / "figures" / f"{co['id']}.png"
        if runtime.exists():
            continue
        raw = ASSETS / "sprites" / "originals" / "figures" / f"{co['id']}.png"
        if raw.exists():
            print(f"Already downloaded; review before regenerating: {raw.relative_to(ROOT)}")
            continue
        reference = ASSETS / "sprites" / "portraits" / f"{co['id']}.png"
        w, h, _ = read_png(reference)
        width, height = manifest["style"]["figures"]["size"]
        write(f"figure-{co['id']}", "/create-image-pro-flash", {
            "description": co["figure_prompt"],
            "image_size": {"width": width, "height": height}, "no_background": True,
            "style_image": {"image": encoded(reference), "size": {"width": w, "height": h}},
            "style_options": dict(color_palette=True, outline=True, detail=True, shading=True),
        }, raw, str(runtime.relative_to(ROOT)))

    for spec in manifest.get("animations", []):
        raw = animations.raw_path(spec)
        if raw.exists():
            continue
        name = f"{spec['kind']}-{spec['faction']}-{spec['unit']}-{spec['action']}"
        write(name, "/animate-with-text-v3", {
            "first_frame": encoded(references / f"{name}.png"),
            "action": spec["prompt"], "frame_count": spec["frames"], "no_background": True,
        }, raw, "Run tools/sprites/animations.py build after review")
    (destination / "queue.json").write_text(json.dumps(index, indent=2) + "\n")
    print(f"Prepared {len(index)} requests in {destination}; no generations submitted.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    export(parser.parse_args().directory)
