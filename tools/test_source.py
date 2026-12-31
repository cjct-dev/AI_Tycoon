"""Validate source packaging in a disposable checkout."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import package
import source


class SourceArchive(unittest.TestCase):
    def test_each_packaged_guide_includes_its_illustrations(self):
        with tempfile.TemporaryDirectory() as directory:
            dest = Path(directory)
            package.stage_guides(dest)
            text = (dest / "field-guide.md").read_text(encoding="utf-8")
            self.assertIn("(Play.txt)", text)
            for name in ("backtest", "leakage", "agent", "linked-study", "linked-result"):
                image = dest / f"{name}.png"
                self.assertEqual(image.read_bytes(), (package.ROOT / "docs" / image.name).read_bytes())

    def test_only_project_files_ship_and_the_archive_is_repeatable(self):
        with tempfile.TemporaryDirectory(prefix="Frontier ü ") as directory:
            root = Path(directory)
            required = (*source.TOP, ".github/workflows/desktop.yml", "assets/lab/icon.qoi",
                        "src/ui/layout.rs", "tests/pilots/mod.rs", "tests/data/frontier-v2.json",
                        "tools/source.py")
            private = ("tools/.venv/module.py", "tools/__pycache__/old.py",
                       "tools/preferences.json", "src/lab-2.json", "tests/data/lab.json",
                       "tests/recovery-1.json", "target/debug/output.rs")
            for name in (*required, *private):
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(name.encode())
            with patch.object(source, "ROOT", root):
                source.build()
                path = root / "dist/frontier-lab-source.zip"
                with ZipFile(path) as archive:
                    self.assertCountEqual(archive.namelist(), ["frontier-lab/" + s for s in required])
                first = path.read_bytes()
                source.build()
                self.assertEqual(first, path.read_bytes())


if __name__ == "__main__":
    unittest.main()
