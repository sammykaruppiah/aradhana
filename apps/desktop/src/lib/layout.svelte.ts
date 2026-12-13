/**
 * The simple layout, for a church whose operator is new to this: the
 * toolbar keeps only what a Sunday service needs (screens, phones, black,
 * clear text and alerts) and the library keeps songs, scripture and
 * pictures and videos. Nothing is taken away: switching it off in Settings
 * brings everything back, and what is already in the schedule plays as
 * before. Remembered on this computer, like the appearance.
 */

/** The toolbar panels shown in the simple layout. */
export const SIMPLE_PANELS: readonly string[] = ["screens", "remote", "alerts"];
/** The library tabs shown in the simple layout. */
export const SIMPLE_TABS: readonly string[] = ["songs", "scripture", "media"];

const STORAGE_KEY = "aradhana.simpleLayout";

function stored(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) === "1";
  } catch {
    return false;
  }
}

class LayoutStore {
  /** Whether the simple layout is on. */
  simple: boolean = $state(stored());

  /** Whether a toolbar panel (or the shortcut that opens it) is offered. */
  showsPanel(id: string): boolean {
    return !this.simple || SIMPLE_PANELS.includes(id);
  }

  /** Whether a library tab is offered. */
  showsTab(id: string): boolean {
    return !this.simple || SIMPLE_TABS.includes(id);
  }

  /** Switches the simple layout on or off, and remembers it. */
  choose(simple: boolean): void {
    this.simple = simple;
    try {
      if (simple) localStorage.setItem(STORAGE_KEY, "1");
      else localStorage.removeItem(STORAGE_KEY);
    } catch {
      // Not remembered, but used for now.
    }
  }
}

export const layout = new LayoutStore();
