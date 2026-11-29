import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import animations
from remove_bg import read_png, write_png


class ActionStripTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.patch = patch.object(animations, "SPRITES", self.root)
        self.patch.start()
        self.addCleanup(self.patch.stop)
        self.spec = dict(unit="scout", faction="western", kind="units", action="walk", size=32, frames=8)

    def make_strip(self, faction="western"):
        path = animations.raw_path(self.spec, faction)
        path.parent.mkdir(parents=True, exist_ok=True)
        pixels = [(0, 0, 0, 0)] * (256 * 32)
        # Each frame has a different position: rebuilding must keep the motion.
        for frame in range(8):
            pixels[20 * 256 + frame * 32 + 10 + frame] = (40, 180, 40, 255)
        write_png(path, 256, 32, pixels)
        return path, pixels

    def test_recolor_preserves_all_frames_and_registration(self):
        _, source = self.make_strip()
        with patch.object(animations, "specs", return_value=[self.spec]):
            self.assertEqual(animations.build_all(["western", "eastern"]), 2)
        for faction in ["western", "eastern"]:
            w, h, result = read_png(self.root / "units" / faction / "scout-walk.png")
            self.assertEqual((w, h), (256, 32))
            self.assertEqual([p[3] for p in source], [p[3] for p in result])
            self.assertNotEqual(source, result)

    def test_distinct_axe_design_does_not_inherit_a_sword_animation(self):
        western, _ = self.make_strip()
        self.assertEqual(animations.source_for(self.spec, "northern"), western)
        axe = self.root / "originals" / "units" / "northern" / "scout.png"
        axe.parent.mkdir(parents=True)
        axe.touch()
        self.assertIsNone(animations.source_for(self.spec, "northern"))
        northern, _ = self.make_strip("northern")
        self.assertEqual(animations.source_for(self.spec, "northern"), northern)

    def test_cardinal_exports_stay_separate_and_keep_their_frames(self):
        for direction in ("north", "south", "east", "west"):
            self.spec["direction"] = direction
            source, pixels = self.make_strip()
            with patch.object(animations, "specs", return_value=[dict(self.spec)]):
                self.assertEqual(animations.build_all(["western"]), 1)
            output = self.root / "units" / "western" / f"scout-walk-{direction}.png"
            self.assertTrue(source.name.endswith(f"-{direction}.png"))
            self.assertEqual([p[3] for p in read_png(output)[2]], [p[3] for p in pixels])

    def test_each_faction_uses_its_own_spec_once_even_with_different_canvases(self):
        self.spec["direction"] = "north"
        self.make_strip()
        northern = dict(self.spec, faction="northern", size=44, frames=6)
        path = animations.raw_path(northern)
        path.parent.mkdir(parents=True)
        width = 44 * 6
        pixels = [(0, 0, 0, 0)] * (width * 44)
        for frame in range(6):
            pixels[30 * width + frame * 44 + 15 + frame] = (40, 180, 40, 255)
        write_png(path, width, 44, pixels)
        for order in ([self.spec, northern], [northern, self.spec]):
            with patch.object(animations, "specs", return_value=order):
                self.assertEqual(animations.build_all(["western", "northern"]), 2)
            output = self.root / "units/northern/scout-walk-north.png"
            self.assertEqual(read_png(output)[:2], (264, 44))
            self.assertEqual([p[3] for p in read_png(output)[2]], [p[3] for p in pixels])

    def test_rejects_wrong_dimensions_and_empty_frames_before_writing(self):
        path, pixels = self.make_strip()
        write_png(path, 32, 32, pixels[:1024])
        with patch.object(animations, "specs", return_value=[self.spec]):
            with self.assertRaises(ValueError):
                animations.build_all(["western"])
        self.assertFalse((self.root / "units").exists())
        pixels[20 * 256 + 10] = (0, 0, 0, 0)
        write_png(path, 256, 32, pixels)
        with self.assertRaisesRegex(ValueError, "frame 0"):
            animations.validate_strip(path, self.spec)

    def test_import_keeps_frame_order_and_does_not_promote_unreviewed_art(self):
        paths = []
        for frame in range(8):
            path = self.root / f"frame-{frame}.png"
            pixels = [(0, 0, 0, 0)] * 1024
            pixels[20 * 32 + 10 + frame] = (frame * 20, 180, 40, 255)
            write_png(path, 32, 32, pixels)
            paths.append(path)
        result = animations.import_frames(self.spec, paths)
        w, h, pixels = animations.validate_strip(result, self.spec)
        for frame in range(8):
            self.assertEqual(pixels[20 * w + frame * 32 + 10 + frame][0], frame * 20)
        self.assertFalse((self.root / "units").exists())
        original = result.read_bytes()
        with self.assertRaisesRegex(ValueError, "already exists"):
            animations.import_frames(self.spec, paths)
        self.assertEqual(result.read_bytes(), original)

    def test_incomplete_import_leaves_original_untouched(self):
        output, _ = self.make_strip()
        original = output.read_bytes()
        with self.assertRaisesRegex(ValueError, "Expected 8"):
            animations.import_frames(self.spec, [output, output], replace=True)
        self.assertEqual(output.read_bytes(), original)

    def test_padded_hit_strip_preserves_recoil_and_exact_ready_endpoint(self):
        self.spec.update(kind="battle", action="hit", size=96)
        paths = []
        for frame in range(8):
            pixels = [(0, 0, 0, 0)] * (96 * 96)
            # Fixed feet, moving head, and a return to the original ready pose.
            pixels[74 * 96 + 48] = (40, 180, 40, 255)
            pixels[36 * 96 + 48 - min(frame, 7 - frame)] = (180, 120, 80, 255)
            path = self.root / f"hit-{frame}.png"
            write_png(path, 96, 96, pixels)
            paths.append(path)
        original = animations.import_frames(self.spec, paths)
        with patch.object(animations, "specs", return_value=[self.spec]):
            self.assertEqual(animations.build_all(["western"]), 1)
        output = self.root / "battle/western/scout-hit.png"
        w, h, pixels = read_png(output)
        self.assertEqual((w, h), (768, 96))
        self.assertEqual([p[3] for p in pixels], [p[3] for p in read_png(original)[2]])
        frames = [[pixels[y * w + f * 96 + x] for y in range(96) for x in range(96)] for f in range(8)]
        self.assertEqual(frames[0], frames[7])
        self.assertNotEqual(frames[0], frames[3])


if __name__ == "__main__":
    unittest.main()
