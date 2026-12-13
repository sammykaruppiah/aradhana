//! How this copy of Aradhana was installed, and so who updates it.
//!
//! Copies from GitHub (the NSIS installer, the macOS and Linux bundles)
//! update themselves through the updater plugin. A copy from the Microsoft
//! Store must not: the Store updates it, Store policy forbids apps that
//! update themselves from elsewhere, and running the NSIS installer from a
//! Store copy would put a second, separate Aradhana on the computer
//! (Store apps keep their settings in their own package folder).
//!
//! Detection also includes sideloaded MSIX packages. The repository has no
//! supported MSIX update path, so all packaged copies disable the app's
//! updater and show neutral guidance to update through their install source.
//!
//! A Snap (from the Snap Store, which Ubuntu's App Center shows) is the
//! same on Linux: snapd updates it, and the app must not update itself.

use std::ffi::OsStr;
use std::path::Path;
use std::sync::OnceLock;

/// Whether a store updates this copy: an MSIX package on Windows or a Snap
/// on Linux. The app's own updater stays off for these copies.
pub fn installed_from_store() -> bool {
    installed_as_msix() || installed_as_snap()
}

/// Whether this copy is packaged as MSIX, including sideloaded packages
/// (package detection cannot establish Store origin). Always `false`
/// outside Windows. Worked out once, then remembered.
pub fn installed_as_msix() -> bool {
    static FROM_STORE: OnceLock<bool> = OnceLock::new();
    *FROM_STORE.get_or_init(|| {
        let from_store = cfg!(windows)
            && std::env::current_exe()
                .map(|exe| is_packaged_exe(&exe))
                .unwrap_or(false);
        if from_store {
            log::info!("MSIX package detected: update through the original install source");
        }
        from_store
    })
}

/// Whether this copy runs as a Snap, which snapd updates. Always `false`
/// outside Linux. Worked out once, then remembered.
pub fn installed_as_snap() -> bool {
    static AS_SNAP: OnceLock<bool> = OnceLock::new();
    *AS_SNAP.get_or_init(|| {
        let snap = cfg!(target_os = "linux")
            && std::env::current_exe()
                .map(|exe| is_snap_exe(&exe, std::env::var_os("SNAP").as_deref()))
                .unwrap_or(false);
        if snap {
            log::info!("Snap package detected: the Snap Store updates this copy");
        }
        snap
    })
}

/// Whether `exe` runs from inside the snap that snapd mounted at `snap`
/// (its `SNAP` variable, e.g. `/snap/aradhana/12`). Checking the path, not
/// only the variable, ignores a `SNAP` inherited from another snap, such as
/// a terminal installed as a snap that started an AppImage.
fn is_snap_exe(exe: &Path, snap: Option<&OsStr>) -> bool {
    snap.filter(|folder| !folder.is_empty())
        .is_some_and(|folder| exe.starts_with(Path::new(folder)))
}

/// Whether `exe` runs from inside an MSIX package.
///
/// Windows puts packaged apps under `…\WindowsApps\<package>\`, and every
/// package has its `AppxManifest.xml` at the root, next to our executable
/// (see `scripts/package-msix.ps1`). Either sign is enough. This avoids
/// calling `GetCurrentPackageFullName`, which would need `unsafe` code.
fn is_packaged_exe(exe: &Path) -> bool {
    let in_windows_apps = exe
        .components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("WindowsApps"));
    let has_manifest = exe
        .parent()
        .is_some_and(|folder| folder.join("AppxManifest.xml").is_file());
    in_windows_apps || has_manifest
}

/// Whether this copy is packaged, for the web UI: it hides Check for Updates
/// and the automatic-update setting, and shows install-source guidance.
#[tauri::command]
pub fn updates_from_store() -> bool {
    installed_from_store()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_inside_windows_apps_is_packaged() {
        let exe = Path::new("C:/Program Files/WindowsApps/Aradhana_0.5.3.0_x64__abc/Aradhana.exe");
        assert!(is_packaged_exe(exe));
    }

    #[test]
    fn ordinary_install_is_not_packaged() {
        let exe = Path::new("C:/Program Files/Aradhana/Aradhana.exe");
        assert!(!is_packaged_exe(exe));
    }

    #[test]
    fn exe_inside_the_snap_is_a_snap() {
        let exe = Path::new("/snap/aradhana/12/usr/bin/Aradhana");
        assert!(is_snap_exe(exe, Some(OsStr::new("/snap/aradhana/12"))));
    }

    #[test]
    fn exe_outside_the_snap_is_not_a_snap() {
        let exe = Path::new("/tmp/.mount_AradhaXYZ/usr/bin/Aradhana");
        assert!(!is_snap_exe(exe, Some(OsStr::new("/snap/ptyxis/40"))));
        assert!(!is_snap_exe(exe, Some(OsStr::new(""))));
        assert!(!is_snap_exe(exe, None));
    }

    #[test]
    fn exe_next_to_a_package_manifest_is_packaged() {
        let folder = std::env::temp_dir().join(format!("sw-msix-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("AppxManifest.xml"), "<Package/>").unwrap();
        let packaged = is_packaged_exe(&folder.join("Aradhana.exe"));
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(packaged);
    }
}
