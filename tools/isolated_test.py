#!/usr/bin/env python3
"""Keep workspace test binaries and their children out of the user's Terrane cache."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def run_test(command, *, env, **kwargs):
    # Keep scratch next to the harness: contained builds mask the host's /tmp.
    parent = Path(command[0]).resolve().parent
    with tempfile.TemporaryDirectory(prefix="terrane-test-", dir=parent) as home:
        env.setdefault("CARGO_HOME", str(Path.home() / ".cargo"))
        env.setdefault("RUSTUP_HOME", str(Path.home() / ".rustup"))
        env["HOME"] = home
        env["TERRANE_CACHE_DIR"] = str(Path(home) / ".terrane/cache")
        return subprocess.run(command, env=env, **kwargs)


if __name__ == "__main__":
    command = sys.argv[1:]
    # Cargo also uses its target runner for `cargo run`. Only the hashed
    # harnesses under deps or build/<crate>/<hash>/out get a private home.
    if Path(command[0]).parent.name not in {"deps", "out"}:
        os.execv(command[0], command)
    status = run_test(command, env=os.environ.copy()).returncode
    sys.exit(status if status >= 0 else 128 - status)
