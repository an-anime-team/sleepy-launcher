// SPDX-License-Identifier: GPL-3.0-or-later
//
// sleepy-launcher
// Copyright (C) 2021 - 2026  Nikita Podvirnyi <krypt0nn@dawn.wine>
// Copyright (C) 2025 - 2026  @JohnTheCoolingFan <ivan8215145640@gmail.com>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use anime_launcher_sdk::anime_game_core::sophon::api::schemas::DownloadOrDiff;
use anime_launcher_sdk::anime_game_core::sophon::api::schemas::sophon_diff::SophonDiff;
use anime_launcher_sdk::anime_game_core::sophon::api::schemas::sophon_manifests::SophonDownloadInfo;
use relm4::actions::*;
use gtk::prelude::*;
use adw::prelude::*;
use gtk::glib::clone;

mod repair_game;
mod download_wine;
mod install_dxvk;
mod install_dx12;
mod create_prefix;
mod download_diff;
mod migrate_folder;
mod disable_telemetry;
mod launch;
mod import_game;

use anime_launcher_sdk::components::loader::ComponentsLoader;
use anime_launcher_sdk::config::ConfigExt;
use anime_launcher_sdk::zzz::config::Config;
use anime_launcher_sdk::zzz::config::schema::launcher::LauncherStyle;
use anime_launcher_sdk::zzz::states::*;

use crate::*;
use crate::ui::components::*;
use super::preferences::main::*;
use super::about::*;

relm4::new_action_group!(WindowActionGroup, "win");

relm4::new_stateless_action!(LauncherFolder, WindowActionGroup, "launcher_folder");
relm4::new_stateless_action!(GameFolder, WindowActionGroup, "game_folder");
relm4::new_stateless_action!(ConfigFile, WindowActionGroup, "config_file");
relm4::new_stateless_action!(DebugFile, WindowActionGroup, "debug_file");

relm4::new_stateless_action!(SignalSearchUrl, WindowActionGroup, "signal_search_url");

relm4::new_stateless_action!(About, WindowActionGroup, "about");

pub static mut MAIN_WINDOW: Option<adw::ApplicationWindow> = None;
pub static mut PREFERENCES_WINDOW: Option<AsyncController<PreferencesApp>> = None;

pub struct App {
    progress_bar: AsyncController<ProgressBar>,

    toast_overlay: adw::ToastOverlay,

    loading: Option<Option<String>>,
    style: LauncherStyle,
    use_video_background: bool,
    background_index: u8,
    state: Option<LauncherState>,

    downloading: bool,
    disabled_buttons: bool,
    kill_game_button: bool,
    disabled_kill_game_button: bool
}

#[derive(Debug)]
pub enum AppMsg {
    UpdateLauncherState {
        /// Perform action when game or voice downloading is required
        /// Needed for chained executions (e.g. update one voice after another)
        perform_on_download_needed: bool,

        /// Show status gathering progress page
        show_status_page: bool
    },

    /// Supposed to be called automatically on app's run when the latest game
    /// version was retrieved from the API
    SetGameDiff(Option<VersionDiff>),

    /// Supposed to be called automatically on app's run when the launcher state
    /// was chosen
    SetLauncherState(Option<LauncherState>),

    SetLauncherStyle(LauncherStyle),
    SetVideoBackground(bool),
    SetBackgroundIndex(u8),
    SetLoadingStatus(Option<Option<String>>),

    SetDownloading(bool),
    DisableButtons(bool),
    SetKillGameButton(bool),
    DisableKillGameButton(bool),

    OpenPreferences,
    RepairGame,
    RemakePrefix,

    ImportGame,
    ImportGameFromPath(std::path::PathBuf),

    PredownloadUpdate,
    PerformAction,

    HideWindow,
    ShowWindow,

    SuggestTimeoutFix,

    Toast {
        title: String,
        description: Option<String>
    }
}

#[relm4::component(pub)]
impl SimpleComponent for App {
    type Init = ();
    type Input = AppMsg;
    type Output = ();

    menu! {
        main_menu: {
            section! {
                &i18n!("launcher-folder") => LauncherFolder,
                &i18n!("game-folder") => GameFolder,
                &i18n!("config-file") => ConfigFile,
                &i18n!("debug-file") => DebugFile,
            },

            section! {
                &i18n!("signal-search-url") => SignalSearchUrl
            },

            section! {
                &i18n!("about") => About
            }
        }
    }

    view! {
        main_window = adw::ApplicationWindow {
            set_icon_name: Some(APP_ID),

            #[watch]
            set_default_size: (
                match model.style {
                    LauncherStyle::Modern => 900,
                    LauncherStyle::Classic => 1152 // (w = 2560 / 1440 * h, where 2560x1440 is default background picture resolution)
                },
                match model.style {
                    LauncherStyle::Modern => 600,
                    LauncherStyle::Classic => 648
                }
            ),

            #[watch]
            set_css_classes: &{
                let mut classes = vec!["background", "csd"];

                if APP_DEBUG {
                    classes.push("devel");
                }

                match model.style {
                    LauncherStyle::Modern => (),
                    LauncherStyle::Classic => {
                        if model.loading.is_none() {
                            classes.push("classic-style");
                        }
                    }
                }

                classes
            },

            #[local_ref]
            toast_overlay -> adw::ToastOverlay {
                gtk::Overlay {
                    #[name = "background_video"]
                    gtk::Picture::new() {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Fill,
                        set_valign: gtk::Align::Fill,
                        set_content_fit: gtk::ContentFit::Cover,
                        #[watch]
                        set_visible: model.style == LauncherStyle::Classic && model.use_video_background && model.loading.is_none() && crate::BACKGROUND_VIDEO_FILE.exists(),

                        #[wrap(Some)]
                        set_paintable = &gtk::MediaFile::for_filename(crate::BACKGROUND_VIDEO_FILE.as_path()) {
                            set_muted: true,
                            set_loop: true,
                            #[watch]
                            set_playing: !model.kill_game_button && model.style == LauncherStyle::Classic && model.use_video_background && model.loading.is_none() && crate::BACKGROUND_VIDEO_FILE.exists(),

                            connect_error_notify: |mstream| {
                                if let Some(err) = mstream.error() {
                                    tracing::error!("Background video stream error: {err}");
                                }
                            }
                        }
                    },

                    add_overlay = &gtk::Box {
                        #[watch]
                        set_css_classes: if model.style == LauncherStyle::Classic && model.use_video_background && model.loading.is_none() {&["background-overlay"]} else {&[""]},
                    },

                    #[name = "ui_contents"]
                    add_overlay = &gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,

                        adw::HeaderBar {
                            #[watch]
                            set_css_classes: match model.style {
                                LauncherStyle::Modern => &[""],
                                LauncherStyle::Classic => &["flat"]
                            },

                            #[wrap(Some)]
                            set_title_widget = &adw::WindowTitle {
                                #[watch]
                                set_title: match model.style {
                                    LauncherStyle::Modern => "Sleepy Launcher",
                                    LauncherStyle::Classic => ""
                                }
                            },

                            pack_end = &gtk::MenuButton {
                                set_icon_name: "open-menu-symbolic",
                                set_menu_model: Some(&main_menu)
                            }
                        },

                        adw::StatusPage {
                            set_title: &i18n!("loading-data"),
                            set_icon_name: Some(APP_ID),
                            set_vexpand: true,

                            #[watch]
                            set_description: match &model.loading {
                                Some(Some(desc)) => Some(desc),
                                Some(None) | None => None
                            },

                            #[watch]
                            set_visible: model.loading.is_some()
                        },

                        adw::PreferencesPage {
                            #[watch]
                            set_visible: model.loading.is_none(),

                            add = &adw::PreferencesGroup {
                                set_margin_top: 48,

                                #[watch]
                                set_visible: model.style == LauncherStyle::Modern,

                                gtk::Picture {
                                    set_resource: Some(&format!("{APP_RESOURCE_PATH}/icons/scalable/apps/{APP_ID}.png")),
                                    set_vexpand: true,
                                    set_content_fit: gtk::ContentFit::ScaleDown
                                },

                                gtk::Label {
                                    set_label: "Sleepy Launcher",
                                    set_margin_top: 32,
                                    add_css_class: "title-1"
                                }
                            },

                            add = &adw::PreferencesGroup {
                                #[watch]
                                set_valign: match model.style {
                                    LauncherStyle::Modern => gtk::Align::Center,
                                    LauncherStyle::Classic => gtk::Align::End
                                },

                                #[watch]
                                set_width_request: match model.style {
                                    LauncherStyle::Modern => -1,
                                    LauncherStyle::Classic => 800
                                },

                                #[watch]
                                set_visible: model.downloading,

                                set_vexpand: true,
                                set_margin_top: 48,
                                set_margin_bottom: 48,

                                add = model.progress_bar.widget(),
                            },

                            add = &adw::PreferencesGroup {
                                #[watch]
                                set_valign: match model.style {
                                    LauncherStyle::Modern => gtk::Align::Center,
                                    LauncherStyle::Classic => gtk::Align::End
                                },

                                #[watch]
                                set_width_request: match model.style {
                                    LauncherStyle::Modern => -1,
                                    LauncherStyle::Classic => 800
                                },

                                #[watch]
                                set_visible: !model.downloading,

                                #[watch]
                                set_margin_bottom: match model.style {
                                    LauncherStyle::Modern => 48,
                                    LauncherStyle::Classic => 0
                                },

                                set_vexpand: true,

                                gtk::Box {
                                    #[watch]
                                    set_halign: match model.style {
                                        LauncherStyle::Modern => gtk::Align::Center,
                                        LauncherStyle::Classic => gtk::Align::End
                                    },

                                    #[watch]
                                    set_height_request: match model.style {
                                        LauncherStyle::Modern => -1,
                                        LauncherStyle::Classic => 40
                                    },

                                    set_margin_top: 64,
                                    set_spacing: 8,

                                    adw::Bin {
                                        set_css_classes: &["background", "round-bin"],

                                        gtk::Button {
                                            set_width_request: 44,

                                            #[watch]
                                            set_tooltip_text: Some(&i18n!("predownload-update", {
                                                "version" => match model.state.as_ref() {
                                                    Some(LauncherState::GameDiff(VersionDiff::Predownload { latest, .. })) => latest.to_string(),
                                                    _ => String::from("?")
                                                },

                                                "size" => match model.state.as_ref() {
                                                    Some(LauncherState::GameDiff(VersionDiff::Predownload { downloaded_size, .. })) => {
                                                        prettify_bytes(*downloaded_size)
                                                    }

                                                    _ => String::from("?")
                                                }
                                            })),

                                            #[watch]
                                            set_visible: matches!(model.state.as_ref(), Some(LauncherState::GameDiff(VersionDiff::Predownload { .. }))),

                                            #[watch]
                                            set_sensitive: match model.state.as_ref() {
                                                Some(LauncherState::GameDiff(VersionDiff::Predownload { download_info, .. })) => {
                                                    let config = Config::get().unwrap();
                                                    let temp = config.launcher.temp.unwrap_or_else(std::env::temp_dir);

                                                    let matching_field = match &**download_info {
                                                        DownloadOrDiff::Patch(SophonDiff {
                                                            matching_field, ..
                                                        })
                                                        | DownloadOrDiff::Download(SophonDownloadInfo {
                                                            matching_field, ..
                                                        }) => matching_field
                                                    };

                                                    // installer predownload is unused, so
                                                    // this is only going to check in `updating`
                                                    let downloaded = temp
                                                        .join(format!("updating-{}", matching_field))
                                                        .join(".predownloadcomplete")
                                                        .metadata()
                                                        .is_ok();

                                                    !downloaded
                                                }

                                                _ => false
                                            },

                                            #[watch]
                                            set_css_classes: match model.state.as_ref() {
                                                Some(LauncherState::GameDiff(VersionDiff::Predownload { download_info, .. })) => {
                                                    let config = Config::get().unwrap();
                                                    let temp = config.launcher.temp.unwrap_or_else(std::env::temp_dir);

                                                    let matching_field = match &**download_info {
                                                        DownloadOrDiff::Patch(SophonDiff {
                                                            matching_field, ..
                                                        })
                                                        | DownloadOrDiff::Download(SophonDownloadInfo {
                                                            matching_field, ..
                                                        }) => matching_field
                                                    };

                                                    // installer predownload is unused, so
                                                    // this is only going to check in `updating`
                                                    let downloaded = temp
                                                        .join(format!("updating-{}", matching_field))
                                                        .join(".predownloadcomplete")
                                                        .metadata()
                                                        .is_ok();

                                                    if downloaded {
                                                        &["success", "circular"]
                                                    } else {
                                                        &["warning", "circular"]
                                                    }
                                                }

                                                _ => &["warning", "circular"]
                                            },

                                            set_icon_name: "document-save-symbolic",
                                            set_hexpand: false,

                                            connect_clicked => AppMsg::PredownloadUpdate
                                        }
                                    },

                                    adw::Bin {
                                        set_css_classes: &["background", "round-bin"],

                                        #[watch]
                                        set_visible: !model.kill_game_button,

                                        gtk::Button {
                                            adw::ButtonContent {
                                                #[watch]
                                                set_icon_name: match &model.state {
                                                    Some(LauncherState::Launch) |
                                                    Some(LauncherState::GameDiff(VersionDiff::Latest { .. })) |
                                                    Some(LauncherState::GameDiff(VersionDiff::Predownload { .. })) => "media-playback-start-symbolic",

                                                    Some(LauncherState::FolderMigrationRequired { .. }) |
                                                    Some(LauncherState::WineNotInstalled) |
                                                    Some(LauncherState::PrefixNotExists) |
                                                    Some(LauncherState::DxvkNotInstalled) |
                                                    Some(LauncherState::Dx12NotInstalled) => "document-save-symbolic",

                                                    Some(LauncherState::GameDiff(VersionDiff::Diff {..})) |
                                                    Some(LauncherState::GameDiff(VersionDiff::NotInstalled {..})) => "document-save-symbolic",

                                                    Some(LauncherState::GameDiff(VersionDiff::Outdated {..})) |
                                                    None => "window-close-symbolic"
                                                },

                                                #[watch]
                                                set_label: &match &model.state {
                                                    Some(LauncherState::Launch) | Some(LauncherState::GameDiff(VersionDiff::Latest { .. })) |
                                                    Some(LauncherState::GameDiff(VersionDiff::Predownload { .. })) => i18n!("launch"),

                                                    Some(LauncherState::FolderMigrationRequired { .. }) => i18n!("migrate-folders"),

                                                    Some(LauncherState::WineNotInstalled) => i18n!("download-wine"),
                                                    Some(LauncherState::PrefixNotExists)  => i18n!("create-prefix"),
                                                    Some(LauncherState::DxvkNotInstalled) => i18n!("install-dxvk"),
                                                    Some(LauncherState::Dx12NotInstalled) => i18n!("install-dx12"),

                                                    Some(LauncherState::GameDiff(VersionDiff::Diff { .. })) |
                                                    Some(LauncherState::GameDiff(VersionDiff::Outdated { .. })) => i18n!("update"),

                                                    Some(LauncherState::GameDiff(VersionDiff::NotInstalled { .. })) => i18n!("download"),

                                                    None => String::from("...")
                                                }
                                            },

                                            #[watch]
                                            set_sensitive: !model.disabled_buttons && match &model.state {
                                                Some(LauncherState::GameDiff(VersionDiff::Outdated { .. })) => false,

                                                Some(_) => true,
                                                None => false
                                            },

                                            #[watch]
                                            set_css_classes: match &model.state {
                                                Some(LauncherState::GameDiff(VersionDiff::Outdated { .. })) => &["warning", "pill"],

                                                Some(_) => &["suggested-action", "pill"],
                                                None => &["pill"]
                                            },

                                            #[watch]
                                            set_tooltip_text: Some(&match &model.state {
                                                Some(LauncherState::GameDiff(VersionDiff::Outdated { .. })) => i18n!("main-window--version-outdated-tooltip"),

                                                Some(LauncherState::FolderMigrationRequired { .. }) => i18n!("migrate-folders-tooltip"),

                                                _ => String::new()
                                            }),

                                            set_hexpand: false,
                                            set_width_request: 200,

                                            connect_clicked => AppMsg::PerformAction
                                        }
                                    },

                                    adw::Bin {
                                        set_css_classes: &["background", "round-bin"],

                                        #[watch]
                                        set_visible: model.kill_game_button,

                                        gtk::Button {
                                            adw::ButtonContent {
                                                set_icon_name: "violence-symbolic", // window-close-symbolic
                                                set_label: &i18n!("kill-game-process")
                                            },

                                            #[watch]
                                            set_sensitive: !model.disabled_kill_game_button,

                                            set_css_classes: &["error", "pill"],

                                            set_hexpand: false,
                                            set_width_request: 200,

                                            connect_clicked[sender] => move |_| {
                                                sender.input(AppMsg::DisableKillGameButton(true));

                                                std::thread::spawn(clone!(
                                                    #[strong]
                                                    sender,

                                                    move || {
                                                        std::thread::sleep(std::time::Duration::from_secs(3));

                                                        sender.input(AppMsg::DisableKillGameButton(false));
                                                    }
                                                ));

                                                let result = std::process::Command::new("pkill")
                                                    .arg("-f") // full text search
                                                    .arg("-i") // case-insensitive
                                                    .arg("ZenlessZoneZero")
                                                    .spawn();

                                                if let Err(err) = result {
                                                    sender.input(AppMsg::Toast {
                                                        title: i18n!("kill-game-process-failed"),
                                                        description: Some(err.to_string())
                                                    });
                                                }

                                                // Old warning message which I don't really understand now:
                                                //
                                                // Doesn't work on all the systems
                                                // e.g. won't work if you didn't install wine system-wide
                                                // there's some reasons for it
                                                //
                                                // UPD: I've tried this, and the problem is that it's completely pointless
                                                //      For whatever reason it just doesn't work

                                                // match Config::get() {
                                                //     Ok(config) => {
                                                //         match config.get_selected_wine() {
                                                //             Ok(Some(version)) => {
                                                //                 let result = version
                                                //                     .to_wine(&config.components.path, Some(&config.game.wine.builds.join(&version.name)))
                                                //                     .with_prefix(config.get_wine_prefix_path())
                                                //                     .stop_processes(true);

                                                //                 dbg!(String::from_utf8_lossy(&result.as_ref().ok().unwrap().stdout));
                                                //                 dbg!(String::from_utf8_lossy(&result.as_ref().ok().unwrap().stderr));

                                                //                 if let Err(err) = result {
                                                //                     sender.input(AppMsg::Toast {
                                                //                         title: i18n!("kill-game-process-failed"),
                                                //                         description: Some(err.to_string())
                                                //                     });
                                                //                 }
                                                //             }

                                                //             Ok(None) => {
                                                //                 sender.input(AppMsg::Toast {
                                                //                     title: i18n!("failed-get-selected-wine"),
                                                //                     description: None
                                                //                 });
                                                //             }

                                                //             Err(err) => {
                                                //                 sender.input(AppMsg::Toast {
                                                //                     title: i18n!("failed-get-selected-wine"),
                                                //                     description: Some(err.to_string())
                                                //                 });
                                                //             }
                                                //         }
                                                //     }

                                                //     Err(err) => {
                                                //         sender.input(AppMsg::Toast {
                                                //             title: i18n!("config-file-opening-error"),
                                                //             description: Some(err.to_string())
                                                //         });
                                                //     }
                                                // }
                                            }
                                        }
                                    },

                                    adw::Bin {
                                        set_css_classes: &["background", "round-bin"],

                                        #[watch]
                                        set_visible: matches!(model.state.as_ref(),
                                            Some(LauncherState::GameDiff(VersionDiff::NotInstalled { .. }))
                                        ) && !model.kill_game_button,

                                        #[name = "import_game_button"]
                                        gtk::Button {
                                            set_width_request: 44,
                                            set_css_classes: &["circular"],
                                            set_icon_name: "document-import-symbolic",
                                            set_tooltip_text: Some(&i18n!("import-game")),

                                            #[watch]
                                            set_sensitive: !model.disabled_buttons,

                                            connect_clicked[sender] => move |_| {
                                                sender.input(AppMsg::ImportGame);
                                            }
                                        }
                                    },

                                    adw::Bin {
                                        set_css_classes: &["background", "round-bin"],

                                        gtk::Button {
                                            #[watch]
                                            set_sensitive: !model.disabled_buttons,

                                            set_width_request: 44,

                                            add_css_class: "circular",
                                            set_icon_name: "emblem-system-symbolic",

                                            connect_clicked => AppMsg::OpenPreferences
                                        }
                                    }
                                }
                            }
                        }
                    },

                    set_measure_overlay: (&ui_contents, true),
                },
            },

            connect_close_request[sender] => move |_| {
                if let Err(err) = Config::flush() {
                    sender.input(AppMsg::Toast {
                        title: i18n!("config-update-error"),
                        description: Some(err.to_string())
                    });
                }

                gtk::glib::Propagation::Proceed
            }
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>
    ) -> ComponentParts<Self> {
        tracing::info!("Initializing main window");

        let model = App {
            progress_bar: ProgressBar::builder()
                .launch(ProgressBarInit {
                    caption: None,
                    display_progress: true,
                    display_fraction: true,
                    visible: true
                })
                .detach(),

            toast_overlay: adw::ToastOverlay::new(),

            loading: Some(None),
            style: CONFIG.launcher.style,
            use_video_background: CONFIG.launcher.video_background,
            background_index: CONFIG.launcher.background_index,
            state: None,

            downloading: false,
            disabled_buttons: false,
            kill_game_button: false,
            disabled_kill_game_button: false
        };

        model.progress_bar.widget().set_halign(gtk::Align::Center);
        model.progress_bar.widget().set_width_request(360);

        let toast_overlay = &model.toast_overlay;

        let widgets = view_output!();

        // drag-and-drop onto the import button
        {
            let drop_target = gtk::DropTarget::new(
                gtk::gdk::FileList::static_type(),
                gtk::gdk::DragAction::COPY
            );
            drop_target.connect_drop(clone!(
                #[strong]
                sender,
                move |_, value, _, _| {
                    if let Ok(file_list) = value.get::<gtk::gdk::FileList>()
                        && let Some(file) = file_list.files().first()
                        && let Some(path) = file.path()
                    {
                        sender.input(AppMsg::ImportGameFromPath(path));

                        return true;
                    }

                    false
                }
            ));
            widgets.import_game_button.add_controller(drop_target);
        }

        unsafe {
            MAIN_WINDOW = Some(widgets.main_window.clone());

            PREFERENCES_WINDOW = Some(
                PreferencesApp::builder()
                    .launch(widgets.main_window.clone().into())
                    .forward(sender.input_sender(), std::convert::identity)
            );
        }

        let mut group = RelmActionGroup::<WindowActionGroup>::new();

        // TODO: reduce code somehow

        group.add_action::<LauncherFolder>(RelmAction::new_stateless(clone!(
            #[strong]
            sender,
            move |_| {
                if let Err(err) = open::that(LAUNCHER_FOLDER.as_path()) {
                    sender.input(AppMsg::Toast {
                        title: i18n!("launcher-folder-opening-error"),
                        description: Some(err.to_string())
                    });

                    tracing::error!("Failed to open launcher folder: {err}");
                }
            }
        )));

        group.add_action::<GameFolder>(RelmAction::new_stateless(clone!(
            #[strong]
            sender,
            move |_| {
                let path = match Config::get() {
                    Ok(config) => config
                        .game
                        .path
                        .for_edition(&config.launcher.edition)
                        .to_path_buf(),
                    Err(_) => CONFIG
                        .game
                        .path
                        .for_edition(&CONFIG.launcher.edition)
                        .to_path_buf()
                };

                if let Err(err) = open::that(path) {
                    sender.input(AppMsg::Toast {
                        title: i18n!("game-folder-opening-error"),
                        description: Some(err.to_string())
                    });

                    tracing::error!("Failed to open game folder: {err}");
                }
            }
        )));

        group.add_action::<ConfigFile>(RelmAction::new_stateless(clone!(
            #[strong]
            sender,
            move |_| {
                if let Ok(file) = config_file()
                    && let Err(err) = open::that(file)
                {
                    sender.input(AppMsg::Toast {
                        title: i18n!("config-file-opening-error"),
                        description: Some(err.to_string())
                    });

                    tracing::error!("Failed to open config file: {err}");
                }
            }
        )));

        group.add_action::<DebugFile>(RelmAction::new_stateless(clone!(
            #[strong]
            sender,
            move |_| {
                if let Err(err) = open::that(crate::DEBUG_FILE.as_os_str()) {
                    sender.input(AppMsg::Toast {
                        title: i18n!("debug-file-opening-error"),
                        description: Some(err.to_string())
                    });

                    tracing::error!("Failed to open debug file: {err}");
                }
            }
        )));

        group.add_action::<SignalSearchUrl>(RelmAction::new_stateless(clone!(
            #[strong]
            sender,
            move |_| {
                std::thread::spawn(clone!(
                    #[strong]
                    sender,
                    move || {
                        let config = Config::get().unwrap_or_else(|_| CONFIG.clone());

                        let web_cache = config
                            .game
                            .path
                            .for_edition(&config.launcher.edition)
                            .join(config.launcher.edition.data_folder())
                            .join("webCaches");

                        // Find newest cache folder
                        let mut web_cache_id = None;

                        if let Ok(entries) = web_cache.read_dir() {
                            for entry in entries.flatten() {
                                if entry.path().is_dir()
                                    && entry
                                        .file_name()
                                        .to_string_lossy()
                                        .trim_matches(|c| "0123456789.".contains(c))
                                        .is_empty()
                                    && Some(entry.file_name()) > web_cache_id
                                {
                                    web_cache_id = Some(entry.file_name());
                                }
                            }
                        }

                        if let Some(web_cache_id) = web_cache_id {
                            let web_cache =
                                web_cache.join(web_cache_id).join("Cache/Cache_Data/data_2");

                            match std::fs::read(web_cache) {
                                Ok(web_cache) => {
                                    let web_cache = String::from_utf8_lossy(&web_cache);

                                    // https://public-operation.[ho-yo-ver-se].com/common/gacha_record/getGachaLog?......
                                    if let Some(url) = web_cache
                                        .split("1/0/")
                                        .filter(|line| {
                                            line.starts_with("https://")
                                                && line.contains("getGachaLog")
                                        })
                                        .last()
                                        .map(|url| url.trim_end_matches('\0'))
                                    {
                                        if let Err(err) = open::that(url) {
                                            tracing::error!(
                                                "Failed to open Signal Search URL: {err}"
                                            );

                                            sender.input(AppMsg::Toast {
                                                title: i18n!("signal-search-url-opening-error"),
                                                description: Some(err.to_string())
                                            });
                                        }
                                    }
                                    else {
                                        tracing::error!("Couldn't find wishes URL: no url found");

                                        sender.input(AppMsg::Toast {
                                            title: i18n!("signal-search-url-search-failed"),
                                            description: None
                                        });
                                    }
                                }

                                Err(err) => {
                                    tracing::error!(
                                        "Couldn't find wishes URL: failed to open cache file: {err}"
                                    );

                                    sender.input(AppMsg::Toast {
                                        title: i18n!("signal-search-url-search-failed"),
                                        description: Some(err.to_string())
                                    });
                                }
                            }
                        }
                        else {
                            tracing::error!(
                                "Couldn't find Signal Search URL: cache file doesn't exist"
                            );

                            sender.input(AppMsg::Toast {
                                title: i18n!("signal-search-url-search-failed"),
                                description: None
                            });
                        }
                    }
                ));
            }
        )));

        group.add_action::<About>(RelmAction::new_stateless(move |_| unsafe {
            // I honestly don't care anymore.
            #[allow(static_mut_refs)]
            if let Some(window) = MAIN_WINDOW.as_ref() {
                AboutDialog::builder()
                    .launch(())
                    .detach()
                    .widget()
                    .present(Some(window));
            }
        }));

        widgets
            .main_window
            .insert_action_group("win", Some(&group.into_action_group()));

        tracing::info!("Main window initialized");

        let download_picture =
            model.style == LauncherStyle::Classic && !KEEP_BACKGROUND_FILE.exists();
        let download_video = model.use_video_background;
        let background_index = model.background_index;

        // Initialize some heavy tasks
        std::thread::spawn(move || {
            tracing::info!("Initializing heavy tasks");

            let mut tasks = Vec::new();

            // Download background picture if needed

            if download_picture {
                tasks.push(std::thread::spawn(clone!(
                    #[strong]
                    sender,
                    move || {
                        if let Err(err) =
                            crate::background::download_background(download_video, background_index)
                        {
                            tracing::error!("Failed to download background picture: {err}");

                            sender.input(AppMsg::Toast {
                                title: i18n!("background-downloading-failed"),
                                description: Some(err.to_string())
                            });
                        }
                    }
                )));
            }

            // Update components index

            tasks.push(std::thread::spawn(clone!(
                #[strong]
                sender,
                move || {
                    let components = ComponentsLoader::new(&CONFIG.components.path);

                    match components.is_sync(&CONFIG.components.servers) {
                        Ok(Some(_)) => (),

                        Ok(None) => {
                            for host in &CONFIG.components.servers {
                                match components.sync(host) {
                                    Ok(changes) => {
                                        sender.input(AppMsg::Toast {
                                            title: i18n!("components-index-updated"),
                                            description: if changes.is_empty() {
                                                None
                                            }
                                            else {
                                                Some(
                                                    changes
                                                        .into_iter()
                                                        .map(|line| format!("- {line}"))
                                                        .collect::<Vec<_>>()
                                                        .join("\n")
                                                )
                                            }
                                        });

                                        break;
                                    }

                                    Err(err) => {
                                        tracing::error!("Failed to sync components index");

                                        sender.input(AppMsg::Toast {
                                            title: i18n!("components-index-sync-failed"),
                                            description: Some(err.to_string())
                                        });
                                    }
                                }
                            }
                        }

                        Err(err) => {
                            tracing::error!("Failed to verify that components index synced");

                            sender.input(AppMsg::Toast {
                                title: i18n!("components-index-verify-failed"),
                                description: Some(err.to_string())
                            });
                        }
                    }
                }
            )));

            // Update initial game version status

            tasks.push(std::thread::spawn(clone!(
                #[strong]
                sender,
                move || {
                    sender.input(AppMsg::SetGameDiff(match GAME.try_get_diff() {
                        Ok(diff) => Some(diff),
                        Err(err) => {
                            tracing::error!("Failed to find game diff: {err}");

                            sender.input(AppMsg::Toast {
                                title: i18n!("game-diff-finding-error"),
                                description: Some(err.to_string())
                            });

                            None
                        }
                    }));

                    tracing::info!("Updated game version status");
                }
            )));

            // Await for tasks to finish execution
            for task in tasks {
                task.join().expect("Failed to join task");
            }

            // Update launcher state
            sender.input(AppMsg::UpdateLauncherState {
                perform_on_download_needed: false,
                show_status_page: true
            });

            // Mark app as loaded
            crate::READY.store(true, Ordering::Relaxed);

            tracing::info!("App is ready");
        });

        ComponentParts {
            model,
            widgets
        }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>) {
        tracing::debug!("Called main window event: {:?}", msg);

        match msg {
            // TODO: make function from this message like with toast
            AppMsg::UpdateLauncherState {
                perform_on_download_needed,
                show_status_page
            } => {
                if show_status_page {
                    sender.input(AppMsg::SetLoadingStatus(Some(Some(i18n!(
                        "loading-launcher-state"
                    )))));
                }
                else {
                    self.disabled_buttons = true;
                }

                let state = match LauncherState::get_from_config() {
                    Ok(state) => Some(state),
                    Err(err) => {
                        tracing::error!("Failed to update launcher state: {err}");

                        self.toast(
                            i18n!("launcher-state-updating-error"),
                            Some(err.to_string())
                        );

                        None
                    }
                };

                sender.input(AppMsg::SetLauncherState(state.clone()));

                if show_status_page {
                    sender.input(AppMsg::SetLoadingStatus(None));
                }
                else {
                    self.disabled_buttons = false;
                }

                if let Some(state) = state {
                    match state {
                        LauncherState::GameDiff(VersionDiff::Diff {
                            ..
                        })
                        | LauncherState::GameDiff(VersionDiff::NotInstalled {
                            ..
                        }) if perform_on_download_needed => {
                            sender.input(AppMsg::PerformAction);
                        }

                        _ => ()
                    }
                }
            }

            #[allow(unused_must_use)]
            AppMsg::SetGameDiff(diff) => unsafe {
                // I honestly don't care anymore.
                #[allow(static_mut_refs)]
                PREFERENCES_WINDOW
                    .as_ref()
                    .unwrap_unchecked()
                    .sender()
                    .send(PreferencesAppMsg::SetGameDiff(diff));
            },

            AppMsg::SetLauncherState(state) => {
                self.state = state;
            }

            AppMsg::SetLoadingStatus(status) => {
                self.loading = status;
            }

            AppMsg::SetLauncherStyle(style) => {
                self.style = style;
            }

            AppMsg::SetVideoBackground(use_video) => self.use_video_background = use_video,

            AppMsg::SetBackgroundIndex(background_index) => {
                self.background_index = background_index
            }

            AppMsg::SetDownloading(state) => {
                self.downloading = state;
            }

            AppMsg::DisableButtons(state) => {
                self.disabled_buttons = state;
            }

            AppMsg::SetKillGameButton(state) => {
                self.kill_game_button = state;
            }

            AppMsg::DisableKillGameButton(state) => {
                self.disabled_kill_game_button = state;
            }

            AppMsg::OpenPreferences => unsafe {
                // I honestly don't care anymore.
                #[allow(static_mut_refs)]
                PREFERENCES_WINDOW
                    .as_ref()
                    .unwrap_unchecked()
                    .widget()
                    .present();
            },

            AppMsg::RepairGame => {
                repair_game::repair_game(sender, self.progress_bar.sender().to_owned())
            }

            AppMsg::RemakePrefix => {
                let config = Config::get().unwrap();
                let prefix = config.game.wine.prefix.clone();

                if prefix.exists()
                    && let Err(err) = std::fs::remove_dir_all(&prefix)
                {
                    tracing::error!("Failed to remove wine prefix: {err}");

                    sender.input(AppMsg::Toast {
                        title: i18n!("wine-prefix-update-failed"),
                        description: Some(err.to_string())
                    });

                    return;
                }

                sender.input(AppMsg::UpdateLauncherState {
                    perform_on_download_needed: false,
                    show_status_page: true
                });
            }

            AppMsg::ImportGame => {
                relm4::spawn(clone!(
                    #[strong]
                    sender,
                    async move {
                        if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                            sender.input(AppMsg::ImportGameFromPath(folder.path().to_path_buf()));
                        }
                    }
                ));
            }

            AppMsg::ImportGameFromPath(path) => {
                std::thread::spawn(clone!(
                    #[strong]
                    sender,
                    move || import_game::import_game(sender, path)
                ));
            }

            #[allow(unused_must_use)]
            AppMsg::PredownloadUpdate => {
                if let Some(LauncherState::GameDiff(VersionDiff::Predownload {
                    ..
                })) = self.state.clone()
                {
                    let Some(LauncherState::GameDiff(mut game)) = self.state.clone()
                    else {
                        unreachable!()
                    };
                    let tmp = Config::get()
                        .unwrap()
                        .launcher
                        .temp
                        .unwrap_or_else(std::env::temp_dir);
                    game = game.with_temp_folder(tmp.clone());

                    self.downloading = true;

                    let progress_bar_input = self.progress_bar.sender().clone();

                    progress_bar_input
                        .send(ProgressBarMsg::UpdateCaption(Some(i18n!("downloading"))));

                    std::thread::spawn(move || {
                        let result = game.download_to(
                            &tmp,
                            clone!(
                                #[strong]
                                progress_bar_input,
                                move |curr, total| {
                                    progress_bar_input
                                        .send(ProgressBarMsg::UpdateProgress(curr, total));
                                }
                            )
                        );

                        if let Err(err) = result {
                            sender.input(AppMsg::Toast {
                                title: i18n!("downloading-failed"),
                                description: Some(err.to_string())
                            });

                            tracing::error!("Failed to predownload update: {err}");
                        }

                        sender.input(AppMsg::SetDownloading(false));
                        sender.input(AppMsg::UpdateLauncherState {
                            perform_on_download_needed: false,
                            show_status_page: true
                        });
                    });
                }
            }

            AppMsg::PerformAction => unsafe {
                match self.state.as_ref().unwrap_unchecked() {
                    LauncherState::GameDiff(VersionDiff::Predownload {
                        ..
                    })
                    | LauncherState::GameDiff(VersionDiff::Latest {
                        ..
                    })
                    | LauncherState::Launch => launch::launch(sender),

                    LauncherState::FolderMigrationRequired {
                        from,
                        to,
                        cleanup_folder
                    } => migrate_folder::migrate_folder(
                        sender,
                        from.to_owned(),
                        to.to_owned(),
                        cleanup_folder.to_owned()
                    ),

                    LauncherState::WineNotInstalled => {
                        download_wine::download_wine(sender, self.progress_bar.sender().to_owned())
                    }
                    LauncherState::PrefixNotExists => create_prefix::create_prefix(sender),

                    LauncherState::DxvkNotInstalled => {
                        install_dxvk::install_dxvk(sender, self.progress_bar.sender().to_owned())
                    }

                    LauncherState::Dx12NotInstalled => {
                        install_dx12::install_dx12(sender, self.progress_bar.sender().to_owned())
                    }

                    LauncherState::GameDiff(VersionDiff::Diff {
                        ..
                    })
                    | LauncherState::GameDiff(VersionDiff::NotInstalled {
                        ..
                    }) => {
                        let LauncherState::GameDiff(diff) = self.state.as_ref().unwrap()
                        else {
                            unreachable!()
                        };
                        download_diff::download_diff(
                            sender,
                            self.progress_bar.sender().to_owned(),
                            diff.to_owned()
                        )
                    }

                    LauncherState::GameDiff(VersionDiff::Outdated {
                        ..
                    }) => ()
                }
            },

            AppMsg::HideWindow => unsafe {
                // I honestly don't care anymore.
                #[allow(static_mut_refs)]
                MAIN_WINDOW.as_ref().unwrap_unchecked().set_visible(false);
            },

            AppMsg::ShowWindow => unsafe {
                // I honestly don't care anymore.
                #[allow(static_mut_refs)]
                MAIN_WINDOW.as_ref().unwrap_unchecked().present();
            },

            AppMsg::SuggestTimeoutFix => self.suggest_timeout_fix(),

            AppMsg::Toast {
                title,
                description
            } => self.toast(title, description)
        }
    }
}

impl App {
    pub fn suggest_timeout_fix(&self) {
        #[allow(static_mut_refs)]
        let Some(window) = (unsafe { MAIN_WINDOW.as_ref() })
        else {
            return;
        };

        let dialog = adw::MessageDialog::new(
            Some(window),
            Some(&i18n!("timeout-fix-detected")),
            Some(&i18n!("timeout-fix-detected-description"))
        );

        dialog.add_response("ignore", &i18n!("close"));
        dialog.add_response("enable", &i18n!("enable"));

        dialog.set_response_appearance("enable", adw::ResponseAppearance::Suggested);

        dialog.connect_response(Some("enable"), |_, _| {
            if let Ok(mut config) = Config::get() {
                config.game.wine.timeout_fix = true;

                Config::update(config);
            }

            #[allow(static_mut_refs)]
            unsafe {
                if let Some(prefs) = PREFERENCES_WINDOW.as_ref() {
                    prefs.emit(PreferencesAppMsg::SetTimeoutFix(true));
                }
            }
        });

        dialog.present();
    }

    pub fn toast<T: AsRef<str>>(&mut self, title: T, description: Option<T>) {
        let toast = adw::Toast::new(title.as_ref());

        toast.set_timeout(4);

        #[allow(static_mut_refs)]
        if let Some(description) = description {
            toast.set_button_label(Some(&i18n!("details")));

            let dialog = adw::MessageDialog::new(
                Some(unsafe { MAIN_WINDOW.as_ref().unwrap_unchecked() }),
                Some(title.as_ref()),
                Some(description.as_ref())
            );

            dialog.add_response("close", &i18n!("close"));
            dialog.add_response("save", &i18n!("save"));

            dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);

            dialog.connect_response(Some("save"), |_, _| {
                if let Err(err) = open::that(crate::DEBUG_FILE.as_os_str()) {
                    tracing::error!("Failed to open debug file: {err}");
                }
            });

            toast.connect_button_clicked(move |_| {
                dialog.present();
            });
        }

        self.toast_overlay.add_toast(toast);
    }
}
