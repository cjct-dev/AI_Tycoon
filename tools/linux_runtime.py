"""Build and test with an installed Steam Linux Runtime 2 library set.

Pass the trusted, local soldier_platform_*/files directory. The build uses
only transient symlinks to its libraries. Packaging copies SDL2 Classic
and its notices, never the runtime or loader.
"""
import argparse
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile

from test_linux import verify

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "target/linux-soldier"
LOADER = "ld-linux-x86-64.so.2"
SDL = "libSDL2-2.0.so.0"
LINK_LIBS = ("c", "dl", "rt", "m", "pthread", "util", "resolv", "gcc_s", "SDL2")


def links(files, work):
    """Index by ELF SONAME to support runtime installs without dev symlinks."""
    libs, link = work / "libs", work / "link"
    libs.mkdir()
    link.mkdir()
    runtime = files / "lib/x86_64-linux-gnu"
    for source in (runtime / "sdl2-classic", runtime / "pulseaudio", runtime):
        for item in sorted(source.glob("*.so*")):
            if not item.is_file():
                continue
            info = subprocess.run(["readelf", "-d", item], capture_output=True, text=True,
                                  env=dict(os.environ, LC_ALL="C"))
            match = re.search(r"\(SONAME\).*?\[([^]/]+)\]", info.stdout)
            if not match or match[1] in (".", ".."):
                continue
            dest = libs / match[1]
            if not dest.exists():
                dest.symlink_to(item)
    if not (libs / LOADER).is_file() or "sdl2-classic" not in (libs / SDL).resolve().parts:
        raise RuntimeError("Need the x86-64 runtime with its SDL2 Classic library")
    for name in LINK_LIBS:
        source, = (libs / SDL,) if name == "SDL2" else tuple(libs.glob(f"lib{name}.so.*"))
        (link / f"lib{name}.so").symlink_to(source)
    return libs, link


def build(work, libs, link):
    obj = work / "stat.o"
    subprocess.run(["rustc", "--edition=2024", "--emit=obj", "--crate-type=lib",
                    "-Copt-level=3", "-Cpanic=abort", "-o", obj, "tools/linux_abi.rs"],
                   cwd=ROOT, check=True)
    subprocess.run(["cargo", "rustc", "--bin", "frontier-lab", "--target-dir", BUILD,
                    "--offline", "--locked", "--release", "--",
                    "-C", "link-arg=-Wl,--wrap=stat64,--wrap=fstat64",
                    "-C", f"link-arg={obj}", "-L", f"native={link}",
                    "-C", "link-arg=-Xlinker", "-C", f"link-arg=-rpath-link={libs}"],
                   cwd=ROOT, check=True)
    return BUILD / "release/frontier-lab"


def check(app, libs):
    prefix = [libs / LOADER, "--inhibit-cache", "--library-path", libs]
    report = subprocess.check_output([*prefix, "--list", app], text=True)
    (BUILD / "dependencies.txt").write_text(report, encoding="utf-8")
    loaded = []
    for line in report.splitlines():
        if " => " not in line:
            continue
        name, location = line.strip().split(" => ", 1)
        if name.startswith("/"):
            # The interpreter itself is the selected runtime loader.
            if not name.endswith("/" + LOADER):
                raise RuntimeError(f"Unexpected interpreter {line}")
            continue
        if not location.startswith(str(libs / name) + " ("):
            raise RuntimeError(f"Dependency outside selected runtime: {line}")
        loaded.append(name)
    if not {"libc.so.6", SDL}.issubset(loaded):
        raise RuntimeError("Could not verify the selected libc and SDL2")
    print(f"Loaded {len(loaded)} dependencies from selected runtime")
    verify(app, "dummy", prefix)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", type=Path)
    parser.add_argument("--package", action="store_true",
                        help="Also stage the bundled Linux archive in dist")
    args = parser.parse_args()
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        parser.error("Run on a native x86_64 GNU/Linux build host")
    files = args.files.resolve(strict=True)
    BUILD.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD) as folder:
        work = Path(folder)
        libs, link = links(files, work)
        app = build(work, libs, link)
        check(app, libs)
        if args.package:
            subprocess.run([sys.executable, "tools/package.py", "--executable", app,
                            "--bundle-sdl", libs / SDL,
                            "--sdl-license", files / "share/doc/libsdl2-classic/copyright"],
                           check=True, cwd=ROOT)
        print(app)
