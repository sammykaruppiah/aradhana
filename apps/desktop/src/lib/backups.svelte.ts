/**
 * Backups of the library (Aradhana): the message after a recovery or a
 * restore at start-up, and restoring a backup (which restarts the app).
 *
 * The backups themselves are made by the desktop side (see
 * `src-tauri/src/backups.rs`): one a day, one before each upgrade, and
 * one whenever the operator asks.
 */

import type { StartupNotice } from "@simpleworship/protocol";
import { relaunch } from "@tauri-apps/plugin-process";
import { backupsStartupNotice, restoreBackup } from "./api.ts";
import { engine } from "./engine.svelte.ts";
import { t } from "./i18n/i18n.svelte.ts";
import { prompts } from "./prompts.svelte.ts";

/** The message for what happened at start-up. */
export function noticeMessage(notice: StartupNotice): { title: string; message: string } {
  switch (notice.kind) {
    case "recovered":
      return {
        title: t("backups.recoveredTitle"),
        message: t("backups.recoveredMessage", { backup: notice.backup, kept: notice.kept }),
      };
    case "restored":
      return {
        title: t("backups.restoredTitle"),
        message: t("backups.restoredMessage", { backup: notice.backup }),
      };
    case "restoreFailed":
      return {
        title: t("backups.restoreFailedTitle"),
        message: t("backups.restoreFailedMessage", { reason: notice.reason }),
      };
  }
}

/** Tells the operator, once, if the library was recovered or restored. */
export async function showStartupNotice(): Promise<void> {
  const notice = await backupsStartupNotice();
  if (!notice) return;
  const { title, message } = noticeMessage(notice);
  await prompts.ask({
    title,
    message,
    buttons: [{ id: "ok", label: t("common.ok"), variant: "primary" }],
    cancel: "ok",
  });
}

/**
 * Restores a backup after asking, then restarts Aradhana, which puts it
 * in place. Not while anything is live: the restart would clear the screens.
 * Resolves to whether it went ahead.
 */
export async function restore(choice: { name: string } | { path: string }): Promise<boolean> {
  if (engine.live) {
    await prompts.ask({
      title: t("backups.liveTitle"),
      message: t("backups.liveMessage"),
      buttons: [{ id: "ok", label: t("common.ok"), variant: "primary" }],
      cancel: "ok",
    });
    return false;
  }
  const answer = await prompts.ask({
    title: t("backups.restoreTitle"),
    message: t("backups.restoreMessage"),
    buttons: [
      { id: "cancel", label: t("common.cancel") },
      { id: "restore", label: t("backups.restoreAndRestart"), variant: "primary" },
    ],
    cancel: "cancel",
  });
  if (answer !== "restore") return false;
  try {
    await restoreBackup(choice);
  } catch (error) {
    engine.showError(error);
    return false;
  }
  await relaunch();
  return true;
}
