<!--
  A divider the operator drags to resize the panels beside it. It lies
  along the edge of a panel's grid area (`area`, `edge`); the parent turns
  each move into a size (see `lib/panel-sizes.svelte.ts`).

  Mouse, touch and pen drag it; with the keyboard, the arrow keys move it.
  Double-clicking it (or Home) puts the size back. In a right-to-left
  language the columns are mirrored, so a drag to the left widens what is
  on the right: `onmove` gets the distance towards the panel's end.
-->
<script lang="ts">
  import { t } from "../lib/i18n/i18n.svelte.ts";

  let {
    area,
    edge,
    value,
    onstart,
    onmove,
    onend,
    onreset,
  }: {
    /** The grid area whose edge this lies on. */
    area: string;
    /** Which edge: `end` (the side towards the next column) or `top`. */
    edge: "end" | "top";
    /** Where the divider is, from 0 to 100, for screen readers. */
    value: number;
    /** A drag begins. */
    onstart: () => void;
    /** Moved by `delta` pixels from where the drag (or key press) began. */
    onmove: (delta: number) => void;
    /** A drag or key press is over: time to remember the size. */
    onend: () => void;
    /** Double-click or Home: the usual size. */
    onreset: () => void;
  } = $props();

  const vertical = $derived(edge === "end");
  let dragging = $state(false);
  let origin = 0;
  let mirrored = false;

  function position(event: PointerEvent): number {
    return vertical ? event.clientX : event.clientY;
  }

  function pointerdown(event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    handle.setPointerCapture(event.pointerId);
    mirrored = vertical && getComputedStyle(handle).direction === "rtl";
    origin = position(event);
    dragging = true;
    onstart();
  }

  function pointermove(event: PointerEvent) {
    if (!dragging) return;
    const delta = position(event) - origin;
    onmove(mirrored ? -delta : delta);
  }

  function pointerup() {
    if (!dragging) return;
    dragging = false;
    onend();
  }

  function keydown(event: KeyboardEvent) {
    const step = event.shiftKey ? 64 : 16;
    const keys: Record<string, number> = vertical
      ? { ArrowRight: step, ArrowLeft: -step }
      : { ArrowDown: step, ArrowUp: -step };
    if (event.key === "Home") {
      event.preventDefault();
      onreset();
      return;
    }
    let delta = keys[event.key];
    if (delta === undefined) return;
    event.preventDefault();
    // The arrow points where the divider goes on screen.
    if (vertical && getComputedStyle(event.currentTarget as HTMLElement).direction === "rtl") {
      delta = -delta;
    }
    onstart();
    onmove(delta);
    onend();
  }
</script>

<!-- A focusable separator is a WAI-ARIA widget: dragged, and moved with the arrow keys. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<!-- biome-ignore lint/a11y/useSemanticElements: an <hr> cannot be focused and dragged -->
<div
  class="splitter"
  class:vertical
  class:dragging
  style:grid-area={area}
  role="separator"
  aria-orientation={vertical ? "vertical" : "horizontal"}
  aria-valuenow={Math.round(value)}
  aria-valuemin={0}
  aria-valuemax={100}
  aria-label={t("layout.resize")}
  title={t("layout.resize")}
  tabindex="0"
  onpointerdown={pointerdown}
  onpointermove={pointermove}
  onpointerup={pointerup}
  onpointercancel={pointerup}
  ondblclick={onreset}
  onkeydown={keydown}
></div>

{#if dragging}
  <!-- Keeps the resize cursor, and keeps slides and videos from taking the
       pointer, wherever it goes during the drag. -->
  <div class="drag-cover" class:vertical></div>
{/if}

<style>
  .splitter {
    z-index: 5;
    position: relative;
    align-self: start;
    justify-self: stretch;
    height: 8px;
    margin-top: -4px;
    cursor: row-resize;
    touch-action: none;
  }

  .splitter.vertical {
    align-self: stretch;
    justify-self: end;
    width: 8px;
    height: auto;
    margin-top: 0;
    margin-inline-end: -4px;
    cursor: col-resize;
  }

  .splitter::after {
    content: "";
    position: absolute;
    inset: 3px 0;
    border-radius: 1px;
    background: transparent;
    transition: background 0.12s;
  }

  .splitter.vertical::after {
    inset: 0 3px;
  }

  .splitter:hover::after,
  .splitter:focus-visible::after,
  .splitter.dragging::after {
    background: var(--sw-accent, #4c8bf5);
  }

  .splitter:focus-visible {
    outline: none;
  }

  .drag-cover {
    position: fixed;
    inset: 0;
    z-index: 100;
    cursor: row-resize;
  }

  .drag-cover.vertical {
    cursor: col-resize;
  }
</style>
