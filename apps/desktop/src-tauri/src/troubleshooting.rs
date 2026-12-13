//! Help › Save Troubleshooting Report… (Aradhana): one text file with what
//! someone helping a church needs to know (the version, the computer, the
//! screens, the size of the library, its backups and the end of the log),
//! saved where the operator chooses. Nothing is sent anywhere: the operator
//! decides whether to pass it on.
//!
//! Paths under the home folder are shortened to `~`, so the report doesn't
//! carry the computer's user name. Song words, settings (the church's name,
//! its CCLI number) and assistant keys are never included.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager, State};

use crate::error::AppResult;
use crate::state::AppState;

/// How much of the end of the log goes in.
const LOG_LINES: usize = 400;

/// Writes the report to `path`.
#[tauri::command]
pub fn troubleshooting_save(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> AppResult<()> {
    let report = build(&app, &state);
    std::fs::write(&path, report)?;
    log::info!("saved a troubleshooting report");
    Ok(())
}

fn build(app: &AppHandle, state: &AppState) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Aradhana troubleshooting report");
    let _ = writeln!(
        out,
        "Made: {}",
        chrono::Local::now().format("%Y-%m-%d %H:%M %z")
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "== This copy ==");
    let _ = writeln!(out, "Version: {}", app.package_info().version);
    let _ = writeln!(
        out,
        "Installed from the Microsoft Store: {}",
        yes_no(crate::distribution::installed_as_msix())
    );
    let _ = writeln!(
        out,
        "Installed as a Snap: {}",
        yes_no(crate::distribution::installed_as_snap())
    );
    let _ = writeln!(
        out,
        "System: {} {} ({})",
        std::env::consts::OS,
        system_version().unwrap_or_default(),
        std::env::consts::ARCH
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "== Screens ==");
    match crate::windows::list_monitors(app) {
        Ok(monitors) if !monitors.is_empty() => {
            for monitor in monitors {
                let _ = writeln!(
                    out,
                    "{}. {} – {}×{}{}",
                    monitor.index + 1,
                    monitor.name,
                    monitor.width,
                    monitor.height,
                    if monitor.is_primary { " (main)" } else { "" }
                );
            }
        }
        Ok(_) => {
            let _ = writeln!(out, "(none found)");
        }
        Err(error) => {
            let _ = writeln!(out, "(could not list them: {error})");
        }
    }
    let _ = writeln!(out);

    let _ = writeln!(out, "== Library ==");
    library(&mut out, state);
    let _ = writeln!(out);

    let _ = writeln!(out, "== Backups ==");
    backups(&mut out, state);
    let _ = writeln!(out);

    let home = app.path().home_dir().ok();
    let _ = writeln!(out, "== The end of the log ==");
    match newest_log(app) {
        Some(log) => {
            let _ = writeln!(out, "{}", redact(&tail(&log, LOG_LINES), home.as_deref()));
        }
        None => {
            let _ = writeln!(out, "(no log found)");
        }
    }
    redact(&out, home.as_deref())
}

fn library(out: &mut String, state: &AppState) {
    let database = state.database();
    match database.songs().list() {
        Ok(songs) => {
            let _ = writeln!(out, "Songs: {}", songs.len());
        }
        Err(error) => {
            let _ = writeln!(out, "Songs: (could not count: {error})");
        }
    }
    match database.bibles().list() {
        Ok(bibles) => {
            let _ = writeln!(out, "Bibles: {}", bibles.len());
            for bible in bibles {
                let _ = writeln!(
                    out,
                    "  {} ({}, {}, {} verses)",
                    bible.name, bible.abbreviation, bible.language, bible.verse_count
                );
            }
        }
        Err(error) => {
            let _ = writeln!(out, "Bibles: (could not list: {error})");
        }
    }
    match database.media().list() {
        Ok(media) => {
            let _ = writeln!(out, "Media files: {}", media.len());
        }
        Err(error) => {
            let _ = writeln!(out, "Media files: (could not count: {error})");
        }
    }
    drop(database);
    let size = std::fs::metadata(&state.database_path).map(|meta| meta.len());
    let _ = writeln!(
        out,
        "Library file: {}",
        size.map_or_else(|error| format!("(unknown: {error})"), megabytes)
    );
}

fn backups(out: &mut String, state: &AppState) {
    let Some(folder) = state.database_path.parent().map(crate::backups::folder) else {
        return;
    };
    let mut names: Vec<(String, u64)> = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    let size = entry.metadata().ok()?.len();
                    name.ends_with(".sqlite").then_some((name, size))
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    if names.is_empty() {
        let _ = writeln!(out, "(none yet)");
    }
    for (name, size) in names {
        let _ = writeln!(out, "{name} – {}", megabytes(size));
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_048_576.0)
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// The newest `aradhana*.log` in the log folder.
fn newest_log(app: &AppHandle) -> Option<PathBuf> {
    let folder = app.path().app_log_dir().ok()?;
    std::fs::read_dir(folder)
        .ok()?
        .filter_map(Result::ok)
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with("aradhana") && name.ends_with(".log")
        })
        .max_by_key(|entry| entry.metadata().and_then(|meta| meta.modified()).ok())
        .map(|entry| entry.path())
}

/// The last `lines` lines of a file.
fn tail(path: &Path, lines: usize) -> String {
    let Ok(bytes) = std::fs::read(path) else {
        return "(could not read the log)".into();
    };
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// Shortens the home folder to `~`, wherever it appears (with either kind
/// of slash on Windows), so the report carries no user name.
fn redact(text: &str, home: Option<&Path>) -> String {
    let Some(home) = home.map(|home| home.to_string_lossy().into_owned()) else {
        return text.to_owned();
    };
    let home = home.trim_end_matches(['/', '\\']);
    if home.len() < 2 {
        return text.to_owned();
    }
    let mut out = text.replace(home, "~");
    let flipped = home.replace('\\', "/");
    if flipped != home {
        out = out.replace(&flipped, "~");
    }
    out
}

/// "Ubuntu 24.04.1 LTS" and the like, where the system says.
fn system_version() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let release = std::fs::read_to_string("/etc/os-release").ok()?;
        release.lines().find_map(|line| {
            line.strip_prefix("PRETTY_NAME=")
                .map(|value| value.trim_matches('"').to_owned())
        })
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_folder_becomes_a_tilde() {
        let home = Path::new("/home/samuel");
        assert_eq!(
            redact(
                "opened /home/samuel/Songs/a.sws and /home/samuel/",
                Some(home)
            ),
            "opened ~/Songs/a.sws and ~/"
        );
        let windows = Path::new(r"C:\Users\Samuel");
        assert_eq!(
            redact(
                r"C:\Users\Samuel\AppData\x and C:/Users/Samuel/y",
                Some(windows)
            ),
            "~\\AppData\\x and ~/y"
        );
        assert_eq!(redact("nothing here", Some(Path::new("/"))), "nothing here");
        assert_eq!(redact("no home", None), "no home");
    }

    #[test]
    fn keeps_only_the_end_of_the_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("aradhana.log");
        let text: Vec<String> = (1..=10).map(|n| format!("line {n}")).collect();
        std::fs::write(&log, text.join("\n")).unwrap();
        assert_eq!(tail(&log, 3), "line 8\nline 9\nline 10");
        assert_eq!(tail(&log, 50).lines().count(), 10);
    }
}
