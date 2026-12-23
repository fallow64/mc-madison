#!/usr/bin/env python3
"""Capture a set of Minecraft Java 26.3 views using Prism's local Fabric installation."""
import argparse
import csv
import json
import math
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tempfile
import zipfile

HERE = Path(__file__).resolve().parent


def valid_pose(fields):
    return (all(re.fullmatch(r'[+-]?[0-9]+(?:\.[0-9]+)?', v)
                and math.isfinite(float(v)) for v in fields)
            and abs(float(fields[4])) <= 90)


def add_shot(shots, fields, source):
    name = fields[0]
    if (len(fields) != 7 or not re.fullmatch(r'[a-z0-9_-]+', name)
            or name in shots or not valid_pose(fields[1:6])
            or not re.fullmatch(r'[0-9]+', fields[6])
            or not 0 <= int(fields[6]) < 24000):
        raise ValueError(f'Invalid or duplicate camera at {source}')
    shots[name] = ' '.join(fields)


def rows(path):
    for number, line in enumerate(path.read_text().splitlines(), 1):
        fields = line.partition('#')[0].split()
        if fields:
            yield fields, f'{path}:{number}'


def cameras(path):
    shots = {}
    for fields, source in rows(path):
        add_shot(shots, fields, source)
    if not shots:
        raise ValueError('Empty camera list')
    return shots


def moves(path):
    """One PNG per sampled pose, including both endpoints."""
    shots = {}
    last_frame = 0
    for fields, source in rows(path):
        if fields[0] == '+':
            if (not shots or len(fields) != 7 or not re.fullmatch(r'[0-9]{1,4}', fields[1])
                    or not last_frame < int(fields[1]) < frames - 1
                    or not valid_pose(fields[2:])):
                raise ValueError(f'Invalid intermediate camera at {source}')
            last_frame = int(fields[1])
            shots[name] += '\n' + ' '.join(fields)
            continue
        name = fields[0]
        if (len(fields) != 13 or not re.fullmatch(r'[a-z0-9_-]+', name) or name in shots
                or not re.fullmatch(r'[0-9]+', fields[1]) or not 2 <= int(fields[1]) <= 9999
                or not re.fullmatch(r'[0-9]+', fields[2]) or not 0 <= int(fields[2]) < 24000
                or not valid_pose(fields[3:8]) or not valid_pose(fields[8:13])):
            raise ValueError(f'Invalid or duplicate move at {source}')
        shots[name] = ' '.join(fields)
        frames, last_frame = int(fields[1]), 0
    if not shots:
        raise ValueError('Empty move list')
    return shots


def frame_names(shots):
    for name, row in shots.items():
        for i in range(int(row.split()[1])):
            yield f'{name}-{i:04d}'


def books(path):
    """Queue each shelf once and record both page views for compare.py."""
    views = {'north': (0, -3, 0), 'east': (3, 0, 90),
             'south': (0, 3, 180), 'west': (-3, 0, -90)}
    shots, targets = {}, {}
    seen = set()
    for fields, source in rows(path):
        if (len(fields) != 5 or fields[4] not in views
                or not all(re.fullmatch(r'[+-]?[0-9]+', v) for v in fields[1:4])):
            raise ValueError(f'Invalid shelf at {source}')
        name, facing = fields[0], fields[4]
        x, y, z = map(int, fields[1:4])
        if (x, y, z) in seen or not (abs(x) < 30000000 and -64 <= y < 320 and abs(z) < 30000000):
            raise ValueError(f'Invalid or duplicate shelf position at {source}')
        seen.add((x, y, z))
        dx, dz, yaw = views[facing]
        for stem in (name, name + '-page2'):
            add_shot(shots, [stem, str(x + dx + .5), str(y + .57), str(z + dz + .5),
                             str(yaw), '8', '8600'], source)
        targets[name] = f'{x} {y} {z} {facing}'
    if not targets:
        raise ValueError('Empty book list')
    return shots, targets


def atlas(world, times):
    """The teleport catalogue stores integer foot positions, not camera eyes."""
    shots = {}
    with (world / 'madison/places.tsv').open() as entries:
        for place in csv.DictReader(entries, delimiter='\t'):
            stop = re.sub('[^a-z0-9]+', '-', place['name'].lower()).strip('-')
            x, y, z = (int(place[axis]) for axis in 'xyz')
            for ticks in times:
                name = f'{stop}-{ticks}'
                add_shot(shots, [name, str(x + .5), str(y + 1.62), str(z + .5),
                                 place['yaw'], place['pitch'], str(ticks)], name)
    if not shots:
        raise ValueError('Empty atlas')
    return shots


def libraries(prism, components):
    os_name = 'osx-arm64' if platform.machine() == 'arm64' else 'osx'
    jars = []
    for uid in ['net.fabricmc.fabric-loader', 'org.lwjgl3', 'net.minecraft']:
        metadata = prism / 'meta' / uid / (components[uid] + '.json')
        package = json.loads(metadata.read_text())
        for lib in package['libraries'] + ([package['mainJar']] if 'mainJar' in package else []):
            if 'rules' in lib and not any(r['action'] == 'allow' and r['os']['name'] == os_name
                                          for r in lib['rules']):
                continue
            group, artifact, version, *classifier = lib['name'].split(':')
            filename = '-'.join([artifact, version, *classifier]) + '.jar'
            jar = prism / 'libraries' / group.replace('.', '/') / artifact / version / filename
            jars.append(str(jar.resolve(strict=True)))
    return ':'.join(jars), package['assetIndex']['id']


def client(game, prism, instance, moving=False, compact=False):
    profile = prism / 'instances' / instance
    components = json.loads((profile / 'mmc-pack.json').read_text())['components']
    versions = {part['uid']: part['version'] for part in components}
    if versions['net.minecraft'] != '26.3':
        raise ValueError('Select a Minecraft 26.3 Fabric instance')
    cp, index = libraries(prism, versions)
    java = prism / 'java/java-runtime-epsilon/bin'
    mods = game / 'mods'
    mods.mkdir()
    api, = (profile / 'minecraft/mods').glob('fabric-api-[0-9]*.jar')
    shutil.copy2(api, mods)
    with zipfile.ZipFile(api) as archive:
        for item in archive.namelist():
            if item.startswith('META-INF/jars/') and item.endswith('.jar'):
                archive.extract(item, game)
    classes = game / 'classes'
    camera = 'MoveCamera' if moving else 'Camera'
    mixins = ['HiddenWindow', 'Lens', 'Frame'] if moving else ['HiddenWindow']
    sources = [HERE / (name + '.java') for name in [camera, *mixins]]
    subprocess.run([java / 'javac', '--release', '25', '-proc:none', '-cp',
                    cp + ':META-INF/jars/*', '-d', classes, *sources],
                   cwd=game, check=True)
    with zipfile.ZipFile(mods / 'camera.jar', 'w') as mod:
        mod.writestr('fabric.mod.json', json.dumps({
            'schemaVersion': 1, 'id': 'madison_camera', 'version': '1.0.0',
            'mixins': ['camera.mixins.json'], 'environment': 'client', 'entrypoints': {'client': ['review.' + camera]}}))
        mod.writestr('camera.mixins.json', json.dumps({
            'required': True, 'package': 'review.mixin', 'client': mixins,
            'compatibilityLevel': 'JAVA_25', 'minVersion': '0.8'}))
        for path in classes.rglob('*.class'):
            mod.write(path, path.relative_to(classes))
    width, height = ('640', '360') if moving or compact else ('1280', '720')
    return [java / 'java', '-XstartOnFirstThread', '-Xmx4G', '-Dapple.awt.UIElement=true', '--enable-native-access=ALL-UNNAMED',
            '-cp', cp, 'net.fabricmc.loader.impl.launch.knot.KnotClient',
            '--username', 'Review', '--version', '26.3', '--gameDir', game,
            '--assetsDir', prism / 'assets', '--assetIndex', index, '--accessToken', '0',
            '--uuid', '00000000000040008000000000000001', '--width', width, '--height', height,
            '--quickPlaySingleplayer', 'Review']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('world', type=Path)
    parser.add_argument('output', type=Path)
    views = parser.add_mutually_exclusive_group()
    views.add_argument('--cameras', type=Path, default=HERE / 'cameras.txt')
    views.add_argument('--moves', type=Path, help='capture numbered PNG sequences between eye positions')
    views.add_argument('--books', type=Path, help='check reading shelves and capture both pages')
    views.add_argument('--atlas', metavar='TICKS', type=int, nargs='+',
                       help='capture every teleport destination at each clock setting')
    parser.add_argument('--instance', default='26.3 Fabric')
    parser.add_argument('--render-distance', type=int, choices=range(2, 33), default=16,
                        metavar='CHUNKS', help='view distance in the temporary client (2–32, default 16)')
    parser.add_argument('--survey', action='store_true',
                        help='shorter settling time for large nearby still surveys, with renderer checks')
    parser.add_argument('--compact', action='store_true', help='use the smaller movie window for stills')
    parser.add_argument('--prism', type=Path,
                        default=Path.home() / 'Library/Application Support/PrismLauncher')
    args = parser.parse_args()
    if not (args.world / 'level.dat').is_file() or args.output.resolve().is_relative_to(args.world.resolve()):
        parser.error('Supply an existing save and a fresh output directory outside it')
    if platform.system() != 'Darwin':
        parser.error('This launcher uses the macOS Prism runtime')
    if args.survey and (args.books or args.moves):
        parser.error('--survey applies only to still images')
    if args.moves:
        shots = moves(args.moves)
        queue = [row.partition('\n')[0] for row in shots.values()]
    elif args.books:
        shots, targets = books(args.books)
        queue = [shots[name] + ' ' + target for name, target in targets.items()]
    else:
        shots = atlas(args.world, args.atlas) if args.atlas else cameras(args.cameras)
        queue = shots.values()
    if args.output.exists():
        parser.error('Choose a fresh output directory')
    with tempfile.TemporaryDirectory(prefix='madison-') as temp:
        game = Path(temp)
        command = client(game, args.prism.resolve(), args.instance, moving=bool(args.moves), compact=args.compact)
        if args.survey:
            command.insert(1, '-Dmadison.survey=true')
        args.output.mkdir(parents=True)
        shutil.copytree(args.world, game / 'saves/Review')
        (game / 'shots.txt').write_text('\n'.join(queue) + '\n')
        if args.moves:
            from pathframes import expand
            expand(shots, game)
        manifest = 'moves.txt' if args.moves else 'shots.txt'
        (args.output / manifest).write_text('\n'.join(shots.values()) + '\n')
        (args.output / 'distance.txt').write_text(f'{args.render_distance}\n')
        expected = list(frame_names(shots)) if args.moves else shots
        timeout = 120 + 25 * len(shots)
        if args.moves:
            timeout += len(expected) * 0.5
        (game / 'options.txt').write_text(f"""version:5023
onboardAccessibility:false
tutorialStep:none
pauseOnLostFocus:false
soundCategory_master:0.0
renderDistance:{args.render_distance}
simulationDistance:6
chunkSectionFadeInTime:0.0
gamma:0.5
""" + ('maxFps:30\nbobView:false\n' if args.moves else 'maxFps:60\n'))
        with (args.output / 'client.log').open('w') as log:
            try:
                subprocess.run(command, cwd=game, stdout=log, stderr=subprocess.STDOUT,
                               env=dict(os.environ, SDL_MAC_BACKGROUND_APP='1',
                                        SDL_WINDOW_ACTIVATE_WHEN_SHOWN='0'),
                               timeout=timeout, check=True)
            except subprocess.SubprocessError:
                parser.error(f'Capture failed. Check {log.name}')
            finally:
                for path in (game / 'screenshots').glob('*.png'):
                    shutil.copyfile(path, args.output / path.name)
        checks = {}
        for line in (args.output / 'client.log').read_text(errors='replace').splitlines():
            if 'Still rendering at capture:' in line:
                print('Check distant terrain in', line.split()[-1])
            if args.books and 'BOOK_CHECK {' in line:
                result = json.loads(line.split('BOOK_CHECK ', 1)[1])
                checks[result['shot']] = result
        if args.books:
            (args.output / 'books.json').write_text(json.dumps(checks, indent=2, ensure_ascii=False))
            bad = [name for name in targets if not checks.get(name, {}).get('ok')]
            if bad:
                parser.error(f'Invalid or missing books: {bad}. Check {log.name}')
        missing = [name for name in expected if not (args.output / (name + '.png')).is_file()]
        if missing:
            parser.error(f'Missing captures: {missing}. Check {log.name}')
        print(f'Saved {len(expected)} views to {args.output}')


if __name__ == '__main__':
    main()
