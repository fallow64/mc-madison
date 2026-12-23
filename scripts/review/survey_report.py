#!/usr/bin/env python3
"""Join independent field notes to an offline, georeferenced camera survey."""
import csv
import json
from pathlib import Path
import sys
from capture import cameras


def read(files):
    result = {}
    for path in files:
        with path.open() as f:
            for key, priority, topic, note, idea in csv.reader(f, delimiter='\t'):
                if key in result or priority not in ['high', 'medium', 'low', 'ok', 'retake']:
                    raise ValueError(f'Check {key} in {path}')
                result[key] = [priority, topic, note, idea]
    return result


def report(d):
    notes = read(sorted((d / 'checks').glob('r[0-9][0-9].tsv')))
    edits = read((d / 'checks').glob('editor.tsv'))
    if not set(edits).issubset(notes):
        raise ValueError('Unknown review ID')
    notes.update(edits)
    alt = read((d / 'checks').glob('alternates.tsv'))
    status_file = d / 'checks/status.tsv'
    status = {}
    if status_file.is_file():
        with status_file.open() as f:
            status = dict(csv.reader(f, delimiter='\t'))
    shots = cameras(d / 'client/shots.txt')
    updates = cameras(d / 'revisit/shots.txt') if (d / 'revisit/shots.txt').exists() else {}
    if updates and (d / 'revisit/distance.txt').read_text() != (d / 'client/distance.txt').read_text():
        raise ValueError('Check view distances')
    if status and set(status) != set(updates):
        raise ValueError('Check follow-up coverage')
    if set(notes) != set(shots) or not set(alt).issubset(notes):
        raise ValueError('Check review coverage')
    with (d / 'list/locations.tsv').open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    if list(shots) != [r['id'] for r in rows]:
        raise ValueError('Missing or duplicate survey points')
    for r in rows:
        n = r['id']
        r['pose'] = shots[n].split()[1:6]
        second = n in alt
        r['extra'] = second
        if second:
            r['original'] = notes[n]
            if notes[n][0] == 'retake' or notes[n][1] == 'render':
                notes[n] = alt[n]
                # A second view can also be taken at eye level.
                r['view'] = 'alternate'
            else:
                r['other'] = alt[n]
        r['priority'], r['topic'], r['note'], r['idea'] = notes[n]
        if r['priority'] == 'retake':
            raise ValueError(f'Retake still needed at {n}')
        r['revisited'] = n in updates
        r['status'] = status.get(n, '')
        if n in updates and shots[n] != updates[n]:
            raise ValueError(f'Camera mismatch at {n}')
        for folder, needed in [('client', True), ('retakes', second), ('revisit', n in updates)]:
            if needed and not (d / folder / (n+'.png')).is_file():
                raise FileNotFoundError(f'{folder}/{n}.png')
    columns = ['id','near','x','feet','z','view','priority','topic','note','idea','revisited','status']
    with (d / 'notes.tsv').open('w') as f:
        w = csv.DictWriter(f, fieldnames=columns, delimiter='\t', extrasaction='ignore')
        w.writeheader()
        w.writerows(rows)
    page = Path(__file__).with_name('survey.html').read_text()
    (d / 'index.html').write_text(page.replace('/*DATA*/[]', json.dumps(rows).replace('</', '<\\/')))
    print(len(rows), 'places,', len(alt), 'extra views,', len(updates), 'comparisons')


if __name__ == '__main__':
    report(Path(sys.argv[1]))
