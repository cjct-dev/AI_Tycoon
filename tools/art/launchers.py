"""Package the Blender Pip render as macOS, Windows and Linux app icons.

First render icon12 at LAB_RES=640 with LAB_RENDER_DIR=target/launcher.
The desktop packages use the committed icons, no art tools required at build time.
"""
from pathlib import Path
import struct
import subprocess

SOURCE = Path("target/launcher/icon12.png")
OUT = Path("assets")
# Pack independent PNG streams into the native icon container. ic10 is the
# double-resolution artwork used for the largest Finder tile.
sizes = [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128),
         (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024)]
records = []
for tag, size in sizes:
    file = SOURCE.with_name(f"launcher-{size}.png")
    subprocess.run(["magick", SOURCE, "-resize", str(size), "-strip", "PNG32:" + str(file)], check=True)
    data = file.read_bytes()
    records.append(tag + struct.pack(">I", 8 + len(data)) + data)
    if size == 256:
        (OUT / "frontier-lab.png").write_bytes(data)

body = b"".join(records)
(OUT / "frontier-lab.icns").write_bytes(b"icns" + struct.pack(">I", 8+len(body)) + body)
subprocess.run(["magick", SOURCE, "-define", "icon:auto-resize=256,128,64,48,32,24,16",
                "-strip", OUT / "frontier-lab.ico"], check=True)
