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

`hi` Hindi, `bn` Bengali, `as` Assamese, `or` Odia, `mr` Marathi, `gu`
Gujarati, `pa` Punjabi, `ta` Tamil, `te` Telugu, `kn` Kannada, `ml` Malayalam
and `ur` Urdu are complete, but they
were machine-drafted and still need checking by native speakers. Each was
written for church volunteers, in the words their churches use (for example
आराधना, வசனம், వచనం). Words people know in English (Preview, Live, Lower
third) are often written as the English word, in the language's script.

Some example text (sample names, a church name in Settings) was adapted to
India by some translations and kept as in English by others. The "MoMo"
offering examples are Ghanaian mobile money: Kannada, Marathi, Assamese and
Odia use UPI; Urdu keeps MoMo for now (JazzCash, EasyPaisa or UPI would suit
better).

Urdu is written right to left. The operator window and the phone remote
follow it (`isRightToLeft` in `../i18n.svelte.ts`); slides, the screens and
the stage display do not. When reviewing Urdu, check that the section tags
in examples ([Verse 1], [Chorus]) stay in English: the app reads them.

### How you can help

The most useful thing is a native speaker reading a language through, in
the app: **Settings › Language**, then use it for a service. Where a word
is wrong, too formal or too long for its button, change it in that
language's file (keep the key and any `{placeholder}`), run
`pnpm i18n:check`, and open a pull request, or open an issue listing the
key, the current text and a better one. No coding needed.
