//! Bible imports that run in the background: the Bibles bundled with the
//! app (on first launch) and files the operator imports.
//!
//! An import parses tens of thousands of verses and writes them in one
//! transaction, which takes a few seconds. It runs on its own thread with
//! its own database connection, so the operator window stays responsive.
//! When it finishes, every window hears [`BIBLES_EVENT`] and reloads its
//! list of Bibles.

use std::path::Path;

use sw_bible::import::{self, BibleData};
use sw_core::BibleInfo;
use sw_db::Database;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::error::AppResult;
use crate::state::AppState;

/// Broadcast whenever Bibles are added, renamed or removed.
/// Keep in sync with `apps/desktop/src/lib/bibles.svelte.ts`.
pub const BIBLES_EVENT: &str = "bibles://changed";

/// A Bible that ships with the app.
struct Bundled {
    /// Marks it in the library, so it is imported once.
    key: &'static str,
    /// Its zip, among the app's resources.
    file: &'static str,
    name: &'static str,
    abbreviation: &'static str,
    /// Its language, so its book names show in that language.
    language: &'static str,
    /// The copyright line to show with its verses, when its licence asks
    /// for one the file does not carry.
    copyright: Option<&'static str>,
    /// Where it came from (see `bible_catalog`), so eBible.org's list shows
    /// it as installed.
    source: &'static str,
}

/// See `resources/bibles/README.md` for sources and licences.
const BUNDLED: &[Bundled] = &[
    Bundled {
        key: "kjv",
        file: "bibles/eng-kjv2006_usfm.zip",
        name: "King James Version",
        abbreviation: "KJV",
        language: "en",
        copyright: None,
        source: "ebible:eng-kjv2006",
    },
    Bundled {
        key: "web",
        file: "bibles/engwebp_usfm.zip",
        name: "World English Bible",
        abbreviation: "WEB",
        language: "en",
        copyright: None,
        source: "ebible:engwebp",
    },
    // CC BY-SA 4.0: shared unchanged, with Biblica's name and notice.
    Bundled {
        key: "twiasante",
        file: "bibles/twiasante_usfm.zip",
        name: "Biblica® Open Asante Twi Contemporary Bible",
        abbreviation: "ASANTE",
        language: "tw",
        copyright: Some(
            "Biblica® Open Asante Twi Contemporary Bible™ © 1996, 2020 Biblica, Inc. CC BY-SA 4.0",
        ),
        source: "ebible:twiasante",
    },
    Bundled {
        key: "lsg",
        file: "bibles/fraLSG_usfm.zip",
        name: "Louis Segond 1910",
        abbreviation: "LSG",
        language: "fr",
        copyright: None,
        source: "ebible:fraLSG",
    },
    // The Bibles of India, CC BY-SA 4.0: shared unchanged, under their own
    // names, with their copyright lines.
    Bundled {
        key: "hin2017",
        file: "bibles/hin2017_usfm.zip",
        name: "इंडियन रिवाइज्ड वर्जन (IRV) हिंदी - 2019",
        abbreviation: "HIN-IRV",
        language: "hi",
        copyright: Some("Copyright © 2017, 2018, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:hin2017",
    },
    Bundled {
        key: "mar",
        file: "bibles/mar_usfm.zip",
        name: "इंडियन रीवाइज्ड वर्जन (IRV) - मराठी",
        abbreviation: "MAR-IRV",
        language: "mr",
        copyright: Some("Copyright © 2017, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:mar",
    },
    Bundled {
        key: "benirv",
        file: "bibles/benirv_usfm.zip",
        name: "ইন্ডিয়ান রিভাইজড ভার্সন (IRV) - বেঙ্গলী",
        abbreviation: "BEN-IRV",
        language: "bn",
        copyright: Some(
            "Copyright © 2018, 2019 Bridge Connectivity Solutions Pvt. Ltd.. CC BY-SA 4.0",
        ),
        source: "ebible:benirv",
    },
    Bundled {
        key: "asmfb",
        file: "bibles/asmfb_usfm.zip",
        name: "ইণ্ডিয়ান ৰিভাইচ ভাৰচন (IRV) আচামিচ - 2019",
        abbreviation: "ASM-IRV",
        language: "as",
        copyright: Some("Copyright © 2017, 2018 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:asmfb",
    },
    Bundled {
        key: "guj2017",
        file: "bibles/guj2017_usfm.zip",
        name: "ઇન્ડિયન રીવાઇઝ્ડ વર્ઝન ગુજરાતી - 2019",
        abbreviation: "GUJ-IRV",
        language: "gu",
        copyright: Some("Copyright © 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:guj2017",
    },
    Bundled {
        key: "pan",
        file: "bibles/pan_usfm.zip",
        name: "ਇੰਡਿਅਨ ਰਿਵਾਇਜ਼ਡ ਵਰਜ਼ਨ (IRV) - ਪੰਜਾਬੀ",
        abbreviation: "PAN-IRV",
        language: "pa",
        copyright: Some("Copyright © 2017, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:pan",
    },
    Bundled {
        key: "ory",
        file: "bibles/ory_usfm.zip",
        name: "ଇଣ୍ଡିୟାନ ରିୱାଇସ୍ଡ୍ ୱରସନ୍ ଓଡିଆ",
        abbreviation: "ORY-IRV",
        language: "or",
        copyright: Some("Copyright © 2017, 2019, 2021 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:ory",
    },
    Bundled {
        key: "tam2017",
        file: "bibles/tam2017_usfm.zip",
        name: "இண்டியன் ரிவைஸ்டு வெர்ஸன் (IRV) - தமிழ்",
        abbreviation: "TAM-IRV",
        language: "ta",
        copyright: Some("Copyright © 2017, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:tam2017",
    },
    Bundled {
        key: "tel2017",
        file: "bibles/tel2017_usfm.zip",
        name: "ఇండియన్ రివైజ్డ్ వెర్షన్ (IRV) - తెలుగు -2019",
        abbreviation: "TEL-IRV",
        language: "te",
        copyright: Some("Copyright © 2017, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:tel2017",
    },
    Bundled {
        key: "kanirv",
        file: "bibles/kanirv_usfm.zip",
        name: "ಇಂಡಿಯನ್ ರಿವೈಜ್ಡ್ ವರ್ಸನ್ (IRV) - ಕನ್ನಡ - 2019",
        abbreviation: "KAN-IRV",
        language: "kn",
        copyright: Some("Copyright © 2017, 2019 Bridge Connectivity Solutions. CC BY-SA 4.0"),
        source: "ebible:kanirv",
    },
    Bundled {
        key: "mal",
        file: "bibles/mal_usfm.zip",
        name: "ഇന്ത്യൻ റിവൈസ്ഡ് വേർഷൻ (IRV) - മലയാളം",
        abbreviation: "MAL-IRV",
        language: "ml",
        copyright: Some("Copyright © 2017, 2019 Bridge Communication Systems. CC BY-SA 4.0"),
        source: "ebible:mal",
    },
    Bundled {
        key: "mal2015",
        file: "bibles/mal2015_usfm.zip",
        name: "മലയാളം സത്യവേദപുസ്തകം 1910 - പരിഷ്കരിച്ച പതിപ്പ്, സമകാലിക ലിപിയിൽ",
        abbreviation: "MAL-1910",
        language: "ml",
        copyright: Some("Copyright © 2015 The Free Bible Foundation. CC BY-SA 4.0"),
        source: "ebible:mal2015",
    },
];

/// Imports any bundled Bible that has never been imported, on a background
/// thread. A Bible the operator deleted is not brought back.
pub fn install_bundled(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(error) = install_missing_bundled(&app) {
            log::warn!("could not install the bundled Bibles: {error}");
        }
    });
}

fn install_missing_bundled(app: &AppHandle) -> AppResult<()> {
    let database = Database::open(&app.state::<AppState>().database_path)?;

    for bundled in BUNDLED {
        if database.bibles().has_bundled(bundled.key)? {
            database
                .bibles()
                .set_bundled_source(bundled.key, bundled.source)?;
            continue;
        }
        // Deleted by the operator: left out, as they wanted.
        if database.bibles().was_removed(bundled.key)? {
            continue;
        }
        let path = app.path().resolve(bundled.file, BaseDirectory::Resource)?;
        let mut bible = read(&path)?;
        bible.name = bundled.name.to_owned();
        bible.abbreviation = bundled.abbreviation.to_owned();
        bundled.language.clone_into(&mut bible.language);
        if let Some(copyright) = bundled.copyright {
            copyright.clone_into(&mut bible.copyright);
        }

        database
            .bibles()
            .import_from(&bible, Some(bundled.key), Some(bundled.source))?;
        announce(app);
    }
    Ok(())
}

/// Imports a Bible file chosen by the operator. Blocks until done, so call
/// it from a background task.
pub fn import_file(app: &AppHandle, path: &Path) -> AppResult<BibleInfo> {
    import_file_as(app, path, None, None)
}

/// Like [`import_file`], with a name and abbreviation to use instead of the
/// file's own (some files have wrong ones).
pub fn import_file_as(
    app: &AppHandle,
    path: &Path,
    name: Option<&str>,
    abbreviation: Option<&str>,
) -> AppResult<BibleInfo> {
    let mut bible = read(path)?;
    if let Some(name) = name.filter(|name| !name.trim().is_empty()) {
        name.trim().clone_into(&mut bible.name);
    }
    if let Some(abbreviation) = abbreviation.filter(|abbreviation| !abbreviation.trim().is_empty())
    {
        abbreviation.trim().clone_into(&mut bible.abbreviation);
    }
    let database = Database::open(&app.state::<AppState>().database_path)?;
    let info = database.bibles().import(&bible, None)?;
    announce(app);
    Ok(info)
}

/// Reads any supported Bible file, including EasyWorship `.ewb`.
pub fn read(path: &Path) -> AppResult<BibleData> {
    Ok(import::import_file(path)?)
}

/// Tells every window (and joined computers) that the list of Bibles changed.
pub fn announce(app: &AppHandle) {
    crate::remote::share(app, BIBLES_EVENT, ());
}
