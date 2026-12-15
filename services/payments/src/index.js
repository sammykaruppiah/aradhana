/**
 * Aradhana's optional payment service, a Cloudflare Worker. It is not part
 * of the desktop app, which never contacts it: if this service or the
 * payment provider is down, Aradhana keeps working and the website's
 * download links keep working.
 *
 * It does five small things:
 * - POST /webhooks/razorpay, /webhooks/cashfree: checks the provider's
 *   signature, then records the payment or refund (idempotently). A browser
 *   being sent back from checkout is never taken as proof of payment: only
 *   these signed messages from the provider are.
 * - POST /api/sponsorship/requests: a church asks for sponsored access.
 * - GET /api/sponsorship: lifetime totals from the records, only if
 *   PUBLISH_TOTALS is "true".
 * - POST /api/feedback: a question, suggestion or problem from the
 *   website's Feedback button. It needs no payment provider, so the service
 *   can be deployed for feedback alone.
 * - /admin…: totals, feedback, CSV exports and request handling, behind
 *   Cloudflare Access (see access.js).
 *
 * Settings (wrangler.toml [vars]): PAYMENT_MODE ("test" or "live"),
 * ALLOWED_ORIGIN (the website, for its forms), PUBLISH_TOTALS, STORE_EMAIL,
 * ACCESS_TEAM_DOMAIN, ACCESS_AUD. Secrets (wrangler secret put):
 * RAZORPAY_WEBHOOK_SECRET or CASHFREE_WEBHOOK_SECRET, RATE_LIMIT_SALT,
 * optionally TURNSTILE_SECRET. Database: D1 bound as DB.
 */
import { adminFrom } from "./access.js";
import { rupees, toCsv } from "./csv.js";
import {
  FEEDBACK_PER_DAY,
  FEEDBACK_STATUSES,
  readFeedback,
  readFeedbackChange,
} from "./feedback.js";
import { applyEvent, placesAfterRefunds, summarise } from "./ledger.js";
import { PROVIDERS } from "./providers/index.js";
import { addressHash, PER_DAY, readRequest, turnstileAccepts } from "./requests.js";
import { D1Store } from "./store/d1.js";

const MAX_WEBHOOK_BYTES = 64 * 1024;
const MAX_FORM_BYTES = 4 * 1024;
// 2,000 characters of an Indian script take up to 6 KB in UTF-8.
const MAX_FEEDBACK_BYTES = 16 * 1024;

const SECURITY_HEADERS = {
  "x-content-type-options": "nosniff",
  "referrer-policy": "no-referrer",
  "cache-control": "no-store",
};

function json(data, status = 200, extra = {}) {
  return new Response(JSON.stringify(data), {
    status,
    headers: { "content-type": "application/json; charset=utf-8", ...SECURITY_HEADERS, ...extra },
  });
}

function cors(request, env) {
  const origin = request.headers.get("origin");
  if (!origin || origin !== env.ALLOWED_ORIGIN) return {};
  return {
    "access-control-allow-origin": origin,
    "access-control-allow-methods": "GET, POST, OPTIONS",
    "access-control-allow-headers": "content-type",
    "access-control-max-age": "86400",
    vary: "origin",
  };
}

/** The body as text, or null if it is larger than `limit` bytes. */
async function bodyText(request, limit) {
  const declared = Number(request.headers.get("content-length") ?? 0);
  if (declared > limit) return null;
  const textBody = await request.text();
  return new TextEncoder().encode(textBody).length > limit ? null : textBody;
}

function storeFor(env) {
  if (env.STORE) return env.STORE; // tests
  if (!env.DB) throw new Error("No database: bind a D1 database as DB.");
  return new D1Store(env.DB);
}

async function records(store, env) {
  const mode = env.PAYMENT_MODE === "live" ? "live" : "test";
  const [payments, requests, adjustments] = await Promise.all([
    store.listPayments(),
    store.listRequests(),
    store.listAdjustments(),
  ]);
  return { payments: payments.filter((payment) => payment.mode === mode), requests, adjustments };
}

async function webhook(request, env, providerName) {
  const provider = PROVIDERS[providerName];
  if (!provider) return json({ error: "unknown provider" }, 404);
  const rawBody = await bodyText(request, MAX_WEBHOOK_BYTES);
  if (rawBody === null) return json({ error: "too large" }, 413);
  if (!(await provider.verify(rawBody, request.headers, env))) {
    return json({ error: "bad signature" }, 401);
  }
  let body;
  try {
    body = JSON.parse(rawBody);
  } catch {
    return json({ error: "not JSON" }, 400);
  }
  const event = provider.parse(body, request.headers);
  if (!event) return json({ ignored: true });
  const result = await applyEvent(storeFor(env), event, env);
  console.log(
    JSON.stringify({ provider: providerName, kind: event.kind, id: event.paymentId, ...result }),
  );
  return json(result);
}

async function sponsorshipRequest(request, env) {
  const headers = cors(request, env);
  if (!env.RATE_LIMIT_SALT) return json({ error: "Requests are not open yet." }, 503, headers);
  const rawBody = await bodyText(request, MAX_FORM_BYTES);
  if (rawBody === null) return json({ error: "Too long." }, 413, headers);
  let body;
  try {
    body = JSON.parse(rawBody);
  } catch {
    return json({ error: "Send a form." }, 400, headers);
  }
  const read = readRequest(body);
  if (read.error) return json({ error: read.error }, 400, headers);
  // A robot gets the same answer as a person, and nothing is kept.
  if (read.robot) return json({ received: true }, 200, headers);

  const ip = request.headers.get("cf-connecting-ip") ?? "";
  if (!(await turnstileAccepts(read.turnstile, ip, env))) {
    return json({ error: "Please try the check again." }, 400, headers);
  }
  const store = storeFor(env);
  const ipHash = await addressHash(ip, env.RATE_LIMIT_SALT);
  const dayAgo = new Date(Date.now() - 24 * 60 * 60 * 1000).toISOString();
  if ((await store.countRequestsSince(ipHash, dayAgo)) >= PER_DAY) {
    return json({ error: "Too many requests today. Please try tomorrow." }, 429, headers);
  }
  const now = new Date().toISOString();
  await store.addRequest({
    id: crypto.randomUUID(),
    ...read.value,
    status: "open",
    places: 0,
    ipHash,
    createdAt: now,
    updatedAt: now,
  });
  return json({ received: true }, 200, headers);
}

async function feedback(request, env) {
  const headers = cors(request, env);
  if (!env.RATE_LIMIT_SALT) return json({ error: "Feedback is not open yet." }, 503, headers);
  const rawBody = await bodyText(request, MAX_FEEDBACK_BYTES);
  if (rawBody === null) return json({ error: "Too long." }, 413, headers);
  let body;
  try {
    body = JSON.parse(rawBody);
  } catch {
    return json({ error: "Send a form." }, 400, headers);
  }
  const read = readFeedback(body);
  if (read.error) return json({ error: read.error }, 400, headers);
  // A robot gets the same answer as a person, and nothing is kept.
  if (read.robot) return json({ received: true }, 200, headers);

  const ip = request.headers.get("cf-connecting-ip") ?? "";
  if (!(await turnstileAccepts(read.turnstile, ip, env))) {
    return json({ error: "Please try the check again." }, 400, headers);
  }
  const store = storeFor(env);
  const ipHash = await addressHash(ip, env.RATE_LIMIT_SALT);
  const dayAgo = new Date(Date.now() - 24 * 60 * 60 * 1000).toISOString();
  if ((await store.countFeedbackSince(ipHash, dayAgo)) >= FEEDBACK_PER_DAY) {
    return json({ error: "Too many messages today. Please try tomorrow." }, 429, headers);
  }
  const now = new Date().toISOString();
  await store.addFeedback({
    id: crypto.randomUUID(),
    ...read.value,
    status: "new",
    note: null,
    ipHash,
    createdAt: now,
    updatedAt: now,
  });
  return json({ received: true }, 200, headers);
}

async function publicTotals(request, env) {
  if (env.PUBLISH_TOTALS !== "true") return json({ error: "not found" }, 404);
  const { sponsorship } = summarise(await records(storeFor(env), env));
  return json(
    {
      placesFunded: sponsorship.placesFunded + sponsorship.adjustments,
      placesFulfilled: sponsorship.placesFulfilled,
      placesAvailable: sponsorship.placesAvailable,
    },
    200,
    cors(request, env),
  );
}

const ADMIN_PAGE = `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1"><title>Aradhana admin</title>
<style>body{font:16px/1.5 system-ui;max-width:880px;margin:2rem auto;padding:0 1rem;color:#14163a}
h1{font-size:1.4rem}table{border-collapse:collapse;width:100%}td,th{border-bottom:1px solid #ddd;padding:.3rem;text-align:left}
.n{text-align:right;font-variant-numeric:tabular-nums}h2{font-size:1.15rem;margin-top:2.5rem}
.fb{border:1px solid #ddd;border-radius:8px;padding:.75rem;margin:.75rem 0}.fb p{white-space:pre-wrap;margin:.4rem 0}
.meta{color:#555;font-size:.9rem}.fb input{width:100%;box-sizing:border-box}.new{border-color:#c8692a}</style>
<h1>Aradhana admin</h1><p id="mode"></p>
<p><label>Month <input type="month" id="month"></label> <button id="go">Show</button></p>
<table id="totals"></table>
<p><a href="/admin/payments.csv">Payments (CSV)</a> · <a href="/admin/requests.csv">Sponsored-access requests (CSV)</a></p>
<p>Refunds, settlements and fees: use the provider's own dashboard.</p>
<h2>Feedback</h2>
<p><label>Show <select id="fbstatus"><option value="">All</option><option value="new" selected>New</option>
<option value="read">Read</option><option value="answered">Answered</option><option value="closed">Closed</option></select></label>
<a href="/admin/feedback.csv">All feedback (CSV)</a></p><div id="feedback"></div>
<script>
const r=p=>(p/100).toLocaleString("en-IN",{style:"currency",currency:"INR"});
async function show(){const m=document.getElementById("month").value;
const s=await (await fetch("/admin/summary"+(m?"?month="+m:""))).json();
document.getElementById("mode").textContent="Mode: "+s.mode+(s.month?" · "+s.month:" · lifetime");
const rows=[["Payments",s.payments],["Gross",r(s.gross)],["Fees"+(s.feesKnown?"":" (some unknown)"),r(s.fees)],
["Refunds",r(s.refunds)],["Net",r(s.net)],["Standard",s.byTier.standard.count+" · "+r(s.byTier.standard.gross)],
["Supporter",s.byTier.supporter.count+" · "+r(s.byTier.supporter.gross)],["Sponsor",s.byTier.sponsor.count+" · "+r(s.byTier.sponsor.gross)],
["Places funded",s.sponsorship.placesFunded],["Adjustments",s.sponsorship.adjustments],["Places fulfilled",s.sponsorship.placesFulfilled],
["Places available",s.sponsorship.placesAvailable],["Requests open",s.sponsorship.requestsOpen]];
const t=document.getElementById("totals");t.replaceChildren(...rows.map(([k,v])=>{const tr=document.createElement("tr");
const a=document.createElement("th");a.textContent=k;const b=document.createElement("td");b.className="n";b.textContent=v;tr.append(a,b);return tr;}));}
document.getElementById("go").onclick=show;show();
const el=(tag,text,cls)=>{const e=document.createElement(tag);if(text!=null)e.textContent=text;if(cls)e.className=cls;return e;};
async function feedback(){const st=document.getElementById("fbstatus").value;
const list=await (await fetch("/admin/feedback"+(st?"?status="+st:""))).json();const box=document.getElementById("feedback");
if(!list.length){box.replaceChildren(el("p","Nothing here."));return;}
box.replaceChildren(...list.map(f=>{const d=el("div",null,"fb"+(f.status==="new"?" new":""));
const who=[f.name,f.email].filter(Boolean).join(" · ")||"No name or email";
d.append(el("div",new Date(f.createdAt).toLocaleString()+" · "+f.kind+(f.page?" · "+f.page:""),"meta"),el("p",f.message),el("div",who,"meta"));
if(f.email){const a=el("a","Reply by email");a.href="mailto:"+encodeURIComponent(f.email).replace(/%40/g,"@");d.append(a);}
const s=el("select");for(const v of ["new","read","answered","closed"]){const o=el("option",v);o.value=v;s.append(o);}s.value=f.status;
const n=el("input");n.placeholder="Note (only you see it)";n.maxLength=1000;n.value=f.note||"";const b=el("button","Save");const m=el("span","","meta");
b.onclick=async()=>{const r=await fetch("/admin/feedback/"+f.id,{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({status:s.value,note:n.value})});
m.textContent=r.ok?" Saved.":" Not saved.";if(r.ok)setTimeout(feedback,600);};
const row=el("p");row.append(s," ",b,m);d.append(row,n);return d;}));}
document.getElementById("fbstatus").onchange=feedback;feedback();
</script></html>`;

async function admin(request, env, url) {
  const who = await adminFrom(request, env);
  if (!who) return json({ error: "sign in through Cloudflare Access" }, 403);
  const store = storeFor(env);
  const path = url.pathname;

  if (request.method === "GET" && (path === "/admin" || path === "/admin/")) {
    return new Response(ADMIN_PAGE, {
      headers: {
        "content-type": "text/html; charset=utf-8",
        "content-security-policy":
          "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'",
        ...SECURITY_HEADERS,
      },
    });
  }
  if (request.method === "GET" && path === "/admin/summary") {
    const month = url.searchParams.get("month");
    if (month && !/^\d{4}-(0[1-9]|1[0-2])$/.test(month)) return json({ error: "month" }, 400);
    const summary = summarise(await records(store, env), month);
    return json({ ...summary, mode: env.PAYMENT_MODE === "live" ? "live" : "test" });
  }
  if (request.method === "GET" && path === "/admin/payments.csv") {
    const { payments } = await records(store, env);
    const csv = toCsv(
      [
        ["date", (p) => p.occurredAt],
        ["provider", (p) => p.provider],
        ["transaction id", (p) => p.paymentId],
        ["mode", (p) => p.mode],
        ["tier", (p) => p.tier],
        ["amount (INR)", (p) => rupees(p.amount)],
        ["currency", (p) => p.currency],
        ["fee (INR)", (p) => rupees(p.fee)],
        ["status", (p) => p.status],
        ["refunded (INR)", (p) => rupees(p.refundedAmount)],
        ["places sponsored", (p) => placesAfterRefunds(p)],
        ["acknowledgement (consented)", (p) => p.acknowledgement],
        ["email", (p) => p.email],
      ],
      payments,
    );
    return csvResponse(csv, "aradhana-payments.csv");
  }
  if (request.method === "GET" && path === "/admin/feedback") {
    const status = url.searchParams.get("status");
    if (status && !FEEDBACK_STATUSES.includes(status)) return json({ error: "status" }, 400);
    const list = await store.listFeedback(status || null);
    return json(list.map(({ ipHash, ...item }) => item));
  }
  if (request.method === "GET" && path === "/admin/feedback.csv") {
    const csv = toCsv(
      [
        ["date", (f) => f.createdAt],
        ["id", (f) => f.id],
        ["kind", (f) => f.kind],
        ["message", (f) => f.message],
        ["name", (f) => f.name],
        ["email", (f) => f.email],
        ["page", (f) => f.page],
        ["status", (f) => f.status],
        ["note", (f) => f.note],
      ],
      await store.listFeedback(),
    );
    return csvResponse(csv, "aradhana-feedback.csv");
  }
  if (request.method === "GET" && path === "/admin/requests.csv") {
    const csv = toCsv(
      [
        ["date", (q) => q.createdAt],
        ["id", (q) => q.id],
        ["churches", (q) => q.churches],
        ["region", (q) => q.region],
        ["message", (q) => q.message],
        ["email", (q) => q.email],
        ["status", (q) => q.status],
        ["places given", (q) => q.places],
      ],
      await store.listRequests(),
    );
    return csvResponse(csv, "aradhana-sponsorship-requests.csv");
  }

  if (request.method === "POST") {
    // Changes only from this admin page: a form on another site cannot
    // send JSON without the browser asking first, and its origin differs.
    const origin = request.headers.get("origin");
    if (origin && origin !== url.origin) return json({ error: "wrong origin" }, 403);
    if (!request.headers.get("content-type")?.startsWith("application/json")) {
      return json({ error: "send JSON" }, 415);
    }
    let body;
    try {
      body = JSON.parse((await bodyText(request, MAX_FORM_BYTES)) ?? "");
    } catch {
      return json({ error: "not JSON" }, 400);
    }
    const now = new Date().toISOString();
    const requestMatch = path.match(/^\/admin\/requests\/([0-9a-f-]{36})$/);
    if (requestMatch) {
      const status = body.status;
      const places = Number(body.places ?? 0);
      if (!["open", "fulfilled", "declined"].includes(status))
        return json({ error: "status" }, 400);
      if (!Number.isInteger(places) || places < 0 || places > 1000) {
        return json({ error: "places" }, 400);
      }
      const updated = await store.updateRequest(requestMatch[1], {
        status,
        places: status === "fulfilled" ? places : 0,
        updatedAt: now,
      });
      return updated ? json({ updated: true }) : json({ error: "no such request" }, 404);
    }
    const feedbackMatch = path.match(/^\/admin\/feedback\/([0-9a-f-]{36})$/);
    if (feedbackMatch) {
      const change = readFeedbackChange(body);
      if (change.error) return json({ error: change.error }, 400);
      const updated = await store.updateFeedback(feedbackMatch[1], {
        ...change.value,
        updatedAt: now,
      });
      return updated ? json({ updated: true }) : json({ error: "no such feedback" }, 404);
    }
    if (path === "/admin/adjustments") {
      const places = Number(body.places);
      const reason = typeof body.reason === "string" ? body.reason.trim() : "";
      if (!Number.isInteger(places) || places === 0 || Math.abs(places) > 1000) {
        return json({ error: "places" }, 400);
      }
      if (reason.length < 3 || reason.length > 200) return json({ error: "reason" }, 400);
      await store.addAdjustment({
        id: crypto.randomUUID(),
        places,
        reason: `${reason} (by ${who})`,
        createdAt: now,
      });
      return json({ added: true });
    }
  }
  return json({ error: "not found" }, 404);
}

function csvResponse(csv, filename) {
  return new Response(csv, {
    headers: {
      "content-type": "text/csv; charset=utf-8",
      "content-disposition": `attachment; filename="${filename}"`,
      ...SECURITY_HEADERS,
    },
  });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    try {
      if (request.method === "OPTIONS" && url.pathname.startsWith("/api/")) {
        return new Response(null, { status: 204, headers: cors(request, env) });
      }
      const hook = url.pathname.match(/^\/webhooks\/([a-z]+)$/);
      if (hook && request.method === "POST") return await webhook(request, env, hook[1]);
      if (url.pathname === "/api/sponsorship/requests" && request.method === "POST") {
        return await sponsorshipRequest(request, env);
      }
      if (url.pathname === "/api/feedback" && request.method === "POST") {
        return await feedback(request, env);
      }
      if (url.pathname === "/api/sponsorship" && request.method === "GET") {
        return await publicTotals(request, env);
      }
      if (url.pathname === "/admin" || url.pathname.startsWith("/admin/")) {
        return await admin(request, env, url);
      }
      return json({ error: "not found" }, 404);
    } catch (error) {
      // 500 makes the provider retry later; nothing private is logged.
      console.error(`payments: ${error?.message ?? error}`);
      return json({ error: "server error" }, 500);
    }
  },
};
