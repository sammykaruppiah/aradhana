import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { hmacSha256, toBase64, toHex } from "../src/crypto.js";

export const RAZORPAY_SECRET = "test_razorpay_webhook_secret";
export const CASHFREE_SECRET = "test_cashfree_secret";

export async function razorpayRequest(body, { secret = RAZORPAY_SECRET, eventId = "evt_1" } = {}) {
  const raw = JSON.stringify(body);
  return new Request("https://pay.example/webhooks/razorpay", {
    method: "POST",
    headers: {
      "content-type": "application/json",
      "x-razorpay-signature": toHex(await hmacSha256(secret, raw)),
      "x-razorpay-event-id": eventId,
    },
    body: raw,
  });
}

export async function cashfreeHeaders(raw, { secret = CASHFREE_SECRET, at = Date.now() } = {}) {
  const timestamp = String(at);
  return new Headers({
    "x-webhook-timestamp": timestamp,
    "x-webhook-signature": toBase64(await hmacSha256(secret, timestamp + raw)),
  });
}

/** A Razorpay payment.captured event as its documentation shows it. */
export function captured({ id = "pay_A1", amount = 50000, notes = {}, fee = 1180 } = {}) {
  return {
    entity: "event",
    event: "payment.captured",
    contains: ["payment"],
    payload: {
      payment: {
        entity: {
          id,
          entity: "payment",
          amount,
          currency: "INR",
          status: "captured",
          method: "upi",
          vpa: "someone@upi",
          email: "payer@example.com",
          contact: "+919000000000",
          notes,
          fee,
          tax: 180,
          created_at: 1765584000,
        },
      },
    },
    created_at: 1765584001,
  };
}

export function refunded({ id = "rfnd_A1", paymentId = "pay_A1", amount = 50000 } = {}) {
  return {
    entity: "event",
    event: "refund.processed",
    contains: ["refund", "payment"],
    payload: {
      refund: {
        entity: {
          id,
          payment_id: paymentId,
          amount,
          currency: "INR",
          status: "processed",
          created_at: 1765590000,
        },
      },
    },
  };
}

/** A stand-in for Cloudflare D1 over Node's SQLite, with the real schema. */
export function sqliteD1() {
  const db = new DatabaseSync(":memory:");
  db.exec(readFileSync(new URL("../schema.sql", import.meta.url), "utf8"));
  const statement = (sql, args = []) => ({
    bind: (...values) => statement(sql, values),
    run: async () => ({ meta: { changes: Number(db.prepare(sql).run(...args).changes) } }),
    first: async () => {
      const row = db.prepare(sql).get(...args);
      return row ? { ...row } : null;
    },
    all: async () => ({
      results: db
        .prepare(sql)
        .all(...args)
        .map((row) => ({ ...row })),
    }),
  });
  return { prepare: (sql) => statement(sql) };
}

function base64url(bytes) {
  return toBase64(bytes).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

/** An RSA key pair, its public JWK (as Access publishes it) and a token maker. */
export async function accessKeys(kid = "k1") {
  const pair = await crypto.subtle.generateKey(
    {
      name: "RSASSA-PKCS1-v1_5",
      modulusLength: 2048,
      publicExponent: new Uint8Array([1, 0, 1]),
      hash: "SHA-256",
    },
    true,
    ["sign", "verify"],
  );
  const jwk = { ...(await crypto.subtle.exportKey("jwk", pair.publicKey)), kid };
  const token = async (claims, signer = pair.privateKey) => {
    const encode = (value) => base64url(new TextEncoder().encode(JSON.stringify(value)));
    const head = `${encode({ alg: "RS256", kid })}.${encode(claims)}`;
    const signature = await crypto.subtle.sign(
      "RSASSA-PKCS1-v1_5",
      signer,
      new TextEncoder().encode(head),
    );
    return `${head}.${base64url(new Uint8Array(signature))}`;
  };
  return { jwk, token, pair };
}
