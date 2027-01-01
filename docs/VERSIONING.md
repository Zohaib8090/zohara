# Zohara version numbers

A package is `1.2.0-202701010600`: the Zohara release, then the date and time of the build in UTC.
Decided by the owner on 2027-01-01.

* **`1.2.0` means "for the 1.2.0 stable release".** Alpha and beta builds keep the same number; only the time changes.
* **Stable gets the exact build that was tested**, not a rebuild.
* **Change `VERSION` only after that release has gone to stable**: then `1.2.1`. `1.3.0` or `2.0.0` only when the owner calls it a big release.
* The number is in the `VERSION` file of each project, and it must be raised in all of them together.
* The time goes in `pkgrel`. A PKGBUILD must not have a `pkgver()` function: makepkg then sets `pkgrel` back to 1.

| Package | `VERSION` file |
|---|---|
| zohara-compositor | `zohara-desktop/VERSION` |
| zohara-settings | `zohara-settings/VERSION` |
| zohara-store, zohara-welcome, zohara-snapshots | `zohara/<folder>/VERSION` |
| zohara-linkd | `zohara-link/linux-daemon/VERSION` |
| zohara-update, zohara-usermgr | `zohara-apps/VERSION` |
| zohara-agent | `zohara-agent/VERSION` |
| zohara-terminal | `zohara-terminal/VERSION` |
| zohara-extensions and its add-ons | `zohara-extensions/VERSION` |

**Not on this scheme:** `zohara-keyring` and the themes are numbered by date, and `zohara-voice` is 1.9.4. All are already higher than
1.2.0, so moving them would need a pacman `epoch`. `zohara-voice-model` is a data file that hardly ever changes.

The version inside `Cargo.toml` is not the package's version. Some "About" and bug report texts still show it.
