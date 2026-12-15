# Website pricing text in the languages of India

`en.json` is the English (it matches the text in `index.html` and
`thanks.html`, which pages show without scripts). The other files are
**machine drafts awaiting review by native speakers**: hi, bn, as, or, mr,
gu, pa, ta, te, kn, ml, ur. Their words follow the app's own translations
(`packages/i18n/src/messages`).

The `feedback.*` keys (the Feedback button and form on every page) were
added later, also as machine drafts awaiting review.

Keep `{funded}` and `{given}`, rupee amounts, "Aradhana", UPI/OTP/PIN, file
types and the English Windows/Mac button labels as they are.

Please check especially:
1. "Sponsored access" (`button.request`, `request.title`): translated
   closely; it may read stiffly.
2. "Church places" (`sponsor.totals`).
3. "Not tax-deductible" (`sponsor.note`): a legal reviewer should confirm
   the right term (no deduction such as under 80G).
4. "Proof of hardship" became "proof of financial hardship" in most
   languages.
5. "Renewal": Tamil and Telugu use the English word.
6. Case endings on Latin words in Assamese, Odia and Malayalam, and Urdu
   with Latin words inside right-to-left text.
