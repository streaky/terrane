#!/usr/bin/env python3
"""Compare fixed and shared native build budgets on isolated CLI test workloads."""
from __future__ import annotations

import argparse
from concurrent.futures import ThreadPoolExecutor, wait
from contextlib import ExitStack, suppress
import json
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import sys
import tempfile
import time

from native_build_budget import BuildBudget

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / 'temp-files'

# Match debugger_cli.rs and shared_cache.rs. The warm wave uses new projects,
# never previously published application binaries.
SCALAR = """namespace debugger

function main;
  small = 41
  wide = 9223372036854775808
  big = 170141183460469231731687303715884105728
  text = 'hello'
  small = small + 1
  print; small
"""

# Count compilation units, not rustc version/target queries. Each short write
# appends a complete crate name even when several compilers start together.
COUNTER = '''#!/bin/sh
case " $* " in
    *' --out-dir '*)
        if [ "$2" = --crate-name ]; then
            printf '%s\\n' "$3" >> "$TERRANE_COMPILE_LOG" || exit 1
        fi ;;
esac
exec "$@"
'''


def parse_budget(text):
    match = re.fullmatch(r'([1-9][0-9]*)([x@])([1-9][0-9]*)', text)
    if not match:
        raise argparse.ArgumentTypeError('expected builds x jobs (2x8) or builds @ shared jobs (2@8)')
    builds, mode, jobs = match.groups()
    key = 'CARGO_BUILD_JOBS' if mode == 'x' else 'TERRANE_TEST_BUILD_JOBS'
    try:
        return BuildBudget.from_environment({'TERRANE_TEST_BUILDS': builds, key: jobs})
    except ValueError as error:
        raise argparse.ArgumentTypeError(str(error)) from error


def build_cli(jobs):
    output = subprocess.check_output([
        'cargo', 'build', '--frozen', '-p', 'terrane-cli', '--bin', 'terrane',
        '--jobs', jobs, '--message-format=json-render-diagnostics',
    ], cwd=ROOT)
    for line in output.splitlines():
        event = json.loads(line)
        if event['reason'] == 'compiler-artifact' and event['target']['name'] == 'terrane' and event['executable']:
            return Path(event['executable'])
    raise ValueError('Cargo did not report a Terrane executable')


def environment(root):
    # Keep the installed toolchains and offline registry, but not a parent
    # jobserver, shared target, compiler cache wrapper, or Terrane test run.
    excluded = {'CARGO_MAKEFLAGS', 'MAKEFLAGS', 'MFLAGS', 'CARGO_BUILD_JOBS',
                'CARGO_TARGET_DIR', 'CARGO_BUILD_BUILD_DIR'}
    env = {k: v for k, v in os.environ.items() if k not in excluded and not k.startswith('TERRANE_')}
    for key, directory in [('CARGO_HOME', '.cargo'), ('RUSTUP_HOME', '.rustup')]:
        env[key] = str(Path(env.get(key, Path.home() / directory)).resolve())
    wrapper = root / 'count-rustc'
    wrapper.write_text(COUNTER)
    wrapper.chmod(0o700)
    return dict(env, HOME=str(root), XDG_CONFIG_HOME=str(root / '.config'),
                TERRANE_CACHE_DIR=str(root / 'cache'), CARGO_NET_OFFLINE='true',
                RUSTC_WRAPPER=str(wrapper), RUSTC_WORKSPACE_WRAPPER='',
                TERRANE_COMPILE_LOG=str(root / 'compiles'))


def prepare(project, workload, index):
    project.mkdir(parents=True)
    if workload == 'debug':
        source = project / 'scalar.trn'
        source.write_text(SCALAR)
        return ['debug', '--build-only', source]
    (project / 'src').mkdir()
    (project / 'package.toml').write_text("package = 'app'\n[namespaces]\napp = 'src'\n")
    (project / 'src/main.trn').write_text(f'namespace app\nfunction main;\n    print; {100 + index}\n')
    return ['run', project]


def verify(workload, index, stdout):
    if workload == 'debug':
        artifact = json.loads(stdout)
        provenance = json.loads(Path(artifact['terraneProvenance']).read_bytes())
        if provenance['artifact_profile'] != 'terrane-debug-v1':
            raise ValueError('wrong debugger artifact profile')
        stdout = subprocess.check_output([artifact['program']], timeout=15)
        expected = b'42\n'
    else:
        expected = f'{100 + index}\n'.encode()
    if stdout != expected:
        raise ValueError(f'{workload} worker {index}: expected {expected!r}, got {stdout!r}')


def native_usage(directory):
    seen = set()
    size = 0
    for parent, _, files in os.walk(directory):
        for name in files:
            stat = os.lstat(os.path.join(parent, name))
            key = stat.st_dev, stat.st_ino
            if key not in seen:
                seen.add(key)
                size += stat.st_blocks * 512
    return size


def linkers(sessions):
    count = 0
    for pid in os.listdir('/proc'):
        if pid.isdecimal():
            with suppress(ProcessLookupError, FileNotFoundError, PermissionError):
                if os.getsid(int(pid)) in sessions:
                    with open(f'/proc/{pid}/comm', 'rb') as name:
                        count += name.read().strip() == b'rust-lld'
    return count


def cancel(process):
    if process.returncode is None:
        with suppress(ProcessLookupError):
            os.killpg(process.pid, signal.SIGKILL)


def child_cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def measure(cli, root, env, budget, workload, phase, workers):
    commands = [prepare(root / phase / str(i), workload, i) for i in range(workers)]
    counts = root / 'compiles'
    counts.write_bytes(b'')
    with budget.session() as settings, ThreadPoolExecutor(workers) as readers, ExitStack() as cleanup:
        child_env = {**env, **settings}
        requests = []
        cpu = child_cpu()
        start = time.perf_counter()
        for args in commands:
            process = subprocess.Popen([cli, *args], cwd=root, env=child_env, start_new_session=True,
                                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            cleanup.callback(cancel, process)
            requests.append((process, readers.submit(process.communicate)))
        sessions = {process.pid for process, _ in requests}
        pending = [result for _, result in requests]
        peak = 0
        while pending:
            peak = max(peak, linkers(sessions))
            _, pending = wait(pending, timeout=0.02)
            if time.perf_counter() - start > 600:
                raise TimeoutError(f'{workload} {phase} exceeded ten minutes')
        elapsed = time.perf_counter() - start
        cpu = child_cpu() - cpu
    for i, (process, result) in enumerate(requests):
        stdout, stderr = result.result()
        if process.returncode or b'warning:' in stderr:
            raise ValueError(f'{workload} worker {i} (exit {process.returncode}): {stderr.decode(errors="replace")}')
        verify(workload, i, stdout)
    compiles = counts.read_text().splitlines()
    if sum(name.startswith('terrane_program_') for name in compiles) != workers:
        raise ValueError(f'{workload} {phase}: expected one native application compilation per request')
    native = root / 'cache/terrane-v1/native'
    return dict(workload=workload, phase=phase, wall_s=round(elapsed, 3), cpu_s=round(cpu, 3),
                dependencies=len(compiles) - workers, native_bytes=native_usage(native),
                lanes=sum(path.is_dir() for path in native.iterdir()), peak_rust_lld=peak)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('budgets', nargs='*', type=parse_budget, metavar='BUDGET',
                        help='e.g. 2x8 (eight jobs each) or 2@8 (eight shared); defaults to both modes sized for this host')
    parser.add_argument('--workers', type=int, choices=range(1, 9), default=8, help='requests per wave (default: 8)')
    parser.add_argument('--repeat', type=int, default=1, help='fresh trials, alternating budget order')
    parser.add_argument('--json', action='store_true', help='emit the individual samples as JSON')
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error('--repeat must be positive')
    default = BuildBudget.from_environment({})
    budgets = args.budgets or [default, BuildBudget.from_environment({'TERRANE_TEST_BUILD_JOBS': default.cargo_build_jobs})]
    cli = build_cli(default.cargo_build_jobs)
    version = subprocess.check_output([cli, '--version'], text=True).strip()
    SCRATCH.mkdir(exist_ok=True)
    samples = []
    if not args.json:
        print(f'{version}\n{args.workers} requests per wave; x = jobs each, @ = shared jobs')
        print('Trial  Budget  Workload  Cache    Wall s    CPU s   Deps   Native MiB  Lanes  Peak lld', flush=True)
    for trial in range(1, args.repeat + 1):
        for budget in budgets if trial % 2 else reversed(budgets):
            mode = f'@{budget.shared_jobs}' if budget.shared_jobs else f'x{budget.cargo_build_jobs}'
            label = f'{budget.native_builds}{mode}'
            for workload in ('debug', 'apps'):
                with tempfile.TemporaryDirectory(dir=SCRATCH, prefix='build-comparison-') as directory:
                    root = Path(directory)
                    env = environment(root)
                    for phase in ('cold', 'warm'):
                        row = measure(cli, root, env, budget, workload, phase, args.workers)
                        if args.json:
                            samples.append(dict(trial=trial, budget=label, **row))
                        else:
                            print(f"{trial:5}  {label:6}  {workload:8}  {phase:5}  {row['wall_s']:8.3f}  "
                                  f"{row['cpu_s']:7.2f}  {row['dependencies']:5}  {row['native_bytes'] / 2**20:11.1f}  "
                                  f"{row['lanes']:5}  {row['peak_rust_lld']:8}", flush=True)
    if args.json:
        print(json.dumps(dict(compiler=version, workers=args.workers, samples=samples), indent=2))


if __name__ == '__main__':
    try:
        main()
    except (OSError, KeyError, ValueError, subprocess.SubprocessError) as error:
        sys.exit(f'compare-test-builds: {error}')
