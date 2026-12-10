"""Offline validation of pinned projection inputs and allowed lock promotions."""

from pathlib import Path
import tempfile
import unittest

if __package__:
    from . import projection_reference_capture as reference
else:
    import projection_reference_capture as reference


SUBJECT = b'''[package]
name = "terrane_dependency_projection"
version = "0.0.0"
edition = "2024"

[dependencies.fixture]
version = "=1.2.3"
default-features = false
features = ["derive"]

[workspace]
'''


def registry_package(name, version, checksum, *edges):
    dependencies = ', '.join(f'"{edge}"' for edge in edges)
    return f'''[[package]]
name = "{name}"
version = "{version}"
source = "{reference.CRATES_IO}"
checksum = "{checksum * 64}"
dependencies = [{dependencies}]

'''


def lock(*root_edges):
    direct = ', '.join(f'"{edge}"' for edge in root_edges)
    return (
        'version = 4\n\n'
        + registry_package("fixture", "1.2.3", "a", "owner 2.1.0", "owner 3.0.0", "unrelated")
        + registry_package("owner", "2.1.0", "b")
        + registry_package("owner", "3.0.0", "c")
        + registry_package("unrelated", "1.0.0", "d")
        + f'''[[package]]
name = "terrane_dependency_projection"
version = "0.0.0"
dependencies = [{direct}]
'''
    ).encode()


class ProjectionCapturePinTests(unittest.TestCase):
    def test_work_directory_cannot_overlap_subject(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            subject = root / "reference"
            subject.mkdir()
            alias = root / "alias"
            alias.symlink_to(subject, target_is_directory=True)
            for work in (root, subject, subject / "staging", alias / "staging"):
                with self.subTest(work=work):
                    with self.assertRaisesRegex(ValueError, "must not overlap the reference subject"):
                        reference.capture(subject, work, "nonexistent-terrane")

    def test_invalid_pin_is_rejected_before_staging(self):
        cases = [
            (SUBJECT.replace(b'"=1.2.3"', b'"1.2.3"'), lock("fixture"), "exact"),
            (SUBJECT.replace(b'features = ["derive"]', b'path = "../fixture"'), lock("fixture"), "overrides"),
            (SUBJECT, lock("fixture").replace(b'version = "1.2.3"', b'version = "1.2.4"'), "not in the pinned"),
            (SUBJECT, lock("fixture", "owner 2.1.0"), "exactly the package"),
        ]
        for manifest, cargo_lock, diagnostic in cases:
            with self.subTest(diagnostic=diagnostic), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                subject = root / "reference"
                subject.mkdir()
                (subject / "subject.toml").write_bytes(manifest)
                (subject / reference.LOCK_FILE).write_bytes(cargo_lock)
                work = root / "work"
                with self.assertRaisesRegex(ValueError, diagnostic):
                    reference.capture(subject, work, "nonexistent-terrane")
                self.assertFalse(work.exists())

    def test_only_reported_pinned_root_edges_can_be_promoted(self):
        pinned, edges = reference._lock(lock("fixture"))
        owners = [{"package": "owner", "version": "=2.1.0"}]
        promoted = lock("fixture", "owner 2.1.0")
        reference._effective_lock(promoted, pinned, edges, owners)
        for invalid in (
            lock("fixture", "owner 3.0.0"),
            lock("fixture", "unrelated"),
            lock("owner 2.1.0"),
        ):
            with self.subTest(root_lock=invalid[-42:]), self.assertRaisesRegex(ValueError, "direct edges"):
                reference._effective_lock(invalid, pinned, edges, owners)
        changed_checksum = promoted.replace(b'c' * 64, b'e' * 64)
        with self.assertRaisesRegex(ValueError, "pinned native dependency lock graph"):
            reference._effective_lock(changed_checksum, pinned, edges, owners)


if __name__ == "__main__":
    unittest.main()
