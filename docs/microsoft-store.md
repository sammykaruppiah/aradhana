# Putting Aradhana in the Microsoft Store

From the Store, Aradhana installs with one click and with no "Windows
protected your PC" warning, and the Store keeps it up to date. The release
workflow already builds the Store package (`.msix`); it only needs the
identity Microsoft gives the app.

## 1. Create a developer account (once)

1. Go to <https://storedeveloper.microsoft.com> and sign in with a Microsoft
   account the ministry will keep (not one person's private account, if you
   can avoid it).
2. Choose **Individual** (free) or **Company** (a one-time fee; the Store
   then shows the organisation's name, e.g. YWAM San Francisco, and Microsoft
   checks the organisation, which can take a few days).
3. Finish the identity check Microsoft asks for.

## 2. Reserve the name "Aradhana"

1. In Partner Center (<https://partner.microsoft.com/dashboard/apps-and-games/overview>),
   choose **New product › MSIX or PWA app**.
2. Reserve the name **Aradhana** (if it is taken, try *Aradhana Worship*).
3. Open the app, then **Product management › Product identity**. Note these
   three values:

   | Partner Center shows | Example |
   | --- | --- |
   | Package/Identity/Name | `12345YWAMSanFrancisco.Aradhana` |
   | Package/Identity/Publisher | `CN=ABCD1234-...` |
   | Package/Properties/PublisherDisplayName | `YWAM San Francisco` |

## 3. Give the three values to the release workflow

In GitHub: **Settings › Secrets and variables › Actions › New repository
secret**. Add one secret for each value from step 2, copied exactly:

| Secret name | Value |
| --- | --- |
| `MS_STORE_IDENTITY_NAME` | Package/Identity/Name |
| `MS_STORE_PUBLISHER_ID` | Package/Identity/Publisher (starts with `CN=`) |
| `MS_STORE_PUBLISHER_NAME` | Package/Properties/PublisherDisplayName |

Every release after that builds a Store package Microsoft will accept.

## 4. Get the package

1. Open the repository's **Actions** tab, then the **Release** run for the
   version (for example `v0.11.0`).
2. Under **Artifacts** at the bottom, download
   `simpleworship-store-package-v…` and unzip it: inside is
   `Aradhana_<version>.0_x64.msix`.

You do not need to sign it: Microsoft signs it when you submit.

## 5. Submit it

In Partner Center, open Aradhana and **Start your submission**:

- **Pricing and availability:** Free. Markets: all, or the ones you serve.
- **Properties:** Category *Productivity* (or *Education*). Privacy policy
  URL: <https://sammykaruppiah.github.io/aradhana/legal/privacy.html>.
  Website: <https://sammykaruppiah.github.io/aradhana/>. Support contact:
  <https://sammykaruppiah.github.io/aradhana/legal/support.html>.
- **Age ratings:** answer the questionnaire (no violence, no user-to-user
  chat, no purchases in the app): it comes out as suitable for everyone.
- **Packages:** upload the `.msix`.
- **Store listings › English:** use the text below, and add at least one
  screenshot (1366×768 or larger, PNG): the app on a Sunday, with a song or
  a Bible verse on the preview.
- **Submission options › Notes for certification:** paste:

  > Aradhana is free, open-source (GPL-3.0) worship presentation software.
  > It runs fully offline. It uses the runFullTrust capability because it
  > is a desktop app (built with Tauri) that shows its output on a second
  > screen such as a projector, and serves an optional phone remote on the
  > local network. No account or sign-in is needed to test it: open it,
  > choose a song, and click a slide.

Microsoft's checks usually take one to three days. After that, the Store
link (`https://apps.microsoft.com/detail/<id>`) can go on the website's
Windows download button.

### Store listing text

**Short description** (shown in search results):

> Free worship presentation software for churches in India: songs, Bible
> verses and slides on the projector, in twelve Indian languages, with no
> internet needed.

**Description:**

> Aradhana puts song words, Bible verses, slides and videos on the church
> projector, the stage screen and the live stream, in the languages of
> India.
>
> • Twelve Bibles of India included, in Hindi, Marathi, Bengali, Assamese,
>   Gujarati, Punjabi, Odia, Tamil, Telugu, Kannada and Malayalam. They work
>   with no internet.
> • Menus in twelve Indian languages, so anyone in the team can run the
>   service.
> • Songs in English letters too: show each line of a Tamil or Hindi song in
>   English letters, so everyone can sing along.
> • Paste a song from any website and Aradhana sets it out as slides.
> • Chords for the musicians on the stage screen, never on the projector.
> • A simple layout for new volunteers.
> • Daily backups of your songs and services.
>
> Aradhana is open source and works fully offline.

**Features** (one per line in Partner Center):

> Bibles in eleven Indian languages, included and offline
> Menus in twelve Indian languages
> Songs in Indian scripts and English letters
> Paste lyrics from any website
> Stage display with chords and transpose
> Phone remote control
> Works with no internet

**Search terms:** worship, church, presentation, lyrics, Bible, projector,
Hindi, Tamil, Malayalam, ProPresenter.

## Updates

Store copies are updated by the Store, never by the app itself (see
`apps/desktop/src-tauri/src/distribution.rs`). For each new release,
download its Store package (step 4) and submit it as a new submission
with the new package.
