import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import submit


class SnapshotTests(unittest.TestCase):
    def test_locked_versions_and_source_disambiguation(self):
        def package(name, version, source=None, dependencies=()):
            result = f'[[package]]\nname = "{name}"\nversion = "{version}"\n'
            if source:
                result += f'source = "{source}"\n'
            return result + f'dependencies = {json.dumps(dependencies)}\n'

        other = 'registry+https://example.org/index'
        data = ('version = 4\n' + package(submit.ROOT, '0.0.0', dependencies=['a', 'local'])
                + package('a', '1.0.0', submit.REGISTRY, [f'b 1.0.0 ({submit.REGISTRY})', 'b 2.0.0'])
                + package('b', '1.0.0', submit.REGISTRY) + package('b', '2.0.0', submit.REGISTRY)
                + package('local', '1', dependencies=[f'b 1.0.0 ({other})']) + package('b', '1.0.0', other))
        resolved = submit.manifest('nested/lock', data.encode())['resolved']
        a, b1, b2 = ('pkg:cargo/a@1.0.0', 'pkg:cargo/b@1.0.0', 'pkg:cargo/b@2.0.0')
        self.assertEqual(set(resolved), {a, b1, b2})
        self.assertEqual(resolved[a], dict(package_url=a, relationship='direct', dependencies=[b1, b2]))
        self.assertEqual(resolved[b1]['relationship'], 'indirect')

    def test_missing_dependency_of_unreported_package(self):
        for source in (None, 'git+https://example.org/repo', 'registry+https://example.org/index'):
            with self.subTest(source=source):
                data = (f'version = 4\n[[package]]\nname = "{submit.ROOT}"\nversion = "0.0.0"\n'
                        'dependencies = ["bridge"]\n[[package]]\nname = "bridge"\nversion = "1.0.0"\n'
                        'dependencies = ["missing-crate"]\n')
                if source:
                    data += f'source = "{source}"\n'
                with self.assertRaisesRegex(ValueError, 'missing-crate'):
                    submit.manifest(submit.LOCK, data.encode())

    def test_scan_uses_committed_regular_files_only(self):
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, GIT_AUTHOR_NAME='Test',
                GIT_COMMITTER_NAME='Test', GIT_AUTHOR_EMAIL='test@example.org', GIT_COMMITTER_EMAIL='test@example.org'):
            previous = Path.cwd()
            os.chdir(tmp)
            try:
                def git(*args):
                    return subprocess.check_output(['git', *args])
                git('init', '-q'); git('commit', '-qm', 'empty', '--allow-empty')
                self.assertEqual(submit.manifests('HEAD'), {})
                p = Path('nested dir') / submit.LOCK
                p.parent.mkdir(); p.write_text('version = 4\npackage = []\n')
                git('add', str(p)); git('commit', '-qm', 'tracked')
                p.write_text('not TOML'); Path(submit.LOCK).write_text('not tracked')
                self.assertEqual(submit.manifests('HEAD')[str(p)]['file']['source_location'], str(p))
                git('commit', '-qam', 'invalid')
                with self.assertRaisesRegex(ValueError, 'invalid lockfile'):
                    submit.manifests('HEAD')
                p.unlink(); p.symlink_to('../secret'); git('commit', '-qam', 'link')
                with self.assertRaisesRegex(ValueError, 'regular tracked file'):
                    submit.manifests('HEAD')
            finally:
                os.chdir(previous)

    @patch('submit.http.client.HTTPSConnection')
    def test_post_and_rejection(self, connection):
        client = connection.return_value
        response = client.getresponse.return_value
        response.status = 201
        args = ({'manifests': {}}, 'https://api.example.org/api/v3', 'org/repo', 'test-token')
        submit.submit(*args)
        method, path = client.request.call_args.args
        self.assertEqual((method, path), ('POST', '/api/v3/repos/org/repo/dependency-graph/snapshots'))
        self.assertEqual(json.loads(client.request.call_args.kwargs['body']), args[0])
        self.assertEqual(client.request.call_args.kwargs['headers']['Authorization'], 'Bearer test-token')
        response.status = 403
        with self.assertRaisesRegex(RuntimeError, '403'):
            submit.submit(*args)


if __name__ == '__main__':
    unittest.main()
