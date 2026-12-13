/**
 * Razorpay webhooks (https://razorpay.com/docs/webhooks/).
 *
 * Razorpay signs the raw request body with the webhook secret set in its
 * dashboard: `X-Razorpay-Signature` is the hex HMAC-SHA256 of the body.
 * Each delivery has an id in `x-razorpay-event-id`, the same on retries,
 * which makes processing idempotent. Test and live mode have separate
 * webhooks and secrets, so the test deployment can never accept a live
 * event or the other way round.
 *
 * Only these events are used: `payment.captured` (money received),
 * `payment.failed`, and `refund.processed` / `refund.created`.
 */
import { hmacSha256, safeEqual, toHex } from "../crypto.js";

export const name = "razorpay";

/** Whether the request really comes from Razorpay. */
export async function verify(rawBody, headers, env) {
  const secret = env.RAZORPAY_WEBHOOK_SECRET;
  const signature = headers.get("x-razorpay-signature");
  if (!secret || !signature) return false;
  return safeEqual(toHex(await hmacSha256(secret, rawBody)), signature.trim().toLowerCase());
}

/**
 * What the event says, in the service's own terms, or `null` for events it
 * does not use. Only the fields the ledger keeps are read: never card,
 * bank, UPI or phone details.
 */
export function parse(body, headers) {
  const eventId = headers.get("x-razorpay-event-id") || null;
  const payment = body?.payload?.payment?.entity;
  const refund = body?.payload?.refund?.entity;
  switch (body?.event) {
    case "payment.captured":
    case "payment.failed":
      if (!payment?.id) return null;
      return {
        kind: "payment",
        eventId,
        provider: name,
        paymentId: String(payment.id),
        status: body.event === "payment.captured" ? "captured" : "failed",
        amount: payment.amount,
        currency: payment.currency,
        fee: Number.isInteger(payment.fee) ? payment.fee : null,
        email: typeof payment.email === "string" ? payment.email : null,
        notes: payment.notes && typeof payment.notes === "object" ? payment.notes : {},
        occurredAt: toIso(payment.created_at),
      };
    case "refund.processed":
    case "refund.created":
      if (!refund?.id || !refund.payment_id) return null;
      return {
        kind: "refund",
        eventId,
        provider: name,
        refundId: String(refund.id),
        paymentId: String(refund.payment_id),
        amount: refund.amount,
        currency: refund.currency,
        status: body.event === "refund.processed" ? "processed" : "pending",
        occurredAt: toIso(refund.created_at),
      };
    default:
      return null;
  }
}

function toIso(seconds) {
  return Number.isFinite(seconds) ? new Date(seconds * 1000).toISOString() : null;
}
