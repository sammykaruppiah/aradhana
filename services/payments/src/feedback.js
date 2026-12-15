/**
 * Feedback from the website: a question, a suggestion or a problem. Only
 * the message is needed. A name and an email address are optional, the
 * email only so the owner can reply. Feedback is only ever shown to the
 * owner, in the admin pages; it is never published.
 */
import { tidyText } from "./requests.js";

export const FEEDBACK_KINDS = ["question", "suggestion", "problem"];
export const FEEDBACK_STATUSES = ["new", "read", "answered", "closed"];
export const FEEDBACK_LIMITS = { message: 2000, name: 80, email: 254, page: 200, note: 1000 };
/** Messages one network address may send in a day. */
export const FEEDBACK_PER_DAY = 5;

/** The feedback's fields, checked, or an error message for the person. */
export function readFeedback(body) {
  if (!body || typeof body !== "object" || Array.isArray(body)) return { error: "Send a form." };
  try {
    const kind = body.kind === undefined ? "question" : body.kind;
    if (!FEEDBACK_KINDS.includes(kind)) return { error: "Choose question, suggestion or problem." };
    const message = tidyText(body.message, FEEDBACK_LIMITS.message);
    if (!message) return { error: "Please write a message." };
    const email = tidyText(body.email, FEEDBACK_LIMITS.email);
    if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
      return { error: "That email address does not look right." };
    }
    return {
      value: {
        kind,
        message,
        name: tidyText(body.name, FEEDBACK_LIMITS.name),
        email,
        page: pagePath(body.page),
      },
      // A hidden field people never see: only form-filling robots fill it.
      robot: typeof body.website === "string" && body.website.trim() !== "",
      turnstile: typeof body.turnstile === "string" ? body.turnstile : null,
    };
  } catch {
    return { error: "The message is too long." };
  }
}

/** Only the path of the page it came from (no query or fragment), or null. */
function pagePath(value) {
  if (typeof value !== "string" || !value.startsWith("/")) return null;
  const path = value.split(/[?#]/)[0];
  return /^\/[\w\-./]*$/.test(path) && path.length <= FEEDBACK_LIMITS.page ? path : null;
}

/** An admin's change to a feedback message: its status and note. */
export function readFeedbackChange(body) {
  if (!body || typeof body !== "object" || !FEEDBACK_STATUSES.includes(body.status)) {
    return { error: "status" };
  }
  try {
    return { value: { status: body.status, note: tidyText(body.note, FEEDBACK_LIMITS.note) } };
  } catch {
    return { error: "note" };
  }
}
