# Aradhana's business model

**Every Church. Every Language. Pay Once. Worship Forever.**

Aradhana is professional, open-source worship presentation software built
for the churches of India. One affordable payment. No recurring fees. Works
completely offline.

## Prices

| Edition | Price | What it is |
| --- | --- | --- |
| Standard | ₹500 once | Lifetime, one church |
| Supporter | ₹1,000 once | Standard plus a ₹500 contribution; optional thank-you listing only with consent |
| Sponsor a Church | ₹500 per church | 1 church ₹500 · 5 ₹2,500 · 10 ₹5,000 · 100 ₹50,000 · or any amount |
| Sponsored access | ₹0 | For churches in financial difficulty, no proof asked |

Every edition is **the same software with every feature**. There is no
subscription, renewal, advertising, premium tier, mandatory account, online
activation, hardware lock, device limit or periodic check, and the desktop
app has no payment code at all.

## Why people pay for software they may copy

Aradhana is licensed under the GNU GPL v3.0 or later and built on SimpleWorship (also
GPL). The GPL lets anyone run, copy, change, share and sell it, so a
payment cannot be a licence fee or a lock. The model is honest
patronage of a product worth paying for:

- The website asks churches that can pay to pay once, says plainly that
  buying is not the only lawful way to get a copy, and points churches that
  cannot pay straight to the download.
- What a payment funds: development, Indian-language Bibles and
  translations, builds for Windows/macOS/Linux, and code signing.
- No fake testimonials, sales counters, scarcity or discounts. Sponsorship
  totals are shown only from real records (`PUBLISH_TOTALS`, off by default).

Expect many churches to download without paying. That is lawful and
intended. Sustainability depends on churches that value it, supporters and
sponsors, not on restrictions.

## GPL and licensing obligations (keep these)

- Publish the complete corresponding source for every release (the public
  GitHub repository and tags do this). Keep `LICENSE`, copyright notices and
  upstream attribution to SimpleWorship and its contributors.
- Add no further restrictions: no terms that forbid copying, resale or
  modification, and no DRM in the app.
- Keep `THIRD_PARTY_NOTICES.md` current (`node scripts/third-party-notices.mjs --check`).
- Bibles: the bundled Indian Bibles are CC BY-SA 4.0 (attribution and
  ShareAlike: shipped unchanged with their copyright lines; commercial
  distribution is allowed). KJV, WEB and Louis Segond are public domain
  (the KJV has Crown rights in the UK). None of the bundled Bibles is
  NonCommercial. Bibles downloaded inside the app come from eBible.org's
  "redistributable" list and are fetched by the user, not sold.
- Fonts: SIL Open Font License (may be bundled with sold software; may not be
  sold on their own).
- Songs: Aradhana sells no lyrics. Churches remain responsible for song
  copyright (CCLI or similar).
- The name "Aradhana" is a common word. The owner may wish to take advice
  before relying on it as a brand. The GPL does not grant trademark rights,
  but this project has none to grant either.

## Expenses (approximate, to be confirmed)

| Item | Cost | Needed? |
| --- | --- | --- |
| GitHub (repository, Releases, Pages, Actions) | ₹0 | Yes |
| Cloudflare Workers + D1 + Access | ₹0 at this scale | Only for the optional payment service |
| Payment provider fees | about 2% + 18% GST on the fee, per payment (check current rates) | When live |
| Own domain | about ₹800–1,500 a year | Optional |
| Apple Developer Program (macOS signing and notarisation) | US$99 a year | Recommended |
| Windows code signing | varies; cloud signing services are cheapest | Recommended (removes SmartScreen warnings) |
| CA / lawyer review | one-off | Before going live |

No paid databases, servers or recurring services are used without the
owner's approval.

## Sustainability, plainly

- After provider fees, a ₹500 sale nets roughly ₹488 before income tax
  (illustrative, at 2% + GST on the fee). Covering the two recommended
  signing costs (on the order of ₹20,000–30,000 a year) takes about 40–60
  Standard purchases a year.
- Sponsorships let city churches pay for village churches. Each ₹500 is one
  place, given on request, with recipients never named without permission.
- No promise is made of perpetual development or unlimited support; updates
  ship when they are ready and are free to everyone.

## What would change the model (owner decisions)

- A registered trust or society (with 80G) could accept tax-deductible gifts.
  Until then, nothing may be called a tax-deductible donation.
- Priority support for paying churches could be offered later as a service.
  The software itself stays identical for everyone.
- Any reminder inside the app (for example a "Support Aradhana" link in
  About) would be optional, never a nag, and never limit features.
