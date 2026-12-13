<!--
  @component
  Get More Bibles: eBible.org's translations that may be shared freely, to
  search and download into the library (see `src-tauri/src/bible_catalog.rs`).

  The operator picks a language (one language, every language of India, or
  all of them); it opens on the one chosen last time, else the interface
  language's. Whole Bibles are shown unless the operator asks for New
  Testaments and portions too, and every Bible of one language can be
  downloaded at once. Without
  internet the list kept from before is shown, marked as possibly out of
  date. A download shows its progress, then becomes "Installed".
-->
<script lang="ts">
  import type {
    BibleCatalog,
    BibleDownload,
    CatalogBible,
    Coverage,
  } from "@simpleworship/protocol";
  import { Button, Dialog } from "@simpleworship/ui";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { bibleCatalog, installCatalogBible } from "../../lib/api.ts";
  import {
    type CatalogLanguage,
    inLanguage,
    type LanguageChoice,
    languageLabel,
    languagesOf,
    startingLanguage,
  } from "../../lib/bible-languages.ts";
  import { engine } from "../../lib/engine.svelte.ts";
  import { i18n, type MessageKey, t } from "../../lib/i18n/i18n.svelte.ts";

  interface Props {
    onclose: () => void;
  }

  let { onclose }: Props = $props();

  /** Must match `DOWNLOAD_EVENT` in `src-tauri/src/bible_catalog.rs`. */
  const DOWNLOAD_EVENT = "bibles://download";

  /** Where the language chosen last time is kept. */
  const LANGUAGE_KEY = "aradhana.bibleLanguage";

  const COVERAGE: Record<Coverage, MessageKey> = {
    bible: "catalog.coverageBible",
    newTestament: "catalog.coverageNewTestament",
    oldTestament: "catalog.coverageOldTestament",
    portions: "catalog.coveragePortions",
  };

  let catalog: BibleCatalog | null = $state.raw(null);
  let loading = $state(true);
  let problem: string | null = $state(null);
  let query = $state("");
  let wholeOnly = $state(true);
  let language: LanguageChoice = $state("all");
  /** Set once the list has loaded and `language` has been chosen from it. */
  let languageChosen = false;
  /** Downloading every Bible of a language, one after another. */
  let installingAll = $state(false);
  /** Asking before downloading more than `CONFIRM_ABOVE` Bibles at once. */
  let confirmingAll = $state(false);
  const CONFIRM_ABOVE = 3;
  /** Downloads in progress: progress from 0 to 1, by id. */
  let downloads: Record<string, number> = $state({});

  async function load(refresh: boolean) {
    loading = true;
    problem = null;
    try {
      catalog = await bibleCatalog(refresh);
      if (!languageChosen) {
        language = startingLanguage(catalog.bibles, i18n.language, remembered());
        languageChosen = true;
      }
    } catch (error) {
      problem = error instanceof Error ? error.message : String(error);
    } finally {
      loading = false;
    }
  }

  onMount(() => {
    void load(false);
    const stop = listen<BibleDownload>(DOWNLOAD_EVENT, ({ payload }) => {
      if (payload.id in downloads) downloads[payload.id] = payload.progress;
    });
    return () => void stop.then((unlisten) => unlisten());
  });

  function remembered(): string | null {
    try {
      return localStorage.getItem(LANGUAGE_KEY);
    } catch {
      return null;
    }
  }

  function choose(choice: LanguageChoice) {
    language = choice;
    confirmingAll = false;
    try {
      localStorage.setItem(LANGUAGE_KEY, choice);
    } catch {
      // Not kept: it opens on the interface language next time.
    }
  }

  /** Everything a search can match: names, title, languages and id. */
  function searchable(bible: CatalogBible): string {
    return [bible.name, bible.title, bible.language, bible.languageEnglish, bible.id]
      .join(" ")
      .toLowerCase();
  }

  /** The Bibles "whole Bibles only" lets through, in the catalogue's order. */
  const covered = $derived.by(() => {
    if (!catalog) return [];
    return catalog.bibles.filter((bible) => !wholeOnly || bible.coverage === "bible");
  });

  /** The languages to choose from (and the chosen one even if it has none now). */
  const languages = $derived.by(() => {
    const listed = languagesOf(covered);
    if (language !== "all" && language !== "india" && catalog) {
      if (!listed.some((one) => one.code === language)) {
        const chosen = languagesOf(catalog.bibles).find((one) => one.code === language);
        if (chosen) listed.push({ ...chosen, count: 0 });
      }
    }
    return listed;
  });
  const indian = $derived(languages.filter((one) => one.inIndia));
  const others = $derived(languages.filter((one) => !one.inIndia));
  const indianCount = $derived(indian.reduce((sum, one) => sum + one.count, 0));

  /** What the language, search and "whole Bibles only" let through. */
  const shown = $derived.by(() => {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    return covered.filter(
      (bible) =>
        inLanguage(bible, language) && words.every((word) => searchable(bible).includes(word)),
    );
  });

  /** Of one chosen language, the shown Bibles not yet installed or downloading. */
  const missing = $derived(
    language === "all" || language === "india"
      ? []
      : shown.filter((bible) => !bible.installed && downloads[bible.id] === undefined),
  );

  /** Asks first when that is many downloads, else starts them. */
  function askOrInstallAll() {
    if (missing.length > CONFIRM_ABOVE) confirmingAll = true;
    else void installAll();
  }

  async function installAll() {
    confirmingAll = false;
    installingAll = true;
    try {
      // The list shrinks as each one installs, so go through a copy.
      for (const bible of [...missing]) await install(bible);
    } finally {
      installingAll = false;
    }
  }

  function optionLabel(one: CatalogLanguage): string {
    return `${languageLabel(one)} (${one.count})`;
  }

  async function install(bible: CatalogBible) {
    downloads[bible.id] = 0;
    try {
      await installCatalogBible(bible.id);
      if (catalog) {
        catalog = {
          ...catalog,
          bibles: catalog.bibles.map((other) =>
            other.id === bible.id ? { ...other, installed: true } : other,
          ),
        };
      }
    } catch (error) {
      engine.showError(error);
    } finally {
      delete downloads[bible.id];
    }
  }

  /** "Akuapem Twi · Twi", or just "English" when both names are the same. */
  function languageOf(bible: CatalogBible): string {
    return languageLabel({ name: bible.language, english: bible.languageEnglish });
  }
</script>

<Dialog title={t("catalog.title")} {onclose}>
  <div class="toolbar">
    <label class="option">
      {t("catalog.language")}
      <select
        class="language"
        value={language}
        onchange={(event) => choose(event.currentTarget.value)}
        disabled={!catalog}
      >
        <option value="all">{t("catalog.allLanguages")} ({covered.length})</option>
        {#if indian.length > 0}
          <option value="india">{t("catalog.allIndia")} ({indianCount})</option>
          <optgroup label={t("catalog.groupIndia")}>
            {#each indian as one (one.code)}
              <option value={one.code}>{optionLabel(one)}</option>
            {/each}
          </optgroup>
        {/if}
        <optgroup label={t("catalog.groupOther")}>
          {#each others as one (one.code)}
            <option value={one.code}>{optionLabel(one)}</option>
          {/each}
        </optgroup>
      </select>
    </label>
    <input
      type="search"
      class="search"
      bind:value={query}
      placeholder={t("catalog.search")}
      aria-label={t("catalog.search")}
    >
    <label class="option">
      <input type="checkbox" bind:checked={wholeOnly}>
      {t("catalog.wholeOnly")}
    </label>
    <span class="spacer"></span>
    <Button disabled={loading} onclick={() => load(true)}>{t("catalog.refresh")}</Button>
  </div>

  {#if catalog?.offline}
    <p class="notice">{t("catalog.offline")}</p>
  {/if}

  {#if missing.length > 1 || (installingAll && missing.length > 0)}
    <div class="all">
      {#if confirmingAll}
        <span>{t("catalog.installAllConfirm", { count: missing.length })}</span>
        <Button variant="primary" onclick={installAll}>
          {t("catalog.installAll", { count: missing.length })}
        </Button>
        <Button onclick={() => (confirmingAll = false)}>{t("common.cancel")}</Button>
      {:else}
        <Button disabled={installingAll} onclick={askOrInstallAll}>
          {t("catalog.installAll", { count: missing.length })}
        </Button>
      {/if}
    </div>
  {/if}

  {#if !catalog}
    <p class="hint">{loading ? t("catalog.loading") : problem}</p>
  {:else}
    <ul class="list" aria-label={t("catalog.title")}>
      {#each shown as bible (bible.id)}
        {@const progress = downloads[bible.id]}
        <li>
          <div class="about" dir={bible.rightToLeft ? "rtl" : null}>
            <div class="name">{bible.name}</div>
            <div class="meta">
              {languageOf(bible)}
              · {t(COVERAGE[bible.coverage])} · {bible.abbreviation}
            </div>
            {#if bible.copyright}
              <div class="copyright" title={bible.copyright}>{bible.copyright}</div>
            {/if}
          </div>
          {#if bible.installed}
            <span class="installed">✓ {t("catalog.installed")}</span>
          {:else if progress !== undefined}
            <span class="progress">
              {progress >= 1
                ? t("catalog.adding")
                : t("catalog.downloading", { percent: Math.round(progress * 100) })}
            </span>
          {:else}
            <Button onclick={() => install(bible)}>{t("catalog.install")}</Button>
          {/if}
        </li>
      {:else}
        <li class="hint">{t("catalog.nothing")}</li>
      {/each}
    </ul>
  {/if}

  <p class="licence">{t("catalog.licence")}</p>

  {#snippet actions()}
    <Button variant="primary" onclick={onclose}>{t("common.done")}</Button>
  {/snippet}
</Dialog>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sw-space-3);
    margin-bottom: var(--sw-space-3);
  }

  .search {
    width: 240px;
  }

  .language {
    max-width: 300px;
  }

  .all {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sw-space-2);
    margin: 0 0 var(--sw-space-3);
  }

  .option {
    display: inline-flex;
    align-items: center;
    gap: var(--sw-space-1);
  }

  .spacer {
    flex: 1;
  }

  .notice {
    margin: 0 0 var(--sw-space-3);
    color: var(--sw-text-muted);
  }

  .list {
    list-style: none;
    margin: 0;
    padding: 0;
    max-height: 55vh;
    overflow-y: auto;
    border-top: 1px solid var(--sw-border);
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--sw-space-3);
    padding: var(--sw-space-2) var(--sw-space-1);
    border-bottom: 1px solid var(--sw-border);
  }

  .about {
    flex: 1;
    min-width: 0;
  }

  .name {
    font-weight: 600;
  }

  .meta,
  .copyright {
    font-size: var(--sw-font-size-small);
    color: var(--sw-text-muted);
  }

  .copyright {
    color: var(--sw-text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .installed {
    color: var(--sw-text-muted);
    white-space: nowrap;
  }

  .progress {
    color: var(--sw-text-muted);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .hint {
    color: var(--sw-text-faint);
  }

  .licence {
    margin: var(--sw-space-3) 0 0;
    color: var(--sw-text-muted);
    line-height: 1.5;
  }
</style>
