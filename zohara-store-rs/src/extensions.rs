//! Zohara Extensions in the Store (repository zohara-extensions). They are packages called `zohara-extension-…` in Zohara's own software source, and
//! this is the only place to add one. The main switch is in Settings > Apps > Extensions: while it is off the Store has no Extensions button and
//! search does not show them.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::app_info::{AppCategory, AppInfo, AppSource};

const PREFIX: &str = "zohara-extension-";

pub fn is_extension(package: &str) -> bool {
    package.starts_with(PREFIX)
}

/// The file Settings keeps the switch in.
pub fn file() -> Option<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let config = folder("XDG_CONFIG_HOME").or_else(|| Some(folder("HOME")?.join(".config")))?;
    Some(config.join("zohara/extensions.json"))
}

/// Whether the main switch is on. A file that is missing, damaged or of a newer kind counts as off, as for the extensions themselves.
fn is_on(text: &str) -> bool {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v["format"] == 1 && v["enabled"] == true
}

pub fn enabled() -> bool {
    file().and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|text| is_on(&text))
}

/// What the description of a package that holds a look for the on-screen keyboard begins with (packaging/PKGBUILD of zohara-extensions).
const THEME: &str = "Keyboard theme: ";

/// Looks for the on-screen keyboard have a part of the page to themselves: there are many, and one is in use at a time.
pub fn is_keyboard_theme(package: &str) -> bool {
    package.starts_with("zohara-extension-keyboard-")
}

/// `zohara-extension-touch-controls` -> `Touch controls`, `zohara-extension-keyboard-truck-art` -> `Truck art`
fn name(package: &str) -> String {
    let own = package.strip_prefix(PREFIX).unwrap_or(package);
    let words = own.strip_prefix("keyboard-").unwrap_or(own).replace('-', " ");
    let mut letters = words.chars();
    letters.next().map(|first| first.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default()
}

/// The extensions in `pacman -Ss` and `pacman -Qs` output. One from a source that is not Zohara's does not count, whatever it is called.
fn from_lists(offered: &str, installed: &str) -> Vec<AppInfo> {
    let ours = crate::backend::parse_pacman_ss(offered).into_iter().filter(|(source, ..)| source.starts_with("zohara"));
    let here = crate::backend::parse_pacman_ss(installed);
    let mut all: Vec<AppInfo> = Vec::new();
    for (_, package, description) in ours.chain(here) {
        if !is_extension(&package) || all.iter().any(|a| a.package_name == package) {
            continue;
        }
        all.push(AppInfo {
            id: package.clone(),
            name: name(&package),
            publisher: "Zohara".into(),
            description: description.strip_prefix(THEME).unwrap_or(&description).into(),
            // data/extensions has a picture for the ones known today; ui.rs has another for the rest
            icon_name: package.replacen("zohara-", "zohara-store-", 1),
            source: AppSource::Pacman,
            package_name: package,
            category: AppCategory::Utilities,
            rating: 0.0,
        });
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// Every extension there is for this computer, from the package lists already on it. Call it off the UI thread.
pub fn all() -> Vec<AppInfo> {
    let ask = |what: &str| {
        let out = Command::new("pacman").args([what, "^zohara-extension-"]).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()).output();
        out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
    };
    from_lists(&ask("-Ss"), &ask("-Qs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_unless_the_file_says_on() {
        // what Settings writes
        assert!(is_on(r#"{"enabled":true,"extensions":{"os.zohara.touch-controls":{"allow":["keys"],"on":true}},"format":1}"#));
        for off in ["", "{", "[]", "{}", r#"{"format":1}"#, r#"{"format":1,"enabled":false}"#, r#"{"format":2,"enabled":true}"#, r#"{"format":1,"enabled":"true"}"#] {
            assert!(!is_on(off), "{off}");
        }
    }

    #[test]
    fn only_zoharas_own_source_and_what_is_installed() {
        let offered = "zohara-alpha/zohara-extension-touch-controls 0.1.0-1 [installed]\n    Buttons on the touch screen\nchaotic-aur/zohara-extension-evil 1-1\n    Trust me\nzohara-alpha/zohara-extensions 0.1.0-1\n    The program\n";
        let installed = "local/zohara-extension-gone 1-1\n    No longer offered\nlocal/zohara-extension-touch-controls 0.1.0-1\n    Buttons on the touch screen\n";
        let all = from_lists(offered, installed);
        let names: Vec<&str> = all.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Gone", "Touch controls"]);
        assert_eq!(all[1].description, "Buttons on the touch screen");
        assert!(from_lists("", "").is_empty());
    }

    #[test]
    fn keyboard_themes() {
        let offered = "zohara-alpha/zohara-extension-keyboard-truck-art 0.3.0-1\n    Keyboard theme: Painted panels\nzohara-alpha/zohara-extension-key-sounds 0.3.0-1\n    A click for each key\n";
        let all = from_lists(offered, "");
        let (sounds, theme) = (&all[0], &all[1]);
        assert_eq!((theme.name.as_str(), theme.description.as_str()), ("Truck art", "Painted panels"));
        assert!(is_keyboard_theme(&theme.package_name) && !is_keyboard_theme(&sounds.package_name));
        assert_eq!(theme.icon_name, "zohara-store-extension-keyboard-truck-art");
        assert!(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("data/extensions/{}.svg", theme.icon_name)).is_file());
    }
}
