# Zohara OS 1.2: preparation plan (written 2026-12-10)

Status (2026-12-25): fixes are on the branches `fixes-1.2` of `zohara` and `zohara-settings`, not on master and not published. The release
candidate is the branch `release-1.2-rc` (section 11). **Sections 10 to 13 are the current state**; where an older section differs, the newest wins. 1.1 came out on 2026-10-11/12 (ISO 2026.10.10).
Order of work, decided by the owner: **1. this doc, 2. screenshots, 3. the work** (fixes, removals, website, ISO).

The list below comes from the commit logs since 2026-10-12 (zohara 57 commits, zohara-settings 109,
zohara-packages 22, zohara-website 10) and the handoff notes. Items were not all re-checked on screen:
the screenshot pass is also the check. If a feature does not show up or work in the VM, it moves to
"not ready" below and the website does not claim it.

## 1. What changed since 1.1

### Windows programs and games
- Double-click `.exe`, `.msi`, `.bat`, `.lnk`: Proton-GE or Wine at OS level, no Steam needed. On by default.
- One-click setup of the 32-bit / Steam parts and Proton-GE (checksum checked, newer-version notice, notify only).
- Per-game gear for Steam, Lutris, Heroic and "my apps" games: Proton version, graphics chip, Game Mode, MangoHud, DXVK, options, variables.
- Safety mode: Windows programs run in a bubblewrap sandbox (empty home).
- Log doctor explains failures and offers one-click fixes (WebView2, runtimes, PowerShell installers).
- Installer-made programs get a menu entry; real icons from the `.exe`; right-click menu on Windows files.
- ISO ships wine, winetricks, mono, gecko, cabextract, multilib.
- Java for Minecraft; dedicated-GPU fixes for Chromium-based apps (Spotify, Zoom, Modrinth).

### Android apps (Waydroid)
- Android apps open from the menu in one step (launcher starts Android, waits, opens the app).
- "Looks rooted" fix (release markers on every partition); Waydroid's own updater hidden.
- Longer start-up wait; clear status when overlays are off.

### Zohara Link (phone)
- Send files or folders to the phone; offer copied files and pictures.
- Game streaming group; "Away from home" through Tailscale (sign-in fixed); "Show the screen" per phone.
- Per-phone "Use ZO-AI" switch. (Several of these are alpha only: check per item.)

### Display, look and desktop
- Display: brightness, VRR, HDR, colour options, overscan, tearing, X11 scaling; friendly screen names; use/main; extend or mirror; short resolution and refresh pickers.
- Night light fixed for Plasma 6.7; round window buttons (switch in Personalization).
- One background for lock screen and sign-in screen; Zohara's own boot splash.
- Cube: side panel with all windows, parallax, correct desktop naming.
- Back button on sub-pages; Settings window can be narrow (604 px).
- Hardware video decoding moved to System; Apps page has source badges and filters.

### Security and privacy
- Login lock: 5 tries / 5 minutes, stricter rounds when abused.
- App permissions overview; folder-by-folder access per Flatpak app.
- Web apps: shared accounts, "Ask every time", Guest.
- Mac and iPhone app checker (says in plain words if a file has a chance).
- Apps from archives (`.tar.gz`) with menu entry and Remove.

### Updates
- Slow downloads never fail an update; extra snapshot servers and opt-in live mirror when archive.archlinux.org is down.
- Clear message when an update fails; update pause is honoured by the Store too.

### Store
- Search the AUR (warning and script viewer); install `.flatpak` / `.flatpakref` and AppImages; open `appstream://` links.
- Notify-only update checks for AUR and AppImages; AUR builds get a memory/CPU budget.
- Security review fixes: build script bound to the one the user read, private work folders, AppImage updates checked against the published sha256, Flathub set up twice handled. Finding 2 (AppImage with no checksum): asks first, on branch `fixes-1.2`.
- New rule (2026-12-03): the Store owns all apps, Settings only the OS. Built (commit bccb47b), not click-tested.

### Installer and system
- Installer: readable side panel; "Swap (no Hibernate)" fixed; zram on by default; computer name `zohara`; number/date format follows language.
- Zohara's own pinned Fluent and Nordzy theme packages (no Chaotic -git builds).
- Plasma 6.8 migration prepared (X11 comes from Settings > Display > X11 support).
- Storage cleanup for Flatpak caches.

### Alpha only today
- Zohara Agent page in Settings; weekly active-computer counter; newer Link features; Agent.

### Website changes already made
- New look, one page per app, search-engine setup, Download-button counter, ™ marks, Agent and Desktop (In development) pages.

## 2. Candidates to remove or fix (owner to confirm each)
- Sidebar order: DONE in Settings main (Network & internet above Bluetooth & devices; a "Zohara" group with Zohara Update, Zohara Link, Zohara Agent; About and Troubleshoot at the end). The page formerly called Zohara AI is now **Zohara Agent** (shown only where the app can be had). Screenshots must show this order. (An earlier version of this doc wrongly said it was not done: it was read from an outdated local clone.)
- Restricted mode: parked, unfinished. Keep hidden.
- Waydroid: microphone hang and an Instagram crash are open.
- Store finding 2 (AppImage without checksum): **ask** (owner, 2026-12-25): say that no checksum is available and let the person go on or cancel. A checksum that does not match stays refused.
- Package date and kernel are pinned to 2026-10-13: move forward only after a VM test (NVIDIA 620.73.04 GA107 crash reports, linux-zen 7.3.7).
- Anything the owner thinks is "a bit wrong": to be listed in the next chat and added here.

## 3. Wording rule for the website
- Stable features say "stable" or nothing. Remove "still being finished" wording.
- Alpha features are shown with a visible **Alpha** label and the line "available on the alpha channel".
- The new desktop (our own compositor) gets no pictures on the main pages (owner's rule); it stays under In development.
- ™ only, never ®. No claim without a screenshot or test behind it.

## 4. Screenshot plan

**Where:** a fresh VM only, never the laptop, so no personal data can appear. Throwaway user (no real name, email, files, Wi-Fi names, photos). A fake name such as "Demo" and a neutral wallpaper.
Use the existing rig under `~/zohara-vm` (see `scripts/vm/vm.py` and the VM notes); start from a clean copy or a new disk, not the owner's laptop settings.

**Two sets:**
- **Stable set:** VM on the `zohara-stable` channel, Settings and Store from stable.
- **Alpha set:** VM on `zohara-alpha`, only for alpha-only pages (Zohara Agent, newer Link features). Filenames end in `-alpha`.

**Rules:** 1920x1080 (or the same size as the existing ones), dark and light for the main pages, dark only for the rest. Same crop on every shot. Saved as `.webp` like the existing `assets/img/settings-*.webp`. Each shot is looked at before it is kept (no empty pages, no error dialogs, no private info).
Hardware that the VM cannot show (real HDR, dedicated GPU, Bluetooth devices, battery) gets the control screenshot only, and the page text must not promise more.

**Settings shot list (stable):** Home, System, Display (new controls), Sound, Power & battery (swap/hibernate), Storage, Bluetooth & devices, Mouse, Touchpad, Keyboard, Network & internet, Personalization (window buttons, cube, lock screen, themes), Apps (badges and filters), an app's details (folders), App permissions overview, Windows programs / Gaming (Windows games, per-game gear, Proton-GE), Java, Android apps, Accounts, Time & language, Accessibility, Privacy & security, Login lock, Zohara Update (download routes, pause), Troubleshoot, About, USB & storage devices.
**Alpha set:** Zohara Agent, Zohara Link (files, streaming, away from home, ZO-AI switch), counter has no screen.
**Store set:** home, search AUR with warning, script viewer, Library groups (AUR, AppImage), Updates page.
**Other:** Welcome, Link page, installer (light side panel), Agent. Only if the owner wants them in this round.

## 5. Order of work
1. This doc, reviewed by the owner.
2. Prepare the VM (stable build), take the stable Settings set, owner reviews the pictures in a scratch folder.
3. Alpha VM, alpha-only pages.
4. Fix or remove what the owner decides in section 2 (each fix tested in the VM before it counts).
5. Website: new pictures, wording, Alpha labels, "New in 1.2" page. Pushed only on the owner's word.
6. Release test (fresh install and update from 1.1) in the VM. Stable promotion and the ISO build only when the owner says so.

## 6. Decisions by the owner (2026-12-10)
- **Every screenshot in light AND dark.** The website switches between them with its own light/dark theme toggle (the page shows the light set in light mode and the dark set in dark mode). Naming: `name-light.webp` and `name-dark.webp`; `site.js` / CSS picks by theme. Alpha ones end in `-alpha`.
- **Welcome** (the first-start app) gets screenshots too, plus Settings, Store, Link, Agent: "show everything". The old note "only Settings first" now means: Settings is done first, the rest follow in the same round.
- Settings sidebar: no separate "Zohara" section. Zohara Update, Link and Agent are normal rows after Privacy & security (branch `sidebar-agent-update`, not published yet).
- Zohara Agent page gets a version row with "Check for update" / "Update" that updates only the Agent package (separate from the system update).
- Container screenshots are NOT used for the website: they showed the laptop's model name (DMI). VM only.

## 7. Not decided yet
- The version number and name of the release (the owner wrote "1.2"), the ISO date, and whether 1.2 needs a new ISO or only stable updates.

## 8. 1.2 gate checklist (owner, 2026-12-14)
1. **Save the desktop work.** The per-app graphics card commits (branch `claude-display` in `~/Documents/zohara-desktop-display`, 18 commits not pushed anywhere; its only remote is the local `~/Documents/zohara-desktop` folder) go to a branch `test-second-gpu`. Open: which remote (GitHub repo) the owner wants; the public repo takes squashed exports only.
2. **Stable screenshots:** Settings, Store and Welcome, in a fresh VM, light and dark; this also checks that 1.2 really works.
3. **Settings and Store to stable:** click-test the 10 December builds in the VM, then promote both on the same day. Promotion only on the owner's word.
4. **1.2 blockers:** the AppImage checksum rule (Store finding 2) and the Waydroid problems (microphone hang, Instagram crash) are fixed or marked "not ready" and left out of the 1.2 text.

## 9. Findings of 2026-12-14
- **Narrow windows.** A Haiku 5.5 test run resized Settings to 5 sizes on 6 pages in the VM: Home, Gaming, Apps, Update and Display broke (clipped cards, one-letter text columns, cut-off buttons). Fixed in `zohara-settings` (pushed to main = alpha as 4fd2c28 on 2026-12-14 after a VM re-test: 27 of 30 combinations were fine, Apps was then fixed and checked by hand at 604 and 700 px): Home wraps, labels wrap, My games, Update and filter chips wrap, search and add rows left the header, Brightness slider shrinks. At the smallest width (604 px) Apps still scrolls sideways a little. Keyboard page change not seen in the VM.
- **Slow start.** Settings runs `pacman -Si zohara-agent` (about 0.7 s here) and `id -nG` and builds the Home page before it shows a window. Plan: show the window first, fill the slow parts in afterwards; measure before and after in the VM.

- 2026-12-14: item 3 done: Settings 0.1.0.202612141711 promoted to stable after VM click tests (Store 202612092005 was already on stable); verified with real pacman. Counter is now live on stable.

## 10. State on 2026-12-25

**Direction (owner):** Zohara moves from KDE Plasma to its own desktop (`zohara-desktop`); Plasma stays as a choice. The new desktop is standard in 2.0,
or experimental in 1.3. So 1.2 is a fixes release on Plasma: the new desktop is not part of it, and no new Plasma-only polish is started for it.

### Fixed on branch `fixes-1.2` (not on master)
| Where | Problem | Now |
|---|---|---|
| Store, `community_updates.rs` | an AppImage update with no published checksum went in with only a log line | asks first, Cancel is the default; without a yes nothing is downloaded. The first-install question says it too |
| Store, `community_updates.rs`, `aur.rs` | update checks and AUR requests could be redirected to plain http | https only, at most 5 redirects |
| Store, `pacman_updates.rs`, `backend.rs` | newer package lists could stay behind on an older system, so the next install mixed two days | stops when a system package is behind the lists, and puts the lists back when nothing was installed |
| Store, `aur.rs` | the build script was compared once only, and never for updates | compared at every try until the build succeeds, updates included. A script nobody opened still has nothing to compare with |
| Store, `appimage.rs` | an update with a bad id became a second app; a file name over 100 characters gave an app that could not be removed | refused; ids are cut at 100 |
| Welcome, `migrate.rs` | root wrote through guessable names and links in people's folders; old owner numbers and set-user-ID came along | folders held open, unguessable names, owner and mode set on the open file, the old disk mounted where only root can enter |
| Welcome, `migrate.rs` | found while fixing: an old `/home` that is a link off that disk led into the running system, whose files would then be "moved" onto themselves and removed | the job stops before touching anything |
| `zohara-keyring/PKGBUILD` | `SKIP` instead of checksums | real SHA-256 sums; run `updpkgsums` after changing a file |
| Settings, `main.rs` (its own `fixes-1.2`) | the window waited for `pacman -Si zohara-agent` on beta and stable | the window opens first; the Zohara Agent row appears when pacman has answered |

**Tested (cloud session, no Arch mirrors there):** 87 Store tests and 19 Welcome tests outside the GTK build (tests that need the internet or a full session were left out);
the full Store, Welcome and Settings code type-checks against the GTK bindings; the Store's root script ran against real pacman with local test repositories,
5 of 5 cases, where the old script fails 2 of them; the keyring sums match the files.
**Not tested:** a real package build on the pinned Arch day (start the three `Build & Publish` workflows on the branch: off master they only build),
any window or click, a whole move from a real old disk, and the start time of Settings before and after.

### systemd 263 (reached Arch on 2026-12-24)
It does not reach 1.2: `zohara-pipeline/manifest.json` still approves 2026/10/13. For the day that date moves: the only unit with `ProtectSystem=strict` is
`zohara-active-count.service`, which writes only to its `StateDirectory`, and `70-zohara-uinput.rules` has no empty match. Read, not run.

### Gate checklist (section 8) today
1. **Desktop work:** `zohara-desktop` branch `compositor-2026-12-23` (pushed 12-25) has a per-app graphics card choice (`crates/shell-services/src/gpu.rs`).
   Whether all 18 commits of the laptop's `claude-display` are in it can only be compared on the laptop. It does not hold up 1.2.
2. **Stable screenshots in the VM, light and dark:** not done.
3. **Settings and Store to stable:** done on 12-14, but without the fixes above. Once `fixes-1.2` is on master and main, Store, Settings, Welcome and Keyring need
   a new build, the click test and a new promotion. Settings `main` has also gained the page that installs Zohara's own desktop (alpha only) since 12-14.
4. **Blockers:** the AppImage rule is written (above). The Waydroid microphone hang and Instagram crash are open: no fix or notes for them in these repositories.
   Until the owner decides otherwise the 1.2 text does not mention microphone use in Android apps or Instagram.

### Click test before stable
- Updates page: an AppImage whose release has no checksum: Cancel changes nothing, "Update anyway" updates it.
- Open an AppImage file: the question, then "Install anyway".
- Update a Chaotic-AUR app; install a repository app; build an AUR app after "View script".
- Welcome: move from an old disk (ext4 and Btrfs), files owned by the new account, old system kept when something stayed behind.
- Settings on the stable channel: opens at once; the Agent row stays away when the channel does not have it.

### The owner decides
- Waydroid: leave it out of the 1.2 text, or hold 1.2 until it is fixed.
- A new ISO for 1.2, or updates only; the ISO date, and the release name.

## 11. Release candidate, branch `release-1.2-rc` (2026-12-26)

Owner, 2026-12-26: make a 1.2 release candidate as a branch of this repository with all the new packages; **not to be released yet**. Pushing the branch builds
and publishes nothing: every workflow here starts from master, beta (Store), `v*` tags, pull requests or a manual start, and `zohara-packages` refuses builds
of this repository that are not from master.

What the branch holds on top of `fixes-1.2`:
- `ZOHARA_VERSION` is 1.2 (About, os-release, installer).
- The ISO takes Settings from one fixed commit, `zohara-profile/settings-ref`, instead of whatever is on `main`. **After the release put `main` back in that file on
  master**, or development ISOs keep the 1.2 Settings.

### Packages (channel databases read on 2026-12-26)
| Package | Stable now | In 1.2 | State |
|---|---|---|---|
| `zohara-store` | 0.1.0.202612092005 | new build of this branch | fixes of section 10 |
| `zohara-settings` | 0.1.0.202612141711 | new build of `zohara-settings` branch `release-1.2-rc` (commit in `zohara-profile/settings-ref`) | today's stable plus the faster start, the kernel module protection (section 13) and the version step. Without the page for Zohara's own desktop, which is on `main` since 12-25 |
| `zohara-welcome` | 0.1.0.202609290649 | new build of this branch | the "still being finished" banner is gone (on alpha since 10-06), fixes of section 10 |
| `zohara-fluent-icon-theme`, `-cursor-theme`, `-gtk-theme` | not there | 202610211535 | on alpha; must go to stable, or updated machines keep the Chaotic -git builds |
| `zohara-nordzy-icon-theme` | not there | 202610211535 | **missing from alpha too, see below** |
| `zohara-keyring` | 202610051318 | unchanged | same files; only the recipe has real checksums now |
| `zohara-snapshots` | 1-2 | unchanged | |
| `zohara-voice`, `zohara-voice-model` | 1.9.4-2, 1-1 | unchanged | |
| `zohara-linkd` | 0.1.0.202610171656 | unchanged | alpha has 0.1.0.202611120032 with the newer Link features; section 1 lists some of them, so either that build goes to stable or the text drops them |
| Zohara's calendar (`zohara-calendar`) | not there | later addition, if ready | optional: on the channel, **not installed by itself**, so not in `packages.x86_64` and no package depends on it. Fixes first; does not hold up 1.2 |
| Zohara's file manager | not there | later addition, if ready | **new installs only**: into `packages.x86_64` and the new user's default for folders. Existing computers keep Dolphin, so nothing may depend on it or replace Dolphin. Does not hold up 1.2 |

Left out, alpha only: `zohara-compositor` (own desktop), `zohara-agent`, `zohara-ai`, `zohara-terminal`, `zohara-update`, `zohara-usermgr`.

### Found while making the branch
1. **No ISO can be built today, from any branch.** The Dockerfile takes the four theme packages from alpha and stops when one is missing, and `zohara-nordzy-icon-theme` is not
   in the alpha database. The build that holds all four (run 39626994570) is kept by GitHub until 2027-01-19: publishing it to alpha again fixes it. After that date
   the themes need a new 45-minute build. Why the package went missing is not known.
2. **Updated computers and the version number.** `zohara-settings.install` only turned the old build dates into 1.1, so 1.1 would have stayed. Fixed on the Settings
   branch: installing the 1.2 Settings makes it 1.2 (tested on sample files).
3. **How it can be published later:** Store, Welcome and themes only from a master build; Settings only from its `main`, `beta` or `stable` branch. For a Settings without the
   desktop page that means its `stable` branch.

### Moving the Arch date (not moved: 2026/10/13)
The plan asks for a VM test first, and the owner signs the date. What a move brings:
| Part | At 10-13 | Later | Meaning |
|---|---|---|---|
| Plasma | 6.7.5, with the X11 session | 6.8 from 10-15 | X11 session goes away; Settings on stable must have the X11 step (it is in today's stable, which is newer than `e871787`) |
| Kernel and NVIDIA | before Linux 7.3 | 7.3.x, 620.73.04 | [open report](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1700): laptop RTX 3050 and 3050 Ti (GA107) not started by the driver. A commenter traced it to a PCI change in 7.3.4; not confirmed by NVIDIA, no fix there on 12-23. 620.85.02 is newer but has its own freeze report |
| systemd | 262 | 263 from 12-24 | read in section 10: nothing of Zohara's seems hit; not run |
| Own packages | built against 10-13 | rebuild all | the CI containers follow the approved date by themselves; `latte-dock-ng` and other Chaotic packages need a check |

**Replaced by section 13:** staying on 10-13 is no longer the advice, because of a security hole in its kernel.

## 12. Target date and channels (owner, 2026-12-26)

**Target: Thursday 2026-12-31.** It is a target, not a yes: the release waits for the owner's word. What is not ready stays out of 1.2.

| Day | Step | Needs | Can it slip? |
|---|---|---|---|
| Sun 12-27 | Package builds of `release-1.2-rc`; the missing Nordzy theme back on alpha | the owner's yes to both | little: the builds run on GitHub. A failure on the real Arch day is still possible, the code was only type-checked against GTK |
| Mon 12-28 | **Last day for anything new.** Test ISO from the branch, then VM: fresh install, and an update from 1.1 | the owner asks for the ISO; the VM rig is on the laptop | **yes**: the update from 1.1 to these packages was never run, and a failure costs a day |
| Tue 12-29 | Click test (list in section 10) | the owner | **yes**: only the owner can do it |
| Wed 12-30 | Screenshots, light and dark; website text | VM on the stable packages | **most likely to miss**: about 25 Settings pages plus Store and Welcome, each twice. Suggested fallback: release with Home, Update, Gaming, Display and the Store, the rest later |
| Thu 12-31 | On the owner's word: branch to master, master builds, stable, ISO, website | the owner | the ISO takes about an hour to build, then upload and a boot test |

The calendar and the file manager are in only if they are on alpha and tested by Monday evening. The Waydroid microphone and Instagram problems have no fix in sight for this
date: they stay out of the text.

### Release candidate branches per repository
Every repository with 1.2 changes has a `release-1.2-rc`; changes for 1.2 collect there.
- `zohara` and `zohara-settings`: have it.
- `zohara-website`: gets one with the first 1.2 text or picture. Nothing yet.
- `zohara-link`: gets one only if the newer Link goes into 1.2 (section 11).
- `zohara-packages`, `zohara-pipeline`, `zohara-apps`, `zohara-updates-system`: nothing for 1.2. `zohara-agent`, `zohara-terminal`, `zohara-desktop`: alpha only.

### Is the beta channel free for release candidates? (read on 2026-12-26, nothing changed)
Yes: it holds one package (`zohara-keyring` 202610051318), and the daily counter has never counted a computer on it (it began in December and misses older installs).
To use it:
1. A computer follows one channel only, so beta needs **every** Zohara package of 1.2, unchanged ones included. Until then a computer on beta gets no Zohara updates.
2. `zohara-packages/scripts/verify-source-run.sh` accepts builds of `zohara` only from master, and of `zohara-settings` only from `main`, `beta` or `stable`. A rule that lets
   `release-1.2-rc` go to beta, and to beta only, has to be added.
3. The approved Arch date is one file for all channels, so beta cannot try a newer Arch day.
4. Afterwards stable must get the same or newer versions, or computers that go back to stable keep the candidate.

If the owner means only the branches by "test channels", none of this is needed.

## 13. Kernel: security hole in 7.2.9, and how computers get a fixed one (2026-12-26)

The owner wants the kernel's bug and security fixes to reach existing computers with 1.2. **No date is approved: that is the owner's step, with his key.**

### Does CVE-2026-145930 ("Dirty Wrap") affect Zohara?
**Treat it as yes.** Any program or user on the computer can become the administrator, and working attack code is public ([disclosure](https://www.openwall.com/lists/oss-security/2026/12/16/3)).
- Affected from 4.20; fixed in 6.1.195, 6.6.165, 6.12.122, 6.18.68, 7.3.9 and 7.4-rc6. Zohara's 7.2.9 is inside, and [7.2 ended with 7.2.15](https://lwn.net/Articles/1104629/) in November, before the fix.
- The hole is in the module `tls`. An ordinary user gets it loaded through a user namespace (the module `bonding` pulls it in). Zohara needs user namespaces for Flatpak and its sandboxes.
- Not proven: Arch was not on the list of tested systems, and Zohara was not attacked. That Arch builds `tls` as a module (`CONFIG_TLS=m`) is expected but was not read from its config (the site
  refused). Check on a real computer: `modinfo tls`. If it said "builtin", the protection below would do nothing.

### Protection now, for 7.2.9 (on the Settings branch, not published)
`/usr/lib/modprobe.d/zohara-tls.conf` sends every load of `tls` through `/usr/lib/zohara/zohara-tls-gate`: refused on a kernel without the fix, loaded as always on a fixed one.
- **Undo:** none needed, it ends by itself with the new kernel. By hand: an empty `/etc/modprobe.d/zohara-tls.conf` and a restart.
- **Stops working meanwhile:** network bonding, some server network cards (Mellanox ConnectX, Chelsio, Netronome), NFS over TLS, kernel TLS in web servers. HTTPS, browsers and VPNs do not use it.
- If `tls` is loaded and in use when Settings updates, the computer is protected from the next restart.
- Tested: 30-odd kernel versions; real `modprobe` with a made-up module tree sends `tls`, `tcp-ulp-tls` and `bonding` through the gate. Not tested: a real 7.2.9 computer.
- It covers this hole only. 7.2 gets no fixes for any other, so it is not a replacement for the new kernel.

### Ways to a fixed kernel
| | A. A newer day for everything | B. Only kernel, headers and NVIDIA on top of 10-13 |
|---|---|---|
| How | approve a day with `linux-zen` 7.3.9 or later in `manifest-v2.json` | nothing can do it today: the signed list can hold packages back, not add single ones, and a `linux-zen` in Zohara's own channel loses to Arch's because Arch's repositories come first |
| Work | tests, and the approval tool that writes the second list (unfinished on `zohara-pipeline` branch `wip/x11-gate`) | a new field in the signed list, new code that runs as administrator, and its tests |
| Risk | 2.5 months of changes at once: Plasma 6.8 without X11, systemd 263, NVIDIA 620.85.02 | new kernel with October tools: a mix nobody else runs, and every later kernel fix needs it again |
| Already tested | Settings with the X11 protection is on stable since 12-14; a full update 10-13 to 11-28 passed in the VM | nothing |

**Recommendation: A, with the protection going out first (section 14 says what must be ready before the kernel day).** B is not quicker once its code is written and tested.

**Which day:** Arch moved `linux-zen` 7.3.10 to its normal repositories on 12-23 in the evening, so 2026/12/24 is the first candidate. Before choosing, read that day's
package list on the laptop: `linux-zen` must be 7.3.9 or later. The archive cannot be read from the cloud session.

### NVIDIA
**Corrected by section 14:** the start fault is tied to Legion Gen 7 laptops, and the driver should not be held at 615.78.08.
- **RTX 3050 and 3050 Ti laptops (GA107):** a PCI change in 7.3.4 can keep the card from starting ([report](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1700)). Seen on two Lenovo Legion models; drivers 615.78.08, 620.70.06 and
  620.73.04 all fail, so **no driver version avoids it**. Kernels before 7.3.4 avoid it but have the security hole. No sign was found that 7.3.10 fixes it; its change list could not be read. The laptop
  still runs on its Intel graphics, but a monitor on the NVIDIA port stays dark.
- **Driver 620.85.02** (Arch's since 12-04) has open reports of freezes ([RTX 5070 laptop](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1717)) and damaged data ([RTX 3050 laptop](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1695)), one reporter each, neither confirmed by NVIDIA.
  Existing computers can stay on 615.78.08: the signed list can hold `nvidia-open-dkms`, `nvidia-utils`, `lib32-nvidia-utils` and `opencl-nvidia` (per a session of 12-12 it builds against 7.3.8; to
  repeat with the chosen kernel). New ISOs would get 620.85.02, because the ISO build does not read the held list.
- Ask for a test on a real RTX 3050 laptop before approving. The VM has no NVIDIA card.

### Order, and what must not be mixed up
1. Settings 1.2 (with the protection) on stable, **built against 10-13**, so that it starts on computers that have not moved yet. Package builds therefore stay on `manifest.json`.
2. Tests below, then the owner signs the day into `manifest-v2.json`. Never into `manifest.json`: an older Settings would remove Plasma (X11) without asking.
3. The ISO after that. ISO builds read the second list first since this branch (`scripts/approved-date.sh`); before, a new ISO would have shipped 7.2.9 again.

### Tests before the day is approved (VM, except where noted)
- [ ] Update from the 1.1 ISO: Settings 1.2 first, then the whole system through the Update page, with a throwaway key as on 11-29
- [ ] Restart: `uname -r` is 7.3.9 or later, no failed units, Wi-Fi, sound, sleep; Settings, Store, Welcome open
- [ ] The protection: on 7.2.9 `modprobe tls` is refused; on the new kernel it works
- [ ] Snapshot: go back to the one before the update, start, and update again. **Going back also brings back 7.2.9**; the protection is there only if Settings 1.2 was already in that snapshot
- [ ] X11: signed in to Plasma (X11) the update waits; the question appears; afterwards Plasma (Wayland) and Xfce sign in
- [ ] A failed download half way: the computer stays on 10-13
- [ ] NVIDIA modules build for the new kernel (container), then a real laptop: card starts, external monitor, sleep, a game
- [ ] Fresh install from an ISO of that day

### What it does to 31 December
The protection adds no delay. The kernel day adds about a day of VM tests and needs a real NVIDIA laptop, on the same Monday and Tuesday as the rest, so together they are **not likely to
be all done by Thursday**. If the tests are not clean by Wednesday evening the owner chooses: 1.2 on the 31st with the protection and the kernel a few days later, or 1.2 when the kernel is ready.
Whatever cannot wait is the protection: it can go to stable before 1.2.

## 14. Graphics cards on the newer kernel (2026-12-26)

The owner asked for every family, AMD and Intel too. Compared: `linux-zen` 7.2.9 with the October packages against 7.3.10 or 7.3.11 with NVIDIA 620.85.02, Mesa 26.3.x and December firmware.
**This is reading, not testing:** no card was started. "Safe" means that no report of a new fault was found for that family; a fault nobody reported would not show.

### Result
| Family | Move? | What was found |
|---|---|---|
| Intel integrated, 6th to 14th generation | yes | nothing found that is new in 7.3 |
| Intel Core Ultra (Meteor, Arrow, Lunar, Panther Lake) | yes, less certain | Lunar Lake: one black screen report on 7.3.6 (title only, another distribution's kernel). Panther Lake: black panel on a cold start since 7.1.6, so already there today |
| Intel Arc A and B | yes | B580: one report of games crashing on 7.3.9 with Mesa 26.3.3, no older version named as good. Nothing for the A series |
| NVIDIA GTX 16, RTX 20, 30, 40, 50 | yes, except the next row | single reports of freezes on 620.85.02 (below) |
| **NVIDIA RTX 3050 / 3050 Ti in Lenovo Legion Gen 7 laptops** | **no** | the card does not start |
| NVIDIA GTX 10 and older | no change | NVIDIA's driver no longer covers them; they run on `nouveau` today and will after. No new `nouveau` fault found |
| **AMD laptops with Ryzen graphics** | **wait** | screen brightness stuck at full on several models |
| **AMD RX 9070 / 9070 XT** | **wait** | the whole computer can crash |
| AMD RX 5000, 6000, 7000, 9060 | yes, with a note | pale colours over HDMI (below) |
| AMD RX 400/500 (Polaris) and older | yes, less certain | one RX 580 report: black screen on CachyOS 7.3.1, not tried on Arch's own kernel |

### The faults that matter
1. **AMD laptops, brightness stuck.** The slider moves and the screen stays at full. IdeaPad Gaming 3 (Ryzen 7 4800H): good on 7.2.15, bad on 7.3.3 to 7.3.8 ([Fedora](https://discussion.fedoraproject.org/t/screen-brightness-stuck-at-max-in-kernel-7-3-x/210313)); HP Victus 15 (Ryzen 5 5600H): bad on 7.3.6 ([report](https://github.com/omacom/omarchy/issues/21797)); ROG Ally X too.
   Likely cause: 7.3 takes some ordinary panels for OLED. No fixed version was found, and no boot option was shown to help. Certainty: high that it is real, unknown how many models.
2. **RX 9070 series, crash.** Kernel panic after "Failed to allocate phantom plane", from 7.3.9 on, hours apart, on the desktop or in games ([CachyOS](https://discuss.cachyos.org/t/linux-cachyos-7-3-9-2-kernel-panic-null-pointer-dereference-in-amdgpu-after-failed-to-allocate-phantom-plane-on-rx-9070-xt-during-chrome-video-playback/40467), [cause](https://github.com/omacom/omarchy-pkgs/issues/6597)); on the kernel's own [regression list](https://linux-regtracking.leemhuis.info/regzbot/stable/).
   A fix is written but was not in 7.3.11 or 7.4 on 12-24. Boot option `amdgpu.dcdebugmask=0x20000` should avoid it (one person, one day). 7.3.8 does not have the fault but has the security hole.
3. **RTX 3050 / 3050 Ti in Legion Gen 7.** Corrects section 13, which said all RTX 3050 laptops: the two reports are a Legion Y7000P IAH7 and a Legion 5 Pro 16IAH7 with the same BIOS, and other RTX 3050 laptops (HP Victus) do start on 7.3. From 7.3.4, also in 6.18.63 and later.
   A simple patch is posted, no released fix found. The laptop runs on Intel graphics; the NVIDIA card and ports on it are off.
4. **AMD over HDMI, pale colours.** Since 7.3 "Automatic" sends the limited range; some monitors then show black as grey ([Arch forum](https://bbs.archlinux.org/viewtopic.php?pid=2314219#p2314219), RX 5600, 5700 XT, 7600). Fix by hand in Plasma: Display, RGB range, Full. Cosmetic.
5. **AMD, not starting ("PSP load kdb failed").** RX 6600, 7600, 7900 XTX, 9060 XT, 9070 on CachyOS and Bazzite kernels. For the RX 6600 XT the reporter of [#1262](https://github.com/CachyOS/linux-cachyos/issues/1262) found **Arch's own 7.3.10 fine**, so it looks like those distributions' patches. `linux-zen` itself was not tried by anyone found; `iommu=pt` gets round it.
6. **Single reports, one person each:** RX 6650 XT does not sleep on 7.3.8; Radeon 680M graphics resets on 7.3.10 (title only); Renoir laptop loses its second monitor from 7.3.6; Ryzen 7 8845HS with RTX 4070 black on a cold start from battery on 7.3.3.

### NVIDIA driver: take 620.85.02, do not hold 615.78.08
Section 13 suggested holding the old driver. That is withdrawn:
- On Linux 7.3 the 615 driver cannot switch the card off when idle ([#1507](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1507)), so hybrid laptops lose battery life. 620.85.02 fixes it, by another project that [dropped its patch](https://github.com/bcrescimanno/homelab-nix/pull/1129) (title read).
- NVIDIA's December bulletin closes a hole that gives any local user more rights (CVE-2026-65152). Fixed from 620.73.04 on the 620 branch; 615 is not named among the fixed ones, so treat today's driver as open.
- Known against 620.85.02, few reporters each, no answer from NVIDIA: RTX 5070 laptop freezes ([#1717](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1717)), RTX 3050 6 GB laptop damaged data ([#1695](https://github.com/NVIDIA/open-gpu-kernel-modules/issues/1695)), RTX 3060 Ti crashes in games (also on older drivers).

### Mesa and firmware
- Take a day with **Mesa 26.3.3 or later**: it repairs faults of 26.3 on Tiger Lake, Meteor Lake, Polaris and with KWin on Intel.
- AMD firmware 20260910-1 broke the Radeon 680M; 20260910-2 repaired it in September, before today's date.

### What Zohara can do for the affected computers
**Today: nothing per computer.** The signed list holds packages back for everyone or for no one. There is one kernel in the boot menu. Going back means an old snapshot (Btrfs only), which brings back 7.2.9 with its hole.

**Proposed: a second kernel in the boot menu, `linux-lts` with its headers.** Arch has 6.18.70, which contains the Dirty Wrap fix (6.18.68).
- Helps by the reports: RX 9070, RX 6650 XT sleep, RX 6600. Brightness: expected, since the fault came with 7.3, but nobody was found who tried it. **Does not help the Legion:** the same PCI change is in 6.18.63 and later.
- Settings can already offer a package by hardware (`data/recommended.json`, `when: amd-gpu`), but that shows after the update and knows only the maker, not the model. It would also reach AMD desktops.
- To build: the boot menu must be rebuilt after installing (no hook for that was found in the profile), NVIDIA modules must build for both kernels, `/boot` needs the room, and Settings needs a "start with the older kernel" switch, because the owner wants buttons.
- Must come with the new date, not before: the `linux-lts` of 10-13 has the hole too.

**Also proposed: a question before the update** on the computers above, like the X11 one (`x11_gate.rs`): "Your laptop's brightness control may stop working after this update", with Update and Wait. It needs the model or card number, which Settings does not compare today. Whoever waits keeps the `tls` protection.

### Does it change the recommendation?
**Yes, in the order, not in the goal.** The new kernel stays the aim, and 1.2 on the 31st goes out with the protection only. The kernel day follows once
1. `linux-lts` is in the boot menu and tested, or the brightness and RX 9070 fixes are in a released kernel;
2. it was tried on one real AMD laptop and one real NVIDIA laptop (the VM has neither);
3. the day has Mesa 26.3.3 and NVIDIA 620.85.02 or later.

### Not opened or only partly read
`gitlab.freedesktop.org` (the AMD and Intel trackers themselves) was not opened, only pages that quote it. NVIDIA #1713 and #1507, omarchy #24171, #22669 and #24148, bazzite #6422: title only, the page did not load.
The change lists of 7.3.8 to 7.3.11 were read in part; 7.3.8 limits the pale-colour change to HDMI, and no brightness, RX 9070 or Legion fix was seen in the parts read.
