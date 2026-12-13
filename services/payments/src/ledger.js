/**
 * The ledger's rules: which payments count, what each one bought, and how
 * refunds change that. Every change is an upsert keyed by the provider's
 * own ids, so a webhook delivered twice (or out of order) leaves the same
 * records as one delivered once.
 *
 * Prices are in paise. One church's copy is ₹500 (50,000 paise):
 * - standard: ₹500, one church (the payer's own);
 * - supporter: ₹1,000, the payer's church plus a contribution;
 * - sponsor: ₹500 per church for other churches (₹2,500 for 5, ₹50,000 for
 *   100, or any amount: every whole ₹500 is one place, the rest is a
 *   contribution).
 * Every edition is the same software with the same features.
 */

export const PRICE_PER_CHURCH = 50_000;
export const TIERS = ["standard", "supporter", "sponsor"];
/** More than ₹10,00,000 in one payment is refused as a mistake or abuse. */
export const MAX_AMOUNT = 100_000_000;

/**
 * The tier of a payment: the hosted page's `aradhana_tier` field when it has
 * one (set it on each page: see PAYMENT_SETUP.md), else from the amount.
 */
export function tierOf(amount, notes = {}) {
  const named = String(notes.aradhana_tier ?? notes.tier ?? "")
    .toLowerCase()
    .trim();
  if (TIERS.includes(named)) return named;
  if (amount === PRICE_PER_CHURCH) return "standard";
  if (amount === 2 * PRICE_PER_CHURCH) return "supporter";
  return "sponsor";
}

/** Church places a payment of `amount` funds for other churches. */
export function placesOf(tier, amount) {
  return tier === "sponsor" ? Math.floor(amount / PRICE_PER_CHURCH) : 0;
}

/** The name a supporter agreed to have shown, or null without clear consent. */
export function acknowledgementOf(notes = {}) {
  const consent = String(notes.aradhana_acknowledge ?? "")
    .toLowerCase()
    .trim();
  if (!["yes", "true", "1", "on"].includes(consent)) return null;
  const shown = String(notes.aradhana_display_name ?? "")
    .replace(/\s+/g, " ")
    .trim();
  return shown ? shown.slice(0, 80) : null;
}

/** Why an amount cannot be recorded, or null if it can. */
function problemWith(event) {
  if (event.currency !== "INR") return "only INR payments are recorded";
  if (!Number.isInteger(event.amount) || event.amount <= 0 || event.amount > MAX_AMOUNT) {
    return "amount out of range";
  }
  return null;
}

/**
 * Applies a parsed provider event to the store. Returns what happened, for
 * the log and the tests. Never throws for a well-formed but unusable event:
 * the provider must not keep retrying those.
 */
export async function applyEvent(store, event, env = {}) {
  const problem = problemWith(event);
  if (problem) return { applied: false, reason: problem };

  let result;
  if (event.kind === "payment") result = await applyPayment(store, event, env);
  else if (event.kind === "refund") result = await applyRefund(store, event);
  else return { applied: false, reason: "unknown event" };

  // Kept after the change, not before: if saving failed, the provider's
  // retry must still be processed. The changes above are upserts, so a
  // repeat does no harm either way.
  const first = event.eventId ? await store.claimEvent(event.provider, event.eventId) : true;
  return { ...result, duplicate: !first };
}

async function applyPayment(store, event, env) {
  const existing = await store.getPayment(event.provider, event.paymentId);
  if (existing && existing.status !== "failed" && event.status === "failed") {
    // A late "failed" never undoes a payment that was received.
    return { applied: false, reason: "payment already recorded" };
  }
  if (existing && existing.amount !== event.amount) {
    return { applied: false, reason: "amount does not match the recorded payment" };
  }
  const tier = tierOf(event.amount, event.notes);
  const now = new Date().toISOString();
  const record = {
    provider: event.provider,
    paymentId: event.paymentId,
    mode: env.PAYMENT_MODE === "live" ? "live" : "test",
    tier,
    amount: event.amount,
    currency: event.currency,
    fee: event.fee ?? existing?.fee ?? null,
    places: placesOf(tier, event.amount),
    status: event.status,
    refundedAmount: existing?.refundedAmount ?? 0,
    // Receipts come from the provider, so the address is only kept when the
    // owner chooses to (STORE_EMAIL=true), e.g. to answer questions.
    email: env.STORE_EMAIL === "true" ? (event.email?.slice(0, 254) ?? null) : null,
    acknowledgement: tier === "standard" ? null : acknowledgementOf(event.notes),
    occurredAt: existing?.occurredAt ?? event.occurredAt ?? now,
    updatedAt: now,
  };
  await store.putPayment(record);
  if (event.status === "captured") await settleRefunds(store, record);
  return { applied: true, tier, status: event.status };
}

async function applyRefund(store, event) {
  await store.putRefund({
    provider: event.provider,
    refundId: event.refundId,
    paymentId: event.paymentId,
    amount: event.amount,
    status: event.status,
    occurredAt: event.occurredAt ?? new Date().toISOString(),
  });
  const payment = await store.getPayment(event.provider, event.paymentId);
  // A refund may arrive before its payment: it is kept and counted when the
  // payment is recorded.
  if (payment) await settleRefunds(store, payment);
  return { applied: true, refund: event.status };
}

/** Recomputes a payment's refunded amount and status from its refunds. */
async function settleRefunds(store, payment) {
  if (payment.status === "failed") return;
  const refunds = await store.refundsFor(payment.provider, payment.paymentId);
  const refunded = refunds
    .filter((refund) => refund.status === "processed")
    .reduce((sum, refund) => sum + refund.amount, 0);
  const status =
    refunded <= 0 ? "captured" : refunded >= payment.amount ? "refunded" : "partially_refunded";
  if (refunded !== payment.refundedAmount || status !== payment.status) {
    await store.putPayment({
      ...payment,
      refundedAmount: Math.min(refunded, payment.amount),
      status,
      updatedAt: new Date().toISOString(),
    });
  }
}

/** Church places a payment still funds after refunds. */
export function placesAfterRefunds(payment) {
  if (!["captured", "partially_refunded"].includes(payment.status)) return 0;
  return placesOf(payment.tier, payment.amount - payment.refundedAmount);
}

/**
 * Totals from the records alone (amounts in paise). `month` limits the
 * money totals to one "YYYY-MM"; places and requests are always lifetime.
 */
export function summarise({ payments, requests, adjustments }, month = null) {
  const counted = payments.filter(
    (payment) => payment.status !== "failed" && (!month || payment.occurredAt.startsWith(month)),
  );
  const sum = (list, pick) => list.reduce((total, item) => total + (pick(item) ?? 0), 0);
  const byTier = Object.fromEntries(
    TIERS.map((tier) => {
      const list = counted.filter((payment) => payment.tier === tier);
      return [tier, { count: list.length, gross: sum(list, (payment) => payment.amount) }];
    }),
  );
  const gross = sum(counted, (payment) => payment.amount);
  const refunds = sum(counted, (payment) => payment.refundedAmount);
  const fees = sum(counted, (payment) => payment.fee);
  const funded = sum(payments, placesAfterRefunds);
  const adjusted = sum(adjustments, (adjustment) => adjustment.places);
  const fulfilled = sum(
    requests.filter((request) => request.status === "fulfilled"),
    (request) => request.places,
  );
  return {
    month,
    payments: counted.length,
    gross,
    fees,
    feesKnown: counted.every((payment) => payment.fee !== null),
    refunds,
    net: gross - fees - refunds,
    byTier,
    sponsorship: {
      placesFunded: funded,
      adjustments: adjusted,
      placesFulfilled: fulfilled,
      placesAvailable: Math.max(0, funded + adjusted - fulfilled),
      requestsOpen: requests.filter((request) => request.status === "open").length,
      requestsFulfilled: requests.filter((request) => request.status === "fulfilled").length,
    },
  };
}
