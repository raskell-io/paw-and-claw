#!/usr/bin/env python3
"""Master the original CO arrangements in co_themes.json into runtime loops.

python3 tools/audio/master_music.py [co_dusty ...]

Requires ffmpeg and curl. Downloads are cached outside runtime assets; only the
declared repeat region is shipped. No original Advance Wars audio is used.
"""

import argparse
import hashlib
import json
import math
from pathlib import Path
import subprocess
import tempfile
import time
import wave
from array import array
import sys

REPO = Path(__file__).resolve().parents[2]
MANIFEST = Path(__file__).with_name("co_themes.json")
CACHE = REPO / ".sprite-work" / "music-20261128"
OUT = REPO / "assets" / "audio" / "music"
MASTER_VERSION = 3


def ffmpeg(*args):
    return subprocess.run(["ffmpeg", "-hide_banner", "-nostdin", "-y", *map(str, args)],
                          check=True, capture_output=True, text=True)


def master(track):
    name = track["key"]
    start, end = track["loop_start"], track["loop_end"]
    duration = end - start
    if not 8 <= duration <= 180 or start < 0:
        raise ValueError(f"{name}: invalid loop region {start}..{end}")
    source = CACHE / f"{track['loop_song_id']}.mp3"
    if not source.exists():
        temporary = source.with_suffix(".download")
        subprocess.run(["curl", "-fsSL", "--retry", "3", "--max-time", "90",
                        track["loop_url"], "-o", str(temporary)], check=True)
        temporary.replace(source)
    trim = f"atrim=start={start}:end={end},asetpts=N/SR/TB"
    # Two-pass loudness matching keeps each CO equally present beneath SFX.
    probe = ffmpeg("-i", source, "-af", f"{trim},loudnorm=I=-18:TP=-1.5:LRA=11:print_format=json",
                   "-f", "null", "-")
    measured, _ = json.JSONDecoder().raw_decode(probe.stderr[probe.stderr.rfind("{"):])
    normalizer = "loudnorm=I=-18:TP=-1.5:LRA=11:linear=true"
    for target, key in [("measured_I", "input_i"), ("measured_TP", "input_tp"),
                        ("measured_LRA", "input_lra"), ("measured_thresh", "input_thresh"),
                        ("offset", "target_offset")]:
        if not math.isfinite(float(measured[key])):
            raise ValueError(f"{name}: silent or invalid audio")
        normalizer += f":{target}={measured[key]}"
    # A 50 ms edge taper also covers Vorbis transform ringing at the boundary,
    # without an extra beat or a long fade. Preserve the exact repeat length.
    filters = f"{trim},{normalizer},afade=t=in:d=0.05,afade=t=out:st={duration - .05}:d=0.05"
    output = OUT / f"{name}.ogg"
    ffmpeg("-loglevel", "error", "-i", source, "-af", filters, "-ar", "44100", "-ac", "2",
           "-c:a", "vorbis", "-strict", "-2", "-q:a", "4", output)
    with tempfile.TemporaryDirectory() as tmp:
        decoded = Path(tmp) / "decoded.wav"
        ffmpeg("-loglevel", "error", "-i", output, "-c:a", "pcm_s16le", decoded)
        with wave.open(str(decoded)) as wav:
            channels, rate, frames = wav.getnchannels(), wav.getframerate(), wav.getnframes()
            pcm = array("h", wav.readframes(frames))
        if sys.byteorder != "little":
            pcm.byteswap()
        peak = max(abs(x) for x in pcm) / 32768
        rms = math.sqrt(sum((x / 32768) ** 2 for x in pcm) / len(pcm))
        seam = max(abs(pcm[c] - pcm[-channels + c]) for c in range(channels)) / 32768
        actual_duration = frames / rate
        assert channels == 2 and rate == 44100, name
        assert abs(actual_duration - duration) < .05, (name, duration, actual_duration)
        assert .01 < rms < .3 and peak < .999, (name, rms, peak)
        assert seam < .025, (name, "loop discontinuity", seam)
    return dict(key=name, master_version=MASTER_VERSION, loop_song_id=track["loop_song_id"],
                loop_start=start, loop_end=end, source_sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                sha256=hashlib.sha256(output.read_bytes()).hexdigest(), bytes=output.stat().st_size,
                seconds=round(actual_duration, 3), channels=channels, sample_rate=rate,
                peak=round(peak, 5), rms=round(rms, 5), seam=round(seam, 5))


def current_master(track, report):
    previous = report.get(track["key"], {})
    output = OUT / f"{track['key']}.ogg"
    return (previous.get("master_version") == MASTER_VERSION
            and previous.get("loop_song_id") == track.get("loop_song_id")
            and previous.get("loop_start") == track.get("loop_start")
            and previous.get("loop_end") == track.get("loop_end")
            and output.exists()
            and previous.get("sha256") == hashlib.sha256(output.read_bytes()).hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs="*")
    parser.add_argument("--watch", action="store_true", help="Master newly completed loops until the selected roster is ready")
    args = parser.parse_args()
    tracks = json.loads(MANIFEST.read_text())["tracks"]
    known = {t["key"] for t in tracks}
    if set(args.names) - known:
        parser.error(f"Unknown tracks: {set(args.names) - known}")
    selected = [t for t in tracks if not args.names or t["key"] in args.names]
    if not args.watch and any(not t.get("loop_url") for t in selected):
        parser.error("Some requested loops are not ready in co_themes.json")
    CACHE.mkdir(parents=True, exist_ok=True)
    OUT.mkdir(parents=True, exist_ok=True)
    report_file = CACHE / "audio-report.json"
    report = json.loads(report_file.read_text()) if report_file.exists() else {}
    deadline = time.monotonic() + 3600
    while True:
        for track in selected:
            if not track.get("loop_url") or (args.watch and current_master(track, report)):
                continue
            report[track["key"]] = master(track)
            report_file.write_text(json.dumps(report, indent=2) + "\n")
            result = report[track["key"]]
            print(f"{track['key']}: {result['seconds']} s, stereo 44.1 kHz, "
                  f"{result['bytes'] / 1e6:.2f} MB, seam {result['seam']}", flush=True)
        if not args.watch or all(current_master(t, report) for t in selected):
            break
        if time.monotonic() >= deadline:
            raise TimeoutError("Some CO loops are still pending; completed masters are preserved")
        time.sleep(10)
        try:
            tracks = json.loads(MANIFEST.read_text())["tracks"]
            selected = [t for t in tracks if not args.names or t["key"] in args.names]
        except json.JSONDecodeError:
            continue  # The generation manifest may be in the middle of a write.


if __name__ == "__main__":
    main()
