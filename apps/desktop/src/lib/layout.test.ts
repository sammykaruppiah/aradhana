import { beforeEach, describe, expect, it, vi } from "vitest";

// Tests run without a browser: a small stand-in for localStorage.
const saved = new Map<string, string>();
vi.stubGlobal("localStorage", {
  getItem: (key: string) => saved.get(key) ?? null,
  setItem: (key: string, value: string) => saved.set(key, value),
  removeItem: (key: string) => saved.delete(key),
  clear: () => saved.clear(),
});

const { layout } = await import("./layout.svelte.ts");

describe("the simple layout", () => {
  beforeEach(() => {
    localStorage.clear();
    layout.choose(false);
  });

  it("offers everything until it is switched on", () => {
    expect(layout.showsPanel("transitions")).toBe(true);
    expect(layout.showsTab("themes")).toBe(true);
  });

  it("keeps only what a service needs", () => {
    layout.choose(true);
    expect(layout.showsPanel("screens")).toBe(true);
    expect(layout.showsPanel("alerts")).toBe(true);
    expect(layout.showsPanel("lowerThirds")).toBe(false);
    expect(layout.showsPanel("stream")).toBe(false);
    expect(layout.showsTab("songs")).toBe(true);
    expect(layout.showsTab("scripture")).toBe(true);
    expect(layout.showsTab("presentations")).toBe(false);
  });

  it("is remembered on this computer", () => {
    layout.choose(true);
    expect(localStorage.getItem("aradhana.simpleLayout")).toBe("1");
    layout.choose(false);
    expect(localStorage.getItem("aradhana.simpleLayout")).toBeNull();
  });
});
