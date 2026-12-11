from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from audit_compiler_surfaces import invocation


class FixtureInvocationTest(unittest.TestCase):
    def setUp(self):
        self.temp = TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / 'src').mkdir()
        (self.root / 'src/lib.rs').write_text('pub fn probe() {}')
        self.manifest = self.root / 'Cargo.toml'

    def configure(self, extra):
        self.manifest.write_text('[package]\nname="test-fixture"\nversion="0.1.0"\nedition="2024"\n' + extra)

    def test_optional_and_default_features_are_not_flattened(self):
        self.configure('[features]\ndefault=["common"]\ncommon=[]\nexperimental=["common"]\n')
        def flags(features, defaults):
            cmd, error = invocation(self.manifest, features, defaults)
            self.assertIsNone(error)
            args, _, _ = cmd
            return {s for s in args if s.startswith('feature=')}
        self.assertEqual(flags([], False), set())
        self.assertEqual(flags([], True), {'feature="default"', 'feature="common"'})
        self.assertEqual(flags(['experimental'], False), {'feature="experimental"', 'feature="common"'})
        self.assertIsNone(invocation(self.manifest, ['unregistered'], False)[0])

    def test_disabled_autolib_requires_an_explicit_target(self):
        self.configure('autolib=false\n')
        cmd, reason = invocation(self.manifest, [], False)
        self.assertIsNone(cmd)
        self.assertIn('auto-discovery disabled', reason)
        self.configure('autolib=false\n[lib]\n')
        cmd, reason = invocation(self.manifest, [], False)
        self.assertIsNone(reason)
        self.assertEqual(cmd[1], self.root / 'src/lib.rs')

    def test_graph_or_build_script_is_not_an_empty_success(self):
        self.configure('[target.\'cfg(unix)\'.dependencies]\nextra="1"\n')
        self.assertIn('dependency resolution', invocation(self.manifest, [], False)[1])
        self.configure('')
        (self.root / 'build.rs').touch()
        self.assertIn('build script', invocation(self.manifest, [], False)[1])
        self.configure('build=false\n')
        self.assertIsNone(invocation(self.manifest, [], False)[1])
