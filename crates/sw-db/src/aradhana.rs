//! Columns that Aradhana adds to SimpleWorship's library.
//!
//! SimpleWorship's numbered migrations (`migrations/`) are shared with
//! upstream: a migration added here under the next number would clash with
//! upstream's own next one when it is merged in. So Aradhana's columns are
//! added here instead, by checking whether each is there and adding it if
//! not, every time the library opens. That is safe to run any number of
//! times and does not touch `user_version`.

use rusqlite::Connection;
use sw_core::Transliteration;

use crate::DbError;

/// `(table, column, definition)` for each column Aradhana adds.
const COLUMNS: &[(&str, &str, &str)] = &[
    // How a song's lines in the scripts of India are shown.
    ("songs", "transliteration", "TEXT NOT NULL DEFAULT 'off'"),
    // The chord sheet for the musicians.
    ("songs", "chords", "TEXT NOT NULL DEFAULT ''"),
];

/// Adds any of Aradhana's columns the library does not have yet.
pub(crate) fn ensure_columns(conn: &Connection) -> Result<(), DbError> {
    for (table, column, definition) in COLUMNS {
        let mut statement = conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let exists = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .any(|name| name == column);
        if !exists {
            conn.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN {column} {definition};"
            ))?;
        }
    }
    Ok(())
}

/// How a [`Transliteration`] is stored.
pub(crate) fn transliteration_to_text(mode: Transliteration) -> &'static str {
    match mode {
        Transliteration::Off => "off",
        Transliteration::Below => "below",
        Transliteration::Instead => "instead",
    }
}

/// Reads a stored [`Transliteration`]; anything unknown is `Off`.
pub(crate) fn transliteration_from_text(text: &str) -> Transliteration {
    match text {
        "below" => Transliteration::Below,
        "instead" => Transliteration::Instead,
        _ => Transliteration::Off,
    }
}

#[cfg(test)]
mod tests {
    use sw_core::Song;

    use super::*;
    use crate::Database;

    #[test]
    fn adding_the_columns_twice_is_harmless() {
        let db = Database::open_in_memory().unwrap();
        ensure_columns(&db.conn).unwrap();
        ensure_columns(&db.conn).unwrap();
    }

    #[test]
    fn a_song_remembers_its_transliteration() {
        let db = Database::open_in_memory().unwrap();
        let mut song = Song::new("நன்றி");
        song.lyrics = "நன்றி நன்றி".into();
        song.transliteration = Transliteration::Below;
        let saved = db.songs().save(&song).unwrap();
        let loaded = db.songs().get(saved.id).unwrap().unwrap();
        assert_eq!(loaded.transliteration, Transliteration::Below);
        assert_eq!(Song::new("x").transliteration, Transliteration::Off);
    }

    #[test]
    fn a_song_keeps_its_chord_sheet() {
        let db = Database::open_in_memory().unwrap();
        let mut song = Song::new("Amazing Grace");
        song.lyrics = "Amazing grace".into();
        song.chords = "G       C\nAmazing grace".into();
        let saved = db.songs().save(&song).unwrap();
        assert_eq!(
            db.songs().get(saved.id).unwrap().unwrap().chords,
            song.chords
        );
        assert_eq!(db.songs().all().unwrap()[0].chords, song.chords);
    }
}
