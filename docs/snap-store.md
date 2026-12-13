# Putting Aradhana in the Snap Store

Ubuntu's App Center installs from the Snap Store. A Snap installs with one
click, shows your name as the publisher instead of "Potentially unsafe",
needs no Terminal, and the store keeps it up to date (the app's own update
check is switched off in a Snap). It also works on Linux Mint, Fedora and
most other Linux systems once `snapd` is installed.

The Snap is built from the same `.deb` as each release
(`snap/snapcraft.yaml`), by the **Snap** workflow
(`.github/workflows/snap.yml`).

## 1. Register the name (once)

1. Go to <https://snapcraft.io/account> and sign in with an Ubuntu One
   account (create one if needed; use an address the ministry will keep).
2. Open <https://snapcraft.io/register-snap> and register **aradhana**.
   If it is taken, register another name (e.g. `aradhana-worship`) and
   change `name:` in `snap/snapcraft.yaml` to match.

## 2. Give GitHub permission to upload (once)

On an Ubuntu computer, open Terminal and run:

```sh
sudo snap install snapcraft --classic
snapcraft export-login --snaps=aradhana \
  --acls package_access,package_push,package_update,package_release \
  --expires 2027-12-31 aradhana-snap-login.txt
```

It asks for the Ubuntu One email and password. Then:

1. Open `aradhana-snap-login.txt` and copy everything in it.
2. In GitHub: **Settings › Secrets and variables › Actions › New repository
   secret**. Name: `SNAPCRAFT_STORE_CREDENTIALS`. Value: what you copied.
3. Delete `aradhana-snap-login.txt`.

The login works until the date given (renew it the same way before then).
It can only upload Aradhana, nothing else in the account.

## 3. Upload the current release

In GitHub: **Actions › Snap › Run workflow**. Tag: the release, e.g.
`v0.10.0`. Channel: `stable`. After about ten minutes it is in the store.

From then on, every release you **Publish** on GitHub is uploaded to the
Snap Store automatically.

## 4. The store page (once)

At <https://snapcraft.io/aradhana/listing>:

- add three or four screenshots (the app on a Sunday: a song, a Bible
  verse, the stage display);
- category: *Productivity* (and *Education*);
- contact: <https://sammykaruppiah.github.io/aradhana/legal/support.html>;
- optionally, ask for a **verified publisher** badge (Account › Publisher).

The store link is <https://snapcraft.io/aradhana>. People can also install
from Terminal with `sudo snap install aradhana`.

## Permissions people may need to switch on

A Snap only reaches what it is allowed to. These are on from the start:
the network (Bible downloads, NDI), the phone remote, sound, the home
folder and the screens. Two are off until switched on, in the App Center
(Aradhana › Permissions) or in Terminal:

| For | Switch on | Terminal |
| --- | --- | --- |
| **Listen** (the microphone) | Audio recording | `sudo snap connect aradhana:audio-record` |
| Songs and media on a **pen drive** | Read/write files on removable storage | `sudo snap connect aradhana:removable-media` |

To have them on from the start for everyone, ask on the Snapcraft forum
(<https://forum.snapcraft.io>, category *store-requests*) for
auto-connection of `audio-record` and `removable-media` for `aradhana`,
saying what each is for.

## Testing a change to the Snap

Push a branch that changes `snap/` or the workflow: the Snap workflow
builds it (without uploading) and keeps the `.snap` as the run's
artifact. Install it on an Ubuntu computer with:

```sh
sudo snap install --dangerous ./aradhana_*.snap
```

Check that it opens, shows a song on a second screen, plays a video, and
that the phone remote connects. Remove it with `sudo snap remove aradhana`.

A Snap keeps its songs and settings in `~/snap/aradhana/`, separate from a
copy installed from the `.deb`: to move a library across, use
**Settings › Backups › Save a copy** in one and **Restore from a File** in
the other.
