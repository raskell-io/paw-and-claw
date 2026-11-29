#!/usr/bin/env python3
"""Create a self-contained art review board from the current manifest and PNGs.

  python3 tools/sprites/review.py /private/tmp/paw-sprite-review.html

No server, downloads or credentials are needed. Rebuild after importing art.
The board distinguishes missing art, raw candidates and runtime sprites.
"""

import argparse
import base64
import html
import json
from pathlib import Path

from animations import SPRITES, raw_path, specs, validate_strip
from manifest import load
from pixellab_queue import CAMPAIGN_FIRST


def image_url(path):
    return "data:image/png;base64," + base64.b64encode(path.read_bytes()).decode("ascii") if path.exists() else None


def export(output):
    manifest = load()
    cards = []
    commanders = sorted(manifest["commanders"], key=lambda c: (
        CAMPAIGN_FIRST.index(c["id"]) if c["id"] in CAMPAIGN_FIRST else len(CAMPAIGN_FIRST),
        (SPRITES / "figures" / f"{c['id']}.png").exists(), c["faction"], c["name"]))
    for co in commanders:
        runtime = SPRITES / "figures" / f"{co['id']}.png"
        raw = SPRITES / "originals" / "figures" / f"{co['id']}.png"
        candidate = runtime if runtime.exists() else raw
        state = "In game" if runtime.exists() else "Needs review" if raw.exists() else "Queued"
        figure = image_url(candidate)
        figure_html = (f'<img class="figure" width="160" height="288" src="{figure}" alt="{html.escape(co["name"])} full-body figure">'
                       if figure else '<div class="missing">Figure pending<br><small>80 × 144 · transparent</small></div>')
        priority = '<span class="priority">Campaign first</span>' if co["id"] in CAMPAIGN_FIRST else ''
        cards.append(f'''<article data-faction="{co['faction']}" data-state="{state}">
          <div class="heading"><h3>{html.escape(co['name'])}</h3><span class="badge">{state}</span></div>
          <p class="faction">{html.escape(manifest['factions'][co['faction']]['name'])} {priority}</p>
          <div class="stage"><div><img class="portrait" width="128" height="128" src="{image_url(SPRITES / 'portraits' / (co['id'] + '.png'))}" alt="{html.escape(co['name'])} portrait"><small>Portrait reference</small></div>{figure_html}</div>
          <p class="pose">{html.escape(co.get('figure_pose', 'Match the existing full-body art to the portrait.'))}</p>
          <details><summary>Generation prompt</summary><p>{html.escape(co['figure_prompt'])}</p></details>
        </article>''')

    animation_data = []
    for spec in specs():
        raw = raw_path(spec)
        reference = SPRITES / spec["reference"] if spec.get("reference") else SPRITES / "originals" / spec["kind"] / spec["faction"] / f"{spec['unit']}.png"
        source = raw if raw.exists() else reference
        frames = 1
        if raw.exists():
            w, h, _ = validate_strip(raw, spec)
            frames = w // h
        animation_data.append(dict(**spec, image=image_url(source), available=raw.exists(), actual_frames=frames, faction_name=manifest["factions"][spec["faction"]]["name"], unit_name=next(u["name"] for u in manifest["units"] if u["id"] == spec["unit"])))
    queued = sum(not (SPRITES / "figures" / f"{c['id']}.png").exists() for c in commanders)
    payload = json.dumps(animation_data).replace("<", "\\u003c")
    page = TEMPLATE.replace("__CARDS__", "\n".join(cards)).replace("__ANIMATIONS__", payload)
    page = page.replace("__COUNTS__", f"{len(commanders) - queued} figures in game · {queued} figures awaiting completion")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(page)
    print(f"Wrote {output} ({len(commanders)} commanders, {len(animation_data)} animation specifications)")


TEMPLATE = '''<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Paw &amp; Claw — Sprite review</title>
<style>
:root{color-scheme:dark;font-family:system-ui,sans-serif;background:#171b17;color:#f4eedf}
*{box-sizing:border-box}body{max-width:1420px;margin:auto;padding:32px 24px 64px}h1{font-size:36px;margin:6px 0}h2{margin:36px 0 16px}h3{margin:0;font-size:22px}p{line-height:1.55}header p{color:#bbc4b6;margin:8px 0}small{display:block;color:#b2bbaa;font-size:12px;margin-top:8px}
.eyebrow{color:#d9b975;font-size:12px;letter-spacing:2px;text-transform:uppercase}.controls{display:flex;align-items:center;gap:12px;flex-wrap:wrap;margin:24px 0 20px}button,select{font:inherit;padding:9px 14px;color:inherit;background:#30382d;border:1px solid #53604c;border-radius:6px}button{cursor:pointer}button:disabled{opacity:.5;cursor:default}input[type=checkbox]{accent-color:#d9b975}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:18px}article,.animation{background:#22291f;border:1px solid #3c4935;border-radius:12px;padding:20px}[hidden]{display:none!important}.heading{display:flex;align-items:center;justify-content:space-between;gap:8px}.badge{border:1px solid #657458;padding:4px 8px;border-radius:5px;color:#d8dfd1;font-size:12px;white-space:nowrap}.faction{font-size:13px;color:#abb9a0}.priority{display:inline-block;color:#e5c985;margin-left:6px}.stage{height:310px;display:flex;align-items:flex-end;justify-content:center;gap:12px;padding:8px;background-color:#192017;background-image:conic-gradient(#263021 25%,transparent 0 50%,#263021 0 75%,transparent 0);background-size:20px 20px;border-radius:6px;overflow:hidden}.stage>div{text-align:center}.stage small{background:#192017;padding:3px}.figure,.portrait,canvas{image-rendering:pixelated}.missing{width:160px;height:288px;display:flex;flex-direction:column;justify-content:center;border:1px dashed #75816b;color:#c5cdbb;font-size:14px}.pose{font-size:14px;color:#d0d8c7;min-height:88px}details{border-top:1px solid #3c4935;padding-top:12px;color:#bfcdb4;font-size:13px}summary{cursor:pointer}.mirror .figure,.mirror .portrait{transform:scaleX(-1)}.animations{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,420px),1fr));gap:18px}.animation canvas{display:block;margin:12px auto;background-color:#172015;background-image:conic-gradient(#263021 25%,transparent 0 50%,#263021 0 75%,transparent 0);background-size:20px 20px;width:256px;height:256px}.animation input[type=range]{width:100%;accent-color:#d9b975}.animation label{font-size:13px;color:#cad3c0}.animation .prompt{font-size:13px;color:#abb9a0}.note{padding:16px 20px;background:#303323;border-left:3px solid #d9b975;color:#ddd6b9}.native .figure{width:80px;height:144px}.native .portrait{width:64px;height:64px}.native .stage{height:166px}.native .missing{width:80px;height:144px;font-size:11px}.native .missing small{display:none}@media(max-width:480px){body{padding:20px 12px}h1{font-size:29px}article{padding:14px}.stage{gap:8px}.stage .portrait{width:64px;height:64px}}
</style>
<header><div class="eyebrow">Paw &amp; Claw · Art review</div><h1>Commanders &amp; motion</h1><p>__COUNTS__</p><p>A local snapshot of the artwork. Queued cards show existing portrait references; they are not generated figures.</p></header>
<div class="controls"><label><input id="pending" type="checkbox" checked> Awaiting completion only</label><select id="faction" aria-label="Faction"><option value="all">All factions</option><option value="nether">Nether Dominion</option><option value="eastern">Eastern Empire</option><option value="southern">Southern Pride</option><option value="western">Western Frontier</option><option value="northern">Northern Realm</option></select><label><input id="mirror" type="checkbox"> Face left</label><label><input id="native" type="checkbox"> Native size</label></div>
<main><section class="grid" aria-label="Commander figures">__CARDS__</section>
<h2>Unit animations</h2><p class="note">Review stable feet and scale, unchanged team cloth, complete weapons, and smooth recovery. Melee contact or bow release belongs on frame 5 of 8. Each faction keeps its own species, equipment and team colors.</p><section id="animations" class="animations" aria-label="Animation review"></section></main>
<script>
const cards=[...document.querySelectorAll('article')], pending=document.querySelector('#pending'), faction=document.querySelector('#faction');
if(cards.every(card=>card.dataset.state==='In game'))pending.checked=false;
function filter(){for(const card of cards)card.hidden=(pending.checked&&card.dataset.state==='In game')||(faction.value!=='all'&&card.dataset.faction!==faction.value)}
pending.onchange=faction.onchange=filter;filter();
document.querySelector('#native').onchange=e=>document.body.classList.toggle('native',e.target.checked);
document.querySelector('#mirror').onchange=e=>document.body.classList.toggle('mirror',e.target.checked);
const data=__ANIMATIONS__;
for(const spec of data){
 const section=document.createElement('section');section.className='animation';section.dataset.faction=spec.faction;section.dataset.state=spec.available?'Needs review':'Queued';cards.push(section);
 const title=document.createElement('h3');title.textContent=`${spec.faction_name} · ${spec.unit_name} · ${spec.action}${spec.direction?' · '+spec.direction:''}`;section.append(title);
 const status=document.createElement('p');status.textContent=spec.available?'Raw candidate — review before building':'Queued — static reference only';section.append(status);
 const canvas=document.createElement('canvas');canvas.width=canvas.height=spec.size;section.append(canvas);const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;
 const controls=document.createElement('div');controls.className='controls';section.append(controls);
 const play=document.createElement('button');play.textContent='Play';play.disabled=!spec.available;controls.append(play);
 const frameLabel=document.createElement('label');frameLabel.textContent='Frame 1';controls.append(frameLabel);
 const slider=document.createElement('input');slider.type='range';slider.min=0;slider.max=spec.actual_frames-1;slider.value=0;slider.disabled=!spec.available;slider.setAttribute('aria-label',`${spec.action} frame`);section.append(slider);
 const prompt=document.createElement('p');prompt.className='prompt';prompt.textContent=spec.prompt;section.append(prompt);
 document.querySelector('#animations').append(section);
 const img=new Image();let frame=0,playing=false,start=0;
 function draw(){ctx.clearRect(0,0,spec.size,spec.size);ctx.save();if(document.querySelector('#mirror').checked){ctx.translate(spec.size,0);ctx.scale(-1,1)}ctx.drawImage(img,frame*spec.size,0,spec.size,spec.size,0,0,spec.size,spec.size);ctx.restore();slider.value=frame;frameLabel.textContent=`Frame ${frame+1}${spec.available&&spec.action==='attack'&&frame===Math.floor(spec.actual_frames/2)?(spec.ranged?' · release':' · contact'):''}`}
 img.onload=draw;img.src=spec.image;filter();
 slider.oninput=()=>{playing=false;play.textContent='Play';frame=Number(slider.value);draw()};
 play.onclick=()=>{playing=!playing;play.textContent=playing?'Pause':'Play';start=performance.now()};
 document.querySelector('#mirror').addEventListener('change',()=>{if(img.complete)draw()});
 function tick(now){if(playing){const t=((now-start)/1000);if(spec.action==='walk')frame=Math.floor(t*8)%spec.actual_frames;else if(spec.action==='hit'){const local=t%1.2;frame=local<.6?Math.min(spec.actual_frames-1,Math.floor(local/.6*spec.actual_frames)):spec.actual_frames-1}else{const local=t%1.2,mid=Math.floor(spec.actual_frames/2),windup=spec.ranged?.2:.4;frame=local<windup?Math.floor(local/windup*mid):local<1?mid+Math.floor((local-windup)/(1-windup)*(spec.actual_frames-mid)):0}draw()}requestAnimationFrame(tick)}requestAnimationFrame(tick);
}
</script></html>'''


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    export(parser.parse_args().output)
