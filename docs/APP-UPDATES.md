# Who updates which app (owner's rule, 2026-12-03)

Replaces the rule of 2026-10-06 ("the Store updates only Flathub"). The Store handles everything about applications; Settings handles the system.

| Package | Updated in |
|---|---|
| Zohara's own (`zohara-*`) | Settings |
| Shipped with Zohara (in `zohara-profile/packages.x86_64`), never removed | Settings |
| Shipped, removed once, installed again | Store, if it comes from Chaotic-AUR |
| Installed by the person from Chaotic-AUR | Store (Settings does not list it and leaves it alone) |
| Installed by the person from `core` / `extra` / `multilib` | with the system, in Settings: they are built for the approved day. Counted ("3 installed apps are updated too"), not listed |
| A Store app without which the system update cannot be installed | Settings takes it along and names it |
| Flathub, AUR, AppImage | Store |

* "Removed once" is read from `/var/log/pacman.log` (`[ALPM] removed name`). "Installed by the person" is `pacman -Qe`.
* The shipped list is a copy in both programs (`data/shipped-packages.txt`). After changing `packages.x86_64`, regenerate both and run `scripts/check-shipped-packages.sh` (the Store's tests also compare).
* The Store updates a Chaotic-AUR app only when the system needs no upgrade for it; otherwise it says to update the system first.
* Limit: pacman cannot see a library an app needs without naming a version. Such an app could update, or be left behind, and not open.

Code: `zohara-settings/src/sysupdate/ownership.rs`, `zohara-store-rs/src/pacman_updates.rs`.

## Installing Zohara's own apps (2026-12-26)

The Store's Home has a section **Zohara apps** with a short text and a **Get** button for each of the owner's apps that a
person can add: Calendar, Link, Agent and Terminal. Who updates them does not change: installed from the Store, they are
still updated in Settings.

* Shown only where the computer's update channel has the package, or where it is installed. On 2026-12-26 that is Link on
  stable, and Link, Agent and Terminal on alpha.
* Calendar is always shown. Until the channel has `zohara-calendar`, its button is off and the card says "Not available yet".
* What every Zohara computer has (Settings, Store, Welcome, snapshots, voice typing) and parts of the desktop are not listed.
* Only `zohara-*` repositories count; package names are fixed in the code.
* The apps are ordinary apps in the Library too, so they can be removed there.
* An older `zohara-ai` stops the Store from installing Zohara Agent (the two conflict); Settings > Zohara Agent replaces it.

* Calendar and Terminal show their icon before they are installed, from copies in `zohara-store-rs/data/`. Copy the Terminal's
  again when `data/icons/scalable/apps/zohara-terminal.svg` in its repository changes.

Code: `zohara-store-rs/src/own_apps.rs` (the list and the rules, 7 tests), `own_apps_section` in `ui.rs`. To add an app, add it
to `APPS`. `scripts/store-own-apps-test.sh` opens the section with a real channel and installs the Terminal with its button.
