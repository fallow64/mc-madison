"""Fast checks for the capture manifests and the offline viewer."""
import shutil
import tempfile
import unittest
from pathlib import Path

from capture import HERE, atlas, books, cameras, frame_names, moves
from compare import compare
from film import sequence


class ReviewTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def test_atlas_includes_the_standing_view_for_each_stop(self):
        places = self.root / 'madison/places.tsv'
        places.parent.mkdir()
        shutil.copyfile(HERE.parents[1] / 'assets/teleports.tsv', places)
        shots = atlas(self.root, [8600, 12000, 12900, 18000])
        self.assertEqual(len(shots), 240)
        self.assertEqual(shots['capitol-square-12900'].split()[1:],
                         cameras(HERE / 'cameras.txt')['square'].split()[1:])
        self.assertTrue(cameras(HERE / 'details.txt'))
        self.assertIn('orpheum-lobby', cameras(HERE / 'neighborhood.txt'))
        places.write_text(places.read_text().replace('-41\t-16', '-41\t-116'))
        with self.assertRaises(ValueError):
            atlas(self.root, [12900])

    def test_reject_bad_shots_before_launch(self):
        path = self.root / 'shots.txt'
        shot = 'square 0 0 0 90 0 12900\n'
        for bad in ['', shot * 2, '../' + shot, shot.replace('90 ', 'nan '),
                    shot.replace('12900', '24000'), shot.replace('90 0', '90 91')]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                path.write_text(bad)
                cameras(path)

    def test_bedford_stills_and_moves(self):
        self.assertIn('shore-cross', cameras(HERE / 'bedford.txt'))
        shots = moves(HERE / 'bedford-moves.txt')
        self.assertEqual(len(shots), 12)
        frames = list(frame_names(shots))
        self.assertEqual(len(frames), 1141)
        self.assertEqual(frames[90:92], ['avenue-0090', 'iron-0000'])
        self.assertEqual(frames[-1], 'water-0149')

    def test_moves_preserve_eye_positions_and_reject_bad_rows(self):
        path = self.root / 'moves.txt'
        fields = 'turn 2 23999 0 61.62 -1 179 -90 1 62.62 -2 -179 90'.split()
        row = ' '.join(fields)
        path.write_text('# endpoints\n' + '  '.join(fields) + ' # camera turn\n')
        self.assertEqual(moves(path), {'turn': row})
        invalid = ['', row + '\n' + row, row + ' extra', ' '.join(fields[:-1])]
        for i, value in [(0, '../turn'), (1, '1'), (1, '10000'), (1, '2.5'),
                         (2, '24000'), (2, '-1'), (3, 'nan'), (7, '-91'),
                         (9, 'inf'), (12, '90.1')]:
            invalid.append(' '.join(fields[:i] + [value] + fields[i + 1:]))
        for bad in invalid:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                path.write_text(bad)
                moves(path)

    def test_turns_require_ordered_frames_in_their_own_shot(self):
        path = self.root / 'walk.txt'
        row = 'hill 61 13000 10 72 -2 176 -4 10 71 -11 -164 -2'
        pose = '+ 30 10 72 -7 -179 -4'
        path.write_text(f'{row}\n{pose}\n\n# next street\n{row.replace("hill", "bay")}\n{pose}\n')
        shots = moves(path)
        self.assertEqual(shots['hill'], row + '\n' + pose)
        self.assertEqual(len(list(frame_names(shots))), 122)
        for bad in [pose, row + '\n' + pose + '\n' + pose,
                    row + '\n' + pose + '\n+ 12 0 1 2 3 4',
                    row + '\n+ 0 0 0 0 0 0', row + '\n+ 60 0 0 0 0 0',
                    row + '\n+ 28 0 0 0 0 -91', row + '\n+ 1 2']:
            path.write_text(bad)
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                moves(path)

    def test_film_preserves_shot_order_and_matches_every_frame(self):
        before, after = self.root / 'old', self.root / 'new'
        row = 'west 2 13100 0 75 -4 12 1 2 75 -4 14 2'
        other = row.replace('west', 'east')
        shots = row + '\n' + other
        frames = ['west-0000.png', 'west-0001.png', 'east-0000.png', 'east-0001.png']
        for folder in (before, after):
            folder.mkdir()
            (folder / 'moves.txt').write_text(shots)
            for name in frames:
                (folder / name).touch()
        self.assertEqual(list(sequence(after, before)),
                         [(folder / name).resolve() for name in frames for folder in (before, after)])
        for change in [other + '\n' + row, shots.replace('13100', '1000'),
                       shots.replace('14 2', '15 2')]:
            (before / 'moves.txt').write_text(change)
            with self.assertRaisesRegex(ValueError, 'same moves'):
                list(sequence(after, before))
        (before / 'moves.txt').write_text(shots)
        (before / 'distance.txt').write_text('12')
        with self.assertRaisesRegex(ValueError, 'render distance'):
            list(sequence(after, before))
        (before / 'distance.txt').write_text('16')
        (after / frames[-1]).unlink()
        with self.assertRaises(FileNotFoundError):
            list(sequence(after, before))

    def test_books_face_the_shelf_and_record_both_pages(self):
        shots, targets = books(HERE / 'books.txt')
        self.assertEqual(len(targets), 16)
        self.assertEqual(targets['the-long-way-home'], '-982 68 1270 south')
        self.assertEqual(len(shots), 32)
        path = self.root / 'shots.txt'
        path.write_text('\n'.join(shots.values()))
        self.assertEqual(cameras(path), shots)
        for facing, view in [('north', '-2.5 70.57 -4.5 0'), ('south', '-2.5 70.57 1.5 180'),
                             ('east', '0.5 70.57 -1.5 90'), ('west', '-5.5 70.57 -1.5 -90')]:
            path.write_text(f'box -3 70 -2 {facing} # shelf\n')
            shots, targets = books(path)
            self.assertEqual(targets, {'box': f'-3 70 -2 {facing}'})
            self.assertEqual(shots, {stem: f'{stem} {view} 8 8600' for stem in ('box', 'box-page2')})

    def test_books_reject_invalid_targets_and_filename_collisions(self):
        path = self.root / 'books.txt'
        row = 'box 1 62 -3 north\n'
        for bad in ['', row * 2, row + 'other 1 62 -3 south', row + 'box-page2 2 62 -3 north',
                    '../' + row, 'box 1 62 -3', 'box 1 62 -3 up', 'box 1 62.5 -3 north',
                    'box 1 320 -3 east', 'box 1 62 -3 north 0']:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                path.write_text(bad)
                books(path)

    def test_compare_requires_matching_camera_and_clock(self):
        before, after = self.root / 'old save', self.root / 'new save'
        output = self.root / 'comparison.html'
        shot = 'square 0 0 0 90 0 12900\n'
        for folder in (before, after):
            folder.mkdir()
            (folder / 'square.png').touch()
            (folder / 'shots.txt').write_text(shot)
        for changed in (shot.replace('12900', '8600'), shot.replace('90 ', '45 ')):
            (after / 'shots.txt').write_text(changed)
            with self.assertRaises(ValueError):
                compare(before, after, output)
            self.assertFalse(output.exists())
        (after / 'shots.txt').write_text(shot)
        (after / 'distance.txt').write_text('24\n')
        with self.assertRaisesRegex(ValueError, 'render distance'):
            compare(before, after, output)
        (after / 'distance.txt').write_text('16\n')
        compare(before, after, output)
        self.assertIn('old%20save/square.png', output.read_text())
        with self.assertRaises(FileExistsError):
            compare(before, after, output)
