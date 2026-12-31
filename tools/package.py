"""Stage a native desktop depot. --build uses SDL2 source in target/sdl-source."""
import argparse
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parent.parent
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
OS = {"Linux": "linux", "Windows": "windows", "Darwin": "macos"}[platform.system()]
DIST = ROOT / "dist"
PREFIX = ROOT / "target/sdl"
SOURCE = ROOT / "target/sdl-source"
TARGETS = ["x86_64-apple-darwin", "aarch64-apple-darwin"]
ENV = dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_AUDIODRIVER="dummy")


MACOS_MINIMUM = "11.0"


def mac_build():
    major, minor, patch = map(int, VERSION.split("."))
    value = os.environ.get("FRONTIER_BUILD_NUMBER", str(major * 10000 + minor * 100 + patch))
    if not value.isascii() or not value.isdecimal() or int(value) <= 0:
        raise SystemExit("FRONTIER_BUILD_NUMBER must be a positive integer.")
    return value


def run(*cmd):
    subprocess.run(cmd, check=True, env=ENV, cwd=ROOT)


def prepend(name, path):
    previous = ENV.get(name)
    ENV[name] = str(path) + (os.pathsep + previous if previous else "")


def windows_icon():
    sdk = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
    rc = shutil.which("rc") or next(iter(sorted(sdk.glob("*/x64/rc.exe"), reverse=True)), None)
    if rc is None:
        raise SystemExit("Install the Windows SDK resource compiler for desktop packaging.")
    resource = ROOT / "target/frontier.res"
    run(rc, "/fo", resource, "assets/frontier.rc")
    ENV["FRONTIER_WINDOWS_RESOURCE"] = str(resource)


def build():
    if OS == "macos":
        ENV["MACOSX_DEPLOYMENT_TARGET"] = MACOS_MINIMUM
    config = {"macos": ["-DCMAKE_OSX_ARCHITECTURES=x86_64;arm64",
                        f"-DCMAKE_OSX_DEPLOYMENT_TARGET={MACOS_MINIMUM}"],
              "linux": ["-DCMAKE_INSTALL_LIBDIR=lib"], "windows": ["-A", "x64"]}[OS]
    run("cmake", "-S", SOURCE, "-B", "target/sdl-build", *config,
        f"-DCMAKE_INSTALL_PREFIX={PREFIX}", "-DCMAKE_BUILD_TYPE=Release",
        "-DSDL_STATIC=OFF", "-DSDL_SHARED=ON", "-DSDL_TEST=OFF", "-DSDL_TESTS=OFF")
    run("cmake", "--build", "target/sdl-build", "--config", "Release", "--parallel", "4")
    run("cmake", "--install", "target/sdl-build", "--config", "Release")
    ENV["SDL2_LIB_DIR"] = str(PREFIX / "lib")
    prepend("PATH", PREFIX / "bin")
    if OS == "windows":
        windows_icon()
    else:
        prepend("DYLD_LIBRARY_PATH" if OS == "macos" else "LD_LIBRARY_PATH", PREFIX / "lib")
    run("cargo", "test", "--locked")
    run("cargo", "test", "--locked", "native_events", "--", "--ignored")
    if OS == "macos":
        for target in TARGETS:
            run("cargo", "build", "--release", "--locked", "--target", target)
    else:
        run("cargo", "build", "--release", "--locked")


def notices(dest, sdl_license, crates):
    with (dest / "ThirdParty.txt").open("w", encoding="utf-8") as file:
        def add(label, path):
            file.write(f"\n{label}\n\n{path.read_text(encoding='utf-8')}\n")

        add("Adwaita Sans", ROOT / "assets/Adwaita-LICENSE.txt")
        add("Simple DirectMedia Layer", sdl_license)
        for crate in crates:
            if crate["source"]:
                folder = Path(crate["manifest_path"]).parent
                for path in sorted(folder.glob("LICENSE-*")):
                    if path.name in ("LICENSE-MIT", "LICENSE-UNICODE"):
                        add(crate["name"] + " " + crate["version"], path)


def stage_guides(dest):
    """Keep the offline guides together with the screenshots they link to."""
    docs = ROOT / "docs"
    guides = ("field-guide.md", "academy.md", "history.md")
    pictures = set()
    for name in guides:
        text = (docs / name).read_text(encoding="utf-8").replace("../README.md", "Play.txt")
        (dest / name).write_text(text, encoding="utf-8")
        for link in re.findall(r"\]\(([^)\s]+)\)", text):
            path = link.partition("#")[0]
            if not path or path.startswith(("https://", "http://")) or path in (*guides, "Play.txt"):
                continue
            if not re.fullmatch(r"[a-z0-9-]+\.png", path):
                raise ValueError(f"Unsupported local link in {name}: {path}")
            pictures.add(path)
    for name in sorted(pictures):
        shutil.copy2(docs / name, dest / name)


def stage(dest, local, shared_sdl=None, license_file=None, executable=None):
    binary = "frontier-lab.exe" if OS == "windows" else "frontier-lab"
    if local and OS != "linux":
        raise SystemExit("Local staging is for a system-linked Linux build.")
    if not local:
        license_file = SOURCE / "LICENSE.txt"
    elif shared_sdl:
        shutil.copy2(shared_sdl, dest / "libSDL2-2.0.so.0")
    else:
        if license_file is None:
            candidates = (Path("/usr/share/licenses/sdl2-compat/LICENSE.txt"),
                          Path("/usr/share/doc/libsdl2-2.0-0/copyright"))
            license_file = next((p for p in candidates if p.is_file()), None)
        if not license_file or not license_file.is_file():
            raise SystemExit("SDL2 notices not found. Pass --sdl-license PATH for the installed runtime.")
        (dest / "Runtime.txt").write_text("Requires the system SDL2 runtime.\n", encoding="utf-8")
    info = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version=1", "--locked", "--offline"], cwd=ROOT, env=ENV))
    target = Path(info["target_directory"])
    notices(dest, license_file, info["packages"])
    stage_guides(dest)
    (dest / "Play.txt").write_text(
        f"Frontier Lab   {VERSION}\n\n"
        "Start the beginner tour to meet Pip. Click your lab name to choose a founder.\n"
        "Space pauses time. Use 1 to 8 for lab panels, F1 for help and Esc for the menu.\n"
        "F2 manages three save slots. S saves now. M toggles sound effects.\n"
        "The game starts fullscreen. Press F11 or choose Switch to windowed in the Esc menu.\n"
        "Use the model map in Projects to pin a goal and see one way to reach it.\n"
        "Learn at your own pace in the Academy. The game runs offline and saves locally.\n\n"
        "Read field-guide.md for strategy, academy.md for the optional lessons and\n"
        "history.md for the story of the field and links to the original research.\n\n"
        "Save folder (unless FRONTIER_LAB_HOME is set)\n"
        + {"linux": "$XDG_DATA_HOME/FrontierLab or ~/.local/share/FrontierLab",
           "macos": "~/Library/Application Support/FrontierLab",
           "windows": r"%APPDATA%\FrontierLab"}[OS] + "\n\n"
        "If a save changes elsewhere, this session moves to another slot. With all three\n"
        "occupied, it goes to a separate recovery-*.json. To restore it, close the game,\n"
        "back up the folder, move lab-3.json to a safe place, then copy the recovery\n"
        "file to lab-3.json. Open slot 3 from F2 when you return.\n\n"
        "If a newer file blocks startup, back up the entire save directory before\n"
        "making any changes. Move the file named in the error to a safe location.\n"
        "Copy the recovery file to that exact path to restore the active lab.\n",
        encoding="utf-8")
    if OS == "linux":
        shutil.copy2(ROOT / "assets/frontier-lab.png", dest)
    if OS == "macos":
        contents = dest / "Frontier Lab.app/Contents"
        lib = contents / "Frameworks/libSDL2-2.0.0.dylib"
        app = contents / "MacOS" / binary
        lib.parent.mkdir(parents=True)
        (contents / "Resources").mkdir()
        shutil.copy2(ROOT / "assets/frontier-lab.icns", contents / "Resources")
        app.parent.mkdir()
        shutil.copy2(PREFIX / "lib/libSDL2.dylib", lib)
        run("lipo", "-create", *(target / t / "release" / binary for t in TARGETS),
            "-output", app)
        app.chmod(0o755)
        for item in (lib, app):
            run("lipo", item, "-verify_arch", "x86_64", "arm64")
        with (contents / "Info.plist").open("wb") as file:
            plistlib.dump(dict(CFBundleExecutable=binary, CFBundleName="Frontier Lab",
                                CFBundleIdentifier="games.frontierlab.desktop",
                                CFBundleVersion=mac_build(), CFBundleShortVersionString=VERSION,
                                LSMinimumSystemVersion=MACOS_MINIMUM,
                                CFBundleIconFile="frontier-lab.icns",
                                CFBundlePackageType="APPL", NSHighResolutionCapable=True), file)
        # Support either absolute or @rpath install names in an SDL build.
        for line in subprocess.check_output(["otool", "-L", app], text=True).splitlines():
            if "libSDL2" in line:
                old = line.rsplit(" (", 1)[0].strip()
                if old != "@rpath/" + lib.name:
                    run("install_name_tool", "-change", old, "@rpath/" + lib.name, app)
        run("codesign", "--force", "--sign", "-", lib)
        run("codesign", "--force", "--sign", "-", contents.parent)
        run("codesign", "--verify", "--deep", "--strict", contents.parent)
    else:
        app = dest / binary
        shutil.copy2(executable or target / "release" / binary, app)
        if not local:
            runtime = "bin/SDL2.dll" if OS == "windows" else "lib/libSDL2-2.0.so.0"
            shutil.copy2(PREFIX / runtime, dest / Path(runtime).name)
    # Run without any helper library paths from the build.
    env = dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_AUDIODRIVER="dummy")
    for name in ("LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "DYLD_FALLBACK_LIBRARY_PATH"):
        env.pop(name, None)
    with tempfile.TemporaryDirectory() as home:
        env["FRONTIER_LAB_HOME"] = home
        subprocess.run([app, "--smoke"], env=env, check=True, timeout=30, cwd=dest)
        if list(Path(home).iterdir()):
            raise RuntimeError("Smoke mode wrote to the save folder.")
    if OS == "linux" and (shared_sdl or not local):
        linked = subprocess.check_output(["ldd", app], env=env, text=True)
        if str(dest / "libSDL2-2.0.so.0") not in linked:
            raise RuntimeError(f"Bundled SDL2 was not used\n{linked}")


def archive_member(info):
    # Preserve executable modes without publishing the build account.
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    return info


if __name__ == "__main__":
    args = argparse.ArgumentParser()
    args.add_argument("--build", action="store_true")
    args.add_argument("--bundle-sdl", type=Path, help="Prebuilt Linux x64 libSDL2-2.0.so.0")
    args.add_argument("--sdl-license", type=Path, help="Notices for the local SDL2 runtime")
    args.add_argument("--executable", type=Path, help="Linux release built by tools/linux_runtime.py")
    parsed = args.parse_args()
    if parsed.executable and not parsed.bundle_sdl:
        args.error("--executable requires --bundle-sdl")
    if parsed.bundle_sdl and (parsed.build or not parsed.sdl_license):
        args.error("--bundle-sdl requires --sdl-license and a local Linux build")
    if parsed.build:
        build()
        local = False
    else:
        local = True
    DIST.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=DIST) as directory:
        folder = Path(directory) / OS
        folder.mkdir()
        stage(folder, local, parsed.bundle_sdl, parsed.sdl_license, parsed.executable)
        name = f"frontier-lab-{OS}" + ("-system" if local and not parsed.bundle_sdl else "") + ".tar.gz"
        package = Path(directory) / name
        with tarfile.open(package, "w:gz", compresslevel=6) as archive:
            archive.add(folder, arcname=OS, filter=archive_member)
        print(package.replace(DIST / name))
        # Keep tar for depot staging, and provide double-clickable archives
        # for the desktop platforms whose users normally open ZIP files.
        if OS in ("windows", "macos"):
            package = Path(directory) / f"frontier-lab-{OS}.zip"
            if OS == "windows":
                shutil.make_archive(str(package.with_suffix("")), "zip",
                                    root_dir=directory, base_dir=OS)
            else:
                run("ditto", "-c", "-k", "--keepParent", folder, package)
            print(package.replace(DIST / package.name))
