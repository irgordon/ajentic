"""Regression checks for the source-size guard and its explicit exceptions."""

import json
import subprocess
import tempfile
import unittest
from pathlib import Path

import validate_source_size as sizes


class SourceSizeTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.path = "core/src/example.rs"
        self.file = self.root / self.path
        self.file.parent.mkdir(parents=True)

    def write_lines(self, count):
        self.file.write_bytes(b"line\n" * count)

    def issues(self, exceptions=None):
        return sizes.validate(self.root, [self.path], exceptions or {})

    def exception(self, count):
        return {self.path: {"lines": count, "reason": "Existing reviewed module"}}

    def test_limit_passes(self):
        self.write_lines(1200)
        self.assertEqual(self.issues(), [])

    def test_new_oversized_source_is_rejected(self):
        self.write_lines(1201)
        self.assertIn("exceeds 1200", self.issues()[0])

    def test_existing_reviewed_size_passes(self):
        self.write_lines(1300)
        self.assertEqual(self.issues(self.exception(1300)), [])

    def test_exception_growth_is_rejected(self):
        self.write_lines(1301)
        self.assertIn("exceeds reviewed exception 1300", self.issues(self.exception(1300))[0])

    def test_exception_must_ratchet_after_reduction(self):
        self.write_lines(1299)
        self.assertIn("lower reviewed exception", self.issues(self.exception(1300))[0])

    def test_exception_removed_when_under_limit(self):
        self.write_lines(1200)
        self.assertIn("remove obsolete exception", self.issues(self.exception(1300))[0])

    def test_deleted_file_exception_is_rejected(self):
        self.assertIn("stale exception", sizes.validate(self.root, [], self.exception(1300))[0])

    def test_missing_tracked_file_is_rejected(self):
        self.assertIn("expected a regular tracked source", self.issues()[0])

    def test_line_count_includes_unterminated_final_line(self):
        self.file.write_bytes(b"first\r\nsecond")
        self.assertEqual(sizes.physical_lines(self.file), 2)

    def test_only_tracked_source_files_are_counted(self):
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        self.write_lines(1)
        untracked = self.root / "core/src/untracked.rs"
        untracked.write_text("not tracked\n", encoding="utf-8")
        metadata = self.root / "core/src/metadata.json"
        metadata.write_text("{}\n", encoding="utf-8")
        subprocess.run(["git", "add", self.path, str(metadata)], cwd=self.root, check=True)
        self.assertEqual(sizes.tracked_sources(self.root), [self.path])

    def test_exception_requires_reason_and_integer(self):
        manifest = self.root / sizes.EXCEPTIONS
        manifest.parent.mkdir()
        for entry in (
            {"lines": 1300, "reason": ""},
            {"lines": True, "reason": "Existing source"},
            {"lines": 1200, "reason": "Existing source"},
        ):
            with self.subTest(entry=entry):
                manifest.write_text(json.dumps({self.path: entry}), encoding="utf-8")
                with self.assertRaises(ValueError):
                    sizes.load_exceptions(self.root)

    def test_duplicate_exception_is_rejected(self):
        manifest = self.root / sizes.EXCEPTIONS
        manifest.parent.mkdir()
        manifest.write_text('{"file": {}, "file": {}}', encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "Duplicate exception"):
            sizes.load_exceptions(self.root)


if __name__ == "__main__":
    unittest.main()
