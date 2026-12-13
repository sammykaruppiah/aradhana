//! Imports the Bibles bundled in `resources/bibles` and checks them.
//!
//! These files are large, so the test is ignored by default. Run it after
//! changing an importer or updating the bundled files:
//!
//! ```sh
//! cargo test --release -p sw-bible --test real_bibles -- --ignored
//! ```

use sw_bible::import::{BibleData, import};

fn import_bundled(file: &str) -> BibleData {
    let path = format!(
        "{}/../../resources/bibles/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    import(file, &bytes).unwrap_or_else(|error| panic!("{file}: {error}"))
}

fn text(bible: &BibleData, book: u8, chapter: u16, verse: u16) -> &str {
    bible
        .verses
        .iter()
        .find(|v| v.book.0 == book && v.chapter == chapter && v.verse == verse)
        .map_or("", |v| v.text.as_str())
}

/// No USFM markup may survive into verse text.
fn assert_clean(bible: &BibleData) {
    let dirty: Vec<_> = bible
        .verses
        .iter()
        .filter(|v| v.text.contains(['\\', '|', '¶']) || v.text.contains("strong="))
        .take(3)
        .collect();
    assert!(dirty.is_empty(), "markup left in {dirty:?}");
}

#[test]
#[ignore = "large files; run with --ignored"]
fn king_james_version() {
    let bible = import_bundled("eng-kjv2006_usfm.zip");
    assert_eq!(bible.verses.len(), 31_102, "the standard KJV verse count");
    assert_eq!(
        text(&bible, 43, 3, 16),
        "For God so loved the world, that he gave his only begotten Son, that whosoever \
         believeth in him should not perish, but have everlasting life."
    );
    assert_clean(&bible);
}

#[test]
#[ignore = "large files; run with --ignored"]
fn world_english_bible() {
    let bible = import_bundled("engwebp_usfm.zip");
    // WEB leaves out a few verses that are missing from the oldest manuscripts.
    assert_eq!(bible.verses.len(), 31_098);
    assert_eq!(bible.name, "World English Bible (WEB)");
    assert_eq!(
        text(&bible, 19, 23, 1),
        "The LORD is my shepherd; I shall lack nothing."
    );
    assert_clean(&bible);
}

#[test]
#[ignore = "large files; run with --ignored"]
fn asante_twi_bible() {
    let bible = import_bundled("twiasante_usfm.zip");
    assert_eq!(bible.verses.len(), 31_100);
    assert!(text(&bible, 43, 3, 16).contains("Onyankopɔn"));
    assert_clean(&bible);
}

#[test]
#[ignore = "large files; run with --ignored"]
fn louis_segond_1910() {
    let bible = import_bundled("fraLSG_usfm.zip");
    assert_eq!(bible.verses.len(), 31_170);
    assert!(text(&bible, 43, 3, 16).starts_with("Car Dieu a tant aimé le monde"));
    assert_clean(&bible);
}

/// Imports every EasyWorship Bible in a folder, if one is given. These are
/// usually licensed texts, so they never go into the repository:
///
/// ```sh
/// SW_EWB_FOLDER="/path/to/EasyWorship/Bibles" \
///   cargo test --release -p sw-bible --test real_bibles -- --ignored --nocapture
/// ```
#[test]
#[ignore = "needs EasyWorship Bibles; see the docs above"]
fn easyworship_bibles() {
    let Ok(folder) = std::env::var("SW_EWB_FOLDER") else {
        eprintln!("SW_EWB_FOLDER is not set; nothing to test");
        return;
    };
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "ewb"))
        .collect();
    paths.sort();
    for path in paths {
        let bible = sw_bible::import::import_file(&path).unwrap();
        let john_3_16 = text(&bible, 43, 3, 16);
        println!(
            "{:10} {:28} {:5} {:>6} verses | John 3:16: {}",
            path.file_name().unwrap().to_string_lossy(),
            bible.name,
            bible.abbreviation,
            bible.verses.len(),
            john_3_16.chars().take(50).collect::<String>()
        );
        assert!(!john_3_16.is_empty());
    }
}

/// The Bibles of India bundled with Aradhana: each imports whole (66 books),
/// clean, with John 3:16 present, and its language is recognised from its
/// script so its book names show in that language.
#[test]
#[ignore = "large files; run with --ignored"]
fn bibles_of_india() {
    use sw_bible::{BookId, import::guess_language};

    let cases = [
        ("hin2017_usfm.zip", "hi", "प्रेम"),
        ("benirv_usfm.zip", "bn", "ঈশ্বর"),
        ("asmfb_usfm.zip", "as", "ঈশ্বৰ"),
        ("guj2017_usfm.zip", "gu", "ઈશ્વર"),
        ("kanirv_usfm.zip", "kn", "ದೇವರು"),
        ("mal_usfm.zip", "ml", "ദൈവം"),
        ("mal2015_usfm.zip", "ml", "ദൈവം"),
        ("mar_usfm.zip", "mr", "देवाने"),
        ("ory_usfm.zip", "or", "ପରମେଶ୍ୱର"),
        ("pan_usfm.zip", "pa", "ਪਰਮੇਸ਼ੁਰ"),
        ("tam2017_usfm.zip", "ta", "தேவன்"),
        ("tel2017_usfm.zip", "te", "దేవుడు"),
    ];
    for (file, language, god) in cases {
        let bible = import_bundled(file);
        let books: std::collections::BTreeSet<BookId> =
            bible.verses.iter().map(|v| v.book).collect();
        assert_eq!(books.len(), 66, "{file}: books");
        assert!(
            bible.verses.len() > 31_000,
            "{file}: {} verses",
            bible.verses.len()
        );
        assert_eq!(
            guess_language(&bible.verses),
            Some(language),
            "{file}: language"
        );
        let john_3_16 = text(&bible, 43, 3, 16);
        assert!(!john_3_16.is_empty(), "{file}: John 3:16 missing");
        assert!(
            john_3_16.contains(god) || text(&bible, 1, 1, 1).contains(god),
            "{file}: expected {god:?} in John 3:16 or Genesis 1:1: {john_3_16}"
        );
        assert_clean(&bible);
    }
}
