/**
 * Requests for sponsored access, from churches that cannot pay. Nothing is
 * required but the request itself: no proof of hardship, no church name,
 * no documents. An email address is optional and only used to reply.
 */
import { sha256Hex } from "./crypto.js";

export const LIMITS = { churches: 100, region: 60, message: 1000, email: 254 };
/** Requests one network address may send in a day. */
export const PER_DAY = 3;

/**
 * Text from a form: control characters out, spaces tidied, then the length
 * checked (RangeError if too long). Null when empty or not sent.
 */
export function tidyText(value, max) {
  if (value === undefined || value === null) return null;
  if (typeof value !== "string") throw new RangeError("not text");
  const tidy = Array.from(value)
    .filter((char) => {
      const code = char.codePointAt(0);
      return code === 9 || code === 10 || (code >= 32 && code !== 127);
    })
    .join("")
    .trim();
  if (tidy.length > max) throw new RangeError("too long");
  return tidy || null;
}

/** The request's fields, checked, or an error message for the person. */
export function readRequest(body) {
  if (!body || typeof body !== "object" || Array.isArray(body)) return { error: "Send a form." };
  try {
    const churches = body.churches === undefined ? 1 : Number(body.churches);
    if (!Number.isInteger(churches) || churches < 1 || churches > LIMITS.churches) {
      return { error: `Number of churches must be 1 to ${LIMITS.churches}.` };
    }
    const email = tidyText(body.email, LIMITS.email);
    if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email)) {
      return { error: "That email address does not look right." };
    }
    return {
      value: {
        churches,
        region: tidyText(body.region, LIMITS.region),
        message: tidyText(body.message, LIMITS.message),
        email,
      },
      // A hidden field people never see: only form-filling robots fill it.
      robot: typeof body.website === "string" && body.website.trim() !== "",
      turnstile: typeof body.turnstile === "string" ? body.turnstile : null,
    };
  } catch {
    return { error: "A field is too long." };
  }
}

/** The address, salted and hashed: enough to count requests, not to find anyone. */
export function addressHash(ip, salt) {
  return sha256Hex(`${salt}:${ip}`);
}

/** Whether Cloudflare Turnstile accepts the token (only when it is set up). */
export async function turnstileAccepts(token, ip, env, fetchImpl = fetch) {
  if (!env.TURNSTILE_SECRET) return true;
  if (!token) return false;
  const form = new FormData();
  form.append("secret", env.TURNSTILE_SECRET);
  form.append("response", token);
  if (ip) form.append("remoteip", ip);
  const response = await fetchImpl("https://challenges.cloudflare.com/turnstile/v0/siteverify", {
    method: "POST",
    body: form,
  });
  if (!response.ok) return false;
  const result = await response.json();
  return result.success === true;
}
