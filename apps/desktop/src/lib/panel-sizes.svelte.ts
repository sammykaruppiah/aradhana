/**
 * The sizes of the operator window's panels, which the operator drags:
 * the schedule's width, how Preview and Live share the space beside it,
 * and the library's height. Remembered on this computer (a convenience
 * only: without storage the defaults are used). Double-clicking a divider
 * puts that size back.
 */

/** The schedule column's width, in pixels. */
export const SCHEDULE_WIDTH = { initial: 240, min: 160, max: 520 } as const;
/** Preview's share of the space beside the schedule (Live has the rest). */
export const PREVIEW_SHARE = { initial: 0.5, min: 0.25, max: 0.75 } as const;
/**
 * The library's height, in pixels. `null` is the initial size: a third of
 * the window, at least 220 pixels. The top row (Preview and Live) always
 * keeps `TOP_ROW_MIN` pixels, however tall the library is dragged.
 */
export const LIBRARY_HEIGHT = { min: 160 } as const;
export const TOP_ROW_MIN = 220;

export interface PanelSizes {
  scheduleWidth: number;
  previewShare: number;
  libraryHeight: number | null;
}

const STORAGE_KEY = "aradhana.panelSizes";

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function clampScheduleWidth(width: number): number {
  return Math.round(clamp(width, SCHEDULE_WIDTH.min, SCHEDULE_WIDTH.max));
}

export function clampPreviewShare(share: number): number {
  return clamp(share, PREVIEW_SHARE.min, PREVIEW_SHARE.max);
}

/** The library's height, kept so the top row still has room in `available` pixels. */
export function clampLibraryHeight(height: number, available: number): number {
  const max = Math.max(LIBRARY_HEIGHT.min, available - TOP_ROW_MIN);
  return Math.round(clamp(height, LIBRARY_HEIGHT.min, max));
}

/** Reads saved sizes, ignoring anything missing or out of range. */
export function parseSizes(text: string | null): PanelSizes {
  const sizes: PanelSizes = {
    scheduleWidth: SCHEDULE_WIDTH.initial,
    previewShare: PREVIEW_SHARE.initial,
    libraryHeight: null,
  };
  if (!text) return sizes;
  try {
    const saved = JSON.parse(text) as Partial<Record<keyof PanelSizes, unknown>>;
    if (typeof saved.scheduleWidth === "number" && Number.isFinite(saved.scheduleWidth)) {
      sizes.scheduleWidth = clampScheduleWidth(saved.scheduleWidth);
    }
    if (typeof saved.previewShare === "number" && Number.isFinite(saved.previewShare)) {
      sizes.previewShare = clampPreviewShare(saved.previewShare);
    }
    if (typeof saved.libraryHeight === "number" && Number.isFinite(saved.libraryHeight)) {
      sizes.libraryHeight = Math.max(LIBRARY_HEIGHT.min, Math.round(saved.libraryHeight));
    }
  } catch {
    // Unreadable: the defaults.
  }
  return sizes;
}

function load(): PanelSizes {
  try {
    return parseSizes(localStorage.getItem(STORAGE_KEY));
  } catch {
    return parseSizes(null);
  }
}

const saved = load();

class PanelSizesStore {
  scheduleWidth: number = $state(saved.scheduleWidth);
  previewShare: number = $state(saved.previewShare);
  libraryHeight: number | null = $state(saved.libraryHeight);

  /** The operator grid's columns: schedule, Preview, Live. */
  get columns(): string {
    const preview = this.previewShare;
    return `${this.scheduleWidth}px minmax(0, ${preview}fr) minmax(0, ${1 - preview}fr)`;
  }

  /**
   * The library row's height. A dragged height still gives way when the
   * window is made smaller, so Preview and Live never disappear.
   */
  get libraryRow(): string {
    if (this.libraryHeight === null) return "minmax(220px, 34vh)";
    return `min(${this.libraryHeight}px, max(${LIBRARY_HEIGHT.min}px, calc(100vh - ${TOP_ROW_MIN + 120}px)))`;
  }

  setScheduleWidth(width: number): void {
    this.scheduleWidth = clampScheduleWidth(width);
  }

  setPreviewShare(share: number): void {
    this.previewShare = clampPreviewShare(share);
  }

  setLibraryHeight(height: number, available: number): void {
    this.libraryHeight = clampLibraryHeight(height, available);
  }

  resetScheduleWidth(): void {
    this.scheduleWidth = SCHEDULE_WIDTH.initial;
    this.save();
  }

  resetPreviewShare(): void {
    this.previewShare = PREVIEW_SHARE.initial;
    this.save();
  }

  resetLibraryHeight(): void {
    this.libraryHeight = null;
    this.save();
  }

  /** Remembers the sizes (after a drag ends, not on every move). */
  save(): void {
    const sizes: PanelSizes = {
      scheduleWidth: this.scheduleWidth,
      previewShare: this.previewShare,
      libraryHeight: this.libraryHeight,
    };
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(sizes));
    } catch {
      // Not remembered, but used for now.
    }
  }
}

export const panelSizes = new PanelSizesStore();
