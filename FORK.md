# Aradhana: what changed from SimpleWorship, and before the first release

Aradhana is SimpleWorship (upstream: `github.com/brvhprince/simpleworship`,
GPL-3.0-or-later) with the languages and Bibles of India added. Upstream is
kept as the git remote `upstream`, so its improvements can be merged in:

```sh
git fetch upstream
git merge upstream/main
```

The changes are kept small and in few places, so merges stay easy. Internal
names (`@simpleworship/*` packages, `sw-*` crates, the `simpleworship-desktop`
binary, `.sws`/`.swpack` files, `simpleworship.*` local storage keys) are
unchanged on purpose: renaming them would make every merge conflict, and the
schedule and theme-pack files stay compatible both ways.

## What was changed

| Area | Where |
| ---- | ----- |
| Book names in 11 Indian languages, generated from the bundled Bibles | `crates/sw-bible/src/local_names.rs`, `tools/gen_local_book_names.py` |
| Typing references in Indian scripts and digits; local names on screen | `crates/sw-bible/src/books.rs`, `reference.rs` (`Passage::display_in`) |
| Guessing an imported Bible's language from its script | `crates/sw-bible/src/import/mod.rs` (`guess_language`) |
| A translation's language carried to slides, captions and schedule items | `crates/sw-core/src/scripture.rs` (`TranslationText::language`, `reference`) |
| Twelve bundled Bibles of India | `resources/bibles/`, `apps/desktop/src-tauri/src/bibles.rs`, `tauri.conf.json` |
| Lyrics pasted from a website set out as slides (Paste Song, Ctrl+V in the song list, Set Out as Slides); plain-text imports use it too | `crates/sw-import/src/paste.rs`, `formats/plain.rs`, `SongsTab.svelte`, `SongEditor.svelte` |
| Songs in Indian scripts shown in English letters (under each line or instead); stored in `songs.transliteration`, a column added outside the numbered migrations | `crates/sw-core/src/transliterate.rs`, `song.rs` (`display_sections`), `crates/sw-db/src/aradhana.rs`, `SongEditor.svelte` |
| Noto Sans for the Indian scripts, used after every theme font | `packages/renderer/fonts/`, `packages/renderer/src/styles.ts`, `packages/ui/src/tokens.css` |
| Interface in Hindi, Bengali, Marathi, Gujarati, Punjabi, Tamil, Telugu, Kannada, Malayalam | `packages/i18n/src/messages/*.json`, `packages/i18n/src/i18n.svelte.ts` |
| Name, icon, app ID (`org.aradhana.app`), network names (`aradhana.local`, `_aradhana._tcp`) | throughout; these let Aradhana and SimpleWorship run on the same computer and network without sharing a library or finding each other |
| Windows installers carry WebView2 (`webviewInstallMode: offlineInstaller`), so they install with no internet; about 130 MB larger | `apps/desktop/src-tauri/tauri.conf.json` |
| Upstream's website replaced by Aradhana's own page, published with GitHub Pages or Vercel (which deploys only when the page changes) | `website/`, `.github/workflows/website.yml`, `vercel.json` |

## Before publishing a release

1. **Repository address.** It is `samuelkaruppiahywam/aradhana`, used in
   `tauri.conf.json` (homepage and updater endpoint), `menu.rs`, `lib.rs`,
   `Cargo.toml`, `PRIVACY.md` and the docs. The repository is private, so the
   app's update check and Help links only work for other people once it (or a
   separate releases repository) is public.
2. **Update signing key.** `plugins.updater.pubkey` in
   `apps/desktop/src-tauri/tauri.conf.json` is still SimpleWorship's. Make
   your own pair with `pnpm --filter @simpleworship/desktop tauri signer generate`,
   put the public key there, and the private key and its password in the
   repository's secrets as `TAURI_SIGNING_PRIVATE_KEY` and
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Never commit the private key.
3. **Code signing** (optional, but avoids the "unknown publisher" warnings):
   the Apple and Azure secrets that `.github/workflows/release.yml` reads.
4. **Microsoft Store** (optional): your own Partner Center identity, in the
   `MS_STORE_*` secrets.
5. **Translations.** Have a native speaker review each Indian language
   before relying on it (see `packages/i18n/src/messages/README.md`).

## Not done yet

- **Listen** (spoken references) understands English only.
- **Odia and Assamese** have Bibles, book names and fonts, but no interface
  translation yet.
- **Urdu** (right-to-left) is not bundled. The Urdu Bibles on eBible.org can
  be downloaded in the app, but right-to-left slides have not been tested.
- Upstream's screenshots in `docs/images/` show the SimpleWorship interface.
