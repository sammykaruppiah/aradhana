/**
 * How the website takes payments. The site is static (GitHub Pages), so
 * this file holds no secrets: only links to the provider's own hosted
 * checkout pages, which are public anyway.
 *
 * mode:
 *   "off"  – no payment buttons lead anywhere; they explain that payments
 *            are not open yet and point to the download (the default).
 *   "test" – buttons open the provider's TEST pages; a banner says no real
 *            money is taken.
 *   "live" – real payments. Also needs liveApproved: true, which the owner
 *            sets only after approving the provider and checking the live
 *            pages (see PAYMENT_SETUP.md). Without it, "live" acts as "off".
 *
 * Links must be https and on the provider's own checkout hosts
 * (checkout.js), so a typo or tampered link cannot send people elsewhere.
 */
export const PAYMENTS = {
  mode: "off",
  liveApproved: false,
  /** "razorpay" or "cashfree". */
  provider: "",
  /** Hosted checkout page for each choice (Razorpay Payment Page or Cashfree Payment Form). */
  links: {
    standard: "",
    supporter: "",
    sponsor1: "",
    sponsor5: "",
    sponsor10: "",
    sponsor100: "",
    sponsorCustom: "",
  },
  /** The payment service's request form address, if it is deployed. */
  requestsEndpoint: "",
  /** The payment service's public totals, if PUBLISH_TOTALS is on there. */
  totalsEndpoint: "",
  /** Cloudflare Turnstile site key, if the service checks Turnstile. */
  turnstileSiteKey: "",
  /**
   * The payment service's feedback address (https://<worker>/api/feedback),
   * for the Feedback button on every page. Empty: the button says feedback
   * is not switched on yet and points to GitHub instead. It needs no payment
   * provider: the service can be deployed for feedback alone.
   */
  feedbackEndpoint: "",
};
