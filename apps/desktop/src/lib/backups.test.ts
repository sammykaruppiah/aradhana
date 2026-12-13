// Restoring a backup restarts Aradhana: never while something is live,
// never without asking, and only after the backup was staged.
import { beforeEach, describe, expect, it, vi } from "vitest";

const state = { live: null as unknown, answer: "restore", stageFails: false };
const calls: string[] = [];

vi.mock("./api.ts", () => ({
  restoreBackup: (choice: unknown) => {
    calls.push(`stage ${JSON.stringify(choice)}`);
    return state.stageFails ? Promise.reject(new Error("not a library")) : Promise.resolve();
  },
  backupsStartupNotice: () => Promise.resolve(null),
}));
vi.mock("./engine.svelte.ts", () => ({
  engine: {
    get live() {
      return state.live;
    },
    showError: () => calls.push("error"),
  },
}));
vi.mock("./prompts.svelte.ts", () => ({
  prompts: {
    ask: (prompt: { title: string }) => {
      calls.push(`ask ${prompt.title}`);
      return Promise.resolve(state.answer);
    },
  },
}));
vi.mock("./i18n/i18n.svelte.ts", () => ({ t: (key: string) => key }));
vi.mock("@tauri-apps/plugin-process", () => ({
  relaunch: () => {
    calls.push("relaunch");
    return Promise.resolve();
  },
}));

const { restore, noticeMessage } = await import("./backups.svelte.ts");

beforeEach(() => {
  calls.length = 0;
  state.live = null;
  state.answer = "restore";
  state.stageFails = false;
});

describe("restoring a backup", () => {
  it("stages it and restarts after asking", async () => {
    expect(await restore({ name: "daily-2026-12-13.sqlite" })).toBe(true);
    expect(calls).toEqual([
      "ask backups.restoreTitle",
      'stage {"name":"daily-2026-12-13.sqlite"}',
      "relaunch",
    ]);
  });

  it("does nothing while something is live", async () => {
    state.live = { item: 1 };
    expect(await restore({ path: "/usb/library.sqlite" })).toBe(false);
    expect(calls).toEqual(["ask backups.liveTitle"]);
  });

  it("does nothing when the operator cancels", async () => {
    state.answer = "cancel";
    expect(await restore({ name: "manual-x.sqlite" })).toBe(false);
    expect(calls).toEqual(["ask backups.restoreTitle"]);
  });

  it("does not restart when the file can't be staged", async () => {
    state.stageFails = true;
    expect(await restore({ path: "/usb/notes.txt" })).toBe(false);
    expect(calls).toEqual(["ask backups.restoreTitle", 'stage {"path":"/usb/notes.txt"}', "error"]);
  });
});

describe("the start-up notice", () => {
  it("has a message for every kind", () => {
    for (const notice of [
      { kind: "recovered", backup: "daily-1.sqlite", kept: "/data/library.sqlite.damaged-1" },
      { kind: "restored", backup: "manual-1.sqlite" },
      { kind: "restoreFailed", reason: "damaged" },
    ] as const) {
      const { title, message } = noticeMessage(notice);
      expect(title).toMatch(/^backups\./);
      expect(message).toMatch(/^backups\./);
    }
  });
});
