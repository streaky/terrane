#!/usr/bin/env python3

from __future__ import annotations

import argparse
from contextlib import redirect_stderr
import importlib.util
from io import StringIO
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).with_name("measure-test-times.py")
SPEC = importlib.util.spec_from_file_location("measure_test_times", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MEASURE = importlib.util.module_from_spec(SPEC)
with patch.object(sys, "path", [str(SCRIPT.parent), *sys.path]):
    SPEC.loader.exec_module(MEASURE)

BUDGET = MEASURE.BuildBudget(2, 4, "4")


def scoreboard_with_deleted_test() -> dict:
    scoreboard = MEASURE.base_scoreboard()
    scoreboard["tests"] = [
        {
            "id": "active",
            "target": "unit",
            "name": "active",
            "kind": "libtest",
            "seconds": 2.0,
            "status": "passed",
            "history": [],
        },
        {
            "id": "deleted",
            "target": "unit",
            "name": "deleted",
            "kind": "libtest",
            "seconds": 3.0,
            "status": "passed",
            "history": [],
        },
    ]
    return scoreboard


def active_measurement() -> list[dict]:
    return [
        {
            "id": "active",
            "target": "unit",
            "name": "active",
            "kind": "libtest",
            "seconds": 1.0,
            "status": "passed",
        }
    ]


class CompleteWorkspaceRunTests(unittest.TestCase):
    def test_published_command_omits_local_paths(self) -> None:
        root = SCRIPT.resolve().parent.parent
        for args, expected in (
            (["--target-dir", str(root / "target/run")], ["--target-dir", "target/run"]),
            ([f"--target-dir={root}/target/run"], ["--target-dir=target/run"]),
            (["--target-dir", str(root) + "-other/run"], ["--target-dir", "<external-path>"]),
            (["--target-dir", "target/run"], ["--target-dir", "target/run"]),
        ):
            with self.subTest(args=args):
                command = ["cargo", "test", *args, "--", "--test-threads=8"]
                original = command.copy()
                run = MEASURE.update_scoreboard(
                    MEASURE.base_scoreboard(), active_measurement(), command, 1.0, 0, BUDGET
                )["runs"][-1]
                self.assertEqual(run["command"], ["cargo", "test", *expected, "--", "--test-threads=8"])
                self.assertEqual(command, original)

    def test_only_unfiltered_complete_workspace_run_prunes_absent_tests(self) -> None:
        command = ["cargo", "test", "--workspace", "--", "--test-threads=8"]
        updated = MEASURE.update_scoreboard(
            scoreboard_with_deleted_test(), active_measurement(), command, 1.0, 0, BUDGET, {}
        )
        self.assertEqual([test["id"] for test in updated["tests"]], ["active"])

    def test_incomplete_workspace_runs_preserve_absent_tests(self) -> None:
        cases = [
            (["cargo", "test", "--workspace", "--exclude", "crate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "--exclude=crate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "--package=crate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "--package", "crate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "-pcrate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "-p", "crate", "--"], 0, {}),
            (["cargo", "test", "--workspace", "--"], 1, {}),
            (
                ["cargo", "test", "--workspace", "--"],
                0,
                {"TERRANE_CONFORMANCE_FILTER": "projected-namespace-overlay"},
            ),
        ]
        for command, exit_code, environment in cases:
            with self.subTest(command=command, exit_code=exit_code, environment=environment):
                updated = MEASURE.update_scoreboard(
                    scoreboard_with_deleted_test(),
                    active_measurement(),
                    command,
                    1.0,
                    exit_code,
                    BUDGET,
                    environment,
                )
                self.assertEqual(
                    [test["id"] for test in updated["tests"]], ["active", "deleted"]
                )


class MeasurementDiagnosticsTests(unittest.TestCase):
    def test_failed_run_retains_child_stderr_outside_scoreboard(self) -> None:
        stderr = StringIO()
        with redirect_stderr(stderr):
            code, _, measured, _ = MEASURE.run_tests([
                sys.executable, "-c",
                "import sys; print('index read failed', file=sys.stderr); sys.exit(12)",
            ], {})
        self.assertEqual(code, 12)
        self.assertEqual(measured, [])
        log = Path(stderr.getvalue().strip().removeprefix("test failure log: "))
        self.addCleanup(log.unlink)
        self.assertEqual(log.read_text(encoding="utf-8"), "index read failed\n")


class TimingStorageTests(unittest.TestCase):
    def test_partial_history_survives_rotation_without_rewriting_snapshots(self) -> None:
        with tempfile.TemporaryDirectory() as directory, patch.object(MEASURE, "command_text", return_value="host"):
            root = Path(directory)

            def collect(names, code=0):
                measured = [dict(active_measurement()[0], name=name, id=f"unit::{name}") for name in names]
                data = MEASURE.load_scoreboard(root)
                MEASURE.update_scoreboard(data, measured, ["cargo", "test", "--workspace"], 1.0, code, BUDGET, {"CI": "1"})
                MEASURE.store.save(root, data)
                return MEASURE.load_scoreboard(root)

            rare = 'rare, "quoted"'
            first = collect([rare, "steady"])
            path = MEASURE.store.timing_path(root, 1)
            original = path.stat()
            for _ in range(MEASURE.store.RUN_LIMIT + 1):
                latest = collect(["steady", "added"], 1)
            self.assertEqual(path.stat().st_ino, original.st_ino)
            self.assertEqual(path.stat().st_mtime_ns, original.st_mtime_ns)
            tests = {t["name"]: t for t in latest["tests"]}
            self.assertEqual(tests[rare], first["tests"][0])
            self.assertEqual(tests["steady"]["number"], first["tests"][1]["number"])
            self.assertEqual([s["run"] for s in tests["steady"]["history"]], list(range(7, 15)))
            self.assertEqual(tests["steady"]["previous_seconds"], 1.0)
            after = collect(["steady"])
            self.assertEqual([t["name"] for t in after["tests"]], ["steady"])
            self.assertFalse(path.exists())
            self.assertNotIn("added", [t["name"] for t in collect(["steady"])["tests"]])


class NameLimitPreflightTests(unittest.TestCase):
    def test_oversized_qualified_name_stops_before_measurement(self) -> None:
        name = "module::" + "x" * 73
        stderr = StringIO()
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "scoreboard"
            MEASURE.store.save(output, MEASURE.base_scoreboard())
            original = (output / "runs.yaml").read_bytes()
            with (
                patch("sys.argv", [str(SCRIPT), "--output", str(output)]),
                patch.object(MEASURE, "subprocess") as subprocess,
                patch.object(MEASURE, "run_tests") as measure,
                redirect_stderr(stderr),
            ):
                process = subprocess.Popen.return_value.__enter__.return_value
                process.stdout = StringIO(f"{name}: test\n\n1 test, 0 benchmarks\n")
                process.wait.return_value = 0
                self.assertEqual(MEASURE.main(), 2)
            measure.assert_not_called()
            self.assertIn(f"{name} (81 characters)", stderr.getvalue())
            self.assertEqual((output / "runs.yaml").read_bytes(), original)

    def test_limit_allows_measurement_with_cargo_options_and_filter(self) -> None:
        name = "module::" + "x" * 72
        cargo_args = ["--offline", "-p", "fixture", "--lib", "module::"]
        cargo_command = ["cargo", "test", *cargo_args]
        launches = []

        def cargo(command, *, env, **_):
            pool = Path(env["TERRANE_TEST_BUILD_POOL"])
            self.assertTrue((pool / "admit").is_socket())
            self.assertEqual(env["CARGO_BUILD_JOBS"], "4")
            launches.append((command, pool))
            return subprocess.Popen.return_value

        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "scoreboard"
            argv = [str(SCRIPT), "--output", str(output), "--no-html", "--", *cargo_args]
            with (
                patch("sys.argv", argv),
                patch.dict("os.environ", {"TERRANE_TEST_BUILD_JOBS": "4"}, clear=True),
                patch.object(MEASURE, "subprocess") as subprocess,
                patch.object(MEASURE, "command_text", return_value="fixture"),
            ):
                subprocess.Popen.side_effect = cargo
                process = subprocess.Popen.return_value.__enter__.return_value
                process.stdout = StringIO(f"{name}: test\n\n1 test, 0 benchmarks\n")
                process.wait.return_value = 0
                run = subprocess.Popen.return_value
                run.stdout = StringIO(f"running 1 test\ntest {name} ... ok\n")
                run.wait.return_value = 0
                self.assertEqual(MEASURE.main(), 0)
            published = MEASURE.load_scoreboard(output)
            self.assertEqual(published["tests"][0]["name"], name)
            (discovery, first_pool), (measurement, run_pool) = launches
            self.assertEqual(discovery, [*cargo_command, "--", "--list"])
            self.assertEqual(measurement[:-1], [*cargo_command, "--"])
            self.assertEqual(first_pool, run_pool)
            summary = published["runs"][0]
            self.assertEqual(summary["command"], measurement)
            self.assertEqual(summary["environment"]["cargo_build_jobs"], "4")


class NameLimitPublicationTests(unittest.TestCase):
    def test_name_limit_preserves_scoreboard_on_rejection(self) -> None:
        for length in (80, 81):
            with self.subTest(length=length), tempfile.TemporaryDirectory() as directory:
                output = Path(directory) / "scoreboard"
                MEASURE.store.save(output, MEASURE.base_scoreboard())
                original = (output / "runs.yaml").read_bytes()
                measured = active_measurement()
                measured[0]["name"] = "x" * length
                measured[0]["id"] = "unit::" + measured[0]["name"]
                options = argparse.Namespace(output=output, cargo_args=[], no_html=True)
                with (
                    patch.object(MEASURE, "parse_args", return_value=options),
                    patch.object(MEASURE, "check_test_names", return_value=0),
                    patch.object(
                        MEASURE,
                        "run_tests",
                        return_value=(0, 1.0, measured, ["cargo", "test", "--workspace"]),
                    ),
                    patch.object(MEASURE, "command_text", return_value="fixture"),
                ):
                    result = MEASURE.main()
                if length == 80:
                    self.assertEqual(result, 0)
                    published = MEASURE.load_scoreboard(output)
                    self.assertEqual(published["tests"][0]["name"], "x" * 80)
                else:
                    self.assertEqual(result, 2)
                    self.assertEqual((output / "runs.yaml").read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
