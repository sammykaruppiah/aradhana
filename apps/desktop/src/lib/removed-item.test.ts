// Undo for removing a schedule item puts it back where it was, once.
import { beforeEach, describe, expect, it, vi } from "vitest";

const sent: { type: string; id?: string; index?: number }[] = [];
const schedule = { items: [] as { id: string }[] };

vi.mock("./engine.svelte.ts", () => ({
  engine: {
    get schedule() {
      return schedule;
    },
    dispatch: (command: { type: string; id?: string; item?: { id: string }; index?: number }) => {
      sent.push({ type: command.type, id: command.id ?? command.item?.id, index: command.index });
      if (command.type === "removeScheduleItem") {
        schedule.items = schedule.items.filter((item) => item.id !== command.id);
      }
    },
  },
}));

const { removedItem, UNDO_MS } = await import("./removed-item.svelte.ts");
const item = (id: string) => ({ id }) as never;

beforeEach(() => {
  vi.useFakeTimers();
  sent.length = 0;
  schedule.items = [{ id: "a" }, { id: "b" }, { id: "c" }];
  removedItem.forget();
});

describe("undoing a removal", () => {
  it("puts the item back in its place", () => {
    removedItem.remove(item("b"));
    removedItem.undo();
    expect(sent).toEqual([
      { type: "removeScheduleItem", id: "b", index: undefined },
      { type: "addScheduleItem", id: "b", index: 1 },
    ]);
    expect(removedItem.last).toBeNull();
  });

  it("is only offered for a while", () => {
    removedItem.remove(item("a"));
    vi.advanceTimersByTime(UNDO_MS + 1);
    expect(removedItem.last).toBeNull();
    removedItem.undo();
    expect(sent).toHaveLength(1);
  });

  it("does not add it twice if it is already back", () => {
    removedItem.remove(item("c"));
    schedule.items.push({ id: "c" });
    removedItem.undo();
    expect(sent).toHaveLength(1);
  });
});
