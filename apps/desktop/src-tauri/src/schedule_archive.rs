//! What a saved schedule carries with it, so it looks the same on another
//! computer: copies of the themes its items use, and (optionally) the media
//! files they show.
//!
//! Saving gathers both from the library. Opening adds whatever this
//! computer's library is missing, matched by id, and leaves everything it
//! already has alone.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

use sw_core::{ItemContent, MediaItem, MediaRef, Schedule, ThemeLibrary, ThemeRecord};
use sw_db::Database;
use sw_files::{MediaSource, ScheduleContents, ScheduleReader};

use crate::error::AppResult;
use crate::media;
use crate::state::MediaFolders;

/// Collects the themes and media a schedule uses.
pub fn gather(
    schedule: &Schedule,
    library: &ThemeLibrary,
    database: &Database,
) -> AppResult<ScheduleContents> {
    let mut themes: HashMap<_, ThemeRecord> = HashMap::new();
    let mut media_refs: Vec<MediaRef> = Vec::new();

    for item in &schedule.items {
        // The item's own theme (the library version if there is one), a
        // song's or deck's own theme, and the themes single slides use.
        let item_theme = item.look.theme.as_ref().map(|copy| {
            library
                .get(copy.id)
                .cloned()
                .unwrap_or_else(|| copy.clone())
        });
        let own_themes: Vec<_> = match &item.content {
            ItemContent::Song { song } => song.theme_id.into_iter().collect(),
            ItemContent::Deck { deck } => deck
                .theme_id
                .into_iter()
                .chain(deck.slides.iter().filter_map(|slide| slide.theme_id))
                .collect(),
            _ => Vec::new(),
        };
        let own_themes = own_themes
            .into_iter()
            .filter_map(|id| library.get(id).cloned());
        for record in item_theme.into_iter().chain(own_themes) {
            media_refs.extend(record.theme.background.media().cloned());
            themes.insert(record.id, record);
        }

        if let Some(background) = &item.look.background {
            media_refs.extend(background.media().cloned());
        }
        match &item.content {
            ItemContent::Media { media } => media_refs.push(media.as_ref()),
            ItemContent::Slides { pages: files, .. }
            | ItemContent::Playlist { tracks: files, .. } => {
                media_refs.extend(files.iter().map(MediaItem::as_ref));
            }
            ItemContent::Deck { deck } => {
                for slide in &deck.slides {
                    let background = slide.background.as_ref().and_then(|b| b.media());
                    let pictures = slide.elements.iter().filter_map(|element| element.media());
                    media_refs.extend(background.into_iter().chain(pictures).cloned());
                }
            }
            _ => {}
        }
    }

    let mut media = Vec::new();
    for reference in media_refs {
        let known = media.iter().any(|item: &MediaItem| item.id == reference.id);
        if !known && let Some(item) = database.media().get(reference.id)? {
            media.push(item);
        }
    }

    Ok(ScheduleContents {
        schedule: schedule.clone(),
        themes: themes.into_values().collect(),
        media,
    })
}

/// Writes a `.sws` file, embedding the media files when `include_media`.
/// The file is written next to the target first and then renamed, so a
/// failed save never leaves a broken schedule behind.
pub fn write(
    target: &Path,
    contents: &ScheduleContents,
    folders: &MediaFolders,
    include_media: bool,
) -> AppResult<()> {
    let mut sources = Vec::new();
    if include_media {
        for item in &contents.media {
            let file = File::open(media::file_path(folders, &item.as_ref()))?;
            sources.push(MediaSource {
                file: item.file.clone(),
                data: Box::new(BufReader::new(file)),
            });
        }
    }

    let mut temporary = target.as_os_str().to_owned();
    temporary.push(".saving");
    let temporary = Path::new(&temporary);

    let written = File::create(temporary)
        .map_err(Into::into)
        .and_then(|file| {
            let writer = sw_files::write_schedule_to(BufWriter::new(file), contents, sources)?;
            writer
                .into_inner()
                .map_err(|error| error.into_error())?
                .sync_all()?;
            Ok(())
        })
        .and_then(|()| Ok(std::fs::rename(temporary, target)?));
    if written.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    written
}

/// Reads a `.sws` file. Themes and media the library lacks are added to it.
/// Returns the schedule, and whether any themes were added (so the engine
/// needs the new library).
pub fn read(
    path: &Path,
    database: &Database,
    folders: &MediaFolders,
) -> AppResult<(Schedule, bool)> {
    let mut reader = ScheduleReader::new(BufReader::new(File::open(path)?))?;
    let contents = reader.contents()?;

    let library = database.themes().library()?;
    let mut themes_added = false;
    for record in &contents.themes {
        if library.get(record.id).is_none() {
            database.themes().save(record)?;
            themes_added = true;
        }
    }

    let embedded = reader.media_files();
    for item in &contents.media {
        let missing = database.media().get(item.id)?.is_none();
        if missing && embedded.contains(&item.file) {
            let destination = folders.media.join(&item.file);
            // Never over a file already in the library: a schedule file
            // must not be able to replace another picture or video.
            let file = match File::create_new(&destination) {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    log::warn!(
                        "schedule import: kept the existing media file {}",
                        item.file
                    );
                    continue;
                }
                Err(error) => return Err(error.into()),
            };
            let copied = (|| -> AppResult<()> {
                let mut out = BufWriter::new(file);
                reader.copy_media(&item.file, &mut out)?;
                out.into_inner()
                    .map_err(|error| error.into_error())?
                    .sync_all()?;
                Ok(())
            })();
            if let Err(error) = copied {
                let _ = std::fs::remove_file(&destination);
                return Err(error);
            }
            database.media().save(item)?;
        }
    }

    Ok((contents.schedule, themes_added))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sw_core::{Id, MediaKind, MediaScaling};

    fn picture(file: &str) -> MediaItem {
        MediaItem {
            id: Id::new(),
            kind: MediaKind::Image,
            name: "Sunrise".into(),
            file: file.into(),
            width: None,
            height: None,
            duration_ms: None,
            size_bytes: 0,
            created_at: 0,
            collection: None,
            scaling: MediaScaling::Automatic,
        }
    }

    fn folders(root: &Path) -> MediaFolders {
        let folders = MediaFolders {
            media: root.join("media"),
            thumbnails: root.join("thumbnails"),
        };
        std::fs::create_dir_all(&folders.media).unwrap();
        std::fs::create_dir_all(&folders.thumbnails).unwrap();
        folders
    }

    /// A `.sws` from another computer carrying `items`, each file holding
    /// `bytes`.
    fn schedule_with(dir: &Path, items: &[MediaItem], bytes: &[u8]) -> std::path::PathBuf {
        let theirs = folders(&dir.join("theirs"));
        for item in items {
            std::fs::write(theirs.media.join(&item.file), bytes).unwrap();
        }
        let contents = ScheduleContents {
            schedule: Schedule::default(),
            themes: Vec::new(),
            media: items.to_vec(),
        };
        let path = dir.join("service.sws");
        write(&path, &contents, &theirs, true).unwrap();
        path
    }

    #[test]
    fn adds_the_media_this_computer_lacks() {
        let dir = tempfile::tempdir().unwrap();
        let item = picture("new.jpg");
        let path = schedule_with(dir.path(), std::slice::from_ref(&item), b"PICTURE");
        let mine = folders(&dir.path().join("mine"));
        let database = Database::open_in_memory().unwrap();

        read(&path, &database, &mine).unwrap();
        assert_eq!(
            std::fs::read(mine.media.join("new.jpg")).unwrap(),
            b"PICTURE"
        );
        assert!(database.media().get(item.id).unwrap().is_some());
    }

    #[test]
    fn never_writes_over_a_file_already_in_the_library() {
        let dir = tempfile::tempdir().unwrap();
        // Same file name as one of mine, but a different (unknown) item.
        let intruder = picture("mine.jpg");
        let path = schedule_with(dir.path(), std::slice::from_ref(&intruder), b"REPLACED");
        let mine = folders(&dir.path().join("mine"));
        std::fs::write(mine.media.join("mine.jpg"), b"ORIGINAL").unwrap();
        let database = Database::open_in_memory().unwrap();

        read(&path, &database, &mine).unwrap();
        assert_eq!(
            std::fs::read(mine.media.join("mine.jpg")).unwrap(),
            b"ORIGINAL"
        );
        assert!(database.media().get(intruder.id).unwrap().is_none());
    }
}
