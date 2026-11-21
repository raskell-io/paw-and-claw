import tempfile
import unittest
import shutil
from pathlib import Path
from unittest.mock import patch

import pixellab_queue
from remove_bg import write_png


class RosterQueueTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        for name, value in (("ROOT", self.root), ("ASSETS", self.root / "assets")):
            patcher = patch.object(pixellab_queue, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)
        self.manifest = {
            "factions": {"northern": {"asset_folder": "northern", "name": "Northern Realm", "look": "Fur and iron"}},
            "style": {"units": {"size": [32, 32]}, "battle": {"size": [64, 64]}},
            "units": [dict(id=key, name=key, sprites={"northern": {"subject": "A stoat archer"}})
                      for key in ("scout", "recon", "archer")],
        }
        for kind, size in (("units", 32), ("battle", 64)):
            self.original(kind, "scout", size)
            # Existing runtime placeholders must not hide missing authored art.
            for unit in ("scout", "archer", "recon"):
                runtime = self.root / "assets" / "sprites" / kind / "northern" / f"{unit}.png"
                runtime.parent.mkdir(parents=True, exist_ok=True)
                runtime.touch()

    def original(self, kind, unit, size):
        path = self.root / "assets" / "sprites" / "originals" / kind / "northern" / f"{unit}.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        write_png(path, size, size, [(0, 0, 0, 0)] * (size * size - 1) + [(0, 200, 0, 255)])
        return path

    def test_runtime_placeholders_do_not_skip_generation_and_downloads_do(self):
        requests = list(pixellab_queue.roster_requests(self.manifest, "northern"))
        self.assertEqual([(r["kind"], r["unit"]) for r in requests],
                         [("units", "archer"), ("units", "recon"), ("battle", "archer"), ("battle", "recon")])
        self.original("units", "archer", 32)
        remaining = list(pixellab_queue.roster_requests(self.manifest, "northern"))
        self.assertEqual(len(remaining), 3)
        self.assertIn(("battle", "archer"), [(r["kind"], r["unit"]) for r in remaining])

    def test_rejects_wrong_sized_reference_before_export(self):
        self.original("battle", "scout", 32)
        with self.assertRaisesRegex(ValueError, "single 64x64 frame"):
            list(pixellab_queue.roster_requests(self.manifest, "northern"))

    def test_requires_a_faction_reference(self):
        self.manifest["factions"]["northern"]["asset_folder"] = "no-reference"
        with self.assertRaisesRegex(FileNotFoundError, "review a units Militia reference"):
            list(pixellab_queue.roster_requests(self.manifest, "northern"))

    def test_anchor_mode_only_queues_militia_using_western_references(self):
        for kind in ("units", "battle"):
            folder = self.root / "assets" / "sprites" / "originals" / kind
            (folder / "western").mkdir()
            shutil.copyfile(folder / "northern" / "scout.png", folder / "western" / "scout.png")
        self.manifest["factions"]["northern"]["asset_folder"] = "new-faction"
        requests = list(pixellab_queue.roster_requests(self.manifest, "northern", anchors=True))
        self.assertEqual([(r["kind"], r["unit"]) for r in requests], [("units", "scout"), ("battle", "scout")])
        self.assertTrue(all("/western/" in r["reference"] for r in requests))


if __name__ == "__main__":
    unittest.main()
