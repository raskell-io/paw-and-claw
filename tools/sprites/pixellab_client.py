#!/usr/bin/env python3
"""Submit and resume a reviewed PixelLab queue using a secret-injected API key.

  secret run PIXELLAB_API_KEY=pixellab-api-key -- python3 tools/sprites/pixellab_client.py QUEUE_DIR --name units-northern-archer

No credential is saved or printed. Job receipts stay in the queue directory;
downloads go to its candidates/ directory for review before import. A request
with an uncertain submission outcome is never automatically submitted again.
"""

import argparse
import base64
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import time
import urllib.error
import urllib.parse
import urllib.request

from remove_bg import read_png

API = "https://api.pixellab.ai"


class SafeRedirects(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        redirected = super().redirect_request(req, fp, code, msg, headers, newurl)
        if redirected and urllib.parse.urlparse(newurl).netloc != urllib.parse.urlparse(req.full_url).netloc:
            redirected.remove_header("Authorization")
        return redirected


def request(method, path, body=None):
    token = os.environ.get("PIXELLAB_API_KEY")
    if not token:
        raise RuntimeError("Run through secret run PIXELLAB_API_KEY=pixellab-api-key -- ...")
    headers = {"Authorization": "Bearer " + token, "Content-Type": "application/json"}
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(API + path, data=data, headers=headers, method=method)
    try:
        with urllib.request.build_opener(SafeRedirects()).open(req, timeout=90) as response:
            return response.read()
    except urllib.error.HTTPError as error:
        # Do not print response bodies or request headers containing credentials.
        raise RuntimeError(f"PixelLab {method} {path}: HTTP {error.code}") from None


def api(method, path, body=None):
    return json.loads(request(method, "/v2" + path, body))


def save_json(path, data):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(data, indent=2) + "\n")
    temporary.replace(path)


def encoded_pngs(value):
    if isinstance(value, dict):
        if isinstance(value.get("base64"), str):
            try:
                decoded = base64.b64decode(value["base64"])
                if decoded.startswith(b"\x89PNG\r\n\x1a\n"):
                    yield decoded
            except ValueError:
                pass
        for child in value.values():
            yield from encoded_pngs(child)
    elif isinstance(value, list):
        for child in value:
            yield from encoded_pngs(child)


def validate(path, size):
    width, height, pixels = read_png(path)
    if (width, height) != (size["width"], size["height"]):
        raise ValueError(f"Wrong candidate size: {width}x{height}")
    alpha = [pixel[3] for pixel in pixels]
    if not any(alpha) or not any(a == 0 for a in alpha):
        raise ValueError("Candidate must contain artwork and transparent pixels")


def generate(directory, entry):
    name = entry["name"]
    receipt_path = directory / "jobs" / f"{name}.json"
    output = directory / "candidates" / f"{name}.png"
    body_bytes = (directory / entry["request"]).read_bytes()
    digest = hashlib.sha256(body_bytes).hexdigest()
    body = json.loads(body_bytes)
    if receipt_path.exists():
        receipt = json.loads(receipt_path.read_text())
        if receipt["request_sha256"] != digest:
            raise ValueError(f"{name}: request changed after submission; keep the original receipt")
        if not receipt.get("background_job_id"):
            raise RuntimeError(f"{name}: uncertain submission; inspect PixelLab before retrying")
    else:
        receipt = {"name": name, "request_sha256": digest, "status": "submitting"}
        save_json(receipt_path, receipt)
        response = api("POST", entry["endpoint"], body)
        receipt.update(response)
        save_json(receipt_path, receipt)
        print(f"{name}: submitted ({response.get('estimated_generations', '?')} generations)", flush=True)
    if output.exists():
        validate(output, body["image_size"])
        print(f"{name}: candidate already saved", flush=True)
        return
    job_id = receipt["background_job_id"]
    deadline = time.monotonic() + 1800
    last_status = None
    while True:
        result_path = directory / "jobs" / f"{name}-result.json"
        if result_path.exists():
            result = json.loads(result_path.read_text())
        else:
            result = api("GET", f"/background-jobs/{job_id}")
        status = result["status"]
        if status != last_status:
            print(f"{name}: {status}", flush=True)
            last_status = status
        if status == "completed":
            save_json(result_path, result)
            images = list(encoded_pngs(result.get("last_response")))
            png = images[0] if images else request("GET", f"/mcp/images/{job_id}/download")
            candidate = output.with_suffix(".download.png")
            candidate.write_bytes(png)
            validate(candidate, body["image_size"])
            candidate.replace(output)
            receipt.update(status="downloaded", png_sha256=hashlib.sha256(png).hexdigest(),
                           usage=result.get("usage"))
            save_json(receipt_path, receipt)
            print(f"{name}: saved {output}", flush=True)
            return
        if status in ("failed", "cancelled", "canceled"):
            save_json(result_path, result)
            raise RuntimeError(f"{name}: {status}; see its job result")
        if time.monotonic() >= deadline:
            raise RuntimeError(f"{name}: still processing; run again to resume without resubmitting")
        time.sleep(10)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--name", action="append", help="Queue name; repeat to select several")
    parser.add_argument("--all", action="store_true", help="Submit all entries in this reviewed queue")
    parser.add_argument("--jobs", type=int, choices=range(1, 4), default=1)
    args = parser.parse_args()
    if bool(args.name) == args.all:
        parser.error("Choose --name or --all")
    entries = json.loads((args.directory / "queue.json").read_text())
    if args.name:
        missing = set(args.name) - {entry["name"] for entry in entries}
        if missing:
            parser.error("Unknown queue names: " + ", ".join(sorted(missing)))
        entries = [entry for entry in entries if entry["name"] in args.name]
    for folder in ("jobs", "candidates"):
        (args.directory / folder).mkdir(exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as executor:
        futures = [executor.submit(generate, args.directory, entry) for entry in entries]
        for future in futures:
            future.result()


if __name__ == "__main__":
    main()
