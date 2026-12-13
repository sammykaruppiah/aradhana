import assert from "node:assert/strict";
import { describe, test } from "node:test";
import { acknowledgementOf, applyEvent, placesOf, summarise, tierOf } from "../src/ledger.js";
import { parse } from "../src/providers/razorpay.js";
import { D1Store } from "../src/store/d1.js";
import { MemoryStore } from "../src/store/memory.js";
import { captured, refunded, sqliteD1 } from "./helpers.js";

const env = { PAYMENT_MODE: "test" };
const event = (body, id) => parse(body, new Headers(id ? { "x-razorpay-event-id": id } : {}));

test("tiers and sponsored places", () => {
  assert.equal(tierOf(50000), "standard");
  assert.equal(tierOf(100000), "supporter");
  assert.equal(tierOf(250000), "sponsor");
  assert.equal(tierOf(50000, { aradhana_tier: "sponsor" }), "sponsor", "the page's field wins");
  assert.equal(tierOf(50000, { aradhana_tier: "gold" }), "standard", "unknown names ignored");
  assert.equal(placesOf("sponsor", 250000), 5);
  assert.equal(placesOf("sponsor", 5000000), 100);
  assert.equal(placesOf("sponsor", 120000), 2, "₹1,200 is two places and ₹200 more");
  assert.equal(placesOf("supporter", 100000), 0);
});

test("an acknowledgement needs clear consent", () => {
  assert.equal(acknowledgementOf({ aradhana_display_name: "Grace Church" }), null);
  assert.equal(
    acknowledgementOf({ aradhana_acknowledge: "yes", aradhana_display_name: "  Grace   Church " }),
    "Grace Church",
  );
  assert.equal(acknowledgementOf({ aradhana_acknowledge: "no", aradhana_display_name: "X" }), null);
});

for (const [name, makeStore] of [
  ["memory", () => new MemoryStore()],
  ["D1 (SQLite)", () => new D1Store(sqliteD1())],
]) {
  describe(`ledger with the ${name} store`, () => {
    test("a delivery repeated is recorded once", async () => {
      const store = makeStore();
      const first = await applyEvent(store, event(captured(), "e1"), env);
      const again = await applyEvent(store, event(captured(), "e1"), env);
      assert.equal(first.duplicate, false);
      assert.equal(again.duplicate, true);
      assert.equal((await store.listPayments()).length, 1);
    });

    test("a late failure never undoes a received payment", async () => {
      const store = makeStore();
      await applyEvent(store, event(captured()), env);
      const failed = captured();
      failed.event = "payment.failed";
      const result = await applyEvent(store, event(failed), env);
      assert.equal(result.applied, false);
      assert.equal((await store.getPayment("razorpay", "pay_A1")).status, "captured");
    });

    test("a changed amount for the same payment is refused", async () => {
      const store = makeStore();
      await applyEvent(store, event(captured()), env);
      const result = await applyEvent(store, event(captured({ amount: 5000000 })), env);
      assert.equal(result.applied, false);
      assert.equal((await store.getPayment("razorpay", "pay_A1")).amount, 50000);
    });

    test("only INR, and only sensible amounts", async () => {
      const store = makeStore();
      const dollars = captured();
      dollars.payload.payment.entity.currency = "USD";
      assert.equal((await applyEvent(store, event(dollars), env)).applied, false);
      assert.equal((await applyEvent(store, event(captured({ amount: -5 })), env)).applied, false);
      assert.equal((await store.listPayments()).length, 0);
    });

    test("refunds, even one that arrives before its payment", async () => {
      const store = makeStore();
      await applyEvent(
        store,
        event(refunded({ id: "r1", paymentId: "pay_S", amount: 50000 })),
        env,
      );
      await applyEvent(store, event(captured({ id: "pay_S", amount: 250000 })), env);
      let payment = await store.getPayment("razorpay", "pay_S");
      assert.equal(payment.status, "partially_refunded");
      assert.equal(payment.refundedAmount, 50000);
      await applyEvent(
        store,
        event(refunded({ id: "r1", paymentId: "pay_S", amount: 50000 })),
        env,
      );
      payment = await store.getPayment("razorpay", "pay_S");
      assert.equal(payment.refundedAmount, 50000, "the same refund twice counts once");
      await applyEvent(
        store,
        event(refunded({ id: "r2", paymentId: "pay_S", amount: 200000 })),
        env,
      );
      payment = await store.getPayment("razorpay", "pay_S");
      assert.equal(payment.status, "refunded");
    });

    test("no email kept unless the owner turns it on; consent kept", async () => {
      const store = makeStore();
      await applyEvent(
        store,
        event(
          captured({
            id: "pay_K",
            amount: 100000,
            notes: { aradhana_acknowledge: "yes", aradhana_display_name: "Grace Church" },
          }),
        ),
        env,
      );
      let payment = await store.getPayment("razorpay", "pay_K");
      assert.equal(payment.email, null);
      assert.equal(payment.acknowledgement, "Grace Church");
      assert.equal(payment.tier, "supporter");
      await applyEvent(store, event(captured({ id: "pay_E" })), { ...env, STORE_EMAIL: "true" });
      payment = await store.getPayment("razorpay", "pay_E");
      assert.equal(payment.email, "payer@example.com");
    });

    test("totals come from the records", async () => {
      const store = makeStore();
      await applyEvent(store, event(captured({ id: "p1", amount: 50000 })), env);
      await applyEvent(store, event(captured({ id: "p2", amount: 100000 })), env);
      await applyEvent(
        store,
        event(captured({ id: "p3", amount: 500000, notes: { aradhana_tier: "sponsor" } })),
        env,
      );
      await applyEvent(store, event(refunded({ id: "r", paymentId: "p3", amount: 100000 })), env);
      await store.addRequest({
        id: "q1",
        churches: 1,
        region: null,
        message: null,
        email: null,
        status: "fulfilled",
        places: 3,
        ipHash: "h",
        createdAt: "2026-12-13T00:00:00Z",
        updatedAt: "2026-12-13T00:00:00Z",
      });
      await store.addRequest({
        id: "q2",
        churches: 1,
        region: null,
        message: null,
        email: null,
        status: "open",
        places: 0,
        ipHash: "h",
        createdAt: "2026-12-13T00:00:00Z",
        updatedAt: "2026-12-13T00:00:00Z",
      });
      await store.addAdjustment({
        id: "a1",
        places: -1,
        reason: "correction",
        createdAt: "2026-12-13T00:00:00Z",
      });
      const totals = summarise({
        payments: await store.listPayments(),
        requests: await store.listRequests(),
        adjustments: await store.listAdjustments(),
      });
      assert.equal(totals.gross, 650000);
      assert.equal(totals.refunds, 100000);
      assert.equal(totals.fees, 3 * 1180);
      assert.equal(totals.net, 650000 - 3540 - 100000);
      assert.equal(totals.byTier.sponsor.count, 1);
      assert.deepEqual(totals.sponsorship, {
        placesFunded: 8,
        adjustments: -1,
        placesFulfilled: 3,
        placesAvailable: 4,
        requestsOpen: 1,
        requestsFulfilled: 1,
      });
    });
  });
}
