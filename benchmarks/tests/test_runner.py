import copy
import importlib.util
import io
import os
from pathlib import Path
import sys
import tempfile
import time
import unittest
from unittest import mock


RUNNER_PATH = Path(__file__).resolve().parents[1] / "runner.py"
SPEC = importlib.util.spec_from_file_location("benchmark_runner", RUNNER_PATH)
assert SPEC is not None and SPEC.loader is not None
runner = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = runner
SPEC.loader.exec_module(runner)
runner.SUITE = Path(__file__).resolve().parents[1] / "sci-maths"
runner.REPO = Path(__file__).resolve().parents[2]

def lane(
    lane_id: str,
    command: tuple[str, ...],
    implementation: str = "implementation.py",
) -> runner.Lane:
    return runner.Lane(
        lane_id=lane_id,
        name=lane_id,
        config_path=Path("fixture.toml"),
        implementation=implementation,
        setup=(),
        prepare=(),
        lower=(),
        lower_outputs=(),
        run=command,
        prepare_output="none",
        cache_paths=(),
        metadata={},
        environment_commands=(),
    )


class RunnerContracts(unittest.TestCase):
    def test_float_contract_accepts_either_absolute_or_relative_tolerance(self) -> None:
        self.assertTrue(runner.result_matches("float", 100.2, 100.0, 0.25, 0.0))
        self.assertTrue(runner.result_matches("float", 10_001.0, 10_000.0, 0.0, 0.0001))
        self.assertFalse(runner.result_matches("float", 100.3, 100.0, 0.25, 0.001))

    def test_templates_allow_literal_braces_and_reject_unknown_placeholders(self) -> None:
        expanded = runner.expand(("$implementation", "lambda {value: 1}"), {"implementation": "main.py"})
        self.assertEqual(expanded, ["main.py", "lambda {value: 1}"])
        with self.assertRaisesRegex(runner.BenchmarkError, "unknown command placeholder"):
            runner.expand(("$missing",), {})

    def test_suite_validation_reports_missing_and_malformed_contracts(self) -> None:
        valid = {
            "format": 2,
            "name": "fixture",
            "measurement": {
                "warmups": 0,
                "runs": 1,
                "setup-timeout-seconds": 5,
                "runtime-timeout-seconds": 2.5,
            },
            "lanes": [{"path": "lanes/fixture.toml"}],
            "groups": [
                {
                    "id": "baseline",
                    "name": "Baseline",
                    "lanes": ["fixture"],
                    "problems": [{"path": "problems/fixture"}],
                }
            ],
        }
        runner.validate_suite(valid)

        missing_timeout = copy.deepcopy(valid)
        del missing_timeout["measurement"]["runtime-timeout-seconds"]
        with self.assertRaisesRegex(
            runner.BenchmarkError, "measurement.runtime-timeout-seconds"
        ):
            runner.validate_suite(missing_timeout)

        malformed_path = copy.deepcopy(valid)
        malformed_path["lanes"] = [{"path": "../outside.toml"}]
        with self.assertRaises(runner.BenchmarkError):
            runner.validate_suite(malformed_path)

    def test_problem_selection_explains_group_mismatch(self) -> None:
        problems = [
            {"id": "baseline-problem", "group": "baseline"},
            {"id": "scientific-problem", "group": "scientific"},
        ]
        with self.assertRaisesRegex(
            runner.BenchmarkError,
            r"problem selection is outside selected groups \(baseline\): scientific-problem",
        ):
            runner.select_group_problems(
                problems, {"baseline"}, ["scientific-problem"]
            )



    def test_fixture_lane_exercises_setup_prepare_run_and_environment(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            problem_path = Path(directory)
            implementation = problem_path / "implementation.py"
            implementation.write_text("import sys\nprint(sys.argv[1])\n")
            config_path = problem_path / "lane.toml"
            config_path.write_text(
                "\n".join(
                    [
                        'id = "fixture"',
                        'name = "Fixture lane"',
                        'implementation = "implementation.py"',
                        f'setup = ["{sys.executable}", "--version"]',
                        f'prepare = ["{sys.executable}", "-c", "import sys; print(sys.argv[1])", "$implementation"]',
                        'prepare-output = "executable-path"',
                        f'run = ["{sys.executable}", "$prepared"]',
                        f'environment = [["{sys.executable}", "--version"]]',
                    ]
                )
            )
            fixture_lane = runner.load_lane(config_path)
            problem = {
                "id": "fixture",
                "path": problem_path,
                "result": "integer",
                "profiles": {"correctness": {"size": 41, "expected": 41}},
            }
            setup = runner.setup_lane(fixture_lane, 5.0)
            prepared, preparation = runner.prepare_implementation(problem, fixture_lane, 5.0)
            actual, execution = runner.execute(
                problem, fixture_lane, prepared, "correctness", 5.0
            )
            environment = runner.capture_lane_environment(fixture_lane, 5.0)
            self.assertIsNotNone(setup)
            self.assertIsNotNone(preparation)
            self.assertEqual(Path(prepared), implementation)
            self.assertEqual(actual, 41)
            self.assertEqual(execution.returncode, 0)
            self.assertIn("Python", environment[0]["stdout"])

    def test_lowering_command_receives_and_writes_declared_output(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            problem_path = Path(directory)
            implementation = problem_path / "implementation.fixture"
            implementation.write_text("fixture")
            output = problem_path / "generated/main.lowered.rs"
            support_output = problem_path / "generated/main.lowered.support.rs"
            support_output.parent.mkdir(parents=True)
            support_output.write_text("stale support")
            fixture_lane = runner.Lane(
                lane_id="fixture",
                name="fixture",
                config_path=problem_path / "lane.toml",
                implementation=implementation.name,
                setup=(),
                prepare=(),
                lower=(
                    sys.executable,
                    "-c",
                    "from pathlib import Path; import sys; "
                    "Path(sys.argv[1]).write_text('lowered'); "
                    "Path(sys.argv[2]).write_text('support'); print('not source')",
                    "$lowered",
                    str(support_output),
                ),
                lower_outputs=(str(output), str(support_output)),
                run=(),
                prepare_output="none",
                cache_paths=(),
                metadata={},
                environment_commands=(),
            )
            problem = {
                "id": "fixture",
                "path": problem_path,
                "lane_ids": ("fixture",),
            }

            with mock.patch.object(runner, "SUITE", problem_path):
                runner.materialize_lowering([problem], [fixture_lane], 5.0)

            self.assertEqual(output.read_text(), "lowered")
            self.assertEqual(support_output.read_text(), "support")

    def test_process_result_retains_stderr_and_records_peak_memory_when_available(self) -> None:
        result = runner.run_process(
            [sys.executable, "-c", "import sys; print('warning: fixture', file=sys.stderr); print(7)"],
            cwd=Path.cwd(),
            timeout=5.0,
        )
        self.assertEqual(result.stdout.strip(), "7")
        self.assertIn("warning: fixture", result.stderr)
        if runner.memory_measurement_available():
            self.assertIsNotNone(result.peak_memory_bytes)
            assert result.peak_memory_bytes is not None
            self.assertGreater(result.peak_memory_bytes, 0)
        else:
            self.assertIsNone(result.peak_memory_bytes)
        record = runner.process_record(result)
        assert record is not None
        self.assertEqual(record["warning_lines"], ["warning: fixture"])

    def test_memory_probe_explains_missing_platform_capability(self) -> None:
        with mock.patch.object(runner.sys, "platform", "darwin"):
            reason = runner.memory_measurement_unavailable_reason()
        assert reason is not None
        self.assertIn("requires Linux cgroup v2", reason)
        self.assertIn("not running Linux", reason)

    def test_memory_probe_explains_missing_cgroup_delegation(self) -> None:
        parent = Path("/sys/fs/cgroup/fixture")
        with (
            mock.patch.object(runner, "memory_cgroup_parent", return_value=(parent, None)),
            mock.patch.object(
                runner.tempfile,
                "mkdtemp",
                side_effect=PermissionError("permission denied"),
            ),
        ):
            reason = runner.memory_measurement_unavailable_reason()
        assert reason is not None
        self.assertIn("writable delegated cgroup-v2 subtree", reason)
        self.assertIn(str(parent), reason)

    def test_memory_parent_cleanup_restores_original_cgroup_state(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner_leaf = root / "terrane-sci-runner-fixture"
            runner_leaf.mkdir()
            (root / "cgroup.procs").write_text("")
            (root / "cgroup.subtree_control").write_text("memory")
            runner.MEMORY_CGROUP_ROOT = root
            runner.MEMORY_CGROUP_RUNNER_LEAF = runner_leaf
            runner.MEMORY_CGROUP_ENABLED_MEMORY = True

            runner.cleanup_memory_cgroup_parent()

            self.assertFalse(runner_leaf.exists())
            self.assertEqual((root / "cgroup.procs").read_text(), str(os.getpid()))
            self.assertEqual((root / "cgroup.subtree_control").read_text(), "-memory")
            self.assertIsNone(runner.MEMORY_CGROUP_ROOT)
            self.assertIsNone(runner.MEMORY_CGROUP_RUNNER_LEAF)
            self.assertFalse(runner.MEMORY_CGROUP_ENABLED_MEMORY)

    def test_delegated_memory_command_preserves_runner_arguments(self) -> None:
        with mock.patch.object(
            runner.sys,
            "argv",
            ["benchmarks/sci-maths/run.py", "--group", "scientific-stack", "report"],
        ):
            command = runner.delegated_memory_command()
        self.assertEqual(
            command,
            "systemd-run --user --scope --quiet --property=Delegate=yes --same-dir "
            "python3 benchmarks/sci-maths/run.py --group scientific-stack report",
        )

    def test_processes_force_available_sccache_when_inherited_wrapper_is_disabled(
        self,
    ) -> None:
        with (
            mock.patch.dict(os.environ, {"RUSTC_WRAPPER": ""}),
            mock.patch.object(runner, "available_sccache", return_value="/opt/cache/sccache"),
        ):
            result = runner.run_process(
                [
                    sys.executable,
                    "-c",
                    "import os; print(os.environ.get('RUSTC_WRAPPER', 'missing'))",
                ],
                cwd=Path.cwd(),
                timeout=5.0,
            )
        self.assertEqual(result.stdout.strip(), "/opt/cache/sccache")

    def test_process_environment_does_not_require_unavailable_sccache(self) -> None:
        with (
            mock.patch.dict(os.environ, {}, clear=True),
            mock.patch.object(runner, "available_sccache", return_value=None),
        ):
            environment = runner.process_environment()
        self.assertNotIn("RUSTC_WRAPPER", environment)

    def test_sccache_server_starts_before_measured_process_groups(self) -> None:
        probe = runner.subprocess.CompletedProcess([], 1, "", "not running")
        started = runner.subprocess.CompletedProcess([], 0, "", "")
        with (
            mock.patch.object(runner, "available_sccache", return_value="/opt/cache/sccache"),
            mock.patch.object(runner.subprocess, "run", side_effect=[probe, started]) as run,
        ):
            runner.prepare_sccache_server()
        self.assertEqual(run.call_args_list[0].args[0], ["/opt/cache/sccache", "--show-stats"])
        self.assertEqual(run.call_args_list[1].args[0], ["/opt/cache/sccache", "--start-server"])

    def test_cgroup_cleanup_error_does_not_mask_command_failure(self) -> None:
        class FailingCleanupGroup:
            path = Path("/sys/fs/cgroup/terrane-sci-fixture")

            def join_from_child(self) -> None:
                pass

            def peak_bytes(self) -> int:
                return 1024

            def populated(self) -> bool:
                return False

            def kill(self) -> None:
                pass

            def remove(self) -> None:
                raise OSError("fixture cleanup failure")

        with mock.patch.object(
            runner, "create_memory_cgroup", return_value=FailingCleanupGroup()
        ):
            result = runner.run_process(
                [sys.executable, "-c", "import sys; sys.stderr.write('primary\\n'); sys.exit(7)"],
                cwd=Path.cwd(),
                timeout=5.0,
            )
        with self.assertRaisesRegex(runner.BenchmarkError, r"command failed \(7\)") as raised:
            runner.require_success(result, [sys.executable])
        self.assertIn("primary", str(raised.exception))
        self.assertIn("fixture cleanup failure", str(raised.exception))


    def test_cgroup_memory_measurement_distinguishes_low_and_high_allocations(self) -> None:
        if not runner.memory_measurement_available():
            self.skipTest("delegated cgroup-v2 memory accounting is unavailable")
        low = runner.run_process(
            [sys.executable, "-c", "print(0)"],
            cwd=Path.cwd(),
            timeout=5.0,
        )
        high = runner.run_process(
            [
                sys.executable,
                "-c",
                "data = bytearray(32 * 1024 * 1024); "
                "data[::4096] = b'x' * len(data[::4096]); "
                "print(len(data))",
            ],
            cwd=Path.cwd(),
            timeout=5.0,
        )
        assert low.peak_memory_bytes is not None
        assert high.peak_memory_bytes is not None
        self.assertGreater(high.peak_memory_bytes, low.peak_memory_bytes + 24 * 1024 * 1024)

    def test_timeout_kills_the_whole_process_group(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            group_file = Path(directory) / "group"
            script = (
                "import os, pathlib, subprocess, sys, time; "
                "subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)']); "
                "print('child startup failed', file=sys.stderr, flush=True); "
                "pathlib.Path(sys.argv[1]).write_text(str(os.getpgrp())); "
                "time.sleep(60)"
            )
            with self.assertRaises(runner.BenchmarkError) as failure:
                runner.run_process(
                    [sys.executable, "-c", script, str(group_file)],
                    cwd=Path.cwd(),
                    timeout=0.2,
                )
            self.assertIn("child startup failed", str(failure.exception))
            process_group = int(group_file.read_text())
            deadline = time.monotonic() + 2.0
            while True:
                try:
                    os.killpg(process_group, 0)
                except ProcessLookupError:
                    break
                if time.monotonic() >= deadline:
                    self.fail("timed-out process group still exists")
                time.sleep(0.01)

    def test_execute_passes_manifest_size_as_the_only_workload_argument(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            problem_path = Path(directory)
            implementation = problem_path / "implementation.py"
            implementation.write_text("import sys\nprint(sys.argv[1] if len(sys.argv) == 2 else -1)\n")
            problem = {
                "id": "fixture",
                "path": problem_path,
                "result": "integer",
                "profiles": {
                    "performance": {"size": 37, "expected": 37},
                },
            }
            actual, _ = runner.execute(
                problem,
                lane("fixture", (sys.executable, "$implementation")),
                "",
                "performance",
                5.0,
            )
            self.assertEqual(actual, 37)

    def test_benchmark_interleaves_cases_within_each_run_index(self) -> None:
        lanes = [lane("first", (), str(RUNNER_PATH)), lane("second", (), str(RUNNER_PATH))]
        problems = [
            {
                "id": problem_id,
                "title": problem_id,
                "dataset": "fixture data",
                "path": Path.cwd(),
                "group": "fixture-group",
                "group_name": "Fixture group",
                "lane_ids": lane_ids,
                "result": "integer",
                "profiles": {
                    "correctness": {"size": 1, "expected": 1},
                    "performance": {"size": 1, "expected": 1},
                },
            }
            for problem_id, lane_ids in (
                ("alpha", ("first", "second")),
                ("beta", ("second",)),
            )
        ]
        calls: list[tuple[str, str, str]] = []
        original_execute = runner.execute

        def fake_execute(problem, selected_lane, prepared, profile_name, timeout):
            calls.append((profile_name, problem["id"], selected_lane.lane_id))
            wall_seconds = 0.02 if selected_lane.lane_id == "first" else 0.01
            return 1, runner.ProcessResult(0, "1\n", "", wall_seconds, 1024)

        runner.execute = fake_execute
        try:
            with (
                mock.patch.object(
                    runner,
                    "memory_measurement_unavailable_reason",
                    return_value="fixture cgroup delegation is missing",
                ),
                mock.patch.object(
                    runner.sys, "stderr", new_callable=io.StringIO
                ) as progress,
            ):
                report = runner.benchmark(
                    {
                        "name": "fixture",
                        "groups": [{"id": "fixture-group", "name": "Fixture group"}],
                    },
                    problems,
                    lanes,
                    setup_timeout=5.0,
                    runtime_timeout=5.0,
                    runs=2,
                    warmups=1,
                    cold_builds=False,
                )
        finally:
            runner.execute = original_execute

        expected_order = [
            ("performance", "alpha", "first"),
            ("performance", "alpha", "second"),
            ("performance", "beta", "second"),
        ]
        performance_calls = [call for call in calls if call[0] == "performance"]
        self.assertEqual(performance_calls, expected_order * 3)
        progress_lines = progress.getvalue().splitlines()
        self.assertEqual(
            progress_lines[0],
            "[memory unavailable] fixture cgroup delegation is missing",
        )
        self.assertTrue(
            progress_lines[1].startswith(
                "[memory retry] systemd-run --user --scope --quiet "
                "--property=Delegate=yes --same-dir python3 "
            )
        )
        self.assertFalse(report["measurement"]["memory_available"])
        self.assertEqual(
            report["measurement"]["memory_unavailable_reason"],
            "fixture cgroup delegation is missing",
        )
        self.assertEqual(
            report["measurement"]["memory_recommendation"],
            progress_lines[1].removeprefix("[memory retry] "),
        )
        self.assertIn("[setup 1/2] first", progress_lines)
        self.assertIn("[prepare 1/3] alpha / first", progress_lines)
        self.assertIn("[correctness 3/3] beta / second", progress_lines)
        self.assertIn("[warm-up 1/1, case 1/3] alpha / first", progress_lines)
        self.assertIn("[run 1/2, case 2/3] alpha / second", progress_lines)
        self.assertIn("[run 2/2, case 3/3] beta / second", progress_lines)
        self.assertIn("[complete 3/3] beta / second", progress_lines)
        markdown = runner.render_markdown(report, "fixture.json")
        self.assertIn("Memory: unavailable: fixture cgroup delegation is missing.", markdown)
        self.assertIn("Memory retry command: `systemd-run", markdown)
        self.assertIn("### Fixture group", markdown)
        self.assertIn("#### alpha", markdown)
        self.assertIn("#### beta", markdown)
        alpha_results = markdown.split("#### alpha", 1)[1].split("#### beta", 1)[0]
        self.assertLess(alpha_results.index("| second |"), alpha_results.index("| first |"))
        self.assertIn("| second | 1 | 1 | 10.00 ms | 2 | 0.0% |", alpha_results)
        self.assertIn("| first | 1 | 1 | 20.00 ms | 0 | 100.0% |", alpha_results)
        beta_results = markdown.split("#### beta", 1)[1]
        self.assertIn("| second | 1 | 1 | 10.00 ms | 2 | 0.0% |", beta_results)
        self.assertNotIn("| first |", beta_results)

        # The lanes tie in round one. Round two only looks tied after formatting.
        first, second, _ = report["results"]
        first["runs"][0]["wall_seconds"] = 0.010
        second["runs"][1]["wall_seconds"] = 0.020001
        markdown = runner.render_markdown(report, "fixture.json")
        alpha_results = markdown.split("#### alpha", 1)[1].split("#### beta", 1)[0]
        self.assertIn("| first | 1 | 1 | 15.00 ms | 2 |", alpha_results)
        self.assertIn("| second | 1 | 1 | 15.00 ms | 1 |", alpha_results)


if __name__ == "__main__":
    unittest.main()
