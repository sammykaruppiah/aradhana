import type { CatalogBible } from "@simpleworship/protocol";
import { describe, expect, it } from "vitest";
import { inLanguage, languageLabel, languagesOf, startingLanguage } from "./bible-languages.ts";

function bible(id: string, languageCode: string, language: string, english: string): CatalogBible {
  return {
    id,
    languageCode,
    language,
    languageEnglish: english,
    name: id,
    title: id,
    abbreviation: id.toUpperCase(),
    copyright: "",
    coverage: "bible",
    rightToLeft: false,
    installed: false,
  };
}

const BIBLES = [
  bible("tam2017", "tam", "தமிழ்", "Tamil"),
  bible("tamtcv", "tam", "தமிழ்", "Tamil"),
  bible("hlb", "hlb", "Halbi", "Halbi"),
  bible("fraLSG", "fra", "français", "French"),
  bible("engbsb", "eng", "English", "English"),
];

describe("Bible languages", () => {
  it("lists each language once, by English name, with its count", () => {
    const languages = languagesOf(BIBLES);
    expect(languages.map((language) => [language.code, language.count])).toEqual([
      ["eng", 1],
      ["fra", 1],
      ["hlb", 1],
      ["tam", 2],
    ]);
    expect(languages.find((language) => language.code === "tam")?.inIndia).toBe(true);
    expect(languages.find((language) => language.code === "hlb")?.inIndia).toBe(true);
    expect(languages.find((language) => language.code === "fra")?.inIndia).toBe(false);
  });

  it("filters by one language, the languages of India, or none", () => {
    const ids = (choice: string) =>
      BIBLES.filter((one) => inLanguage(one, choice)).map((one) => one.id);
    expect(ids("tam")).toEqual(["tam2017", "tamtcv"]);
    expect(ids("india")).toEqual(["tam2017", "tamtcv", "hlb", "engbsb"]);
    expect(ids("all")).toHaveLength(BIBLES.length);
  });

  it("names a language in itself and in English", () => {
    expect(languageLabel({ name: "தமிழ்", english: "Tamil" })).toBe("தமிழ் · Tamil");
    expect(languageLabel({ name: "English", english: "English" })).toBe("English");
  });

  it("opens on the last choice, else the interface language, else everything", () => {
    expect(startingLanguage(BIBLES, "ta", null)).toBe("tam");
    expect(startingLanguage(BIBLES, "ta", "hlb")).toBe("hlb");
    expect(startingLanguage(BIBLES, "ta", "india")).toBe("india");
    expect(startingLanguage(BIBLES, "ta", "gone"), "a language no longer listed").toBe("tam");
    expect(startingLanguage(BIBLES, "kn", null), "no Kannada Bible in this list").toBe("all");
  });
});
