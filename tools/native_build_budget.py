"""Run-local admission and Cargo job sharing for the Rust test drivers."""
from __future__ import annotations

from array import array
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, ExitStack
import fcntl
import os
from pathlib import Path
import select
import socket
import sys
import tempfile
import termios
from typing import NamedTuple

DEFAULT_JOBS = 8


def _positive(environment, name, default):
    value = environment.get(name)
    if value is None:
        return default
    if not value.isascii() or not value.isdecimal() or int(value) < 1:
        raise ValueError(f"{name} must be a positive integer")
    return int(value)


class BuildBudget(NamedTuple):
    native_builds: int
    shared_jobs: int | None
    cargo_build_jobs: str

    @classmethod
    def from_environment(cls, environment=None):
        if environment is None:
            environment = os.environ
        if hasattr(os, "process_cpu_count"):
            cpus = os.process_cpu_count() or 1
        else:
            cpus = len(os.sched_getaffinity(0))
        cargo = environment.get("CARGO_BUILD_JOBS")
        # An inherited jobserver supersedes Cargo's per-process job setting.
        # Never silently turn an explicit small cap into a larger shared pool.
        if cargo is not None and "TERRANE_TEST_BUILD_JOBS" in environment:
            raise ValueError("set either TERRANE_TEST_BUILD_JOBS or CARGO_BUILD_JOBS, not both")
        jobs = _positive(environment, "TERRANE_TEST_BUILD_JOBS", None)
        builds = _positive(environment, "TERRANE_TEST_BUILDS", min(2, jobs or cpus))
        if jobs is not None and builds > jobs:
            raise ValueError("TERRANE_TEST_BUILDS exceeds the shared job budget")
        # A fixed allowance multiplies across builds. Divide available CPUs
        # first, unless the caller explicitly sized each Cargo invocation.
        if cargo is None:
            available = jobs if jobs is not None else max(1, cpus // builds)
            cargo = str(min(DEFAULT_JOBS, available))
        return cls(builds, jobs, cargo)

    @contextmanager
    def session(self):
        # Contained builds have a private /tmp. A short, space-free path must be
        # visible through the read-only host mount for GNU jobserver FIFO auth.
        with ExitStack() as stack:
            root = Path(stack.enter_context(tempfile.TemporaryDirectory(prefix="terrane-jobs-", dir="/var/tmp")))
            tokens = None
            if self.shared_jobs is not None:
                path = root / "jobs"
                os.mkfifo(path, 0o600)
                tokens = stack.enter_context(path.open("r+b", buffering=0))
                os.set_blocking(tokens.fileno(), False)
                if self.shared_jobs > os.fpathconf(tokens.fileno(), "PC_PIPE_BUF"):
                    raise ValueError("TERRANE_TEST_BUILD_JOBS exceeds the jobserver pipe limit")
                tokens.write(b"+" * self.shared_jobs)
            listener = stack.enter_context(socket.socket(socket.AF_UNIX))
            listener.bind(str(root / "admit"))
            listener.listen()
            stop, wake = socket.socketpair()
            stack.enter_context(stop)
            stack.enter_context(wake)
            worker = stack.enter_context(ThreadPoolExecutor(max_workers=1))
            serving = worker.submit(_serve, listener, stop, self.native_builds, tokens)
            try:
                yield {"TERRANE_TEST_BUILD_POOL": str(root), "CARGO_BUILD_JOBS": self.cargo_build_jobs}
            finally:
                wake.close()
                serving.result()
                if tokens is not None:
                    # Observe without consuming jobs a surviving child could use.
                    available = array("i", [0])
                    fcntl.ioctl(tokens, termios.FIONREAD, available)
                    missing = self.shared_jobs - available[0]
                    if missing:
                        print(
                            f"warning: test build job pool ended with {missing} of "
                            f"{self.shared_jobs} tokens unavailable; jobs may still be "
                            "running or borrowed tokens may have been lost",
                            file=sys.stderr,
                        )


def _serve(listener, stop, limit, tokens):
    """Reserve Cargo's implicit first job before the caller takes a cache lease.

    Further jobs use Cargo's own protocol on the same FIFO. Closing the control
    socket returns the first job even if the client exits without unwinding.
    """
    active = set()
    waiting = None
    try:
        while True:
            readers = [stop, *active]
            if waiting is not None:
                readers.append(tokens)
            elif len(active) < limit:
                readers.append(listener)
            ready, _, _ = select.select(readers, [], [])
            stopping = stop in ready
            for client in active.intersection(ready):
                active.remove(client)
                client.close()
                if tokens is not None:
                    tokens.write(b"+")
            if stopping:
                return
            if listener in ready:
                waiting, _ = listener.accept()
            # Another Cargo may have taken the job since select returned.
            if waiting is not None and (tokens is None or tokens.read(1)):
                active.add(waiting)
                try:
                    waiting.sendall(b"+" if tokens is not None else b"-")
                except ConnectionError:
                    # A cancelled waiter is readable; recover its job above.
                    pass
                waiting = None
    finally:
        listener.close()
        if waiting is not None:
            waiting.close()
        for client in active:
            client.close()
