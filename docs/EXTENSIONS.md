# Extensions in the Store

Zohara Extensions live in the repository `zohara-extensions`; its `docs/ARCHITECTURE.md` has the whole picture. For the Store:

- The **Extensions** button is in the top bar after Games. Home, Apps, Games and Extensions are shelves to browse; Library and Updates, about what is already on the
  computer, stay last.
- It is there while `~/.config/zohara/extensions.json` says `"enabled": true` (Settings > Apps > Extensions), and comes and goes while the Store is open.
- It shows the packages `zohara-extension-…` of Zohara's own source, and installed ones that are no longer offered, so that they can be removed.
- Search never shows them, nor the package `zohara-extensions`, which the switch in Settings installs.
- `zohara-store --page extensions` opens the page, if the switch is on, and otherwise the Store says where the switch is.
- Keyboard themes (`zohara-extension-keyboard-…`) are together below the rest.
- The pictures are in `zohara-store-rs/data/extensions`, one for each package; an extension without one gets `zohara-store-extension.svg`.
- **Get** first shows what the extension asks for, before the password. The list comes from the package's `provides`, which the build of `zohara-extensions` makes from
  `extension.json`, so nothing is downloaded for it. Cancel installs nothing. An extension that asks for nothing (a keyboard theme) is not asked about. One whose package
  does not say, or that asks for something this computer has no words for yet, is not installed.
- What was agreed to goes into `extensions.json` (`allow`, and `asked` for everything that was in the window), so Settings does not ask it again.
- Installing turns nothing on. Afterwards a window says so and opens Settings at that extension; the card says it too.
- It comes from `zohara-stable`, `zohara-beta` or `zohara-alpha`, and is installed by that name (`zohara-alpha/zohara-extension-…`).

Code: `zohara-store-rs/src/extensions.rs`, and the part "Extensions" of `ui.rs`.
