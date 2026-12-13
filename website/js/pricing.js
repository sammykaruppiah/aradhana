/**
 * The pricing section: where each button goes (checkout.js decides, from
 * payments-config.js), the "payments not open yet" note, the sponsored-
 * access request form, and sponsorship totals when the payment service
 * publishes them. Payment happens on the provider's own page; nothing
 * here sees card, bank or UPI details.
 */
import { checkoutLink, effectiveMode, isServiceEndpoint } from "./checkout.js";
import { PAYMENTS } from "./payments-config.js";
import { ready, t } from "./site-i18n.js";

const mode = effectiveMode(PAYMENTS);
const payDialog = document.getElementById("pay-dialog");
const requestDialog = document.getElementById("request-dialog");
const form = document.getElementById("request-form");
const status = document.getElementById("request-status");

if (mode === "test") document.getElementById("test-banner").hidden = false;

function explain(textKey) {
  const note = payDialog.querySelector('[data-i18n="closed.text"]');
  note.textContent = t(textKey);
  payDialog.showModal();
}

for (const button of document.querySelectorAll("[data-choice]")) {
  button.addEventListener("click", () => {
    let choice = button.dataset.choice;
    if (choice === "sponsor") {
      choice = document.querySelector('input[name="sponsor"]:checked')?.value ?? "sponsor1";
    }
    const link = checkoutLink(PAYMENTS, choice);
    if (link) {
      window.location.assign(link);
    } else {
      explain(mode === "off" ? "closed.text" : "closed.notReady");
    }
  });
}

for (const closer of document.querySelectorAll("dialog [data-close]")) {
  closer.addEventListener("click", () => closer.closest("dialog").close());
}

document.getElementById("request-open").addEventListener("click", async () => {
  status.textContent = "";
  if (PAYMENTS.turnstileSiteKey && isServiceEndpoint(PAYMENTS.requestsEndpoint)) {
    await loadTurnstile();
  }
  requestDialog.showModal();
});

let turnstileLoaded = false;
function loadTurnstile() {
  if (turnstileLoaded) return Promise.resolve();
  turnstileLoaded = true;
  return new Promise((resolve) => {
    const script = document.createElement("script");
    script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
    script.onload = () => {
      window.turnstile?.render("#turnstile", { sitekey: PAYMENTS.turnstileSiteKey });
      resolve();
    };
    script.onerror = resolve;
    document.head.append(script);
  });
}

form.addEventListener("submit", async (event) => {
  event.preventDefault();
  if (!isServiceEndpoint(PAYMENTS.requestsEndpoint)) {
    status.textContent = t("request.notOpen");
    return;
  }
  const fields = Object.fromEntries(new FormData(form));
  const body = {
    churches: Number(fields.churches || 1),
    region: fields.region || undefined,
    message: fields.message || undefined,
    email: fields.email || undefined,
    website: fields.website || "",
    turnstile: fields["cf-turnstile-response"] || undefined,
  };
  const send = document.getElementById("request-send");
  send.disabled = true;
  status.textContent = t("request.sending");
  try {
    const response = await fetch(PAYMENTS.requestsEndpoint, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
    if (response.ok) {
      status.textContent = t("request.sent");
      form.reset();
    } else {
      const answer = await response.json().catch(() => ({}));
      status.textContent = typeof answer.error === "string" ? answer.error : t("request.failed");
    }
  } catch {
    status.textContent = t("request.failed");
  } finally {
    send.disabled = false;
  }
});

// Totals only from the payment service's own records, and only if published.
let totals = null;
function showTotals() {
  const line = document.getElementById("sponsor-totals");
  if (!totals) return;
  line.textContent = t("sponsor.totals", {
    funded: totals.placesFunded.toLocaleString("en-IN"),
    given: totals.placesFulfilled.toLocaleString("en-IN"),
  });
  line.hidden = false;
}
if (isServiceEndpoint(PAYMENTS.totalsEndpoint)) {
  fetch(PAYMENTS.totalsEndpoint)
    .then((response) => (response.ok ? response.json() : null))
    .then((data) => {
      if (
        data &&
        Number.isInteger(data.placesFunded) &&
        Number.isInteger(data.placesFulfilled) &&
        data.placesFunded > 0
      ) {
        totals = data;
        ready.then(showTotals);
      }
    })
    .catch(() => {});
}
document.addEventListener("aradhana:language", showTotals);
