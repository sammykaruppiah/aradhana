# Taking payments for Aradhana (owner's guide)

For an owner based in India, selling to churches in India, in rupees.
Nothing here is switched on yet: the website ships with payments **off**
(`website/js/payments-config.js`, `mode: "off"`), and live payments also need
`liveApproved: true`, which only the owner sets.

> **Professional review needed.** The tax and legal notes below are a starting
> point, not advice. Ask a chartered accountant (GST, income tax) and a lawyer
> (the legal pages in `website/legal/`) before going live.

## How it fits together

```
church's browser ──> aradhana website (GitHub Pages, static, no secrets)
        │  "Get Aradhana — ₹500"
        ▼
provider's hosted checkout (Razorpay Payment Page or Cashfree Payment Form)
        │  UPI, cards, net banking, wallets. Receipt emailed by the provider.
        ├──> redirect back to /thanks.html (download steps; NOT proof of payment)
        └──> signed webhook ──> optional payment service (Cloudflare Worker + D1)
                                 records, sponsorship places, CSV, admin
```

- The desktop app has no payment code, no licence check and no activation. It
  never contacts the website or the payment service.
- Downloads stay public on GitHub Releases (GPL). Paying is how churches
  support the project; it is not a lock.
- Start with **hosted checkout only**. The provider's dashboard gives you
  payments, refunds, fees and settlements. Add the optional payment service
  (`services/payments`) only if you want sponsored-place counts, the
  sponsored-access request form or your own CSV exports.

## 1. Choose a provider

Both of these onboard Indian individuals and businesses, settle in INR to an
Indian bank account, and offer hosted pages with no code:

| | Razorpay | Cashfree Payments |
| --- | --- | --- |
| No-code hosted page | Payment Pages (`rzp.io/…`, `pages.razorpay.com/…`) | Payment Forms (`payments.cashfree.com/forms/…`) |
| Methods | UPI, cards, net banking, wallets, EMI | UPI, cards, net banking, wallets, Pay Later |
| Individual / unregistered seller | Yes: PAN and KYC, personal bank account allowed | Yes: PAN and KYC (check current rules) |
| Webhook signature | `X-Razorpay-Signature`: hex HMAC-SHA256 of the body | `x-webhook-signature`: base64 HMAC-SHA256 of timestamp + body |
| Supported here | `services/payments/src/providers/razorpay.js` | `…/cashfree.js` (Payment Gateway events; check Payment Forms events in the sandbox) |

Standard pricing for both is roughly 2% of each payment plus 18% GST on that
fee for most domestic methods. Check the current rates on their websites,
since they change, and UPI is sometimes cheaper. Settlement is usually two working days
after payment (T+2). **Recommendation:** Razorpay, as the payment service's
Razorpay adapter matches its documented webhook format most closely and
Payment Pages put custom fields into `notes`, which the ledger reads.

Tell me which provider you approve; nothing is set up until you do.

## 2. Register (merchant onboarding)

You will need:
- PAN (personal PAN for an individual / sole proprietor), Aadhaar for KYC
  (CKYC or video KYC), and a bank account in the same name.
- A business category such as "Software" / "Digital goods".
- The website URL. Payment companies check that the site shows: what is sold
  and its price, contact details, terms, privacy, refund/cancellation and
  delivery policies. Drafts are in `website/legal/`. **Fill in every
  highlighted `[placeholder]`** (legal name, address, email, grievance officer,
  GST status, city) and have them reviewed before submitting.
- If registered for GST: the GSTIN.

Activation usually takes a few working days after the banking partner
approves the account.

## 3. Credentials and secrets

| Secret | Where it lives | Never |
| --- | --- | --- |
| Provider API key/secret | Provider dashboard only. Hosted pages need no API key at all | in the repository, website, chat or email |
| Webhook secret (test and live are different) | Cloudflare: `wrangler secret put RAZORPAY_WEBHOOK_SECRET` | in `wrangler.toml` or any committed file |
| `RATE_LIMIT_SALT` | Cloudflare secret (any long random text) | |
| Cloudflare API token (if deploying from GitHub Actions) | GitHub Actions secret | |

The website only ever holds **public** hosted-page links. If a secret leaks,
roll it in the provider dashboard and update the Worker secret.

## 4. Create the hosted pages (test mode first)

Create one page per choice, in **test mode**:

| Config key | Amount | Page settings |
| --- | --- | --- |
| `standard` | ₹500 fixed | |
| `supporter` | ₹1,000 fixed | Optional fields: "List my name or church as a supporter" (checkbox) and "Name to show" |
| `sponsor1`, `sponsor5`, `sponsor10`, `sponsor100` | ₹500, ₹2,500, ₹5,000, ₹50,000 fixed | |
| `sponsorCustom` | Customer decides (minimum ₹500) | |

So the ledger can tell a ₹500 sponsorship from a ₹500 Standard purchase, give
each page's payments the note/field `aradhana_tier` = `standard`,
`supporter` or `sponsor` (a hidden or fixed field, depending on what the
provider offers). For the supporter consent use the keys
`aradhana_acknowledge` (yes/no) and `aradhana_display_name`. Without
`aradhana_tier` the ledger falls back to the amount (₹500 = Standard,
₹1,000 = Supporter, anything else = sponsor). Correct a miscounted ₹500
sponsorship with an admin adjustment. **Check what a test payment's webhook
really contains** (the Worker logs each event) before relying on this.

Set each page's success/redirect URL to `https://<site>/thanks.html`. That
page never says a payment succeeded: the provider's emailed receipt is the
proof.

Then put the test links in `website/js/payments-config.js`:

```js
mode: "test",
provider: "razorpay",
links: { standard: "https://rzp.io/…", supporter: "…", sponsor1: "…", … },
```

Links are only followed if they are https on the provider's own checkout
hosts (`website/js/checkout.js`). Try it on a local copy
(`python3 -m http.server -d website`) or a Vercel preview of the branch.
GitHub Pages publishes only `main`, so do not merge test settings.

## 5. Test

With the provider's test credentials (test cards and test UPI ids are in
their documentation):
- [ ] Each button opens the right page and amount; the test banner shows.
- [ ] A successful payment sends a receipt email and redirects to `thanks.html`.
- [ ] A failed or cancelled payment is not recorded as received.
- [ ] (Payment service) The webhook is accepted (200), appears in
      `/admin/summary` and `payments.csv`; sending it again is marked
      duplicate; a request with a wrong signature gets 401.
- [ ] A test refund (full and partial) updates the status and sponsored places.
- [ ] Phone (390 px wide) and desktop layouts; Hindi and Urdu pricing text.

`node --test "services/payments/test/*.test.js"` and
`node --test website/test/checkout.test.mjs` cover the logic with documented
sample payloads. They are not a substitute for a real sandbox run.

## 6. Optional: deploy the payment service (free tier)

Only with your approval. Cloudflare Workers, D1 and Access (up to 50 users)
are free at this scale.

```bash
cd services/payments
cp wrangler.toml.example wrangler.toml      # wrangler.toml stays uncommitted
npx wrangler login
npx wrangler d1 create aradhana-payments-test   # put the id in wrangler.toml
npx wrangler d1 execute aradhana-payments-test --remote --file schema.sql
npx wrangler secret put RAZORPAY_WEBHOOK_SECRET
npx wrangler secret put RATE_LIMIT_SALT
npx wrangler deploy
```

Then:
1. Provider dashboard → Webhooks → URL `https://<worker>/webhooks/razorpay`,
   the same secret, events `payment.captured`, `payment.failed`,
   `refund.processed` (Cashfree: payment success/failed and refund status).
2. Cloudflare Zero Trust → Access → add a self-hosted application for
   `<worker>/admin*`, allow only your email (one-time PIN login). Copy the
   team domain and the application's AUD tag into `ACCESS_TEAM_DOMAIN` and
   `ACCESS_AUD`, then deploy again. Admin stays closed until both are set.
3. In `payments-config.js`, set `requestsEndpoint` to
   `https://<worker>/api/sponsorship/requests` (and `totalsEndpoint` only if
   you set `PUBLISH_TOTALS = "true"`). Optionally add Cloudflare Turnstile.

The live deployment is separate (`wrangler deploy --env live`), with its
own database, webhook and secret, so test events can never reach live records.

## 6a. Feedback (works without any payment provider)

The website's **Feedback** button (every page, `website/js/feedback.js`)
sends questions, suggestions and problems to the same Worker. Until
`feedbackEndpoint` is set in `website/js/payments-config.js`, the button
honestly says feedback is not switched on yet and points to GitHub's
public issues page instead.

To switch it on (Cloudflare free plan; with your approval):

1. Deploy the Worker as in step 6. For feedback alone you only need the D1
   database (with `schema.sql`), `RATE_LIMIT_SALT` and the Access
   application for `/admin*`; no provider, webhook or webhook secret.
   An existing database gets the feedback table by running `schema.sql`
   again (it only adds what is missing).
2. In `payments-config.js`, set
   `feedbackEndpoint: "https://<worker>/api/feedback"`.
3. Open `https://<worker>/admin`, sign in through Access: feedback is
   listed under **Feedback**, newest first. Mark each one read, answered or
   closed, add a note only you see, reply by email when one was given, or
   download them all as CSV.

Fill in how long feedback is kept in `website/legal/privacy.html`.

## 7. Go live (owner's checklist)

- [ ] Provider approved by the owner; live KYC activated.
- [ ] Legal pages filled in and reviewed; CA consulted on GST and income tax.
- [ ] Live hosted pages created with the same fields; live webhook + secret
      (if using the service).
- [ ] `payments-config.js`: live links, `mode: "live"`, `liveApproved: true`,
      reviewed in a pull request, then merged to `main`.
- [ ] One real ₹500 purchase, its receipt, and its refund.
- [ ] Nobody announces sponsorship numbers that the records do not support.

## Settlements, refunds and records

- **Settlements:** the provider pays out to your bank account (typically
  T+2), minus its fee and GST on the fee. Reconcile its settlement report
  with `payments.csv` monthly.
- **Refunds:** issue them in the provider dashboard (see
  `website/legal/refunds.html`). The refund webhook updates the ledger and
  reduces sponsored places. Normal refunds reach the payer in about 5–7
  working days.
- **Disputes/chargebacks:** answer them in the provider dashboard with the
  receipt and the delivery policy (digital, instant download).
- **Records kept** (payment service): transaction id, amount, currency,
  status, date, provider, refund status, tier and sponsored places.
  Optionally the email (`STORE_EMAIL=true`) and, with consent, a supporter's
  display name. Never card, bank, UPI or phone details.

## Tax notes (to confirm with a CA)

- **GST:** registration is generally required above ₹20 lakh a year of
  supplies of services (₹10 lakh in special-category states). Inter-state
  supplies of services below the threshold are exempted from compulsory
  registration (Notification 10/2017–Integrated Tax). Whether selling
  downloadable software counts as a supply of goods or services, and whether
  any registration rule applies regardless of turnover, needs a CA's view.
  If registered, prices on the site must say whether GST is included.
- **Income tax:** sales are business income of the seller (an individual
  pays tax on it in their own return). Ask about presumptive taxation.
- **No 80G / tax-deduction claims.** Sponsorships are purchases of copies
  for other churches, not charitable donations, unless a registered trust or
  society with 80G approval sells them.
