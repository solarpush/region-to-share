# Build Guide — Region to Share v3.0

## Prerequisites

- **Rust toolchain**: `1.80` or newer (`cargo`, `rustc`)
- **Clang / libclang**: required by `bindgen` for `pipewire-rs` / `libspa`
- **FFmpeg** *(runtime)*: required for live video recording, looping pause-screen videos, and the `v4l2loopback` virtual camera bridge

### Debian / Ubuntu (24.04+)

```bash
sudo apt install -y \
  cargo rustc pkg-config \
  libclang-dev clang \
  libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxfixes-dev libxi-dev libxinerama-dev \
  libwayland-dev libxkbcommon-dev \
  libpipewire-0.3-dev libspa-0.2-dev \
  libgl1-mesa-dev libegl1-mesa-dev \
  libdbus-1-dev libfontconfig1-dev libfreetype6-dev \
  ffmpeg wl-clipboard xclip
```

### Fedora

```bash
sudo dnf install -y \
  cargo rust pkg-config \
  clang-devel clang \
  libX11-devel libXext-devel libXrandr-devel libXcursor-devel libXfixes-devel libXi-devel libXinerama-devel \
  wayland-devel libxkbcommon-devel \
  pipewire-devel \
  mesa-libGL-devel mesa-libEGL-devel \
  dbus-devel fontconfig-devel freetype-devel \
  ffmpeg wl-clipboard xclip
```

### Arch Linux

```bash
sudo pacman -S --needed \
  rust clang pkgconf \
  libx11 libxext libxrandr libxcursor libxfixes libxi libxinerama \
  wayland libxkbcommon \
  pipewire \
  mesa \
  dbus fontconfig freetype2 \
  ffmpeg wl-clipboard xclip
```

---

## Native Build & Run

```bash
# Development build
cargo build -p region-cli

# Optimized release build (LTO + stripped)
cargo build --release -p region-cli
# or via Makefile:
make build-native
```

### Running `region-to-share`

```bash
# Launch the QuickHub GUI (or raise an already-running instance)
./target/release/region-to-share

# Run full system diagnostics (Wayland Portal, KDE stream_region, PipeWire, FFmpeg/VA-API)
./target/release/region-to-share doctor

# With debug or verbose logging
./target/release/region-to-share --debug
./target/release/region-to-share --verbose

# Direct CLI workflows
./target/release/region-to-share share
./target/release/region-to-share share --native-portal
./target/release/region-to-share share --virtual-cam
./target/release/region-to-share record -o demo.mkv --fps 60 --hw auto --audio desktop
./target/release/region-to-share snapshot --clipboard
```

---

## Packaging

### Flatpak

```bash
# Install Flatpak SDK + Rust/LLVM extensions (org.freedesktop.Platform//25.08)
make deps

# Regenerate vendored Cargo sources after Cargo.lock changes
make cargo-sources

# Build & install local Flatpak
make install

# Run installed Flatpak
make run

# Validate AppStream metadata & lint Flathub deployment manifest
make validate
make lint
```

### Snap Package (`core24`)

```bash
# Containerized build via Podman / Docker (works on Fedora, Ubuntu, Arch, etc.)
make package-snap    # -> dist/region-to-share_3.0.0_amd64.snap
sudo snap install --dangerous dist/region-to-share_3.0.0_amd64.snap

# Or directly with snapcraft CLI
sudo snap install snapcraft --classic
snapcraft
sudo snap install --dangerous region-to-share_3.0.0_amd64.snap
```

### KDE Plasma 6 Plasmoid & GNOME Shell Extension

```bash
# Build distributable archives into dist/
make package-kde     # -> dist/org.kde.plasma.regiontoshare-3.0.0.plasmoid
make package-gnome   # -> dist/region-to-share@solarpush.github.io-3.0.0.shell-extension.zip

# Or install locally into ~/.local/share (along with D-Bus & systemd user units)
./target/release/region-to-share integrate install-kde
./target/release/region-to-share integrate install-gnome
./target/release/region-to-share integrate status
```

---

## Configuration (`settings.json`)

Settings are stored atomically in `~/.config/region-to-share/settings.json` (`schema_version: 3`). Legacy v2 configuration files are migrated automatically on first launch.

```json
{
  "schema_version": 3,
  "capture": {
    "backend": "auto",
    "frame_rate": 60,
    "show_cursor": true,
    "remember_region": true,
    "last_region": { "x": 200, "y": 140, "width": 1280, "height": 720 },
    "auto_use_last_region": false
  },
  "portal": {
    "restore_token": null,
    "selection_strategy": "auto",
    "prefer_dmabuf": true,
    "enable_virtual_camera": false
  },
  "recording": {
    "output_dir": "",
    "filename_template": "region-%Y%m%d-%H%M%S",
    "container": "mkv",
    "codec": "auto",
    "hw_accel": "auto",
    "quality_crf": 20,
    "audio_mode": "none",
    "remux_mp4_faststart": true
  },
  "display": {
    "opacity": 1.0,
    "auto_background": false,
    "show_decorations": false,
    "always_on_top": false,
    "hud_mode": "detached_pill",
    "show_capture_border": true,
    "window_title": "Region to Share",
    "pause_mode": "message",
    "pause_message": "",
    "pause_video_path": ""
  },
  "performance": {
    "enable_profiling": false,
    "show_performance_overlay": false,
    "max_cpu_usage": 50,
    "enable_gpu_acceleration": true,
    "adaptive_quality": true
  },
  "ui": {
    "theme": "auto",
    "language": "",
    "scale_factor": 1.0,
    "show_selection_grid": true,
    "show_magnifier": true,
    "grid_size": 16,
    "default_aspect_ratio": "free"
  },
  "presets": []
}
```

---

## Workspace Structure

```text
region-to-share/
├── Cargo.toml                                # Rust workspace (v3.0.0, 10 crates)
├── Makefile                                  # Native, Flatpak, KDE & GNOME packaging tasks
├── io.github.solarpush.RegionToShare.yml     # Flathub deployment manifest
├── io.github.solarpush.RegionToShare.local.yml
├── snapcraft.yaml                            # Snap package definition (core24)
├── crates/
│   ├── region-core/        # Domain types, AspectRatio, AppConfig v3, SharedBufferPool
│   ├── region-config/      # Atomic XDG persistence, v2->v3 migration, restore_token
│   ├── region-platform/    # OS detection, KWin/X11 window control, PNG/clipboard, installers
│   ├── region-capture/     # CaptureBackend trait, FrameHub fan-out, X11 XShm, Phase 6 stubs
│   ├── region-portal/      # Wayland ScreenCast v6, KDE direct mode, PipeWire crop & Virtual Cam
│   ├── region-overlay/     # SelectionEditor (8 handles/ratios), Layer-Shell probe, X11 border
│   ├── region-recorder/    # Crash-safe live FFmpeg sidecar (MKV/fMP4/WebM/GIF/RTMP + VA-API/NVENC)
│   ├── region-ipc/         # Session D-Bus service (io.github.solarpush.RegionToShare) + Unix socket
│   ├── region-ui/          # QuickHub, Spotlight Selector, Pure Mirror + Detached HUD + Pause Screen
│   └── region-cli/         # Unified `region-to-share` binary (GUI + CLI + D-Bus daemon + doctor)
└── integrations/
    ├── kde-plasmoid/       # KDE Plasma 6 Applet (`org.kde.plasma.regiontoshare`)
    ├── gnome-extension/    # GNOME Shell 46-50+ Quick Settings & Top Bar Extension
    ├── dbus/               # Session D-Bus activation service template
    └── systemd/            # User systemd service template
```

---

## Testing & Linting

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Display Server Support Matrix

| Capability | Wayland | X11 |
| --- | --- | --- |
| Screen capture | XDG ScreenCast Portal + PipeWire (`restore_token` + KDE `stream_region`) | Zero-copy `XShm` (`x11rb`) |
| Cursor capture | Portal embedded / metadata cursor | `XFixes` compositing |
| Background sharing | Window minimize (PipeWire keeps streaming minimized window) | `StackMode::BELOW` (keeps XComposite pixmap mapped 1:1) |
| Pause / BRB screen | Branded message card or looping FFmpeg video (portal stays open) | Branded message card or looping FFmpeg video |
| Click-through border | Omitted to prevent monitor-stream self-capture | 4-bar `XShape` click-through frame |
| Virtual camera | PipeWire `Video/Source` + optional `v4l2loopback` bridge | PipeWire `Video/Source` + optional `v4l2loopback` bridge |
| Live recording | Crash-safe FFmpeg pipe (VA-API / NVENC / CPU + CFR static pacing) | Crash-safe FFmpeg pipe (VA-API / NVENC / CPU + CFR static pacing) |
