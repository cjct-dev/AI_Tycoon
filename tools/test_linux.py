"""Test a Linux game executable and its save lifecycle in a disposable directory."""
import argparse
import json
import os
from pathlib import Path
import select
import shutil
import signal
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent


def verify(app, driver, prefix=()):
    command = [*prefix, app]
    with tempfile.TemporaryDirectory(prefix="lab test ü ") as home:
        folder = Path(home)
        env = dict(os.environ, SDL_VIDEODRIVER=driver, SDL_AUDIODRIVER="dummy",
                   FRONTIER_LAB_HOME=home, LIBGL_ALWAYS_SOFTWARE="1")

        def visit(*, replace=None, check_lock=False):
            # SDL2 translates SIGTERM to a normal quit event on Linux. Run the
            # main loop, including preference selection, exit and final save.
            with subprocess.Popen(command, env=env, cwd=folder, stderr=subprocess.PIPE) as proc:
                try:
                    time.sleep(1.25)
                    assert proc.poll() is None, proc.communicate()
                    if check_lock:
                        other = subprocess.run(command, cwd=home, env=env, timeout=12,
                                               capture_output=True)
                        assert other.returncode == 1 and b"already open" in other.stderr
                        # An unexpected exit must release the lock.
                        proc.kill()
                        proc.wait(timeout=5)
                        return
                    if replace:
                        replace.write_bytes(original_v1)
                    proc.send_signal(signal.SIGTERM)
                    if replace:
                        # Show a warning before the second quit. Waiting for the
                        # log message avoids relying on the renderer frame rate.
                        # A video driver may log diagnostics before the game
                        # detects the conflict. Read chunks until the actual
                        # warning, including when it crosses a pipe read.
                        until = time.monotonic() + 10
                        errors = bytearray()
                        while b"changed elsewhere" not in errors:
                            left = until - time.monotonic()
                            if left <= 0 or not select.select([proc.stderr], [], [], left)[0]:
                                raise AssertionError(("no conflict warning", bytes(errors)))
                            chunk = os.read(proc.stderr.fileno(), 4096)
                            if not chunk:
                                raise AssertionError(("early exit", proc.poll(), bytes(errors)))
                            errors.extend(chunk)
                        proc.send_signal(signal.SIGTERM)
                    _, errors = proc.communicate(timeout=12)
                    assert proc.returncode == 0, (proc.returncode, errors)
                finally:
                    if proc.poll() is None:
                        proc.kill()

        def load(file):
            return json.loads(file.read_bytes())

        settings = folder / "preferences.json"
        save = folder / "lab.json"
        second = folder / "lab-2.json"
        third = folder / "lab-3.json"
        original_v1 = (ROOT / "tests/data/frontier-v1.json").read_bytes()
        subprocess.run([*command, "--smoke"], cwd=home, check=True, timeout=20, env=env)
        assert not list(folder.iterdir())
        # Linux paths can contain bytes outside UTF-8. Exercise the actual CLI boundary.
        capture = folder / os.fsdecode(b"lab-\xff.ppm")
        subprocess.run([*command, capture], cwd=home, check=True, timeout=20, env=env)
        with capture.open("rb") as frame:
            assert frame.readline() == b"P6\n"
            width, height = map(int, frame.readline().split())
            assert frame.readline() == b"255\n"
            assert width > 0 and height > 0 and len(frame.read()) == 3 * width * height
        capture.unlink()
        assert not list(folder.iterdir())
        visit(check_lock=True)
        visit()
        game = load(save)
        assert (game["day"], game["cash"], game["tutorial"]) == (1, 4200, 0)
        original = save.read_bytes()
        if settings.exists():
            assert load(settings)["fullscreen"]
        visit(replace=save)
        assert save.read_bytes() == original_v1
        assert load(second) == game and load(settings)["active"] == 1
        third.write_bytes(original_v1)
        visit(replace=second)
        recovery, = folder.glob("recovery-*.json")
        assert load(recovery) == game
        assert all(path.read_bytes() == original_v1 for path in (save, second, third))
        save.write_bytes(original)
        prefs = dict(active=1, sound=False, fullscreen=False, reduced_motion=True, badges=[1, 1])
        settings.write_text(json.dumps(prefs), encoding="utf-8")
        shutil.copy2(ROOT / "tests/data/frontier-v1.json", second)
        visit()
        migrated = load(second)
        assert (migrated["version"], migrated["day"], migrated["cash"]) == (4, 230, 34989)
        assert len(migrated["library"]["models"]) == 8
        visit()
        assert load(second) == migrated
        prefs["active"] = 2
        settings.write_text(json.dumps(prefs), encoding="utf-8")
        damaged = b'{"version":2,"day":703,"cash":'
        third.write_bytes(damaged)
        visit()
        assert load(third)["cash"] == 4200
        assert [p.read_bytes() for p in folder.glob("*.bak")] == [damaged]
        third.write_bytes(b'{"version":101}')
        check = subprocess.run(command, env=env, cwd=home, timeout=12, capture_output=True)
        assert check.returncode == 1 and b"newer version" in check.stderr
        assert third.read_bytes() == b'{"version":101}'
        assert load(second) == migrated and save.read_bytes() == original
        assert not load(settings)["fullscreen"]
        # A future save can block F2 before the player reaches the office.
        # Verify the recovery instructions on the exact path in the error.
        assert os.fsencode(third) in check.stderr
        future = folder / "newer.json"
        third.rename(future)
        shutil.copy2(recovery, third)
        visit()
        assert load(third) == game and load(recovery) == game
        assert future.read_bytes() == b'{"version":101}'
        assert load(settings)["active"] == 2
        print(f"{driver} launch, locking, migration, sync conflicts, recovery and slot isolation passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--driver", choices=["dummy", "offscreen"], default="dummy")
    args = parser.parse_args()
    verify(args.executable.resolve(strict=True), args.driver)
