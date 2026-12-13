/**
 * Cashfree Payments webhooks (Payment Gateway, API version 2023-08-01 and
 * later: https://www.cashfree.com/docs/payments/online/webhooks/overview).
 *
 * Cashfree signs the timestamp and the raw body: `x-webhook-signature` is
 * base64(HMAC-SHA256(x-webhook-timestamp + body)) keyed with the secret
 * key. The timestamp is in milliseconds; a delivery older than
 * `REPLAY_WINDOW_MS` is refused, so a captured request cannot be replayed
 * later. A repeat within the window is caught by idempotency.
 *
 * Used: PAYMENT_SUCCESS_WEBHOOK, PAYMENT_FAILED_WEBHOOK and
 * REFUND_STATUS_WEBHOOK. Payment Forms (Cashfree's no-code hosted pages)
 * send their own webhook shape; check a sandbox delivery against `parse`
 * before relying on it (see PAYMENT_SETUP.md).
 */
import { hmacSha256, safeEqual, toBase64 } from "../crypto.js";

export const name = "cashfree";
export const REPLAY_WINDOW_MS = 5 * 60 * 1000;

export async function verify(rawBody, headers, env, now = Date.now()) {
  const secret = env.CASHFREE_WEBHOOK_SECRET;
  const signature = headers.get("x-webhook-signature");
  const timestamp = headers.get("x-webhook-timestamp");
  if (!secret || !signature || !timestamp || !/^\d{10,16}$/.test(timestamp)) return false;
  const sentAt = Number(timestamp) < 1e12 ? Number(timestamp) * 1000 : Number(timestamp);
  if (Math.abs(now - sentAt) > REPLAY_WINDOW_MS) return false;
  return safeEqual(toBase64(await hmacSha256(secret, timestamp + rawBody)), signature.trim());
}

export function parse(body, headers) {
  const data = body?.data ?? {};
  const order = data.order ?? {};
  const payment = data.payment ?? {};
  const refund = data.refund ?? {};
  switch (body?.type) {
    case "PAYMENT_SUCCESS_WEBHOOK":
    case "PAYMENT_FAILED_WEBHOOK": {
      if (!payment.cf_payment_id) return null;
      const success =
        body.type === "PAYMENT_SUCCESS_WEBHOOK" && payment.payment_status === "SUCCESS";
      return {
        kind: "payment",
        eventId: headers.get("x-idempotency-key") || `${body.type}:${payment.cf_payment_id}`,
        provider: name,
        paymentId: String(payment.cf_payment_id),
        status: success ? "captured" : "failed",
        amount: rupeesToPaise(payment.payment_amount ?? order.order_amount),
        currency: payment.payment_currency ?? order.order_currency,
        fee: null,
        email:
          typeof data.customer_details?.customer_email === "string"
            ? data.customer_details.customer_email
            : null,
        notes: order.order_tags && typeof order.order_tags === "object" ? order.order_tags : {},
        occurredAt: payment.payment_time ?? body.event_time ?? null,
      };
    }
    case "REFUND_STATUS_WEBHOOK":
      if (!refund.cf_refund_id || !refund.cf_payment_id) return null;
      return {
        kind: "refund",
        eventId:
          headers.get("x-idempotency-key") ||
          `refund:${refund.cf_refund_id}:${refund.refund_status}`,
        provider: name,
        refundId: String(refund.cf_refund_id),
        paymentId: String(refund.cf_payment_id),
        amount: rupeesToPaise(refund.refund_amount),
        currency: refund.refund_currency ?? "INR",
        status: refund.refund_status === "SUCCESS" ? "processed" : "pending",
        occurredAt: refund.processed_at ?? body.event_time ?? null,
      };
    default:
      return null;
  }
}

/** Cashfree sends rupees (500.00); the ledger keeps paise (50000). */
function rupeesToPaise(rupees) {
  const value = Number(rupees);
  return Number.isFinite(value) ? Math.round(value * 100) : Number.NaN;
}
