/**
 * Deciding where a payment button goes. No page access here, so it can be
 * tested with Node (website/test/checkout.test.mjs).
 */

/** The hosts each provider serves its hosted checkout pages from. */
export const CHECKOUT_HOSTS = {
  razorpay: ["rzp.io", "pages.razorpay.com"],
  cashfree: ["payments.cashfree.com", "payments-test.cashfree.com"],
};

export const CHOICES = [
  "standard",
  "supporter",
  "sponsor1",
  "sponsor5",
  "sponsor10",
  "sponsor100",
  "sponsorCustom",
];

/** "test", "live" or "off": live only when the owner has approved it. */
export function effectiveMode(config) {
  if (config.mode === "test") return "test";
  if (config.mode === "live" && config.liveApproved === true) return "live";
  return "off";
}

/** Whether `link` is an https address on the provider's checkout hosts. */
export function isCheckoutLink(link, provider) {
  const hosts = CHECKOUT_HOSTS[provider];
  if (!hosts || typeof link !== "string" || !link) return false;
  try {
    const url = new URL(link);
    return (
      url.protocol === "https:" && !url.username && !url.password && hosts.includes(url.hostname)
    );
  } catch {
    return false;
  }
}

/** Where the button for `choice` goes, or null when it must not go anywhere. */
export function checkoutLink(config, choice) {
  if (effectiveMode(config) === "off" || !CHOICES.includes(choice)) return null;
  const link = config.links?.[choice];
  return isCheckoutLink(link, config.provider) ? link : null;
}

/** Whether `endpoint` may receive the request form (https only). */
export function isServiceEndpoint(endpoint) {
  try {
    return new URL(endpoint).protocol === "https:";
  } catch {
    return false;
  }
}
