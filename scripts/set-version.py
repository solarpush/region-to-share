#!/usr/bin/env python3
"""Synchronize project version across Cargo, Snap, KDE, GNOME, AppStream, Makefile & static site.

Usage:
    python3 scripts/set-version.py v3.0.1
    python3 scripts/set-version.py 3.0.1-beta.1
"""

from __future__ import annotations

import datetime as dt
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

WORKSPACE_CRATES = {
    "region-capture",
    "region-cli",
    "region-config",
    "region-core",
    "region-ipc",
    "region-overlay",
    "region-platform",
    "region-portal",
    "region-recorder",
    "region-ui",
}


def normalize_version(raw: str) -> str:
    v = raw.strip()
    if v.startswith(("v", "V")):
        v = v[1:]
    if not v:
        raise ValueError("Empty version string")
    # Normalize 2-part versions like '3.1' -> '3.1.0' so Cargo SemVer stays valid
    m = re.match(r"^(\d+\.\d+)(-[0-9A-Za-z.-]+)?$", v)
    if m:
        v = f"{m.group(1)}.0{m.group(2) or ''}"
    if not re.match(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$", v):
        raise ValueError(f"Invalid SemVer version derived from tag '{raw}': '{v}'")
    return v


def update_cargo_toml(version: str) -> None:
    path = ROOT / "Cargo.toml"
    text = path.read_text(encoding="utf-8")
    new_text, count = re.subn(
        r'(\[workspace\.package\][^\[]*?^\s*version\s*=\s*)"[^"]+"',
        rf'\1"{version}"',
        text,
        count=1,
        flags=re.MULTILINE | re.DOTALL,
    )
    if count != 1:
        raise RuntimeError("Failed to locate [workspace.package] version in Cargo.toml")
    path.write_text(new_text, encoding="utf-8")


def update_cargo_lock(version: str) -> None:
    path = ROOT / "Cargo.lock"
    if not path.exists():
        return
    text = path.read_text(encoding="utf-8")
    names_pattern = "|".join(re.escape(c) for c in sorted(WORKSPACE_CRATES))
    new_text, count = re.subn(
        rf'(^\[\[package\]\]\nname = "(?:{names_pattern})"\nversion = )"[^"]+"',
        rf'\1"{version}"',
        text,
        flags=re.MULTILINE,
    )
    if count != len(WORKSPACE_CRATES):
        raise RuntimeError(
            f"Expected {len(WORKSPACE_CRATES)} workspace crates in Cargo.lock, updated {count}"
        )
    path.write_text(new_text, encoding="utf-8")


def update_snapcraft_yaml(version: str) -> None:
    path = ROOT / "snapcraft.yaml"
    if not path.exists():
        return
    # Snapcraft version field allows max 32 chars
    snap_ver = version[:32]
    text = path.read_text(encoding="utf-8")
    new_text, count = re.subn(
        r"^version:\s*['\"]?[^'\"\n]+['\"]?",
        f"version: '{snap_ver}'",
        text,
        count=1,
        flags=re.MULTILINE,
    )
    if count != 1:
        raise RuntimeError("Failed to update version in snapcraft.yaml")
    path.write_text(new_text, encoding="utf-8")


def update_makefile(version: str) -> None:
    path = ROOT / "Makefile"
    if not path.exists():
        return
    text = path.read_text(encoding="utf-8")
    new_text, count = re.subn(
        r"^(VERSION\s*\??:?=\s*).*$",
        rf"\g<1>{version}",
        text,
        count=1,
        flags=re.MULTILINE,
    )
    if count != 1:
        raise RuntimeError("Failed to update VERSION in Makefile")
    path.write_text(new_text, encoding="utf-8")


def update_kde_metadata(version: str) -> None:
    path = ROOT / "integrations/kde-plasmoid/metadata.json"
    if not path.exists():
        return
    data = json.loads(path.read_text(encoding="utf-8"))
    data.setdefault("KPlugin", {})["Version"] = version
    path.write_text(json.dumps(data, indent=4, ensure_ascii=False) + "\n", encoding="utf-8")


def update_gnome_metadata(version: str) -> None:
    path = ROOT / "integrations/gnome-extension/metadata.json"
    if not path.exists():
        return
    data = json.loads(path.read_text(encoding="utf-8"))
    # Keep integer `version` intact for extensions.gnome.org, set `version-name` for display
    data["version-name"] = version
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def update_metainfo_xml(version: str) -> None:
    path = ROOT / "io.github.solarpush.RegionToShare.metainfo.xml"
    if not path.exists():
        return
    text = path.read_text(encoding="utf-8")
    if f'<release version="{version}"' in text:
        return
    today = dt.date.today().isoformat()
    entry = f'\t\t<release version="{version}" date="{today}" />\n'
    new_text, count = re.subn(
        r"(<releases>\s*\n)",
        rf"\1{entry}",
        text,
        count=1,
    )
    if count == 1:
        path.write_text(new_text, encoding="utf-8")


def update_site_html(version: str) -> None:
    path = ROOT / "site/index.html"
    if not path.exists():
        return
    text = path.read_text(encoding="utf-8")
    text = re.sub(
        r'(<span class="version-pill">)[^<]+(</span>)',
        rf"\g<1>v{version}\g<2>",
        text,
    )
    text = re.sub(
        r"region-to-share-[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?-linux-x86_64",
        f"region-to-share-{version}-linux-x86_64",
        text,
    )
    text = re.sub(
        r"region-to-share-[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?-x86_64\.flatpak",
        f"region-to-share-{version}-x86_64.flatpak",
        text,
    )
    text = re.sub(
        r"org\.kde\.plasma\.regiontoshare-[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?\.plasmoid",
        f"org.kde.plasma.regiontoshare-{version}.plasmoid",
        text,
    )
    text = re.sub(
        r"region-to-share@solarpush\.github\.io-[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?\.shell-extension\.zip",
        f"region-to-share@solarpush.github.io-{version}.shell-extension.zip",
        text,
    )
    path.write_text(text, encoding="utf-8")


def main() -> int:
    if len(sys.argv) == 3 and sys.argv[1] == "--print-version":
        print(normalize_version(sys.argv[2]))
        return 0

    if len(sys.argv) != 2:
        print("Usage: python3 scripts/set-version.py [--print-version] <tag-or-version>", file=sys.stderr)
        return 1

    version = normalize_version(sys.argv[1])
    update_cargo_toml(version)
    update_cargo_lock(version)
    update_snapcraft_yaml(version)
    update_makefile(version)
    update_kde_metadata(version)
    update_gnome_metadata(version)
    update_metainfo_xml(version)
    update_site_html(version)

    print(f"✓ Synchronized version '{version}' across Cargo.toml, Cargo.lock, snapcraft.yaml, Makefile, KDE/GNOME metadata, AppStream & site/")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
