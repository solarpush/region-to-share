# System Dependencies — Region to Share v3.0

Region to Share v3.0 is a **100% native Rust application** (minimum Rust version: **1.80**). Depending on your display server and the features you use (Wayland ScreenCast, X11, live video recording, virtual camera, or desktop panel integrations), certain host libraries and utilities are used at runtime.

> **Tip**: Run `region-to-share doctor` at any time to inspect detected portals, PipeWire support, hardware video encoders (VA-API / NVENC), `v4l2loopback`, and KDE/GNOME integrations.

---

## Core Runtime Libraries

### Wayland (Portal & PipeWire)

| Package / Library | Purpose |
| --- | --- |
| `libpipewire-0.3` & `libspa-0.2` | Native PipeWire video capture & PipeWire Virtual Camera (`Video/Source`) |
| `libdbus-1` | Session D-Bus for XDG Desktop Portal & `io.github.solarpush.RegionToShare` IPC |
| `xdg-desktop-portal` | Portal frontend + desktop backend (`xdg-desktop-portal-kde`, `-gnome`, `-hyprland`, `-wlr`) |
| `libwayland-client` & `libxkbcommon` | Native Wayland windowing & keyboard input (`winit` / `eframe`) |

### X11

| Package / Library | Purpose |
| --- | --- |
| `libx11`, `libxext` | Core X11 & MIT-SHM zero-copy capture |
| `libxrandr` | Multi-monitor geometry detection |
| `libxfixes`, `libxcursor` | Cursor capture & cursor themes |
| `libxi`, `libxcb-shape0` | Input handling & click-through `XShape` region border |

### Graphics & Fonts

| Package / Library | Purpose |
| --- | --- |
| `libegl1`, `libgl1`, `libgbm1` | OpenGL / EGL hardware-accelerated rendering & DMA-BUF / VA-API |
| `libfontconfig1`, `libfreetype6` | System font discovery & crisp vector text rendering |

---

## Feature-Specific Runtime Tools

| Tool / Module | Used By | Notes |
| --- | --- | --- |
| `ffmpeg` | Live Recording, Pause Screen Video Loop, `v4l2loopback` bridge | Supports hardware VA-API (`h264_vaapi`, `hevc_vaapi`, `av1_vaapi`), NVIDIA NVENC, and CPU (`libx264`, `libopenh264`, `libvpx-vp9`, `libsvtav1`) |
| `wl-clipboard` (`wl-copy`) | Snapshot to clipboard on Wayland | Recommended on Wayland sessions |
| `xclip` | Snapshot to clipboard on X11 | Recommended on X11 sessions |
| `v4l2loopback` *(optional)* | Zero-flag Virtual Camera in Chrome / Meet / Discord | Optional kernel module; OBS & Firefox already see the native PipeWire `Video/Source` camera without `v4l2loopback` |
| `kpackagetool6` *(optional)* | `region-to-share integrate install-kde` | Standard with KDE Plasma 6 |
| `gnome-extensions` & `glib-compile-schemas` *(optional)* | `region-to-share integrate install-gnome` | Standard with GNOME Shell 46–50+ |

---

## Runtime Installation by Distribution

### Ubuntu / Debian (24.04+)

```bash
sudo apt install -y \
  libpipewire-0.3-0 libspa-0.2-modules \
  libdbus-1-3 xdg-desktop-portal \
  libx11-6 libxext6 libxrandr2 libxfixes3 libxcursor1 libxi6 libxcb-shape0 \
  libegl1 libgl1 libgbm1 \
  libwayland-client0 libxkbcommon0 \
  libfontconfig1 libfreetype6 \
  ffmpeg wl-clipboard xclip
```

### Fedora / RHEL

```bash
sudo dnf install -y \
  pipewire-libs dbus-libs xdg-desktop-portal \
  libX11 libXext libXrandr libXfixes libXcursor libXi libxcb \
  mesa-libEGL mesa-libGL mesa-libgbm \
  wayland-libs libxkbcommon \
  fontconfig freetype \
  ffmpeg wl-clipboard xclip
```

### Arch Linux

```bash
sudo pacman -S --needed \
  pipewire libspa dbus xdg-desktop-portal \
  libx11 libxext libxrandr libxfixes libxcursor libxi libxcb \
  mesa libxkbcommon wayland \
  fontconfig freetype2 \
  ffmpeg wl-clipboard xclip
```

---

## Sandboxed Packages (Flatpak & Snap)

### Flatpak

```bash
flatpak install flathub io.github.solarpush.RegionToShare
```

Uses `org.freedesktop.Platform//25.08` (which includes PipeWire client libraries, Mesa/VA-API, and FFmpeg) and owns `io.github.solarpush.RegionToShare` on the session D-Bus.

### Snap (`core24`, strict confinement)

```bash
sudo snap install region-to-share
```

Bundles all X11/Wayland/PipeWire client libraries, `ffmpeg`, VA-API libraries, `wl-clipboard`, `xclip`, and desktop integrations. Configured plugs: `desktop`, `desktop-legacy`, `wayland`, `x11`, `opengl`, `screen-inhibit-control`, `audio-playback`, `audio-record`, `camera`, `home`, `unity7`, `gsettings` (all standard Snap Store plugs passing automated store review).

---

## Troubleshooting

- **Full diagnostic check**:
  ```bash
  region-to-share doctor
  ```
- **Wayland: No portal dialog or "Portal selection cancelled"**:
  Verify `xdg-desktop-portal` and your desktop backend (`xdg-desktop-portal-kde`, `xdg-desktop-portal-gnome`, `xdg-desktop-portal-hyprland`, or `xdg-desktop-portal-wlr`) are installed and running (`systemctl --user status xdg-desktop-portal`).
- **Resetting a stale Wayland Portal restore token**:
  Open **Settings -> Capture -> Reset Token** (or remove `"restore_token"` from `~/.config/region-to-share/settings.json`).
- **Chrome / Google Meet does not list the PipeWire Virtual Camera**:
  Either load `v4l2loopback` (`sudo modprobe v4l2loopback devices=1 video_nr=10 card_label="Region to Share" exclusive_caps=1` — Region to Share automatically mirrors frames to `/dev/video*`), or enable `chrome://flags/#enable-webrtc-pipewire-camera` in Chromium/Chrome.
- **Snap audio / camera permissions**:
  ```bash
  sudo snap connect region-to-share:audio-record
  sudo snap connect region-to-share:camera
  ```
