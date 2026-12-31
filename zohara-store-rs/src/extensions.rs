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

/// Zohara's own software sources, one for each update channel. A source with any other name is somebody else's, also when it begins the same.
const SOURCES: [&str; 3] = ["zohara-stable", "zohara-beta", "zohara-alpha"];

pub fn is_ours(source: &str) -> bool {
    SOURCES.contains(&source)
}

/// The extensions in `pacman -Ss` and `pacman -Qs` output. One from a source that is not Zohara's does not count, whatever it is called.
fn from_lists(offered: &str, installed: &str) -> Vec<AppInfo> {
    let ours = crate::backend::parse_pacman_ss(offered).into_iter().filter(|(source, ..)| is_ours(source));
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

fn pacman(args: &[&str]) -> String {
    let out = Command::new("pacman").args(args).env("LC_ALL", "C").stdin(Stdio::null()).stderr(Stdio::null()).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

/// Every extension there is for this computer, from the package lists already on it. Call it off the UI thread.
pub fn all() -> Vec<AppInfo> {
    let all = from_lists(&pacman(&["-Ss", "^zohara-extension-"]), &pacman(&["-Qs", "^zohara-extension-"]));
    let mut args = vec!["-Si"];
    args.extend(all.iter().map(|a| a.package_name.as_str()));
    if args.len() > 1 {
        *SEEN.lock().unwrap_or_else(|p| p.into_inner()) = offers(&pacman(&args));
    }
    all
}

// ── What it asks for ──────────────────────────────────────────────────────────
//
// extension.json, inside the package, is where an extension declares its permissions. The build copies them onto the package as `provides`
// (`zohara-needs-keys=1`), so they are in the package list here, beside the version that would be installed: nothing is downloaded to know them.

/// What an extension declares.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Declared {
    /// The permissions it cannot do without, and the ones it can.
    pub needs: Vec<String>,
    pub optional: Vec<String>,
    /// The servers it speaks with.
    pub hosts: Vec<String>,
}

/// One extension as a source offers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub package: String,
    pub source: String,
    /// `None`: the package does not say. That is not the same as asking for nothing.
    pub declared: Option<Declared>,
}

/// What `all` found last, for the details of an extension.
static SEEN: std::sync::Mutex<Vec<Offer>> = std::sync::Mutex::new(Vec::new());

fn declared(provides: &str) -> Option<Declared> {
    let mut found = Declared::default();
    let mut says = false;
    for (what, version) in provides.split_whitespace().filter_map(|p| p.split_once('=')) {
        if what == "zohara-permissions" {
            says = version == "1";
        } else if let Some(api) = what.strip_prefix("zohara-needs-") {
            found.needs.push(api.into());
        } else if let Some(api) = what.strip_prefix("zohara-can-use-") {
            found.optional.push(api.into());
        } else if let Some(host) = what.strip_prefix("zohara-host-") {
            found.hosts.push(host.into());
        }
    }
    says.then_some(found)
}

/// The extensions in `pacman -Si` output, from Zohara's own sources only, each from the first one that has it.
fn offers(si: &str) -> Vec<Offer> {
    let mut all: Vec<Offer> = Vec::new();
    for package in si.split("\n\n") {
        let field = |name: &str| {
            package.lines().find_map(|l| l.split_once(':').filter(|(k, _)| k.trim() == name).map(|(_, v)| v.trim())).unwrap_or_default()
        };
        let (source, name) = (field("Repository"), field("Name"));
        if is_ours(source) && is_extension(name) && !all.iter().any(|o| o.package == name) {
            all.push(Offer { package: name.into(), source: source.into(), declared: declared(field("Provides")) });
        }
    }
    all
}

/// What would be installed now. Call it off the UI thread.
pub fn offer(package: &str) -> Option<Offer> {
    if !crate::updates::safe_name(package) {
        return None;
    }
    offers(&pacman(&["-Si", "--", package])).into_iter().find(|o| o.package == package)
}

/// What it asks for, as far as the page already knows.
pub fn seen(package: &str) -> Option<Declared> {
    SEEN.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|o| o.package == package)?.declared.clone()
}

/// A permission in the words of the system's own list, which the package `zohara-extensions` brings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission {
    pub id: String,
    pub title: String,
    pub explain: String,
}

fn words(list: &str, ids: &[String]) -> Result<Vec<Permission>, String> {
    let list: serde_json::Value = serde_json::from_str(list).unwrap_or_default();
    ids.iter()
        .map(|id| {
            let p = &list["apis"][id.as_str()]["permission"];
            let text = |key: &str| p[key].as_str().filter(|t| !t.is_empty()).map(str::to_string);
            let known = text("title").zip(text("explain"));
            known.map(|(title, explain)| Permission { id: id.clone(), title, explain }).ok_or_else(|| id.clone())
        })
        .collect()
}

/// The permissions `ids` in words, or the first one that this computer does not know yet.
pub fn describe(ids: &[String]) -> Result<Vec<Permission>, String> {
    // the administrator's own takes the place of the system's, as in Settings and in the program itself
    let list = ["/etc/zohara/extensions-api.json", "/usr/share/zohara/extensions-api.json"].iter().find_map(|f| std::fs::read_to_string(f).ok());
    words(&list.unwrap_or_default(), ids)
}

// ── What the person chose ─────────────────────────────────────────────────────
//
// The same file as Settings writes. The Store puts there what was agreed to when installing, so that Settings does not ask it again. It never
// turns an extension on.

/// `zohara-extension-touch-controls` -> `os.zohara.touch-controls`, the name of its folder and of its place in the file.
pub fn id(package: &str) -> String {
    format!("os.zohara.{}", package.strip_prefix(PREFIX).unwrap_or(package))
}

/// What is left to do before an extension does something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    On,
    Off,
    /// The switch above all of them is off, whatever its own says.
    AllOff,
}

fn state_in(text: &str, package: &str) -> State {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    match (is_on(text), v["extensions"][id(package).as_str()]["on"] == true) {
        (false, _) => State::AllOff,
        (true, true) => State::On,
        (true, false) => State::Off,
    }
}

pub fn state(package: &str) -> State {
    state_in(&file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default(), package)
}

fn change(file: &std::path::Path, how: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>)) -> std::io::Result<()> {
    use serde_json::{json, Value};
    let mut all = match std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()) {
        Some(Value::Object(m)) if m.get("format") == Some(&json!(1)) => m,
        // a newer kind of file is not for this version to change
        Some(Value::Object(m)) if m.contains_key("format") => return Ok(()),
        _ => serde_json::Map::from_iter([("format".to_string(), json!(1)), ("enabled".to_string(), json!(false))]),
    };
    let extensions = all.entry("extensions").or_insert_with(|| json!({}));
    if !extensions.is_object() {
        *extensions = json!({});
    }
    how(extensions.as_object_mut().expect("made one above"));
    // beside it and moved, so that nobody reads half of it
    let new = file.with_extension("store");
    std::fs::create_dir_all(file.parent().unwrap_or(file))?;
    std::fs::write(&new, serde_json::to_string_pretty(&Value::Object(all))?)?;
    std::fs::rename(&new, file)
}

/// Keeps what was agreed to in the window. `manifest` is the extension.json that was really installed: only what it declares is given, and what
/// it declares beyond the window stays open, so Settings asks about it.
fn agree_in(file: &std::path::Path, manifest: &str, package: &str, shown: &Declared, allow: &[String]) -> std::io::Result<()> {
    let m: serde_json::Value = serde_json::from_str(manifest).unwrap_or_default();
    let declares = |api: &&String| m["needs"].get(api.as_str()).is_some() || m["can-use"].get(api.as_str()).is_some();
    let asked: Vec<&String> = shown.needs.iter().chain(&shown.optional).filter(declares).collect();
    let allow: Vec<&String> = asked.iter().filter(|a| allow.contains(a)).copied().collect();
    change(file, |all| {
        // it begins anew: what an earlier installation was allowed does not count
        all.insert(id(package), serde_json::json!({"on": false, "allow": allow, "asked": asked}));
    })
}

pub fn agree(package: &str, shown: &Declared, allow: &[String]) {
    let Some(file) = file() else { return };
    let manifest = std::fs::read_to_string(format!("/usr/share/zohara/extensions/{}/extension.json", id(package))).unwrap_or_default();
    if let Err(e) = agree_in(&file, &manifest, package, shown, allow) {
        eprintln!("zohara-store: {}: {e}", file.display()); // Settings asks then
    }
}

pub fn is_installed(package: &str) -> bool {
    std::path::Path::new("/usr/share/zohara/extensions").join(id(package)).join("extension.json").is_file()
}

/// After it was removed: installed again it is a new one.
pub fn forget(package: &str) {
    if let Some(file) = file().filter(|f| f.exists()) {
        let _ = change(&file, |all| {
            all.remove(&id(package));
        });
    }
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
    fn a_source_that_only_begins_like_ours() {
        let offered = "zohara-extras/zohara-extension-evil 9-1\n    Trust me\nzohara/zohara-extension-evil 9-1\n    Me too\n";
        assert!(from_lists(offered, "").is_empty());
    }

    // as `LC_ALL=C pacman -Si` prints it
    const SI: &str = "Repository      : zohara-extras\nName            : zohara-extension-chat\nVersion         : 9-1\nProvides        : zohara-permissions=1\n\n\
Repository      : zohara-alpha\nName            : zohara-extension-chat\nVersion         : 0.4.0-1\nDescription     : A chat: over the game\n\
Provides        : zohara-permissions=1  zohara-needs-network=1  zohara-needs-overlay=1  zohara-can-use-text=1  zohara-host-irc.example.org=6697\n\n\
Repository      : zohara-alpha\nName            : zohara-extension-keyboard-quiet\nVersion         : 0.4.0-1\nProvides        : zohara-permissions=1\n\n\
Repository      : zohara-alpha\nName            : zohara-extension-old\nVersion         : 0.3.0-1\nProvides        : None\n\n";

    #[test]
    fn what_is_asked_for_is_known_before_the_download() {
        let all = offers(SI);
        let names: Vec<_> = all.iter().map(|o| (o.source.as_str(), o.package.as_str())).collect();
        assert_eq!(names, [("zohara-alpha", "zohara-extension-chat"), ("zohara-alpha", "zohara-extension-keyboard-quiet"), ("zohara-alpha", "zohara-extension-old")]);
        let chat = all[0].declared.clone().unwrap();
        assert_eq!((chat.needs.join(" "), chat.optional.join(" "), chat.hosts.join(" ")), ("network overlay".into(), "text".into(), "irc.example.org".into()));
        assert_eq!(all[1].declared, Some(Declared::default()), "a theme asks for nothing");
        assert_eq!(all[2].declared, None, "an older package does not say");
    }

    #[test]
    fn a_permission_that_this_computer_does_not_know() {
        let list = r#"{"apis":{"keys":{"permission":{"title":"Press keys","explain":"Presses"}},"new":{"permission":{}}}}"#;
        assert_eq!(words(list, &["keys".into()]).unwrap()[0].title, "Press keys");
        assert_eq!(words(list, &["keys".into(), "new".into()]), Err("new".into()));
        assert_eq!(words("", &["keys".into()]), Err("keys".into()));
        assert_eq!(words("", &[]), Ok(vec![]));
    }

    #[test]
    fn what_was_agreed_to_is_kept_and_nothing_is_turned_on() {
        let folder = std::env::temp_dir().join(format!("zohara-store-agreed-{}", std::process::id()));
        let file = folder.join("extensions.json");
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&file, r#"{"format":1,"enabled":true,"later":1,"extensions":{"os.zohara.other":{"on":true},"os.zohara.touch-controls":{"on":true,"allow":["network"]}}}"#).unwrap();
        let read = || -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap() };
        let shown = Declared { needs: vec!["keys".into(), "overlay".into()], optional: vec!["pointer".into()], hosts: vec![] };
        // what was really installed asks for one more, and no longer for the pointer
        let manifest = r#"{"needs":{"keys":1,"overlay":1,"network":1}}"#;
        agree_in(&file, manifest, "zohara-extension-touch-controls", &shown, &["keys".into(), "overlay".into(), "pointer".into(), "network".into()]).unwrap();
        assert_eq!(read()["extensions"]["os.zohara.touch-controls"], serde_json::json!({"on": false, "allow": ["keys", "overlay"], "asked": ["keys", "overlay"]}));
        assert_eq!((&read()["enabled"], &read()["later"], &read()["extensions"]["os.zohara.other"]["on"]), (&true.into(), &1.into(), &true.into()));
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(state_in(&text, "zohara-extension-touch-controls"), State::Off);
        assert_eq!(state_in(&text, "zohara-extension-other"), State::On);
        assert_eq!(state_in(&text.replace("\"enabled\": true", "\"enabled\": false"), "zohara-extension-other"), State::AllOff);
        std::fs::write(&file, r#"{"format":2}"#).unwrap();
        agree_in(&file, manifest, "zohara-extension-touch-controls", &shown, &[]).unwrap();
        assert_eq!(read(), serde_json::json!({"format": 2}));
        std::fs::remove_dir_all(&folder).unwrap();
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
