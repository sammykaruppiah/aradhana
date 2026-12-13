/**
 * Undo for removing an item from the schedule (Aradhana). A slip of the
 * Delete key in the middle of a service shouldn't lose a song: the last
 * removed item can be put back, in its place, for a few seconds.
 */

import type { ScheduleItem } from "@simpleworship/protocol";
import { engine } from "./engine.svelte.ts";

/** How long the Undo stays on screen. */
export const UNDO_MS = 10_000;

interface Removed {
  item: ScheduleItem;
  index: number;
}

class RemovedItem {
  /** The last removed item, while it can still be put back. */
  last: Removed | null = $state.raw(null);
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Removes `item` from the schedule, remembering where it was. */
  remove(item: ScheduleItem): void {
    const index = engine.schedule.items.findIndex((other) => other.id === item.id);
    if (index < 0) return;
    engine.dispatch({ type: "removeScheduleItem", id: item.id });
    this.last = { item, index };
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.forget(), UNDO_MS);
  }

  /** Puts the last removed item back where it was. */
  undo(): void {
    const last = this.last;
    if (!last) return;
    this.forget();
    // Unless it is back already (another operator, a phone).
    if (engine.schedule.items.some((other) => other.id === last.item.id)) return;
    const index = Math.min(last.index, engine.schedule.items.length);
    engine.dispatch({ type: "addScheduleItem", item: last.item, index });
  }

  forget(): void {
    clearTimeout(this.#timer);
    this.last = null;
  }
}

export const removedItem = new RemovedItem();
