"""Pack the studio's offline renders. Desks use two QOI keyframes per person.

Size the desks once at export. Other poses store changed pixels. See poses.rs
for the two transparent sentinel values used in these patches.
"""
from argparse import ArgumentParser
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess

POSES = (*range(9), *range(10, 22))


def split_desk(stem):
    """The original IDs are compact (desk315), later ones use desk12_15."""
    spec = stem[4:]
    who, pose = spec.split("_") if "_" in spec else (spec[0], spec[1:])
    return int(who), int(pose)


def desk(who, pose):
    return f"desk{who}_{pose}" if who >= 8 else f"desk{who}{pose}"


def magick(*args):
    subprocess.run(["magick", "-limit", "thread", "1", *args], check=True)


def export(tool, files, target, people=(), originals=None):
    with TemporaryDirectory(prefix=f"lab-{tool}-") as folder:
        root = Path(folder)
        inputs = originals or root
        inputs.mkdir(exist_ok=True, parents=True)
        exe = root / (tool + ".exe" if os.name == "nt" else tool)
        source = Path(__file__).with_name(f"{tool}.rs")
        subprocess.run(["rustc", "--edition=2024", "-O", source, "-o", exe], check=True)
        for file in files:
            magick(file, "-depth", "8", inputs / f"{file.stem}.qoi")
        subprocess.run([exe, inputs, target, *map(str, people)], check=True)


def animations(jobs, target, originals):
    keys = {job.stem for job in jobs}
    people = set()
    for key in keys - {"desk09"}:
        person, pose = split_desk(key)
        if pose not in POSES or desk(person, pose) != key:
            raise ValueError(f"Invalid desk pose {key}")
        people.add(person)
    required = {desk(person, pose) for person in people for pose in POSES}
    if required - keys:
        raise ValueError(f"Pack each person's full set together. Missing {sorted(required - keys)}")
    export("poses", jobs, target, sorted(people), originals)


def scenery(sources, target):
    required = {f"{name}{dusk}{index}"
                for name, indices in (("city", [""]), ("room", range(3)), ("roomData", [1, 2]))
                for index in indices for dusk in ("", "Dusk")}
    files = {s.stem: s for s in sources}
    missing = required - files.keys()
    if missing:
        raise ValueError(f"Pack all city and room renders together. Missing {sorted(missing)}")
    export("scenery", [files[name] for name in sorted(required)], target)


def pack(sources, target, originals=None):
    target.mkdir(parents=True, exist_ok=True)
    if any(s.stem.startswith(("city", "room")) for s in sources):
        scenery(sources, target)
    jobs = [s for s in sources if s.stem.startswith("desk")]
    if jobs:
        animations(jobs, target, originals)
    for source in sorted(sources):
        stem = source.stem
        if not stem.startswith(("gpu", "icon", "portrait", "add", "award", "job")):
            continue
        dest = target / f"{stem}.qoi"
        resize = ["-resize", "256x256!"] if stem.startswith("portrait") else []
        magick(source, *resize, "-depth", "8", dest)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("renders", nargs="*", type=Path)
    parser.add_argument("--target", type=Path, default=Path("assets/lab"))
    parser.add_argument("--references", type=Path, help="Keep lossless desk renders for QA")
    args = parser.parse_args()
    pack(args.renders or list(Path("target/art").glob("*.png")), args.target, args.references)
