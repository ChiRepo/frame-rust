# Experimental Linux support (x86_64)

Linux support covers headless tools on x86_64. The Windows application and
release workflows retain their existing behavior.

## Arch Linux dependencies

Install the build tools, ALSA headers, Vulkan loader and fallback fonts:

```sh
sudo pacman -S --needed base-devel alsa-lib vulkan-icd-loader ttf-dejavu
```

Use stable Rust with Cargo, rustfmt and Clippy. If you manage Rust through
rustup, install the toolchain with:

```sh
sudo pacman -S --needed rustup
rustup toolchain install stable --component rustfmt --component clippy
```

Install the Vulkan driver for your GPU (for example, `vulkan-intel` for Intel,
`vulkan-radeon` for AMD, or the appropriate NVIDIA driver). For CI or a
machine without a render device, install `vulkan-swrast` and use Mesa's
Lavapipe ICD. Neither X11 nor a Wayland compositor is required for headless rendering.

## Build and test

```sh
cargo build --locked -p frame-tools
cargo check --locked -p frame-pkg -p frame-scene -p frame-script -p frame-render \
  -p frame-audio -p frame-video -p frame-desktop-host -p frame-tools
cargo xtask ci
```

On Linux `cargo xtask ci` runs workspace formatting, strict Clippy and tests
for the supported packages and `xtask`. It uses `--locked` for Clippy and tests.
The UI and web crates remain workspace members. To lock the entry point too,
run `cargo run --locked --package xtask -- ci`, as the Linux CI job does.
To run only the synthetic CLI smoke test, use
`cargo test --locked -p frame-tools --test linux_headless`.

GPU tests require a working Vulkan ICD. On a headless machine without a hardware
adapter, install `vulkan-swrast` and select Lavapipe:

```sh
icd=$(find /usr/share/vulkan/icd.d -name 'lvp_icd*.json' -print -quit)
test -n "$icd" && VK_DRIVER_FILES="$icd" cargo xtask ci
```

If no audio device is available, use an ALSA null PCM for the existing sound
player lifecycle test (this does not test physical audio output):

```sh
alsa_config=$(mktemp)
printf 'pcm.!default { type null }\n' > "$alsa_config"
ALSA_CONFIG_PATH="$alsa_config" cargo xtask ci
rm "$alsa_config"
```

## Headless CLI

| Command | Purpose |
| --- | --- |
| `render-scene` | Render a scene directory or PKG at a given time to PNG |
| `render-live2d` | Render a local Live2D model to PNG |
| `pkg-extract` | Extract PKG archives |
| `tex-to-png` | Decode supported TEX images |
| `shader-audit` | Translate and audit local Wallpaper Engine shaders |
| `compare` | Compare two PNGs and optionally generate a difference image |
| `list-library` | Discover Steam Workshop and local wallpaper projects |
| `scene-dump`, `show-config` | Inspect scene and application settings |

Minimal off-screen example (no desktop session or Wallpaper Engine assets needed):

```sh
scene_dir=$(mktemp -d)
cat > "$scene_dir/scene.json" <<'JSON'
{"general":{"orthogonalprojection":{"width":64,"height":64},"clearcolor":"0.1 0.2 0.3"},"objects":[]}
JSON
cargo run --locked -p frame-tools -- render-scene "$scene_dir" \
  --out "$scene_dir/frame.png" --size 64x64
```

Open `$scene_dir/frame.png` to inspect the result. For a real scene, pass a local
scene folder or PKG. Use `--we-assets <path>` or `FRAME_WE_ASSETS` for the
Wallpaper Engine assets directory when needed.
Do not distribute proprietary Wallpaper Engine assets or Workshop content.

## Paths

| Purpose | XDG base directory | Default path |
| --- | --- | --- |
| Settings | `XDG_CONFIG_HOME` | `$HOME/.config/frame-rust/settings.json` |
| Catalog and downloads | `XDG_DATA_HOME` | `$HOME/.local/share/frame-rust/{catalog,downloads}` |
| Shader cache | `XDG_CACHE_HOME` | `$HOME/.cache/frame-rust/shader-cache` |

Linux uses the default when the corresponding XDG variable is unset, empty
or relative.

Steam discovery checks `STEAM_PATH`, the XDG data directory's `Steam` folder,
`~/.local/share/Steam`, `~/.steam/steam`, `~/.steam/root` and the standard
Flatpak Steam data location. It reads `steamapps/libraryfolders.vdf` and
`config/libraryfolders.vdf` for additional libraries, including a separate
Workshop library. Explicit asset and library directory overrides are retained.

## Desktop wallpapers on GNOME

On GNOME (Wayland), `frame-tools run-scene`, `run-color`, `run-live2d` and
`run-video` place wallpaper windows behind the desktop through a Wayland desktop
host and a small GNOME Shell extension. `run-video` plays videos, GIFs and still
images through the system `libmpv.so.2` (Ubuntu package `libmpv2`) on EGL. Install the extension and see the supported GNOME versions
in [docs/linux/GNOME.md](linux/GNOME.md). Other desktop commands remain unsupported.

## Limitations

- On GNOME, scene/Live2D/color/video wallpapers run through the desktop host above.
  WebView, tray, input forwarding, pause policies and application embedding
  are unsupported, as is desktop hosting on other Linux compositors.
- Embedded MP4 scene textures are unsupported.
- WASAPI loopback capture, other-application audio detection and SMTC media
  metadata are unsupported. FFT processing and scene sound decoding remain
  available; physical Linux audio output is not part of this compatibility slice.
- Linux text rendering uses scene fonts or common system fallback fonts.
  Text metrics may differ from Windows fonts.
- No Linux UI, X11 integration, Wayland layer-shell, PipeWire, or packaging.

Native Hyprland wallpaper support needs a Wayland layer-shell desktop host,
output/scale and input lifecycle handling, Vulkan surface presentation,
compositor-specific pause behavior, native video decoding and system audio/media
integration. These are separate future contributions.
