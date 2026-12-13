import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { forgetKeys } from "../src/access.js";
import worker from "../src/index.js";
import { MemoryStore } from "../src/store/memory.js";
import { accessKeys, captured, RAZORPAY_SECRET, razorpayRequest } from "./helpers.js";

const SITE = "https://samuelkaruppiahywam.github.io";
const TEAM = "aradhana.cloudflareaccess.com";
const AUD = "test-audience";

function makeEnv(extra = {}) {
  return {
    STORE: new MemoryStore(),
    PAYMENT_MODE: "test",
    RAZORPAY_WEBHOOK_SECRET: RAZORPAY_SECRET,
    RATE_LIMIT_SALT: "salt",
    ALLOWED_ORIGIN: SITE,
    ACCESS_TEAM_DOMAIN: TEAM,
    ACCESS_AUD: AUD,
    ...extra,
  };
}

function ask(body, ip = "203.0.113.5", origin = SITE) {
  return new Request("https://pay.example/api/sponsorship/requests", {
    method: "POST",
    headers: { "content-type": "application/json", origin, "cf-connecting-ip": ip },
    body: JSON.stringify(body),
  });
}

describe("webhooks", () => {
  test("signed: recorded; repeated: recorded once; forged: refused", async () => {
    const env = makeEnv();
    const ok = await worker.fetch(await razorpayRequest(captured()), env);
    assert.equal(ok.status, 200);
    assert.equal((await ok.json()).applied, true);
    const again = await worker.fetch(await razorpayRequest(captured()), env);
    assert.equal((await again.json()).duplicate, true);
    const forged = await worker.fetch(
      await razorpayRequest(captured({ id: "pay_X" }), { secret: "guess" }),
      env,
    );
    assert.equal(forged.status, 401);
    assert.equal((await env.STORE.listPayments()).length, 1);
  });

  test("a huge body is refused before anything else", async () => {
    const huge = new Request("https://pay.example/webhooks/razorpay", {
      method: "POST",
      body: "x".repeat(70 * 1024),
    });
    assert.equal((await worker.fetch(huge, makeEnv())).status, 413);
  });

  test("an unknown provider is not found", async () => {
    const request = new Request("https://pay.example/webhooks/paypal", {
      method: "POST",
      body: "{}",
    });
    assert.equal((await worker.fetch(request, makeEnv())).status, 404);
  });
});

describe("sponsored-access requests", () => {
  test("nothing is required, and the website may send them", async () => {
    const env = makeEnv();
    const response = await worker.fetch(ask({}), env);
    assert.equal(response.status, 200);
    assert.equal(response.headers.get("access-control-allow-origin"), SITE);
    const [kept] = await env.STORE.listRequests();
    assert.equal(kept.churches, 1);
    assert.equal(kept.status, "open");
    assert.notEqual(kept.ipHash, "203.0.113.5", "the address is not kept as it is");
  });

  test("other sites get no CORS permission", async () => {
    const response = await worker.fetch(ask({}, "203.0.113.9", "https://evil.example"), makeEnv());
    assert.equal(response.headers.get("access-control-allow-origin"), null);
  });

  test("checked fields, a robot trap and a daily limit", async () => {
    const env = makeEnv();
    assert.equal((await worker.fetch(ask({ churches: 0 }), env)).status, 400);
    assert.equal((await worker.fetch(ask({ email: "not an address" }), env)).status, 400);
    assert.equal((await worker.fetch(ask({ message: "x".repeat(1001) }), env)).status, 400);
    assert.equal((await worker.fetch(ask({ website: "spam.example" }), env)).status, 200);
    assert.equal((await env.STORE.listRequests()).length, 0, "the robot's request is not kept");
    for (let i = 0; i < 3; i++) assert.equal((await worker.fetch(ask({}), env)).status, 200);
    assert.equal((await worker.fetch(ask({}), env)).status, 429);
    assert.equal(
      (await worker.fetch(ask({}, "198.51.100.7"), env)).status,
      200,
      "others still can",
    );
  });

  test("closed until a rate-limit salt is set", async () => {
    assert.equal((await worker.fetch(ask({}), makeEnv({ RATE_LIMIT_SALT: "" }))).status, 503);
  });
});

test("public totals only when the owner publishes them", async () => {
  const request = () => new Request("https://pay.example/api/sponsorship");
  assert.equal((await worker.fetch(request(), makeEnv())).status, 404);
  const env = makeEnv({ PUBLISH_TOTALS: "true" });
  await worker.fetch(
    await razorpayRequest(captured({ amount: 250000, notes: { aradhana_tier: "sponsor" } })),
    env,
  );
  const totals = await (await worker.fetch(request(), env)).json();
  assert.deepEqual(totals, { placesFunded: 5, placesFulfilled: 0, placesAvailable: 5 });
});

describe("admin", () => {
  let keys;
  const realFetch = globalThis.fetch;
  beforeEach(async () => {
    forgetKeys();
    keys = await accessKeys();
    globalThis.fetch = async (url) => {
      assert.equal(url, `https://${TEAM}/cdn-cgi/access/certs`);
      return new Response(JSON.stringify({ keys: [keys.jwk] }));
    };
  });
  afterEach(() => {
    globalThis.fetch = realFetch;
  });

  const claims = (extra = {}) => ({
    aud: [AUD],
    iss: `https://${TEAM}`,
    email: "owner@example.org",
    exp: Math.floor(Date.now() / 1000) + 600,
    ...extra,
  });
  const adminRequest = (path, token, init = {}) =>
    new Request(`https://pay.example${path}`, {
      ...init,
      headers: { ...(token ? { "cf-access-jwt-assertion": token } : {}), ...(init.headers ?? {}) },
    });

  test("refused without a valid Access token", async () => {
    const env = makeEnv();
    assert.equal((await worker.fetch(adminRequest("/admin/summary"), env)).status, 403);
    const expired = await keys.token(claims({ exp: 1000 }));
    assert.equal((await worker.fetch(adminRequest("/admin/summary", expired), env)).status, 403);
    const otherApp = await keys.token(claims({ aud: ["another-app"] }));
    assert.equal((await worker.fetch(adminRequest("/admin/summary", otherApp), env)).status, 403);
    const stranger = await accessKeys();
    const forged = await keys.token(claims(), stranger.pair.privateKey);
    assert.equal((await worker.fetch(adminRequest("/admin/summary", forged), env)).status, 403);
    const unconfigured = makeEnv({ ACCESS_AUD: "" });
    const good = await keys.token(claims());
    assert.equal(
      (await worker.fetch(adminRequest("/admin/summary", good), unconfigured)).status,
      403,
    );
  });

  test("totals, CSV that cannot run formulas, and adjustments", async () => {
    const env = makeEnv();
    await worker.fetch(
      await razorpayRequest(
        captured({
          amount: 100000,
          notes: { aradhana_acknowledge: "yes", aradhana_display_name: '=HYPERLINK("x")' },
        }),
      ),
      env,
    );
    const token = await keys.token(claims());
    const summary = await (await worker.fetch(adminRequest("/admin/summary", token), env)).json();
    assert.equal(summary.gross, 100000);
    assert.equal(summary.mode, "test");
    const csv = await (await worker.fetch(adminRequest("/admin/payments.csv", token), env)).text();
    assert.match(csv, /"'=HYPERLINK\(""x""\)"/, "the formula is written as text");
    assert.match(csv, /1000\.00/);

    const post = (origin) =>
      adminRequest("/admin/adjustments", token, {
        method: "POST",
        headers: { "content-type": "application/json", ...(origin ? { origin } : {}) },
        body: JSON.stringify({ places: 2, reason: "Gift by bank transfer" }),
      });
    assert.equal((await worker.fetch(post("https://evil.example"), env)).status, 403);
    assert.equal((await worker.fetch(post("https://pay.example"), env)).status, 200);
    const [adjustment] = await env.STORE.listAdjustments();
    assert.equal(adjustment.places, 2);
    assert.match(adjustment.reason, /owner@example\.org/);
  });
});
