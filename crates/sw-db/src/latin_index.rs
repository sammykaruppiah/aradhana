//! Finding songs by how their words sound in English letters (Aradhana).
//!
//! `songs_latin` holds, for each song, the [`sw_core::phonetic::key`] of
//! its title and lyrics after [`sw_core::transliterate::to_latin`]. A
//! search in English letters looks there too, so "Nandri Yesuve" (or
//! "nanri yesuve") finds the Tamil-script song.
//!
//! Like Aradhana's other additions it lives outside the numbered
//! migrations (see `aradhana.rs`). It is kept up to date when a song is
//! saved, and rebuilt when the library opens if the songs changed without
//! it (an older version, a restored backup), or the key rules changed.

use rusqlite::{Connection, OptionalExtension, params};
use sw_core::phonetic;
use sw_core::transliterate::to_latin;

use crate::DbError;

/// Bump when [`phonetic::key`] changes, so every index is rebuilt.
const KEY_VERSION: u32 = 1;

/// Creates the index if it is missing, and rebuilds it if it is stale.
pub(crate) fn ensure(conn: &Connection) -> Result<(), DbError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS aradhana_meta (
             key   TEXT PRIMARY KEY,
             value TEXT NOT NULL
         );
         CREATE VIRTUAL TABLE IF NOT EXISTS songs_latin USING fts5 (
             title, lyrics, tokenize = 'unicode61'
         );",
    )?;
    let stored: Option<String> = conn
        .query_row(
            "SELECT value FROM aradhana_meta WHERE key = 'songs_latin'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    if stored.as_deref() != Some(fingerprint(conn)?.as_str()) {
        rebuild(conn)?;
    }
    Ok(())
}

/// What the index was built from: if this differs, it is stale.
fn fingerprint(conn: &Connection) -> Result<String, DbError> {
    let (count, newest): (i64, i64) = conn.query_row(
        "SELECT count(*), coalesce(max(updated_at), 0) FROM songs",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(format!("{KEY_VERSION}:{count}:{newest}"))
}

pub(crate) fn remember(conn: &Connection) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO aradhana_meta (key, value) VALUES ('songs_latin', ?1)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        [fingerprint(conn)?],
    )?;
    Ok(())
}

/// Builds the index again from every song.
fn rebuild(conn: &Connection) -> Result<(), DbError> {
    let transaction = conn.unchecked_transaction()?;
    transaction.execute("DELETE FROM songs_latin", [])?;
    {
        let mut read = transaction.prepare("SELECT seq, title, lyrics FROM songs")?;
        let mut write = transaction
            .prepare("INSERT INTO songs_latin (rowid, title, lyrics) VALUES (?1, ?2, ?3)")?;
        let rows = read.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (seq, title, lyrics) = row?;
            write.execute(params![seq, key_of(&title), key_of(&lyrics)])?;
        }
    }
    remember(&transaction)?;
    transaction.commit()?;
    Ok(())
}

/// Brings one song's entry up to date after it was saved, and records
/// that the index is current.
pub(crate) fn update(conn: &Connection, id: &str) -> Result<(), DbError> {
    update_entry(conn, id)?;
    remember(conn)
}

/// Brings one song's entry up to date; call [`remember`] after a batch.
pub(crate) fn update_entry(conn: &Connection, id: &str) -> Result<(), DbError> {
    let row: Option<(i64, String, String)> = conn
        .query_row(
            "SELECT seq, title, lyrics FROM songs WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    if let Some((seq, title, lyrics)) = row {
        conn.execute("DELETE FROM songs_latin WHERE rowid = ?1", [seq])?;
        conn.execute(
            "INSERT INTO songs_latin (rowid, title, lyrics) VALUES (?1, ?2, ?3)",
            params![seq, key_of(&title), key_of(&lyrics)],
        )?;
    }
    Ok(())
}

/// The phonetic key of some song text, whatever its script.
fn key_of(text: &str) -> String {
    phonetic::key(&to_latin(text))
}

/// The FTS query for a search in English letters: every word's key, as a
/// prefix. `None` when nothing is left to search for.
pub(crate) fn query(input: &str) -> Option<String> {
    let terms: Vec<String> = phonetic::key(input)
        .split(' ')
        .filter(|word| !word.is_empty())
        .map(|word| format!("\"{word}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}
