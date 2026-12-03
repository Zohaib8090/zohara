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
