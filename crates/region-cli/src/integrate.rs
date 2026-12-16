//! CLI wrappers around `region_platform::integrate` for installing & checking
//! the KDE Plasma 6 Plasmoid, GNOME Shell Extension, D-Bus service, and systemd unit.

pub use region_platform::integrate::check_installed;

fn run_result(res: Result<String, String>) -> i32 {
    match res {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(err) => {
            eprintln!("{err}");
            1
        }
    }
}

pub fn print_status() -> i32 {
    let st = region_platform::integrate::integration_status();
    println!(
        "KDE Plasma 6 Plasmoid ({}): {}",
        region_platform::integrate::PLASMOID_ID,
        if st.kde_installed {
            "installed"
        } else {
            "not installed"
        }
    );
    println!(
        "GNOME Shell Extension ({}): {}",
        region_platform::integrate::GNOME_UUID,
        if st.gnome_installed {
            "installed"
        } else {
            "not installed"
        }
    );
    println!(
        "D-Bus Activation Service: {}",
        if let Some(path) = st.dbus_service_path {
            format!("installed ({})", path.display())
        } else {
            "not installed".into()
        }
    );
    0
}

pub fn install_kde() -> i32 {
    run_result(region_platform::integrate::install_kde())
}

pub fn uninstall_kde() -> i32 {
    run_result(region_platform::integrate::uninstall_kde())
}

pub fn install_gnome() -> i32 {
    run_result(region_platform::integrate::install_gnome())
}

pub fn uninstall_gnome() -> i32 {
    run_result(region_platform::integrate::uninstall_gnome())
}

pub fn install_dbus_and_systemd() -> i32 {
    run_result(region_platform::integrate::install_dbus_and_systemd())
}
