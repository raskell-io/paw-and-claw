#!/usr/bin/env python3
"""Export missing sprite requests for the official PixelLab v2 API.

This command is offline: it does not read credentials, upload art or spend
generations. Run manifest.py check first, then:
  python3 tools/sprites/pixellab_queue.py /private/tmp/paw-pixellab-queue
  python3 tools/sprites/pixellab_queue.py /private/tmp/paw-northern --roster northern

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


def roster_requests(manifest, faction, anchors=False):
    """Own originals are the source of truth; palette-swapped runtime files aren't authored art."""
    army = manifest["factions"][faction]
    folder = army["asset_folder"]
    sprites = ASSETS / "sprites"
    # Bowmen first: a small silhouette that is easy to compare with the Militia.
    units = sorted(manifest["units"], key=lambda unit: unit["id"] != "archer")
    if anchors:
        units = [unit for unit in units if unit["id"] == "scout"]
    for kind in ("units", "battle"):
        width, height = manifest["style"][kind]["size"]
        reference = sprites / "originals" / kind / ("western" if anchors else folder) / "scout.png"
        if not reference.exists():
            raise FileNotFoundError(f"Generate and review a {kind} Militia reference first: {reference}")
        w, h, _ = read_png(reference)
        if (w, h) != (width, height):
            raise ValueError(f"Style reference must be a single {width}x{height} frame: {reference}")
        for unit in units:
            raw = sprites / "originals" / kind / folder / f"{unit['id']}.png"
            if raw.exists():
                continue
            subject = unit["sprites"][faction]["subject"].rstrip(".")
            view = ("A single tiny map unit sprite, full body in low top-down view, facing right"
                    if kind == "units" else "A detailed battle sprite, full body in side view, facing right")
            detail = ("Very simple chunky shapes, bold 1px dark outline, few colors, readable at a glance. "
                      if kind == "units" else "Clear silhouette, crisp dark outline and 3-4 tone shading. ")
            framing = (f"Compact short silhouette with at least {width // 16} transparent pixels of margin on all sides. "
                       "Show the complete front and rear, all wheels or oars, and the entire canopy or mast; no cropping. "
                       if unit["id"] in ("carrier", "dreadnought") else "The whole unit fits inside the canvas. ")
            description = (
                f"{army['name']} {unit['name']} {'map' if kind == 'units' else 'battle'} sprite. "
                f"{view}: {subject}. {army['look']}. "
                "Medieval woodland animals, practical leather, wood and iron; no guns, engines or magic. "
                "Large flat team cloth in bright pure green (tabard, cloak, saddle blanket, canopy or sail); "
                "no other green anywhere. The cloth is a recoloring mask, not the final faction color. "
                f"{detail}{framing}"
                "Match the style image's scale, outline and shading. "
                "Transparent background, no ground, no shadow, no text."
            )
            body = {
                "description": description,
                "image_size": {"width": width, "height": height}, "no_background": True,
                "style_image": {"image": encoded(reference), "size": {"width": w, "height": h}},
                "style_options": dict(color_palette=True, outline=True, detail=True, shading=True),
            }
            yield dict(name=f"{kind}-{faction}-{unit['id']}", faction=faction, kind=kind,
                       unit=unit["id"], endpoint="/create-image-pro-flash", body=body,
                       reference=str(reference.relative_to(ROOT)), raw=str(raw.relative_to(ROOT)),
                       runtime=str((sprites / kind / folder / f"{unit['id']}.png").relative_to(ROOT)))


def export_roster(destination, faction, anchors=False):
    requests = list(roster_requests(load(), faction, anchors))
    destination.mkdir(parents=True, exist_ok=True)
    index, prompts = [], []
    for request in requests:
        body = request.pop("body")
        request["request"] = f"{request['name']}.json"
        (destination / request["request"]).write_text(json.dumps(body, indent=2) + "\n")
        index.append(request)
        prompts.append(f"## {request['name']}\n\nReference: {request['reference']}\n"
                       f"Raw download: {request['raw']}\n\n{body['description']}\n")
    (destination / "queue.json").write_text(json.dumps(index, indent=2) + "\n")
    (destination / "prompts.md").write_text("# PixelLab roster queue\n\n"
        "Pro Flash; Remove background on; all Copy from style boxes on. "
        "Use the reference's native size (32px map / 64px battle). "
        "Review the first Bowmen before continuing. Save raw downloads before building runtime strips.\n\n"
        + "\n".join(prompts))
    print(f"Prepared {len(index)} {faction} roster requests in {destination}; export only, no API calls.")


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
        name = f"{spec['kind']}-{spec['faction']}-{Path(animations.filename(spec)).stem}"
        write(name, "/animate-with-text-v3", {
            "first_frame": encoded(references / f"{name}.png"),
            "action": spec["prompt"], "frame_count": spec["frames"], "no_background": True,
        }, raw, "Run tools/sprites/animations.py build after review")
    (destination / "queue.json").write_text(json.dumps(index, indent=2) + "\n")
    print(f"Prepared {len(index)} requests in {destination}; no generations submitted.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--roster", choices=sorted(load()["factions"]),
                        help="Export this faction's missing original map and battle sprites only")
    parser.add_argument("--anchors", action="store_true",
                        help="Prepare only missing Militia anchors, using Western's established pixel style")
    args = parser.parse_args()
    if args.anchors and not args.roster:
        parser.error("--anchors requires --roster")
    if args.roster:
        export_roster(args.directory, args.roster, args.anchors)
    else:
        export(args.directory)
