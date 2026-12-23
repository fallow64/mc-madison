#!/usr/bin/env python3
"""Write a local before/after viewer. Compare only matching positions, angles and clocks."""
import argparse
import json
import os
from pathlib import Path
from urllib.parse import quote

from capture import cameras

HERE = Path(__file__).resolve().parent


def distance(folder):
    setting = folder / 'distance.txt'
    # The camera used a fixed 16 chunks before this option was introduced.
    return int(setting.read_text()) if setting.is_file() else 16


def compare(before, after, output):
    if distance(before) != distance(after):
        raise ValueError('Capture both builds at the same render distance')
    left = cameras(before / 'shots.txt')
    right = cameras(after / 'shots.txt')
    views = []
    for name, shot in right.items():
        if name not in left or left[name].split()[1:] != shot.split()[1:]:
            raise ValueError(f'Missing or mismatched baseline for {name}')
        urls = []
        for folder in (before, after):
            image = (folder / f'{name}.png').resolve(strict=True)
            urls.append(quote(os.path.relpath(image, output.parent)))
        views.append([name, shot.split()[1:], *urls])
    template = (HERE / 'viewer.html').read_text()
    with output.open('x') as page:
        page.write(template.replace('/*VIEWS*/[]', json.dumps(views)))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('before', type=Path)
    parser.add_argument('after', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    compare(args.before, args.after, args.output)
