//! # Aradhana desktop app
//!
//! A thin shell around `sw-core` and `sw-db`:
//!
//! - [`state`] holds the engine and the library database.
//! - [`commands`] are the functions the web UI calls over Tauri IPC.
//! - [`windows`] opens projector (output) and stage display windows on the
//!   right monitors.
//! - [`schedule_file`], [`autosave`] and [`recent`] handle `.sws` files:
//!   unsaved changes, crash recovery and "Open Recent".
//! - [`menu`] builds the native menu bar.
//! - [`bibles`] imports Bibles in the background, including the bundled ones;
//!   [`bible_catalog`] offers more from eBible.org.
//! - [`import_sources`] finds libraries from other worship software to import.
//! - [`distribution`] tells a Microsoft Store copy (updated by the Store)
//!   from one that updates itself.
//! - [`media`] copies images and videos into the media library;
//!   [`schedule_archive`] carries themes and media inside saved schedules.
//!
//! The UI never changes state directly. It sends an engine
//! [`Command`](sw_core::Command), and every window learns what changed from
//! the [`EngineEvent`](sw_core::EngineEvent)s broadcast on
//! [`commands::engine::ENGINE_EVENT`].

mod assistant;
mod autosave;
mod backups;
mod bible_catalog;
mod bibles;
mod commands;
mod distribution;
mod error;
mod files;
mod host_calls;
mod import_sources;
mod launch;
mod link;
mod listen;
mod media;
mod menu;
mod ndi;
mod office;
mod packs;
mod plain_http;
mod recent;
mod remote;
mod schedule_archive;
mod schedule_file;
mod settings;
mod state;
mod troubleshooting;
mod web;
mod windows;

use tauri::Manager;

use crate::state::AppState;

/// Says why Aradhana cannot start (the library could not be opened)
/// in a message box, and quits. Without this, the app would close at once
/// with the reason only in the log.
#[cfg(desktop)]
fn cannot_start(app: &tauri::AppHandle, error: &(dyn std::error::Error + 'static)) -> ! {
    log::error!("cannot start: {error}");
    let newer = error
        .downcast_ref::<sw_db::DbError>()
        .is_some_and(|error| matches!(error, sw_db::DbError::NewerLibrary));
    let message = if newer {
        // A Store copy is updated from the Store (see `distribution`).
        let source = if distribution::installed_as_snap() {
            "the App Center (Snap Store)"
        } else if distribution::installed_from_store() {
            "the Microsoft Store"
        } else {
            "github.com/sammykaruppiah/aradhana/releases"
        };
        format!(
            "Your songs, Bibles and settings were last used by a newer version of \
             Aradhana, so this older version cannot open them.\n\n\
             Install the newest version from {source} and everything will be there, \
             as you left it. Nothing has been changed."
        )
    } else {
        // Where `logging()` writes (the system's log folder, not the data one).
        let logs = app
            .path()
            .app_log_dir()
            .map(|folder| folder.display().to_string())
            .unwrap_or_else(|_| "Aradhana's log folder".into());
        format!(
            "Aradhana could not open its library of songs, Bibles and settings:\n\n\
             {error}\n\nThe log has the details: {logs}"
        )
    };
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Aradhana cannot start")
        .set_description(message)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
    std::process::exit(1);
}

#[cfg(mobile)]
fn cannot_start(_app: &tauri::AppHandle, error: &(dyn std::error::Error + 'static)) -> ! {
    panic!("cannot start: {error}");
}

/// Builds and runs the application. Returns when the last window closes.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // Cameras (Media › Cameras) are opened by Aradhana's own
        // windows, which only ever show its own pages: allow them without
        // a browser prompt, which would appear on the projector. macOS
        // still asks the user once (see Info.plist).
        .on_permission_request(|_, kind| match kind {
            tauri::webview::PermissionKind::Camera => tauri::webview::PermissionResponse::Allow,
            _ => tauri::webview::PermissionResponse::Default,
        });

    // First, so a second copy hands over its file and quits before doing
    // anything else.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        match launch::file_in_args(&args) {
            Some(path) => launch::open_file(app, path),
            None => launch::show_main_window(app),
        }
    }));

    let app = builder
        .plugin(logging())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init());
    // A Microsoft Store or Snap copy is updated by its store, never by itself.
    let app = if distribution::installed_from_store() {
        app
    } else {
        app.plugin(tauri_plugin_updater::Builder::new().build())
    };
    let app = app
        .manage(launch::PendingOpen::default())
        .manage(remote::RemoteState::default())
        .manage(ndi::NdiState::default())
        .manage(listen::ListenState::default())
        .manage(assistant::AssistantState::default())
        .manage(link::LinkState::default())
        .setup(|app| {
            let default_panic = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                log::error!("unhandled panic: {info}");
                default_panic(info);
            }));

            log::info!("Aradhana {} starting", app.package_info().version);
            let state = match AppState::load(app.handle()) {
                Ok(state) => state,
                Err(error) => cannot_start(app.handle(), &*error),
            };
            let recent = state.recent().list();
            app.manage(state);
            app.manage(windows::OutputPlacements::default());
            // First: a computer that joined another runs that one's service.
            link::start_if_joined(app.handle());

            menu::install(app.handle())?;
            menu::update_recent(app.handle(), &recent)?;
            bibles::install_bundled(app.handle());
            backups::start_daily(app.handle());

            // Give the engine the theme library, the logo and the files' own fits.
            let state = app.state::<AppState>();
            commands::themes::sync_themes(app.handle(), &state)?;
            commands::themes::sync_logo(app.handle(), &state)?;
            commands::media::sync_file_fits(app.handle(), &state)?;
            commands::themes::sync_settings(app.handle(), &state)?;

            remote::start_if_enabled(app.handle());
            ndi::start_if_enabled(app.handle());

            // Windows and Linux: started by double-clicking a schedule file.
            let args: Vec<String> = std::env::args().collect();
            if let Some(path) = launch::file_in_args(&args) {
                launch::open_file(app.handle(), path);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::engine::engine_dispatch,
            commands::engine::engine_snapshot,
            backups::backups_list,
            backups::backup_now,
            backups::backup_save_copy,
            backups::backup_restore,
            backups::backups_open_folder,
            backups::backups_startup_notice,
            troubleshooting::troubleshooting_save,
            commands::songs::songs_search,
            commands::songs::song_get,
            commands::songs::song_save,
            commands::songs::song_delete,
            commands::songs::song_restore,
            commands::songs::song_presentation,
            commands::songs::song_transliterate,
            commands::songs::song_tidy_pasted,
            commands::songs::chords_transpose,
            commands::songs::chords_part,
            commands::songs::song_show_in_preview,
            commands::schedule::schedule_add_song,
            commands::schedule::schedule_add_text,
            commands::schedule::schedule_add_camera,
            commands::schedule::schedule_missing_songs,
            commands::schedule::schedule_add_missing_songs,
            commands::schedule::schedule_file_status,
            commands::schedule::schedule_item_thumbnail,
            commands::schedule::schedule_new,
            commands::schedule::schedule_open,
            commands::schedule::schedule_save,
            commands::schedule::schedule_recent,
            commands::schedule::autosave_leftover,
            commands::schedule::autosave_restore,
            commands::schedule::autosave_discard,
            commands::scripture::bibles_list,
            bible_catalog::bible_catalog,
            bible_catalog::bible_catalog_install,
            commands::scripture::bible_import,
            commands::scripture::bible_rename,
            commands::scripture::bible_delete,
            commands::scripture::bible_outline,
            commands::scripture::bible_chapter,
            commands::scripture::bible_search,
            commands::scripture::scripture_parse,
            commands::scripture::scripture_text,
            commands::scripture::scripture_show_in_preview,
            commands::scripture::schedule_add_scripture,
            commands::scripture::schedule_add_sermon,
            commands::themes::theme_save,
            commands::themes::theme_delete,
            commands::themes::theme_set_defaults,
            commands::themes::fonts_list,
            commands::themes::logo_set,
            commands::media::media_folders,
            commands::media::media_list,
            commands::media::media_import,
            commands::media::media_update_details,
            commands::media::media_save_thumbnail,
            commands::media::media_rename,
            commands::media::media_set_scaling,
            commands::media::media_delete,
            commands::media::media_show_in_preview,
            commands::media::schedule_add_media,
            commands::import::import_scan,
            commands::import::import_first_launch,
            commands::import::import_preview,
            commands::import::import_commit,
            commands::import::import_locate_media,
            commands::schedule::schedule_add_countdown,
            commands::schedule::schedule_add_playlist,
            commands::presentations::presentations_list,
            commands::presentations::presentation_can_convert,
            commands::presentations::presentation_prepare,
            commands::presentations::presentation_create,
            commands::presentations::presentation_add_page,
            commands::presentations::presentation_finish,
            commands::presentations::presentation_delete,
            commands::presentations::presentation_get,
            commands::presentations::presentation_save,
            commands::presentations::deck_presentation,
            commands::presentations::deck_picture_slides,
            commands::presentations::deck_for_editing,
            commands::presentations::schedule_add_slideshow,
            commands::presentations::schedule_append_media,
            commands::presentations::schedule_append_presentation,
            commands::presentations::presentation_show_in_preview,
            commands::presentations::schedule_add_presentation,
            commands::settings::settings_get,
            commands::settings::settings_save,
            commands::settings::transitions_save,
            commands::settings::lower_thirds_get,
            commands::settings::lower_thirds_save,
            commands::packs::pack_export,
            commands::packs::pack_import,
            commands::settings::stream_save,
            commands::settings::usage_report,
            commands::settings::usage_export_csv,
            commands::text::text_show_in_preview,
            commands::outputs::monitors_list,
            commands::outputs::output_open,
            commands::outputs::output_close,
            commands::outputs::outputs_open,
            launch::launch_ready,
            menu::open_logs_folder,
            menu::open_project_page,
            menu::menu_set_labels,
            remote::remote_status,
            remote::remote_set_enabled,
            remote::stream_link_set_enabled,
            remote::stream_link_renew,
            remote::remote_pairing_start,
            remote::remote_pairing_cancel,
            remote::remote_answer,
            remote::remote_set_role,
            remote::remote_remove,
            ndi::ndi_status,
            ndi::ndi_set,
            ndi::ndi_frame_ready,
            link::link_status,
            link::link_call,
            link::link_discover,
            link::link_join,
            link::link_leave,
            link::link_take_over,
            assistant::assistant_status,
            assistant::assistant_configure,
            assistant::assistant_set_key,
            assistant::assistant_forget_key,
            assistant::assistant_find_songs,
            assistant::assistant_find_verses,
            assistant::assistant_tidy_lyrics,
            assistant::assistant_translate,
            assistant::assistant_sermon_slides,
            listen::listen_status,
            listen::listen_devices,
            listen::listen_configure,
            listen::listen_start,
            listen::listen_stop,
            distribution::updates_from_store,
            listen::listen_download,
        ])
        .on_window_event(windows::on_window_event)
        .build(tauri::generate_context!())
        .expect("Aradhana failed to start");

    app.run(|_app, _event| {
        // macOS: a schedule or theme pack was double-clicked or dropped on
        // the icon.
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = _event {
            for url in urls {
                if let Ok(path) = url.to_file_path() {
                    launch::open_file(_app, path);
                }
            }
        }
    });
}

/// Logs to the terminal and to a file in the system's log folder, so a
/// problem in Sunday's service can be looked at afterwards (Help › Open
/// Logs Folder). Keeps the last few files of up to 5 MB each.
fn logging() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    use tauri_plugin_log::{RotationStrategy, Target, TargetKind};
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets([
            Target::new(TargetKind::Stdout),
            Target::new(TargetKind::LogDir {
                file_name: Some("aradhana".into()),
            }),
        ])
        .level(log::LevelFilter::Info)
        .max_file_size(5_000_000)
        .rotation_strategy(RotationStrategy::KeepSome(5))
        .build()
}
