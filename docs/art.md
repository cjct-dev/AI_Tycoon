# Art and animation

**Everything needed to play is already built.** [build.rs](../build.rs) embeds 1,615 QOI images from [assets/lab](../assets/lab). The Rust client composites a 1440 × 810 frame. It keeps the same canvas and click targets in fullscreen and in a window. [Scene](../src/scene.rs) handles depth, lighting, mouse interaction, activity and celebration. The [model demos](../src/ui/demos.rs) draw animated worked examples and architecture diagrams directly in Rust. Scrubbing an eight-second example leaves the simulation clock alone.

Task markers anchor near a desk and shift to leave each worker's face clear when the player rearranges a crowded floor. In the server room, [animated fans](../src/scene/cooling.rs) and moving strips along the cabinets reflect compute load. A cooling fault turns the strips amber. The client reuses small fan sprites at different angles, so this feedback needs no additional rendered backgrounds.

## Where the art comes from

The [art scripts](../tools/art) construct the 3D models, lighting and materials in Blender. All desks share an orthographic camera and footprint. Room previews, workspaces, portraits and machines come from the corresponding full-size renders.

| Source | Render names | In the game |
| --- | --- | --- |
| `city.py`, `room.py`, `datacenter.py` | `city`, `cityDusk`, `room0`–`room2` and `roomData1`–`roomData2` with evening variants | Ten 1440 × 810 backgrounds and nine room previews |
| `people.py`, `team.py` | `desk` + person + pose, `portrait0`–`portrait23` | 1,515 desk frames and 24 square portraits at 256 pixels |
| `hardware.py`, `datacenter.py` | `gpu0`–`gpu6`, `gpu02`, `gpu12`, `gpu13`, `gpuCard0`–`gpuCard2` | PCs with one to three cards, racks and individual GPUs |
| `furniture.py` | `add0`–`add4` | Five facilities |
| `symbols.py`, `brief_icons.py`, `awards.py` | `icon0`–`icon12`, `job0`–`job17`, `award0`–`award7` | Navigation, projects and trophies |

IDs 0 through 7 use the original compact names. `desk315` means person 3, pose 15. Later IDs include an underscore, as in `desk12_15`. Poses 0–7 show typing, 8 is a blink, 10–13 turn toward the player, and 14–21 celebrate a release. `desk09` is the shared empty desk. People on courses and trips leave their desks vacant.

## Render a replacement

Use Bash from the project root with Blender 5.3, Python 3, Rust and ImageMagick 7 with QOI support. [studio.py](../tools/art/studio.py) runs Cycles on CPU. The default output is `target/art` at 20 samples and 100% resolution. If Blender hangs on audio shutdown on a headless Linux host, set `ALSOFT_DRIVERS=null` and `PULSE_SERVER=0` in that shell.

Preview a machine in a temporary folder. The packer compiles its small Rust helpers locally and converts the PNG files. Use `--target` when experimenting. Omitting that option replaces the matching files in `assets/lab`.

```bash
LAB_RENDER_DIR=target/preview LAB_SAMPLES=8 blender -b --factory-startup -noaudio \
  --python-exit-code 1 -P tools/art/render.py -- gpu2
python3 tools/art/pack.py --target target/preview/qoi target/preview/gpu2.png
```

Render all poses for one person together. This example uses person 12. Choose `prefix=desk3` and `portrait3` for person 3. Desks and portraits use 150% source resolution so the final office sizes are downsampled once from a 612 × 618 render.

```bash
prefix=desk12_
poses=()
for p in {0..8} {10..21}; do poses+=("$prefix$p"); done
LAB_RES=150 LAB_SAMPLES=24 blender -b --factory-startup -noaudio \
  --python-exit-code 1 -P tools/art/render.py -- "${poses[@]}" portrait12
python3 tools/art/pack.py target/art/desk12_*.png target/art/portrait12.png
```

For scenery, render both skylines and all ten rooms. The packer needs the complete group to bake the lighting variants. The desktop and tower variants and GPU cards use 150% resolution too.

```bash
LAB_RES=100 blender -b --factory-startup -noaudio --python-exit-code 1 \
  -P tools/art/render.py -- city cityDusk
LAB_RES=150 LAB_SAMPLES=24 blender -b --factory-startup -noaudio --python-exit-code 1 \
  -P tools/art/render.py -- room{0,1,2} roomDusk{0,1,2} roomData{1,2} roomDataDusk{1,2}
python3 tools/art/pack.py target/art/{city,room}*.png
```

Project miniatures and trophies have separate render scripts that pack their outputs. Append `--preview` for PNGs only. Omit the numeric IDs to render the entire set. Project IDs follow `BRIEFS` in [catalog.rs](../src/catalog.rs) independently of chapter order.

```bash
LAB_SAMPLES=32 blender -b --factory-startup -noaudio --python-exit-code 1 \
  -P tools/art/brief_icons.py -- 14 15
LAB_SAMPLES=36 blender -b --factory-startup -noaudio --python-exit-code 1 \
  -P tools/art/awards.py -- 6 7
```

## Check the frames

[poses.rs](../tools/art/poses.rs) bakes each animation at 297, 235 and 188 pixels wide. Poses 0 and 18 are keyframes. Other frames store changes against the corresponding anchor. Zero means reuse the previous color at that location in the anchor and one clears a pixel. The packer tests the result against black and white and preserves the opacity threshold used to pick objects.

The [sprite renderer](../src/art/sprite.rs) clips each row to the screen, skips clear groups of eight pixels at the edges and blends adjacent pixels in pairs in daylight. This preserves coverage for mirrored frames without storing extra data per sprite. The [renderer tests](../src/art.rs) compare the fast path with a pixel-by-pixel reference. With a static panel open the client reuses the scene, drawing only the animation or region that has changed when possible.

If you have a complete set of 505 original desk PNGs, keep the reference files when packing. The check below compares all 1,515 display frames against those originals. The gallery and CPU drawing benchmark also work from a clean checkout.

```bash
python3 tools/art/pack.py --references target/originals target/art/desk*.png
FRONTIER_DESK_REFERENCE=target/originals cargo test --release --locked \
  --bin frontier-lab art::tests::verify_frame_deltas -- --ignored --nocapture
cargo test --locked --bin frontier-lab tests::gallery -- --ignored --exact
cargo test --release --locked --bin frontier-lab profile_drawing -- \
  --ignored --nocapture --test-threads=1
```

Inspect the `lab-*.ppm` files in the system temporary directory. Check both lighting variants and the most crowded arrangement. Use `studio.mat` with six-digit sRGB hex colors, roughness, metallic and emission controls. Keep the room camera at 45° azimuth and 24.5° elevation. Desks, machines and facilities use 120 pixels per scene unit before oversampling. Preserve transparent margins and ground shadows. Trophy bases sit at 50% of the image width and 86% of the height.

## Desktop icons and type

Render Pip separately at 1024 × 1024. The launcher script writes `assets/frontier-lab.png`, `.ico` and `.icns` for [desktop packaging](distribution.md). The in-game window icon comes from `icon12.qoi`.

```bash
LAB_RENDER_DIR=target/launcher LAB_RES=640 blender -b --factory-startup -noaudio \
  --python-exit-code 1 -P tools/art/render.py -- icon12
python3 tools/art/launchers.py
```

To regenerate `assets/glyphs.bin`, install Pillow and supply the variable Adwaita Sans regular font. Run `python3 tools/fonts.py /path/to/AdwaitaSans-Regular.ttf`. The script rasterizes printable ASCII at ten sizes. Keep the size order in sync with `SIZES` in [draw.rs](../src/draw.rs). The [font license](../assets/Adwaita-LICENSE.txt) ships with the game.
