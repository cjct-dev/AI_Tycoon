"""Check SteamPipe staging offline with disposable, deliberately incomplete depots."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from steam_preview import FILES, check_depot


class Preview(unittest.TestCase):
    def setUp(self):
        storage = tempfile.TemporaryDirectory(prefix="Steam preview ü ")
        self.addCleanup(storage.cleanup)
        self.root = Path(storage.name).resolve()
        self.script = self.root / "tools/steam_preview.py"
        self.script.parent.mkdir()
        shutil.copyfile(Path(__file__).with_name(self.script.name), self.script)
        self.content = self.root / "dist"
        for system, entries in FILES.items():
            for entry in (*entries, "ThirdParty.txt"):
                file = self.content / system / entry
                file.parent.mkdir(parents=True, exist_ok=True)
                file.write_bytes(b"test content")
            (self.content / system / entries[0]).chmod(0o755)

    def run_command(self, *args, success=True):
        result = subprocess.run([sys.executable, self.script, *args], cwd=self.root,
                                capture_output=True, timeout=10)
        self.assertEqual(result.returncode == 0, success, result.stderr)
        path = self.content / "app_build_preview.vdf"
        self.assertEqual(path.is_file(), success)
        if success:
            return path.read_text(encoding="utf-8")

    def test_preview_maps_only_the_requested_platforms(self):
        for systems in [list(FILES), ["linux"], ["macos", "windows"]]:
            with self.subTest(systems=systems):
                args = [arg for i, system in enumerate(systems)
                        for arg in (f"--{system}", str(21+i))]
                doc = self.run_command("--app", "20", *args)
                self.assertIn('"AppID" "20"', doc)
                self.assertIn('"Preview" "1"', doc)
                self.assertNotIn("SetLive", doc)
                self.assertNotIn("LocalServer", doc)
                self.assertEqual(doc.count('"Recursive" "1"'), len(systems))
                for name in FILES:
                    directory = (self.content / name).as_posix()
                    self.assertEqual(f'"{directory}"' in doc, name in systems)

    def test_requires_runtime_license_executable_and_metadata(self):
        for system, entries in FILES.items():
            for entry in (*entries, "ThirdParty.txt"):
                file = self.content / system / entry
                for empty in (False, True):
                    with self.subTest(system=system, entry=entry, empty=empty):
                        if empty:
                            file.write_bytes(b"")
                        else:
                            file.unlink()
                        with self.assertRaisesRegex(ValueError, "Missing or empty"):
                            check_depot(self.content, system)
                        file.write_bytes(b"restored")
                        file.chmod(0o755)
                check_depot(self.content, system)
        (self.content / "linux/libSDL2-2.0.so.0").unlink()
        self.run_command("--app", "20", "--linux", "23", success=False)

    @unittest.skipUnless(os.name == "posix", "POSIX file modes")
    def test_game_requires_execute_permission(self):
        for system in ("linux", "macos"):
            (self.content / system / FILES[system][0]).chmod(0o644)
            with self.assertRaisesRegex(ValueError, "execute permission"):
                check_depot(self.content, system)

    def test_ids_are_checked_before_creating_a_preview(self):
        for args in [("--app", "20"), ("--app", "-1", "--linux", "3"),
                     ("--app", "1", "--linux", "0"),
                     ("--app", "1", "--linux", "4", "--windows", "4")]:
            self.run_command(*args, success=False)


if __name__ == "__main__":
    unittest.main()
