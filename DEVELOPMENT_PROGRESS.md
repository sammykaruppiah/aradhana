# Aradhana: development progress

Working branch: `phase-1-production-readiness` (from `main` at `1d97e2b`).
Nothing on it is merged, released or deployed; that needs the maintainer.
The plan with acceptance criteria is in
[IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md).

_Last updated: 13 December 2026._

## Baseline (before any change)

| Check | Result |
| --- | --- |
| `cargo test --workspace` | 525 passed, 0 failed, 12 ignored (need large Bible files) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --all --check` | clean |
| `npx biome check .` | 0 errors (1 info) |
| `pnpm -r check` (svelte-check) | 0 errors in ui, renderer, remote, desktop |
| `pnpm -r test` (vitest) | renderer 47, desktop 65 passed |
| `node scripts/i18n-check.mjs` | 9 Indian languages 100%; fr and tw 989/1005 |

The v0.9.1 release (tag pushed by the maintainer) built on all three
platforms (run 49093825964) and is published. Installer sizes: Windows
`.exe`/`.msi` 332 MB (they carry the offline WebView2 installer), macOS
`.dmg` 64 MB, Linux `.deb`/`.rpm` 52 MB, `.AppImage` 126 MB. The website
on this branch now shows these real sizes (it still said "about 190 MB"
and "about 105 MB").

## Done

### Library backups and recovery (plan 1.1–1.5)
- `crates/sw-db/src/backup.rs`: `check_file` (`PRAGMA quick_check` plus a
  songs-table check), `copy_file`/`Database::back_up_to` (`VACUUM INTO`
  a `.partial` file, then rename), `Database::needs_upgrade`, `is_newer`.
- `apps/desktop/src-tauri/src/backups.rs`: before the library opens,
  applies a staged restore, recovers a damaged library from the newest
  sound backup (the damaged file is kept as `library.sqlite.damaged-<time>`;
  with no sound backup nothing is moved, and the old "cannot start"
  message appears as before), and keeps a copy before an upgrade. A
  background thread makes one backup a day, 3 minutes after start-up.
  Kept: 7 daily, 3 before-upgrade, 10 manual, 3 before-restore.
- Settings › Backups (`operator/BackupSettings.svelte`): list, Back Up Now,
  Save a Copy…, Restore from a File…, Open Backups Folder, Restore per row.
  A restore asks first, is refused while anything is live, then restarts.
- The start-up notice (recovered / restored / restore failed) is shown once.

### Security fixes (from the audit)
- `.sws` import never writes over an existing media file
  (`schedule_archive.rs`, `File::create_new`); half-copied files removed.
- Size limits: `schedule.json` 32 MB; embedded media refused when over
  64 MB and over 100× its packed size, and never written past its
  declared size; Bible zips 128 MB per entry / 512 MB total; EWB text 256 MB.
- Phone service: WebSockets from another site's pages are refused
  (`Origin` must match `Host`; no `Origin` = not a browser, allowed);
  messages capped at 1 MB.
- The operator window only turns plain file names into media URLs
  (`lib/file-names.ts`).
- File dialogs are allowed in the operator window only (capabilities).
- CI: `permissions: contents: read`. Release: `trusted-signing-cli`
  pinned to 0.11.0; Microsoft Store values passed through `env:`.

### Support and operator safety
- SHA-256 checksums: a `checksums` job adds `SHA256SUMS.txt` to each
  tagged release (`docs/releasing.md` explains how to check).
- Help › Save Troubleshooting Report… (`troubleshooting.rs`): version,
  system, screens, library counts, Bible list, backups, last 400 log lines;
  the home folder is shortened to `~`. Song words, settings and keys are
  never included. Saved where the operator chooses; never sent.
- Undo after removing a schedule item (10 seconds, puts it back in place):
  `lib/removed-item.svelte.ts`.
- Long paths in messages wrap instead of running out of the dialog.

## Test results (latest)

| Check | Result |
| --- | --- |
| `cargo test --workspace` | 544+ passed, 0 failed (new: 5 sw-db backup, 8 desktop backups, 2 schedule import, 2 sw-files limits, 1+1 server origin, 2 troubleshooting) |
| clippy / rustfmt / Biome | clean |
| svelte-check | 0 errors |
| vitest | renderer 47; desktop 75 (new: backups 5, file names 2, undo 3) |
| i18n | 9 Indian languages 100% (1033 keys); fr 98%; tw 95% |

### Verified in the real app (Linux release build, virtual screen, Tamil interface)
- A library with a damaged page was moved aside and the backup restored
  at start-up; the song list showed the restored song; the notice appeared.
- Back Up Now added a backup to the list.
- Restore → confirmation → app restarted itself → the library matched the
  backup, the previous library was kept as `before-restore-…`, the
  "Backup restored" notice appeared.
- Help › Save Troubleshooting Report… is in the menu (Tamil label), the
  save dialog opens from the operator window (after the capability
  change), and the report lists version, system, screens, 16 Bibles,
  backups and the log, with the home folder shown as `~` (checked: the
  real home path appears 0 times).
- Removing a schedule item with Delete shows "“நன்றி நன்றி” நீக்கப்பட்டது.
  [Undo]"; Undo put the song back.

### Measured
- `PRAGMA quick_check` on a 210 MB library (bundled Bibles): 0.9 s.
- `VACUUM INTO` copy of the same: 0.5 s; copy is 209 MB.

## Security findings left open

| Finding | Why open / what to do |
| --- | --- |
| Workflow actions pinned to moving tags (`@v4`, `tauri-action@v0`) | This session may only read the Aradhana repository, so it could not look up the commit SHAs. Steps: for each `uses:` in `.github/workflows/*.yml` and `.github/actions/setup`, replace the tag with the full commit SHA of that release and keep the tag as a comment (`uses: actions/checkout@<sha> # v4.x.y`); then add `.github/dependabot.yml` with the `github-actions` ecosystem so updates come as pull requests. Free. |
| Phone service listens on all interfaces over plain HTTP; tokens in URLs | Needs testing with real phones on church Wi-Fi before changing (binding only to private addresses, token in the first WebSocket message). |
| Events reach every phone whatever its role | Pending (plan 1.15). |
| Ten wrong pairing codes cancel the code | **Accepted**: per-address counting would let an attacker rotate addresses and guess more. The worst case is the operator pressing "Connect a Phone" again. |
| `img-src`/`media-src` allow any `http:` | Needed for a joined computer's media; could be narrowed later. |
| `cargo audit` | Not installed here; `pnpm audit --prod` found nothing. Add `cargo audit` to CI (free) when convenient. |

## Manual verification needed (hardware or people)

- Windows and macOS: backups folder, restore and restart (only Linux was
  tested here). Recovery uses the same code on all three.
- Phone remote and OBS browser source still connect after the Origin
  check (a test simulates both; a real phone has not been tried).
- Checksums job: runs on the next tag push.
- Translations of the new words (backups, troubleshooting, undo) in the
  nine Indian languages and French were machine-drafted and need a
  native speaker's check.

## Maintainer actions (credentials)

1. Update signing key: `pnpm tauri signer generate -w aradhana.key`; add
   `TAURI_SIGNING_PRIVATE_KEY` (and its password) as Actions secrets; put
   the public key in `apps/desktop/src-tauri/tauri.conf.json` →
   `plugins.updater.pubkey` (it is still SimpleWorship's). Until then,
   releases ship without in-app updates, as 0.9.1 did.
2. Optional code signing (Windows Trusted Signing, Apple notarisation):
   secrets listed in `docs/releasing.md`. Nothing here claims a signature.

## Next actions

1. Maintainer: review the branch (a pull request when you want one) and
   merge; then the next tag runs the checksums job.
2. Plan 1.15 (role-filtered events), 1.18 (third-party notices file).
3. Phase 2.1: phonetic song search ("Nandri Yesuve" finds Tamil-script
   songs) via a Latin-transliteration FTS index.
