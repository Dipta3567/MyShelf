"""Tests for the fake book generator. Run:  python -m unittest test_make_books -v"""

import hashlib
import shutil
import subprocess
import sys
import tempfile
import unittest
import uuid
import zipfile
from pathlib import Path

import make_books as mb

SCRIPT = Path(mb.__file__)


def run(out, *extra):
    return subprocess.run([sys.executable, str(SCRIPT), "--out", str(out), "--workers", "2", *extra],
                          capture_output=True, text=True, encoding="utf-8")


def digest(folder):
    return {p.relative_to(folder).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in folder.rglob("*") if p.is_file()}


class Safety(unittest.TestCase):
    def test_refuses_paths_outside_testdata(self):
        outside = Path(tempfile.gettempdir()) / f"myshelf-{uuid.uuid4().hex}"
        for path in (outside, mb.PROJECT / "myshelf" / "x", mb.TESTDATA / ".." / "x",
                     mb.TESTDATA, Path("C:/"), mb.PROJECT / "testdata-other"):
            result = run(path, "--count", "1")
            self.assertNotEqual(result.returncode, 0, path)
            self.assertIn("REFUSED", result.stderr)
        self.assertFalse(outside.exists())
        self.assertFalse((mb.PROJECT / "x").exists())


class Output(unittest.TestCase):
    def setUp(self):
        self.dir = mb.check_output(mb.TESTDATA / f"unittest-{uuid.uuid4().hex}")

    def tearDown(self):
        # Delete only the folder this test created, after checking its place again.
        if self.dir.exists():
            shutil.rmtree(mb.check_output(self.dir))

    def test_repeatable_and_valid(self):
        a, b = self.dir / "a", self.dir / "b"
        for out in (a, b):
            result = run(out, "--count", "200")
            self.assertEqual(result.returncode, 0, result.stderr)
        first = digest(a)
        self.assertEqual(len(first), 200)
        self.assertEqual(first, digest(b))

        for book in mb.plan(200, 1, 0):
            path = a / book["path"]
            if book["damaged"]:
                continue
            if book["ext"] == "epub":
                with zipfile.ZipFile(path) as z:
                    self.assertIsNone(z.testzip())
                    self.assertEqual(sum(n.startswith("OEBPS/c") and n.endswith(".xhtml") for n in z.namelist()), len(book["chapters"]))
            else:
                data = path.read_bytes()
                start = int(data.rsplit(b"startxref\n", 1)[1].split()[0])
                self.assertTrue(data[start:].startswith(b"xref"))
                self.assertEqual(data.count(b"/Type /Page /Parent"), len(book["chapters"]))

    def test_refuses_folder_with_files(self):
        out = self.dir / "a"
        self.assertEqual(run(out, "--count", "3").returncode, 0)
        self.assertIn("not empty", run(out, "--count", "3").stderr)


class Plan(unittest.TestCase):
    def test_10000_has_every_case(self):
        books = mb.plan(10000, 1, 3)
        self.assertEqual(len({b["path"].lower() for b in books}), 10000)
        self.assertGreaterEqual(sum(b["damaged"] for b in books), 97)
        # One in a hundred is damaged, whatever the size of the library.
        self.assertEqual(sum(b["damaged"] for b in mb.plan(200, 1, 0)), 2)
        self.assertEqual(sum("padding_mb" in b for b in books), 3)
        self.assertEqual({b["kind"] for b in books}, {"original", "volume", "identical", "same_metadata_shorter",
                                                      "renamed", "missing_chapters", "other_translation", "other_cover"})


if __name__ == "__main__":
    unittest.main()
