# Desktop packaging and Steam staging

## Build a candidate

The [Desktop builds workflow](../.github/workflows/desktop.yml) runs on pull requests, version tags and manual dispatch. It checks out the [SDL2 source release](https://github.com/libsdl-org/SDL/releases/tag/release-2.32.10), uses [SDL's CMake build](https://wiki.libsdl.org/SDL2/README-cmake), runs tests and launches the packaged game with dummy video and audio. The Linux job also checks formatting and runs Clippy with warnings as errors. Archives preserve executable permissions. Each contains third-party notices, a quick start and the offline strategy, Academy and research guides. Web links in the guides are optional. The game requires no online service.

| Runner | Contents after unpacking | Launch path within the platform folder |
| --- | --- | --- |
| Windows x64 | `windows/` with the executable and SDL2.dll | `frontier-lab.exe` |
| macOS | `macos/` with a universal Intel and Apple silicon bundle | `Frontier Lab.app` |
| Linux x64 | `linux/` with the executable and SDL2 shared library | `frontier-lab` |

To reproduce a workflow build on a native host, install CMake, Python 3.11 or later, current stable Rust and the native compiler toolchain. On Linux include the SDL display and audio headers. On macOS install both Rust targets listed in the workflow. From the repository root run

```sh
git clone --depth 1 --branch release-2.32.10 https://github.com/libsdl-org/SDL.git target/sdl-source
python tools/package.py --build
```

Each desktop build writes a tar archive under `dist/` for depot staging. Windows and macOS builds also produce a ZIP for desktop use. The Linux job also runs `python tools/source.py` to zip the Rust code, assets, Blender tools, documentation, test fixtures and workflow as `dist/frontier-lab-source.zip`. Extract the resulting `frontier-lab/` directory before running Cargo.

For a Linux build with an existing SDL2 installation, run `cargo build --release --locked` followed by `python tools/package.py`. The resulting `frontier-lab-linux-system.tar.gz` depends on the host SDL2 runtime. If the script cannot locate your distribution's SDL2 notices, supply them with `python tools/package.py --sdl-license "$SDL2_NOTICES"`. To stage a matching redistributable SDL2 binary beside the executable, use the following command with the paths to the library and its notices.

```sh
python tools/package.py --bundle-sdl "$SDL2_LIBRARY" --sdl-license "$SDL2_NOTICES"
```

This produces `frontier-lab-linux.tar.gz`. The program resolves the shared library beside the executable using `$ORIGIN`. The packager checks library resolution with `ldd` and checks that smoke mode leaves an empty temporary save folder untouched. The archive includes the three guides, icon, player instructions and third-party notices.

Before distributing, test native mouse input, window resizing, audio, saves, relaunch, a complete delivery and extended play on each target. The macOS bundle uses an ad hoc signature and a provisional bundle identifier. Replace it with your own identifier and complete distribution signing and notarization for release. Verify the Linux build against your intended Steam runtime. The workflow does not sign with developer credentials or publish builds.

## Display checks

New players start in borderless fullscreen at the desktop resolution. From the lab, press **Esc** and choose **Switch to windowed**, or press **F11** to switch modes at any time. The choice is saved in `preferences.json` across all three labs. If fullscreen is unavailable at startup, the game tries a window for that session.

Test both launch modes on each target. Resize the window and check controls near the edges. The game preserves its 16:9 canvas and ignores clicks in the black bars. Quit in windowed mode, relaunch and check that the choice persists. Repeat in fullscreen.

The macOS packaging target is 11.0 or later. The build verifies the x86-64 and arm64 slices in both the executable and SDL. Set `FRONTIER_BUILD_NUMBER` to an increasing positive integer for external builds. It defaults to a number derived from the package version. The application uses an ad hoc signature for local testing.

For a headless check on Linux, run these commands with the dependencies already installed. The second command requires SDL's offscreen driver.

```sh
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --locked --offline --bin frontier-lab platform::tests::native_events -- --ignored
SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy cargo test --locked --offline --bin frontier-lab platform::tests::native_events -- --ignored
```

## Linux runtime for Steam

For a new Linux release, build in Valve's recommended [Steam Runtime 4 SDK](https://gitlab.steamos.cloud/steamrt/steamrt4/sdk) and validate in the matching [Steam Linux Runtime 4.0](https://github.com/ValveSoftware/steam-runtime#steam-runtime). The host build and CI scripts are also useful for direct desktop distribution. They do not run a Steam client.

For this development build on x86-64 GNU/Linux there are two options.

| Archive | Requirements and checks |
| --- | --- |
| `frontier-lab-linux.tar.gz` | Built against the libraries from an installed Steam Linux Runtime 2.0, including glibc 2.31. Includes SDL 2.32.10 Classic. The loader check resolves the runtime dependencies and exercises launch, saves and recovery with that set of libraries. The package also runs directly on the test machine. |
| `frontier-lab-linux-system.tar.gz` | Built with the host Rust toolchain and system SDL2. Check the host's glibc and SDL versions if redistributing. |

The bundled archive still needs compatible Linux display, audio and system libraries. The installed runtime and its loader are used for the compatibility test only. To reproduce it with a local Soldier installation and previously fetched Cargo dependencies, pass the path ending in `files` under `soldier_platform_*`.

```sh
python tools/linux_runtime.py "$SOLDIER_FILES" --package
```

The [runtime helper](../tools/linux_runtime.py) uses a [small, target-specific stat adapter](../tools/linux_abi.rs) for the older x86-64 [glibc file-status interface](https://raw.githubusercontent.com/bminor/glibc/master/sysdeps/unix/sysv/linux/x86/xstatver.h). Ordinary Cargo builds and the native packaging workflow leave it out. This headless check does not establish compatibility with Steam Deck input, a store installation or the Steam overlay.

## Saves and conflict recovery

Version 0.4 writes save format 4. It can read formats 1 to 3. Before testing an upgrade with real companies, back up all three slots and preferences. Use a fresh directory in `FRONTIER_LAB_HOME` for automated play. Older builds cannot read a format 4 save.

Do the packaged lifecycle check with `python tools/test_linux.py dist/linux/frontier-lab`. It uses a temporary directory and its own child processes. The check covers startup preferences, duplicate launches, slot changes, forced exit, migration, corrupt or newer files and conflicting saves.

The game keeps player files outside the install directory. [Save locations](../README.md#controls-and-saves) lists the default paths. If another tool restores a lab while the game is open, Frontier Lab keeps that disk copy and saves your session to an empty slot. When all three slots are occupied it creates a separate `recovery-*.json` and displays the name.

To restore that session, close the game, back up the entire save directory, then move one chosen slot file to a safe location and copy the recovery file under that slot's original name. Start the game and open the matching slot with F2. Keep the backup until the day, finances and staff match your expectations.

A save written by a newer version can prevent startup before F2 is available. In that case, after backing up the folder, move the file named in the startup error to a safe location. Copy the recovery file to exactly that path. The active slot now opens directly. Preserve the newer file for use with the version that created it.

## SteamPipe

1. In Steamworks, configure the app, platform-specific depots and launch options. Use the matching platform folder contents at the install root. Keep save files outside that root.
2. Extract each platform archive into `dist/` so that `dist/linux`, `dist/macos` and `dist/windows` contain their respective candidate files. Use a fresh staging directory to avoid shipping stale files.
3. Generate a local VDF with your assigned numeric IDs. Omit any platform that you are not staging.

```sh
python tools/steam_preview.py --app "$APP_ID" --linux "$LINUX_DEPOT" --macos "$MAC_DEPOT" --windows "$WINDOWS_DEPOT"
```

4. Inspect `dist/app_build_preview.vdf`. It sets `Preview` to `1` and leaves out live branch selection. The generator only writes a local file. Use the [SteamPipe build instructions](https://partner.steamgames.com/doc/sdk/uploading) to check depot mappings with your authorized build environment. Test a subsequent private build before a public release.

The game runs independently of a Steam account. Steam achievements, cloud synchronization and overlay integration have not been implemented. No Steamworks SDK binaries, app IDs or credentials are bundled.
