"""Generate a local SteamPipe preview for unpacked, platform-specific archives."""
import argparse
import os
from pathlib import Path


FILES = {
    "windows": ("frontier-lab.exe", "SDL2.dll"),
    "linux": ("frontier-lab", "libSDL2-2.0.so.0"),
    "macos": ("Frontier Lab.app/Contents/MacOS/frontier-lab",
              "Frontier Lab.app/Contents/Frameworks/libSDL2-2.0.0.dylib",
              "Frontier Lab.app/Contents/Info.plist"),
}


def check_depot(content, system):
    path = content / system
    for entry in (*FILES[system], "ThirdParty.txt"):
        file = path / entry
        if not file.is_file() or file.stat().st_size == 0:
            raise ValueError(f"Missing or empty {file}. Extract the bundled {system} archive first.")
    app = path / FILES[system][0]
    if system != "windows" and os.name == "posix" and not os.access(app, os.X_OK):
        raise ValueError(f"Missing execute permission on {app}. Re-extract with permissions.")


def app_script(app_id, depots, root):
    text = f'''"AppBuild"
{{
    "AppID" "{app_id}"
    "Desc" "Frontier Lab desktop preview"
    "Preview" "1"
    "BuildOutput" "{(root / 'output').as_posix()}"
    "ContentRoot" "{root.as_posix()}"
    "Depots"
    {{
'''
    for system, depot in depots.items():
        text += f'''        "{depot}"
        {{
            "ContentRoot" "{(root / system).as_posix()}"
            "FileMapping"
            {{
                "LocalPath" "*"
                "DepotPath" "."
                "Recursive" "1"
            }}
        }}
'''
    return text + "    }\n}\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--app", required=True, type=int)
    for name in ["windows", "macos", "linux"]:
        parser.add_argument("--" + name, type=int)
    args = parser.parse_args()
    depot_ids = {key: val for key, val in vars(args).items() if key != "app" and val is not None}
    if not depot_ids or args.app <= 0 or min(depot_ids.values()) <= 0:
        parser.error("Give a positive app ID and at least one positive depot ID")
    if len(set(depot_ids.values())) < len(depot_ids):
        parser.error("Each platform needs a different depot ID")
    content = Path(__file__).resolve().parent.parent / "dist"
    if any(ch in str(content) for ch in ('"', '\n', '\r')):
        parser.error("Choose a build directory without quotes or line breaks")
    try:
        for system in depot_ids:
            check_depot(content, system)
    except ValueError as error:
        parser.error(str(error))
    (content / "output").mkdir(exist_ok=True)
    file = content / "app_build_preview.vdf"
    file.write_text(app_script(args.app, depot_ids, content), encoding="utf-8")
    print(file)
