"""Inventory authored compiler conformance inputs without invoking Cargo or the compiler."""

from pathlib import Path
import re
import tomllib


_GENERATED = {".trn", "target"}
_VERSION = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z.-]+)?")
_REQUIREMENT = re.compile(r"([=^~]?)(\d+)(?:\.(\d+)(?:\.(\d+))?)?")


class _InputError(ValueError):
    pass


def _matches(requirement, version):
    """Match the exact and simple Cargo version forms used by the corpus.

    An unrecognized requirement must not turn a possible match into proof.
    """
    if requirement is None:
        return True  # An explicit Cargo path need not declare a version.
    requirement = requirement.strip()
    if requirement.startswith("=") and _VERSION.fullmatch(requirement[1:]):
        return version == requirement[1:]
    wanted = _REQUIREMENT.fullmatch(requirement)
    actual = _VERSION.fullmatch(version)
    if not wanted or not actual:
        return None
    if "-" in version:
        return False
    operator, *parts = wanted.groups()
    prefix = tuple(int(piece) for piece in parts if piece is not None)
    actual = tuple(map(int, actual.groups()))
    if operator == "=":
        return actual[:len(prefix)] == prefix
    lower = prefix + (0,) * (3 - len(prefix))
    if operator == "~":
        significant = min(2, len(prefix))
    else:
        significant = next((i + 1 for i, number in enumerate(prefix) if number), len(prefix))
    return actual >= lower and actual[:significant] == prefix[:significant]


def _table(document, key):
    if not isinstance(document, dict):
        raise _InputError(f"cannot read {key} from a non-table")
    value = document.get(key, {})
    if not isinstance(value, dict):
        raise _InputError(f"{key} must be a table")
    return value


def _string(value, field):
    if not isinstance(value, str) or not value:
        raise _InputError(f"{field} must be a nonempty string")
    return value


def _locked_edges(packages, owner, name, requirement):
    rows = [row for row in packages if row["name"] == name]
    if owner is not None:
        edges = [edge.split() for edge in owner.get("dependencies", [])]
        rows = [row for row in rows if any(
            edge[0] == name
            and (len(edge) < 2 or edge[1] == row["version"])
            and (len(edge) < 3 or edge[2] == f'({row.get("source")})')
            for edge in edges
        )]
    return [row for row in rows if _matches(requirement, row["version"]) is True]


class _Repository:
    def __init__(self, root):
        self.root = root.resolve(strict=True)
        self.documents = {}

    def relative(self, path):
        return path.relative_to(self.root).as_posix()

    def inside(self, path):
        try:
            resolved = path.resolve()
        except (OSError, RuntimeError, ValueError) as error:
            raise _InputError(f"cannot resolve {path}: {error}") from error
        if not resolved.is_relative_to(self.root):
            raise _InputError(f"path leaves repository: {path}")
        return resolved

    def document(self, path):
        resolved = self.inside(path)
        if resolved not in self.documents:
            if not resolved.is_file():
                raise _InputError(f"manifest does not name a file: {self.relative(resolved)}")
            try:
                with resolved.open("rb") as file:
                    self.documents[resolved] = tomllib.load(file)
            except (OSError, ValueError) as error:
                raise _InputError(f"{self.relative(resolved)}: {error}") from error
        return self.documents[resolved]

    def cases(self, directory, errors, ancestors=()):
        """Mirror the compiler's recursive discovery, excluding generated directories."""
        resolved = self.inside(directory)
        if resolved in ancestors:
            raise _InputError(f"directory cycle during conformance discovery: {self.relative(directory)}")
        for entry in sorted(directory.iterdir()):
            if entry.name in _GENERATED:
                continue
            try:
                target = self.inside(entry) if entry.is_symlink() else entry
                if target.is_dir():
                    yield from self.cases(entry, errors, (*ancestors, resolved))
                elif entry.name == "case.toml":
                    yield entry
            except (OSError, _InputError) as error:
                if entry.name == "case.toml" and entry.is_symlink():
                    # An escaped case manifest still gets a record and a read error.
                    yield entry
                else:
                    errors.append((entry, str(error)))

    def patches(self, directory):
        # Cargo config paths are relative to the directory containing `.cargo`,
        # not to the config file or a canonicalized `.cargo` symlink target.
        patches = {}
        for base in (directory, *directory.parents):
            for name in ("config", "config.toml"):
                config = base / ".cargo" / name
                if self.inside(config).is_file():
                    for key, value in _table(_table(self.document(config), "patch"), "crates-io").items():
                        patches.setdefault(key, (value, base, config))
                    break
            if base == self.root:
                break
        return [(key, *patch) for key, patch in patches.items()]

    def cargo_package(self, path):
        manifest = self.inside(path)
        package = _table(self.document(manifest), "package")
        name = _string(package.get("name"), "Cargo package name")
        version = _string(package.get("version"), "Cargo package version")
        return manifest, name, version

    def resolve(self, record, path, patches, packages, owner, lock):
        config = record["config"]
        name = record["name"]
        version = record["version"]
        evidence = record["evidence"]
        if record["source"] == "path":
            candidate = path.parent / _string(config["path"], "Cargo dependency path") / "Cargo.toml"
            manifest, actual_name, actual_version = self.cargo_package(candidate)
            if name != actual_name or _matches(version, actual_version) is not True:
                raise _InputError(f"path dependency does not match {name} {version or ''}: {candidate}")
        elif record["source"] != "crates-io":
            record.update(status="external", reason=f"{record['source']} dependency has no local fixture mapping")
            return None
        else:
            pinned = _locked_edges(packages, owner, name, version)
            if len(pinned) > 1:
                evidence.append(lock)
                raise _InputError(f"lock selects multiple identities for {name} {version}")
            if pinned:
                evidence.append(lock)
                record["resolved_version"] = pinned[0]["version"]
                source = pinned[0].get("source")
                if source is not None:
                    record.update(status="external", reason=f"lock selects {source}")
                    return None
            candidates = []
            for patch in patches:
                key, spec, base, cargo_config = patch
                fields = spec if isinstance(spec, dict) else {}
                if fields.get("package", key) != name:
                    continue
                config_path = self.relative(cargo_config)
                if config_path not in evidence:
                    evidence.append(config_path)
                if "path" not in fields:
                    raise _InputError(f"patch for {name} does not identify a local path")
                target = base / _string(fields["path"], "patch path") / "Cargo.toml"
                candidate_package = self.cargo_package(target)
                _, actual_name, actual_version = candidate_package
                if actual_name != name:
                    raise _InputError(f"patch for {name} points to Cargo package {actual_name}")
                if pinned:
                    matches = actual_version == pinned[0]["version"]
                else:
                    matches = _matches(version, actual_version)
                if matches is not False:
                    candidates.append((target, candidate_package, matches))
            if not candidates:
                if pinned:
                    raise _InputError(f"lock selects a local {name}, but no matching path patch was found")
                if len(evidence) > 1:
                    raise _InputError(f"no path patch for {name} matches {version}")
                record.update(status="external", reason="no local path patch for this registry dependency")
                return None
            if len(candidates) != 1:
                raise _InputError(f"multiple local patch candidates for {name} {version}")
            candidate, (manifest, _, actual_version), matches = candidates[0]
            exact = version and version.strip().startswith("=") and _VERSION.fullmatch(version.strip()[1:])
            if matches is not True or not (pinned or exact):
                raise _InputError(f"local patch for {name} is not pinned by an exact requirement or lock edge")
        record.update(status="resolved", resolved_version=actual_version, cargo_manifest=self.relative(manifest))
        evidence.append(self.relative(manifest))
        return candidate

    def lock(self, directory):
        path = directory / "terrane-dependencies.lock"
        if not self.inside(path).is_file():
            return [], None
        rows = self.document(path).get("package", [])
        if not isinstance(rows, list):
            raise _InputError(f"{self.relative(path)}: package must be an array of tables")
        for row in rows:
            if not isinstance(row, dict):
                raise _InputError(f"{self.relative(path)}: malformed package row")
            _string(row.get("name"), "locked package name")
            _string(row.get("version"), "locked package version")
            edges = row.get("dependencies", [])
            if not isinstance(edges, list) or not all(isinstance(edge, str) and edge.split() for edge in edges):
                raise _InputError(f"{self.relative(path)}: malformed locked dependency edges")
        return rows, self.relative(path)


class _Case:
    def __init__(self, repo, path, corpus):
        self.repo = repo
        self.path = path
        self.seen_packages = set()
        self.record = {
            "id": path.parent.relative_to(corpus).as_posix(),
            "phase": None,
            "status": None,
            "case_manifest": repo.relative(path),
            "entrypoint": None,
            "suite": None,
            "test": None,
            "manifests": [],
            "references": [],
            "terrane_dependencies": [],
            "dependencies": [],
            "fixture_dependencies": [],
            "errors": [],
        }

    def attempt(self, action, *args):
        try:
            return action(*args)
        except _InputError as error:
            self.record["errors"].append(str(error))
            return None

    def reference(self, kind, base, value):
        path = base / _string(value, kind)
        resolved = self.repo.inside(path)
        if not resolved.is_file():
            raise _InputError(f"{kind} does not name a file: {path}")
        self.record["references"].append({"kind": kind, "path": self.repo.relative(resolved)})
        return path

    def inventory(self):
        case = self.repo.document(self.path)
        phase, status = case.get("phase"), case.get("status")
        self.record.update(phase=phase, status=status)
        if (phase, status) not in (("run", "accept"), ("check", "accept"), ("check", "reject")):
            self.record["errors"].append(f"unsupported case phase/status: {phase!r}/{status!r}")
        directory = self.path.parent
        if "suite" in case:
            suite = _string(case["suite"], "suite")
            if Path(suite).name != suite or suite in {".", ".."}:
                raise _InputError(f"invalid suite name: {suite!r}")
            self.record["suite"] = suite
            if not isinstance(case.get("test"), str) or not case["test"]:
                self.record["errors"].append("shared suite case requires a test identity")
            else:
                self.record["test"] = case["test"]
            if "entrypoint" in case:
                self.record["errors"].append("shared suite case must not specify an entrypoint")
            entrypoint = "package.toml"
            base = self.repo.root / "tests/fixtures/conformance-suites" / suite
        else:
            entrypoint = _string(case.get("entrypoint", "case.trn"), "entrypoint")
            base = directory
        entry = self.attempt(self.reference, "entrypoint", base, entrypoint)
        if entry is not None:
            self.record["entrypoint"] = self.repo.relative(self.repo.inside(entry))
            if entry.name == "package.toml":
                self.attempt(self.package, entry)
        for kind, base in (
            ("dependency-panic-test", directory),
            ("projection-history", self.repo.root / "tests/fixtures/projection-history"),
        ):
            if kind in case:
                self.attempt(self.reference, kind, base, case[kind])
        if "native-tools" in case:
            for specification in _string(case["native-tools"], "native-tools").split(","):
                name, separator, value = specification.partition("=")
                if not name or not separator or not value:
                    self.record["errors"].append(f"invalid native tool: {specification!r}")
                    continue
                tool = self.attempt(self.reference, "native-tool", self.repo.root, value)
                if tool is not None:
                    self.attempt(self.package, tool)

    def package(self, path):
        resolved = self.repo.inside(path)
        if resolved in self.seen_packages:
            return
        self.seen_packages.add(resolved)
        manifest = self.repo.relative(resolved)
        self.record["manifests"].append(manifest)
        document = self.repo.document(path)
        self.attempt(self.terrane_dependencies, path, document)
        modules = self.attempt(_table, document, "rust-modules") or {}
        for value in modules.values():
            self.attempt(self.reference, "rust-module", path.parent, value)
        dependencies = self.attempt(_table, document, "rust-dependencies") or {}
        if dependencies:
            self.native_dependencies(path, dependencies)

    def terrane_dependencies(self, path, document):
        for key, value in sorted(_table(document, "terrane-dependencies").items()):
            if "/" in key:
                self.terrane_edge(path, key, value)
            elif isinstance(value, dict) and value:
                for package, config in sorted(value.items()):
                    self.terrane_edge(path, f"{key}/{package}", config)
            else:
                self.record["errors"].append(f"invalid Terrane dependency identity: {key!r}")

    def terrane_edge(self, path, identity, config):
        record = {
            "manifest": self.repo.relative(self.repo.inside(path)),
            "name": identity, "config": config, "status": "unresolved",
            "package_manifest": None, "reason": None,
        }
        self.record["terrane_dependencies"].append(record)
        try:
            if not isinstance(config, dict):
                raise _InputError(f"Terrane dependency {identity} must be a table")
            sources = set(config) & {"path", "git", "archive"}
            if len(sources) != 1:
                raise _InputError(f"Terrane dependency {identity} must name one source")
            source = sources.pop()
            value = _string(config[source], f"Terrane dependency {identity} {source}")
            if source != "path":
                record.update(status="external", reason=f"external {source} source; not fetched")
                return
            if Path(value).is_absolute():
                raise _InputError(f"Terrane dependency {identity} path must be relative")
            reference = self.reference("terrane-dependency", path.parent, str(Path(value) / "package.toml"))
            record.update(status="resolved", package_manifest=self.repo.relative(self.repo.inside(reference)))
            self.attempt(self.package, reference)
        except _InputError as error:
            record["reason"] = str(error)
            self.record["errors"].append(str(error))

    def native_dependencies(self, path, dependencies):
        # Continue inventorying declarations if their resolution evidence is malformed.
        start = len(self.record["errors"])
        patches = self.attempt(self.repo.patches, path.parent) or []
        packages, lock = self.attempt(self.repo.lock, path.parent) or ([], None)
        broken_evidence = len(self.record["errors"]) != start
        owners = [row for row in packages if row["name"] == "terrane_dependency_projection"]
        owner = owners[0] if len(owners) == 1 else None
        visited = set()
        for alias, config in sorted(dependencies.items()):
            record, target = self.native_edge(path, alias, config, patches, packages, owner, lock, broken_evidence)
            self.record["dependencies"].append(record)
            if target is not None:
                self.attempt(self.fixture_edges, target, patches, packages, lock, visited)

    def native_edge(self, path, alias, config, patches, packages, owner, lock, broken_evidence=False, cargo=False):
        manifest = self.repo.relative(self.repo.inside(path))
        record = {
            "manifest": manifest, "alias": alias, "name": alias, "source": "crates-io",
            "version": None, "resolved_version": None, "features": [], "default_features": True,
            "config": config, "status": "unresolved", "cargo_manifest": None,
            "evidence": [manifest], "reason": None,
        }
        try:
            fields = {"version": config} if cargo and isinstance(config, str) else config
            if not isinstance(fields, dict):
                raise _InputError(f"Rust dependency {alias} must be a table")
            if not cargo:
                unknown = set(fields) - {"package", "version", "features", "default-features", "target", "effects"}
                if unknown:
                    raise _InputError(f"Rust dependency {alias} has unknown fields: {', '.join(sorted(unknown))}")
            name = _string(fields.get("package", alias), "Rust dependency package")
            record["name"] = name
            source = next((kind for kind in ("path", "git", "registry") if kind in fields), "crates-io")
            record["source"] = source
            if "version" in fields or (not cargo and source == "crates-io"):
                record["version"] = _string(fields.get("version"), "Rust dependency version")
            features = fields.get("features", [])
            if not isinstance(features, list) or not all(isinstance(feature, str) for feature in features):
                raise _InputError(f"Rust dependency {alias} features must be strings")
            record["features"] = features
            default = fields.get("default-features", True)
            if not isinstance(default, bool):
                raise _InputError(f"Rust dependency {alias} default-features must be a boolean")
            record["default_features"] = default
            if "target" in fields:
                _string(fields["target"], "Rust dependency target")
            effects = fields.get("effects", [])
            if not isinstance(effects, list) or not all(isinstance(effect, str) for effect in effects):
                raise _InputError(f"Rust dependency {alias} effects must be strings")
            if broken_evidence:
                raise _InputError("invalid registry or lock evidence")
            return record, self.repo.resolve(record, path, patches, packages, owner, lock)
        except _InputError as error:
            record["reason"] = str(error)
            return record, None

    def fixture_edges(self, path, patches, packages, lock, visited):
        manifest, name, version = self.repo.cargo_package(path)
        identity = (manifest, self.repo.inside(path.parent.parent))
        if identity in visited:
            return
        visited.add(identity)
        document = self.repo.document(manifest)
        owners = [row for row in packages if row["name"] == name and row["version"] == version and "source" not in row]
        owner = owners[0] if len(owners) == 1 else None
        scopes = [(None, document)]
        scopes.extend(sorted(_table(document, "target").items()))
        for target, scope in scopes:
            for kind in ("dependencies", "build-dependencies"):
                for alias, config in sorted(_table(scope, kind).items()):
                    edge, destination = self.native_edge(path, alias, config, patches, packages, owner, lock, cargo=True)
                    edge.update(target=target, kind=kind)
                    self.record["fixture_dependencies"].append(edge)
                    if destination is not None:
                        self.attempt(self.fixture_edges, destination, patches, packages, lock, visited)


def inventory(root: Path) -> list[dict]:
    """Return deterministic corpus records; each path refers to the checkout, never a cache.

    ``phase`` and ``status`` are the compiler expectations in case.toml; ``id``
    is the containing directory relative to tests/conformance. ``dependencies``
    contains direct Rust declarations from reachable Terrane manifests;
    ``fixture_dependencies`` records the separate Cargo manifest graph (declared
    edges, not active feature/target selections). A resolved edge has a verified
    local manifest and version; external and unresolved edges carry reasons.
    """
    repo = _Repository(root)
    corpus = repo.root / "tests/conformance"
    discovery_errors = []
    records = {}
    for path in sorted(repo.cases(corpus, discovery_errors)):
        case = _Case(repo, path, corpus)
        case.attempt(case.inventory)
        records[path.parent] = case.record
    for path, error in discovery_errors:
        for parent in path.parents:
            if parent in records:
                errors = records[parent]["errors"]
                if error not in errors:
                    errors.append(error)
                break
        else:
            raise _InputError(f"could not complete corpus discovery: {error}")
    return list(records.values())
