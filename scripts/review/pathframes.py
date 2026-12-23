"""Sample normalized review moves at integer frame indices."""
from math import remainder


def _curve(frames, values):
    """Monotone cubic Hermite segments with shared slopes at the keys."""
    widths = [b - a for a, b in zip(frames, frames[1:])]
    slopes = [(b - a) / h for a, b, h in zip(values, values[1:], widths)]
    tangents = [slopes[0]]
    for i in range(1, len(slopes)):
        a, b = slopes[i - 1], slopes[i]
        # Stop at a reversal or a hold. Otherwise use the weighted
        # harmonic mean (PCHIP) for unequal spacing between keys.
        u = widths[i - 1] + 2 * widths[i]
        v = 2 * widths[i - 1] + widths[i]
        tangents.append((u + v) / (u / a + v / b) if a * b > 0 else 0)
    tangents.append(slopes[-1])
    for i, h in enumerate(widths):
        a, b = values[i:i + 2]
        for j in range(h):
            t = j / h
            yield (a + (b - a) * t * t * (3 - 2 * t)
                   + h * t * (1 - t) * ((1 - t) * tangents[i] - t * tangents[i + 1]))
    yield values[-1]


def sample(row):
    """Return inclusive (x, y, z, unwrapped yaw, pitch) poses for one move."""
    header, *keys = row.splitlines()
    fields = header.split()
    last = int(fields[1]) - 1
    frames = [0]
    poses = [list(map(float, fields[3:8]))]
    for line in keys:
        marker, frame, *pose = line.split()
        if marker != '+' or len(pose) != 5 or not frames[-1] < int(frame) < last:
            raise ValueError(f'Invalid keyframe in {fields[0]}: {line}')
        frames.append(int(frame))
        poses.append(list(map(float, pose)))
    frames.append(last)
    poses.append(list(map(float, fields[8:])))
    for a, b in zip(poses, poses[1:]):
        b[3] = a[3] + remainder(b[3] - a[3], 360)
    if not keys:
        return [tuple(a + (b - a) * (i / last) for a, b in zip(*poses))
                for i in range(last + 1)]
    return list(zip(*(_curve(frames, values) for values in zip(*poses))))


def expand(shots, game):
    """Only keyed moves need a pose file. Plain moves stay linear in Java."""
    for name, row in shots.items():
        if len(row.splitlines()) > 1:
            with (game / f'{name}.poses').open('w') as out:
                for pose in sample(row):
                    print(*pose, file=out)
