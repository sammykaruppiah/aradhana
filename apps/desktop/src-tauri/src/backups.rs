//! Backups of the library (Aradhana).
//!
//! Copies live in `<app data>/backups/`:
//! - `daily-<date>.sqlite`: one a day, made in the background a few
//!   minutes after start-up; the last [`KEEP_DAILY`] are kept.
//! - `before-upgrade-<time>.sqlite`: made before a new version upgrades the
//!   library; the last [`KEEP_UPGRADE`] are kept.
//! - `manual-<time>.sqlite`: "Back up now"; the last [`KEEP_MANUAL`].
//! - `before-restore-<time>.sqlite`: the library as it was before a restore.
//!
//! At start-up, before the library is opened, [`prepare`] applies a restore
//! the operator asked for (it is staged as `restore-pending.sqlite` and
//! applied on the next start, when nothing has the library open), and checks
//! that the library is sound. A damaged library is moved aside, never
//! deleted, and the newest sound backup is put in its place.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sw_db::backup::{self, Health};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use ts_rs::TS;

use crate::error::AppResult;
use crate::state::AppState;

const FOLDER: &str = "backups";
const PENDING: &str = "restore-pending.sqlite";
const KEEP_DAILY: usize = 7;
const KEEP_UPGRADE: usize = 3;
const KEEP_MANUAL: usize = 10;
const KEEP_BEFORE_RESTORE: usize = 3;
/// How long after start-up the daily backup is made, so it never slows
/// the start, and how often it looks again while the app stays open.
const DAILY_DELAY: Duration = Duration::from_secs(3 * 60);
const DAILY_EVERY: Duration = Duration::from_secs(60 * 60);

/// What happened to the library at start-up, for the UI to tell the
/// operator once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "desktop.ts")]
pub enum StartupNotice {
    /// The library was damaged; it was moved aside and a backup put back.
    Recovered {
        /// The backup's file name.
        backup: String,
        /// Where the damaged library was kept.
        kept: String,
    },
    /// A restore the operator asked for was applied.
    Restored {
        /// The backup that was restored.
        backup: String,
    },
    /// A staged restore could not be used, and the library was left as it was.
    RestoreFailed {
        /// Why, for the log and the message.
        reason: String,
    },
}

/// One backup file, for Settings › Backups.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "desktop.ts")]
pub struct BackupInfo {
    /// The file name, e.g. `daily-2026-12-13.sqlite`.
    pub name: String,
    /// `daily`, `beforeUpgrade`, `manual` or `beforeRestore`.
    pub kind: String,
    /// Size in bytes.
    #[ts(type = "number")]
    pub bytes: u64,
    /// When it was made, in milliseconds since 1970.
    #[ts(type = "number")]
    pub made: u64,
}

/// The backups folder inside the app data folder.
pub fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join(FOLDER)
}

/// Runs before the library is opened: applies a staged restore, recovers a
/// damaged library from a backup, and keeps a copy before an upgrade.
/// Returns what the operator should be told. Errors here are logged and
/// never stop the start: the library is then opened as it is.
pub fn prepare(data_dir: &Path, library: &Path) -> Option<StartupNotice> {
    let backups = folder(data_dir);
    if let Err(error) = std::fs::create_dir_all(&backups) {
        log::warn!("backups: cannot create {}: {error}", backups.display());
    }
    let mut notice = apply_pending(&backups, library);

    match backup::check_file(library) {
        Health::Sound | Health::Missing => {}
        Health::Damaged(reason) => {
            log::error!("backups: the library is damaged: {reason}");
            match recover(data_dir, &backups, library) {
                Ok(Some(recovered)) => notice = Some(recovered),
                // No sound backup: leave the file where it is, so opening it
                // fails with the reason and nothing is lost.
                Ok(None) => log::error!("backups: no sound backup to recover from"),
                Err(error) => log::error!("backups: recovery failed: {error}"),
            }
        }
    }

    match sw_db::Database::needs_upgrade(library) {
        Ok(true) => {
            let name = format!("before-upgrade-{}.sqlite", stamp());
            match backup::copy_file(library, &backups.join(&name)) {
                Ok(()) => log::info!("backups: kept {name} before upgrading"),
                Err(error) => log::warn!("backups: no copy before upgrading: {error}"),
            }
            rotate(&backups, "before-upgrade-", KEEP_UPGRADE);
        }
        Ok(false) => {}
        Err(error) => log::warn!("backups: cannot tell whether an upgrade is due: {error}"),
    }
    notice
}

/// Applies `restore-pending.sqlite`, if there is one.
fn apply_pending(backups: &Path, library: &Path) -> Option<StartupNotice> {
    let pending = backups.join(PENDING);
    if !pending.exists() {
        return None;
    }
    let source =
        std::fs::read_to_string(pending_name_file(backups)).unwrap_or_else(|_| PENDING.to_string());
    let _ = std::fs::remove_file(pending_name_file(backups));
    if let Health::Damaged(reason) = backup::check_file(&pending) {
        let _ = std::fs::remove_file(&pending);
        log::error!("backups: the staged restore is damaged: {reason}");
        return Some(StartupNotice::RestoreFailed { reason });
    }
    // Keep the library as it is now, then put the backup in its place.
    if library.exists() {
        let name = format!("before-restore-{}.sqlite", stamp());
        if let Err(error) = backup::copy_file(library, &backups.join(&name)) {
            // Can't be copied (damaged?): keep the files themselves.
            log::warn!("backups: copying the library before restoring failed: {error}");
            if let Err(error) = move_library(library, &backups.join(&name)) {
                let _ = std::fs::remove_file(&pending);
                let reason = format!("the current library could not be kept: {error}");
                log::error!("backups: {reason}");
                return Some(StartupNotice::RestoreFailed { reason });
            }
        }
        rotate(backups, "before-restore-", KEEP_BEFORE_RESTORE);
    }
    let result = remove_library(library).and_then(|()| std::fs::rename(&pending, library));
    match result {
        Ok(()) => {
            log::info!("backups: restored {source}");
            Some(StartupNotice::Restored { backup: source })
        }
        Err(error) => {
            let reason = format!("the backup could not be put in place: {error}");
            log::error!("backups: {reason}");
            Some(StartupNotice::RestoreFailed { reason })
        }
    }
}

/// Moves a damaged library aside and copies the newest sound backup into
/// its place. `None` when there is no sound backup (nothing is moved).
fn recover(
    data_dir: &Path,
    backups: &Path,
    library: &Path,
) -> std::io::Result<Option<StartupNotice>> {
    let Some(good) = list_files(backups)
        .into_iter()
        .rev()
        .map(|info| backups.join(info.name))
        .find(|path| backup::check_file(path) == Health::Sound)
    else {
        return Ok(None);
    };
    let file_name = library
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "library.sqlite".into());
    let kept = data_dir.join(format!("{file_name}.damaged-{}", stamp()));
    move_library(library, &kept)?;
    std::fs::copy(&good, library)?;
    let backup = good
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    log::warn!(
        "backups: recovered from {backup}; the damaged library is kept as {}",
        kept.display()
    );
    Ok(Some(StartupNotice::Recovered {
        backup,
        kept: kept.display().to_string(),
    }))
}

/// Moves the library and its `-wal`/`-shm` files to `to` (and `to-wal`, …).
fn move_library(library: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::rename(library, to)?;
    for suffix in ["-wal", "-shm"] {
        let side = with_suffix(library, suffix);
        if side.exists() {
            std::fs::rename(&side, with_suffix(to, suffix))?;
        }
    }
    Ok(())
}

/// Removes the library and its `-wal`/`-shm` files (already copied).
fn remove_library(library: &Path) -> std::io::Result<()> {
    for path in [
        library.to_path_buf(),
        with_suffix(library, "-wal"),
        with_suffix(library, "-shm"),
    ] {
        match std::fs::remove_file(&path) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Remembers which backup a staged restore came from, for the notice.
fn pending_name_file(backups: &Path) -> PathBuf {
    backups.join("restore-pending.name")
}

/// Makes today's backup if there isn't one yet. Returns its name when one
/// was made.
pub fn daily(backups: &Path, library: &Path) -> Result<Option<String>, sw_db::DbError> {
    if !library.exists() {
        return Ok(None);
    }
    let name = format!("daily-{}.sqlite", chrono::Local::now().format("%Y-%m-%d"));
    let path = backups.join(&name);
    if path.exists() {
        return Ok(None);
    }
    std::fs::create_dir_all(backups)?;
    backup::copy_file(library, &path)?;
    rotate(backups, "daily-", KEEP_DAILY);
    Ok(Some(name))
}

/// Starts the background thread that makes the daily backup.
pub fn start_daily(app: &AppHandle) {
    let state = app.state::<AppState>();
    let library = state.database_path.clone();
    let Some(data_dir) = library.parent().map(Path::to_path_buf) else {
        return;
    };
    let backups = folder(&data_dir);
    let spawned = std::thread::Builder::new()
        .name("daily-backup".into())
        .spawn(move || {
            std::thread::sleep(DAILY_DELAY);
            loop {
                match daily(&backups, &library) {
                    Ok(Some(name)) => log::info!("backups: made {name}"),
                    Ok(None) => {}
                    Err(error) => log::warn!("backups: the daily backup failed: {error}"),
                }
                std::thread::sleep(DAILY_EVERY);
            }
        });
    if let Err(error) = spawned {
        log::warn!("backups: cannot start the daily backup: {error}");
    }
}

/// Deletes the oldest files starting with `prefix`, keeping `keep`.
fn rotate(backups: &Path, prefix: &str, keep: usize) {
    let mut names: Vec<String> = list_files(backups)
        .into_iter()
        .map(|info| info.name)
        .filter(|name| name.starts_with(prefix))
        .collect();
    // The names end in a date and time, so they sort oldest first.
    names.sort();
    let extra = names.len().saturating_sub(keep);
    for name in &names[..extra] {
        if let Err(error) = std::fs::remove_file(backups.join(name)) {
            log::warn!("backups: cannot remove {name}: {error}");
        }
    }
}

/// The backups in the folder, oldest first.
fn list_files(backups: &Path) -> Vec<BackupInfo> {
    let Ok(entries) = std::fs::read_dir(backups) else {
        return Vec::new();
    };
    let mut list: Vec<BackupInfo> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = kind_of(&name)?;
            let meta = entry.metadata().ok()?;
            let made = meta
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |since| since.as_millis() as u64);
            Some(BackupInfo {
                name,
                kind: kind.into(),
                bytes: meta.len(),
                made,
            })
        })
        .collect();
    list.sort_by(|a, b| a.made.cmp(&b.made).then_with(|| a.name.cmp(&b.name)));
    list
}

fn kind_of(name: &str) -> Option<&'static str> {
    if !name.ends_with(".sqlite") {
        return None;
    }
    [
        ("daily-", "daily"),
        ("before-upgrade-", "beforeUpgrade"),
        ("manual-", "manual"),
        ("before-restore-", "beforeRestore"),
    ]
    .into_iter()
    .find(|(prefix, _)| name.starts_with(prefix))
    .map(|(_, kind)| kind)
}

/// `2026-12-13-193005`: sorts in time order, and is safe in a file name.
fn stamp() -> String {
    let now = chrono::Local::now();
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.subsec_millis());
    format!("{}{millis:03}", now.format("%Y-%m-%d-%H%M%S"))
}

/// Checks a backup file and stages it to replace the library at the next
/// start.
fn stage(backups: &Path, source: &Path) -> AppResult<()> {
    if backup::is_newer(source).unwrap_or(false) {
        return Err(crate::error::AppError::Io(std::io::Error::other(
            "that backup was made by a newer version of Aradhana; install it first",
        )));
    }
    let problem = match backup::check_file(source) {
        Health::Sound => None,
        Health::Missing => Some("the file was not found".to_string()),
        Health::Damaged(reason) => Some(reason),
    };
    if let Some(reason) = problem {
        return Err(crate::error::AppError::Io(std::io::Error::other(format!(
            "that file is not a usable Aradhana library ({reason})"
        ))));
    }
    std::fs::create_dir_all(backups)?;
    // A fresh copy, so the original file is never moved or changed.
    backup::copy_file(source, &backups.join(PENDING))?;
    let name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    std::fs::write(pending_name_file(backups), name)?;
    Ok(())
}

fn backups_of(state: &AppState) -> PathBuf {
    state
        .database_path
        .parent()
        .map(folder)
        .unwrap_or_else(|| PathBuf::from(FOLDER))
}

/// The backups, newest first.
#[tauri::command]
pub fn backups_list(state: State<'_, AppState>) -> Vec<BackupInfo> {
    let mut list = list_files(&backups_of(&state));
    list.reverse();
    list
}

/// Makes a backup now.
#[tauri::command]
pub fn backup_now(state: State<'_, AppState>) -> AppResult<BackupInfo> {
    let backups = backups_of(&state);
    std::fs::create_dir_all(&backups)?;
    let name = format!("manual-{}.sqlite", stamp());
    backup::copy_file(&state.database_path, &backups.join(&name))?;
    rotate(&backups, "manual-", KEEP_MANUAL);
    log::info!("backups: made {name}");
    list_files(&backups)
        .into_iter()
        .find(|info| info.name == name)
        .ok_or_else(|| std::io::Error::other("the backup was not written").into())
}

/// Saves a copy of the library where the operator chose (a USB stick, …).
#[tauri::command]
pub fn backup_save_copy(state: State<'_, AppState>, path: String) -> AppResult<()> {
    backup::copy_file(&state.database_path, Path::new(&path))?;
    log::info!("backups: saved a copy to a chosen place");
    Ok(())
}

/// Stages a backup to replace the library when Aradhana next starts:
/// either one of the list (`name`) or a file the operator chose (`path`).
/// The UI then restarts the app.
#[tauri::command]
pub fn backup_restore(
    state: State<'_, AppState>,
    name: Option<String>,
    path: Option<String>,
) -> AppResult<()> {
    let backups = backups_of(&state);
    let source = match (name, path) {
        (Some(name), _) => {
            // Only a plain name from the list, never a path.
            if kind_of(&name).is_none() || name.contains(['/', '\\']) || name.contains("..") {
                return Err(std::io::Error::other("not one of the backups").into());
            }
            backups.join(name)
        }
        (None, Some(path)) => PathBuf::from(path),
        (None, None) => return Err(std::io::Error::other("no backup chosen").into()),
    };
    stage(&backups, &source)?;
    log::info!("backups: a restore is staged for the next start");
    Ok(())
}

/// Opens the backups folder in the file manager.
#[tauri::command]
pub fn backups_open_folder(app: AppHandle, state: State<'_, AppState>) -> AppResult<()> {
    let backups = backups_of(&state);
    std::fs::create_dir_all(&backups)?;
    app.opener()
        .open_path(backups.display().to_string(), None::<&str>)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(())
}

/// What happened to the library at start-up, once.
#[tauri::command]
pub fn backups_startup_notice(state: State<'_, AppState>) -> Option<StartupNotice> {
    state
        .startup_notice
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_core::Song;
    use sw_db::Database;

    fn library_with(path: &Path, titles: &[&str]) {
        let db = Database::open(path).unwrap();
        for title in titles {
            db.songs().save(&Song::new(*title)).unwrap();
        }
    }

    fn titles(path: &Path) -> Vec<String> {
        let db = Database::open(path).unwrap();
        let mut titles: Vec<String> = db
            .songs()
            .list()
            .unwrap()
            .into_iter()
            .map(|song| song.title)
            .collect();
        titles.sort();
        titles
    }

    fn spoil(path: &Path) {
        // Everything into the main file, then a damaged page in the middle.
        {
            let conn = rusqlite::Connection::open(path).unwrap();
            conn.pragma_update(None, "journal_mode", "DELETE").unwrap();
        }
        let mut bytes = std::fs::read(path).unwrap();
        for byte in &mut bytes[4096..8192] {
            *byte = 0xA5;
        }
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn a_sound_library_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        assert_eq!(prepare(dir.path(), &library), None);
        library_with(&library, &["Amazing Grace"]);
        assert_eq!(prepare(dir.path(), &library), None);
        assert_eq!(titles(&library), ["Amazing Grace"]);
        assert!(list_files(&folder(dir.path())).is_empty());
    }

    #[test]
    fn makes_one_daily_backup_a_day_and_keeps_a_week() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        let backups = folder(dir.path());
        library_with(&library, &["Amazing Grace"]);
        assert!(daily(&backups, &library).unwrap().is_some());
        assert!(daily(&backups, &library).unwrap().is_none());
        for day in 1..=9 {
            std::fs::write(backups.join(format!("daily-2020-01-0{day}.sqlite")), b"x").unwrap();
        }
        rotate(&backups, "daily-", KEEP_DAILY);
        let names: Vec<String> = list_files(&backups).into_iter().map(|i| i.name).collect();
        assert_eq!(names.len(), KEEP_DAILY);
        assert!(!names.contains(&"daily-2020-01-01.sqlite".to_string()));
        assert!(
            names
                .iter()
                .any(|name| name
                    .starts_with(&format!("daily-{}", chrono::Local::now().format("%Y"))))
        );
    }

    #[test]
    fn a_damaged_library_is_kept_and_replaced_by_the_newest_backup() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        let backups = folder(dir.path());
        library_with(&library, &["Amazing Grace", "How Great Thou Art"]);
        daily(&backups, &library).unwrap();
        spoil(&library);

        let notice = prepare(dir.path(), &library);
        let Some(StartupNotice::Recovered { backup, kept }) = notice else {
            panic!("expected a recovery, got {notice:?}");
        };
        assert!(backup.starts_with("daily-"));
        assert!(Path::new(&kept).exists(), "the damaged file is kept");
        assert_eq!(titles(&library), ["Amazing Grace", "How Great Thou Art"]);
    }

    #[test]
    fn a_damaged_library_without_backups_stays_where_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        library_with(&library, &["Amazing Grace"]);
        spoil(&library);
        let before = std::fs::read(&library).unwrap();
        assert_eq!(prepare(dir.path(), &library), None);
        assert_eq!(std::fs::read(&library).unwrap(), before);
    }

    #[test]
    fn a_staged_restore_is_applied_at_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        let backups = folder(dir.path());
        library_with(&library, &["Amazing Grace"]);
        let saved = dir.path().join("saved.sqlite");
        backup::copy_file(&library, &saved).unwrap();
        library_with(&library, &["How Great Thou Art"]);

        stage(&backups, &saved).unwrap();
        assert!(saved.exists(), "the chosen file is never moved");
        let notice = prepare(dir.path(), &library);
        assert_eq!(
            notice,
            Some(StartupNotice::Restored {
                backup: "saved.sqlite".into()
            })
        );
        assert_eq!(titles(&library), ["Amazing Grace"]);
        // The library as it was is kept.
        let kept: Vec<BackupInfo> = list_files(&backups)
            .into_iter()
            .filter(|info| info.kind == "beforeRestore")
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(
            titles(&backups.join(&kept[0].name)),
            ["Amazing Grace", "How Great Thou Art"]
        );
        assert!(!backups.join(PENDING).exists());
    }

    #[test]
    fn will_not_stage_a_file_that_is_not_a_library() {
        let dir = tempfile::tempdir().unwrap();
        let backups = folder(dir.path());
        let junk = dir.path().join("junk.sqlite");
        std::fs::write(&junk, b"not a database").unwrap();
        assert!(stage(&backups, &junk).is_err());
        assert!(stage(&backups, &dir.path().join("missing.sqlite")).is_err());

        let newer = dir.path().join("newer.sqlite");
        library_with(&newer, &[]);
        rusqlite::Connection::open(&newer)
            .unwrap()
            .pragma_update(None, "user_version", 999)
            .unwrap();
        assert!(stage(&backups, &newer).is_err());
        assert!(!backups.join(PENDING).exists());
    }

    #[test]
    fn keeps_a_copy_before_an_upgrade() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        library_with(&library, &["Amazing Grace"]);
        rusqlite::Connection::open(&library)
            .unwrap()
            .pragma_update(None, "user_version", 5)
            .unwrap();
        prepare(dir.path(), &library);
        let kinds: Vec<String> = list_files(&folder(dir.path()))
            .into_iter()
            .map(|info| info.kind)
            .collect();
        assert_eq!(kinds, ["beforeUpgrade"]);
    }

    #[test]
    fn names_from_the_list_must_be_plain() {
        assert_eq!(kind_of("daily-2026-12-13.sqlite"), Some("daily"));
        assert_eq!(kind_of("library.sqlite"), None);
        assert_eq!(kind_of("daily-x.txt"), None);
    }
}
