/**
 * Help › Save Troubleshooting Report… (Aradhana): saves a text file
 * describing this copy, its screens, library and recent log, for whoever
 * helps the church. It is only saved, never sent (see
 * `src-tauri/src/troubleshooting.rs`).
 */

import { save } from "@tauri-apps/plugin-dialog";
import { saveTroubleshootingReport } from "./api.ts";
import { engine } from "./engine.svelte.ts";
import { onMenuClick } from "./menu.ts";

/** Asks where, and saves the report there. */
export async function saveReport(): Promise<void> {
  const day = new Date().toISOString().slice(0, 10);
  const path = await save({
    defaultPath: `Aradhana report ${day}.txt`,
    filters: [{ name: "Text", extensions: ["txt"] }],
  });
  if (!path) return;
  try {
    await saveTroubleshootingReport(path);
  } catch (error) {
    engine.showError(error);
  }
}

/** Listens for the Help menu item. */
export function connectTroubleshooting(): Promise<() => void> {
  return onMenuClick((id) => {
    if (id === "help-troubleshoot") void saveReport();
  });
}
