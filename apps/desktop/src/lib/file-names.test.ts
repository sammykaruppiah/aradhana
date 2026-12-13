import { describe, expect, it } from "vitest";
import { isPlainFileName } from "./file-names.ts";

describe("isPlainFileName", () => {
  it("accepts the names Aradhana gives media files", () => {
    expect(isPlainFileName("0192f3b4-7c1e-7d4a-9c2b-5e8f1a2b3c4d.jpg")).toBe(true);
    expect(isPlainFileName("sunrise.mp4")).toBe(true);
    expect(isPlainFileName("..hidden.jpg")).toBe(true);
  });

  it("refuses anything that could leave the media folder", () => {
    for (const name of [
      "",
      ".",
      "..",
      "../library.sqlite",
      "a/b.jpg",
      "a\\b.jpg",
      "C:x.jpg",
      "x\0.jpg",
    ]) {
      expect(isPlainFileName(name)).toBe(false);
    }
  });
});
