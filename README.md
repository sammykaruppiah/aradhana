<p align="center">
  <img src="apps/desktop/src-tauri/icons/icon.svg" width="128" height="128" alt="Aradhana icon: a lit diya before a screen of light">
</p>

<h1 align="center">Aradhana</h1>

<p align="center">
  <b>Worship presentation software for churches, in the languages of India.</b><br>
  Songs, scripture, media and every screen in the building, on Windows, macOS and Linux.<br>
  Free and open source, with no subscription and no account.
</p>

---

Aradhana (आराधना, "worship") is presentation software for church services,
in the same family as ProPresenter and EasyWorship: an operator window with
the order of service, preview and live slides, plus output windows for the
projector, a stage display and a live stream.

It is built on [SimpleWorship](https://github.com/brvhprince/simpleworship)
by Prince Takyi Akomea and its contributors (GPL-3.0). Aradhana adds the
**languages and Bibles of India**. It is a separate project, not made or
endorsed by SimpleWorship.

## What Aradhana adds

### Bibles of India, included

Twelve complete Bibles (Old and New Testaments) are installed on first
launch, next to the KJV, the World English Bible, the Asante Twi Bible and
the Louis Segond:

| Language | Bible | Short name |
| -------- | ----- | ---------- |
| Hindi | इंडियन रिवाइज्ड वर्जन (IRV) हिंदी | HIN-IRV |
| Marathi | इंडियन रीवाइज्ड वर्जन (IRV) मराठी | MAR-IRV |
| Bengali | ইন্ডিয়ান রিভাইজড ভার্সন (IRV) বেঙ্গলী | BEN-IRV |
| Assamese | ইণ্ডিয়ান ৰিভাইচ ভাৰচন (IRV) আচামিচ | ASM-IRV |
| Gujarati | ઇન્ડિયન રીવાઇઝ્ડ વર્ઝન ગુજરાતી | GUJ-IRV |
| Punjabi | ਇੰਡਿਅਨ ਰਿਵਾਇਜ਼ਡ ਵਰਜ਼ਨ (IRV) ਪੰਜਾਬੀ | PAN-IRV |
| Odia | ଇଣ୍ଡିୟାନ ରିୱାଇସ୍ଡ୍ ୱରସନ୍ ଓଡିଆ | ORY-IRV |
| Tamil | இண்டியன் ரிவைஸ்டு வெர்ஸன் (IRV) தமிழ் | TAM-IRV |
| Telugu | ఇండియన్ రివైజ్డ్ వెర్షన్ (IRV) తెలుగు | TEL-IRV |
| Kannada | ಇಂಡಿಯನ್ ರಿವೈಜ್ಡ್ ವರ್ಸನ್ (IRV) ಕನ್ನಡ | KAN-IRV |
| Malayalam | ഇന്ത്യൻ റിവൈസ്ഡ് വേർഷൻ (IRV) മലയാളം | MAL-IRV |
| Malayalam | സത്യവേദപുസ്തകം 1910 (contemporary script) | MAL-1910 |

They are shared by their publishers under CC BY-SA 4.0 and are shipped
unchanged, with their copyright lines shown alongside their verses. See
[Bible licensing](resources/bibles/README.md). Any other freely shared Bible
on eBible.org is a click away in **Manage Bibles › Get More Bibles**: pick a
language (or **All languages of India**, 65 of them including Urdu, Nepali,
Sanskrit and many tribal languages such as Halbi, Kuvi, Meitei and Nagamese)
and download one Bible, or every Bible in that language at once.

### Scripture typed in your own script

References can be typed in any of these scripts, with Indian or ASCII
digits, whole or abbreviated:

```
यूहन्ना ३:१६     यूह. 3:16-18     1 कुरिन्थियों 13
யோவான் 3:16      யோவா 3:16        ஆதியாகமம் 1
యోహాను 3:16      യോഹന്നാൻ 3:16    ಯೋಹಾನನು 3:16
যোহন 3:16        ଯୋହନ ୩:୧୬        ਯੂਹੰਨਾ 3:16      યોહાન 3:16
```

English references (`jn 3:16`) work as before, whatever Bible is chosen.

### Book names in the Bible's language

On screen, the reference uses the Bible's own language: a Hindi Bible shows
**यूहन्ना 3:16**, not "John 3:16". English beside Tamil shows
**John 3:16 · யோவான் 3:16**. The book names come from the Bible files
themselves (`tools/gen_local_book_names.py`), so they use the publishers'
spellings. A Bible imported from a file that doesn't say its language is
recognised from its script.

### Paste a song from any website

Copy a song's lyrics on Google, a lyrics site or a church song site, and
press **Paste Song** (or Ctrl+V / ⌘V in the song list): a new song opens,
already set out as slides. The site's own text goes ("Source: Musixmatch",
"You might also like", web addresses); chord lines go into the song's chord
sheet for the musicians, not onto the slides; the writers, copyright
and CCLI number go into the song's details; section names in any spelling
become sections, including Pallavi, Anupallavi and Charanam in English or
in the scripts of India; a chorus written out again goes into the order;
lyrics with no section names get them (the part sung again is the chorus);
and long verses are split into even slides of up to four lines. Pasting
over the lyrics in the editor does the same, **Set Out as Slides** tidies
lyrics already there, and **Undo** gives back the text as it was pasted.
Plain-text song files are imported the same way.

### Songs in English letters too

A song written in an Indian script can be shown in English (Latin) letters
as well, so everyone can sing along: நன்றி becomes *Nandri*, यीशु मसीह
*Yeeshu maseeh*, എന്റെ ദൈവം *Ente daivam*. In the song editor, **English
letters** chooses *Off*, *Under each line* or *Instead of the original*.
It works for all nine scripts and follows how worship songs are usually
spelled in each language (Tamil க as k or g, the silent final "a" of Hindi,
Bengali's "o"). The spelling is made automatically and can't always be
right, so **Copy into lyrics** writes it into the song where it can be
corrected by hand.

### Find songs by how they sound

Search the song list in English letters and find songs in any script, however
they were spelled: *nandri*, *nanri* and *nandree* all find நன்றி, and
*yeshu*, *jesu* and *yesu* find യേശു and யேசு. Spelling differences that
English letters can't settle (th/t, aa/a, ee/i, zh/l, doubled letters) are
ignored. The index is built on this computer, in a fraction of a second for
thousands of songs, and kept up to date as songs are saved.

### Chords for the musicians

A song can keep a chord sheet beside its lyrics, with the chords above the words
as printed. Paste a chord sheet from a website, or open a ChordPro file, and
the chords go into the sheet while the slides get only the words. In the song
editor, **Chords** shows the sheet, and **Transpose** moves every chord up or
down a semitone, keeping each over its word. Turn on **Settings › Stage
display › Show chords** and the stage display shows the chords for the section
on the screen. The congregation's screens never show chords.

### A simple layout for new operators

**Settings › Simple layout** keeps only what a Sunday service needs: songs,
scripture, pictures and videos, the screens, phones, Black, Clear Text and
alerts. Anything switched on keeps its button, so it can always be switched
off, and switching the simple layout off brings everything back.

### Backups, undo and help when things go wrong

- Aradhana backs up the library every day, keeps a copy before every
  upgrade, and can back up on demand (**Settings › Backups**). A backup can
  be restored, or saved to a pen drive, from the same place.
- A library that is damaged (after a power cut, say) is set aside and the
  newest good backup is used, with a note saying so. Nothing is deleted.
- A song or schedule item removed by mistake comes back with **Undo**,
  for ten seconds after.
- **Help › Save a Troubleshooting Report** writes a text file with the
  version, the computer, the library's size and recent log lines (with your
  home folder hidden), to send to whoever helps you.

### Fonts for every Indian script

Noto Sans for Devanagari, Bengali/Assamese, Gurmukhi, Gujarati, Odia, Tamil,
Telugu, Kannada and Malayalam is built in (about 0.8 MB). It is used
automatically after whatever font a theme uses, so Indian text shows
correctly on the projector and in the interface, even on computers with no
Indian fonts installed. Each one can also be chosen as a theme font.

### The interface in twelve Indian languages

**Settings › Language** offers हिन्दी, বাংলা, অসমীয়া, ଓଡ଼ିଆ, मराठी, ગુજરાતી,
ਪੰਜਾਬੀ, தமிழ், తెలుగు, ಕನ್ನಡ, മലയാളം and اردو, as well as English, French and
Twi. On a computer set to one of these languages, Aradhana starts in it. In
Urdu the operator window and the phone remote are laid out right to left;
the screens show slides as their themes say.

> [!IMPORTANT]
> The interface translations were machine-drafted and have not yet been
> reviewed by native speakers. Before you rely on them in a service, have
> someone who reads the language look through them. See
> [Translating](packages/i18n/src/messages/README.md); `pnpm i18n:check`
> checks a translation's completeness and placeholders.

## Everything else

Everything SimpleWorship does is here: songs with section keys (V 2, C),
scripture side by side in two translations, presentations and PDF/PowerPoint
import, media, themes, lower thirds, alerts, countdowns, a stage display, a
phone remote over the church Wi-Fi, NDI and stream outputs, and imports from
EasyWorship, OpenLP, ProPresenter, OpenLyrics, ChordPro and SongSelect. See
[SimpleWorship's documentation](https://github.com/brvhprince/simpleworship#readme)
for the full tour. The keys and windows are the same.

**Listen**, which spots spoken references during the sermon, understands
English only for now.

## Computers it runs on

| Computer | Package |
| -------- | ------- |
| Windows 10 or 11 (64-bit) | `.exe` installer or `.msi`; both install with no internet |
| Mac (Apple Silicon or Intel), macOS 11+ | `.dmg` |
| Linux | `.AppImage`, `.deb` or `.rpm` |
| Chromebook | the Linux `.deb`, once Linux is turned on (**Settings › About ChromeOS › Developers**) |

The phone remote and the stream output open in any browser (Chrome,
Chromium, Edge, Safari), so phones, tablets and Chromebooks on the same
network can control the service.

## Build it yourself

You need [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org)
22+ with [pnpm](https://pnpm.io) 10+, and the
[Tauri system dependencies](https://tauri.app/start/prerequisites/). On Debian
or Ubuntu:

```sh
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf \
  libasound2-dev cmake libclang-dev \
  gstreamer1.0-plugins-good gstreamer1.0-plugins-bad gstreamer1.0-libav
```

```sh
pnpm install
pnpm dev        # the desktop app, with hot reload
pnpm build      # installers for this computer
```

| Command | Does |
| ------- | ---- |
| `pnpm test` | Rust and TypeScript tests |
| `cargo test --release -p sw-bible --test real_bibles -- --ignored` | Imports every bundled Bible and checks it |
| `pnpm check` | TypeScript and Svelte type checks |
| `pnpm lint` | Biome and Clippy |
| `pnpm i18n:check` | Checks the translations |
| `python3 tools/gen_local_book_names.py` | Rebuilds the Indian book-name tables from the Bibles |

Before publishing releases, see [FORK.md](FORK.md): the update signing key,
the release address and the Windows Store identity need to be your own.

## Paying for Aradhana

**Pay once. Worship forever.** Churches that can are asked to pay once:
₹500 (Standard), ₹1,000 (Supporter), or ₹500 per church to sponsor churches
that cannot afford it. Every edition is the same software with every feature;
there is no subscription, account, activation or licence check, and the app
contains no payment code. Aradhana stays open source: anyone may download,
copy and share it, and churches that cannot pay are pointed straight to the
download. See [BUSINESS_MODEL.md](BUSINESS_MODEL.md) and, for the owner,
[PAYMENT_SETUP.md](PAYMENT_SETUP.md). Payments are not open yet.

## Licence

Aradhana is free software under the
[GNU General Public License v3.0 or later](LICENSE), like SimpleWorship, on
which it is built. "SimpleWorship" and its logo are trademarks of Prince Takyi
Akomea (see [TRADEMARKS.md](TRADEMARKS.md)), which is why this changed version
has its own name and icon.

The bundled Bibles keep their own licences ([details](resources/bibles/README.md)).
The fonts are under the SIL Open Font License
([details](packages/renderer/fonts/README.md)). NDI® is a registered trademark
of Vizrt NDI AB.
