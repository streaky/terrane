import pathlib
import tempfile
import textwrap
import unittest

from corpus_inputs import inventory


class CorpusInputsTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = pathlib.Path(directory.name) / "repo"
        self.corpus = "tests/conformance"

    def write(self, name, contents):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(textwrap.dedent(contents), encoding="utf-8")
        return path

    def case(self, identity, entry='entrypoint = "package.toml"', phase="run", status="accept"):
        path = f"{self.corpus}/{identity}"
        self.write(f"{path}/case.toml", f'phase = "{phase}"\nstatus = "{status}"\n{entry}\n')
        return path

    def test_discovers_uncharacterized_and_malformed_cases(self):
        source = self.case("run/ordinary-unclassified", 'entrypoint = "src/main.trn"')
        self.write(f"{source}/src/main.trn", "")
        self.write(f"{source}/package.toml", "not a package")
        self.write(f"{source}/.trn/copied/case.toml", "not a case")
        self.write(f"{source}/target/copied/case.toml", "not a case")
        nested = self.case("check/nested/another-case", "", phase="check", status="reject")
        self.write(f"{nested}/case.trn", "")
        self.write(f"{self.corpus}/reject/malformed/case.toml", "bad = [")
        self.case("run/missing-package")

        records = {row["id"]: row for row in inventory(self.root)}
        self.assertEqual(set(records), {
            "run/ordinary-unclassified", "check/nested/another-case", "reject/malformed", "run/missing-package",
        })
        self.assertEqual(records["run/ordinary-unclassified"]["entrypoint"], f"{source}/src/main.trn")
        self.assertEqual(records["run/ordinary-unclassified"]["manifests"], [])
        self.assertEqual(records["run/ordinary-unclassified"]["errors"], [])
        self.assertEqual(records["check/nested/another-case"]["status"], "reject")
        self.assertIn("case.toml", records["reject/malformed"]["errors"][0])
        self.assertIn("package.toml", records["run/missing-package"]["errors"][0])

    def test_follows_suite_terrane_path_tool_and_authored_rust_references(self):
        self.case("run/unexpected-fixture", 'suite = "native"\ntest = "integration/ownership"')
        package = "tests/fixtures/conformance-suites/native"
        self.write(f"{package}/package.toml", """
            [terrane-dependencies.exam.leaf]
            path = "../../../leaf"
            [terrane-dependencies."exam/remote"]
            archive = "https://example.test/remote.tar"
            hash = "pinned"
            [rust-modules]
            native = "runtime/native.rs"
        """)
        self.write(f"{package}/runtime/native.rs", "")
        self.write("tests/leaf/package.toml", "[rust-dependencies.remote]\nversion = '=1.2.3'\n")
        case = self.case("run/with-tool", 'entrypoint = "package.toml"\nnative-tools = "helper=tools/helper/package.toml"')
        self.write(f"{case}/package.toml", "package = 'entry'\n")
        self.write("tools/helper/package.toml", "[rust-dependencies.helper-api]\nversion = '=1.0.0'\n")

        suite, tool = inventory(self.root)
        self.assertEqual(suite["errors"], [])
        self.assertEqual((suite["suite"], suite["test"]), ("native", "integration/ownership"))
        self.assertEqual(suite["manifests"], [f"{package}/package.toml", "tests/leaf/package.toml"])
        self.assertIn({"kind": "rust-module", "path": f"{package}/runtime/native.rs"}, suite["references"])
        self.assertEqual([row["status"] for row in suite["terrane_dependencies"]], ["resolved", "external"])
        self.assertEqual(suite["dependencies"][0]["manifest"], "tests/leaf/package.toml")
        self.assertEqual(suite["dependencies"][0]["status"], "external")
        self.assertEqual(tool["dependencies"][0]["manifest"], "tools/helper/package.toml")

    def test_resolves_shared_patches_using_name_version_features_and_lock_edges(self):
        case = self.case("reject/not-a-name-heuristic", phase="check", status="reject")
        self.write(f"{case}/package.toml", """
            [rust-dependencies.first]
            package = "engine"
            version = "=0.1.0"
            features = ["scope"]
            default-features = false
            [rust-dependencies.second]
            package = "engine"
            version = "0.2"
            features = ["async", "derive"]
            [rust-dependencies.unpinned]
            package = "engine"
            version = "0.3"
            [rust-dependencies.registry-only]
            package = "published"
            version = "=1.0.0"
        """)
        registry = "tests/fixtures/native-conformance/shared"
        for version in ("0.1.0", "0.2.7", "0.3.0"):
            cargo = f'[package]\nname = "engine"\nversion = "{version}"\n'
            if version == "0.1.0":
                cargo += '[dependencies.core]\npackage = "engine-core"\npath = "../engine-core"\nfeatures = ["read"]\n'
            self.write(f"{registry}/engine-{version}/Cargo.toml", cargo)
        self.write(f"{registry}/engine-core/Cargo.toml", '[package]\nname = "engine-core"\nversion = "1.0.0"\n')
        (self.root / case / "fixture-registry").symlink_to(self.root / registry, target_is_directory=True)
        self.write(f"{case}/.cargo/config.toml", """
            [patch.crates-io]
            engine-first = { package = "engine", path = "fixture-registry/engine-0.1.0" }
            engine-second = { package = "engine", path = "fixture-registry/engine-0.2.7" }
            engine-third = { package = "engine", path = "fixture-registry/engine-0.3.0" }
        """)
        lock = f"{case}/terrane-dependencies.lock"
        self.write(lock, """
            version = 4
            [[package]]
            name = "engine"
            version = "0.1.0"
            [[package]]
            name = "engine"
            version = "0.2.7"
            [[package]]
            name = "engine"
            version = "0.3.0"
            [[package]]
            name = "terrane_dependency_projection"
            version = "0.0.0"
            dependencies = ["engine 0.1.0", "engine 0.2.7"]
        """)

        [record] = inventory(self.root)
        self.assertEqual(record["errors"], [])
        self.assertEqual((record["id"], record["phase"], record["status"]), ("reject/not-a-name-heuristic", "check", "reject"))
        deps = {dep["alias"]: dep for dep in record["dependencies"]}
        self.assertEqual(deps["first"]["status"], "resolved")
        self.assertEqual(deps["first"]["cargo_manifest"], f"{registry}/engine-0.1.0/Cargo.toml")
        self.assertEqual(deps["first"]["features"], ["scope"])
        self.assertFalse(deps["first"]["default_features"])
        self.assertEqual(deps["first"]["config"]["package"], "engine")
        self.assertEqual(deps["second"]["status"], "resolved")
        self.assertEqual(deps["second"]["cargo_manifest"], f"{registry}/engine-0.2.7/Cargo.toml")
        self.assertEqual(deps["second"]["features"], ["async", "derive"])
        self.assertIn(lock, deps["second"]["evidence"])
        self.assertEqual(deps["registry-only"]["status"], "external")
        self.assertEqual(deps["unpinned"]["status"], "unresolved")
        self.assertIn("not pinned", deps["unpinned"]["reason"])
        [core] = record["fixture_dependencies"]
        self.assertEqual(core["features"], ["read"])
        self.assertEqual(core["cargo_manifest"], f"{registry}/engine-core/Cargo.toml")

    def test_refuses_outside_manifests_and_patch_paths(self):
        outside = self.write("../outside/Cargo.toml", '[package]\nname = "example"\nversion = "0.1.0"\n')
        leaked_case = self.case("run/outside-entrypoint")
        (self.root / leaked_case / "package.toml").symlink_to(outside)
        patched_case = self.case("run/outside-patch")
        self.write(f"{patched_case}/package.toml", '[rust-dependencies.example]\nversion = "=0.1.0"\n')
        (self.root / patched_case / "fixture-registry").symlink_to(outside.parent, target_is_directory=True)
        self.write(f"{patched_case}/.cargo/config.toml", '[patch.crates-io]\nexample = { path = "fixture-registry" }\n')

        entry, patch = inventory(self.root)
        self.assertIn("path leaves repository", entry["errors"][0])
        self.assertIn("path leaves repository", patch["errors"][0])
        [dep] = patch["dependencies"]
        self.assertEqual(dep["status"], "unresolved")
        self.assertIsNone(dep["cargo_manifest"])
        self.assertIn("path leaves repository", dep["reason"])


if __name__ == "__main__":
    unittest.main()
