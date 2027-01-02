# Gotchas

Real traps in this project that already cost real time once. If you hit
one of these again, it means this file wasn't read, not that the problem
is new. Add to it whenever something takes more than a few minutes to
figure out and isn't obvious from the code alone.

## Calamares / the installer

**Calamares' `mount` module can crash with SIGPIPE on Btrfs.**
`src/modules/mount/main.py`'s `mount_partition()` runs
`subprocess.check_call(["umount", "-v", root_mount_point])` after setting
up subvolumes, and that verbose `umount` sometimes dies with `SIGPIPE`
instead of exiting cleanly, failing the whole install. This is a six-year-old
unresolved upstream bug — other distros hit it too, no fix has landed.
Confirmed on real hardware (Dell Latitude, 2026-09-28).
Worked around in `zohara-profile/airootfs/root/customize_airootfs.sh`,
which `sed`s the `-v` flag out of the installed `mount/main.py` after
pacstrap. It's defensive: if the sed pattern stops matching (Calamares
changed the line), the build prints a warning instead of silently no-op'ing.

**`extraMountsEfi` in `mount.conf` is dead. Calamares 3.3+ wants `efi: true`
on an entry inside `extraMounts` instead.** Our config used the old key,
so `efivarfs` was never mounted into the target — Calamares 3.4.2 just
ignored the whole unknown key with no warning. Every UEFI install failed
at the bootloader step: `grub-install` needs `/sys/firmware/efi/efivars`
to register a boot entry, and without it: `EFI variables are not supported
on this system`. Fixed in `zohara-profile/airootfs/etc/calamares/modules/mount.conf`.
If you're editing Calamares module configs, check the *installed* Calamares
version's own schema/docs, not memory of an older one — keys get silently
dropped, not rejected.

**A stale `work/` directory makes `mkarchiso` skip the entire build, silently,
exit 0, no ISO.** mkarchiso gates its whole build mode behind one sentinel
file in `work/`, not just the squashfs step. `zohara-profile/build-iso.sh`
now always `rm -rf`s `work/` before building and explicitly fails if no ISO
exists afterward, rather than trusting the exit code.

**GRUB's Btrfs reader can't read a file that ends in a sparse hole.** The
kernel image ends in zero padding; the copy unpacked from the squashfs
stores that tail as a hole. Plain `cp` keeps the hole, Linux reads it back
as zeros (so `cmp` says the files are identical), but GRUB 2.16 stops at
the last stored block and fails with `premature end of file
/@/boot/vmlinuz-linux-zen`. It looked like a Btrfs reflink/compression
problem and wasn't -- a standalone `--reflink=never` copy still failed.
Copy boot files with `cp --sparse=never --reflink=never`. Found by
installing in the QEMU test VM and reproducing the Dell's exact error.

**A failed install can leave the Windows EFI partition with a corrupted
`EFI/Zohara_OS` folder**, and grub-install then fails on the next try. Fix
from Windows (admin): `mountvol S: /s`, `chkdsk S: /f`, `mountvol S: /d`.

**Dell SupportAssist hijacks boot after failed boots.** After two failures
the firmware auto-launches SupportAssist OS Recovery, and picking Zohara
just shows its scan screen; if the boot entry is gone it says "no bootable
device". Turn off BIOS > SupportAssist System Resolution > Auto OS
Recovery Threshold before testing installs, and use
`scripts/repair-boot-entry.sh` if the Zohara_OS entry is missing.

## Build pipeline

**A Docker BuildKit cache mount is a directory *snapshot*, not just a cache
for files that get written there anyway.** `Dockerfile` deliberately does
NOT cache-mount `/tmp/debtap` or `/tmp/calamares`: a cached empty directory
there would short-circuit the `git clone` into it (the clone sees a non-empty
mount point from a previous layer and may behave oddly), and the AUR build
artifacts need to live on the same filesystem layer as the later `cp`
anyway. Only mount pacman's own package cache dir as a BuildKit cache.

**`scripts/create_update_bundle.sh` used to extract package payloads directly into
the live checked-out `zohara-profile/airootfs`.** That's untracked output,
so `git reset --hard` never cleans it — it silently accumulates and causes
"exists in filesystem" conflicts on a reused clone. It now extracts into
the bundle's own scratch copy instead.

**pacman fetches `<section name>.db`, not `zohara.db`.** Installed systems
have `[zohara-stable]` in `/etc/pacman.conf`, so `pacman -Sy` asks the
`zohara-packages` release for `zohara-stable.db`. The publish workflow used to
upload only `zohara.db`, so on every fresh install `pacman -Sy` failed with a
404 and no system update (kernel included) could be installed. Found by running
an update in the QEMU test VM (2026-09-30); the publish workflow now uploads
both names. If the section name and the release's file name ever differ again,
this comes back. The same run showed that two packages published within seconds
of each other can overwrite each other's entry in the database (`zohara-voice-model`
was in the release but not in `zohara.db`).

**`makepkg` sets `SOURCE_DATE_EPOCH`, and that silently changes some CMake projects.** whisper.cpp's
ggml turns every SIMD option (AVX, AVX2, FMA, ...) off by default when it sees that variable. The
`zohara-voice` "AVX2" build set no flags of its own, so under `makepkg` it came out byte-identical to the
baseline build: same hash, zero AVX instructions, and every machine ran the slow path (4.4x slower). A
plain `cmake` run does not show it (no `SOURCE_DATE_EPOCH`), which is why it looked fine when tried by hand.
Pass the flags explicitly, and check with `objdump -d BINARY | grep -c ymm` on the built package, not on a
hand build. Found 2026-09-30.

**Brave Origin and Brave Browser are different products.** `brave-origin-bin` is Origin (the one Zohara
ships), `brave-bin` is Browser. The `Dockerfile` cached `brave-bin` for a while by mistake; nothing installed
it, it only cost a 192 MB download. Brave Origin is free on Linux but asks once on first launch: the user
must click "Proceed with Origin for free on Linux".

**A single 503 from `cdn-mirror.chaotic.cx` fails the whole ISO build.** The `Dockerfile` fetches
`chaotic-keyring` and `chaotic-mirrorlist` with no retry. It happened on 2026-09-29 (run at 06:50 UTC, failed
after 3 minutes at "Build Docker builder image"). Re-running the build is enough.

## Release admin site (zohara-updates-system) and Render

**Render "Resume" restarts the last build that went live, not the newest commit.** Suspending the old open service and resuming
it later put the old, login-free code back on the internet for minutes (its newer commit had been cancelled by the suspend).
Add the environment variables first, then resume, then press "Deploy latest commit". Check with `curl -I` that `/` answers
303 to `/login`, never 200, before leaving it. Suspending needs a typed phrase (`sudo suspend web service <name>`).

**`/publish` on the old service trusted the repository named in the form.** Any repo the GitHub App was installed on, and any
run id, could be published to the stable channel, and installed systems accept unsigned packages from `[zohara-stable]`
(`SigLevel = Optional TrustAll`). The new workflow lists the allowed source repos and re-checks the run itself
(`zohara-packages/scripts/`). Keep both checks when changing either side.

**Never name a file after a secret, and never attach key files or screenshots of secret fields to a chat.** A client secret was
saved as `<secret>.txt` and a Render screenshot showed the start of a private key: both ended up in a transcript. Rotate
anything that was shown (see open item 1 in `HANDOFF-2026-10-04.md`).

**The GitHub App repository picker freezes Chrome** (the whole renderer hangs). Submit the settings form directly instead:
`install_target=selected` plus one `repository_ids[]` hidden input per repo id. Also: a Chrome-extension click on "Generate a
private key" did nothing; a human click works.

**GitHub Actions: only one run per concurrency group waits, the others are cancelled.** That is why `publish.yml` has no
`concurrency:` block: with several packages dispatched at once, the middle ones would be dropped. It re-reads the published
database after upload and merges again instead.

## Linux dev machine (Ubuntu / Zorin)

**`docker.io` alone cannot build the ISO image.** The `Dockerfile` uses BuildKit cache mounts, and Ubuntu's
`docker.io` ships without `buildx`: "BuildKit is enabled but the buildx component is missing". Install
`docker-buildx` as well. If `docker.service` fails with "no sockets found via socket activation" after a
remove and reinstall, run `daemon-reload`, `reset-failed docker.socket docker.service`, then restart
`docker.socket`. Zorin's libadwaita is 1.5, but the apps ask for `v1_6`, so they do not compile on the host:
build in an Arch container (that is also what makes the result an Arch binary).

**The QEMU test VM drops and sticks keys if you type fast.** `vm.py type` at its default speed left a key
repeating (a wall of `NNNN`) and the guest stopped answering Ctrl-C. Slow the typing down (0.15 s between
keys, 120 ms hold), and for anything long serve a script from the host and type one short `curl | bash`.
See `scripts/vm/README.md`.

## Windows dev machine

**Windows checkouts can't create real symlinks** (no
`SeCreateSymlinkPrivilege`). Any `.wants/` systemd unit symlink or
`/etc/localtime`-style symlink checked out on Windows becomes either
missing or a regular file containing the link-target text — and a regular
file there *shadows* the real unit forever, even after a package update
ships a fixed one. Pinned symlinks are excluded from the Windows-side
rsync overlay with `git update-index --skip-worktree`; `build-iso-wsl.sh`
builds from a Linux-side clone instead, where the symlinks are real, and
layers uncommitted Windows edits on top. If a service mysteriously won't
enable or a stale config keeps winning, check whether it's a
skip-worktree-pinned path that's supposed to be a symlink.

**A backgrounded WSL process dies when the `wsl -e ...` invocation that
started it returns**, even with `nohup` and `&`. Use `setsid nohup ... &
disown` from inside the `wsl -e bash -lc "..."` command, not just `nohup`,
or the "background" build silently vanishes the moment the launching
command completes. Follow the launch with a `sleep` in the same command
(a few seconds is enough) or the detached job can still be killed.

## Git / line endings

**The signed update manifest broke because of CRLF vs LF, not a signing
bug.** It was signed on Windows (CRLF), then git normalized it to LF on
push — the signature never matched the served bytes, for every real
client, for as long as it existed. `manifest.json` and its `.minisig` are
now marked `-text` in `.gitattributes` so git never touches their line
endings, and CI verifies the signature against the committed file on
every push so this can't silently regress again.

## Terminal / shell

**ssh to SourceForge can crawl at ~17 KB/s while the connection is fast; use `-o IPQoS=throughput`.** From Pakistan
the round trip to `frs.sourceforge.net` is ~400 ms, and with ssh's default traffic marking an upload of the ISO
ran at about 17 KB/s (about 60 hours) although the raw uplink is ~6 MB/s. Marked as bulk traffic it ran at
about 5.6 MB/s (the whole ISO in ~12 minutes). `scripts/upload-iso.sh` sets it. When a transfer is slow, measure
the raw link to a neutral server first (`curl -X POST --data-binary @file https://speed.cloudflare.com/__up`), and
do not trust rsync's own rate display for the first minute. SourceForge usernames are lowercase (`zohaib-baig`).

**SourceForge cannot give a browser a direct download; the website uses OCI Object Storage for that.** Both
`sourceforge.net/projects/.../download` and `downloads.sourceforge.net/project/...` show SourceForge's "Your download
will start shortly" page to browsers (the second one behind a Cloudflare "Just a moment" check first). `curl` gets a
plain 302 to a mirror, which is why testing with `curl` looked fine. Do not "fix" the button by switching SourceForge
link styles. The ISO is on a public OCI bucket (`ap-mumbai-1`, namespace `bm27e3oxmp04`, bucket `zohara-os`) and
SourceForge stays as a mirror. Details and the upload commands are in `docs/HANDOFF-2026-09-30.md` (open item 7).

**Oracle's OCI CLI installer fails on Python 3.12, and its browser login needs the password every time.**
`install.sh` bundles virtualenv 20.6, which crashes on 3.12, and `python3 -m venv` needs `python3-venv` (not
installed). What worked: `python3 -m venv --without-pip DIR`, `get-pip.py`, `DIR/bin/pip install oci-cli`. For
uploads use `oci session authenticate` (no API key left on disk; the token lasts about an hour, so start the upload
right after logging in) and `oci os object put --part-size 128 --parallel-upload-count 6`. A browser extension's file
upload is capped at 10 MB, so the ISO cannot go through the console from an automated browser.

**`pkill -f PATTERN` (and `pgrep -f`) can match the very shell that runs it.** If PATTERN appears in your own
command line (for example a script name you are also typing), the shell kills itself and the tool reports exit
code 144. Anchor the pattern (`pgrep -f '^python3 srv.py'`), use the process id, or stop the thing through its
own interface (`vm.py quit`). Also: a wait loop that greps a log for ` Install$` matches `click Install` too;
wait on a file or a line that only the target produces.

**zsh (the default live-USB shell) does not treat pasted lines starting
with `#` as comments the way bash does.** A script comment containing an
apostrophe (`"the installer's..."`) opened an unterminated quote and hung
the paste at a `quote>` prompt. Any script meant to be copy-pasted into a
terminal whose shell isn't guaranteed to be bash should wrap itself as
`bash <<'EOF' ... EOF` so the receiving shell just hands the whole block
to bash, comments and all. Reproduced by feeding the script to an
interactive `zsh -f -i` inside a real pseudo-terminal (`script -qfec`);
piping into non-interactive zsh doesn't reproduce it.

## Packages, signing, the Store and Settings (2026-10-06)

* **A new package never arrives with `pacman -Syu`.** Upgrades only touch installed packages. To ship a brand-new package
  (like `zohara-keyring`) to existing machines, make an installed package depend on it (Settings and the Store do). Then
  publish it to **every** channel, or installing from alpha/beta fails on the unresolved dependency. CI containers do not
  have it either: build with `makepkg --nodeps`.
* **A signed repository breaks machines that do not have the key yet** ("unknown key", tested). Order: keyring package
  first, signing secret second, `SigLevel = Required` last. `Optional TrustAll` still checks a signature that is there.
* **The Store refuses a manifest older than the date the machine is pinned to** ("older than what this computer already
  has"). The ISO build pinned 2026/09/26 while the signed approval said 09/25, so no Store could update. Keep the signed
  `approved_date` at or above the ISO's pin. Signing needs the minisign secret (`~/.minisign/zohara.key`); the old one was
  lost in 2026-10.
* **`adw::HeaderBar::set_show_title(false)` hides the centre `title_widget` too.** It hid the Store's tabs and Settings'
  search box for months. Do not call it when a title widget is set.
* **An `adw::ActionRow` outside a `ListBox` highlights on hover and does nothing when clicked.** Put it in a
  `PreferencesGroup`, or wrap it with `pages::in_list` (Settings). Rows in a plain `Box` next to expander rows were dead.
* **pacman writes its output in blocks when piped.** Run it as `stdbuf -oL pacman ...` or a progress bar stays at 0 until
  the end. Downloads sit in `/var/cache/pacman/pkg/download-XXXXXX/*.part` (several at once), not in the cache folder.
* **A plain `pacman -Sy` from a normal user always fails** ("you cannot perform this operation unless you are root"). Settings
  did exactly that for its update check. Only the Store does the checking (signed, pinned, `fakeroot` + private db).
* **GTK/libadwaita theme**: `@define-color window_fg_color` does not reach libadwaita's own widgets, which use
  `--window-fg-color` and friends. Override the variables too (`theme.rs`), or text comes out black on a dark window.
* **Do not run `pkill -f PATTERN` from a command that contains PATTERN**: it kills its own shell (exit 144). Same for a
  `sleep N; ...` chain: the harness blocks it. Use `until` loops or `gh run watch`.
* **`git pull --rebase` / `commit` fail with "Author identity unknown"** on this laptop (no global identity). Each repo now
  has a local name/email; if a rebase stops, `git commit` inside it and `GIT_EDITOR=true git rebase --continue`.
  `zohara-packages` gets automatic `apps.json` commits, so rebase before pushing.
* **`cargo test` does not rebuild the app binary.** Run `cargo build` before launching it for a screenshot.
* **Pushing a build workflow can publish.** `build-store.yml`, `build-snapshots.yml`, `build-voice.yml`,
  `build-welcome.yml` (zohara) and `zohara-apps` CI still publish to stable on a push. Use `[skip ci]` on commits that
  touch their paths, or remove the publish steps (done for `zohara-settings`).
* **The ISO's Dockerfile step that downloads `brave-origin-bin` fails with a Chaotic-AUR 404** when its mirrors lag behind
  its database. It now retries (6 tries).

## Settings and the VM (2026-10-06, second half)

* **A row outside a `ListBox` never reacts to clicks.** This silently killed Display's pickers, Sound's pickers, the Wi-Fi and
  Personalization expanders, Home's buttons. `pages::adopt_orphan_rows` (zohara-settings, run on every page in `build_page`)
  now moves orphan rows into a list. If a new control "highlights but does nothing", check this first.
* **`&` in a row title is read as markup** and the whole title vanishes ("Power & battery"): call `set_use_markup(false)`.
* **A `ComboRow`'s selected-item box reports `position() == 0`**, so looking the app up by position shows the first entry for
  whatever is selected (made the default-browser row look unchanged after a successful change). Match on the item's own label.
* **Calamares treats `$name` in a module command as its own variable** and refuses to run it ("Bad variables"): no dollar signs in
  `shellprocess_*.conf` commands.
* **`pacman -Sy` under `fakeroot` fails on real installs** ("Landlock ruleset could not be applied", "switching to sandbox user
  'alpm' failed"): pass `--disable-sandbox` for the private check.
* **`libinput-tools` is a separate Arch package**; `libinput debug-events` does not exist without it.
* **The test VM boots the ISO before its disk** (`bootindex=1`): after installing, "restart" shows the live system again. Boot
  the disk alone (`run-disk.sh`) to test the installed system.
* **`/tmp` scripts vanish** between sessions/reboots: keep the VM start script inside the VM folder.
* **A workflow that only builds must not publish**: publishing is `publish-alpha.yml` (workflow_run) so a failed build cannot
  publish; its channel is fixed to alpha.

## 2026-10-07

* **`L+` in a tmpfiles rule forces a path back at every boot and after package updates** (Arch's `21-systemd-tmpfiles.hook`). The old
  `zohara-localtime.conf` (`L+ /etc/localtime ... UTC`) reset every machine's time zone. Use a real symlink made at build time instead.
* **A running Settings keeps its old code after an update.** Closing the window is not always enough; after "Update all" make sure the old window is
  gone (`X`, check the taskbar) before relaunching, or you will test the previous build and think a fix failed.
* **A modal pop-up (Themes, Text input, Add a game...) blocks clicks to the window behind it**, including the sidebar. Close it first.
* **`vm.py type` cannot type `|` and drops characters on long lines** (a stuck key can fill the terminal). Serve a script with
  `scripts/vm/srv.py` and fetch it with `curl -so /tmp/f.sh 10.0.2.2:8000/NAME; bash /tmp/f.sh`. Key names are lowercase QMP names (`ret`, `esc`).
  The QMP socket path must be under 108 bytes: use a short dir like `/tmp/zt`, not the scratchpad.
* **The Arch archive server resets HTTP/2 streams** ("stream reset by server") during the ISO build and kills it. The profile `pacman.conf` now uses
  `XferCommand = curl --http1.1 ... --retry`. A new package that Settings depends on (`libinput-tools`) must also be in `packages.x86_64`,
  or it is fetched late and can fail the build.
* **GitHub release files are limited to 2 GB** and the ISO is 3.9 GB: the GitHub release `iso-2026.10.07` has only notes and links. Do not name a tag
  `v*` unless you want it to start an ISO build (`build-iso.yml` runs on `v*` tags).
* **The OCI CLI session expires**; renew it with the owner's browser sign-in (`oci session authenticate --profile zohara`, region 14 =
  `ap-mumbai-1`), then use `--profile zohara --auth security_token`. Pick the file to publish by its hash (CI build and local build differ).
* **A `sed`/python text replace that silently does not match leaves the old text in the file**: after editing, grep for the new text (a stale
  description string made a good build look like the old one).
* **`ComboRow`/`DropDown` search needs an expression** (`PropertyExpression` on `StringObject`'s `string`), or typing does nothing.
* **`gh run download` writes nothing until the whole artifact has arrived** (about 15 minutes for the ISO); the folder looks empty meanwhile.
* **Plasma keeps the icons it has loaded**: changing the icon theme (even with `org.kde.KIconLoader.iconChanged` for all six groups) leaves some panel icons
  (the start button) on the old set until plasmashell restarts (`systemctl --user restart plasma-plasmashell.service`; wait a few seconds first so panel changes are saved).
* **KWin's virtual keyboard D-Bus interface is `org.kde.kwin.VirtualKeyboard`** (lowercase "kwin"), service `org.kde.KWin`, path `/VirtualKeyboard`.
  The sign-in screen keyboard is separate: it needs `qt6-virtualkeyboard` and `InputMethod=qtvirtualkeyboard` in SDDM's config.
* **A theme can leave a second panel behind** after it is removed (Plasma keeps panels in `plasma-org.kde.plasma.desktop-appletsrc`); Reset in Settings > Themes removes extras.
* **Scanning `~/.local/share/icons` finds app folders too** (distrobox): only treat a folder as a theme if it lists `Directories=` (icons) or has `cursors/` (pointer).
* **`bash` scripts in the VM folder may lack the executable bit** (`run-visible.sh`): start them with `bash ./run-visible.sh`.


## 2026-10-08 traps
* `udisksctl power-off` on a USB stick turns it off in software: it does **not** come back until it is physically unplugged and replugged.
  Do not power off a stick the owner may reuse; unmount only.
* Ventoy: only `.iso` files are listed. Copy an ISO to a `.iso.part` name first, verify the hash, then rename it. Ventoy "install" erases
  the stick; "update" keeps files. The 32 MB `VTOYEFI` partition must never be deleted. exFAT cannot hold symlinks or permissions:
  back up as `tar.zst` archives.
* `pkexec bash -c ...` starts in `/`: use absolute paths. The password window appears on the owner's screen; they type it.
* Zorin/Ubuntu mirror: official Zorin ISOs are at `https://mirrors.edge.kernel.org/zorinos-isos/18/` (listed on zorin.com/os/mirrors).
* `vm.py` has no scroll: use keyboard (`down` repeatedly) to scroll a page; typed text drops characters, so clear each field (`ctrl-a`,
  `backspace`) and retype one field at a time, then screenshot. `vm.py quit` can leave QEMU running a moment; check `pgrep qemu`.
* A Flathub browser (Chrome) is `com.google.Chrome` under `/var/lib/flatpak/exports/bin`, not `google-chrome-stable`: any feature that finds
  "installed browsers" by command name misses it. A Flatpak browser can only write profiles inside `~/.var/app/<id>/`.
* After a wait loop ends, check which CI run it watched: an earlier docs build can finish first. Verify the newest package on the channel
  contains the commit before telling the owner to update.
* `paccache` exits non-zero when there is nothing to remove: never chain cleanup steps with `&&`. Measuring a folder with `du` is not "what
  can be freed"; use the dry run.


## 2026-10-09 traps (first long session on Zohara itself)
* **`pkill -f <pattern>` kills your own shell** when the pattern is also in the command you typed (it happened three times). Keep the PID (`$!`) and
  `kill` that, or wait for the process to exit.
* **Rows outside a `gtk4::ListBox` look right and ignore clicks.** `adopt_orphan_rows` fixes a page once, when it is built; rows added later (a mixer
  that redraws) must go into their own `ListBox`. Check structurally: count `ListBoxRow`s with no `ListBox` ancestor.
* **A changed Plasma config file is not enough.** Write with `kwriteconfig6 --notify`; the cursor also needs `KGlobalSettings.notifyChange(5, 0)`;
  `plasma-apply-cursortheme --size N` does nothing when the theme is unchanged. KConfig stores a date as `2027,10,9,3,8,49.962` (local time), not ISO:
  Plasma silently ignores an ISO `Until`. Verify against the real thing (`busctl ... Inhibited`, `qdbus6 org.kde.KWin /KWin supportInformation`).
* **`lspci` takes ~2 s on this hybrid laptop** (it wakes the NVIDIA chip). Never call it on the UI thread; vendors are in `/sys/class/drm/card*/device/vendor`.
* **PipeWire filter chain**: `pactl load-module libpipewire-module-filter-chain` fails; run `pipewire -c /absolute/conf` (relative paths fail) with
  `protocol-native`, `client-node` and `adapter` loaded. Control values change live with `pw-cli set-param <id> Props '{ params = [ "name" 1.0 ] }'` (decimal
  point required). `pw-dump` finds the node id.
* **Spotify opens a new sound stream for every track**: any code that remembers a stream index (a mixer picker) is stale within minutes. Resolve by app
  name at the moment of the click. The sound server remembers an app's device after `pactl move-sink-input`.
* **Inside a Flatpak sandbox `/sys/class/net` still lists the host's interfaces** even with the network off; look at `/proc/net/dev`.
* **`flatpak override --unset-env` blanks a value, it does not remove it**: take your own settings out of `~/.local/share/flatpak/overrides/<id>` by hand.
  `flatpak info --show-permissions` is the app's own list; the person's changes are only in the override file.
* **Chrome's process is called `chrome`**, not `google-chrome-stable`: detect an app that is "running" by open files inside its folders as well
  (`/proc/*/fd`), never by name alone. Same for VLC (its program is not in the `vlc` package).
* **A package's `/usr/share/<dir>/` list includes folders of other things it uses** (`kglobalaccel`, `gnome-control-center`): only accept names that start
  with the app's own program/package name. `git`, `ssh`, `fontconfig`, `pipewire`... are never app data.
* **Tests that set `XDG_*`/`HOME` race with each other** (cargo runs tests in parallel threads). Pass folders as parameters (`native_folders_in`,
  `move_to_trash_in`, `install_from(.., state_path, ..)`).
* **`gio::Icon` is not `Send`**: copy plain data into a background thread, never the whole struct that holds an icon.
* **Single-instance apps in a demo/test loop**: a new run hands off to the previous instance if it is still shutting down and exits at once with no output.
  Wait until the old process is gone.
* **`WAV` reading in tests**: cut at a multiple of the frame size (4 bytes for 16-bit stereo) or the level is 10 dB off.
* **Zohara Update's `zohara-equalizer.service` calls the installed `zohara-settings --eq-activate`**: the flag has to exist in the binary of the same package
  (an older binary would open a Settings window). They ship together.
* **KWin has no screencopy protocol: `grim` fails.** Take screenshots from inside a GTK app (`WidgetPaintable` -> `Snapshot` -> `render_texture` ->
  `save_to_png`; a popover is a separate surface and is not in it). `kioclient` here is `kioclient`, not `kioclient6`.
* **A `[skip ci]` push to `zohara` also skips the Store build**: start it with `gh workflow run build-store.yml --repo Zohaib8090/zohara --ref master`.
* **Plasma shows "Launch using Dedicated Graphics Card" only if it saw `switcheroo-control` at start**, and on this desktop it did not appear even
  after a restart: Settings > Apps has its own choice. `HasDualGpu` on `net.hadess.SwitcherooControl` (system bus) says whether it could.

## 2026-10-10: KWin QML effects keep running OLD code until you log out and in
`unloadEffect`/`loadEffect`/`kpackagetool6 --upgrade` of a QML (declarative) KWin effect do not clear KWin's QML cache, so every
reload "succeeds" and the old file keeps running (new shortcuts missing, new handlers silent, `console.log` invisible). Cost an hour
of wrong debugging on the cube. Install under a fresh effect id each time (`zohara-cube/dev-install.sh`) or log out and in.
Also: a QML `SwipeGestureHandler` is told `cancelled` for every swipe it did not get (an up swipe cancels the left/right handlers),
so only end a gesture in a handler that started it; and `DBusCall`'s interface property is `dbusInterface`.

## 2026-10-10 traps (the cube, desktops, sound)
* **KWin QML effects keep OLD code until you log out and in** (see the entry above). `zohara-cube/dev-install.sh` installs under a fresh id each time. A
  user-dir copy of an effect with the same id as the packaged one **overrides it**: remove dev copies.
* **A QML function named `escape` (or any global JS name) stops the whole effect loading**, silently. `loadEffect` just returns false.
* **In a Repeater delegate that is an `Item`, the name `layer` is the item's own `layer` property**, not your `id: layer`. Use another id.
* **`required property QtObject model` in a delegate makes Repeater drop every delegate** (no error). Use the `model.window` context property KWin's own
  QML uses.
* **Qt logs go to the journal unless `QT_FORCE_STDERR_LOGGING=1`.** That is why QML errors never showed. Test QML outside KWin with `qml6` /
  `qmltestrunner` and stand-in types (`zohara-cube/tests/`); `console.log` inside KWin is never visible, `KWinComponents.DBusCall` with
  `dbusInterface` (not `interface`) works as a debug channel (call `org.freedesktop.DBus.NameHasOwner`, watch with `dbus-monitor`).
* **The scratch folder under `/tmp` is cleared between turns.** Keep test harnesses in the repo.
* **`SwipeGestureHandler`**: KWin also tells every handler that did not get the swipe it was `cancelled` (an up swipe cancels the left/right ones);
  only end a gesture in a handler that started it.
* **Plasma writes its config files several seconds late** (`plasmashellrc`, the appletsrc). Read state from the running shell (a scripting query via
  `gdbus call ... evaluateScript`), never from the file right after a change.
* **`qdbus6 .../Effects activeEffects` tells when an effect is on screen**; poll it to see show/hide timing.
* **Plasma 6.7 system tray lists** (`hiddenItems`, `extraItems`) are in the tray applet's own `[General]` group; `SystrayContainmentId` is empty. A
  script that reports success without checking it changed anything hid the bug for weeks.
* **`pam_faillock` plus Plasma's lock screen**: automatic failed conversations at wake count as failures and lock the account. The lock screen's own
  `/etc/pam.d/kde` must not use faillock.
* **Moving a window's desktops from a test can hit plasmashell** (it was the "active window"). Only ever move windows you chose and are normal app
  windows (`normalWindow`, not `dock`/`desktopWindow`).
* **Never `pkill -x`/`pgrep -x name` to clean up a test**: it kills the owner's own windows of that app. Keep the PID (`cmd & P=$!`).
* **Docker Hub rate limit** fails CI at "Initialize containers"; use `mirror.gcr.io/library/archlinux:latest`. A re-run uses the workflow file of the
  original run, so push the workflow change and let a new run start.
* Terminals inside the Claude app have `no_new_privs`: `sudo` fails there. The owner must use Konsole.

**Every dependency of Zohara Settings (and the Store) must also be listed in `zohara-profile/packages.x86_64`.** A package that is not in the list is
pulled late from live mirrors while the image is built, and the live mirrors no longer have the version of the pinned Arch day: 404 and the whole
25 to 60 minute build fails ("qt6-quick3d ... returned error: 404", then "keyring is not writable"). It happened for `libinput-tools` and again
on 2026-10-10 for `qt6-quick3d`, `qt6-multimedia`, `qt6-multimedia-ffmpeg` (added to the PKGBUILD for the cube and the live wallpaper).
After changing `depends` in a PKGBUILD, check each name against `packages.x86_64`.

## 2026-10-11 and 12 traps (release of 1.1)

**`gh run download` of the 4 GB ISO artifact can die with "connection timed out" and leaves nothing.** Download the zip with a resumable `curl -C -` loop instead.
`gh api` follows redirects itself, so it hides the artifact's `Location`; ask the API with `curl -sI -H "Authorization: Bearer $(gh auth token)" https://api.github.com/repos/Zohaib8090/zohara/actions/artifacts/<id>/zip`.
The signed link is short-lived: ask for a fresh one every round. Expected size = the artifact's `size_in_bytes`.

**A plain `curl URL | sha256sum` of the 4 GB ISO from the Oracle bucket can end early with `OpenSSL SSL_read: unexpected eof` and print a wrong hash.** The upload was fine
(compare Oracle's `opc-multipart-md5` with the one computed from the file: md5 of each 128 MiB part, md5 of those digests joined, base64, `-<number of parts>`).
Verify the public link with `curl -C - --retry 30 --retry-all-errors` into a file, then hash the file.

**Oracle CLI on a new machine:** not installed by pacman. `python3 -m venv ~/.local/share/oci-cli-venv && ~/.local/share/oci-cli-venv/bin/pip install oci-cli` (works on Python 3.14 too), link `oci` into `~/.local/bin`.
An old `~/.oci/config` may point at another machine's home folder (`/home/zohaib/...`); `oci session authenticate` rewrites it. The owner types the password in the browser. The token lasts about an hour: download and check
the ISO first, log in last. `oci session validate --profile zohara --local` shows the expiry. Use `--no-overwrite` for a new ISO and `--force` only for `SHA256SUMS`.

**The ISO ships Settings built from `zohara-settings` `main`, not the stable package** (`Dockerfile` section 8), stamped with the build time. Its version is newer than stable's, so the Update page of a fresh ISO says "up to date"
even when stable has newer apps. See `docs/HANDOFF-2026-10-12.md` for the plan.

**Live mode has very little writable space** (archiso's RAM overlay; no `cow_spacesize` is set in the boot entries; the default is probably 256 MB, not measured). On a 3 GB virtual machine updates will fail or vanish.
Do not raise it blindly: a small RAM machine would run out of memory.

**Plasma launcher from the command line:** `qdbus6 org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.activateLauncherMenu` does nothing here. Use
`gdbus call --session --dest org.kde.kglobalaccel --object-path /component/plasmashell --method org.kde.kglobalaccel.Component.invokeShortcut "activate application launcher"` (calling it again closes the menu).

**Taking pictures of the owner's desktop captures whatever is on it.** `spectacle -b -n -f` shows every window of the current desktop (this chat, Chrome tabs and bookmarks, the Oracle login link). Look at each file, delete the private ones at once,
and never take one while the owner is typing. The taskbar lists tasks from every desktop; `showOnlyCurrentDesktop` (icontasks, `[General]`) through `evaluateScript` shows only the current desktop, then set it back to `false`.
The Settings and Store windows can be captured alone with `spectacle -a` after starting them yourself (`zohara-settings --page "<label>"`; wait about 5 s; the Store needs about 10 s); kill only the PID you started.

**`ydotoold` does not survive a login.** Start your own (`ydotoold --socket-path=<file>` and `YDOTOOL_SOCKET=<file>`) when you need a synthetic mouse wheel, and kill that PID afterwards.

**Meta AI cannot make a video from uploaded screenshots yet** ("the video tool isn't available"). A text prompt works but invents the desktop. Real-screenshot reels are built locally with ffmpeg (`zohara-instagram/make_video*.py`).

**`cargo test live_ -- --ignored drives` runs EVERY ignored live test, not only the drive ones** (two filters are OR-ed). On 2026-10-12 that ran the balance, cube, taskbar, effects, desktops, equalizer, wallpaper,
looks, tray, accessibility, notification and shortcut live tests against the owner's real session; four failed halfway. Everything was checked afterwards and was back as it was, but it was luck.
Always pass one full module path: `cargo test backend::drives::live:: -- --ignored --test-threads=1`.

**UDisks2 (drives):** formatting, labels, check and mount work for the logged-in user on removable drives without a password, but `Block.OpenDevice` for writing needs the administrator
(`open-device` = `auth_admin_keep`): pass `auth.no_user_interaction` in tests or a password window opens. An exFAT label is at most 11 characters. `udisksctl loop-delete` may need the administrator for a loop
device that was partitioned or mounted. A second copy of Settings started from a terminal hands its request to the running one and exits (single instance): to run a test build next to the installed one, start it with
`dbus-run-session -- target/debug/zohara-settings`.

**Never send fake keys or mouse events to "the active window" without checking whose window it is, right before each step.** On 2026-10-12 the owner switched windows while a test ran and two Tab presses reached the Claude app.
Check `workspace.activeWindow` with a KWin script (`print` shows in `journalctl --user`) before every input, or better, test where the owner is not working.

**Driving a GUI with ydotool (2026-10-12):** (1) the socket path must be short (a Unix socket path over about 107 characters fails silently: `/tmp/zyd.sock`, not a path in the scratchpad), (2) relative moves are pointer-accelerated, so one big move overshoots:
move in small steps and read the real cursor back with a KWin script (`workspace.cursorPos`, `print` shows in `journalctl --user`), (3) absolute moves (`-a`) did not work here, (4) negative numbers need `ydotool mousemove -- -5 -5`,
(5) the keyboard only reaches a text field after you click into it, (6) a PolicyKit password window (`org.kde.polkit-kde-authentication-agent-1`) or Plasma's "Disks & Devices" popup (plasmashell) can take focus: check the active window before every key or click and cancel the prompt with Escape only
when its text names your own fake drive. Never type into a window you did not check. A helper that does all this: the checks in `ui.py` of the 2026-10-12 session (active window must be `os.zohara.Settings`).
A test copy of Settings keeps running if you only kill `dbus-run-session`: kill the `target/debug/zohara-settings` PID too. GTK dialogs: `PreferencesGroup` titles are markup (`&amp;`).

## Zohara Link (2026-10-12; the full list is in `zohara-link/GOTCHA.md`)

**Compile Settings in a cloud container:** the container has libadwaita 1.5, Settings asks for 1.6. In a scratch copy (never the repo) set `features = ["v1_5"]` in `Cargo.toml`; if a file uses a 1.6-only call (`accent_color_rgba` in `equalizer.rs`)
stub that one line in the copy. Then `cargo test` and a screenshot under Xvfb work (`apt-get install libgtk-4-dev libadwaita-1-dev xvfb imagemagick dbus-x11`, then `dbus-run-session -- target/debug/zohara-settings --page "<label>"` and `import -window root`).

**The Android app cannot be compiled in a cloud session.** GitHub Actions is the compiler: push, wait, read the log with a small `tail_lines` (error lines start with `e: file:///`; the stack traces are hundreds of lines).

**An Android update installs over the old app only if both are signed with the same key** and the new `versionCode` is higher. CI debug builds use a throwaway key, so each one conflicts with the last (uninstall first). The permanent key is in GitHub
secrets (owner pastes them); never commit it, never print it, keep two copies. See `zohara-link/docs/ANDROID.md`.

**A hardening rule can break the honest case.** The "file bigger than declared" check deleted every file whose size the phone did not report (declared 0). Per-connection state (half-finished transfers) must be removed when the connection ends or it
fills a table and blocks everyone. Test the awkward honest input and the dropped connection, not only the attacker (`zohara-link/linux-daemon/tests/e2e_files.py`).

**`playerctl` is not on every system; `ydotool` clicks are `0xC0`/`0xC1`; a tool per mouse move lags.** MPRIS over `busctl` is the fallback for media; mouse moves are queued and merged. mDNS announcements must list only real IPv4 networks (Docker/VM
interfaces and IPv6 link-local addresses made phones pick unreachable ones). `makepkg` in CI needs `--nodeps` when the package lists runtime dependencies the build container does not have.

**Phone notifications that repeat** (a health app's step counter) are ongoing notifications re-posted every few seconds: skip ongoing/progress/media, skip identical re-posts, give the person a per-app switch.

* **Never click a button by coordinates from an old screenshot (2026-10-12).** While testing the Store's Library tab, the
  window had gone back to the Home page between the screenshot and the click, and the click landed on Discord's **Get**
  button: the test copy started a real `pkexec pacman -S discord` (it only waited for a password; killed, nothing installed).
  Take a fresh screenshot, **look at it**, and only then click, in separate steps; for anything that installs or removes,
  prefer driving the code path from a test (`run_job` on a throwaway target) over a click. A test copy of the Store reads and
  changes the real system (pacman, Flatpak), unlike Settings with an isolated data folder: after a Store session check
  `ps -eo pid,args | grep -E 'pkexec|pacman -S'`.

* **Never start two publishes to the same channel at the same time (2026-10-13).** `publish.yml` downloads the channel's package
  database, adds its package and uploads it again. Two runs started together (Settings and Store to stable) both began from
  the old database and the later upload overwrote the other's entry: the new Settings file was on the release but the
  database still listed the old one, so no machine would have seen it. Publish one package, wait for it to finish, then the
  next (or re-run the one that was lost). Always check the result: download `zohara-<channel>.db`, `bsdtar -tf` it and look for
  both versions.

* **Testing a Settings or Store window safely (2026-10-13).** Run the test copy with `XDG_DATA_HOME` and `XDG_CONFIG_HOME` in a
  temp folder and its own `dbus-launch` bus: Settings' own files, the graphics choice, the web apps, **and Flatpak's user
  folder** (`flatpak override --user`, `flatpak --user`) all follow `XDG_DATA_HOME`, so nothing real changes (a system-wide
  Flatpak like Steam can still be read). The Store is different: it talks to the real pacman and Flatpak.
* **Cleaning up test processes:** a test copy leaves `xdg-desktop-portal-kde` and `ksecretd` on its private bus, carrying the test
  environment. Find them by `XDG_DATA_HOME=<temp>` in `/proc/<pid>/environ` with a script that skips its own shell (a plain
  `pgrep -f`/`pkill -f` on the temp path kills the shell that runs it, exit 144). A command that starts a GUI app with `gio open`
  keeps the tool's output open: redirect its output to a file and run it in the background.
* **A pid namespace dies with its first process.** A sandbox started with `bwrap --unshare-pid` ends when the first process in it
  exits, even if the app started a background process of its own (Kate does). See `FEATURES-2026-10-13.md`.

## Store: the search box and the AUR (2026-10-13)
- The Store's search entry is hidden until the magnifier icon is clicked; typing into the window before that does nothing.
- The AUR RPC matches the whole typed text as one substring: "photo craft" finds nothing for `photocraft`. Search the words joined as well (`aur::search_terms`).
- A `.flatpak` bundle starts with `flatpak\0` and keeps its ref as plain text near the start. Test installs with `XDG_DATA_HOME=<throwaway>` so the real Flatpak user installation is untouched.

## Never `swapoff -a` in a privileged container (2026-10-13)
Swap belongs to the host kernel. A test harness in `docker run --privileged` that ran `swapoff -a` switched off the owner's real swap partition. Turn off only the file you made. It was put back with `swapon /dev/nvme0n1p3` (also from a privileged container, since sudo needs a password); until the next restart `/proc/swaps` shows the device as `/nvme0n1p3`.
Also: loop devices need `mknod /dev/loop-control c 10 237` and `mknod /dev/loopN b 7 N` inside the container; a swap file on Btrfs inside `@` blocks snapshots of `@` ("Text file busy").

## Windows games (2026-10-14)
* **Lutris pulls in the `lsb-release` package, which owns `/etc/lsb-release`; Zohara ships that file itself (branding), so pacman stops
  with "exists in filesystem".** The Settings setup script moves Zohara's file aside, installs with `--overwrite /etc/lsb-release` and puts
  it back. Any other ISO-shipped file that a dependency also owns fails the same way.
* **Proton-GE archive top folder is `GE-ProtonN-N-x86_64`**, not the tag; its `compatibilitytool.vdf` internal name is the same.
  Unpack to a `.part` folder and rename. A copy in the Flatpak Steam folder does not mean the native Steam has it (check every folder).
* **Never wake the NVIDIA chip to read it.** `lspci`, `nvidia-smi` and most `/sys` files wake a sleeping hybrid-laptop dGPU (battery,
  multi-second freeze). Read `power/runtime_status` first (`backend/gpu_live.rs`).
* **Processes inherit their parent's open GPU files** (Electron helpers, `node`): drop a process whose parent is also in the list.
* `winetricks` shows "You are using a 64-bit WINEPREFIX" on `~/.wine`: harmless.
* The double-click handler's `Exec=` is the binary that was running when the switch was turned on; a test build in `/tmp` goes
  stale. Check `~/.local/share/applications/zohara-windows.desktop` before believing a double-click test.
* A game launched by Proton runs for minutes after the launcher returns; check the **game's** environment in `/proc/<pid>/environ` and
  `/proc/<pid>/maps` (GE-Proton, dxvk, libMangoHud, libgamemode) to prove what applied, not just the launch line in the log.

## Publishing many packages at once (2027-01-01)

* Several `publish.yml` runs at the same time can overwrite each other's package list: the run says success, but the package is missing from
  the channel. After a multi-package release, list the database (`tar tf zohara-alpha.db`) and publish any missing run again.
* `zohara-terminal` has no `PACKAGES_DISPATCH_TOKEN`, so its "Publish to alpha" run warns and publishes nothing. Send it by hand:
  `gh workflow run publish.yml --repo Zohaib8090/zohara-packages -f source_repo=Zohaib8090/zohara-terminal -f run_id=<run> -f channel=alpha`.

* **Publishes to one channel are queued** (`concurrency` with `queue: max` in `zohara-packages`). Before that, a run that had
  already checked its package could be overwritten by a slower one. Terminal is now polled by `poll-terminal.yml`, so it
  needs no token. **Never use a pacman epoch** (`1:`) here: GitHub renames release files with `:` in the name.
* **Zohara Agent's CI tests do not compile the desktop window** (`cargo test -p zo-core -p zo-cli`); only the release build
  does. A red build publishes nothing and nobody is told: it stayed broken from 2026-12-20 to 2027-01-02.
