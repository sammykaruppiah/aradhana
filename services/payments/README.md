# Aradhana payment service (optional, not deployed)

A small Cloudflare Worker for the **website** only. The desktop app never
contacts it, needs no account or activation, and keeps working if this
service or the payment provider is down. Downloads stay public on GitHub
Releases.

It is only needed if the owner wants records beyond the provider's own
dashboard (sponsored-place counts, sponsored-access requests, CSV
exports). With hosted checkout alone (Razorpay Payment Pages or Cashfree
Payment Forms), the provider's dashboard and emailed receipts are enough to
start with.

| Route | What |
| --- | --- |
| `POST /webhooks/razorpay`, `/webhooks/cashfree` | Signed payment and refund events → ledger |
| `POST /api/sponsorship/requests` | A church asks for sponsored access (all fields optional) |
| `GET /api/sponsorship` | Lifetime sponsored-place totals, only with `PUBLISH_TOTALS=true` |
| `/admin`, `/admin/summary`, `/admin/*.csv` | Totals and exports, behind Cloudflare Access |

Security, briefly:
- A redirect back from checkout is never proof of payment; only webhooks
  whose HMAC signature checks out (constant-time compare) are recorded.
- Idempotent: every change is an upsert keyed by the provider's ids, and
  delivery ids are kept. Cashfree deliveries older than 5 minutes are
  refused (replay). Amounts must be INR, positive, at most ₹10 lakh, and
  cannot change for a recorded payment; a late "failed" never undoes a
  received payment.
- No card, bank, UPI or phone details are read or kept. Email is not kept
  unless `STORE_EMAIL=true`. Request addresses are kept only as a salted
  hash, for a limit of 3 requests a day.
- Admin needs a valid Cloudflare Access token (RS256, audience, issuer,
  expiry checked in the Worker). Changes need JSON from the same origin.
  CSV cells that could run as formulas are written as text.
- Body limits: 64 KB for webhooks, 4 KB for forms. Strict CORS to the
  website. Secrets only as Worker secrets, never in the repository.

Tests (Node 22, no packages): `node --test "services/payments/test/*.test.js"`.
They run the real SQL in `schema.sql` on Node's SQLite.

Deploying is in [PAYMENT_SETUP.md](../../PAYMENT_SETUP.md). It costs nothing
on Cloudflare's free plan (Workers, D1 and Access for up to 50 users), but
**do not deploy until the owner approves.**
