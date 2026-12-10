#!/usr/bin/env python3
"""Export one pinned package's normal Terrane projection as a comparison snapshot."""

import argparse
import fcntl
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from projection_reference_capture import capture
from projection_reference_render import render_snapshot

ROOT = Path(__file__).resolve().parents[1]
AREA = 'projection-reference-interfaces'


def export(crate: str, terrane: str) -> Path:
    if not re.fullmatch(r'[A-Za-z0-9_-]+', crate):
        raise ValueError(f'not a Cargo package name: {crate!r}')
    subject = ROOT / 'compatibility' / AREA / crate
    if not (subject / 'subject.toml').is_file():
        raise ValueError(f'no reference subject for {crate!r}')
    output = ROOT / 'target' / AREA / crate
    output.mkdir(parents=True, exist_ok=True)
    snapshot = subject / 'actual.trn'
    with (output / '.export.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        inventory, provenance = capture(subject, output / 'package', terrane)
        raw = inventory.read_bytes()
        actual = (
            '# Comparison snapshot. Not a package or binding.\n\n'
            + render_snapshot(raw.decode('utf-8'), crate)
        ).encode('utf-8')
        provenance.update({
            'inventory-path': inventory.relative_to(output.resolve()).as_posix(),
            'inventory-sha256': hashlib.sha256(raw).hexdigest(),
            'actual-sha256': hashlib.sha256(actual).hexdigest(),
        })
        # Stage in the destination filesystems so both replacements are atomic.
        with tempfile.TemporaryDirectory(dir=subject) as subject_staging, \
                tempfile.TemporaryDirectory(dir=output) as output_staging:
            staged_actual = Path(subject_staging) / snapshot.name
            staged_actual.write_bytes(actual)
            staged_provenance = Path(output_staging) / 'provenance.json'
            staged_provenance.write_text(
                json.dumps(provenance, indent=2, sort_keys=True) + '\n', encoding='utf-8',
            )
            staged_provenance.replace(output / staged_provenance.name)
            staged_actual.replace(snapshot)
    return snapshot


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('crate', help='package directory under compatibility/projection-reference-interfaces')
    parser.add_argument('--terrane', default='terrane', help='Terrane CLI executable (default: terrane on PATH)')
    args = parser.parse_args()
    try:
        print(export(args.crate, args.terrane))
    except (OSError, ValueError, subprocess.CalledProcessError, RuntimeError) as error:
        print(f'projection export failed: {error}', file=sys.stderr)
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
