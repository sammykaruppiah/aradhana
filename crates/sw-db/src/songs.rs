//! The song library: create, read, update, delete and search.

use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, params};
use sw_core::time;
use sw_core::{Id, Song, SongSummary};

use crate::DbError;
use crate::fts::to_fts_query;

/// The most results a search or listing returns. Plenty for a picker list,
/// and it keeps the UI responsive on libraries with thousands of songs.
const RESULT_LIMIT: u32 = 500;

/// Access to the songs table. Get one from [`Database::songs`](crate::Database::songs).
pub struct Songs<'db> {
    conn: &'db Connection,
}

impl<'db> Songs<'db> {
    pub(crate) fn new(conn: &'db Connection) -> Self {
        Self { conn }
    }

    /// Lists all songs, sorted by title.
    pub fn list(&self) -> Result<Vec<SongSummary>, DbError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, title, author, lyrics
             FROM songs
             WHERE deleted_at IS NULL
             ORDER BY title COLLATE NOCASE
             LIMIT ?1",
        )?;
        let rows = statement.query_map([RESULT_LIMIT], |row| {
            let lyrics: String = row.get(3)?;
            Ok(SongSummary {
                id: read_id(row, 0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                excerpt: first_lyric_line(&lyrics),
            })
        })?;

        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Finds songs whose title, author or lyrics contain every word of
    /// `query`. Words match by prefix, so `"amaz gra"` finds "Amazing Grace".
    ///
    /// Title matches rank above author matches, which rank above lyric
    /// matches. An empty query lists every song (see [`Songs::list`]).
    pub fn search(&self, query: &str) -> Result<Vec<SongSummary>, DbError> {
        let Some(fts_query) = to_fts_query(query) else {
            return self.list();
        };

        let mut statement = self.conn.prepare_cached(
            "SELECT s.id, s.title, s.author,
                    snippet(songs_fts, 2, '', '', '…', 12)
             FROM songs_fts
             JOIN songs s ON s.seq = songs_fts.rowid
             WHERE songs_fts MATCH ?1 AND s.deleted_at IS NULL
             ORDER BY bm25(songs_fts, 10.0, 3.0, 1.0)
             LIMIT ?2",
        )?;
        let rows = statement.query_map(params![fts_query, RESULT_LIMIT], |row| {
            let snippet: String = row.get(3)?;
            Ok(SongSummary {
                id: read_id(row, 0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                excerpt: clean_excerpt(&snippet),
            })
        })?;
        let mut found: Vec<SongSummary> = rows.collect::<Result<_, _>>()?;

        // Typed in English letters: also songs whose words sound like it,
        // in any script ("Nandri Yesuve" finds நன்றி இயேசுவே), after the
        // exact matches.
        if !sw_core::transliterate::has_indic(query)
            && let Some(latin) = crate::latin_index::query(query)
        {
            let room = RESULT_LIMIT as usize - found.len().min(RESULT_LIMIT as usize);
            if room > 0 {
                for song in self.search_latin(&latin, room as u32)? {
                    if !found.iter().any(|other| other.id == song.id) {
                        found.push(song);
                    }
                }
            }
        }
        Ok(found)
    }

    /// Songs whose title or lyrics sound like `latin` (an FTS query of
    /// phonetic keys, see `latin_index`).
    fn search_latin(&self, latin: &str, limit: u32) -> Result<Vec<SongSummary>, DbError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT s.id, s.title, s.author, s.lyrics
             FROM songs_latin
             JOIN songs s ON s.seq = songs_latin.rowid
             WHERE songs_latin MATCH ?1 AND s.deleted_at IS NULL
             ORDER BY bm25(songs_latin, 10.0, 1.0)
             LIMIT ?2",
        )?;
        let rows = statement.query_map(params![latin, limit], |row| {
            let lyrics: String = row.get(3)?;
            Ok(SongSummary {
                id: read_id(row, 0)?,
                title: row.get(1)?,
                author: row.get(2)?,
                excerpt: first_lyric_line(&lyrics),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Loads one song. Returns `None` if it does not exist or was deleted.
    pub fn get(&self, id: Id) -> Result<Option<Song>, DbError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, title, author, copyright, ccli_number, lyrics, arrangement,
                    created_at, updated_at, theme_id, transliteration, chords
             FROM songs
             WHERE id = ?1 AND deleted_at IS NULL",
        )?;
        let song = statement
            .query_row([id.to_string()], read_song)
            .optional()?;
        Ok(song)
    }

    /// Inserts a new song or updates an existing one (matched by id), and
    /// returns it with its timestamps filled in.
    ///
    /// Saving a song that was deleted brings it back.
    pub fn save(&self, song: &Song) -> Result<Song, DbError> {
        let saved = self.save_one(song)?;
        crate::latin_index::remember(self.conn)?;
        Ok(saved)
    }

    /// [`Songs::save`] without recording that the sound index is current
    /// (done once at the end of [`Songs::save_all`]).
    fn save_one(&self, song: &Song) -> Result<Song, DbError> {
        let now = time::now();
        let mut saved = song.clone();
        saved.updated_at = now;
        if saved.created_at == 0 {
            saved.created_at = now;
        }

        self.conn
            .prepare_cached(
                "INSERT INTO songs (id, title, author, copyright, ccli_number, lyrics,
                                    arrangement, created_at, updated_at, theme_id,
                                    transliteration, chords)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT (id) DO UPDATE SET
                     title = excluded.title,
                     author = excluded.author,
                     copyright = excluded.copyright,
                     ccli_number = excluded.ccli_number,
                     lyrics = excluded.lyrics,
                     arrangement = excluded.arrangement,
                     theme_id = excluded.theme_id,
                     transliteration = excluded.transliteration,
                     chords = excluded.chords,
                     updated_at = excluded.updated_at,
                     deleted_at = NULL",
            )?
            .execute(params![
                saved.id.to_string(),
                saved.title,
                saved.author,
                saved.copyright,
                saved.ccli_number,
                saved.lyrics,
                saved.arrangement,
                saved.created_at,
                saved.updated_at,
                saved.theme_id.map(|id| id.to_string()),
                crate::aradhana::transliteration_to_text(saved.transliteration),
                saved.chords,
            ])?;
        crate::latin_index::update_entry(self.conn, &saved.id.to_string())?;

        Ok(saved)
    }

    /// Every song with its full lyrics (for checking an import for
    /// duplicates). Deleted songs are left out.
    pub fn all(&self) -> Result<Vec<Song>, DbError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, title, author, copyright, ccli_number, lyrics, arrangement,
                    created_at, updated_at, theme_id, transliteration, chords
             FROM songs WHERE deleted_at IS NULL",
        )?;
        let rows = statement.query_map([], read_song)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Saves many songs in one transaction, so a big import is quick and
    /// either fully stored or not stored at all. Returns how many were saved.
    pub fn save_all(&self, songs: &[Song]) -> Result<usize, DbError> {
        let transaction = self.conn.unchecked_transaction()?;
        let batch = Songs::new(&transaction);
        for song in songs {
            batch.save_one(song)?;
        }
        crate::latin_index::remember(&transaction)?;
        transaction.commit()?;
        Ok(songs.len())
    }

    /// Marks a song as deleted. It disappears from listings and searches.
    /// Returns `false` if there was no such song.
    pub fn delete(&self, id: Id) -> Result<bool, DbError> {
        let now = time::now();
        let changed = self
            .conn
            .prepare_cached(
                "UPDATE songs SET deleted_at = ?2, updated_at = ?2
                 WHERE id = ?1 AND deleted_at IS NULL",
            )?
            .execute(params![id.to_string(), now])?;
        crate::latin_index::update(self.conn, &id.to_string())?;
        Ok(changed > 0)
    }
}

impl Songs<'_> {
    /// Brings back a deleted song (Aradhana: Undo after Delete). Returns
    /// `false` if there is no such deleted song.
    pub fn restore(&self, id: Id) -> Result<bool, DbError> {
        let changed = self
            .conn
            .prepare_cached(
                "UPDATE songs SET deleted_at = NULL, updated_at = ?2
                 WHERE id = ?1 AND deleted_at IS NOT NULL",
            )?
            .execute(params![id.to_string(), time::now()])?;
        crate::latin_index::update(self.conn, &id.to_string())?;
        Ok(changed > 0)
    }
}

/// Reads a full [`Song`] from a row selected with the columns in `get`.
fn read_song(row: &Row<'_>) -> rusqlite::Result<Song> {
    Ok(Song {
        id: read_id(row, 0)?,
        title: row.get(1)?,
        author: row.get(2)?,
        copyright: row.get(3)?,
        ccli_number: row.get(4)?,
        lyrics: row.get(5)?,
        arrangement: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
        theme_id: read_optional_id(row, 9)?,
        transliteration: crate::aradhana::transliteration_from_text(&row.get::<_, String>(10)?),
        chords: row.get(11)?,
    })
}

/// Reads an [`Id`] that may be NULL.
pub(crate) fn read_optional_id(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<Id>> {
    let text: Option<String> = row.get(column)?;
    text.map(|text| {
        text.parse().map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(err))
        })
    })
    .transpose()
}

/// Reads an [`Id`] stored as text. A malformed id is reported as a normal
/// rusqlite conversion error.
pub(crate) fn read_id(row: &Row<'_>, column: usize) -> rusqlite::Result<Id> {
    let text: String = row.get(column)?;
    text.parse()
        .map_err(|err| rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(err)))
}

/// The first line of actual lyrics, skipping section tags and blank lines.
fn first_lyric_line(lyrics: &str) -> String {
    lyrics
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('['))
        .unwrap_or_default()
        .to_owned()
}

/// Flattens an FTS snippet to one readable line: drops section tags and
/// joins lines with " / ".
fn clean_excerpt(snippet: &str) -> String {
    snippet
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !(line.starts_with('[') && line.ends_with(']')))
        .collect::<Vec<_>>()
        .join(" / ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;

    fn song(title: &str, author: &str, lyrics: &str) -> Song {
        let mut song = Song::new(title);
        song.author = author.into();
        song.lyrics = lyrics.into();
        song
    }

    fn titles(results: &[SongSummary]) -> Vec<&str> {
        results.iter().map(|s| s.title.as_str()).collect()
    }

    fn sample_db() -> Database {
        let db = Database::open_in_memory().unwrap();
        let songs = db.songs();
        songs
            .save(&song(
                "Amazing Grace",
                "John Newton",
                "[Verse 1]\nAmazing grace, how sweet the sound\nThat saved a wretch like me",
            ))
            .unwrap();
        songs
            .save(&song(
                "How Great Thou Art",
                "Carl Boberg",
                "[Verse 1]\nO Lord my God, when I in awesome wonder",
            ))
            .unwrap();
        songs
            .save(&song("Señor, Ten Piedad", "", "[Coro]\nSeñor ten piedad"))
            .unwrap();
        db
    }

    #[test]
    fn saves_many_songs_at_once() {
        let db = Database::open_in_memory().unwrap();
        let songs = [
            song("One", "", "[V1]\nfirst"),
            song("Two", "", "[V1]\nsecond"),
        ];
        assert_eq!(db.songs().save_all(&songs).unwrap(), 2);
        assert_eq!(db.songs().all().unwrap().len(), 2);
    }

    #[test]
    fn save_then_get_round_trips() {
        let db = Database::open_in_memory().unwrap();
        let original = song("Test", "Someone", "[V1]\nHello");

        let saved = db.songs().save(&original).unwrap();
        assert!(saved.created_at > 0);
        assert_eq!(saved.created_at, saved.updated_at);

        let loaded = db.songs().get(original.id).unwrap().unwrap();
        assert_eq!(loaded, saved);
    }

    #[test]
    fn saving_again_updates_in_place() {
        let db = Database::open_in_memory().unwrap();
        let mut song = db.songs().save(&song("Old Title", "", "")).unwrap();

        song.title = "New Title".into();
        db.songs().save(&song).unwrap();

        assert_eq!(titles(&db.songs().list().unwrap()), ["New Title"]);
        assert_eq!(titles(&db.songs().search("new").unwrap()), ["New Title"]);
        assert!(
            db.songs().search("old").unwrap().is_empty(),
            "index was updated"
        );
    }

    #[test]
    fn list_is_sorted_and_shows_first_lines() {
        let db = sample_db();
        let list = db.songs().list().unwrap();

        assert_eq!(
            titles(&list),
            ["Amazing Grace", "How Great Thou Art", "Señor, Ten Piedad"]
        );
        assert_eq!(list[0].excerpt, "Amazing grace, how sweet the sound");
    }

    #[test]
    fn search_matches_prefixes_across_fields() {
        let db = sample_db();
        let songs = db.songs();

        assert_eq!(
            titles(&songs.search("amaz gra").unwrap()),
            ["Amazing Grace"]
        );
        assert_eq!(
            titles(&songs.search("boberg").unwrap()),
            ["How Great Thou Art"]
        );
        assert_eq!(titles(&songs.search("wretch").unwrap()), ["Amazing Grace"]);
        assert!(
            songs.search("wretch zebra").unwrap().is_empty(),
            "all words must match"
        );
    }

    #[test]
    fn search_ignores_accents_and_fts_syntax() {
        let db = sample_db();
        let songs = db.songs();

        assert_eq!(
            titles(&songs.search("senor").unwrap()),
            ["Señor, Ten Piedad"]
        );
        assert_eq!(
            titles(&songs.search("\"grace* -(").unwrap()),
            ["Amazing Grace"],
            "FTS operators are treated as plain words"
        );
        assert_eq!(
            songs.search("   ").unwrap().len(),
            3,
            "blank query lists everything"
        );
    }

    #[test]
    fn search_excerpt_shows_matching_lyrics() {
        let db = sample_db();
        let hits = db.songs().search("wretch").unwrap();
        assert!(
            hits[0].excerpt.contains("wretch"),
            "excerpt was {:?}",
            hits[0].excerpt
        );
        assert!(!hits[0].excerpt.contains('['), "section tags are removed");
    }

    #[test]
    fn finds_songs_in_the_scripts_of_india_by_how_they_sound() {
        let db = Database::open_in_memory().unwrap();
        let songs = db.songs();
        let mut tamil = Song::new("நன்றி நன்றி");
        tamil.lyrics = "[Verse 1]\nநன்றி நன்றி இயேசுவே\nஉம் அன்புக்கு நன்றி".into();
        songs.save(&tamil).unwrap();
        let mut hindi = Song::new("येशु मसीह तेरे जैसा");
        hindi.lyrics = "येशु मसीह तेरे जैसा है कोई नहीं".into();
        songs.save(&hindi).unwrap();
        songs.save(&Song::new("Amazing Grace")).unwrap();

        let titles = |query: &str| -> Vec<String> {
            songs
                .search(query)
                .unwrap()
                .into_iter()
                .map(|s| s.title)
                .collect()
        };
        assert_eq!(titles("Nandri Yesuve"), ["நன்றி நன்றி"]);
        assert_eq!(titles("nanri yesu"), ["நன்றி நன்றி"]);
        assert_eq!(titles("anbukku"), ["நன்றி நன்றி"]);
        assert_eq!(titles("Yeshu Masih"), ["येशु मसीह तेरे जैसा"]);
        assert_eq!(titles("amazing"), ["Amazing Grace"]);
        // Typed in its own script, words with a pulli or halant included.
        assert_eq!(titles("நன்றி"), ["நன்றி நன்றி"]);
        assert_eq!(titles("அன்புக்கு"), ["நன்றி நன்றி"]);
        assert_eq!(titles("मसीह तेरे"), ["येशु मसीह तेरे जैसा"]);
        // The excerpt shows the song's own words.
        assert_eq!(
            songs.search("nandri").unwrap()[0].excerpt,
            "நன்றி நன்றி இயேசுவே"
        );

        // A deleted song is not found, an edited one by its new words.
        songs.delete(hindi.id).unwrap();
        assert!(titles("Yeshu Masih").is_empty());
        tamil.lyrics = "ஆராதனை ஆராதனை".into();
        songs.save(&tamil).unwrap();
        assert!(titles("yesuve").is_empty());
        assert_eq!(titles("aradhanai"), ["நன்றி நன்றி"]);
    }

    #[test]
    fn the_sound_index_is_rebuilt_when_it_falls_behind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("library.sqlite");
        {
            let db = Database::open(&path).unwrap();
            let mut song = Song::new("நன்றி");
            song.lyrics = "நன்றி இயேசுவே".into();
            db.songs().save(&song).unwrap();
        }
        // As if an older version had changed the songs, without the index.
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute("DELETE FROM songs_latin", []).unwrap();
            conn.execute("UPDATE songs SET updated_at = updated_at + 1", [])
                .unwrap();
        }
        let db = Database::open(&path).unwrap();
        assert_eq!(db.songs().search("nandri yesuve").unwrap().len(), 1);
    }

    #[test]
    fn deleted_songs_disappear_and_can_be_restored() {
        let db = sample_db();
        let songs = db.songs();
        let grace = songs.search("amazing").unwrap()[0].id;

        assert!(songs.delete(grace).unwrap());
        assert!(!songs.delete(grace).unwrap(), "already deleted");
        assert_eq!(songs.get(grace).unwrap(), None);
        assert!(songs.search("amazing").unwrap().is_empty());

        let mut restored = Song::new("Amazing Grace");
        restored.id = grace;
        songs.save(&restored).unwrap();
        assert!(songs.get(grace).unwrap().is_some());

        // Undo after Delete: the song comes back as it was.
        let before = songs.get(grace).unwrap().unwrap();
        songs.delete(grace).unwrap();
        assert!(songs.restore(grace).unwrap());
        assert!(!songs.restore(grace).unwrap(), "not deleted any more");
        assert_eq!(songs.get(grace).unwrap().unwrap().lyrics, before.lyrics);
        assert_eq!(songs.search("amazing").unwrap().len(), 1);
    }
}
