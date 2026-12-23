#!/usr/bin/env python3
"""Sample the rest of Madison, using coordinates instead of a list of attractions."""
import argparse
import array
import csv
import json
from math import atan2, ceil, degrees, dist, hypot
from pathlib import Path
import random
import struct
import sys

HERE = Path(__file__).resolve().parent


def past(paths):
    points = set()
    for p in paths:
        for line in p.read_text().splitlines():
            f = line.partition('#')[0].split()
            if not f:
                continue
            if len(f) == 13:
                points.update((round(float(f[i])), round(float(f[i+2]))) for i in (3, 8))
            elif len(f) in (5, 7, 11):
                k = 2 if f[0] == '+' else 1
                points.add((round(float(f[k])), round(float(f[k+2]))))
    with (HERE.parents[1] / 'assets/teleports.tsv').open() as f:
        points.update((int(r['x']), int(r['z'])) for r in csv.DictReader(f, delimiter='\t'))
    return sorted(points)


class Grid:
    def __init__(self, path):
        with path.open('rb') as f:
            self.x0, self.z0, self.width = struct.unpack('<iii', f.read(12))
            self.feet = array.array('H', f.read())
            if sys.byteorder != 'little':
                self.feet.byteswap()
        self.height, rem = divmod(len(self.feet), self.width)
        assert not rem

    def at(self, x, z):
        a, b = x-self.x0, z-self.z0
        if 0 <= a < self.width and 0 <= b < self.height:
            return self.feet[b*self.width+a] / 16
        return 0


def streets():
    samples = []
    for line in Path('data/ways.jsonl').read_text().splitlines():
        way = json.loads(line)
        t = way['tags']
        if t.get('highway') not in ('residential', 'primary', 'secondary', 'tertiary',
                                    'unclassified', 'living_street', 'pedestrian', 'cycleway') or not t.get('name'):
            continue
        for (x, z), (a, b) in zip(way['points'], way['points'][1:]):
            count = max(1, ceil(hypot(a-x, b-z)/15))
            samples.extend((x+(a-x)*i/count, z+(b-z)*i/count, t['name']) for i in range(count))
    return samples


def select(grid, history, count, rng):
    # Uniform random attempts across land. A minimum distance keeps the
    # busiest intersection from taking multiple places in the sample.
    used = set()
    rows = []
    for i in range(250000):
        x, z = rng.randrange(-1775, 1550), rng.randrange(-1500, 1550)
        if hypot(x, z) > 1540 and hypot(x+1380, z-230) > 380:
            continue
        # Omit entire high-attention districts too, even if a camera was
        # only pointed into them from outside the immediate footprint.
        if (-1700 < x < -1440 and 60 < z < 395
                or -380 < x < 622 and -276 < z < -172
                or -570 < x < -405 and -65 < z < 73
                or 600 < x < 905 and -346 < z < -49
                or 887 < x < 1210 and -222 < z < -119
                or 686 < x < 800 and -500 < z < -342
                or 926 < x < 1238 and 46 < z < 242):
            continue
        y = grid.at(x, z)
        if not 58 <= y <= 100 or any(dist((x, z), p) < 66 for p in history):
            continue
        if any(dist((x, z), q) < 74 for q in used):
            continue
        # A clear run directly ahead avoids staring at the nearest wall.
        rays = []
        for dx, dz in ((1,0), (-1,0), (0,1), (0,-1), (1,1), (1,-1), (-1,1), (-1,-1)):
            if all(abs(grid.at(x+dx*k, z+dz*k)-y) <= 1.5 for k in range(1, 7)):
                rays.append(degrees(atan2(-dx, dz)))
        if not rays:
            continue
        mode = len(rows) % 10
        if mode < 5:
            kind, lift, pitch = 'walk', 1.62, rng.choice((-6, -2, 2, 5, 8))
            yaw = rng.choice(rays) + rng.randrange(-28, 29)
        elif mode < 7:
            kind, lift, pitch = 'street', 7.5, rng.randrange(12, 27)
            yaw = rng.choice(rays) + rng.choice((-36, 36))
        else:
            kind, lift, pitch = 'roofs', rng.randrange(42, 65), rng.randrange(45, 66)
            yaw = rng.randrange(-180, 181)
        used.add((x,z))
        rows.append((x, z, y, lift, yaw, pitch, kind))
        if len(rows) == count:
            break
    if len(rows) != count:
        raise ValueError(f'Only found {len(rows)} sites with the required clearance')
    # Visit adjacent views together to keep the client loading few new chunks.
    last = (-1776, 0)
    while rows:
        r = min(rows, key=lambda q: dist(last, q[:2]))
        rows.remove(r)
        last = r[:2]
        yield r


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('grid', type=Path)
    ap.add_argument('output', type=Path)
    ap.add_argument('--exclude', type=Path, nargs='*', default=[])
    ap.add_argument('--seed', type=int, default=20261222)
    ap.add_argument('--count', type=int, default=400)
    args = ap.parse_args()
    history = past([*HERE.glob('*.txt'), *args.exclude])
    samples = streets()
    grid = Grid(args.grid)
    views = list(select(grid, history, args.count, random.Random(args.seed)))
    args.output.mkdir(parents=True, exist_ok=False)
    with (args.output / 'locations.tsv').open('w') as listing, (args.output / 'cameras.txt').open('w') as cams:
        tab = csv.writer(listing, delimiter='\t', lineterminator='\n')
        tab.writerow(('id', 'x', 'feet', 'z', 'view', 'near', 'offset_m', 'previous_m'))
        for i, (x, z, y, lift, yaw, pitch, kind) in enumerate(views, 1):
            site = f's{i:03d}'
            d, road = min((hypot(x-a, z-b), road) for a, b, road in samples)
            tab.writerow((site, x, y, z, kind, road, round(d), round(min(dist((x,z), p) for p in history))))
            print(site, x+.5, round(y+lift, 3), z+.5, round(yaw), pitch, 8550, file=cams)
    print(f'{len(views)} locations, {len(history)} previous camera and arrival positions excluded')


if __name__ == '__main__':
    main()
