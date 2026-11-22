"""Check the regional atlases obey the existing renderer's 32px grammar."""
import json
import tempfile
import unittest
from pathlib import Path

import ground_tiles as ground
import homeworlds
from remove_bg import read_png


class HomeworldTests(unittest.TestCase):
    def test_complete_atlases_keep_trails_banks_and_bridges(self):
        manifest = json.loads((homeworlds.SPRITES / 'manifest.json').read_text())
        for world, spec in manifest['homeworlds'].items():
            if world == 'western':
                continue
            with self.subTest(world=world), tempfile.TemporaryDirectory() as tmp:
                generated = Path(tmp)
                homeworlds.build_tiles(world, spec, generated)
                for name in ground.TERRAIN:
                    path = generated / f'{name}.png'
                    w, h, pixels = read_png(path)
                    self.assertEqual((w, h), (32 * ground.columns(name), 32))
                    self.assertTrue(all(p[3] == 255 for p in pixels))
                    shipped = homeworlds.SPRITES / 'terrain/homeworlds' / world / 'tiles' / path.name
                    self.assertEqual(path.read_bytes(), shipped.read_bytes(), f'Stale atlas: {shipped}')
                # Every connecting road reaches the midpoint of the requested edge.
                w, _, pixels = read_png(generated / 'log.png')
                road = {tuple(c) for c in spec['palettes']['TRAIL']} | {tuple(spec['trail_edge'])}
                for mask in range(16):
                    for bit, x, y in [(1,16,0), (2,31,16), (4,16,31), (8,0,16)]:
                        color = pixels[y * w + mask * 32 + x][:3]
                        self.assertEqual(color in road, bool(mask & bit), (world,mask,bit))
                # Both bridge spans retain a continuous deck between opposite edges.
                plank = tuple(spec['palettes']['PLANK'][1])
                for column, positions in [(16, [(0,16),(31,16)]), (17, [(16,0),(16,31)])]:
                    for x,y in positions:
                        self.assertIn(pixels[y*w+column*32+x][:3], {plank, tuple(spec['palettes']['PLANK'][0])})


if __name__ == '__main__':
    unittest.main()
