/**
 * The Undo bar (Aradhana): after removing a schedule item or deleting a
 * song, the operator can take it back for a few seconds. A slip of the
 * Delete key in the middle of a service shouldn't lose anything.
 */

/** How long the Undo stays on screen. */
export const UNDO_MS = 10_000;

interface Offer {
  /** What was done, e.g. "Removed “Amazing Grace”." */
  message: string;
  /** Takes it back. */
  action: () => void | Promise<void>;
}

class Undo {
  /** What can be taken back now, if anything. */
  offer: Offer | null = $state.raw(null);
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Offers to take something back (replacing an earlier offer). */
  show(message: string, action: Offer["action"]): void {
    this.offer = { message, action };
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => this.forget(), UNDO_MS);
  }

  /** Takes back the last thing done. */
  async run(): Promise<void> {
    const offer = this.offer;
    this.forget();
    await offer?.action();
  }

  forget(): void {
    clearTimeout(this.#timer);
    this.offer = null;
  }
}

export const undo = new Undo();
