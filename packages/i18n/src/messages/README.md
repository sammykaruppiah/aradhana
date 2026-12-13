# Translating Aradhana

Each file here holds the interface's words in one language:

- `en.json`: English, complete. Every other file has the same keys.
- `fr.json`: French, complete.
- `tw.json`: Twi. Fill in the empty `""` values.

## How to translate

Open `tw.json` in any text editor and replace each empty `""` with the
Twi words for the English line with the same key in `en.json`. Leave a
line empty if you are unsure: Aradhana shows the English there.

```json
"toolbar.black": "Tuntum",
```

Keep these as they are:

- **`{name}` and the like:** Aradhana fills these in (a song title, a
  number). Put them where they belong in the sentence.
- **Counted lines** look like `{ "one": "…", "other": "…" }`: `one` for a
  single item ("1 song"), `other` for any other number ("3 songs").
- **Keyboard keys** such as `F6` or `Esc`.

Then choose Twi in **Settings › Language** to see it. Changes show after
Aradhana is restarted (or straight away in a development build).

`pnpm i18n:check` lists missing and extra keys, checks that the
`{placeholders}` match English, and says how much of each language is
translated. `pnpm i18n:check --sync` adds new English keys to every file
(empty, ready to translate).

**Adding a language:** copy `tw.json` to `<code>.json` (e.g. `ee.json` for
Ewe), add it to `LANGUAGES` and `PLURAL_LOCALES` in `../i18n.svelte.ts` (in `packages/i18n`),
and translate.

## Languages of India

`hi` Hindi, `bn` Bengali, `mr` Marathi, `gu` Gujarati, `pa` Punjabi, `ta`
Tamil, `te` Telugu, `kn` Kannada and `ml` Malayalam are complete, but they
were machine-drafted and still need checking by native speakers. Each was
written for church volunteers, in the words their churches use (for example
आराधना, வசனம், వచనం). Words people know in English (Preview, Live, Lower
third) are often written as the English word, in the language's script.

Some example text (sample names, a church name in Settings) was adapted to
India by some translations and kept as in English by others. The "MoMo"
offering examples are Ghanaian mobile money: Kannada and Marathi use UPI.

Odia (`or`) and Assamese (`as`) have Bibles and book names but no interface
translation yet: to add one, copy `en.json` to `or.json`, empty its values,
and follow "Adding a language" above.
