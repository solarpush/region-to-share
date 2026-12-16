//! Tabbed v3 Settings panel (Capture, Recording, Window & HUD, KDE & GNOME, Diagnostics).

use crate::icons::Icon;
use crate::theme::Palette;
use crate::widgets::{pill_button, status_badge};
use egui::{ComboBox, RichText, Slider, Ui};
use region_config::ConfigStore;
use region_core::{
    AudioMode, ContainerFormat, HardwareEncoder, HudMode, PauseScreenMode, PortalSelectionStrategy,
    UiTheme, VideoCodec,
};
use region_platform::integrate::{
    DOCS_FLATPAK_INTEGRATIONS_URL, DOCS_INTEGRATIONS_URL, DOCS_SNAP_LIMITATIONS_URL,
    IntegrationStatus,
};
use region_platform::{app_version, open_external_url, DesktopEnvironment, DisplayServer, PackageFormat};
use region_recorder::EncoderCapabilities;
use rust_i18n::t;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Capture,
    Recording,
    Display,
    Integrations,
    Diagnostics,
}

/// Actions requested from the settings screen (e.g. install KDE/GNOME integration).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    Close,
    ClearRestoreToken,
    InstallKdePlasmoid,
    UninstallKdePlasmoid,
    InstallGnomeExtension,
    UninstallGnomeExtension,
    ThemeChanged,
    LanguageChanged,
    BrowsePauseVideo,
}

/// Snapshot of desktop panel integration UI state passed into [`render_settings_view`].
pub struct IntegrationUiState<'a> {
    pub status: &'a IntegrationStatus,
    pub busy: bool,
    pub feedback: Option<&'a str>,
}

pub fn render_settings_view(
    ui: &mut Ui,
    palette: Palette,
    store: &mut ConfigStore,
    active_tab: &mut SettingsTab,
    enc_caps: &EncoderCapabilities,
    integrations: IntegrationUiState<'_>,
) -> Option<SettingsAction> {
    let integration_status = integrations.status;
    let integration_busy = integrations.busy;
    let integration_feedback = integrations.feedback;
    let mut action = None;

    // Header
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(t!("settings.title"))
                .size(18.0)
                .strong()
                .color(palette.text_primary),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if pill_button(
                ui,
                palette,
                Icon::Check,
                &t!("settings.save_close"),
                true,
                palette.accent_share,
            )
            .clicked()
            {
                let _ = store.save();
                action = Some(SettingsAction::Close);
            }
        });
    });

    ui.add_space(8.0);

    // Tab bar
    ui.horizontal_wrapped(|ui| {
        let tabs = [
            (SettingsTab::Capture, t!("settings.tab_capture")),
            (SettingsTab::Recording, t!("settings.tab_recording")),
            (SettingsTab::Display, t!("settings.tab_display")),
            (SettingsTab::Integrations, t!("settings.tab_integrations")),
            (SettingsTab::Diagnostics, t!("settings.tab_diagnostics")),
        ];
        for (tab, label) in tabs {
            let selected = *active_tab == tab;
            let btn = ui.add(
                egui::Button::new(
                    RichText::new(label)
                        .size(12.0)
                        .color(if selected {
                            egui::Color32::WHITE
                        } else {
                            palette.text_secondary
                        }),
                )
                .fill(if selected {
                    palette.accent_share
                } else {
                    palette.bg_elevated
                })
                .rounding(egui::Rounding::same(8.0)),
            );
            if btn.clicked() {
                *active_tab = tab;
            }
        }
    });

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);

    egui::ScrollArea::vertical().show(ui, |ui| match active_tab {
        SettingsTab::Capture => {
            let cfg = &mut store.config;
            ui.horizontal(|ui| {
                ui.label(t!("settings.framerate"));
                let mut fps = cfg.capture.frame_rate as i32;
                if ui.add(Slider::new(&mut fps, 15..=120).suffix(" FPS")).changed() {
                    cfg.capture.frame_rate = fps as u32;
                }
            });
            ui.checkbox(&mut cfg.capture.show_cursor, t!("settings.show_cursor"));
            ui.checkbox(&mut cfg.capture.remember_region, t!("settings.remember_region"));
            ui.checkbox(&mut cfg.capture.auto_use_last_region, t!("settings.auto_use_region"));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            if DisplayServer::detect().is_wayland() {
                ui.horizontal(|ui| {
                    ui.label(t!("settings.portal_strategy"));
                    let s_auto = t!("settings.portal_auto").to_string();
                    let s_native = t!("settings.portal_native").to_string();
                    let s_overlay = t!("settings.portal_overlay").to_string();
                    let current_lbl = match cfg.portal.selection_strategy {
                        PortalSelectionStrategy::Auto => s_auto.as_str(),
                        PortalSelectionStrategy::NativeDirect => s_native.as_str(),
                        PortalSelectionStrategy::CustomOverlay => s_overlay.as_str(),
                    };
                    ComboBox::from_id_salt("portal_strategy_combo")
                        .selected_text(current_lbl)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut cfg.portal.selection_strategy,
                                PortalSelectionStrategy::Auto,
                                &s_auto,
                            );
                            ui.selectable_value(
                                &mut cfg.portal.selection_strategy,
                                PortalSelectionStrategy::NativeDirect,
                                &s_native,
                            );
                            ui.selectable_value(
                                &mut cfg.portal.selection_strategy,
                                PortalSelectionStrategy::CustomOverlay,
                                &s_overlay,
                            );
                        });
                });
                ui.add_space(4.0);
            }

            ui.checkbox(
                &mut cfg.portal.enable_virtual_camera,
                t!("hub.virtual_cam_toggle"),
            );
            ui.label(
                RichText::new(t!("hub.virtual_cam_hint"))
                    .size(11.0)
                    .color(palette.text_muted),
            );

            ui.add_space(6.0);
            let has_token = cfg.portal.restore_token.is_some();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if has_token {
                        t!("settings.restore_token_saved")
                    } else {
                        t!("settings.restore_token_none")
                    })
                    .size(11.5)
                    .color(palette.text_muted),
                );
                if has_token
                    && ui
                        .small_button(t!("settings.clear_restore_token"))
                        .clicked()
                {
                    action = Some(SettingsAction::ClearRestoreToken);
                }
            });
        }

        SettingsTab::Recording => {
            let rec = &mut store.config.recording;
            ui.horizontal(|ui| {
                ui.label(t!("settings.container"));
                let items = [
                    (ContainerFormat::Mkv, "MKV (Crash-Safe Live)"),
                    (ContainerFormat::Mp4, "MP4 (Fragmented Crash-Safe)"),
                    (ContainerFormat::Webm, "WebM (VP9 / AV1)"),
                    (ContainerFormat::Gif, "GIF"),
                ];
                let lbl = items
                    .iter()
                    .find(|(k, _)| *k == rec.container)
                    .map(|(_, v)| *v)
                    .unwrap_or("MKV");
                ComboBox::from_id_salt("rec_container")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in items {
                            ui.selectable_value(&mut rec.container, k, v);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.codec"));
                let items = [
                    (VideoCodec::Auto, "Auto"),
                    (VideoCodec::H264, "H.264"),
                    (VideoCodec::Hevc, "HEVC (H.265)"),
                    (VideoCodec::Av1, "AV1"),
                    (VideoCodec::Vp9, "VP9"),
                ];
                let lbl = items
                    .iter()
                    .find(|(k, _)| *k == rec.codec)
                    .map(|(_, v)| *v)
                    .unwrap_or("Auto");
                ComboBox::from_id_salt("rec_codec")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in items {
                            ui.selectable_value(&mut rec.codec, k, v);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.hw_accel"));
                let items = [
                    (HardwareEncoder::Auto, "Auto (GPU -> CPU)"),
                    (HardwareEncoder::Vaapi, "VA-API (Intel / AMD)"),
                    (HardwareEncoder::Nvenc, "NVENC (NVIDIA)"),
                    (HardwareEncoder::Cpu, "CPU Software"),
                ];
                let lbl = items
                    .iter()
                    .find(|(k, _)| *k == rec.hw_accel)
                    .map(|(_, v)| *v)
                    .unwrap_or("Auto");
                ComboBox::from_id_salt("rec_hw")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in items {
                            ui.selectable_value(&mut rec.hw_accel, k, v);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.audio"));
                let a_none = t!("settings.audio_none").to_string();
                let a_desk = t!("settings.audio_desktop").to_string();
                let a_mic = t!("settings.audio_mic").to_string();
                let a_both = t!("settings.audio_both").to_string();
                let items = [
                    (AudioMode::None, a_none.as_str()),
                    (AudioMode::Desktop, a_desk.as_str()),
                    (AudioMode::Mic, a_mic.as_str()),
                    (AudioMode::Both, a_both.as_str()),
                ];
                let lbl = items
                    .iter()
                    .find(|(k, _)| *k == rec.audio_mode)
                    .map(|(_, v)| *v)
                    .unwrap_or(a_none.as_str());
                ComboBox::from_id_salt("rec_audio")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in items {
                            ui.selectable_value(&mut rec.audio_mode, k, v);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.quality_crf"));
                let mut crf = rec.quality_crf as i32;
                if ui.add(Slider::new(&mut crf, 14..=34)).changed() {
                    rec.quality_crf = crf as u8;
                }
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.output_dir"));
                ui.add(
                    egui::TextEdit::singleline(&mut rec.output_dir)
                        .hint_text("~/Videos/RegionToShare")
                        .desired_width(220.0),
                );
            });

            ui.checkbox(&mut rec.remux_mp4_faststart, t!("settings.mp4_faststart"));
        }

        SettingsTab::Display => {
            let disp = &mut store.config.display;
            let ui_cfg = &mut store.config.ui;

            ui.horizontal(|ui| {
                ui.label(t!("settings.hud_mode"));
                let h_detached = t!("settings.hud_detached").to_string();
                let h_auto = t!("settings.hud_autohide").to_string();
                let h_tray = t!("settings.hud_tray").to_string();
                let items = [
                    (HudMode::DetachedPill, h_detached.as_str()),
                    (HudMode::AutoHide, h_auto.as_str()),
                    (HudMode::TrayOnly, h_tray.as_str()),
                ];
                let lbl = items
                    .iter()
                    .find(|(k, _)| *k == disp.hud_mode)
                    .map(|(_, v)| *v)
                    .unwrap_or(h_detached.as_str());
                ComboBox::from_id_salt("hud_mode_combo")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in items {
                            ui.selectable_value(&mut disp.hud_mode, k, v);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.window_opacity"));
                let mut pct = (disp.opacity.clamp(0.3, 1.0) * 100.0).round() as i32;
                if ui.add(Slider::new(&mut pct, 30..=100).suffix("%")).changed() {
                    disp.opacity = (pct as f32 / 100.0).clamp(0.3, 1.0);
                }
            });

            ui.checkbox(&mut disp.auto_background, t!("settings.auto_background"));
            ui.checkbox(&mut disp.show_decorations, t!("settings.show_decorations"));
            ui.checkbox(&mut disp.always_on_top, t!("settings.always_on_top"));
            ui.checkbox(&mut disp.show_capture_border, t!("settings.capture_border"));
            if DisplayServer::detect().is_wayland() {
                ui.label(
                    RichText::new(t!("settings.capture_border_wayland_note"))
                        .size(10.5)
                        .color(palette.text_muted),
                );
            }
            ui.checkbox(&mut ui_cfg.show_selection_grid, t!("settings.selection_grid"));
            ui.checkbox(&mut ui_cfg.show_magnifier, t!("settings.selection_magnifier"));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.label(
                RichText::new(t!("settings.pause_section"))
                    .strong()
                    .size(12.5)
                    .color(palette.text_primary),
            );
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label(t!("settings.pause_mode"));
                let msg_lbl = t!("settings.pause_mode_message").to_string();
                let vid_lbl = t!("settings.pause_mode_video").to_string();
                let current_lbl = match disp.pause_mode {
                    PauseScreenMode::Message => msg_lbl.as_str(),
                    PauseScreenMode::Video => vid_lbl.as_str(),
                };
                ComboBox::from_id_salt("pause_mode_combo")
                    .selected_text(current_lbl)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut disp.pause_mode, PauseScreenMode::Message, &msg_lbl);
                        ui.selectable_value(&mut disp.pause_mode, PauseScreenMode::Video, &vid_lbl);
                    });
            });

            match disp.pause_mode {
                PauseScreenMode::Message => {
                    ui.horizontal(|ui| {
                        ui.label(t!("settings.pause_message"));
                        ui.add(
                            egui::TextEdit::singleline(&mut disp.pause_message)
                                .hint_text(t!("pause.default_message"))
                                .desired_width(270.0),
                        );
                    });
                }
                PauseScreenMode::Video => {
                    ui.horizontal(|ui| {
                        ui.label(t!("settings.pause_video"));
                        ui.add(
                            egui::TextEdit::singleline(&mut disp.pause_video_path)
                                .hint_text("/path/to/pause.mp4")
                                .desired_width(205.0),
                        );
                        if ui.button(t!("settings.browse")).clicked() {
                            action = Some(SettingsAction::BrowsePauseVideo);
                        }
                    });
                    let trimmed = disp.pause_video_path.trim();
                    if !trimmed.is_empty() && !std::path::Path::new(trimmed).is_file() {
                        ui.label(
                            RichText::new(format!("⚠ {}", t!("settings.pause_video_missing")))
                                .size(11.0)
                                .color(palette.accent_warn),
                        );
                    }
                }
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(t!("settings.theme"));
                let prev = ui_cfg.theme;
                let t_auto = t!("settings.theme_auto").to_string();
                let t_dark = t!("settings.theme_dark").to_string();
                let t_light = t!("settings.theme_light").to_string();
                let cur_theme = match ui_cfg.theme {
                    UiTheme::Auto => t_auto.as_str(),
                    UiTheme::Dark => t_dark.as_str(),
                    UiTheme::Light => t_light.as_str(),
                };
                ComboBox::from_id_salt("theme_combo")
                    .selected_text(cur_theme)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut ui_cfg.theme, UiTheme::Auto, &t_auto);
                        ui.selectable_value(&mut ui_cfg.theme, UiTheme::Dark, &t_dark);
                        ui.selectable_value(&mut ui_cfg.theme, UiTheme::Light, &t_light);
                    });
                if ui_cfg.theme != prev {
                    action = Some(SettingsAction::ThemeChanged);
                }
            });

            ui.horizontal(|ui| {
                ui.label(t!("settings.language"));
                let current = if ui_cfg.language.is_empty() {
                    "auto".to_string()
                } else {
                    ui_cfg.language.clone()
                };
                let mut selected = current.clone();
                let langs = [
                    ("auto", t!("settings.lang_auto").to_string()),
                    ("fr", "Français".to_string()),
                    ("en", "English".to_string()),
                ];
                let lbl = langs
                    .iter()
                    .find(|(k, _)| *k == selected)
                    .map(|(_, v)| v.as_str())
                    .unwrap_or("Auto");
                ComboBox::from_id_salt("lang_combo")
                    .selected_text(lbl)
                    .show_ui(ui, |ui| {
                        for (k, v) in &langs {
                            ui.selectable_value(&mut selected, (*k).to_string(), v);
                        }
                    });
                if selected != current {
                    ui_cfg.language = if selected == "auto" {
                        String::new()
                    } else {
                        selected
                    };
                    action = Some(SettingsAction::LanguageChanged);
                }
            });
        }

        SettingsTab::Integrations => {
            let pkg = PackageFormat::detect();

            ui.label(
                RichText::new(t!("settings.integrations_title"))
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(t!("settings.integrations_desc"))
                    .size(12.0)
                    .color(palette.text_secondary),
            );
            ui.add_space(10.0);

            match pkg {
                PackageFormat::Native => {
                    ui.add_enabled_ui(!integration_busy, |ui| {
                        // KDE Plasma 6 row
                        ui.horizontal(|ui| {
                            let kde_lbl = if integration_status.kde_installed {
                                t!("settings.update_kde")
                            } else {
                                t!("settings.install_kde")
                            };
                            if pill_button(
                                ui,
                                palette,
                                Icon::Layers,
                                &kde_lbl,
                                true,
                                palette.accent_share,
                            )
                            .clicked()
                            {
                                action = Some(SettingsAction::InstallKdePlasmoid);
                            }

                            status_badge(
                                ui,
                                palette,
                                &if integration_status.kde_installed {
                                    t!("settings.status_installed")
                                } else {
                                    t!("settings.status_not_installed")
                                },
                                if integration_status.kde_installed {
                                    palette.accent_live
                                } else {
                                    palette.text_muted
                                },
                                false,
                            );

                            if integration_status.kde_installed
                                && pill_button(
                                    ui,
                                    palette,
                                    Icon::Trash,
                                    &t!("settings.uninstall_kde"),
                                    false,
                                    palette.accent_record,
                                )
                                .clicked()
                            {
                                action = Some(SettingsAction::UninstallKdePlasmoid);
                            }
                        });

                        ui.add_space(6.0);

                        // GNOME Shell row
                        ui.horizontal(|ui| {
                            let gnome_lbl = if integration_status.gnome_installed {
                                t!("settings.update_gnome")
                            } else {
                                t!("settings.install_gnome")
                            };
                            if pill_button(
                                ui,
                                palette,
                                Icon::Sparkles,
                                &gnome_lbl,
                                false,
                                palette.accent_purple,
                            )
                            .clicked()
                            {
                                action = Some(SettingsAction::InstallGnomeExtension);
                            }

                            status_badge(
                                ui,
                                palette,
                                &if integration_status.gnome_installed {
                                    t!("settings.status_installed")
                                } else {
                                    t!("settings.status_not_installed")
                                },
                                if integration_status.gnome_installed {
                                    palette.accent_live
                                } else {
                                    palette.text_muted
                                },
                                false,
                            );

                            if integration_status.gnome_installed
                                && pill_button(
                                    ui,
                                    palette,
                                    Icon::Trash,
                                    &t!("settings.uninstall_gnome"),
                                    false,
                                    palette.accent_record,
                                )
                                .clicked()
                            {
                                action = Some(SettingsAction::UninstallGnomeExtension);
                            }
                        });
                    });

                    if let Some(msg) = integration_feedback {
                        ui.add_space(8.0);
                        let is_err = msg.starts_with('✗');
                        ui.label(
                            RichText::new(msg).size(11.5).color(if is_err {
                                palette.accent_warn
                            } else {
                                palette.accent_live
                            }),
                        );
                    }

                    ui.add_space(8.0);
                    if pill_button(
                        ui,
                        palette,
                        Icon::Share,
                        &t!("settings.open_integrations_docs"),
                        false,
                        palette.accent_share,
                    )
                    .clicked()
                        && open_external_url(DOCS_INTEGRATIONS_URL).is_err()
                    {
                        ui.ctx()
                            .open_url(egui::OpenUrl::new_tab(DOCS_INTEGRATIONS_URL));
                    }
                }

                PackageFormat::Flatpak => {
                    egui::Frame::none()
                        .fill(palette.bg_elevated)
                        .stroke(egui::Stroke::new(1.0_f32, palette.accent_share))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(t!("settings.integrations_flatpak_title"))
                                    .strong()
                                    .size(13.0)
                                    .color(palette.accent_share),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(t!("settings.integrations_flatpak_desc"))
                                    .size(12.0)
                                    .color(palette.text_secondary),
                            );
                            ui.add_space(10.0);
                            if pill_button(
                                ui,
                                palette,
                                Icon::Share,
                                &t!("settings.open_flatpak_guide"),
                                true,
                                palette.accent_share,
                            )
                            .clicked()
                                && open_external_url(DOCS_FLATPAK_INTEGRATIONS_URL).is_err()
                            {
                                ui.ctx()
                                    .open_url(egui::OpenUrl::new_tab(DOCS_FLATPAK_INTEGRATIONS_URL));
                            }
                        });
                }

                PackageFormat::Snap => {
                    egui::Frame::none()
                        .fill(palette.bg_elevated)
                        .stroke(egui::Stroke::new(1.0_f32, palette.accent_warn))
                        .rounding(egui::Rounding::same(10.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(t!("settings.integrations_snap_title"))
                                    .strong()
                                    .size(13.0)
                                    .color(palette.accent_warn),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(t!("settings.integrations_snap_desc"))
                                    .size(12.0)
                                    .color(palette.text_secondary),
                            );
                            ui.add_space(10.0);
                            if pill_button(
                                ui,
                                palette,
                                Icon::Share,
                                &t!("settings.open_snap_guide"),
                                true,
                                palette.accent_warn,
                            )
                            .clicked()
                                && open_external_url(DOCS_SNAP_LIMITATIONS_URL).is_err()
                            {
                                ui.ctx()
                                    .open_url(egui::OpenUrl::new_tab(DOCS_SNAP_LIMITATIONS_URL));
                            }
                        });
                }
            }

            ui.add_space(10.0);
            ui.separator();
            ui.label(
                RichText::new(t!("settings.cli_commands_title"))
                    .strong()
                    .size(12.0)
                    .color(palette.text_primary),
            );
            let cmd = pkg.launch_command();
            ui.label(
                RichText::new(format!(
                    "• {cmd} share --native-portal\n• {cmd} record -o demo.mkv --fps 60\n• {cmd} toggle-record"
                ))
                .monospace()
                .size(11.0)
                .color(palette.text_secondary),
            );
        }

        SettingsTab::Diagnostics => {
            let ds = DisplayServer::detect();
            let de = DesktopEnvironment::detect();
            let pkg = PackageFormat::detect();

            let rows = [
                (t!("settings.diag_version").to_string(), format!("v{}", app_version())),
                (t!("settings.diag_display").to_string(), ds.label().to_string()),
                (t!("settings.diag_desktop").to_string(), de.label().to_string()),
                (t!("settings.diag_package").to_string(), format!("{pkg:?}")),
                (
                    t!("settings.diag_kde_portal").to_string(),
                    if de.has_native_portal_region_picker() {
                        "Supported (KWin stream_region)".into()
                    } else {
                        "Using Pro Overlay".into()
                    },
                ),
                (
                    t!("settings.diag_ffmpeg").to_string(),
                    enc_caps
                        .ffmpeg_version
                        .clone()
                        .unwrap_or_else(|| "Not found in PATH".into()),
                ),
                (
                    t!("settings.diag_vaapi").to_string(),
                    enc_caps
                        .vaapi_render_node
                        .clone()
                        .unwrap_or_else(|| "None".into()),
                ),
                (t!("settings.diag_encoders").to_string(), enc_caps.encoders.join(", ")),
            ];

            for (k, v) in rows {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{k}:"))
                            .strong()
                            .size(12.0)
                            .color(palette.text_secondary),
                    );
                    ui.label(RichText::new(v).monospace().size(11.5).color(palette.text_primary));
                });
            }
        }
    });

    action
}
