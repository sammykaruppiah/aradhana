import assert from "node:assert/strict";
import { afterEach, beforeEach, describe, test } from "node:test";
import { forgetKeys } from "../src/access.js";
import { readFeedback } from "../src/feedback.js";
import worker from "../src/index.js";
import { D1Store } from "../src/store/d1.js";
import { MemoryStore } from "../src/store/memory.js";
import { accessKeys, sqliteD1 } from "./helpers.js";

const SITE = "https://sammykaruppiah.github.io";
const TEAM = "aradhana.cloudflareaccess.com";
const AUD = "test-audience";

const STORES = {
  memory: () => new MemoryStore(),
  "D1 (the real schema on SQLite)": () => new D1Store(sqliteD1()),
};

function makeEnv(store, extra = {}) {
  return {
    STORE: store,
    PAYMENT_MODE: "test",
    RATE_LIMIT_SALT: "salt",
    ALLOWED_ORIGIN: SITE,
    ACCESS_TEAM_DOMAIN: TEAM,
    ACCESS_AUD: AUD,
    ...extra,
  };
}

function send(body, { ip = "203.0.113.5", origin = SITE, raw } = {}) {
  return new Request("https://pay.example/api/feedback", {
    method: "POST",
    headers: { "content-type": "application/json", origin, "cf-connecting-ip": ip },
    body: raw ?? JSON.stringify(body),
  });
}

describe("reading feedback", () => {
  test("only a message is needed", () => {
    const read = readFeedback({ message: "  How do I add a Bible?  " });
    assert.deepEqual(read.value, {
      kind: "question",
      message: "How do I add a Bible?",
      name: null,
      email: null,
      page: null,
    });
    assert.equal(read.robot, false);
  });

  test("refuses what does not fit", () => {
    assert.match(readFeedback({}).error, /write a message/);
    assert.match(readFeedback({ message: "  \u0007 " }).error, /write a message/);
    assert.match(readFeedback({ message: "x", kind: "rant" }).error, /question/);
    assert.match(readFeedback({ message: "x", email: "nope" }).error, /email/);
    assert.match(readFeedback({ message: "x".repeat(2001) }).error, /too long/);
    assert.match(readFeedback({ message: 5 }).error, /too long/);
    assert.match(readFeedback([]).error, /form/);
  });

  test("keeps Indian scripts, drops control characters, and keeps only a page's path", () => {
    const read = readFeedback({
      message: "நன்றி\u0000 ஐயா",
      name: "अनिल",
      kind: "suggestion",
      page: "/aradhana/legal/privacy.html?x=1#top",
    });
    assert.equal(read.value.message, "நன்றி ஐயா");
    assert.equal(read.value.name, "अनिल");
    assert.equal(read.value.page, "/aradhana/legal/privacy.html");
    assert.equal(readFeedback({ message: "x", page: "https://evil.example/" }).value.page, null);
    assert.equal(readFeedback({ message: "x", page: "/<script>" }).value.page, null);
  });
});

for (const [name, makeStore] of Object.entries(STORES)) {
  describe(`feedback from the website (${name})`, () => {
    test("is kept as new, for the website only", async () => {
      const env = makeEnv(makeStore());
      const response = await worker.fetch(
        send({ kind: "problem", message: "The projector is blank", email: "a@b.in" }),
        env,
      );
      assert.equal(response.status, 200);
      assert.equal(response.headers.get("access-control-allow-origin"), SITE);
      const [kept] = await env.STORE.listFeedback();
      assert.equal(kept.kind, "problem");
      assert.equal(kept.message, "The projector is blank");
      assert.equal(kept.email, "a@b.in");
      assert.equal(kept.status, "new");
      assert.notEqual(kept.ipHash, "203.0.113.5", "the address is not kept as it is");

      const elsewhere = await worker.fetch(
        send({ message: "hi" }, { origin: "https://evil.example", ip: "198.51.100.1" }),
        env,
      );
      assert.equal(elsewhere.headers.get("access-control-allow-origin"), null);
    });

    test("robots, bad forms, big bodies and the daily limit", async () => {
      const env = makeEnv(makeStore());
      assert.equal((await worker.fetch(send({ message: "" }), env)).status, 400);
      assert.equal((await worker.fetch(send(null, { raw: "{not json" }), env)).status, 400);
      assert.equal(
        (await worker.fetch(send(null, { raw: "x".repeat(20 * 1024) }), env)).status,
        413,
      );
      const robot = await worker.fetch(send({ message: "buy now", website: "spam.example" }), env);
      assert.equal(robot.status, 200);
      assert.equal((await env.STORE.listFeedback()).length, 0, "the robot's message is not kept");
      for (let i = 0; i < 5; i++) {
        assert.equal((await worker.fetch(send({ message: `note ${i}` }), env)).status, 200);
      }
      assert.equal((await worker.fetch(send({ message: "one more" }), env)).status, 429);
      assert.equal(
        (await worker.fetch(send({ message: "someone else" }, { ip: "198.51.100.7" }), env)).status,
        200,
      );
    });

    test("closed until a rate-limit salt is set", async () => {
      const env = makeEnv(makeStore(), { RATE_LIMIT_SALT: "" });
      assert.equal((await worker.fetch(send({ message: "hello" }), env)).status, 503);
    });

    test("the store lists newest first, by status, and updates", async () => {
      const store = makeStore();
      const item = (id, createdAt, status = "new") => ({
        id,
        kind: "question",
        message: id,
        name: null,
        email: null,
        page: null,
        status,
        note: null,
        ipHash: "h",
        createdAt,
        updatedAt: createdAt,
      });
      await store.addFeedback(item("a", "2026-12-01T00:00:00.000Z"));
      await store.addFeedback(item("b", "2026-12-03T00:00:00.000Z", "read"));
      await store.addFeedback(item("c", "2026-12-02T00:00:00.000Z"));
      assert.deepEqual(
        (await store.listFeedback()).map((f) => f.id),
        ["b", "c", "a"],
      );
      assert.deepEqual(
        (await store.listFeedback("new")).map((f) => f.id),
        ["c", "a"],
      );
      assert.equal(await store.countFeedbackSince("h", "2026-12-02T00:00:00.000Z"), 2);
      assert.equal(
        await store.updateFeedback("a", {
          status: "answered",
          note: "Replied",
          updatedAt: "2026-12-04T00:00:00.000Z",
        }),
        true,
      );
      const a = (await store.listFeedback("answered"))[0];
      assert.equal(a.note, "Replied");
      assert.equal(
        await store.updateFeedback("zz", { status: "read", note: null, updatedAt: "x" }),
        false,
      );
    });
  });
}

describe("feedback in the admin", () => {
  let keys;
  const realFetch = globalThis.fetch;
  beforeEach(async () => {
    forgetKeys();
    keys = await accessKeys();
    globalThis.fetch = async () => new Response(JSON.stringify({ keys: [keys.jwk] }));
  });
  afterEach(() => {
    globalThis.fetch = realFetch;
  });

  const token = () =>
    keys.token({
      aud: [AUD],
      iss: `https://${TEAM}`,
      email: "owner@example.org",
      exp: Math.floor(Date.now() / 1000) + 600,
    });
  const adminRequest = (path, jwt, init = {}) =>
    new Request(`https://pay.example${path}`, {
      ...init,
      headers: { ...(jwt ? { "cf-access-jwt-assertion": jwt } : {}), ...(init.headers ?? {}) },
    });

  test("only the owner sees it; status and note change; CSV cannot run formulas", async () => {
    const env = makeEnv(new MemoryStore());
    await worker.fetch(send({ message: '=HYPERLINK("x")', name: "Ravi" }), env);
    assert.equal((await worker.fetch(adminRequest("/admin/feedback"), env)).status, 403);

    const jwt = await token();
    const list = await (await worker.fetch(adminRequest("/admin/feedback", jwt), env)).json();
    assert.equal(list.length, 1);
    assert.equal(list[0].name, "Ravi");
    assert.equal(list[0].ipHash, undefined, "the address hash stays in the database");
    assert.equal(
      (await worker.fetch(adminRequest("/admin/feedback?status=nonsense", jwt), env)).status,
      400,
    );

    const change = (body, origin = "https://pay.example") =>
      adminRequest(`/admin/feedback/${list[0].id}`, jwt, {
        method: "POST",
        headers: { "content-type": "application/json", origin },
        body: JSON.stringify(body),
      });
    assert.equal(
      (await worker.fetch(change({ status: "read" }, "https://evil.example"), env)).status,
      403,
    );
    assert.equal((await worker.fetch(change({ status: "deleted" }), env)).status, 400);
    assert.equal(
      (await worker.fetch(change({ status: "answered", note: "Emailed him" }), env)).status,
      200,
    );
    const [answered] = await env.STORE.listFeedback("answered");
    assert.equal(answered.note, "Emailed him");

    const csv = await (await worker.fetch(adminRequest("/admin/feedback.csv", jwt), env)).text();
    assert.match(csv, /"'=HYPERLINK\(""x""\)"/, "the formula is written as text");
    assert.match(csv, /answered,Emailed him/);

    const page = await (await worker.fetch(adminRequest("/admin", jwt), env)).text();
    assert.match(page, /<h2>Feedback<\/h2>/);
  });
});
