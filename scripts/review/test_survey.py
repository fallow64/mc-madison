"""Exercise sampling and sixteenth-block heights without local map data."""
from itertools import combinations
import csv
import math
from pathlib import Path
import random
import struct
from tempfile import TemporaryDirectory
import unittest

from survey import Grid, select
from survey_report import report


class SurveyTests(unittest.TestCase):
    def test_clearer_street_view_can_replace_a_blocked_camera(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            for folder in ('checks', 'client', 'list', 'retakes'):
                (root / folder).mkdir()
            (root / 'client/shots.txt').write_text('s001 10 66.62 20 0 6 8500\n')
            (root / 'list/locations.tsv').write_text('id\tview\ns001\twalk\n')
            (root / 'checks/r01.tsv').write_text('s001\tretake\trender\tTree in lens\tTurn around\n')
            (root / 'checks/alternates.tsv').write_text('s001\tok\tpath\tClear path\tKeep trees\n')
            for folder in ('client', 'retakes'):
                (root / folder / 's001.png').touch()
            report(root)
            with (root / 'notes.tsv').open() as notes:
                row, = csv.DictReader(notes, delimiter='\t')
            self.assertEqual((row['view'], row['priority'], row['note']),
                             ('alternate', 'ok', 'Clear path'))

    def test_grid_has_a_bounded_origin_and_retains_slabs(self):
        with TemporaryDirectory() as tmp:
            f = Path(tmp) / 'feet.bin'
            f.write_bytes(struct.pack('<iii4H', -4, -7, 2, 0, 64*16+8, 61*16, 60*16+1))
            grid = Grid(f)
            self.assertEqual(grid.at(-3, -7), 64.5)
            self.assertEqual(grid.at(-3, -6), 60.0625)
            for x, z in [(-5, -7), (-4, -8), (-4, -5), (-2, -7)]:
                self.assertEqual(grid.at(x, z), 0)

    def test_seed_is_repeatable_and_exclusions_hold(self):
        class Pavement:
            def at(self, x, z):
                return 66

        avoid = [(0, 0), (120, 440), (1210, -360)]
        a = list(select(Pavement(), avoid, 100, random.Random(501)))
        self.assertEqual(a, list(select(Pavement(), avoid, 100, random.Random(501))))
        self.assertEqual(50, sum(kind == 'walk' for *_, kind in a))
        self.assertTrue(all(math.dist(r[:2], p) >= 66 for r in a for p in avoid))
        self.assertTrue(all(math.dist(r[:2], s[:2]) >= 74 for r, s in combinations(a, 2)))
