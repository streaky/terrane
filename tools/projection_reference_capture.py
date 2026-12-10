"""Capture a full projection inventory from one pinned crates.io subject."""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib


TARGET = "x86_64-unknown-linux-gnu"
BUILD_TOOLCHAIN = "1.100.0"
RUSTDOC_TOOLCHAIN = "nightly-2026-10-02"
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
LOCK_FILE = "terrane-dependencies.lock"
PROJECTION_ROOT = {"name": "terrane_dependency_projection", "version": "0.0.0"}
INVENTORY = ".trn/terrane-projection.generated.trn"

_NAME = re.compile(r"[A-Za-z0-9_-]+")
_VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?(?:\+[A-Za-z0-9.-]+)?")
_SHA256 = re.compile(r"[0-9a-f]{64}")


def _subject(data: bytes) -> tuple[str, str, bool, list[str]]:
    document = tomllib.loads(data.decode())
    dependencies = document.get("dependencies")
    if (
        set(document) != {"package", "dependencies", "workspace"}
        or document["package"] != {**PROJECTION_ROOT, "edition": "2024"}
        or document["workspace"] != {}
        or not isinstance(dependencies, dict)
        or len(dependencies) != 1
    ):
        raise ValueError("subject.toml must describe the projection workspace with one crates.io dependency")
    (name, spec), = dependencies.items()
    if not _NAME.fullmatch(name) or not isinstance(spec, dict) or spec.keys() - {
        "version", "default-features", "features"
    }:
        raise ValueError("subject.toml dependency must be an unaliased registry package without overrides")
    requirement = spec.get("version")
    defaults = spec.get("default-features", True)
    features = spec.get("features", [])
    if (
        not isinstance(requirement, str)
        or not requirement.startswith("=")
        or not _VERSION.fullmatch(requirement[1:])
        or type(defaults) is not bool
        or not isinstance(features, list)
        or not all(isinstance(feature, str) and feature for feature in features)
        or len(set(features)) != len(features)
    ):
        raise ValueError("subject.toml requires an exact '=version', a boolean default-features, and unique feature names")
    return name, requirement[1:], defaults, features


def _lock(data: bytes) -> tuple[dict, list[str]]:
    document = tomllib.loads(data.decode())
    if (
        set(document) != {"version", "package"}
        or type(document["version"]) is not int
        or document["version"] != 4
        or not isinstance(document["package"], list)
    ):
        raise ValueError("expected Cargo lock format 4 with package entries")
    roots = []
    packages = {}
    for package in document["package"]:
        if not isinstance(package, dict):
            raise ValueError("invalid Cargo lock package entry")
        name, version = package.get("name"), package.get("version")
        if "source" not in package:
            roots.append(package)
            continue
        if (
            not isinstance(name, str) or not _NAME.fullmatch(name)
            or not isinstance(version, str) or not _VERSION.fullmatch(version)
            or package["source"] != CRATES_IO
            or not isinstance(package.get("checksum"), str)
            or not _SHA256.fullmatch(package["checksum"])
            or (name, version) in packages
        ):
            raise ValueError(f"invalid or duplicate crates.io lock entry: {name} {version}")
        packages[name, version] = package
    if len(roots) != 1:
        raise ValueError("expected one synthetic projection root and no path dependencies in the lock")
    root = roots[0]
    edges = root.pop("dependencies", None)
    if root != PROJECTION_ROOT or not isinstance(edges, list) or not all(isinstance(edge, str) for edge in edges):
        raise ValueError("invalid synthetic projection root lock entry")
    return packages, edges


def _lock_edge(packages: dict, name: str, version: str) -> str:
    if (name, version) not in packages:
        raise ValueError(f"{name} {version} is not in the pinned registry graph")
    return f"{name} {version}" if sum(key[0] == name for key in packages) > 1 else name


def _run(command: list[str], cwd: Path, env: dict[str, str]) -> str:
    try:
        completed = subprocess.run(command, cwd=cwd, env=env, capture_output=True, text=True)
    except OSError as error:
        raise RuntimeError(f"cannot run {command[0]}: {error}") from error
    if completed.returncode:
        detail = completed.stderr.strip() or completed.stdout.strip()
        raise RuntimeError(f"{subprocess.list2cmdline(command)} failed ({completed.returncode}): {detail}")
    return completed.stdout


def _metadata_graph(
    cwd: Path,
    env: dict[str, str],
    pinned: dict,
    subject: tuple[str, str, bool, list[str]],
) -> dict:
    metadata = json.loads(_run(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1", "--filter-platform", TARGET],
        cwd,
        env,
    ))
    resolution = metadata["resolve"]
    root = resolution["root"]
    registry = (Path(env["CARGO_HOME"]) / "registry/src").resolve()
    name, version, defaults, features = subject
    found_subject = False
    for package in metadata["packages"]:
        if package["id"] == root:
            direct = [dep for dep in package["dependencies"] if dep["name"] == name and dep["rename"] in (None, name)]
            if len(direct) != 1:
                raise ValueError("Cargo root does not declare the pinned subject")
            (dependency,) = direct
            if (
                dependency["req"] != f"={version}"
                or dependency["uses_default_features"] != defaults
                or sorted(dependency["features"]) != sorted(features)
            ):
                raise ValueError("Cargo root's subject version or feature policy differs from subject.toml")
            found_subject = True
        elif (
            package["source"] != CRATES_IO or (package["name"], package["version"]) not in pinned
            or not Path(package["manifest_path"]).resolve().is_relative_to(registry)
        ):
            raise ValueError(f"Cargo resolved a package outside the pinned crates.io graph: {package['id']}")
    if not found_subject:
        raise ValueError("Cargo metadata did not include the synthetic projection root")
    return {
        node["id"]: (sorted(node["features"]), sorted(node["dependencies"]))
        for node in resolution["nodes"] if node["id"] != root
    }


def _effective_lock(
    data: bytes, pinned: dict, pin_edges: list[str], bound_dependencies: list[dict]
) -> None:
    packages, edges = _lock(data)
    if packages != pinned:
        raise ValueError("Terrane check changed the pinned native dependency lock graph")
    allowed = set(pin_edges)
    for dependency in bound_dependencies:
        # Projection may promote an already-locked trait owner to a direct Cargo edge.
        allowed.add(_lock_edge(pinned, dependency["package"], dependency["version"].removeprefix("=")))
    if len(set(edges)) != len(edges) or not set(pin_edges) <= set(edges) <= allowed:
        raise ValueError("Terrane check changed the lock's direct edges beyond pinned bound-owner promotions")


def capture(subject_dir: Path, work_dir: Path, terrane: str) -> tuple[Path, dict]:
    """Return Terrane's untouched full inventory and JSON-serializable pin provenance."""
    subject_dir = subject_dir.resolve(strict=True)
    work_dir = work_dir.resolve()
    if work_dir.is_relative_to(subject_dir) or subject_dir.is_relative_to(work_dir):
        raise ValueError("projection work directory must not overlap the reference subject")
    subject_path = subject_dir / "subject.toml"
    lock_path = subject_dir / LOCK_FILE
    subject_bytes, lock_bytes = subject_path.read_bytes(), lock_path.read_bytes()
    name, version, defaults, features = _subject(subject_bytes)
    pinned, pin_edges = _lock(lock_bytes)
    if pin_edges != [_lock_edge(pinned, name, version)]:
        raise ValueError("pinned lock root must depend on exactly the package in subject.toml")

    executable = shutil.which(terrane)
    if executable is None:
        raise ValueError(f"Terrane executable not found: {terrane}")
    executable = str(Path(executable).resolve())
    with open(executable, "rb") as stream:
        executable_hash = hashlib.file_digest(stream, "sha256").hexdigest()
    env = os.environ.copy()
    env.pop("TERRANE_PROJECTION_ARTIFACT_URL", None)
    for variable in (
        "RUSTC", "RUSTDOC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_RUSTC", "CARGO_BUILD_RUSTDOC", "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "TERRANE_SCCACHE",
    ):
        env.pop(variable, None)
    env.update(
        CARGO_BUILD_TARGET=TARGET, CARGO_NET_OFFLINE="true",
        CARGO_HOME=str(Path(env.get("CARGO_HOME") or Path.home() / ".cargo").resolve()),
        RUSTUP_AUTO_INSTALL="0", RUSTUP_TOOLCHAIN=BUILD_TOOLCHAIN,
    )
    # Reuse Cargo and Rustdoc artifacts. Require the check to publish a fresh inventory,
    # rather than treating an older successful run as evidence for this invocation.
    package = work_dir
    package.mkdir(parents=True, exist_ok=True)
    version_output = _run([executable, "--version"], package, env).strip()
    if not version_output.endswith(f"build rust {BUILD_TOOLCHAIN}, projection rustdoc {RUSTDOC_TOOLCHAIN})"):
        raise RuntimeError(f"Terrane does not report the pinned toolchains: {version_output!r}")
    _run([
        "bwrap", "--die-with-parent", "--unshare-all", "--ro-bind", "/", "/",
        "--dev", "/dev", "--proc", "/proc", "--", "/bin/true",
    ], package, env)

    # Terrane's initial fetch may re-resolve offline; independently prove the supplied pin
    # resolves without changes before letting the normal check pipeline consume the lock.
    resolver = package / "resolver"
    (resolver / "src").mkdir(parents=True, exist_ok=True)
    (resolver / "src/lib.rs").touch()
    (resolver / "Cargo.toml").write_bytes(subject_bytes)
    (resolver / "Cargo.lock").write_bytes(lock_bytes)
    subject = (name, version, defaults, features)
    base_graph = _metadata_graph(resolver, env, pinned, subject)
    if (resolver / "Cargo.lock").read_bytes() != lock_bytes:
        raise ValueError("locked resolution changed the supplied dependency lock")

    (package / "src").mkdir(exist_ok=True)
    # Full check projects manifest dependencies with no authored import demands. Keep a
    # namespace-only source unit for the package loader and source-oriented diagnostics.
    (package / "src/capture.trn").write_text("namespace projection-capture\n", encoding="utf-8")
    (package / "package.toml").write_text(
        'package = "projection-capture"\nartifact = "library"\nprelude = false\n'
        'rust-toolchain = "pinned"\n\n[namespaces]\nprojection-capture = "src"\n\n'
        f'[rust-dependencies.{name}]\nversion = "={version}"\n'
        f'default-features = {json.dumps(defaults)}\nfeatures = {json.dumps(features, ensure_ascii=False)}\n',
        encoding="utf-8",
    )
    (package / LOCK_FILE).write_bytes(lock_bytes)
    (package / INVENTORY).unlink(missing_ok=True)
    _run([executable, "check", str(package)], package, env)

    workspace = package / ".trn/dependencies"
    inventory = package / INVENTORY
    projection = json.loads((workspace / "projection.json").read_bytes())
    if (
        projection["containment"] != "Enforced"
        or projection["source"] != "Local"
        or projection["resolution"]["outcome"] != "LocalRustdoc"
    ):
        raise RuntimeError("Terrane did not run local rustdoc projection with enforced containment")
    if [(dep["name"], dep["package"], dep["version"].removeprefix("=")) for dep in projection["dependencies"]] != [
        (name, name, version)
    ]:
        raise ValueError("Terrane's projection does not match the pinned subject")

    effective_lock = (workspace / "Cargo.lock").read_bytes()
    if (package / LOCK_FILE).read_bytes() != effective_lock:
        raise ValueError("Terrane's persisted lock and projection workspace lock differ")
    _effective_lock(effective_lock, pinned, pin_edges, projection["bound_dependencies"])
    if _metadata_graph(workspace, env, pinned, subject) != base_graph:
        raise ValueError("Terrane check changed the pinned target's native dependencies or resolved features")
    if (workspace / "Cargo.lock").read_bytes() != effective_lock:
        raise ValueError("final locked resolution changed the effective dependency lock")
    if subject_path.read_bytes() != subject_bytes or lock_path.read_bytes() != lock_bytes:
        raise ValueError("the pinned subject inputs changed during capture")

    with inventory.open(encoding="utf-8") as stream:
        if (
            stream.readline() != "# Generated by Terrane. Do not edit.\n"
            or stream.readline() != "# Complete native dependency projection inventory.\n"
        ):
            raise ValueError("Terrane did not emit a complete projection inventory")
        schema = stream.readline().removeprefix("# Projection schema: ").strip()
        if stream.readline() != f"# Cache identity: {projection['cache_identity']}\n" or not schema.isdecimal():
            raise ValueError("Terrane's inventory does not match the captured projection")
    return inventory, {
        "package": name,
        "version": version,
        "source": CRATES_IO,
        "checksum": pinned[name, version]["checksum"],
        "features": features,
        "default-features": defaults,
        "target": TARGET,
        "build-toolchain": BUILD_TOOLCHAIN,
        "rustdoc-toolchain": RUSTDOC_TOOLCHAIN,
        "terrane-version": version_output,
        "terrane-executable-sha256": executable_hash,
        "subject-sha256": hashlib.sha256(subject_bytes).hexdigest(),
        "lock-sha256": hashlib.sha256(lock_bytes).hexdigest(),
        "effective-lock-sha256": hashlib.sha256(effective_lock).hexdigest(),
        "projection-schema": int(schema),
        "projection-cache-identity": projection["cache_identity"],
        "projection-mode": "full",
        "containment": "enforced",
    }
