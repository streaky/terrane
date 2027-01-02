"""Contention and cancellation at the test drivers' cross-process boundary."""
from contextlib import redirect_stderr
import io
import os
from pathlib import Path
import select
import socket
import subprocess
import sys
import unittest
from unittest.mock import patch

if __package__:
    from .native_build_budget import BuildBudget
else:
    from native_build_budget import BuildBudget


class BuildBudgetTests(unittest.TestCase):
    def request(self, root):
        client = self.enterContext(socket.socket(socket.AF_UNIX))
        client.settimeout(5)
        client.connect(str(root / 'admit'))
        return client

    def test_idle_capacity_can_be_borrowed_but_cannot_be_counted_twice(self):
        settings = self.enterContext(BuildBudget(2, 3, '3').session())
        root = Path(settings['TERRANE_TEST_BUILD_POOL'])
        tokens = self.enterContext((root / 'jobs').open('r+b', buffering=0))
        os.set_blocking(tokens.fileno(), False)
        first = self.request(root)
        self.assertEqual(first.recv(1), b'+')
        # One implicit job is in use. Let this build borrow all remaining work.
        spare = tokens.read(8)
        self.assertEqual(len(spare), 2)
        second = self.request(root)
        self.assertFalse(select.select([second], [], [], 0.05)[0])
        tokens.write(spare[:1])
        self.assertEqual(second.recv(1), b'+')
        self.assertIsNone(tokens.read(1))
        tokens.write(spare[1:])
        # A free compiler job does not entitle a third build to a cache lane.
        third = self.request(root)
        self.assertFalse(select.select([third], [], [], 0.05)[0])
        second.close()
        self.assertEqual(third.recv(1), b'+')
        last = tokens.read(8)
        self.assertEqual(len(last), 1)
        tokens.write(last)

    def test_abrupt_exit_and_cancelled_waiter_do_not_strand_the_only_job(self):
        with BuildBudget(1, 1, '1').session() as settings:
            root = Path(settings['TERRANE_TEST_BUILD_POOL'])
            first = self.request(root)
            self.assertEqual(first.recv(1), b'+')
            self.request(root).close()
            first.close()
            result = subprocess.run([
                sys.executable, '-c',
                'import os, socket, sys; s = socket.socket(socket.AF_UNIX); '
                's.connect(sys.argv[1]); os._exit(7 if s.recv(1) == b"+" else 1)',
                str(root / 'admit'),
            ], timeout=5)
            self.assertEqual(result.returncode, 7)
            with self.request(root) as final:
                self.assertEqual(final.recv(1), b'+')
        self.assertFalse(root.exists())

    def test_returned_borrowed_jobs_do_not_warn(self):
        stderr = io.StringIO()
        with redirect_stderr(stderr), BuildBudget(2, 4, '4').session() as settings:
            root = Path(settings['TERRANE_TEST_BUILD_POOL'])
            with (root / 'jobs').open('r+b', buffering=0) as tokens:
                first = self.request(root)
                self.assertEqual(first.recv(1), b'+')
                borrowed = tokens.read(3)
                self.assertEqual(len(borrowed), 3)
                tokens.write(borrowed)
                first.close()
        self.assertEqual(stderr.getvalue(), '')

    def test_abrupt_exit_reports_lost_borrowed_jobs_without_refilling(self):
        stderr = io.StringIO()
        with redirect_stderr(stderr), BuildBudget(2, 4, '4').session() as settings:
            root = Path(settings['TERRANE_TEST_BUILD_POOL'])
            surviving = self.enterContext((root / 'jobs').open('r+b', buffering=0))
            os.set_blocking(surviving.fileno(), False)
            result = subprocess.run([
                sys.executable, '-c',
                'import os, socket, sys; '
                's = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1] + "/admit"); '
                'assert s.recv(1) == b"+"; '
                'f = os.open(sys.argv[1] + "/jobs", os.O_RDWR); '
                'assert len(os.read(f, 3)) == 3; os._exit(7)',
                str(root),
            ], timeout=5)
            self.assertEqual(result.returncode, 7)
            first = self.request(root)
            self.assertEqual(first.recv(1), b'+')
            second = self.request(root)
            self.assertFalse(select.select([second], [], [], 0.05)[0])
            second.close()
            first.close()
        self.assertIn('3 of 4 tokens unavailable', stderr.getvalue())
        self.assertEqual(surviving.read(4), b'+')

    def test_explicit_per_cargo_override_still_queues_builds(self):
        with patch.dict(os.environ, {'CARGO_BUILD_JOBS': '2', 'TERRANE_TEST_BUILDS': '1'}, clear=True):
            settings = self.enterContext(BuildBudget.from_environment().session())
        root = Path(settings['TERRANE_TEST_BUILD_POOL'])
        first = self.request(root)
        self.assertEqual(first.recv(1), b'-')
        second = self.request(root)
        self.assertFalse(select.select([second], [], [], 0.05)[0])
        first.close()
        self.assertEqual(second.recv(1), b'-')
        self.assertFalse((root / 'jobs').exists())

    def test_fixed_jobs_fit_small_hosts_without_rounding_up_or_starving_a_build(self):
        for cpus in (1, 3, 7):
            with self.subTest(cpus=cpus), patch.object(os, 'process_cpu_count', return_value=cpus, create=True):
                fixed = BuildBudget.from_environment({})
                self.assertIsNone(fixed.shared_jobs)
                self.assertGreaterEqual(int(fixed.cargo_build_jobs), 1)
                self.assertLessEqual(fixed.native_builds * int(fixed.cargo_build_jobs), cpus)
                single = BuildBudget.from_environment({'TERRANE_TEST_BUILDS': '1'})
                self.assertEqual(int(single.cargo_build_jobs), cpus)

    def test_invalid_or_ambiguous_limits_are_not_silently_relaxed(self):
        for overrides in (
            {'TERRANE_TEST_BUILDS': '0'},
            {'TERRANE_TEST_BUILD_JOBS': 'off'},
            {'TERRANE_TEST_BUILDS': '3', 'TERRANE_TEST_BUILD_JOBS': '2'},
            {'CARGO_BUILD_JOBS': '1', 'TERRANE_TEST_BUILD_JOBS': '8'},
        ):
            with self.subTest(overrides=overrides), patch.dict(os.environ, overrides, clear=True):
                with self.assertRaisesRegex(ValueError, 'TERRANE_TEST_BUILD'):
                    BuildBudget.from_environment()
