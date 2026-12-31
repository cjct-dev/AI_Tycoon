"""Create a portable source archive without build outputs, local settings or saves."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent.parent
TOP = (".gitattributes", ".gitignore", "build.rs", "Cargo.lock", "Cargo.toml", "README.md")
FOLDERS = (".github/workflows", "assets", "docs", "src", "tests", "tools")
SUFFIXES = {".bin", ".icns", ".ico", ".json", ".md", ".png", ".py", ".qoi", ".rc",
            ".rs", ".txt", ".yml"}


def paths():
    yield from (ROOT / name for name in TOP)
    for folder in FOLDERS:
        root = ROOT / folder
        for path in sorted(root.rglob("*"), key=Path.as_posix):
            if path.suffix not in SUFFIXES or path.is_symlink() or not path.is_file():
                continue
            if any(part.startswith(".") or part == "__pycache__" or not part.isprintable()
                   for part in path.relative_to(root).parts):
                continue
            # Only published migration fixtures belong in the source archive.
            if path.suffix == ".json" and not (path.parent == ROOT / "tests/data"
                                                and path.name.startswith("frontier-v")):
                continue
            yield path


def build():
    dest = ROOT / "dist" / "frontier-lab-source.zip"
    dest.parent.mkdir(exist_ok=True)
    files = list(paths())
    with TemporaryDirectory(dir=dest.parent) as folder:
        temp = Path(folder) / dest.name
        with ZipFile(temp, "w") as package:
            for path in files:
                relative = path.relative_to(ROOT).as_posix()
                # ZipInfo's fixed timestamp and explicit mode make repeat builds stable.
                entry = ZipInfo(f"frontier-lab/{relative}")
                entry.create_system = 3
                entry.external_attr = 0o100644 << 16
                package.writestr(entry, path.read_bytes(), compress_type=ZIP_DEFLATED)
        with ZipFile(temp) as package:
            if package.testzip() is not None or len(package.namelist()) != len(files):
                raise RuntimeError("Source archive verification failed")
        temp.replace(dest)
    print(f"{dest}    {len(files)} files")


if __name__ == "__main__":
    build()
