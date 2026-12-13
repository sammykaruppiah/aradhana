<!--
  @component
  Create or edit a song. Song details and lyrics are on the left; on the
  right, a live preview shows how the lyrics will be split into slides.

  ⌘/Ctrl+S saves, Escape cancels.

  Lyrics in the scripts of India can also be shown in English letters
  (நன்றி as "Nandri"): under each line, or instead of it. Copy into Lyrics
  writes them into the lyrics, so the spelling can be corrected by hand.

  Lyrics pasted from a website into the empty lyrics box are set out as
  slides at once (Undo gives back the text as pasted), and Set Out as
  Slides does the same for the lyrics already there: the site's own text
  goes, verses and the chorus get their names, a chorus written out again
  goes into the order, and long verses are split into even slides.

  With the assistant on, Tidy Lyrics sets out pasted lyrics in sections
  (with Undo), and Translate makes a new song in another language from
  this one, as a draft to correct; the original song is not changed.
-->
<script lang="ts">
  import type { Presentation, Song, TranslateTo, Transliteration } from "@simpleworship/protocol";
  import { ScaledCanvas, SlideView } from "@simpleworship/renderer";
  import { Button, Dialog } from "@simpleworship/ui";
  import { untrack } from "svelte";
  import {
    newSong,
    saveSong,
    songPresentation,
    tidyPastedLyrics,
    transliterateLyrics,
    transposeChords,
  } from "../../lib/api.ts";
  import { assistant } from "../../lib/assistant.svelte.ts";
  import { engine } from "../../lib/engine.svelte.ts";
  import { frameAt } from "../../lib/frames.ts";
  import { t } from "../../lib/i18n/i18n.svelte.ts";
  import { overrideMenuItem } from "../../lib/menu.ts";
  import { withModifier } from "../../lib/platform.ts";

  interface Props {
    /** The song to edit. A song with `createdAt === 0` is new. */
    song: Song;
    /** The text the song was made from, when it was pasted into the song
     *  list: the lyrics are already set out, and Undo gives this back. */
    pasted?: string | null;
    /** Start in the lyrics box instead of the title. */
    focusLyrics?: boolean;
    onsave: (saved: Song) => void;
    oncancel: () => void;
  }

  let { song, pasted = null, focusLyrics = false, onsave, oncancel }: Props = $props();

  /** Wait this long after the last keystroke before re-splitting the slides. */
  const PREVIEW_DELAY_MS = 250;

  // The editor works on a copy, so Cancel really discards the changes.
  // `untrack` makes it explicit that the copy is taken once, when the
  // editor opens, and does not follow later changes to the `song` prop.
  let draft: Song = $state(untrack(() => ({ ...song })));
  let slides: Presentation | null = $state(null);
  let saving = $state(false);
  let error: string | null = $state(null);

  let isNew = $state(untrack(() => song.createdAt === 0));
  /** The lyrics before Tidy Lyrics, for Undo. */
  let beforeTidy: string | null = $state(null);
  /** The song this one was translated from, if it was. */
  let translatedFrom: string | null = $state(null);

  /** The lyrics before Copy into Lyrics, for Undo. */
  let beforeCopy: string | null = $state(null);
  /** Whether the lyrics have any letters of the scripts of India. */
  const hasIndianScript = $derived(/[\u0900-\u0D7F]/.test(draft.lyrics));

  /** The lyrics and order before Set Out as Slides, for Undo. */
  let beforeSetOut: { lyrics: string; arrangement: string; chords: string } | null = $state(
    untrack(() => (pasted ? { lyrics: pasted, arrangement: "", chords: "" } : null)),
  );

  let titleInput: HTMLInputElement;
  let lyricsInput: HTMLTextAreaElement;

  // Put the cursor in the title field (or the lyrics) as soon as the editor opens.
  $effect(() => {
    if (untrack(() => focusLyrics)) lyricsInput.focus();
    else titleInput.focus();
  });

  /** Sets out `text` (pasted, or the lyrics as they are) as slides, and
   *  fills in any song details found in it that are still empty. */
  async function setOut(text: string, replacesOrder: boolean) {
    error = null;
    try {
      const tidied = await tidyPastedLyrics(text);
      beforeSetOut = { lyrics: text, arrangement: draft.arrangement, chords: draft.chords };
      draft.lyrics = tidied.lyrics;
      // Chords in the paste go to the chord sheet, not the screens.
      draft.chords = tidied.chords || draft.chords;
      draft.arrangement = replacesOrder
        ? tidied.arrangement
        : tidied.arrangement || draft.arrangement;
      draft.title ||= tidied.title;
      draft.author ||= tidied.author;
      draft.copyright ||= tidied.copyright;
      draft.ccliNumber ||= tidied.ccliNumber;
    } catch (failure) {
      error = String(failure);
    }
  }

  function undoSetOut() {
    if (beforeSetOut === null) return;
    draft.lyrics = beforeSetOut.lyrics;
    draft.arrangement = beforeSetOut.arrangement;
    draft.chords = beforeSetOut.chords;
    beforeSetOut = null;
  }

  /** Lyrics pasted in place of all of the lyrics are set out at once; a
   *  line or two pasted into the lyrics goes in as it is. */
  function handleLyricsPaste(event: ClipboardEvent) {
    const text = event.clipboardData?.getData("text/plain") ?? "";
    const area = event.currentTarget as HTMLTextAreaElement;
    const replacesAll =
      !draft.lyrics.trim() ||
      (area.selectionStart === 0 && area.selectionEnd === area.value.length);
    const lines = text.split("\n").filter((line) => line.trim()).length;
    if (!replacesAll || lines < 2) return;
    event.preventDefault();
    void setOut(text, true);
  }

  /** Whether the Chords box starts open: when the song has chords. */
  const chordsOpenAtStart = untrack(() => song.chords.trim() !== "");

  // Re-split the lyrics into slides as the operator types.
  $effect(() => {
    const snapshot = $state.snapshot(draft);
    const timer = setTimeout(async () => {
      try {
        slides = await songPresentation(snapshot);
      } catch {
        // The preview is a convenience; saving reports real problems.
      }
    }, PREVIEW_DELAY_MS);
    return () => clearTimeout(timer);
  });

  /** Moves every chord in the chord sheet up or down a semitone. */
  async function transpose(steps: number) {
    error = null;
    try {
      draft.chords = await transposeChords(draft.chords, steps);
    } catch (failure) {
      error = String(failure);
    }
  }

  /** Tidy Lyrics: sets out the lyrics in sections, and fills in any song
   *  details found in them that are still empty. */
  async function tidy() {
    error = null;
    try {
      const tidied = await assistant.tidyLyrics(draft.lyrics);
      beforeTidy = draft.lyrics;
      draft.lyrics = tidied.lyrics;
      draft.arrangement ||= tidied.arrangement;
      draft.title ||= tidied.title;
      draft.author ||= tidied.author;
      draft.copyright ||= tidied.copyright;
      draft.ccliNumber ||= tidied.ccliNumber;
    } catch (failure) {
      error = String(failure);
    }
  }

  function undoTidy() {
    if (beforeTidy === null) return;
    draft.lyrics = beforeTidy;
    beforeTidy = null;
  }

  /** Translate: this editor becomes a new song in that language. */
  async function translate(language: TranslateTo) {
    error = null;
    try {
      const translated = await assistant.translate(draft.title, draft.lyrics, language);
      translatedFrom = draft.title;
      const fresh = newSong();
      draft = {
        ...draft,
        id: fresh.id,
        createdAt: 0,
        updatedAt: 0,
        title: translated.title,
        lyrics: translated.lyrics,
      };
      isNew = true;
      beforeTidy = null;
    } catch (failure) {
      error = String(failure);
    }
  }

  /** Copy into Lyrics: writes the English letters into the lyrics (under
   *  each line, or instead of it, as chosen; under each line if Off), and
   *  turns the automatic English letters off, as they are now in the text. */
  async function copyTransliteration() {
    error = null;
    const mode: Transliteration = draft.transliteration === "off" ? "below" : draft.transliteration;
    try {
      const written = await transliterateLyrics(draft.lyrics, mode);
      beforeCopy = draft.lyrics;
      draft.lyrics = written;
      draft.transliteration = "off";
    } catch (failure) {
      error = String(failure);
    }
  }

  function undoCopy() {
    if (beforeCopy === null) return;
    draft.lyrics = beforeCopy;
    beforeCopy = null;
  }

  async function save() {
    if (!draft.title.trim()) {
      error = t("song.needsTitle");
      return;
    }
    saving = true;
    error = null;
    try {
      onsave(await saveSong($state.snapshot(draft)));
    } catch (failure) {
      error = String(failure);
    } finally {
      saving = false;
    }
  }

  // ⌘/Ctrl+S is the File menu's "Save Schedule" shortcut, and the menu
  // receives it before the page does. While the editor is open, the same
  // shortcut saves the song instead.
  $effect(() => overrideMenuItem("schedule-save", save));
</script>

<Dialog
  title={isNew ? t("song.newTitle") : t("song.editTitle", { title: draft.title })}
  onclose={oncancel}
>
  <div class="editor">
    <div class="form">
      <label class="wide">
        {t("song.title")}
        <input bind:this={titleInput} bind:value={draft.title}>
      </label>
      <label>
        {t("song.author")}
        <input bind:value={draft.author}>
      </label>
      <label>
        {t("song.ccli")}
        <input bind:value={draft.ccliNumber} inputmode="numeric">
      </label>
      <label class="wide">
        {t("song.copyright")}
        <input bind:value={draft.copyright} placeholder={t("song.copyrightPlaceholder")}>
      </label>
      <label class="wide">
        {t("song.lyrics")}
        <textarea
          bind:this={lyricsInput}
          bind:value={draft.lyrics}
          onpaste={handleLyricsPaste}
          placeholder={t("song.lyricsPlaceholder", { shortcut: withModifier("V") })}
          spellcheck="true"
        ></textarea>
      </label>
      <div class="set-out wide">
        <p>{beforeSetOut !== null ? t("song.setOutDone") : t("song.setOutHint")}</p>
        {#if beforeSetOut !== null}
          <Button onclick={undoSetOut}>{t("common.undo")}</Button>
        {/if}
        <Button disabled={!draft.lyrics.trim()} onclick={() => setOut(draft.lyrics, false)}>
          {t("song.setOut")}
        </Button>
      </div>
      <div class="help wide">
        <p>
          {#if translatedFrom}
            {t("assistant.translatedFrom", { title: translatedFrom })}
          {:else}
            {t("song.help")}
          {/if}
        </p>
        {#if assistant.ready}
          <div class="assist">
            {#if beforeTidy !== null}
              <Button onclick={undoTidy}>{t("common.undo")}</Button>
            {/if}
            <Button disabled={assistant.busy || !draft.lyrics.trim()} onclick={tidy}>
              {assistant.busy ? t("assistant.thinking") : t("assistant.tidy")}
            </Button>
            <select
              aria-label={t("assistant.translate")}
              disabled={assistant.busy || !draft.lyrics.trim()}
              value=""
              onchange={(e) => {
                const language = e.currentTarget.value as TranslateTo;
                e.currentTarget.value = "";
                if (language) void translate(language);
              }}
            >
              <option value="" disabled>{t("assistant.translate")}</option>
              <option value="twi">Twi</option>
              <option value="french">Français</option>
              <option value="english">English</option>
            </select>
          </div>
        {/if}
      </div>
      {#if hasIndianScript || beforeCopy !== null}
        <div class="letters wide">
          <label>
            {t("song.transliteration")}
            <select bind:value={draft.transliteration}>
              <option value="off">{t("song.transliterationOff")}</option>
              <option value="below">{t("song.transliterationBelow")}</option>
              <option value="instead">{t("song.transliterationInstead")}</option>
            </select>
          </label>
          <p>{t("song.transliterationHelp")}</p>
          {#if beforeCopy !== null}
            <Button onclick={undoCopy}>{t("common.undo")}</Button>
          {/if}
          <Button disabled={!hasIndianScript} onclick={copyTransliteration}>
            {t("song.transliterationCopy")}
          </Button>
        </div>
      {/if}
      <label>
        {t("song.order")}
        <input bind:value={draft.arrangement} placeholder="V1 C V2 C B C">
      </label>
      <label>
        {t("common.theme")}
        <select bind:value={draft.themeId}>
          <option value={null}>{t("song.defaultTheme")}</option>
          {#each engine.themes.themes as theme (theme.id)}
            <option value={theme.id}>{theme.theme.name}</option>
          {/each}
        </select>
      </label>
      <!-- Open when the editor opens on a song with chords; after that the
           operator opens and closes it (emptying the box must not close it). -->
      <details class="chords wide" open={chordsOpenAtStart}>
        <summary>{t("song.chords")}</summary>
        <p>{t("song.chordsHelp")}</p>
        <textarea
          bind:value={draft.chords}
          aria-label={t("song.chords")}
          placeholder={"G         D/F#      Em\nAmazing grace how sweet the sound"}
          spellcheck="false"
        ></textarea>
        <div class="transpose">
          <span>{t("song.transpose")}</span>
          <Button disabled={!draft.chords.trim()} onclick={() => transpose(-1)}>
            {t("song.transposeDown")}
          </Button>
          <Button disabled={!draft.chords.trim()} onclick={() => transpose(1)}>
            {t("song.transposeUp")}
          </Button>
        </div>
      </details>
    </div>

    <aside class="slides" aria-label={t("song.slidePreview")}>
      <h3>{t("common.slides", { count: slides?.slides.length ?? 0 })}</h3>
      {#if slides}
        {#each slides.slides as slide, index (index)}
          {@const frame = frameAt(slides, index)}
          {#if slide.startsSection && slide.section}
            <span class="section">{slide.section.name}</span>
          {/if}
          {#if frame}
            <ScaledCanvas><SlideView {frame} /></ScaledCanvas>
          {/if}
        {/each}
      {/if}
    </aside>
  </div>

  {#snippet actions()}
    {#if error}
      <span class="error" role="alert">{error}</span>
    {/if}
    <Button onclick={oncancel}>{t("common.cancel")}</Button>
    <Button variant="primary" disabled={saving} shortcut={withModifier("S")} onclick={save}
      >{t("common.save")}</Button
    >
  {/snippet}
</Dialog>

<style>
  .editor {
    display: grid;
    grid-template-columns: 1fr 280px;
    gap: var(--sw-space-4);
    height: min(70vh, 720px);
  }

  .form {
    display: grid;
    grid-template-columns: 1fr 1fr;
    grid-template-rows: repeat(3, auto) 1fr repeat(4, auto);
    gap: var(--sw-space-3);
    min-height: 0;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: var(--sw-space-1);
    color: var(--sw-text-muted);
  }

  .wide {
    grid-column: 1 / -1;
  }

  input,
  textarea {
    color: var(--sw-text);
  }

  textarea {
    flex: 1;
    min-height: 200px;
    resize: none;
    font-family: var(--sw-font-mono);
    line-height: 1.5;
  }

  .help {
    display: flex;
    align-items: center;
    gap: var(--sw-space-2);
    color: var(--sw-text-faint);
  }

  .help p {
    flex: 1;
    margin: 0;
  }

  .assist {
    display: flex;
    flex: none;
    gap: var(--sw-space-1);
  }

  .set-out {
    display: flex;
    align-items: center;
    gap: var(--sw-space-2);
  }

  .set-out p {
    flex: 1;
    margin: 0;
    color: var(--sw-text-faint);
    font-size: var(--sw-font-size-small);
  }

  .letters {
    display: flex;
    align-items: flex-end;
    gap: var(--sw-space-2);
  }

  .letters label {
    flex: none;
  }

  .letters p {
    flex: 1;
    margin: 0;
    color: var(--sw-text-faint);
    font-size: var(--sw-font-size-small);
  }

  /* A <details> box: its contents are laid out as blocks (WebKit does
     not lay out <details> as a flex box). */
  .chords summary {
    cursor: pointer;
    color: var(--sw-text-muted);
  }

  .chords p {
    margin: var(--sw-space-1) 0;
    color: var(--sw-text-faint);
    font-size: var(--sw-font-size-small);
  }

  .chords textarea {
    display: block;
    box-sizing: border-box;
    width: 100%;
    min-height: 180px;
    white-space: pre;
    overflow-x: auto;
  }

  .transpose {
    display: flex;
    align-items: center;
    gap: var(--sw-space-1);
    margin-top: var(--sw-space-1);
  }

  .slides {
    display: flex;
    flex-direction: column;
    gap: var(--sw-space-2);
    overflow-y: auto;
    padding-right: var(--sw-space-1);
  }

  /* Each slide keeps its 16:9 shape: in a scrolling column the pictures
     would otherwise shrink to fit, squashing the words. */
  .slides > :global(.viewport) {
    flex-shrink: 0;
    border-radius: var(--sw-radius-small);
  }

  h3 {
    margin: 0;
    font-size: var(--sw-font-size);
    color: var(--sw-text-muted);
  }

  .section {
    margin-top: var(--sw-space-2);
    font-weight: 600;
  }

  .error {
    color: var(--sw-live);
    margin-right: auto;
  }
</style>
