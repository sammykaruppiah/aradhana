/**
 * The pricing and purchase text in the languages of India. Elements with
 * data-i18n="key" hold the English text in the page itself (so it reads
 * without scripts); choosing a language loads i18n/<code>.json and puts
 * its text in with textContent, never as HTML. Elements with
 * data-i18n-root get the language (and right-to-left for Urdu).
 *
 * The translations are machine drafts awaiting review by native speakers.
 */

export const LANGUAGES = [
  ["en", "English"],
  ["hi", "हिन्दी"],
  ["bn", "বাংলা"],
  ["as", "অসমীয়া"],
  ["or", "ଓଡ଼ିଆ"],
  ["mr", "मराठी"],
  ["gu", "ગુજરાતી"],
  ["pa", "ਪੰਜਾਬੀ"],
  ["ta", "தமிழ்"],
  ["te", "తెలుగు"],
  ["kn", "ಕನ್ನಡ"],
  ["ml", "മലയാളം"],
  ["ur", "اردو"],
];
const RIGHT_TO_LEFT = ["ur"];
const STORAGE_KEY = "aradhana.siteLanguage";
const folder = new URL("../i18n/", import.meta.url);

let english = {};
let current = { code: "en", strings: {} };

async function load(code) {
  const response = await fetch(new URL(`${code}.json`, folder));
  if (!response.ok) throw new Error(`${code}: HTTP ${response.status}`);
  return response.json();
}

/** A string in the chosen language (English if it has none), with {values} filled in. */
export function t(key, values = {}) {
  const text = current.strings[key] ?? english[key] ?? key;
  return text.replace(/\{(\w+)\}/g, (whole, name) =>
    name in values ? String(values[name]) : whole,
  );
}

/** The English for `key` (what a translated element goes back to). */
export function englishText(key) {
  return english[key] ?? key;
}

/** Gives `element` the language being shown, and its direction (Urdu: right to left). */
export function setLanguageOf(element) {
  element.lang = current.code;
  element.dir = RIGHT_TO_LEFT.includes(current.code) ? "rtl" : "ltr";
}

/**
 * Keeps "₹500" reading left to right inside right-to-left text: after Urdu
 * letters, digits otherwise lose the rupee sign to the other side.
 */
export function isolateAmounts(text) {
  return text.replace(/₹\s?[\d,]+/g, (amount) => `\u2066${amount}\u2069`);
}

function apply() {
  const { code, strings } = current;
  const rightToLeft = RIGHT_TO_LEFT.includes(code);
  for (const element of document.querySelectorAll("[data-i18n]")) {
    if (element.dataset.english === undefined) element.dataset.english = element.textContent;
    const translated = code === "en" ? undefined : strings[element.dataset.i18n];
    element.textContent = rightToLeft
      ? isolateAmounts(translated ?? element.dataset.english)
      : (translated ?? element.dataset.english);
  }
  for (const root of document.querySelectorAll("[data-i18n-root]")) setLanguageOf(root);
  document.dispatchEvent(new CustomEvent("aradhana:language", { detail: code }));
}

/** Shows the page's translatable text in `code`. */
export async function choose(code) {
  if (!LANGUAGES.some(([known]) => known === code)) code = "en";
  try {
    current = { code, strings: code === "en" ? {} : await load(code) };
  } catch {
    current = { code: "en", strings: {} };
  }
  try {
    localStorage.setItem(STORAGE_KEY, current.code);
  } catch {
    // Not remembered; fine.
  }
  apply();
}

function stored() {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

async function start() {
  english = await load("en").catch(() => ({}));
  const picker = document.querySelector("#pricing-language, #page-language");
  const first = stored() ?? "en";
  if (picker) {
    for (const [code, name] of LANGUAGES) picker.add(new Option(name, code));
    picker.value = first;
    picker.addEventListener("change", () => choose(picker.value));
  }
  if (first !== "en") await choose(first);
}

export const ready = start();
