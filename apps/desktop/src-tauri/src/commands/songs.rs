//! The song library.

use sw_core::themes::ContentKind;
use sw_core::{
    Command, Id, ItemLook, Presentation, SlideOptions, Song, SongSummary, Transliteration,
};
use tauri::{AppHandle, State};

use crate::commands::engine::dispatch;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Searches titles, authors and lyrics. An empty query lists every song.
#[tauri::command]
pub fn songs_search(state: State<'_, AppState>, query: String) -> AppResult<Vec<SongSummary>> {
    Ok(state.database().songs().search(&query)?)
}

/// Loads one song for editing.
#[tauri::command]
pub fn song_get(state: State<'_, AppState>, id: Id) -> AppResult<Song> {
    state
        .database()
        .songs()
        .get(id)?
        .ok_or(AppError::SongNotFound)
}

/// Sent when songs are added, changed or deleted, so song lists reload
/// (in every window, and on computers that joined this one).
pub const SONGS_EVENT: &str = "songs://changed";

/// Creates or updates a song and returns the saved copy. Copies of the song
/// in the schedule, preview and live panes are updated too, so a typo fixed
/// mid-service is fixed on screen straight away.
#[tauri::command]
pub fn song_save(app: AppHandle, state: State<'_, AppState>, song: Song) -> AppResult<Song> {
    let saved = state.database().songs().save(&song)?;
    dispatch(
        &app,
        &state,
        Command::RefreshSong {
            song: Box::new(saved.clone()),
        },
    )?;
    crate::remote::share(&app, SONGS_EVENT, ());
    Ok(saved)
}

/// Deletes a song. Returns `false` if it was already gone.
#[tauri::command]
pub fn song_delete(app: AppHandle, state: State<'_, AppState>, id: Id) -> AppResult<bool> {
    let deleted = state.database().songs().delete(id)?;
    crate::remote::share(&app, SONGS_EVENT, ());
    Ok(deleted)
}

/// Brings back a song just deleted (Undo).
#[tauri::command]
pub fn song_restore(app: AppHandle, state: State<'_, AppState>, id: Id) -> AppResult<bool> {
    let restored = state.database().songs().restore(id)?;
    crate::remote::share(&app, SONGS_EVENT, ());
    Ok(restored)
}

/// Builds the slides for a (possibly unsaved) song, so the editor can show
/// how the lyrics will be split while the operator types.
#[tauri::command]
pub fn song_presentation(state: State<'_, AppState>, song: Song) -> Presentation {
    let engine = state.engine();
    let look = engine
        .themes()
        .resolve(ContentKind::Song, song.theme_id, &ItemLook::default());
    Presentation::from_song(&song, look, SlideOptions::default())
}

/// Lyrics with their lines in the scripts of India written out in English
/// letters, for the song editor's "Copy into lyrics": the operator can then
/// correct the spelling by hand. Section tags and English lines stay as
/// they are.
#[tauri::command]
pub fn song_transliterate(lyrics: String, mode: Transliteration) -> String {
    sw_core::transliterate::apply(&lyrics, mode)
}

/// A chord sheet moved up or down by `steps` semitones (see
/// `sw_core::chords`). Only the lines of chords change.
#[tauri::command]
pub fn chords_transpose(sheet: String, steps: i32) -> String {
    sw_core::chords::transpose(&sheet, steps)
}

/// The part of a chord sheet for one section of a song, for the stage
/// display (see `sw_core::chords::part`).
#[tauri::command]
pub fn chords_part(sheet: String, section: String) -> Option<Vec<sw_core::chords::SheetLine>> {
    sw_core::chords::part(&sheet, &section)
}

/// Sets out lyrics copied from a web page as a song: section names, slides,
/// and the details found in the text (see `sw_import::paste`).
#[tauri::command]
pub fn song_tidy_pasted(text: String) -> sw_import::ImportedSong {
    sw_import::paste::tidy(&text)
}

/// Loads a song from the library into the preview pane.
#[tauri::command]
pub fn song_show_in_preview(app: AppHandle, state: State<'_, AppState>, id: Id) -> AppResult<()> {
    let song = state
        .database()
        .songs()
        .get(id)?
        .ok_or(AppError::SongNotFound)?;
    dispatch(
        &app,
        &state,
        Command::PreviewSong {
            song: Box::new(song),
        },
    )
}
