#!/usr/bin/env python3
"""Account for compiler conformance inputs and exercise the standalone Rust producer.

This is a surface discovery report, not a compiler parity score. It never runs a
Terrane fixture, Cargo build script, or procedural macro. See ../CORPUS.md.
"""

import argparse
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import tempfile
import tomllib

import yaml

from corpus_inputs import inventory

ROOT = Path(__file__).resolve().parents[3]
DEFAULT_OUTPUT = ROOT / 'target/terrane-interface-ir/compiler-corpus'


def invocation(manifest, features, defaults):
    """Reconstruct only a standalone Rust lib; don't guess missing Cargo inputs."""
    spec = tomllib.loads(manifest.read_text())
    pkg, lib = spec['package'], spec.get('lib', {})
    if ('workspace' in pkg or 'workspace' in spec and spec['workspace'].get('dependencies')
            or any(isinstance(v, dict) and 'workspace' in v for v in pkg.values())):
        return None, 'requires Cargo workspace inheritance'
    def cargo_deps(table):
        return any(table.get(k) for k in ('dependencies', 'build-dependencies'))
    if cargo_deps(spec) or any(cargo_deps(t) for t in spec.get('target', {}).values()):
        return None, 'requires Cargo dependency resolution'
    if pkg.get('autolib') is False and 'lib' not in spec:
        return None, 'library auto-discovery disabled and no explicit library target'
    if lib.get('proc-macro') or lib.get('crate-type', ['lib']) not in (['lib'], ['rlib']):
        return None, 'requires non-library target'
    if pkg.get('build', (manifest.parent / 'build.rs').is_file()):
        return None, 'requires build script'
    declared = spec.get('features', {})
    pending = set(features)
    if defaults and 'default' in declared:
        pending.add('default')
    selected = set()
    while pending:
        f = pending.pop()
        if f not in declared:
            return None, f'requires unresolved Cargo feature: {f}'
        selected.add(f)
        pending.update(set(declared[f]) - selected)
    name = lib.get('name', pkg['name'].replace('-', '_'))
    src = (manifest.parent / lib.get('path', 'src/lib.rs')).resolve()
    if not src.is_relative_to(manifest.parent.resolve()) or not src.is_file():
        return None, 'no standalone library source inside fixture'
    args = ['rustdoc', '+nightly-2026-10-02', '--edition', str(pkg.get('edition', '2015')),
            '--crate-type', 'lib', '--crate-name', name, '-Z', 'unstable-options', '--output-format', 'json']
    for f in sorted(selected):
        args.extend(['--cfg', f'feature="{f}"'])
    return (args, src, name), None


def capture(key, case_ids, exe):
    path, features, defaults, alias, target = key
    report = {'manifest': path, 'features': list(features), 'default-features': defaults,
              'namespace': f'deps/{alias}', 'target': target or 'host', 'cases': sorted(case_ids)}
    if target:
        return dict(report, status='not-exercised', reason='target-specific Cargo dependency')
    cmd, skip = invocation(ROOT / path, features, defaults)
    if skip:
        return dict(report, status='not-exercised', reason=skip)
    args, src, name = cmd
    with tempfile.TemporaryDirectory() as directory:
        doc = subprocess.run([*args, '-o', directory, src], capture_output=True, text=True)
        if doc.returncode:
            return dict(report, status='rustdoc-error', reason=doc.stderr.replace(directory, '$TMP').replace(str(ROOT) + '/', '').rstrip())
        result = subprocess.run([exe, 'from-rustdoc', Path(directory) / f'{name}.json',
                                 report['namespace'], '--allow-gaps'], capture_output=True, text=True)
    if result.returncode:
        return dict(report, status='converter-error', reason=result.stderr.strip())
    ir = yaml.load(result.stdout, Loader=yaml.BaseLoader)
    gaps = yaml.load(result.stderr, Loader=yaml.BaseLoader) or []
    return dict(report, status='exercised', declarations=sum(len(ns.get('declarations', {})) for ns in ir['namespaces'].values()), gaps=gaps)


def dump(file, value):
    file.write_text(yaml.safe_dump(value, sort_keys=False, allow_unicode=True))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=DEFAULT_OUTPUT)
    parser.add_argument('--converter', type=Path, default=ROOT / 'target/debug/terrane-interface-ir')
    args = parser.parse_args()
    cases = inventory(ROOT)
    work = defaultdict(set)
    for case in cases:
        for dep in case['dependencies']:
            if dep['status'] == 'resolved':
                config = dep['config'] if isinstance(dep['config'], dict) else {}
                key = (dep['cargo_manifest'], tuple(sorted(dep['features'])), config.get('default-features', True), dep['alias'], config.get('target', ''))
                work[key].add(case['id'])
    with ThreadPoolExecutor(max_workers=4) as pool:
        runs = list(pool.map(lambda k: capture(k, work[k], args.converter), sorted(work)))
    groups = defaultdict(list)
    for run in runs:
        for gap in run.get('gaps', []):
            groups[gap['reason']].append({'manifest': run['manifest'], 'path': gap['path'], 'cases': run['cases']})
    reasons = [{'reason': reason, 'records': len(records), 'manifests': len({r['manifest'] for r in records}),
                'cases-referencing-fixtures': len({c for r in records for c in r['cases']}), 'occurrences': records}
               for reason, records in sorted(groups.items(), key=lambda kv: (-len(kv[1]), kv[0]))]
    summary = {'cases-indexed': len(cases), 'cases-declaring-native-dependencies': sum(bool(c['dependencies']) for c in cases),
               'cases-with-discovery-errors': sum(bool(c['errors']) for c in cases),
               'direct-input-status': dict(Counter(d['status'] for c in cases for d in c['dependencies'])),
               'configuration-status': dict(Counter(r['status'] for r in runs)), 'reported-gap-records': sum(r['records'] for r in reasons)}
    args.output.mkdir(parents=True, exist_ok=True)
    for name, data in [('cases', cases), ('configurations', runs), ('gap-reasons', reasons), ('summary', summary)]:
        dump(args.output / f'{name}.yaml', data)
    print(yaml.safe_dump(summary, sort_keys=False), end='')
    print(args.output)
    return int(any(r['status'] in ('rustdoc-error', 'converter-error') for r in runs))


if __name__ == '__main__':
    raise SystemExit(main())
