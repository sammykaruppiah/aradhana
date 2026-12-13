import assert from "node:assert/strict";
import { test } from "node:test";
import * as cashfree from "../src/providers/cashfree.js";
import * as razorpay from "../src/providers/razorpay.js";
import {
  CASHFREE_SECRET,
  captured,
  cashfreeHeaders,
  RAZORPAY_SECRET,
  razorpayRequest,
} from "./helpers.js";

const env = { RAZORPAY_WEBHOOK_SECRET: RAZORPAY_SECRET, CASHFREE_WEBHOOK_SECRET: CASHFREE_SECRET };

test("Razorpay: only a body signed with the webhook secret is accepted", async () => {
  const request = await razorpayRequest(captured());
  const raw = await request.text();
  assert.equal(await razorpay.verify(raw, request.headers, env), true);
  assert.equal(await razorpay.verify(`${raw} `, request.headers, env), false, "body changed");
  const forged = await razorpayRequest(captured(), { secret: "wrong" });
  assert.equal(await razorpay.verify(await forged.text(), forged.headers, env), false);
  assert.equal(await razorpay.verify(raw, request.headers, {}), false, "no secret set");
  assert.equal(await razorpay.verify(raw, new Headers(), env), false, "no signature");
});

test("Razorpay: keeps only what the ledger needs", async () => {
  const event = razorpay.parse(
    captured({ notes: { aradhana_tier: "supporter" } }),
    new Headers({ "x-razorpay-event-id": "e9" }),
  );
  assert.equal(event.paymentId, "pay_A1");
  assert.equal(event.amount, 50000);
  assert.equal(event.status, "captured");
  assert.equal(event.eventId, "e9");
  assert.equal(event.fee, 1180);
  const kept = JSON.stringify(event);
  assert.ok(!kept.includes("someone@upi") && !kept.includes("+919000000000"), "no UPI id or phone");
  assert.equal(razorpay.parse({ event: "order.paid" }, new Headers()), null);
});

test("Cashfree: timestamp and body are signed, and old deliveries are refused", async () => {
  const raw = JSON.stringify({ type: "PAYMENT_SUCCESS_WEBHOOK" });
  const now = Date.now();
  const headers = await cashfreeHeaders(raw, { at: now });
  assert.equal(await cashfree.verify(raw, headers, env, now), true);
  assert.equal(await cashfree.verify(raw.replace("SUCCESS", "FAILED"), headers, env, now), false);
  assert.equal(
    await cashfree.verify(raw, headers, env, now + cashfree.REPLAY_WINDOW_MS + 1000),
    false,
    "replayed later",
  );
  const forged = await cashfreeHeaders(raw, { secret: "wrong", at: now });
  assert.equal(await cashfree.verify(raw, forged, env, now), false);
});

test("Cashfree: payments in rupees become paise", () => {
  const event = cashfree.parse(
    {
      type: "PAYMENT_SUCCESS_WEBHOOK",
      event_time: "2026-12-13T10:00:00+05:30",
      data: {
        order: {
          order_id: "o1",
          order_amount: 1000,
          order_currency: "INR",
          order_tags: { aradhana_tier: "supporter" },
        },
        payment: {
          cf_payment_id: 12345,
          payment_status: "SUCCESS",
          payment_amount: 1000.0,
          payment_currency: "INR",
          payment_time: "2026-12-13T10:00:00+05:30",
        },
        customer_details: { customer_email: "payer@example.com" },
      },
    },
    new Headers(),
  );
  assert.equal(event.amount, 100000);
  assert.equal(event.paymentId, "12345");
  assert.equal(event.status, "captured");
  assert.equal(event.notes.aradhana_tier, "supporter");
});
