#!/usr/bin/env python3
"""Export a faction art review with native-size, mirrored and idle previews.

  python3 tools/sprites/roster_review.py /private/tmp/northern.html --faction northern --candidates /private/tmp/paw-northern-20261121/candidates

Also writes a PNG contact sheet, in manifest order. Candidate previews use the
same placement and team-color steps as runtime art without changing the game.
"""

import argparse
import base64
import html
import json
from pathlib import Path
import tempfile

from idle_frames import bob_frame
from manifest import ASSETS, load
from remove_bg import read_png, write_png
from team_colors import AIR, NAVAL, faction_colors, prepare_frame, recolor


def export(output, faction, candidates=None):
    manifest = load()
    target = faction_colors()[faction]
    records = []
    sheet_width, cell_width, cell_height = 1400, 280, 156
    sheet_height = ((len(manifest["units"]) + 4) // 5) * cell_height
    sheet = [(52, 63, 46, 255)] * (sheet_width * sheet_height)
    with tempfile.TemporaryDirectory() as temporary:
        png = Path(temporary) / "preview.png"
        for index, unit in enumerate(manifest["units"]):
            record = dict(name=unit["name"], subject=unit["sprites"][faction]["subject"], images=[])
            for slot, kind in enumerate(("units", "battle")):
                own = ASSETS / "sprites" / "originals" / kind / faction / f"{unit['id']}.png"
                candidate = candidates / f"{kind}-{faction}-{unit['id']}.png" if candidates else own
                if candidate.exists():
                    source, state = candidate, "Candidate" if candidates else "Original"
                elif own.exists():
                    source, state = own, "Original"
                else:
                    source, state = ASSETS / "sprites" / "originals" / kind / "western" / f"{unit['id']}.png", "Western fallback"
                w, h, raw = read_png(source)
                frame = prepare_frame(unit["id"], w, h, [recolor(p, target) for p in raw])
                feet = 0 if unit["id"] in AIR or unit["id"] in NAVAL else 3 * h // 32
                second = bob_frame(w, h, frame, feet)
                strip = [frame[y*w+x] if x < w else second[y*w+x-w] for y in range(h) for x in range(w*2)]
                write_png(png, w*2, h, strip)
                record["images"].append(dict(kind=kind, size=h, state=state,
                    image="data:image/png;base64," + base64.b64encode(png.read_bytes()).decode()))
                scale = 128 // h
                left, top = (index % 5)*cell_width + 8 + slot*136, (index // 5)*cell_height + 12
                for y in range(h):
                    for x in range(w):
                        pixel = frame[y*w+x]
                        if pixel[3]:
                            for dy in range(scale):
                                for dx in range(scale):
                                    sheet[(top+y*scale+dy)*sheet_width+left+x*scale+dx] = pixel
            records.append(record)
    output.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps(records).replace("<", "\\u003c")
    output.write_text(TEMPLATE.replace("__DATA__", payload).replace("__FACTION__", html.escape(manifest["factions"][faction]["name"])))
    write_png(output.with_suffix(".png"), sheet_width, sheet_height, sheet)
    print(f"Wrote {output} and {output.with_suffix('.png')}")
    for start in range(0, len(records), 5):
        print(" | ".join(record["name"] for record in records[start:start+5]))


TEMPLATE = '''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>__FACTION__ sprite review</title>
<style>:root{font-family:system-ui;color:#eee8d6;background:#222a20}body{max-width:1400px;margin:auto;padding:24px}h1{font-size:28px}p{color:#c7cdbd;line-height:1.5}button{font:inherit;padding:10px 16px;background:#4c5d40;color:#fff;border:1px solid #84916f;cursor:pointer}nav{display:flex;gap:12px;flex-wrap:wrap;margin:20px 0}main{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:16px}article{border:1px solid #647252;background:#303b29;padding:16px}h2{font-size:18px;margin:0 0 12px}.pair{display:flex;gap:14px;align-items:end;justify-content:center;min-height:212px}.sprite{text-align:center}small{display:block;font-size:12px;margin:8px 0;color:#c7cdbd}canvas{image-rendering:pixelated;background:repeating-conic-gradient(#3c4636 0% 25%,#444f3e 0% 50%) 0/16px 16px}article p{font-size:13px;min-height:60px}</style>
<h1>__FACTION__ · unit art</h1><p>Map and battle sprites shown in faction colors, with the same registration and idle frames used by the game. “Western fallback” means a distinct design is still missing.</p><nav><button id="size">Native size</button><button id="mirror">Face left</button><button id="play">Pause idle</button></nav><main></main>
<script>const data=__DATA__;let native=false,mirror=false,play=true;const views=[];
for(const unit of data){const card=document.createElement('article');const title=document.createElement('h2');title.textContent=unit.name;card.append(title);const pair=document.createElement('div');pair.className='pair';card.append(pair);for(const art of unit.images){const box=document.createElement('div');box.className='sprite';const canvas=document.createElement('canvas');canvas.width=canvas.height=art.size;box.append(canvas);const caption=document.createElement('small');caption.textContent=`${art.kind==='units'?'Map':'Battle'} · ${art.state}`;box.append(caption);pair.append(box);const img=new Image();img.src=art.image;views.push({canvas,img,size:art.size})}const p=document.createElement('p');p.textContent=unit.subject;card.append(p);document.querySelector('main').append(card)}
function sizes(){for(const {canvas,size} of views)canvas.style.width=canvas.style.height=`${size*(native?1:3)}px`}sizes();document.querySelector('#size').onclick=e=>{native=!native;e.target.textContent=native?'Enlarge':'Native size';sizes()};document.querySelector('#mirror').onclick=e=>{mirror=!mirror;e.target.textContent=mirror?'Face right':'Face left'};document.querySelector('#play').onclick=e=>{play=!play;e.target.textContent=play?'Pause idle':'Play idle'};function draw(time){for(const {canvas,img,size} of views){if(!img.complete)continue;const ctx=canvas.getContext('2d');ctx.clearRect(0,0,size,size);ctx.save();if(mirror){ctx.translate(size,0);ctx.scale(-1,1)}ctx.drawImage(img,(play?Math.floor(time/333)%2:0)*size,0,size,size,0,0,size,size);ctx.restore()}requestAnimationFrame(draw)}requestAnimationFrame(draw);</script></html>'''


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--faction", required=True, choices=sorted(load()["factions"]))
    parser.add_argument("--candidates", type=Path)
    args = parser.parse_args()
    export(args.output, args.faction, args.candidates)
