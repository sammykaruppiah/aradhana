/**
 * The Feedback button on every page: a question, a suggestion or a problem,
 * sent to the payment service (`feedbackEndpoint` in payments-config.js),
 * where only the owner reads it, in the admin pages. Nothing is published.
 *
 * Until the service is set up, the form does not pretend to send: it says
 * feedback is not switched on yet and offers GitHub's public issues page.
 *
 * The button and the form are made here, so every page only loads this
 * script. Their text follows the page's language (site-i18n.js).
 */
import { isServiceEndpoint } from "./checkout.js";
import { PAYMENTS } from "./payments-config.js";
import { englishText, ready, setLanguageOf, t } from "./site-i18n.js";

const ISSUES = "https://github.com/sammykaruppiah/aradhana/issues";
const PRIVACY = new URL("../legal/privacy.html#feedback", import.meta.url).href;
const open = isServiceEndpoint(PAYMENTS.feedbackEndpoint);

/** An element whose text is translated: `key` from i18n/<language>.json. */
function text(tag, key, attributes = {}) {
  const element = document.createElement(tag);
  element.dataset.i18n = key;
  element.dataset.english = englishText(key);
  element.textContent = t(key);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  return element;
}

function field(labelKey, control) {
  const label = document.createElement("label");
  label.append(text("span", labelKey), control);
  return label;
}

function build() {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "feedback-button";
  button.dataset.i18nRoot = "";
  button.setAttribute("aria-haspopup", "dialog");
  const icon = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  icon.setAttribute("viewBox", "0 0 24 24");
  icon.setAttribute("aria-hidden", "true");
  const bubble = document.createElementNS("http://www.w3.org/2000/svg", "path");
  bubble.setAttribute(
    "d",
    "M4 4h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H9l-5 4v-4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zm3 5h10M7 13h6",
  );
  icon.append(bubble);
  button.append(icon, text("span", "feedback.button"));

  const dialog = document.createElement("dialog");
  dialog.className = "feedback-sheet";
  dialog.dataset.i18nRoot = "";
  dialog.setAttribute("aria-labelledby", "feedback-title");
  const form = document.createElement("form");
  form.noValidate = false;
  const title = text("h2", "feedback.title", { id: "feedback-title" });
  const intro = text("p", "feedback.intro");

  const kind = document.createElement("fieldset");
  kind.append(text("legend", "feedback.kind"));
  for (const [value, key] of [
    ["question", "feedback.question"],
    ["suggestion", "feedback.suggestion"],
    ["problem", "feedback.problem"],
  ]) {
    const choice = document.createElement("label");
    const radio = document.createElement("input");
    radio.type = "radio";
    radio.name = "kind";
    radio.value = value;
    radio.checked = value === "question";
    choice.append(radio, text("span", key));
    kind.append(choice);
  }

  const message = document.createElement("textarea");
  Object.assign(message, { name: "message", rows: 5, maxLength: 2000, required: true });
  const name = document.createElement("input");
  Object.assign(name, { name: "name", maxLength: 80, autocomplete: "name" });
  const email = document.createElement("input");
  Object.assign(email, { name: "email", type: "email", maxLength: 254, autocomplete: "email" });

  // A field people never see: only form-filling robots fill it.
  const trap = document.createElement("label");
  trap.className = "trap";
  trap.setAttribute("aria-hidden", "true");
  const trapInput = document.createElement("input");
  Object.assign(trapInput, { name: "website", tabIndex: -1, autocomplete: "off" });
  trap.append("Website ", trapInput);

  const turnstile = document.createElement("div");
  turnstile.id = "feedback-turnstile";
  const privacy = document.createElement("p");
  privacy.className = "small";
  const privacyLink = text("a", "feedback.privacy", { href: PRIVACY });
  privacy.append(privacyLink);
  const status = document.createElement("p");
  status.className = "status";
  status.setAttribute("role", "status");

  const actions = document.createElement("div");
  actions.className = "actions";
  const send = text("button", "feedback.send", { type: "submit", class: "send" });
  const close = text("button", "dialog.close", { type: "button", class: "ghost" });
  close.addEventListener("click", () => dialog.close());

  if (open) {
    actions.append(send, close);
    form.append(
      title,
      intro,
      kind,
      field("feedback.message", message),
      field("feedback.name", name),
      field("feedback.email", email),
      trap,
      turnstile,
      privacy,
      status,
      actions,
    );
  } else {
    // Honest: nothing can be sent from here yet.
    const closed = text("p", "feedback.notOpen");
    const issues = text("a", "feedback.github", {
      href: ISSUES,
      rel: "noopener",
      target: "_blank",
    });
    const line = document.createElement("p");
    line.append(issues);
    actions.append(close);
    form.append(title, closed, line, actions);
  }
  dialog.append(form);

  button.addEventListener("click", async () => {
    status.textContent = "";
    if (open && PAYMENTS.turnstileSiteKey) await loadTurnstile();
    dialog.showModal();
    (open ? message : close).focus();
  });
  dialog.addEventListener("click", (event) => {
    if (event.target === dialog) dialog.close(); // a click on the backdrop
  });

  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (!open) return;
    const fields = Object.fromEntries(new FormData(form));
    if (!String(fields.message ?? "").trim()) {
      status.textContent = t("feedback.empty");
      message.focus();
      return;
    }
    send.disabled = true;
    status.textContent = t("feedback.sending");
    try {
      const response = await fetch(PAYMENTS.feedbackEndpoint, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          kind: fields.kind || "question",
          message: fields.message,
          name: fields.name || undefined,
          email: fields.email || undefined,
          page: location.pathname,
          website: fields.website || "",
          turnstile: fields["cf-turnstile-response"] || undefined,
        }),
      });
      if (response.ok) {
        status.textContent = t("feedback.sent");
        form.reset();
        window.turnstile?.reset?.("#feedback-turnstile");
      } else {
        const answer = await response.json().catch(() => ({}));
        status.textContent = typeof answer.error === "string" ? answer.error : t("feedback.failed");
      }
    } catch {
      status.textContent = t("feedback.failed");
    } finally {
      send.disabled = false;
    }
  });

  setLanguageOf(button);
  setLanguageOf(dialog);
  document.body.append(button, dialog);
}

let turnstileLoaded = false;
function loadTurnstile() {
  if (turnstileLoaded) return Promise.resolve();
  turnstileLoaded = true;
  const render = () =>
    window.turnstile?.render("#feedback-turnstile", { sitekey: PAYMENTS.turnstileSiteKey });
  if (window.turnstile) {
    render();
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    const script = document.createElement("script");
    script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
    script.onload = () => {
      render();
      resolve();
    };
    script.onerror = resolve;
    document.head.append(script);
  });
}

/** The button's own styles, then the button (so it never shows unstyled). */
function start() {
  const styles = document.createElement("link");
  styles.rel = "stylesheet";
  styles.href = new URL("../feedback.css", import.meta.url).href;
  styles.addEventListener("load", () => ready.then(build), { once: true });
  document.head.append(styles);
}

start();
