"""Offline checks for walking camera paths."""
from pathlib import Path
import tempfile
import unittest

from pathframes import expand, sample


LINE = 'line 3 12000 1 2 3 179 0 3 4 5 -179 -2'
WALK = '''walk 31 12000 0 70 -3 170 0 10 71 -5 -179 2
+ 2 8 71 -3 -178 5
+ 22 8 71 -4 178 -8
+ 23 9 72 -4 -177 -8'''


class PathTests(unittest.TestCase):
    def test_exact_keys_holds_and_repeated_yaw_wraps(self):
        path = sample(WALK)
        self.assertEqual(len(path), 31)
        keys = [0, 2, 22, 23, 30]
        self.assertEqual([path[i] for i in keys], [
            (0, 70, -3, 170, 0), (8, 71, -3, 182, 5),
            (8, 71, -4, 178, -8), (9, 72, -4, 183, -8), (10, 71, -5, 181, 2)])
        for a, b in zip(keys, keys[1:]):
            for values in zip(*path[a:b + 1]):
                self.assertEqual(list(values), sorted(values, reverse=values[0] > values[-1]))

    def test_only_keyed_moves_get_a_pose_file(self):
        self.assertEqual(sample(LINE)[1], (2, 3, 4, 180, -1))
        with tempfile.TemporaryDirectory() as folder:
            game = Path(folder)
            expand({'line': LINE, 'walk': WALK}, game)
            self.assertFalse((game / 'line.poses').exists())
            rows = (game / 'walk.poses').read_text().splitlines()
            self.assertEqual([tuple(map(float, line.split())) for line in rows], sample(WALK))

    def test_indices_must_be_interior_and_increasing(self):
        for index in [0, 2, 20, 23, 30, 31, '25.5']:
            with self.subTest(index=index), self.assertRaises(ValueError):
                sample(WALK + f'\n+ {index} 0 0 0 0 0')
