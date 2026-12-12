"""Persistent test identities and immutable per-run timing snapshots."""

from __future__ import annotations

import csv
import io
import json
import math
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent / 'published' / 'scoreboards' / 'tests'
HISTORY_LIMIT = 8
RUN_LIMIT = 12
MAX_TEST_NAME_LENGTH = 80
CODES = {'passed': 'P', 'failed': 'F', 'ignored': 'I'}
STATUSES = {code: status for status, code in CODES.items()}
CATALOGUE = ['id', 'target', 'kind', 'name', 'active']
TIMINGS = ['test_id', 'microseconds', 'status']


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def validate(data: dict[str, Any]) -> None:
    require(isinstance(data['title'], str) and data['title'], 'missing scoreboard title')
    require(isinstance(data['metadata']['description'], str), 'invalid scoreboard description')
    seen = set()
    for test in data['tests']:
        key = test['id']
        require(key not in seen, f'duplicate test id: {key}')
        seen.add(key)
        name = test['name']
        require(bool(name and test['target'] and test['kind']), f'incomplete test: {key}')
        require('\n' not in key and '\r' not in key, f'multiline test identity: {key!r}')
        require(test['kind'] in ('nested', 'libtest'), f'invalid test kind: {key}')
        require(len(name) <= MAX_TEST_NAME_LENGTH, f'name exceeds {MAX_TEST_NAME_LENGTH} characters: {name}')
        require(key == f"{test['target']}::{name}", f'inconsistent test id: {key}')
        require(test['history'], f'missing timing history for {key}')
        for sample in test['history']:
            seconds = sample['seconds']
            require(math.isfinite(seconds) and seconds >= 0, f'invalid seconds for {key}')
            require(sample['status'] in CODES, f'invalid status for {key}')


def rows(path: Path, header: list[str]):
    with path.open(encoding='utf-8', newline='') as stream:
        reader = csv.reader(stream, strict=True)
        require(next(reader, None) == header, f'invalid header in {path}')
        for row in reader:
            require(len(row) == len(header), f'invalid record in {path}:{reader.line_num}')
            yield row


def timing_path(root: Path, number: int) -> Path:
    return root / 'timings' / f'{number:06d}.csv'


def load(root: Path) -> dict[str, Any]:
    # The run manifest uses the JSON subset of YAML so the static viewer
    # needs neither a YAML dependency nor a second copy of run metadata.
    data = json.loads((root / 'runs.yaml').read_text(encoding='utf-8'))
    require(data['format'] == 2 and data['metadata']['history_limit'] == HISTORY_LIMIT,
            'unsupported test scoreboard format')
    require(type(data['next_test_id']) is int and data['next_test_id'] > 0, 'invalid next test ID')
    require(isinstance(data['runs'], list), 'runs must be a list')
    catalogue = {}
    active = {}
    for raw, target, kind, name, enabled in rows(root / 'tests.csv', CATALOGUE):
        number = int(raw)
        require(0 < number < data['next_test_id'] and number not in catalogue, f'invalid test number: {raw}')
        require(enabled in ('0', '1'), f'invalid active flag for {raw}')
        catalogue[number] = (target, kind, name)
        if enabled == '1':
            active[number] = dict(id=f'{target}::{name}', target=target, name=name, kind=kind,
                                  number=number, history=[])
    members = {}
    previous = 0
    for run in data['runs']:
        number = run['id']
        require(type(number) is int and number > previous, 'run IDs must increase')
        previous = number
        if 'samples' not in run:
            continue
        path = timing_path(root, number)
        ids = set()
        for raw, micros, code in rows(path, TIMINGS):
            test_id = int(raw)
            require(test_id in catalogue and test_id not in ids, f'unknown or duplicate test {raw} in {path}')
            require(micros.isdecimal() and code in STATUSES, f'invalid timing for {raw} in {path}')
            ids.add(test_id)
            if test_id in active:
                active[test_id]['history'].append(dict(run=number, measured_at=run['measured_at'],
                                                       seconds=int(micros) / 1_000_000, status=STATUSES[code]))
        require(len(ids) == run['samples'], f'wrong sample count in {path}')
        members[number] = ids
    for test in active.values():
        history = test['history'] = test['history'][-HISTORY_LIMIT:]
        require(history, f"missing timing history for {test['id']}")
        test.update(history[-1], previous_seconds=history[-2]['seconds'] if len(history) > 1 else None)
    data.update(tests=list(active.values()), catalogue=catalogue, members=members)
    validate(data)
    return data


def csv_text(header: list[str], records) -> str:
    output = io.StringIO(newline='')
    writer = csv.writer(output, lineterminator='\n')
    writer.writerow(header)
    writer.writerows(records)
    return output.getvalue()


def publish(path: Path, text: str) -> None:
    temporary = path.with_suffix(path.suffix + '.tmp')
    temporary.write_text(text, encoding='utf-8', newline='')
    temporary.replace(path)


def save(root: Path, data: dict[str, Any]) -> None:
    validate(data)
    catalogue = data.setdefault('catalogue', {})
    members = data.setdefault('members', {})
    next_id = data.get('next_test_id', 1)
    active = set()
    retained = set()
    fresh = {}
    for test in data['tests']:
        if 'number' not in test:
            test['number'] = next_id
            next_id += 1
        number = test['number']
        active.add(number)
        catalogue[number] = (test['target'], test['kind'], test['name'])
        for sample in test['history']:
            run = sample['run']
            retained.add(run)
            if run not in members:
                fresh.setdefault(run, []).append((number, round(sample['seconds'] * 1_000_000),
                                                  CODES[sample['status']]))

    # A partial run can leave a test's last observations older than the
    # summary window. Expire a file only when no live history needs it.
    runs = data['runs']
    keep = retained | {run['id'] for run in runs[-RUN_LIMIT:]}
    summaries = []
    referenced = set(active)
    for run in runs:
        number = run['id']
        if number not in keep:
            continue
        if number in retained:
            if number in fresh:
                run['samples'] = len(fresh[number])
            else:
                referenced.update(members[number])
        else:
            run.pop('samples', None)
        summaries.append(run)
    manifest = {key: data[key] for key in ('format', 'title', 'metadata')}
    manifest.update(next_test_id=next_id, runs=summaries)
    encoded = json.dumps(manifest, ensure_ascii=False, indent=2, allow_nan=False) + '\n'
    records = [(key, *catalogue[key], int(key in active)) for key in sorted(referenced)]
    text = csv_text(CATALOGUE, records)
    (root / 'timings').mkdir(parents=True, exist_ok=True)
    for number, timings in fresh.items():
        path = timing_path(root, number)
        text_run = csv_text(TIMINGS, sorted(timings))
        if path.exists():
            require(path.read_text(encoding='utf-8') == text_run, f'refusing to overwrite {path}')
        else:
            publish(path, text_run)
    path = root / 'tests.csv'
    if not path.exists() or path.read_text(encoding='utf-8') != text:
        publish(path, text)
    publish(root / 'runs.yaml', encoded)
    for number in members.keys() - retained:
        timing_path(root, number).unlink()
