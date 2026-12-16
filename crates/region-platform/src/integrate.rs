//! Automated installer & status checker for native KDE Plasma 6 Plasmoid,
//! GNOME Shell Extension, D-Bus activation service, and systemd user unit.

use crate::PackageFormat;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const PLASMOID_ID: &str = "org.kde.plasma.regiontoshare";
pub const GNOME_UUID: &str = "region-to-share@solarpush.github.io";

pub const WEBSITE_URL: &str = "https://solarpush.github.io/region-to-share/";
pub const DOCS_INTEGRATIONS_URL: &str =
    "https://solarpush.github.io/region-to-share/#integrations";
pub const DOCS_FLATPAK_INTEGRATIONS_URL: &str =
    "https://solarpush.github.io/region-to-share/#flatpak-extensions";
pub const DOCS_SNAP_LIMITATIONS_URL: &str =
    "https://solarpush.github.io/region-to-share/#snap-limitations";

/// Return the documentation anchor URL appropriate for the active [`PackageFormat`].
pub fn integration_guide_url(pkg: PackageFormat) -> &'static str {
    match pkg {
        PackageFormat::Native => DOCS_INTEGRATIONS_URL,
        PackageFormat::Flatpak => DOCS_FLATPAK_INTEGRATIONS_URL,
        PackageFormat::Snap => DOCS_SNAP_LIMITATIONS_URL,
    }
}

fn ensure_native_host_install() -> Result<(), String> {
    match PackageFormat::detect() {
        PackageFormat::Native => Ok(()),
        PackageFormat::Flatpak => Err(format!(
            "Direct desktop extension installation is not available from inside the Flatpak sandbox \
             (host ~/.local/share and kpackagetool6/gnome-extensions are isolated).\n\
             Follow the Flatpak host setup guide: {DOCS_FLATPAK_INTEGRATIONS_URL}"
        )),
        PackageFormat::Snap => Err(format!(
            "KDE Plasma & GNOME Shell panel extensions cannot control the strict Snap package \
             (Snap AppArmor confinement blocks session D-Bus service ownership and host ~/.local/share access).\n\
             Use the Native binary or Flatpak edition for panel extensions — details: {DOCS_SNAP_LIMITATIONS_URL}"
        )),
    }
}

/// Installation status of desktop integration components.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IntegrationStatus {
    pub kde_installed: bool,
    pub gnome_installed: bool,
    pub dbus_service_installed: bool,
    pub dbus_service_path: Option<PathBuf>,
}

/// Locate bundled `integrations/<sub>` across dev checkouts, system installs, Flatpak, and Snap.
pub fn locate_integration_dir(sub: &str) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = vec![PathBuf::from("integrations").join(sub)];

    if let Ok(snap) = std::env::var("SNAP") {
        candidates.push(
            PathBuf::from(snap)
                .join("usr/share/region-to-share/integrations")
                .join(sub),
        );
    }

    candidates.push(PathBuf::from("/app/share/region-to-share/integrations").join(sub));
    candidates.push(PathBuf::from("/usr/share/region-to-share/integrations").join(sub));
    candidates.push(PathBuf::from("/usr/local/share/region-to-share/integrations").join(sub));

    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors().take(6) {
            candidates.push(anc.join("integrations").join(sub));
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().skip(1).take(10) {
            candidates.push(anc.join("share/region-to-share/integrations").join(sub));
            candidates.push(anc.join("integrations").join(sub));
        }
    }

    candidates.into_iter().find(|p| p.exists())
}

fn data_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(|| {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".local/share")
    })
}

pub fn check_installed() -> (bool, bool) {
    let st = integration_status();
    (st.kde_installed, st.gnome_installed)
}

pub fn integration_status() -> IntegrationStatus {
    // Inside Flatpak/Snap sandboxes, `data_dir()` points to an isolated container directory
    // (`~/.var/app/.../data` or `~/snap/...`), never the host desktop's `~/.local/share`.
    if PackageFormat::detect() != PackageFormat::Native {
        return IntegrationStatus::default();
    }

    let kde_user = data_dir().join("plasma/plasmoids").join(PLASMOID_ID);
    let kde_sys = PathBuf::from("/usr/share/plasma/plasmoids").join(PLASMOID_ID);
    let kde_installed = kde_user.exists() || kde_sys.exists();

    let gnome_user = data_dir().join("gnome-shell/extensions").join(GNOME_UUID);
    let gnome_sys = PathBuf::from("/usr/share/gnome-shell/extensions").join(GNOME_UUID);
    let gnome_installed = gnome_user.exists() || gnome_sys.exists();

    let dbus_svc = data_dir().join("dbus-1/services/io.github.solarpush.RegionToShare.service");
    let dbus_service_installed = dbus_svc.exists();

    IntegrationStatus {
        kde_installed,
        gnome_installed,
        dbus_service_installed,
        dbus_service_path: dbus_service_installed.then_some(dbus_svc),
    }
}

pub fn install_kde() -> Result<String, String> {
    ensure_native_host_install()?;
    let Some(src) = locate_integration_dir("kde-plasmoid") else {
        return Err("Could not locate `integrations/kde-plasmoid` directory.".into());
    };

    let _ = install_dbus_and_systemd();

    let (already, _) = check_installed();
    let flag = if already { "-u" } else { "-i" };
    let output = Command::new("kpackagetool6")
        .args(["-t", "Plasma/Applet", flag])
        .arg(&src)
        .output();

    match output {
        Ok(out) if out.status.success() => {
            let reload_tip = if already {
                "\n  Reload panel QML    : systemctl --user restart plasma-plasmashell.service"
            } else {
                ""
            };
            Ok(format!(
                "✓ KDE Plasma 6 Plasmoid {} ({PLASMOID_ID}).\n  \
                 Add it to your panel: Right-click Panel -> Add Widgets -> 'Region to Share'.\n  \
                 Quick test window   : plasmoidviewer -a {}{reload_tip}",
                if already { "updated" } else { "installed" },
                src.display()
            ))
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if stderr.is_empty() {
                Err(format!("kpackagetool6 exited with {}", out.status))
            } else {
                Err(format!("kpackagetool6 failed: {stderr}"))
            }
        }
        Err(e) => {
            if PackageFormat::detect() != PackageFormat::Native {
                Err(format!(
                    "Cannot run `kpackagetool6` inside {:?} sandbox ({e}). Install the `.plasmoid` package from the host.",
                    PackageFormat::detect()
                ))
            } else {
                Err(format!(
                    "Failed to run kpackagetool6 ({e}). Is KDE Plasma 6 (`libplasma` / `kpackage`) installed?"
                ))
            }
        }
    }
}

pub fn uninstall_kde() -> Result<String, String> {
    ensure_native_host_install()?;
    let output = Command::new("kpackagetool6")
        .args(["-t", "Plasma/Applet", "-r", PLASMOID_ID])
        .output();

    match output {
        Ok(out) if out.status.success() => {
            Ok(format!("✓ Uninstalled KDE Plasma 6 Plasmoid ({PLASMOID_ID})."))
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if stderr.is_empty() {
                format!("kpackagetool6 exited with {}", out.status)
            } else {
                format!("kpackagetool6 failed: {stderr}")
            })
        }
        Err(e) => Err(format!("Failed to run kpackagetool6: {e}")),
    }
}

pub fn install_gnome() -> Result<String, String> {
    ensure_native_host_install()?;
    let Some(src) = locate_integration_dir("gnome-extension") else {
        return Err("Could not locate `integrations/gnome-extension` directory.".into());
    };

    let _ = install_dbus_and_systemd();

    let dest = data_dir().join("gnome-shell/extensions").join(GNOME_UUID);
    copy_dir_recursive(&src, &dest)
        .map_err(|e| format!("Failed to copy GNOME extension files: {e}"))?;

    let schemas = dest.join("schemas");
    if schemas.exists() {
        let _ = Command::new("glib-compile-schemas").arg(&schemas).status();
    }

    let _ = Command::new("gnome-extensions")
        .args(["enable", GNOME_UUID])
        .status();

    Ok(format!(
        "✓ GNOME Shell Extension installed at {}\n  \
         If running GNOME Wayland, log out/in once or enable it in the Extensions app.",
        dest.display()
    ))
}

pub fn uninstall_gnome() -> Result<String, String> {
    ensure_native_host_install()?;
    let _ = Command::new("gnome-extensions")
        .args(["disable", GNOME_UUID])
        .status();
    let dest = data_dir().join("gnome-shell/extensions").join(GNOME_UUID);
    if dest.exists() {
        std::fs::remove_dir_all(&dest)
            .map_err(|e| format!("Failed to remove {}: {e}", dest.display()))?;
    }
    Ok(format!("✓ Uninstalled GNOME Shell Extension ({GNOME_UUID})."))
}

fn resolve_host_daemon_exec() -> String {
    match PackageFormat::detect() {
        PackageFormat::Flatpak => "flatpak run io.github.solarpush.RegionToShare daemon".to_string(),
        PackageFormat::Snap => "/snap/bin/region-to-share daemon".to_string(),
        PackageFormat::Native => {
            let exe = std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "region-to-share".to_string());
            format!("{exe} daemon")
        }
    }
}

pub fn install_dbus_and_systemd() -> Result<String, String> {
    ensure_native_host_install()?;
    let daemon_exec = resolve_host_daemon_exec();

    let dbus_dir = data_dir().join("dbus-1/services");
    let _ = std::fs::create_dir_all(&dbus_dir);
    let dbus_file = dbus_dir.join("io.github.solarpush.RegionToShare.service");
    let dbus_content = format!(
        "[D-BUS Service]\n\
         Name=io.github.solarpush.RegionToShare\n\
         Exec={daemon_exec}\n\
         SystemdService=region-to-share.service\n"
    );
    std::fs::write(&dbus_file, dbus_content)
        .map_err(|e| format!("Failed to write D-Bus service file: {e}"))?;

    let systemd_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from(".config"))
        .join("systemd/user");
    let _ = std::fs::create_dir_all(&systemd_dir);
    let unit_file = systemd_dir.join("region-to-share.service");
    let unit_content = format!(
        "[Unit]\n\
         Description=Region to Share D-Bus Session Service\n\
         PartOf=graphical-session.target\n\
         After=graphical-session.target\n\n\
         [Service]\n\
         Type=simple\n\
         ExecStart={daemon_exec}\n\
         KillMode=process\n\
         Restart=on-failure\n\n\
         [Install]\n\
         WantedBy=graphical-session.target\n"
    );
    std::fs::write(&unit_file, unit_content)
        .map_err(|e| format!("Failed to write systemd user unit: {e}"))?;

    // Reload systemd user manager and D-Bus broker/daemon immediately so newly created
    // `.service` files are activatable right away without logging out.
    let _ = Command::new("systemctl")
        .args(["--user", "daemon-reload"])
        .status();
    let _ = Command::new("systemctl")
        .args(["--user", "reset-failed", "region-to-share.service"])
        .status();

    let reloaded_busctl = Command::new("busctl")
        .args([
            "--user",
            "call",
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "ReloadConfig",
        ])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !reloaded_busctl {
        let _ = Command::new("dbus-send")
            .args([
                "--session",
                "--type=method_call",
                "--dest=org.freedesktop.DBus",
                "/org/freedesktop/DBus",
                "org.freedesktop.DBus.ReloadConfig",
            ])
            .status();
    }

    // Hot-swap any running idle daemon to the freshly installed binary, and pre-activate
    // the D-Bus service if no active GUI/daemon currently owns the bus name.
    let _ = Command::new("systemctl")
        .args(["--user", "try-restart", "region-to-share.service"])
        .status();
    let _ = Command::new("busctl")
        .args([
            "--user",
            "call",
            "org.freedesktop.DBus",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "StartServiceByName",
            "su",
            "io.github.solarpush.RegionToShare",
            "0",
        ])
        .status();

    Ok(format!(
        "✓ Installed & reloaded D-Bus service at {}\n✓ Installed systemd user unit at {}",
        dbus_file.display(),
        unit_file.display()
    ))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
