/**
 * Removing an item from the schedule, with Undo (Aradhana): the item is
 * put back where it was (see `undo.svelte.ts`).
 */

import type { ScheduleItem } from "@simpleworship/protocol";
import { engine } from "./engine.svelte.ts";
import { t } from "./i18n/i18n.svelte.ts";
import { itemTitle } from "./schedule.ts";
import { undo } from "./undo.svelte.ts";

/** Removes `item` from the schedule, offering to put it back. */
export function removeScheduleItem(item: ScheduleItem): void {
  const index = engine.schedule.items.findIndex((other) => other.id === item.id);
  if (index < 0) return;
  engine.dispatch({ type: "removeScheduleItem", id: item.id });
  undo.show(t("schedule.removed", { title: itemTitle(item) }), () => {
    // Unless it is back already (another operator, a phone).
    if (engine.schedule.items.some((other) => other.id === item.id)) return;
    const at = Math.min(index, engine.schedule.items.length);
    engine.dispatch({ type: "addScheduleItem", item, index: at });
  });
}
