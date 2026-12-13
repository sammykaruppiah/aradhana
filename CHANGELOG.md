# Changelog

What changed in each release of Aradhana (and, before 0.9.1, of
SimpleWorship, which Aradhana is built on). The newest release is at the
top. Each release's notes are also shown in the app when it offers the
update.

## Unreleased

Not yet in a release. When the next version is made, this section becomes
its notes (see docs/releasing.md).

- **Resize the panels:** drag the dividers between the schedule, Preview
  and Live, and above the library, to make each bigger or smaller.
  Aradhana remembers the sizes; double-click a divider to put it back.

## 0.10.1 (13 December 2026)

The projector screen goes where you choose on Ubuntu, and Aradhana is in
Ubuntu's App Center.

- **Linux:** the projector and stage display now open full screen on the
  screen you choose. On Ubuntu 22.04 and newer they used to cover the
  laptop screen instead.
- **Ubuntu App Center:** Aradhana can be installed from the App Center (the
  Snap Store), with no Terminal and no warning, and the store keeps it up
  to date.

## 0.10.0 (13 December 2026)

Chords for the musicians, three more Indian languages, finding songs by
how they sound, and backups of your library.

- **Assamese, Odia and Urdu interfaces** (Settings › Language), now twelve
  Indian languages. Urdu lays out the operator window and the phone remote
  right to left. All are machine drafts awaiting native speakers' review.
- **Find songs by how they sound:** search in English letters finds songs
  in any script, however they were spelled (*nanri*, *nandri*, *nandree*).
- **Chords for the musicians:** a song can keep a chord sheet; pasted chord
  sheets and ChordPro files keep their chords there; **Transpose** in the
  song editor; the stage display can show the chords for the section on
  the screen. The congregation's screens never show chords.
- **Get More Bibles by language:** choose one language, all the languages
  of India (65 on eBible.org, from Ahirani to Zyphe Chin) or every
  language, and download every Bible of a language at once. It opens on
  the interface language's Bibles and remembers the last choice.
- **Simple layout** (Settings) for new operators: only what a Sunday
  service needs, with everything back when it is switched off.
- **Backups:** daily, before every upgrade and on demand, with restore and
  save-a-copy in Settings › Backups. A damaged library is set aside and the
  newest good backup used, with a note.
- **Undo** for a song deleted or a schedule item removed by mistake.
- **Help › Save a Troubleshooting Report**, with your home folder hidden.
- Safer imports: archives that would unpack to far more than their size are
  refused, and importing a service never overwrites media already there.
- The phone remote refuses connections from web pages on other sites.
- Each release lists SHA-256 checksums of its downloads (SHA256SUMS.txt).
- **Linux:** the .deb now installs on Ubuntu with Ubuntu Pro switched on,
  and shows a description in the App Center. Install it from Terminal with
  `sudo apt install ./Aradhana_0.10.0_amd64.deb`. Ubuntu 22.04, Linux
  Mint 21 or Debian 12 or newer is needed.

## 0.9.1 (13 December 2026)

The first release of Aradhana: SimpleWorship with the languages and Bibles
of India.

- **Twelve Bibles of India built in:** Hindi, Marathi, Bengali, Assamese,
  Gujarati, Punjabi, Odia, Tamil, Telugu, Kannada and Malayalam (the Indian
  Revised Version), and the Malayalam 1910 Bible. They work with no
  internet.
- **Book names in each language:** type references in Indian scripts and
  digits (யோவான் 3:16, यूहन्ना ३:१६), and see them on screen in the
  Bible's own language.
- **The interface in nine Indian languages:** Hindi, Bengali, Marathi,
  Gujarati, Punjabi, Tamil, Telugu, Kannada and Malayalam (Settings ›
  Language).
- **Fonts for every Indian script** are built in, so the words show
  correctly on any computer.
- **Songs in English letters too:** a song in an Indian script can show
  each line in English letters (நன்றி as *Nandri*), under the line or
  instead of it.
- **Paste a song from any website:** **Paste Song**, or Ctrl+V in the
  song list, makes a song from lyrics copied from Google or a lyrics site,
  already set out as slides, with Pallavi, Charanam and the chorus named.
- **The Windows installers work with no internet**, so they can be
  installed from a pen drive.

## 0.9.0 (14 November 2026)

Lower thirds from a phone and in your own design, song words that animate
onto the stream, and themes you can share with another church.

- **Lower thirds from a phone:** a phone paired with **Full control** has
  a **Lower thirds** tab. Tap one to show it, and **Hide** to take it off,
  so the pastor's name or the MoMo number can go up from wherever you are.
  Other phone roles can't show them.
- **More ways to design a lower third:**
  - **an icon** beside the title: Facebook, YouTube, Instagram, WhatsApp,
    a phone for MoMo, website, email, location, Bible, cross, or your
    church logo;
  - **round corners**, from square to fully round;
  - **a size** (Small, Medium or Large) and **a speed** (Slow, Normal or
    Fast) for the entrance and exit;
  - and lower thirds you made before look exactly as they did.
- **Song and scripture words animate onto the stream:** they rise into
  place when they appear, and again for each new song or passage. From one
  slide to the next they change with your usual transition. Choose
  **Rise**, **Wipe** or **Fade** in Settings › Stream › Words come in. If
  OBS connects mid-song the words are simply there, and NDI shows them
  without the animation.
- **Share themes and lower thirds:** **File › Export Theme Pack…** (or
  **Export…** in the Themes tab) saves the themes and lower thirds you
  pick as one **.swpack** file, with the pictures and videos behind the
  themes. Anyone with SimpleWorship double-clicks it, or uses **File ›
  Import Theme Pack…**, to add them.
  - Importing only adds: anything already on the computer is left as it
    is, so importing the same pack twice changes nothing.
  - Fonts don't travel in the file. After an import you're told which
    fonts to install.
  - A computer that has joined another imports and exports on the main
    computer.
- When two computers edit the lower thirds at the same time, one can no
  longer overwrite the other's change: the second is asked to make it
  again on the up-to-date list.
- A long title without spaces in a lower third wraps instead of running
  off the edge.

## 0.8.0 (14 November 2026)

Animated lower thirds, a light appearance, and plain copyright lines for
Bibles from EasyWorship.

- **Lower thirds:** a name, a title or a short message in an animated strap
  at the bottom of the screen, without After Effects or another program.
  Click **Lower Third** in the toolbar (or press **L**) to show one with a
  click and hide it again. Make them for the pastor's name and title, the
  sermon title, a Bible reference, the offering's **MoMo number**, your
  **social media handles** or an announcement.
  - Six styles, each with its own entrance: Bar, Wipe, Underline, Rise,
    Block and Strap, on the left, in the centre or on the right, in your
    colours and font. The editor plays the entrance as you choose.
  - Show each one on the **screens**, the **stream** or both, and let it go
    away by itself after some seconds or stay until you hide it.
  - Over NDI a lower third appears without moving, as alerts do.
- **Light appearance:** Settings › Appearance offers Dark (still the
  usual, for a dim room during the service), Light, or the same as this
  computer. Only the SimpleWorship window changes: the screens, stage
  display and stream always look as your themes say. The phone remote
  follows the phone's own light or dark setting.
- **Bibles imported from EasyWorship** show their copyright line as plain
  words instead of formatting codes, including Bibles imported before.

## 0.7.0 (27 October 2026)

Right-click menus, a sermon as one schedule item, and fixes from the first
week of 0.6.

**Please note:** the scripture settings **Auto-flow long scripture** and
**Min font size** have moved from the Scripture tab into the scripture
theme (Themes › Edit › Scripture), so every computer and saved schedule
uses the same ones. If you changed them in 0.6.0, set them again in your
theme. A schedule with a Sermon item in it needs SimpleWorship 0.7.0 or
later to open.

- **Right-click menus** on schedule items, songs, pictures and videos,
  presentations and themes, with what the buttons there do: Show in
  Preview, Go Live, Move Up and Down, Add to Schedule, Set as Logo, Aspect
  Ratio, Edit, Duplicate, Delete and more. Right-click one of several picked
  files to add them all as a slideshow or as music.
- **From Sermon Notes** adds the whole sermon to the schedule as one
  **Sermon** item instead of one item per point and passage, so the
  schedule stays short. The slide list marks where each point and passage
  starts; points use your text theme and passages your scripture theme.
  Each point now gets its own heading, and the sermon's title appears once.
- **Assistant with Gemini:** fixed "the assistant's answer could not be
  read" and "the assistant took too long to answer". SimpleWorship now picks
  Gemini's plain Flash and Pro models, and asks them to keep their thinking
  short. When a service gives no answer, the message says why.
- **Quick Text** closes with Esc or a click anywhere else, and opens ready to
  type.
- The Sermon Notes window's notes box fills its half of the window.

## 0.6.0 (26 October 2026)

More Bibles, a steadier and faster Listen, and many fixes from our first
services.

**Please note:** the copyright line under songs and scripture ("John
Newton · Public Domain", "King James Version · Public Domain") is now off
unless a theme turns it on, and this update turns it off in your existing
themes. If your CCLI licence needs each song's copyright and licence number
on screen, open the song theme and tick **Show** under Footer.

- **Get More Bibles** (Scripture › Bibles…): search over a thousand Bibles
  that may be shared freely, in more than 130 languages, including Akuapem
  Twi, and download one with a click. The **Asante Twi Bible** and the
  French **Louis Segond** are now included, alongside the KJV and WEB. A
  Bible that came with SimpleWorship stays deleted if you delete it.
- **Listen** runs speech to text in a helper of its own, so a problem there
  can never close SimpleWorship during a service: it starts again by itself
  and keeps listening. It is also about three times faster, so references
  appear while the preacher is still on the verse.
- **Long passages** move on to the next slide instead of shrinking below
  the minimum font size you set in the Scripture tab (48 to start with),
  measured against your scripture theme's text box.
- **Pictures and videos** keep their own Aspect Ratio (Automatic, Stretch,
  Maintain, Zoom) wherever they are used, on every screen, the stream and
  computers that join, and a change shows straight away.
- **Thumbnails:** importing many videos at once gives every one a
  thumbnail, and none come out black. Black thumbnails from before are made
  again by themselves; **New Thumbnail** in the Media tab redoes any one.
- **A video can be the logo:** select it in the Media tab and click Set as
  Logo. It plays on a loop, without sound.
- **Presentations:** text keeps the size you gave it (turn on **Scale to
  fit** in the Inspector for a box that should grow to fill its space), and
  selected words can have their own font weight.
- **Themes:** Scale to fit no longer shrinks long text when Shrink is off,
  and scripture themes can now turn the copyright line on or off.
- **Schedule:** the grid layout shows a picture of each item's first slide.
- **Phone remote:** side by side scripture is readable on iPhones with
  iOS 27, where it came out tiny.
- **Microsoft Store:** SimpleWorship is coming to the Store. Copies from
  the Store are updated by the Store.
- If SimpleWorship cannot open its library (for example, after installing
  an older version over a newer one), it now says why and what to do,
  instead of closing.
- The [privacy policy](https://brvhprince.github.io/simpleworship/privacy.html)
  now says exactly what SimpleWorship keeps and which services it talks to.

## 0.5.3 (26 October 2026)

Speech transcription hardening and Microsoft Store MSIX packaging.

- **Listen audio stability on Windows:** Increased Whisper transcription thread
  stack size to 16 MiB, resolving instant process crashes caused by Windows'
  1 MiB default thread stack limit during GGML matrix operations.
- **Defensive audio sample sanitization:** Sanitized non-finite audio samples
  (NaN/Inf) to prevent GGML C++ assertion aborts during transient buffer glitches.
- **Panic isolation and crash logging:** Wrapped audio and transcription workers
  in unwind-safe boundaries and installed a global panic hook in Tauri to capture
  and log any unhandled GUI panics into simpleworship.log.
- **Microsoft Store MSIX distribution:** Added MSIX packaging scripts, Store
  manifest templates, and automated release pipeline steps for Microsoft
  Partner Center distribution.

## 0.5.2 (25 October 2026)

Presentation saving and element role identifier fix.

- **Presentation saving stability:** Fixed an issue where saving a presentation
  containing template slides failed with a UUID parsing error on element roles.
  Template roles now use standard UUIDs, and record identifier deserialization
  gracefully and deterministically handles legacy string identifiers.

## 0.5.1 (24 October 2026)

Camera listing scrolling and Listen audio stability fixes.

- **Camera listing scrolling:** Added scrolling to the Find Cameras listing
  cards in the Media tab so "Add to Schedule" and "Show in Preview" buttons
  remain accessible on smaller screens and compact panels.
- **Listen stability & responsiveness:** Decoupled speech transcription from
  real-time audio capture into separate worker threads. Audio level metering
  continues smoothly without freezing while Whisper transcribes, and audio
  buffers no longer accumulate.
- **CPU inference throttling:** Limited CPU Whisper inference to 2 worker
  threads on Intel Mac and non-accelerated systems, preventing thread
  starvation of CoreAudio and WebKit.
- **Realtime safety:** Non-blocking audio stream buffer delivery, sample
  sanitization, and rate-limited glitch warnings to prevent CoreAudio thread
  priority inversion.
- **Defensive scripture slicing:** Guarded UTF-8 string slicing in the spoken
  scripture spotter to prevent boundary panics.

## 0.5.0 (24 October 2026)

Testing feedback fixes, category themes, scripture auto-flow, and UI refinements.

- **Theme categories:** Default themes can now be chosen separately for
  Songs, Scripture, Presentations, and Quick Text (Settings › Themes). The
  Theme Designer adapts to the selected category, hiding song-specific
  elements for non-song themes.
- **Color presets:** A quick color palette picker in the Theme Designer
  makes selecting high-contrast and worship-friendly colors easy.
- **Media fit modes:** Choose whether image and video backgrounds contain,
  cover, or stretch to fill the screen, previewed immediately on thumbnail
  cards.
- **Scripture reference preservation & auto-flow:** Entering scripture
  verse ranges (e.g. Esther 8:7-10) now preserves the entire range in the
  slide caption across preview and live displays. Multi-verse passages are
  automatically flowed into readable slides dynamically sized to the
  chosen font. The Scripture tab preserves search state and translations
  when switching tabs.
- **Media search:** Fast instant search bar added to the Videos and Images
  tabs in the media library.
- **Quick Text button:** Dedicated Quick Text launcher icon in the operator
  navigation bar for rapidly sending announcements or urgent notes.
- **Configurable preview advancement:** An option in Settings allows
  toggling whether triggering a live slide automatically advances the
  preview to the next slide.
- **Schedule layout switcher:** Switch between list, grid, and compact view
  modes in the schedule panel.
- **Presentation editor refinements:** Added clear placeholders and bold
  text toggle in the presentation formatting toolbar.
- **Audio stability & mirror synchronization:** Audio overrun and underrun
  handling with automatic protection against buffer accumulation; keep
  joined computers' lists and schedule names in sync.

## 0.4.0 (20 October 2026)

Listen for scripture, and an assistant.

- **Listen:** turn on Listen in the toolbar and choose the microphone (the
  mixer's feed). SimpleWorship hears the preacher, and every scripture they
  read ("John chapter three, verse sixteen", "Romans 8:28 to 30", "verse
  seventeen") appears at the top of the Scripture tab. Click it, or press
  **H** for the newest, to show it in the preview; double-click it to send
  it live. Nothing goes live by itself. Speech to text runs on the
  computer, so it works offline and no sound leaves the church; its speech
  model is downloaded once. It understands English; in a Twi sermon it
  catches references said in English.
- **Assistant (optional):** with the church's own API key for Claude,
  ChatGPT or Gemini (Settings › Assistant), an AI can help:
  - **Ask AI** in the Songs tab finds songs from a description ("the song
    about the blood that never loses its power"), and in the Scripture tab
    finds passages on a theme;
  - **Tidy Lyrics** sets out pasted lyrics in verses and choruses, without
    chords;
  - **Translate** drafts a song in Twi, French or English, as a new song;
  - **From Sermon Notes** in the Text tab turns the preacher's outline into
    slides and scripture for the schedule.

  Nothing is sent until you click one of its buttons, and your library is
  never sent. The key stays in the computer's keychain.
- **Scripture:** clicking a verse shows it in the preview, and
  double-clicking sends it live.
- **Alerts** can have their own bar and text colours, and each alert
  template keeps its own.
- **Updates:** Check for Updates shows each step (checking, downloading,
  then Install), the toolbar shows a download's progress, and the update
  window shows what's new with proper headings and points.
- Fixes: the About window's layout, the slide pictures in the song editor,
  and the Scripture tab's reference box lining up with the rest.

## 0.3.0 (20 October 2026)

More than one computer.

- **Join another computer:** a second SimpleWorship computer can join the
  one running the service, from Remote › Join Another Computer. Pick it
  from the list, type the code shown in its Connect a Phone window, and
  its operator allows it:
  - as a **second operator**, with its own preview, for example scripture
    at the pulpit desk while songs run from the booth;
  - or as a **mirror**, which follows the service with its own screens
    or NDI, for an overflow room or the stream booth.

  Pictures and videos come from the main computer, the clocks are kept in
  step, and the sound plays on the main computer. Both computers need the
  same version of SimpleWorship.
- **Take over:** if the main computer stops answering, a joined computer
  offers to carry on the service, from the slide that was live, with the
  same schedule, screens, timer and music.
- **Each phone has its own preview,** so lining something up on a phone
  never disturbs the operator's preview.
- **What's new in each update** now shows in the update window.

## 0.2.0 (20 October 2026)

Phones, livestreams and cameras.

- **Phone remote:** control SimpleWorship from phones and tablets on the
  church Wi-Fi, in the browser (nothing to install). In the toolbar, click
  Remote › Connect a Phone and scan the QR code, then choose what the phone
  may do: full control, presenter (next, previous, Black), worship leader
  (the songs in the schedule), alerts (for the nursery and ushers) or a
  stage display on a tablet. Remove a phone in Settings and it is
  disconnected at once.
- **Livestream look:** the same slides in a look of their own for the
  stream, like EasyWorship's Alternate Output. By default, songs and
  scripture appear as a lower third over the camera. Black, Logo and Clear
  Text take the words off the stream without covering the camera. Choose
  the look for each kind of content in Settings › Stream.
- **OBS, vMix and Streamlabs:** copy the browser-source link from Stream in
  the toolbar; the background is see-through.
- **NDI:** send the stream look (and, if wanted, what the projector shows)
  to vMix, OBS, a TriCaster or any NDI receiver on the network, with
  transparency. Needs the free NDI Tools on the computer.
- **Stream window:** the stream look on a screen, for a capture card or a
  video switcher (with a green background for chroma key).
- **Cameras:** cameras and capture cards appear in Media › Cameras. Show
  one full screen, or use one as a background behind the words.
- **Transitions for each kind of content** (songs, scripture,
  presentations, everything else), remembered between services, with "Cut
  for everything".
- **A tidier toolbar** that fits on one line on any screen: Screens (for
  the projector, stage display and stream window), Transitions, Stream and
  Remote on the left; Black, Logo, Clear Text, Clear Background, Alert and
  Stage on the right.
- **Going live shows the words:** sending something live takes off Logo and
  Clear Text (Black stays on, as the safety net).
- **Fonts on Windows:** every installed font now appears in the font list,
  including those installed outside the Windows Fonts folder.
- **Twi** translation of the whole app.
- **Fixed:** importing EasyWorship media finds the Resources folder in more
  places and says where it looked.

## 0.1.0 (19 October 2026)

The first release: everything a Sunday service needs, for churches moving
from EasyWorship.

- **Live:** operator window with schedule, preview and live; projector and
  stage outputs on any monitor (opening on the projector by itself);
  Black, Logo, Clear Text, Clear Background; cut and fade transitions.
- **Songs:** library with instant search, editor with sections and
  arrangement, CCLI numbers and licence in the footer, usage report.
- **Scripture:** type references the way you say them (`jn 3:16-18`,
  `isa 29:12-13, 17-21`); search; two translations side by side; KJV and
  WEB included; import more, including EasyWorship `.ewb` Bibles.
- **Schedules:** drag to build, save as `.sws` (with themes and media, so
  they open on another computer), double-click a `.sws` to open it, crash
  recovery.
- **Themes:** designer with backgrounds (colour, gradient, picture, video,
  with opacity), text styling, a draggable text box, scripture reference
  and footer boxes, verse number styles.
- **Media:** pictures, videos and background music; video backgrounds that
  keep playing smoothly while the words change.
- **Presentations:** a canvas slide editor (text boxes with styled words,
  shapes, pictures, apply to all slides), PDF and PowerPoint import,
  slideshows, auto-advance.
- **Extras:** alerts and nursery messages, countdowns, stage timer and
  messages.
- **Moving from EasyWorship:** imports songs, Bibles, pictures, videos and
  sound; also OpenLP, ProPresenter 6, OpenLyrics, ChordPro and CCLI
  SongSelect.
- **Updates:** SimpleWorship looks for new versions and installs them only
  when you click, never during a service.
