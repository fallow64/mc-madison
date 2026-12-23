#!/usr/bin/env python3
"""Encode one walking capture, or two frame-locked takes side by side."""
import argparse
from pathlib import Path
import subprocess
import tempfile

from capture import frame_names, moves
from compare import distance


def sequence(after, before=None):
    """Check framing and order. Filenames alone lose the original shot order."""
    shots = moves(after / 'moves.txt')
    if before:
        if list(moves(before / 'moves.txt').items()) != list(shots.items()):
            raise ValueError('Capture both builds with the same moves, in the same order')
        if distance(before) != distance(after):
            raise ValueError('Capture both builds at the same render distance')
    for stem in frame_names(shots):
        for folder in ([before, after] if before else [after]):
            yield (folder / (stem + '.png')).resolve(strict=True)


def encode(after, output, fps, before=None):
    paths = list(sequence(after, before))
    if output.exists():
        raise FileExistsError(output)
    # Every two consecutive frames are the identical pose in the old and
    # new saves. Tile them into one video so scrubbing cannot cause drift.
    rate = fps * (2 if before else 1)
    command = ['ffmpeg', '-nostdin', '-hide_banner', '-loglevel', 'error',
               '-f', 'image2pipe', '-framerate', str(rate), '-vcodec', 'png',
               '-threads', '2', '-i', 'pipe:0']
    if before:
        command.extend(['-vf', 'tile=2x1:nb_frames=2'])
    with tempfile.TemporaryDirectory(dir=output.parent) as temp:
        movie = Path(temp) / 'walk.mp4'
        command.extend(['-an', '-c:v', 'libx264', '-threads', '3', '-crf', '16',
                        '-preset', 'veryfast', '-pix_fmt', 'yuv420p',
                        '-movflags', '+faststart', str(movie)])
        with subprocess.Popen(command, stdin=subprocess.PIPE) as encoder:
            for path in paths:
                encoder.stdin.write(path.read_bytes())
            encoder.stdin.close()
            if encoder.wait():
                raise RuntimeError('FFmpeg could not encode the walk')
        movie.rename(output)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('after', type=Path, help='capture directory containing moves.txt')
    parser.add_argument('output', type=Path, help='new MP4 path')
    parser.add_argument('--before', type=Path, help='matching earlier take for the left side')
    parser.add_argument('--fps', type=int, default=24, choices=range(1, 121), metavar='FPS')
    args = parser.parse_args()
    encode(args.after, args.output, args.fps, args.before)
