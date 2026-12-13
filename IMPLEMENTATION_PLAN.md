# Aradhana: implementation plan

**Every Church. Every Language. Pay Once. Worship Forever.**

(Pricing and payments: see BUSINESS_MODEL.md and PAYMENT_SETUP.md.)

This plan turns the product brief into ordered, testable work. It is kept
next to [DEVELOPMENT_PROGRESS.md](DEVELOPMENT_PROGRESS.md), which records
what has been done, how it was checked, and what is left.

## Ground rules (from the brief)

- Build on what works; never rebuild from scratch, never remove a working
  feature. Stay close to upstream SimpleWorship (GPL-3.0, attribution kept).
- Everything essential works offline. No accounts, subscriptions, adverts,
  telemetry or mandatory cloud/AI services. No recurring costs without the
  maintainer's approval.
- No secrets in the repository. Signing uses GitHub Actions secrets that
  the maintainer adds; nothing claims a signature that wasn't made.
- Work happens on a branch (`phase-1-production-readiness`), never directly
  on `main`. Nothing is released or deployed without the maintainer's
  approval.
- No untested claims, no placeholder buttons. Machine translations are
  marked as awaiting native-speaker review. No invented authors or CCLI
  numbers; no scraping of copyrighted lyrics.

## Audit summary (13 December 2026)

Baseline on `main` at `1d97e2b`: 525 Rust tests pass (12 ignored, needing
large files), clippy and rustfmt clean, Biome clean, svelte-check 0
errors, 112 frontend tests pass, i18n: every Indian language complete.

| Area | Finding | Severity |
| --- | --- | --- |
| Reliability | No library backups; a damaged library stops the app at start-up, with no way back | High |
| Reliability | No integrity check; migrations are up-only, with no copy kept before an upgrade | High |
| Security | Opening a `.sws` could overwrite a media file already in the library | Medium |
| Security | No size limits on several archive reads (zip bombs): `schedule.json`, embedded media, Bible zips, EWB text | Medium |
| Security | Release workflow actions pinned to moving tags; `cargo install` without a version in a job holding secrets | Medium |
| Security | Phone service listens on all interfaces over plain HTTP; tokens travel in URLs | Medium |
| Security | WebSocket `Origin` never checked; 64 MB message limit | Low |
| Security | Output windows may open file dialogs; CI has default token permissions; Store values pasted into a script | Low |
| Security | Every event reaches every phone whatever its role | Low |
| Security | Ten wrong pairing codes (from anyone on the Wi-Fi) cancel a pairing | Low (accepted, see progress file) |
| Support | No way to gather diagnostics for whoever helps a church | Medium |
| Performance | No list virtualisation (songs ≤500, verses ≤200, media grid); one shared database lock; thumbnails sent as JSON number arrays | Medium |
| Search | Latin-letter queries can't find Indian-script songs ("Nandri Yesuve") | High for Phase 2 |
| Operator | Removing a schedule item has no confirmation or undo; deleted songs can't be restored from the UI | Medium |
| Displays | A projector unplugged and plugged back in isn't noticed until the screen list is opened | Medium |
| Release | No checksums published beside installers | Low |
| Release | Updater still has SimpleWorship's public key; no Aradhana signing key yet | High (maintainer action) |

## Phase 1: production readiness

Order follows risk to a church's data first, then security, then support.

| # | Task | Depends on | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| 1.1 | Library backups in `sw-db`: `VACUUM INTO` copy, `quick_check` soundness, upgrade detection | – | Unit tests: copy opens with all songs; damaged page detected; non-library refused; upgrade detected; newer library detected | Done |
| 1.2 | Daily backup (keep 7), before-upgrade backup (keep 3), Back Up Now (keep 10) | 1.1 | Unit tests for rotation and one-a-day; verified in the release build | Done |
| 1.3 | Recovery at start-up: damaged library moved aside (never deleted), newest sound backup put back, operator told once | 1.1 | Unit tests; real app: spoiled library recovered and notice shown | Done |
| 1.4 | Restore (from the list or a file): checked, staged, applied at next start, current library kept first; refused while live | 1.1 | Unit + frontend tests; real app: restore → restart → notice | Done |
| 1.5 | Settings › Backups UI, in all languages | 1.2–1.4 | svelte-check clean; i18n check passes; screenshot | Done |
| 1.6 | Safe `.sws` import (no overwriting media) | – | Test: existing file untouched | Done |
| 1.7 | Archive size limits (zip bombs) | – | Tests: oversized `schedule.json` and bomb media refused | Done |
| 1.8 | Phone service: Origin check, 1 MB messages | – | Unit + integration tests; remote and stream pages use their own host | Done |
| 1.9 | Media file names checked before showing (defence in depth) | – | Frontend test | Done |
| 1.10 | Capabilities: file dialogs in the operator window only; CI `contents: read`; fixed tool version; secrets via env | – | Real app: dialogs still open; YAML valid | Done (the CI/release parts run on the next push/tag) |
| 1.11 | SHA-256 checksums attached to each release | – | Job runs on the next tag | Done, not yet run |
| 1.12 | Help › Save Troubleshooting Report… (offline, home folder shortened to `~`) | – | Unit tests for redaction and log tail; real app saves a report | Done |
| 1.13 | Pin workflow actions to commit SHAs (+ Dependabot for actions) | – | Every `uses:` pinned | Blocked here: this session may not read other repositories; steps in progress file |
| 1.14 | Phone service on private addresses only; token out of URLs | – | Test on a real phone over Wi-Fi | Needs hardware verification |
| 1.15 | Role-filtered events to phones | – | Integration test: Stage device doesn't get notes | Deferred: risks breaking the role screens; only operator-approved devices connect (see progress file) |
| 1.16 | Undo for removing schedule items and for deleting songs | – | Frontend + DB tests; real app | Done (both verified in the release build) |
| 1.17 | Notice a projector unplugged / plugged in during a service | – | Needs a real second display | Pending (hardware) |
| 1.18 | Licensing check: third-party notices for bundled Bibles, fonts and crates | – | A generated notices file is in each installer | Done: `THIRD_PARTY_NOTICES.md` (632 crates, 87 JS packages, no incompatible licence), bundled, checked in CI |
| 1.19 | Update signing key, code signing, notarisation | Maintainer | Exact steps in `docs/releasing.md` | Maintainer action |

## Phase 2: Indian-language excellence

| # | Task | Acceptance criteria | Status |
| --- | --- | --- | --- |
| 2.1 | Phonetic song search: a second FTS index of each song's Latin key, outside the numbered migrations | "nanri yesuve" finds the Tamil-script song; exact matches first; 5,000 songs rebuilt in under 2 s | Done: 0.26 s rebuild, 8 ms search for 5,000 songs; verified in the release build |
| 2.2 | Fuzzy Latin matching (zh/l, th/t, aa/a, ee/i, doubled letters, d/t g/k b/p) | Tests on real spellings | Done (`sw_core::phonetic`). Limit: Hindi यीशु is keyed *yisu*, so "yeshu" finds Tamil/Malayalam spellings but not Hindi |
| 2.3 | Scripture phrase search in Indian scripts | Phrases typed in Tamil/Hindi find verses | Done: query words stay whole (`fts::is_word_char`); typed Indic search already worked because SQLite splits at the virama too. Phonetic verse search not planned (index size) |
| 2.4 | Assamese, Odia, Urdu interfaces; Urdu right to left | 100% in i18n check; RTL in operator window and phones only | Done (machine drafts awaiting review); verified in the release build |
| 2.5 | Two-language slides (script + Latin) | – | Already there per song (English letters under each line); a per-theme option is not done |

## Phase 3: operator experience

| # | Task | Status |
| --- | --- | --- |
| 3.1 | Automatic text sizing | Already in SimpleWorship (`packages/renderer/src/autofit.ts`, shrink to fit and optional scale up); no change needed |
| 3.2 | Beginner mode | Done: Settings › Simple layout (toolbar and library trimmed; anything switched on keeps its button). Verified in the release build |
| 3.3 | Service portability | Already there: `.sws` schedules and `.swpack` packs with media; this round made importing them safer (1.6, 1.7) |
| 3.4 | Musician mode | Done: chord sheets per song (kept from pasted chord sheets and ChordPro files), transpose in the editor, chords for the live section on the stage display. Verified in the release build. Not yet: chords on the phone stage view |
| 3.5 | Wireless displays | Not done: the stream browser source and phone stage view already work over Wi-Fi; casting (Chromecast/Miracast) needs hardware to test |
| 3.6 | Remote improvements | Not done this round |

## Phase 4: website and community

Done on the branch: README sections for every new feature; translators'
guide (how a native speaker can help without coding); CHANGELOG
"Unreleased" section; issue templates (problem with troubleshooting
report, wrong word, idea); a website section "Coming in the next
version", worded so it stays true until the release. Not deployed.

## Phase 5: integrations

Not started. Candidates that keep the rules (offline, no accounts): OBS
WebSocket scene switching from the operator window, MIDI/Stream Deck
keys, OpenLP/ProPresenter song export.

## Risks

- **Backups use disk space**: a library with bundled Bibles is about
  210 MB, so 7 daily + 3 upgrade + up to 10 manual copies can reach about
  4 GB. Mitigation: rotation limits; a future setting can lower them.
- **Start-up check time**: `quick_check` on a 210 MB library took 0.9 s
  (measured); acceptable, but slower disks may double it.
- **Origin check**: any page served by the phone service must connect
  to its own host (both current pages do); a reverse proxy that rewrites
  `Host` would need care.
- **Restores restart the app**: refused while anything is live.
- **First start after boot on a slow disk**: on this test machine a cold
  start took about 47 s, with the app waiting on the disk; started again
  straight after, it took 1.5 s. The start-up soundness check reads the
  whole 210 MB library, so it is probably most of that, but loading the
  WebView's libraries cold also waits on the disk; this was not measured
  apart. Worth timing on a real church laptop. If slow, `quick_check`
  could run after the window shows, or only after an unclean shutdown.
- **Chord sheets are free text**: a heading the parser does not know
  shows the whole sheet, or none for that section; the stage display
  then falls back to the words.
