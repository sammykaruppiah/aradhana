import assert from "node:assert/strict";
import { test } from "node:test";
import { checkoutLink, effectiveMode, isCheckoutLink } from "../js/checkout.js";
import { PAYMENTS } from "../js/payments-config.js";

const links = {
  standard: "https://rzp.io/rzp/abc123",
  supporter: "https://pages.razorpay.com/aradhana-supporter",
};

test("the published configuration takes no payments", () => {
  assert.equal(effectiveMode(PAYMENTS), "off");
  for (const choice of Object.keys(PAYMENTS.links))
    assert.equal(checkoutLink(PAYMENTS, choice), null);
});

test("live needs the owner's approval as well", () => {
  assert.equal(effectiveMode({ mode: "live" }), "off");
  assert.equal(effectiveMode({ mode: "live", liveApproved: "yes" }), "off");
  assert.equal(effectiveMode({ mode: "live", liveApproved: true }), "live");
  assert.equal(effectiveMode({ mode: "test" }), "test");
});

test("only https links on the chosen provider's checkout hosts", () => {
  const config = { mode: "test", provider: "razorpay", links };
  assert.equal(checkoutLink(config, "standard"), links.standard);
  assert.equal(checkoutLink(config, "supporter"), links.supporter);
  assert.equal(checkoutLink(config, "sponsor5"), null, "no link set");
  assert.equal(isCheckoutLink("http://rzp.io/x", "razorpay"), false);
  assert.equal(isCheckoutLink("https://rzp.io.evil.example/x", "razorpay"), false);
  assert.equal(isCheckoutLink("https://user@rzp.io/x", "razorpay"), false);
  assert.equal(
    isCheckoutLink("https://payments.cashfree.com/forms/x", "razorpay"),
    false,
    "other provider",
  );
  assert.equal(isCheckoutLink("javascript:alert(1)", "razorpay"), false);
  assert.equal(isCheckoutLink("https://payments.cashfree.com/forms/aradhana", "cashfree"), true);
});

test("rupee amounts stay whole in right-to-left text", async () => {
  // site-i18n.js reads the page only when started; importing it is safe here.
  globalThis.document ??= { querySelector: () => null, querySelectorAll: () => [] };
  globalThis.fetch ??= async () => ({ ok: false });
  const { isolateAmounts } = await import("../js/site-i18n.js");
  assert.equal(isolateAmounts("سپورٹر بنیں — ₹1,000"), "سپورٹر بنیں — ⁦₹1,000⁩");
  assert.equal(isolateAmounts("no amount"), "no amount");
});
