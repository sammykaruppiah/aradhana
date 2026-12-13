//! Songs in the library.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::id::Id;
use crate::lyrics::{self, Section};
use crate::time::Timestamp;
use crate::transliterate::{self, Transliteration};

/// A song in the library.
///
/// Lyrics are kept as tagged plain text (see [`crate::lyrics`]) so the editor
/// shows exactly what was saved, and full-text search can index them as-is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "bindings.ts")]
pub struct Song {
    /// Unique identifier.
    pub id: Id,
    /// Song title, e.g. "Amazing Grace".
    pub title: String,
    /// Author(s) / songwriter(s), free text.
    pub author: String,
    /// Copyright notice, e.g. "© 1779 Public Domain".
    pub copyright: String,
    /// CCLI song number, used for licence reporting. Empty if unknown.
    pub ccli_number: String,
    /// Tagged lyric text.
    pub lyrics: String,
    /// Optional section order, e.g. `"V1 C V2 C B C"`. Empty means document order.
    pub arrangement: String,
    /// The song's own theme, if it should not use the default song theme.
    #[serde(default)]
    pub theme_id: Option<Id>,
    /// Whether lines in the scripts of India are also shown in English
    /// letters (நன்றி → "Nandri"). See [`crate::transliterate`].
    #[serde(default)]
    pub transliteration: Transliteration,
    /// The chord sheet for the musicians: chords above the words, as
    /// printed. Shown only on the stage display, never on the screens.
    /// Empty when the song has none. See [`crate::chords`].
    #[serde(default)]
    pub chords: String,
    /// When the song was first saved.
    #[ts(type = "number")]
    pub created_at: Timestamp,
    /// When the song was last saved.
    #[ts(type = "number")]
    pub updated_at: Timestamp,
}

impl Song {
    /// Creates an empty, unsaved song with a fresh id.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            id: Id::new(),
            title: title.into(),
            author: String::new(),
            copyright: String::new(),
            ccli_number: String::new(),
            lyrics: String::new(),
            arrangement: String::new(),
            theme_id: None,
            transliteration: Transliteration::Off,
            chords: String::new(),
            created_at: 0,
            updated_at: 0,
        }
    }

    /// The song's sections in display order: the arrangement if one is set,
    /// otherwise the order they appear in the lyrics.
    pub fn ordered_sections(&self) -> Vec<Section> {
        let sections = lyrics::parse_sections(&self.lyrics);
        let arrangement = lyrics::parse_arrangement(&self.arrangement);
        lyrics::arrange(&sections, &arrangement)
    }

    /// The sections as they are shown on slides: in display order, with
    /// lines in the scripts of India also (or only) in English letters when
    /// the song's [`transliteration`](Self::transliteration) asks for it.
    pub fn display_sections(&self) -> Vec<Section> {
        let mut sections = self.ordered_sections();
        if self.transliteration != Transliteration::Off {
            for section in &mut sections {
                section.text = transliterate::apply(&section.text, self.transliteration);
            }
        }
        sections
    }

    /// The footer line shown under the lyrics: copyright and CCLI number.
    /// Returns `None` when there is nothing to show.
    pub fn footer(&self) -> Option<String> {
        let mut parts = Vec::new();
        if !self.author.trim().is_empty() {
            parts.push(self.author.trim().to_owned());
        }
        if !self.copyright.trim().is_empty() {
            parts.push(self.copyright.trim().to_owned());
        }
        if !self.ccli_number.trim().is_empty() {
            parts.push(format!("CCLI Song # {}", self.ccli_number.trim()));
        }
        (!parts.is_empty()).then(|| parts.join(" · "))
    }
}

/// A lightweight row for song lists and search results.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "bindings.ts")]
pub struct SongSummary {
    /// The song's id.
    pub id: Id,
    /// Song title.
    pub title: String,
    /// Author(s).
    pub author: String,
    /// A line of context: the matching lyric excerpt for a search, or the
    /// first lyric line when listing.
    pub excerpt: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn footer_joins_the_parts_that_exist() {
        let mut song = Song::new("Amazing Grace");
        assert_eq!(song.footer(), None);

        song.author = "John Newton".into();
        song.ccli_number = "22025".into();
        assert_eq!(song.footer().unwrap(), "John Newton · CCLI Song # 22025");
    }

    #[test]
    fn indian_lines_can_also_show_in_english_letters() {
        let mut song = Song::new("Nandri");
        song.lyrics = "[Chorus]\nநன்றி நன்றி\nThank you Lord".into();
        assert_eq!(song.display_sections()[0].text, "நன்றி நன்றி\nThank you Lord");
        song.transliteration = Transliteration::Below;
        assert_eq!(
            song.display_sections()[0].text,
            "நன்றி நன்றி\nNandri nandri\nThank you Lord"
        );
        song.transliteration = Transliteration::Instead;
        assert_eq!(
            song.display_sections()[0].text,
            "Nandri nandri\nThank you Lord"
        );
    }

    #[test]
    fn ordered_sections_follow_the_arrangement() {
        let mut song = Song::new("Test");
        song.lyrics = "[V1]\nOne\n[C]\nChorus".into();
        song.arrangement = "C V1 C".into();

        let texts: Vec<_> = song
            .ordered_sections()
            .into_iter()
            .map(|s| s.text)
            .collect();
        assert_eq!(texts, ["Chorus", "One", "Chorus"]);
    }
}
