/**
 * Choosing a language in Get More Bibles (`operator/library/GetBibles.svelte`):
 * which languages eBible.org's list has, which of them are languages of
 * India, and which one to show first for the interface language.
 */
import type { CatalogBible } from "@simpleworship/protocol";

/**
 * The ISO 639-3 codes of the languages eBible.org lists under India
 * (https://ebible.org/Scriptures/country.php?c=IN, December 2026) that have
 * a Bible, Testament or portions that may be shared freely. eBible.org's
 * list itself says nothing about countries, so this is kept here. French
 * and Portuguese, which eBible.org also lists under India, are left to
 * "Other languages".
 */
export const LANGUAGES_OF_INDIA: ReadonlySet<string> = new Set([
  "ahr",
  "asm",
  "bdv",
  "ben",
  "bfz",
  "bgc",
  "bgg",
  "bhd",
  "bhi",
  "bht",
  "bhu",
  "bod",
  "bpx",
  "cdz",
  "cfm",
  "dhn",
  "dso",
  "eng",
  "gaq",
  "gbl",
  "goj",
  "gok",
  "guj",
  "hin",
  "hlb",
  "hlt",
  "hne",
  "hoy",
  "hru",
  "juy",
  "kan",
  "kfc",
  "kff",
  "kfw",
  "kxv",
  "lbm",
  "lif",
  "mal",
  "mar",
  "mni",
  "nag",
  "nit",
  "nlx",
  "npi",
  "ory",
  "pan",
  "peg",
  "pub",
  "pwr",
  "rei",
  "san",
  "sch",
  "sle",
  "taj",
  "tam",
  "tcz",
  "tel",
  "tgj",
  "thr",
  "tvt",
  "unx",
  "urd",
  "vaa",
  "wbq",
  "zyp",
]);

/** Each interface language's ISO 639-3 code, to open on its Bibles. */
export const INTERFACE_LANGUAGE_CODES: Readonly<Record<string, string>> = {
  en: "eng",
  fr: "fra",
  tw: "twi",
  hi: "hin",
  bn: "ben",
  as: "asm",
  or: "ory",
  mr: "mar",
  gu: "guj",
  pa: "pan",
  ta: "tam",
  te: "tel",
  kn: "kan",
  ml: "mal",
  ur: "urd",
};

/** Every language, every language of India, or one language (its code). */
export type LanguageChoice = "all" | "india" | (string & {});

/** A language in the list, with how many of the given Bibles are in it. */
export interface CatalogLanguage {
  code: string;
  /** In the language itself, e.g. "தமிழ்". */
  name: string;
  /** In English, e.g. "Tamil". */
  english: string;
  inIndia: boolean;
  count: number;
}

/** Whether `bible` is in the chosen language (or languages). */
export function inLanguage(bible: CatalogBible, choice: LanguageChoice): boolean {
  if (choice === "all") return true;
  if (choice === "india") return LANGUAGES_OF_INDIA.has(bible.languageCode);
  return bible.languageCode === choice;
}

/** The languages of `bibles`, by English name, each with its count. */
export function languagesOf(bibles: readonly CatalogBible[]): CatalogLanguage[] {
  const languages = new Map<string, CatalogLanguage>();
  for (const bible of bibles) {
    const known = languages.get(bible.languageCode);
    if (known) {
      known.count += 1;
      continue;
    }
    languages.set(bible.languageCode, {
      code: bible.languageCode,
      name: bible.language || bible.languageEnglish || bible.languageCode,
      english: bible.languageEnglish || bible.language || bible.languageCode,
      inIndia: LANGUAGES_OF_INDIA.has(bible.languageCode),
      count: 1,
    });
  }
  return [...languages.values()].sort((a, b) =>
    a.english.localeCompare(b.english, "en", { sensitivity: "base" }),
  );
}

/** "தமிழ் · Tamil", or just "English" when both names are the same. */
export function languageLabel(language: { name: string; english: string }): string {
  return language.english && language.english !== language.name
    ? `${language.name} · ${language.english}`
    : language.name;
}

/**
 * The language to open on: the one chosen last time if the list still has
 * it, else the interface language's if the list has it, else every
 * language.
 */
export function startingLanguage(
  bibles: readonly CatalogBible[],
  interfaceLanguage: string,
  last: string | null,
): LanguageChoice {
  const codes = new Set(bibles.map((bible) => bible.languageCode));
  if (last === "all" || last === "india") return last;
  if (last && codes.has(last)) return last;
  const own = INTERFACE_LANGUAGE_CODES[interfaceLanguage];
  return own && codes.has(own) ? own : "all";
}
