<!--
  @component
  Settings › Backups (Aradhana): the library's backups, with Back Up Now,
  Save a Copy… (to a USB stick or another folder), Restore… from a file,
  and restoring one of the list. A restore takes effect when Aradhana
  restarts, which it does straight away (see `lib/backups.svelte.ts`).
-->
<script lang="ts">
  import type { BackupInfo } from "@simpleworship/protocol";
  import { Button } from "@simpleworship/ui";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import { backUpNow, listBackups, openBackupsFolder, saveLibraryCopy } from "../lib/api.ts";
  import { restore } from "../lib/backups.svelte.ts";
  import { engine } from "../lib/engine.svelte.ts";
  import { i18n, t } from "../lib/i18n/i18n.svelte.ts";

  const FILTERS = [{ name: "Aradhana library", extensions: ["sqlite"] }];
  /** How many are listed before "Show all". */
  const SHOWN = 5;

  let backups: BackupInfo[] = $state([]);
  let busy = $state(false);
  let all = $state(false);
  /** Said after Back Up Now or Save a Copy. */
  let done = $state("");

  const shown = $derived(all ? backups : backups.slice(0, SHOWN));

  onMount(() => {
    void refresh();
  });

  async function refresh() {
    backups = await listBackups().catch(() => []);
  }

  async function run(action: () => Promise<string>) {
    busy = true;
    done = "";
    try {
      done = await action();
      await refresh();
    } catch (error) {
      engine.showError(error);
    } finally {
      busy = false;
    }
  }

  const backUp = () =>
    run(async () => {
      await backUpNow();
      return t("backups.made");
    });

  async function saveCopy() {
    const day = new Date().toISOString().slice(0, 10);
    const path = await save({ defaultPath: `Aradhana library ${day}.sqlite`, filters: FILTERS });
    if (path) await run(() => saveLibraryCopy(path).then(() => t("backups.saved")));
  }

  async function restoreFromFile() {
    const path = await open({ multiple: false, filters: FILTERS });
    if (typeof path === "string") await restore({ path });
  }

  function kindName(kind: string): string {
    switch (kind) {
      case "daily":
        return t("backups.kindDaily");
      case "beforeUpgrade":
        return t("backups.kindUpgrade");
      case "beforeRestore":
        return t("backups.kindRestore");
      default:
        return t("backups.kindManual");
    }
  }

  function when(made: number): string {
    return new Date(made).toLocaleString(i18n.language, {
      dateStyle: "medium",
      timeStyle: "short",
    });
  }

  function size(bytes: number): string {
    return `${(bytes / 1_048_576).toLocaleString(i18n.language, { maximumFractionDigits: 1 })} MB`;
  }
</script>

<p class="hint">{t("backups.hint")}</p>
<div class="actions">
  <Button variant="primary" disabled={busy} onclick={backUp}>{t("backups.backUpNow")}</Button>
  <Button disabled={busy} onclick={saveCopy}>{t("backups.saveCopy")}</Button>
  <Button disabled={busy} onclick={restoreFromFile}>{t("backups.restoreFile")}</Button>
  <Button onclick={() => openBackupsFolder().catch((error) => engine.showError(error))}>
    {t("backups.openFolder")}
  </Button>
</div>
{#if done}
  <p class="done" role="status">{done}</p>
{/if}

{#if backups.length === 0}
  <p class="hint">{t("backups.none")}</p>
{:else}
  <ul class="list">
    {#each shown as backup (backup.name)}
      <li>
        <span class="when">{when(backup.made)}</span>
        <span class="kind">{kindName(backup.kind)}</span>
        <span class="size">{size(backup.bytes)}</span>
        <Button disabled={busy} onclick={() => restore({ name: backup.name })}>
          {t("backups.restore")}
        </Button>
      </li>
    {/each}
  </ul>
  {#if backups.length > SHOWN && !all}
    <Button onclick={() => (all = true)}>{t("backups.showAll", { count: backups.length })}</Button>
  {/if}
{/if}

<style>
  .hint {
    margin: 0 0 var(--sw-space-2);
    color: var(--sw-text-faint);
    font-size: var(--sw-font-size-small);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sw-space-2);
    margin-bottom: var(--sw-space-2);
  }

  .done {
    margin: 0 0 var(--sw-space-2);
    color: var(--sw-text-muted);
  }

  .list {
    margin: 0 0 var(--sw-space-2);
    padding: 0;
    list-style: none;
    max-width: 560px;
  }

  .list li {
    display: flex;
    align-items: center;
    gap: var(--sw-space-2);
    padding: var(--sw-space-1) 0;
    border-bottom: 1px solid var(--sw-border, rgba(127, 127, 127, 0.2));
  }

  .when {
    flex: 1;
  }

  .kind,
  .size {
    color: var(--sw-text-muted);
    font-size: var(--sw-font-size-small);
  }
</style>
