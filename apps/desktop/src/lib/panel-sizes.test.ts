import { describe, expect, it } from "vitest";
import {
  clampLibraryHeight,
  clampPreviewShare,
  clampScheduleWidth,
  LIBRARY_HEIGHT,
  PREVIEW_SHARE,
  parseSizes,
  SCHEDULE_WIDTH,
  TOP_ROW_MIN,
} from "./panel-sizes.svelte.ts";

describe("panel sizes", () => {
  it("keeps the schedule between its narrowest and widest", () => {
    expect(clampScheduleWidth(20)).toBe(SCHEDULE_WIDTH.min);
    expect(clampScheduleWidth(300.4)).toBe(300);
    expect(clampScheduleWidth(5000)).toBe(SCHEDULE_WIDTH.max);
  });

  it("never lets Preview or Live take nearly all the space", () => {
    expect(clampPreviewShare(0)).toBe(PREVIEW_SHARE.min);
    expect(clampPreviewShare(0.6)).toBe(0.6);
    expect(clampPreviewShare(1)).toBe(PREVIEW_SHARE.max);
  });

  it("leaves Preview and Live room above the library", () => {
    expect(clampLibraryHeight(900, 800)).toBe(800 - TOP_ROW_MIN);
    expect(clampLibraryHeight(10, 800)).toBe(LIBRARY_HEIGHT.min);
    expect(clampLibraryHeight(300, 800)).toBe(300);
    // A tiny window still gives the library its smallest height.
    expect(clampLibraryHeight(300, 200)).toBe(LIBRARY_HEIGHT.min);
  });

  it("starts from the usual layout when nothing was saved", () => {
    expect(parseSizes(null)).toEqual({
      scheduleWidth: SCHEDULE_WIDTH.initial,
      previewShare: PREVIEW_SHARE.initial,
      libraryHeight: null,
    });
    expect(parseSizes("not json")).toEqual(parseSizes(null));
  });

  it("reads saved sizes, correcting any out of range", () => {
    expect(
      parseSizes(JSON.stringify({ scheduleWidth: 9999, previewShare: 0.4, libraryHeight: 50 })),
    ).toEqual({ scheduleWidth: SCHEDULE_WIDTH.max, previewShare: 0.4, libraryHeight: 160 });
    expect(parseSizes(JSON.stringify({ scheduleWidth: "wide", libraryHeight: null }))).toEqual(
      parseSizes(null),
    );
  });
});
