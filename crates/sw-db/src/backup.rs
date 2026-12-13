//! Copies of the library, and checking that a library file is sound
//! (Aradhana).
//!
//! A copy is made with SQLite's `VACUUM INTO`: a consistent, compact
//! snapshot of the whole library, taken while it is in use, from a
//! connection that only reads. The copy is written beside its destination
//! first and moved into place, so a power cut never leaves half a backup
//! under the real name.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use crate::{Database, DbError};

/// What [`check_file`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Health {
    /// The file opens, SQLite finds nothing wrong, and it is an Aradhana
    /// library (it has the songs table).
    Sound,
    /// There is no file at that path.
    Missing,
    /// The file can't be used: the reason, for the log.
    Damaged(String),
}

/// Checks a library file without changing it: that SQLite can open it, that
/// `PRAGMA quick_check` finds nothing wrong, and that it is a library.
pub fn check_file(path: &Path) -> Health {
    if !path.exists() {
        return Health::Missing;
    }
    let conn = match Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
        Ok(conn) => conn,
        Err(error) => return Health::Damaged(error.to_string()),
    };
    let check: Result<String, _> = conn.query_row("PRAGMA quick_check", [], |row| row.get(0));
    match check {
        Ok(result) if result == "ok" => {}
        Ok(result) => return Health::Damaged(result),
        Err(error) => return Health::Damaged(error.to_string()),
    }
    let tables: Result<i64, _> = conn.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'songs'",
        [],
        |row| row.get(0),
    );
    match tables {
        Ok(1) => Health::Sound,
        Ok(_) => Health::Damaged("not an Aradhana library (no songs table)".into()),
        Err(error) => Health::Damaged(error.to_string()),
    }
}

/// Copies the library file at `source` to `destination` without opening it
/// for writing or upgrading it: used before an upgrade changes the file,
/// and by the automatic backups, which run on their own connection.
pub fn copy_file(source: &Path, destination: &Path) -> Result<(), DbError> {
    let conn = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    vacuum_into(&conn, destination)
}

impl Database {
    /// Writes a copy of the whole library to `destination` (replacing a
    /// file already there).
    pub fn back_up_to(&self, destination: &Path) -> Result<(), DbError> {
        vacuum_into(&self.conn, destination)
    }

    /// Whether the library at `path` was made by an older Aradhana and will
    /// be upgraded when it is opened: then a copy is kept from before.
    pub fn needs_upgrade(path: &Path) -> Result<bool, DbError> {
        if !path.exists() {
            return Ok(false);
        }
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        crate::migrations::behind(&conn)
    }
}

/// Whether the library at `path` was last used by a newer Aradhana, which
/// this one must not open (so it must not be restored either).
pub fn is_newer(path: &Path) -> Result<bool, DbError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    match crate::migrations::check_known(&conn) {
        Ok(()) => Ok(false),
        Err(DbError::NewerLibrary) => Ok(true),
        Err(error) => Err(error),
    }
}

fn vacuum_into(conn: &Connection, destination: &Path) -> Result<(), DbError> {
    let partial = partial_path(destination);
    // VACUUM INTO refuses to write over a file.
    let _ = std::fs::remove_file(&partial);
    let target = partial.to_string_lossy().into_owned();
    let result = conn.execute("VACUUM INTO ?1", [&target]);
    if let Err(error) = result {
        let _ = std::fs::remove_file(&partial);
        return Err(error.into());
    }
    std::fs::rename(&partial, destination).map_err(|error| {
        let _ = std::fs::remove_file(&partial);
        DbError::Io(error)
    })
}

/// `library.sqlite` → `library.sqlite.partial`.
fn partial_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".partial");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_core::Song;

    fn library_with_a_song(path: &Path) {
        let db = Database::open(path).unwrap();
        db.songs().save(&Song::new("Amazing Grace")).unwrap();
    }

    #[test]
    fn a_backup_is_a_whole_library_that_opens() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        let copy = dir.path().join("copy.sqlite");
        library_with_a_song(&library);

        let db = Database::open(&library).unwrap();
        db.back_up_to(&copy).unwrap();
        drop(db);

        assert_eq!(check_file(&copy), Health::Sound);
        let restored = Database::open(&copy).unwrap();
        assert_eq!(restored.songs().list().unwrap().len(), 1);
        assert!(!partial_path(&copy).exists());
    }

    #[test]
    fn a_backup_replaces_an_older_one() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        let copy = dir.path().join("copy.sqlite");
        library_with_a_song(&library);
        copy_file(&library, &copy).unwrap();
        {
            let db = Database::open(&library).unwrap();
            db.songs().save(&Song::new("How Great Thou Art")).unwrap();
        }
        copy_file(&library, &copy).unwrap();
        let restored = Database::open(&copy).unwrap();
        assert_eq!(restored.songs().list().unwrap().len(), 2);
    }

    #[test]
    fn tells_a_damaged_file_from_a_sound_one() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        assert_eq!(check_file(&library), Health::Missing);

        library_with_a_song(&library);
        assert_eq!(check_file(&library), Health::Sound);

        let junk = dir.path().join("junk.sqlite");
        std::fs::write(&junk, b"this is not a database at all, just some text").unwrap();
        assert!(matches!(check_file(&junk), Health::Damaged(_)));

        let other = dir.path().join("other.sqlite");
        Connection::open(&other)
            .unwrap()
            .execute_batch("CREATE TABLE notes (text TEXT);")
            .unwrap();
        assert!(matches!(check_file(&other), Health::Damaged(_)));
    }

    #[test]
    fn a_damaged_page_is_found() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        library_with_a_song(&library);
        {
            // Put everything in the main file, then spoil a page in the middle.
            let conn = Connection::open(&library).unwrap();
            conn.pragma_update(None, "journal_mode", "DELETE").unwrap();
        }
        let mut bytes = std::fs::read(&library).unwrap();
        assert!(bytes.len() > 8192);
        for byte in &mut bytes[4096..8192] {
            *byte = 0xA5;
        }
        std::fs::write(&library, bytes).unwrap();
        assert!(matches!(check_file(&library), Health::Damaged(_)));
    }

    #[test]
    fn knows_when_a_library_will_be_upgraded() {
        let dir = tempfile::tempdir().unwrap();
        let library = dir.path().join("library.sqlite");
        assert!(!Database::needs_upgrade(&library).unwrap());
        library_with_a_song(&library);
        assert!(!Database::needs_upgrade(&library).unwrap());
        Connection::open(&library)
            .unwrap()
            .pragma_update(None, "user_version", 3)
            .unwrap();
        assert!(Database::needs_upgrade(&library).unwrap());
        assert!(!is_newer(&library).unwrap());
        Connection::open(&library)
            .unwrap()
            .pragma_update(None, "user_version", 999)
            .unwrap();
        assert!(is_newer(&library).unwrap());
        assert!(!Database::needs_upgrade(&library).unwrap());
    }
}
